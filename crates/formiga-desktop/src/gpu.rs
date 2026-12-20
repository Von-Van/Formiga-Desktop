use crate::creature_menu::{LabelRow, LocalRect, MenuAnchor, MenuPlacement, SidePlacement};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use formiga_art::{
    AccessoryArt, AnimationSpec, BodyClip, BodyPresentation, COLONY_OBJECT_ATLAS_HEIGHT,
    COLONY_OBJECT_ATLAS_WIDTH, COLONY_OBJECT_SIZE, ClipBridge, ColonyObjectRenderer, ContactShadow,
    CreatureRenderer, FACE_FRAME_SIZE, FRAME_SIZE, FaceChange, FaceRenderState, FramePlacement,
    FrameShape, HELD_CELL, HELD_SHEET_HEIGHT, HELD_SHEET_WIDTH, HeldPlacement, HeldThing, MenuIcon,
    MenuLayout, MilestoneBubbleRenderer, PixelPoint, PropSprite, Rgba, SHADOW_SHEET_HEIGHT,
    SHADOW_SHEET_WIDTH, SHELTER_SIZE, ShadowGround, ShelterRenderer, SpriteRect, TALK_BUBBLE,
    TALK_DETAIL, TALK_ICON, TALK_ICON_AT, TALK_SHEET_HEIGHT, TALK_SHEET_WIDTH,
    TRINKET_ATLAS_HEIGHT, TRINKET_ATLAS_WIDTH, TRINKET_CELL, TRINKET_FRAME_GLINT,
    TRINKET_FRAME_REST, TalkSheet, TrinketAnchor, TrinketAtlasRenderer, UI_ATLAS_HEIGHT,
    UI_ATLAS_WIDTH, UiAtlasRenderer, VILLAGE_ATLAS_HEIGHT, VILLAGE_ATLAS_WIDTH, VillageCell,
    VillageLook, WONDER_CELL_HEIGHT, WONDER_CELL_WIDTH, WONDER_GROUND, WONDER_MIDDLE,
    WonderRenderer, wonder_frame, wonder_frames,
};
use formiga_art::{
    GROUND_ATLAS_HEIGHT, GROUND_STRIP_HEIGHT, GROUND_STRIP_WIDTH, GroundLayer, VillageGroundLook,
    VillageGroundRenderer,
};
use formiga_core::{
    ActionKind, AppearanceGenome, ApplicationOcclusionRule, BeatKind, BubbleGrowth, ColonyObject,
    Creature, CreatureId, CursorSnapshot, DesktopRect, DesktopWindow, HabitatPolicy,
    HabitatZoneKind, HouseMotion, HouseOccupancy, MonitorInfo, Point, SaveFile, SleepNudge,
    ThoughtBubble, VillageProp, WonderKind, WonderView, accessible_regions, resolved_home_anchor,
    talk::{Saying, TalkBubble},
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::dpi::PhysicalSize;
use winit::window::Window;
mod atlas;
mod magic;
mod occlusion;
mod resources;
mod shadow;
mod train;
mod ui;
mod village;
use atlas::*;
use occlusion::*;
pub(crate) use occlusion::{monitor_has_fullscreen_window, visible_occlusion_rects};
use shadow::*;
pub use train::TrainView;
#[cfg(test)]
pub(crate) use ui::menu_scale as ui_menu_scale;
use village::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    occlusion_enabled: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ZoneVertex {
    position: [f32; 2],
    color: [f32; 4],
}

const MAX_OCCLUSION_RECTS: usize = 64;
/// How many vertices of the habitat editor's zones the overlay holds: 128 rectangles.
const MAX_ZONE_VERTICES: usize = 768;
// Four creatures and their shadows, a village of four dwellings and the two trees that bookend
// them, sixteen keepsakes hung between the pair, one bubble, and eight belongings.
const INITIAL_VERTEX_CAPACITY: usize = 282;
const SURFACE_RECOVERY_STALLS: u8 = 3;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
struct OcclusionUniform {
    rects: [[f32; 4]; MAX_OCCLUSION_RECTS],
    metadata: [u32; 4],
}

struct SpriteGpu {
    _body_texture: wgpu::Texture,
    body_bind_group: wgpu::BindGroup,
    _face_texture: wgpu::Texture,
    face_bind_group: wgpu::BindGroup,
    reduce_motion: bool,
    outline: bool,
    /// How many texture pixels each art pixel was baked as (see `atlas::baked_detail`).
    detail: u32,
    body_atlas_width: u32,
    body_atlas_height: u32,
    /// Which cell of the body texture each baked frame is drawn from, by slot.
    body_cells: Vec<u16>,
    face_atlas_width: u32,
    face_atlas_height: u32,
    /// Which cell of the face texture each face is drawn from, by face slot.
    face_cells: Vec<u16>,
    face_anchors: Vec<PixelPoint>,
    /// Where each baked frame holds a thing it carries, by slot: a find held up, a watering can,
    /// whatever was picked. Art pixels facing right, mirrored with facing as the face anchor is.
    hands: Vec<PixelPoint>,
    /// What each baked frame holds and where, by slot.
    held: Vec<Option<HeldPlacement>>,
    /// The topmost and just-past-the-lowest drawn rows of each baked body frame, in art pixels
    /// from the frame's top edge. A bubble hangs off the crown rather than off the frame, so a
    /// mini keeps its bubble as close to its head as an adult does.
    silhouette: Vec<(u8, u8)>,
    /// How far across each baked body frame's feet reach, by slot (see `AtlasPixels::feet`).
    feet: Vec<(u8, u8)>,
    resting_baseline: u32,
    /// What it was baked wearing, in the inks it was baked in.
    dress: Option<AccessoryArt>,
    /// The colony's colours those inks were chosen against, while it wears anything.
    dress_colours: Option<TrinketAtlasKey>,
    /// The size it was drawn at: its own, or its set-back size for standing back in the village.
    logical_size: u8,
    /// The detail it was asked to be baked at, which `detail` is unless the graphics card could
    /// not hold an atlas that fine.
    wanted_detail: u32,
    /// The look it was baked in. A companion given a new look in Formiga Farm keeps its id, so
    /// its atlas is baked again when this changes.
    appearance: AppearanceGenome,
}

struct ShelterGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    look: VillageLook,
}

/// One creature's stretch of the frame's vertices: its body, face, any keepsake it is holding up,
/// and anything the village has put in its hands, which is drawn with it rather than over the
/// colony when it stands back among the houses. `among_houses` is how many of the village's
/// quads are drawn before it, when it is drawn among them.
struct CreatureDraw {
    id: CreatureId,
    start: usize,
    /// Its shadow, the first quad of its stretch, drawn before its body.
    shadow: bool,
    trinket: bool,
    held: usize,
    /// What it is eating, sipping or playing with, after its held things: from the held sheet,
    /// or for a find borrowed to play with, from the colony's sheet of finds.
    carried: Option<CarriedSheet>,
    /// A kite's string, drawn from the held sheet just before the kite, behind it and the paw.
    tether: bool,
    among_houses: Option<usize>,
    depth: f32,
    /// Drawn at its set-back size (see [`OverlayRenderer::shows_set_back`]).
    set_back: bool,
    /// How many vertices of little lights about it under a magic spell close its stretch, drawn
    /// from the shadow sheet.
    glints: usize,
}

/// The ground the village stands on, both layers by day and after dark, for the way the village
/// is laid out now.
struct GroundGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    look: VillageGroundLook,
}

struct BubbleGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    creature_id: CreatureId,
    width: u32,
    height: u32,
}

/// The one small texture every icon bubble and every menu part is sampled from. It is built the
/// first time anything asks for it and dropped again once nothing has, so a colony that is simply
/// being watched carries none of it.
struct UiAtlasGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
}

/// Renders without a bubble or a menu before the UI atlas is released again. At the overlay's
/// redraw cadence this is comfortably more than ten seconds of quiet.
const UI_ATLAS_IDLE_FRAMES: u32 = 240;

/// What the overlay should draw on top of the colony this frame. Everything here is runtime-only:
/// none of it is in the save, and none of it is remembered between frames.
#[derive(Clone, Copy, Default)]
pub struct OverlayUi<'a> {
    /// The simulation's answers, one per creature at most.
    pub bubbles: &'a [ThoughtBubble],
    /// What companions are saying to each other just now.
    pub talk: &'a [TalkBubble],
    pub reduce_motion: bool,
    /// Whether it is dark out where the owner is, so the houses glow from inside.
    pub night: bool,
    /// The open right-click menu, if it belongs to a creature on this monitor.
    pub menu: Option<MenuView<'a>>,
    /// What the village is up to this frame.
    pub village: VillageScene<'a>,
    /// Every wonder out: those put out by the person at the desk, and one that turned up by
    /// itself for somebody to play on.
    pub wonders: &'a [WonderView],
    /// The train, while the colony is getting on or off it.
    pub train: Option<TrainView>,
    /// How far, in desktop points, to carry each rider along from where its window was last
    /// read, while that window is being dragged (`app::rides`). Placement only.
    pub carried: &'a [(CreatureId, Point)],
}

/// What the village is up to this frame beyond where everyone stands: the houses somebody is
/// inside, the houses being seen to, and anything loose on the ground. All of it is runtime only.
#[derive(Clone, Copy, Default)]
pub struct VillageScene<'a> {
    pub occupied: &'a [HouseOccupancy],
    pub motions: &'a [HouseMotion],
    pub loose: &'a [(VillageProp, Point)],
    /// Seconds on the app's own clock, for the Zs drifting up out of a house somebody is asleep
    /// in.
    pub clock: f32,
}

/// One open creature menu, already placed by `creature_menu`.
#[derive(Clone, Copy)]
pub struct MenuView<'a> {
    /// Whose menu it is, drawn only while that creature is: or `None` for a house's, drawn
    /// wherever its village is.
    pub creature_id: Option<CreatureId>,
    pub items: &'a [MenuIcon],
    pub layout: &'a MenuLayout,
    pub placement: MenuPlacement,
    pub hovered: Option<usize>,
    /// An item chosen that could not be done just now, which shows "not now" under it in place
    /// of its label.
    pub unavailable: Option<usize>,
    /// Every item's label in one row under the strip, while a newly opened menu shows them all.
    pub labels: Option<LabelRow>,
    /// A strip opened beside the menu, if any.
    pub side: Option<SideView<'a>>,
}

/// A strip opened beside the menu, already placed by `creature_menu`.
#[derive(Clone, Copy)]
pub struct SideView<'a> {
    pub layout: &'a MenuLayout,
    pub placement: SidePlacement,
    pub hovered: Option<usize>,
}

/// Which sheet what a companion is eating or playing with is drawn from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CarriedSheet {
    Held,
    Finds,
}

/// Everything a companion can eat, sip or play with, one sheet for every companion.
struct HeldSheetGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
}

struct ColonyObjectsGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    colony_seed: [u8; 32],
}

/// The colony's own sheet of found things. One texture for the whole colony rather than eight
/// slots inside every creature's face texture, so a keepsake costs the same whether one companion
/// is holding it or four are, and so the scrapbook and the desktop can never disagree.
struct TrinketAtlasGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    key: TrinketAtlasKey,
}

/// One wonder out: its frames, baked when it appears and dropped once it has gone, so an overlay
/// with no wonder out holds nothing for one.
struct WonderGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    kind: WonderKind,
    colony_seed: [u8; 32],
}

/// The rope a friend tows a sleeper on: two texels, the rope itself and the shade under it,
/// made the first time one is drawn and kept for the life of the overlay.
struct RopeGpu {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
}

pub struct OverlayRenderer {
    pub window: Arc<Window>,
    pub monitor: MonitorInfo,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// The window's own size in physical pixels. Every position is laid out against this, so the
    /// picture lands in the same place whatever size the drawable underneath it is.
    layout: PhysicalSize<u32>,
    /// 1 draws at full backing resolution; 2 draws at half and lets Core Animation magnify it.
    render_divisor: u32,
    pipeline: wgpu::RenderPipeline,
    zone_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    occlusion_buffer: wgpu::Buffer,
    occlusion_bind_group: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    vertex_buffer: wgpu::Buffer,
    vertex_capacity: usize,
    zone_vertex_buffer: wgpu::Buffer,
    sprites: BTreeMap<CreatureId, SpriteGpu>,
    /// Each resident drawn at its set-back size, for while it stands back in the village.
    set_back_sprites: BTreeMap<CreatureId, SpriteGpu>,
    /// Which size each companion is shown at just now, as the app last worked it out from its
    /// footing (`formiga_art::shown_set_back`), so the overlay and the grab mask agree on it.
    set_back_shown: BTreeMap<CreatureId, bool>,
    /// Each companion's one-tick bridge between clips, as the app last advanced it
    /// (`formiga_art::ClipBridge`), so the overlay, its bubbles and the grab mask draw the settle
    /// on the same tick.
    clip_bridges: BTreeMap<CreatureId, ClipBridge>,
    /// Each companion's blink-and-change between expressions, as the app last advanced it
    /// (`formiga_art::FaceChange`).
    face_changes: BTreeMap<CreatureId, FaceChange>,
    shelter: Option<ShelterGpu>,
    ground: Option<GroundGpu>,
    bubble: Option<BubbleGpu>,
    ui_atlas: Option<UiAtlasGpu>,
    ui_atlas_idle: u32,
    colony_objects: Option<ColonyObjectsGpu>,
    held_sheet: Option<HeldSheetGpu>,
    /// Every bubble companions say things in, to each other and to the person at the desk.
    talk_sheet: Option<HeldSheetGpu>,
    trinkets: Option<TrinketAtlasGpu>,
    rope: Option<RopeGpu>,
    /// Every contact shadow's width, made the first time a companion is drawn and kept.
    shadow_sheet: Option<HeldSheetGpu>,
    /// This frame's `OverlayUi::carried`: riders carried along on a dragged window.
    carried: Vec<(CreatureId, Point)>,
    /// Each kind of wonder out on this display, at most one of each.
    wonders: Vec<WonderGpu>,
    /// The train's frames, while a trip is on this display.
    train: Option<train::TrainGpu>,
    /// The windows its passengers look out of, while a trip is on this display.
    passengers: Option<train::PassengersGpu>,
    tree_vertex_cache_key: Option<TreeVertexCacheKey>,
    tree_vertices: Vec<Vertex>,
    object_vertex_cache_key: Option<ObjectVertexCacheKey>,
    object_vertices: Vec<Vertex>,
    last_occlusion: Option<OcclusionUniform>,
    occlusion_windows: Vec<DesktopWindow>,
    occlusion_rules: Vec<ApplicationOcclusionRule>,
    occlusion_fullscreen_enabled: bool,
    occlusion_monitor_bounds: DesktopRect,
    occlusion_rects: Vec<DesktopRect>,
    occlusion_initialized: bool,
    has_visual_content: bool,
    visible: bool,
    hittest_enabled: bool,
    consecutive_surface_stalls: u8,
}

impl OverlayRenderer {
    pub async fn new(window: Arc<Window>, monitor: MonitorInfo) -> Result<Self> {
        let instance = overlay_gpu_instance();
        let surface = instance
            .create_surface(window.clone())
            .context("create transparent surface")?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })
            .await
            .context("find GPU adapter")?;
        let required_limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Formiga GPU"),
                required_features: wgpu::Features::empty(),
                // Full-monitor overlays can exceed the downlevel 2048px texture cap on Retina
                // and 4K displays. Keep conservative feature limits but use the adapter's real
                // resolution limits for the swapchain.
                required_limits,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                trace: wgpu::Trace::Off,
            })
            .await
            .context("create GPU device")?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .unwrap_or(caps.formats[0]);
        let alpha_mode = overlay_alpha_preference()
            .iter()
            .copied()
            .find(|mode| caps.alpha_modes.contains(mode))
            .unwrap_or(caps.alpha_modes[0]);
        anyhow::ensure!(
            alpha_mode != wgpu::CompositeAlphaMode::Opaque,
            "GPU surface exposes no transparent alpha mode"
        );
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            // Every drawable in the pool is a full-screen image. The overlay presents at twenty
            // frames a second at most, far below any display's refresh, so a second queued frame
            // never helps — it only holds another screen's worth of memory.
            desired_maximum_frame_latency: 1,
            alpha_mode,
            view_formats: Vec::new(),
        };
        surface.configure(&device, &config);
        crate::platform::use_nearest_overlay_filter(&window);
        let layout = size;
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("creature texture layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let occlusion_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("application occlusion layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let occlusion_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("application occlusion rectangles"),
            contents: bytemuck::bytes_of(&OcclusionUniform::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let occlusion_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("application occlusion bindings"),
            layout: &occlusion_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: occlusion_buffer.as_entire_binding(),
            }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("nearest pixel sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Formiga sprite shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Formiga pipeline layout"),
            bind_group_layouts: &[Some(&occlusion_layout), Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 8,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32,
                    offset: 16,
                    shader_location: 2,
                },
            ],
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Formiga sprite pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(vertex_layout)],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let zone_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Formiga habitat editor layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let zone_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Formiga habitat editor pipeline"),
            layout: Some(&zone_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_zone"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<ZoneVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 8,
                            shader_location: 1,
                        },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_zone"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("creature vertices"),
            contents: bytemuck::cast_slice(&[Vertex::zeroed(); INITIAL_VERTEX_CAPACITY]),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let zone_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("habitat editor vertices"),
            contents: bytemuck::cast_slice(&[ZoneVertex::zeroed(); MAX_ZONE_VERTICES]),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        Ok(Self {
            window,
            monitor,
            surface,
            device,
            queue,
            config,
            layout,
            render_divisor: 1,
            pipeline,
            zone_pipeline,
            bind_group_layout,
            occlusion_buffer,
            occlusion_bind_group,
            sampler,
            vertex_buffer,
            vertex_capacity: INITIAL_VERTEX_CAPACITY,
            zone_vertex_buffer,
            sprites: BTreeMap::new(),
            set_back_sprites: BTreeMap::new(),
            set_back_shown: BTreeMap::new(),
            clip_bridges: BTreeMap::new(),
            face_changes: BTreeMap::new(),
            shelter: None,
            ground: None,
            bubble: None,
            ui_atlas: None,
            ui_atlas_idle: 0,
            colony_objects: None,
            held_sheet: None,
            talk_sheet: None,
            trinkets: None,
            rope: None,
            shadow_sheet: None,
            carried: Vec::new(),
            wonders: Vec::new(),
            train: None,
            passengers: None,
            tree_vertex_cache_key: None,
            tree_vertices: Vec::new(),
            object_vertex_cache_key: None,
            object_vertices: Vec::new(),
            last_occlusion: None,
            occlusion_windows: Vec::new(),
            occlusion_rules: Vec::new(),
            occlusion_fullscreen_enabled: false,
            occlusion_monitor_bounds: DesktopRect::default(),
            occlusion_rects: Vec::new(),
            occlusion_initialized: false,
            has_visual_content: false,
            visible: false,
            hittest_enabled: false,
            consecutive_surface_stalls: 0,
        })
    }

    pub fn set_visible(&mut self, visible: bool) {
        if self.visible == visible {
            return;
        }
        self.window.set_visible(visible);
        self.visible = visible;
        if !visible {
            // A hidden overlay shows no bubbles and no menu, and cannot be asked to until it comes
            // back, so the UI atlas goes now rather than waiting out its idle count.
            self.ui_atlas = None;
            self.ui_atlas_idle = 0;
        }
        if visible {
            // Showing a window rebuilds native state on both platforms, so re-apply the whole
            // overlay configuration — input mode, transparency, and Spaces membership — after
            // every hide/show cycle rather than only at creation.
            crate::platform::configure_native_overlay(&self.window, self.hittest_enabled);
            crate::platform::use_nearest_overlay_filter(&self.window);
            self.window.request_redraw();
        }
    }

    pub fn set_hittest_enabled(&mut self, enabled: bool) {
        if self.hittest_enabled == enabled {
            return;
        }
        self.hittest_enabled = enabled;
        if self.visible {
            crate::platform::set_overlay_hittest(&self.window, enabled);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.layout = size;
        (self.config.width, self.config.height) = drawable_size(size, self.render_divisor);
        self.surface.configure(&self.device, &self.config);
    }

    /// Draw at half the backing resolution whenever that loses nothing. A creature at an even
    /// size on a Retina display has art pixels that are a whole number of points, so a half-size
    /// image magnified without smoothing is the same picture, pixel for pixel — at a quarter of
    /// the memory for every full-screen drawable in the pool and a quarter of the pixels to fill.
    /// At an odd size, or on a display that is not Retina, the overlay keeps full resolution.
    fn apply_render_divisor(&mut self, display_scale: u8) {
        let divisor = render_divisor(
            crate::platform::OVERLAY_HALF_RESOLUTION,
            self.monitor.scale_factor,
            display_scale,
        );
        if divisor == self.render_divisor {
            return;
        }
        self.render_divisor = divisor;
        (self.config.width, self.config.height) = drawable_size(self.layout, divisor);
        self.surface.configure(&self.device, &self.config);
        // Occlusion is measured in drawable pixels, and cached belongings are snapped to the grid.
        self.last_occlusion = None;
        self.object_vertex_cache_key = None;
        self.tree_vertex_cache_key = None;
    }

    /// Round a physical-pixel position onto the drawable's own pixel grid, so every sprite edge
    /// falls exactly between two drawable pixels and nearest sampling stays even.
    fn snap(&self, physical: f32) -> f32 {
        snap_to(physical, self.render_divisor)
    }

    /// Where a creature's contact point is drawn, in monitor-local physical pixels on the
    /// drawable's grid: raised by however far back on the village ground it stands, as far as a
    /// house set back that far is.
    /// The atlas a companion is drawn from: its set-back one while it stands back in the village,
    /// once that is baked, and its own otherwise.
    fn sprite_for(&self, creature: &Creature) -> Option<&SpriteGpu> {
        self.sprite_at(creature.id, self.shows_set_back(creature))
    }

    /// Which sizes the companions are shown at, from the app, once a tick.
    pub fn show_set_back(&mut self, shown: &BTreeMap<CreatureId, bool>) {
        self.set_back_shown.clone_from(shown);
    }

    /// Where each companion's blink-and-change between expressions stands, from the app, once a
    /// tick.
    pub fn show_face_changes(&mut self, changes: &BTreeMap<CreatureId, FaceChange>) {
        self.face_changes.clone_from(changes);
    }

    /// Whether a companion is drawn at its set-back size: as the app last said, which waits for
    /// a planted step to change, or for one it has not said anything about — someone on a trip's
    /// platform — straight from how far back it stands.
    fn shows_set_back(&self, creature: &Creature) -> bool {
        self.set_back_shown
            .get(&creature.id)
            .copied()
            .unwrap_or_else(|| drawn_set_back(creature.state.depth, true))
    }

    /// Where each companion's one-tick bridge between clips stands, from the app, once a tick.
    pub fn show_clip_bridges(&mut self, bridges: &BTreeMap<CreatureId, ClipBridge>) {
        self.clip_bridges.clone_from(bridges);
    }

    /// What a companion's body is drawn as this tick: [`BodyPresentation::for_creature`], or the
    /// settle in its place while its clip bridge is on.
    pub(super) fn presented(&self, creature: &Creature) -> BodyPresentation {
        let body = BodyPresentation::for_creature(creature);
        self.clip_bridges
            .get(&creature.id)
            .map_or(body, |bridge| bridge.shown(body))
    }

    /// The outline of `body`'s frame as this display baked it for `creature`, and whether the
    /// creature has anything in its paws in it, for its clip bridge. `None` until its atlas is
    /// baked.
    pub fn frame_shape(&self, creature: &Creature, body: BodyPresentation) -> Option<FrameShape> {
        let sprite = self.sprite_for(creature)?;
        let slot = atlas_slot(body.clip, body.frame) as usize;
        let (top, bottom) = *sprite.silhouette.get(slot)?;
        Some(FrameShape {
            top,
            bottom,
            holding: formiga_art::held_now(creature, body.clip, sprite.held.get(slot).copied()?)
                .is_some(),
        })
    }

    fn sprite_at(&self, id: CreatureId, set_back: bool) -> Option<&SpriteGpu> {
        // Set-back atlases are only kept while the village is out on this display.
        if set_back && let Some(sprite) = self.set_back_sprites.get(&id) {
            return Some(sprite);
        }
        self.sprites.get(&id)
    }

    /// Where a creature stands this frame, in desktop points: where the world put it, carried
    /// along by its window's last measured motion while the window is being dragged.
    pub(super) fn placed(&self, creature: &Creature) -> Point {
        let mut position = creature.state.position;
        if let Some((_, offset)) = self.carried.iter().find(|(id, _)| *id == creature.id) {
            position.x += offset.x;
            position.y += offset.y;
        }
        position
    }

    pub(super) fn drawn_contact(&self, creature: &Creature, display_scale: u8) -> (f32, f32) {
        let placed = self.placed(creature);
        let points_per_pixel = f32::from(display_scale) / self.monitor.scale_factor.max(1.0);
        let drawn = Point {
            x: placed.x,
            y: placed.y - creature.state.depth * points_per_pixel,
        };
        (
            self.snap((drawn.x - self.monitor.bounds.x) * self.monitor.scale_factor),
            self.snap((drawn.y - self.monitor.bounds.y) * self.monitor.scale_factor),
        )
    }

    pub fn render(
        &mut self,
        save: &SaveFile,
        cursor: CursorSnapshot,
        habitat_editor: Option<&HabitatPolicy>,
        windows: &[DesktopWindow],
        milestone: Option<CreatureId>,
        ui: OverlayUi<'_>,
    ) -> Result<()> {
        self.apply_render_divisor(save.settings.display_scale);
        self.carried.clear();
        self.carried.extend_from_slice(ui.carried);
        self.update_occlusion_cache(save, windows);
        let monitor_fully_occluded = rects_cover(self.monitor.bounds, &self.occlusion_rects);
        let occlusion = self.occlusion_uniform(&self.occlusion_rects);
        // Whoever is visiting draws exactly like a member — atlas, face, props, bubbles and all —
        // and is evicted by the same `retain` below the moment it goes home.
        let visible = drawn_on_monitor(save, self.monitor.id, monitor_fully_occluded);
        for creature in &visible {
            self.ensure_sprite(creature, save);
        }
        // Whoever is on this display, drawn or not: a full-screen app hiding them keeps their
        // atlases, so nobody is baked again, all in one frame, the moment it closes.
        let here = drawn_on_monitor(save, self.monitor.id, false);
        let shelter_here = save.home.shown()
            && save.home.display == Some(self.monitor.display_key)
            && resolved_home_anchor(
                &save.home,
                formiga_core::colony_cottage_list(&save.creatures).as_slice(),
                &self.monitor,
                save.settings.display_scale,
                &save.settings.habitat,
            )
            .is_some();
        let shelter_visible = !monitor_fully_occluded && shelter_here;
        // The ground the village stands on, laid out where the village stands on this display.
        let ground_plan = if shelter_visible {
            let look = VillageLook::of(&save.home, &save.creatures);
            let plan = formiga_core::home_ground_plan(
                &save.home,
                &formiga_core::colony_cottages(&save.creatures),
                std::slice::from_ref(&self.monitor),
                &save.settings.habitat,
                save.settings.display_scale,
            )
            .filter(|plan| plan.monitor_id == self.monitor.id);
            if let Some(plan) = &plan {
                self.ensure_ground(VillageGroundLook::of(plan, &look));
            }
            self.ensure_shelter(look);
            plan
        } else {
            None
        };
        self.sprites
            .retain(|id, _| here.iter().any(|creature| creature.id == *id));
        // Baked as a resident starts up a path, before it is far enough back to be drawn smaller,
        // and kept while the village is out for whenever it goes back in again, hidden or not.
        self.set_back_sprites
            .retain(|id, _| shelter_here && here.iter().any(|creature| creature.id == *id));
        if shelter_visible {
            for creature in &visible {
                if creature.state.depth > 0.0 {
                    self.ensure_set_back_sprite(creature, save);
                }
            }
        }
        let bubble_creature = milestone.and_then(|creature_id| {
            visible
                .iter()
                .find(|creature| creature.id == creature_id)
                .copied()
        });
        if let Some(creature) = bubble_creature {
            self.ensure_bubble(creature.id);
        } else {
            self.bubble = None;
        }
        // The colony sheet is wanted when somebody is holding a find, and when either tree has
        // any of them hung in it. One texture serves both.
        let tree_keepsakes = shelter_visible && !save.companion.scrapbook.is_empty();
        if tree_keepsakes
            || visible
                .iter()
                .any(|creature| creature.state.action == ActionKind::PresentDiscovery)
        {
            self.ensure_trinket_atlas(save);
        }
        let object_vertices = if !shelter_visible
            || (save.objects.objects.is_empty() && !save.home.has_ground_items())
        {
            Vec::new()
        } else {
            self.ensure_colony_object_atlas(save.colony_seed);
            self.cached_colony_object_vertices(save).to_vec()
        };
        let village_quads = if shelter_visible {
            self.village_vertices(save, ui.night, ui.village)
        } else {
            Vec::new()
        };
        let ground_layers = ground_plan.as_ref().map(|plan| {
            [GroundLayer::Back, GroundLayer::Front].map(|layer| {
                self.ground_vertices(plan, layer, ui.night, save.settings.display_scale)
            })
        });
        // What is loose about the village, and what is drifting up out of its houses.
        let mut prop_vertices = if shelter_visible {
            self.village_prop_vertices(save, ui.village)
        } else {
            Vec::new()
        };
        let tree_vertices = if tree_keepsakes {
            self.cached_tree_vertices(save).to_vec()
        } else {
            Vec::new()
        };
        let mut vertices = Vec::with_capacity(
            object_vertices.len()
                + visible.len() * 24
                + village_quads.len() * 6
                + tree_vertices.len()
                + usize::from(bubble_creature.is_some()) * 6,
        );
        let mut creature_draws = Vec::with_capacity(visible.len());
        // The grass the village stands on, then the village, then the grass along the front over
        // the houses' feet, then what the colony keeps in the two yards over the top of it:
        // belongings stand on the ground in front of a trunk rather than behind it.
        if let Some([back, _]) = &ground_layers {
            vertices.extend_from_slice(back);
        }
        let shelter_start = vertices.len();
        for quad in &village_quads {
            vertices.extend_from_slice(&quad.vertices);
        }
        let shelter_vertex_count = village_quads.len() * 6;
        let ground_front_start = vertices.len();
        if let Some([_, front]) = &ground_layers {
            vertices.extend_from_slice(front);
        }
        let object_vertex_start = vertices.len();
        vertices.extend_from_slice(&object_vertices);
        let object_vertex_count = object_vertices.len();
        let tree_vertex_start = vertices.len();
        vertices.extend_from_slice(&tree_vertices);
        let tree_vertex_count = tree_vertices.len();
        // A rope for every sleeper a friend is towing, behind the two of them so each end
        // disappears into whoever is holding it.
        let rope_start = vertices.len();
        for creature in &visible {
            if let Some(SleepNudge::Towed { by }) = creature.state.nudge
                && let Some(tower) = visible.iter().find(|other| other.id == by)
            {
                vertices.extend(self.rope_vertices(tower, creature, save.settings.display_scale));
            }
        }
        let rope_vertex_count = vertices.len() - rope_start;
        if rope_vertex_count > 0 {
            self.ensure_rope();
        }
        // A wonder stands behind whoever is playing on it.
        let wonders_here: Vec<WonderView> = ui
            .wonders
            .iter()
            .copied()
            .filter(|wonder| wonder.monitor_id == self.monitor.id && !monitor_fully_occluded)
            .collect();
        self.wonders
            .retain(|kept| wonders_here.iter().any(|wonder| wonder.kind == kept.kind));
        let wonder_start = vertices.len();
        for wonder in &wonders_here {
            self.ensure_wonder(wonder.kind, save.colony_seed);
            vertices.extend_from_slice(&self.wonder_vertices(*wonder, save.settings.display_scale));
        }
        let village_strip = ground_plan.as_ref().map(|plan| self.village_strip(plan));
        let shadow_ground = (windows, &save.settings, village_strip);
        for creature in &visible {
            let sprite = self.sprite_for(creature).expect("sprite atlas exists");
            let face_state = CreatureRenderer::resolve_face_state_among(
                creature,
                &save.creatures,
                cursor,
                save.settings.cursor_reactions,
                save.settings.reduce_motion,
            );
            let face_state = self
                .face_changes
                .get(&creature.id)
                .map_or(face_state, |change| change.shown(face_state));
            let start = vertices.len();
            let (shadow, body, face, trinket, held, carried, tether) = self.vertices_for(
                creature,
                save.settings.display_scale,
                sprite,
                face_state,
                shadow_ground,
            );
            if let Some(shadow) = shadow {
                vertices.extend_from_slice(&shadow);
            }
            vertices.extend_from_slice(&body);
            vertices.extend_from_slice(&face);
            if let Some(trinket) = trinket {
                vertices.extend_from_slice(&trinket);
            }
            // Somebody standing back in the village is drawn among the houses, in front of the
            // ones as far back or further and behind the rest, with whatever it is holding.
            let among_houses = (creature.state.depth > 0.0 && !village_quads.is_empty())
                .then(|| quads_behind(&village_quads, creature.state.depth));
            let mut held_count = 0;
            for quad in held.into_iter().flatten() {
                if among_houses.is_some() {
                    vertices.extend_from_slice(&quad);
                    held_count += 6;
                } else {
                    prop_vertices.extend_from_slice(&quad);
                }
            }
            // What it is eating or playing with is drawn with it wherever it stands, so nobody
            // else's snack is ever drawn over it, a kite's string first so the kite covers its end.
            if let Some(quad) = tether {
                vertices.extend_from_slice(&quad);
            }
            if let Some((quad, _)) = carried {
                vertices.extend_from_slice(&quad);
            }
            let glints_start = vertices.len();
            self.glint_vertices(creature, save.settings.display_scale, &mut vertices);
            let glints = vertices.len() - glints_start;
            creature_draws.push(CreatureDraw {
                id: creature.id,
                start,
                shadow: shadow.is_some(),
                trinket: trinket.is_some(),
                held: held_count,
                carried: carried.map(|(_, sheet)| sheet),
                tether: tether.is_some(),
                among_houses,
                depth: creature.state.depth,
                set_back: self.shows_set_back(creature),
                glints,
            });
        }
        // Among the houses, back to front; everybody at the front after them, in colony order.
        // How many houses are drawn behind somebody only grows as it comes forward, so ordering
        // by depth alone is that order, and clicks resolve with the same one (`back_to_front`).
        creature_draws.sort_by(|a, b| drawn_before(a.depth, b.depth));
        // Everything small the village holds or has loose, over the colony, from the same sheet
        // as its belongings.
        let prop_start = vertices.len();
        vertices.extend_from_slice(&prop_vertices);
        let prop_vertex_count = prop_vertices.len();
        if prop_vertex_count > 0 || creature_draws.iter().any(|draw| draw.held > 0) {
            self.ensure_colony_object_atlas(save.colony_seed);
        }
        if creature_draws
            .iter()
            .any(|draw| draw.shadow || draw.glints > 0)
        {
            self.ensure_shadow_sheet();
        }
        if creature_draws
            .iter()
            .any(|draw| draw.carried == Some(CarriedSheet::Held) || draw.tether)
        {
            self.ensure_held_sheet();
        }
        if creature_draws
            .iter()
            .any(|draw| draw.carried == Some(CarriedSheet::Finds))
        {
            self.ensure_trinket_atlas(save);
        }
        // The train, in front of everyone: a companion walking up to its door goes behind it.
        // Whoever is aboard looks out of a window over it, and whoever is stepping up at a door
        // is drawn over it too, for that tick.
        let train_here = ui
            .train
            .filter(|train| train.pose.monitor_id == self.monitor.id);
        let train_start = vertices.len();
        match train_here {
            Some(train) => {
                self.ensure_train(&train);
                vertices.extend_from_slice(
                    &self.train_vertices(train.pose, save.settings.display_scale),
                );
            }
            None => self.train = None,
        }
        let train_vertex_count = vertices.len() - train_start;
        let passenger_start = vertices.len();
        match train_here {
            Some(train) if train.pose.seated.contains(&true) => {
                self.ensure_passengers(&train, &save.creatures);
                vertices.extend(self.passenger_vertices(train.pose, save.settings.display_scale));
            }
            Some(_) => {}
            None => self.passengers = None,
        }
        let passenger_vertex_count = vertices.len() - passenger_start;
        let boarding: Vec<CreatureId> = train_here
            .map(|train| {
                train
                    .pose
                    .seats
                    .iter()
                    .zip(train.pose.boarding)
                    .filter_map(|(seat, boarding)| seat.filter(|_| boarding))
                    .collect()
            })
            .unwrap_or_default();
        let bubble_start = vertices.len();
        if let Some(creature) = bubble_creature
            && let Some(bubble_vertices) =
                self.bubble_vertices(creature, save.settings.display_scale)
        {
            vertices.extend_from_slice(&bubble_vertices);
        }
        let bubble_vertex_count = vertices.len() - bubble_start;
        let talk_vertices = self.talk_vertices(&visible, save.settings.display_scale, ui);
        if !talk_vertices.is_empty() {
            self.ensure_talk_sheet();
        }
        let talk_start = vertices.len();
        vertices.extend_from_slice(&talk_vertices);
        let talk_vertex_count = talk_vertices.len();
        let ui_vertices = self.ui_vertices(&visible, ui);
        self.sync_ui_atlas(!ui_vertices.is_empty());
        let ui_start = vertices.len();
        vertices.extend_from_slice(&ui_vertices);
        let ui_vertex_count = ui_vertices.len();
        if !vertices.is_empty() {
            self.ensure_vertex_capacity(vertices.len());
            self.queue
                .write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        if self.last_occlusion != Some(occlusion) {
            self.queue
                .write_buffer(&self.occlusion_buffer, 0, bytemuck::bytes_of(&occlusion));
            self.last_occlusion = Some(occlusion);
        }
        let zone_vertices = habitat_editor
            .map(|policy| self.zone_vertices(policy))
            .unwrap_or_default();
        if !zone_vertices.is_empty() {
            self.queue.write_buffer(
                &self.zone_vertex_buffer,
                0,
                bytemuck::cast_slice(&zone_vertices),
            );
        }
        let has_visual_content = !vertices.is_empty() || !zone_vertices.is_empty();
        if !has_visual_content && !self.has_visual_content {
            return Ok(());
        }
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(output)
            | wgpu::CurrentSurfaceTexture::Suboptimal(output) => {
                self.consecutive_surface_stalls = 0;
                output
            }
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                self.recover_surface();
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                self.consecutive_surface_stalls = self.consecutive_surface_stalls.saturating_add(1);
                if surface_stalls_require_recovery(self.consecutive_surface_stalls) {
                    tracing::warn!("overlay surface stalled; reconfiguring presentation");
                    self.recover_surface();
                }
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                anyhow::bail!("surface texture validation failed")
            }
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Formiga frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("transparent creature pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !zone_vertices.is_empty() {
                pass.set_pipeline(&self.zone_pipeline);
                pass.set_vertex_buffer(0, self.zone_vertex_buffer.slice(..));
                pass.draw(0..zone_vertices.len() as u32, 0..1);
            }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.occlusion_bind_group, &[]);
            // Every quad this frame lives in the one buffer, so it is bound once and each draw
            // names its own stretch of it. Handing the pass a fresh slice per draw asked the
            // driver to rebind the same buffer a dozen times a frame for nothing.
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            let draw = |pass: &mut wgpu::RenderPass<'_>,
                        bind_group: &wgpu::BindGroup,
                        start: usize,
                        count: usize| {
                pass.set_bind_group(1, bind_group, &[]);
                pass.draw(start as u32..(start + count) as u32, 0..1);
            };
            let ground = ground_layers
                .is_some()
                .then_some(self.ground.as_ref())
                .flatten();
            if let Some(ground) = ground {
                draw(&mut pass, &ground.bind_group, 0, 6);
            }
            // The houses and trees from the back of the ground to the front, with whoever is
            // standing back among them drawn between the ones behind it and the ones in front.
            let draw_creature = |pass: &mut wgpu::RenderPass<'_>, creature: &CreatureDraw| {
                if let Some(sprite) = self.sprite_at(creature.id, creature.set_back) {
                    // Its shadow first, so the feet stand on it and nothing of it covers them.
                    let mut next = creature.start;
                    if creature.shadow {
                        if let Some(sheet) = &self.shadow_sheet {
                            draw(pass, &sheet.bind_group, next, 6);
                        }
                        next += 6;
                    }
                    draw(pass, &sprite.body_bind_group, next, 6);
                    draw(pass, &sprite.face_bind_group, next + 6, 6);
                    next += 12;
                    if creature.trinket
                        && let Some(trinkets) = &self.trinkets
                    {
                        draw(pass, &trinkets.bind_group, next, 6);
                        next += 6;
                    }
                    if creature.held > 0
                        && let Some(objects) = &self.colony_objects
                    {
                        draw(pass, &objects.bind_group, next, creature.held);
                    }
                    next += creature.held;
                    if creature.tether {
                        if let Some(sheet) = &self.held_sheet {
                            draw(pass, &sheet.bind_group, next, 6);
                        }
                        next += 6;
                    }
                    match creature.carried {
                        Some(CarriedSheet::Held) => {
                            if let Some(sheet) = &self.held_sheet {
                                draw(pass, &sheet.bind_group, next, 6);
                            }
                            next += 6;
                        }
                        Some(CarriedSheet::Finds) => {
                            if let Some(trinkets) = &self.trinkets {
                                draw(pass, &trinkets.bind_group, next, 6);
                            }
                            next += 6;
                        }
                        None => {}
                    }
                    // A spell's little lights, over everything else of it.
                    if creature.glints > 0
                        && let Some(sheet) = &self.shadow_sheet
                    {
                        draw(pass, &sheet.bind_group, next, creature.glints);
                    }
                }
            };
            let (among_houses, in_front): (Vec<&CreatureDraw>, Vec<&CreatureDraw>) = creature_draws
                .iter()
                .partition(|draw| draw.among_houses.is_some());
            let mut drawn = 0;
            for creature in &among_houses {
                let behind = creature.among_houses.unwrap_or(0) * 6;
                if behind > drawn
                    && let Some(shelter) = &self.shelter
                {
                    draw(
                        &mut pass,
                        &shelter.bind_group,
                        shelter_start + drawn,
                        behind - drawn,
                    );
                }
                drawn = drawn.max(behind);
                draw_creature(&mut pass, creature);
            }
            if shelter_vertex_count > drawn
                && let Some(shelter) = &self.shelter
            {
                draw(
                    &mut pass,
                    &shelter.bind_group,
                    shelter_start + drawn,
                    shelter_vertex_count - drawn,
                );
            }
            if let Some(ground) = ground {
                draw(&mut pass, &ground.bind_group, ground_front_start, 6);
            }
            if object_vertex_count > 0
                && let Some(objects) = &self.colony_objects
            {
                draw(
                    &mut pass,
                    &objects.bind_group,
                    object_vertex_start,
                    object_vertex_count,
                );
            }
            // Whatever the colony has found, over the tree each one hangs in: one more bind
            // group at most, and the same sheet a companion holding a keepsake samples from.
            if tree_vertex_count > 0
                && let Some(trinkets) = &self.trinkets
            {
                draw(
                    &mut pass,
                    &trinkets.bind_group,
                    tree_vertex_start,
                    tree_vertex_count,
                );
            }
            if rope_vertex_count > 0
                && let Some(rope) = &self.rope
            {
                draw(&mut pass, &rope.bind_group, rope_start, rope_vertex_count);
            }
            for (index, wonder) in wonders_here.iter().enumerate() {
                if let Some(frames) = self.wonders.iter().find(|kept| kept.kind == wonder.kind) {
                    draw(&mut pass, &frames.bind_group, wonder_start + index * 6, 6);
                }
            }
            let (stepping_up, in_front): (Vec<&CreatureDraw>, Vec<&CreatureDraw>) = in_front
                .into_iter()
                .partition(|draw| boarding.contains(&draw.id));
            for creature in in_front {
                draw_creature(&mut pass, creature);
            }
            if prop_vertex_count > 0
                && let Some(objects) = &self.colony_objects
            {
                draw(
                    &mut pass,
                    &objects.bind_group,
                    prop_start,
                    prop_vertex_count,
                );
            }
            if train_vertex_count > 0
                && let Some(train) = &self.train
            {
                draw(
                    &mut pass,
                    &train.bind_group,
                    train_start,
                    train_vertex_count,
                );
            }
            if passenger_vertex_count > 0
                && let Some(passengers) = &self.passengers
            {
                draw(
                    &mut pass,
                    &passengers.bind_group,
                    passenger_start,
                    passenger_vertex_count,
                );
            }
            for creature in stepping_up {
                draw_creature(&mut pass, creature);
            }
            if bubble_vertex_count > 0
                && let Some(bubble) = &self.bubble
            {
                draw(
                    &mut pass,
                    &bubble.bind_group,
                    bubble_start,
                    bubble_vertex_count,
                );
            }
            // Every bubble, on top of the colony it is talking about and under an open menu.
            if talk_vertex_count > 0
                && let Some(sheet) = &self.talk_sheet
            {
                draw(&mut pass, &sheet.bind_group, talk_start, talk_vertex_count);
            }
            // Every icon bubble and every part of the open menu comes out of one texture, so the
            // whole on-desktop UI is a single extra bind group and a single extra draw, last and
            // therefore on top of the colony it is talking about.
            if ui_vertex_count > 0
                && let Some(atlas) = &self.ui_atlas
            {
                draw(&mut pass, &atlas.bind_group, ui_start, ui_vertex_count);
            }
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(output);
        self.has_visual_content = has_visual_content;
        Ok(())
    }

    fn ensure_vertex_capacity(&mut self, required: usize) {
        let Some(capacity) = expanded_vertex_capacity(self.vertex_capacity, required) else {
            return;
        };
        self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("creature vertices"),
            size: (capacity * std::mem::size_of::<Vertex>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.vertex_capacity = capacity;
    }

    fn recover_surface(&mut self) {
        // A window being torn down or minimised can report no size at all; keep drawing for the
        // size it last had, as `resize` does, rather than lay bubbles out across zero pixels.
        let size = self.window.inner_size();
        if size.width > 0 && size.height > 0 {
            self.layout = size;
        }
        (self.config.width, self.config.height) = drawable_size(self.layout, self.render_divisor);
        self.surface.configure(&self.device, &self.config);
        self.last_occlusion = None;
        self.has_visual_content = false;
        self.consecutive_surface_stalls = 0;
        self.window.request_redraw();
    }

    pub fn needs_redraw(
        &self,
        save: &SaveFile,
        habitat_editor: Option<&HabitatPolicy>,
        windows: &[DesktopWindow],
        ui_active: bool,
        wonder_here: bool,
    ) -> bool {
        if self.has_visual_content || habitat_editor.is_some() || ui_active {
            return true;
        }
        let occlusion_rects = visible_occlusion_rects(
            self.monitor.bounds,
            windows,
            &save.settings.application_occlusion_rules,
            save.settings.fullscreen_app_occlusion,
        );
        let fully_occluded = rects_cover(self.monitor.bounds, &occlusion_rects);
        let creature_visible = !drawn_on_monitor(save, self.monitor.id, fully_occluded).is_empty();
        let shelter_visible = !fully_occluded
            && save.home.shown()
            && save.home.display == Some(self.monitor.display_key)
            && resolved_home_anchor(
                &save.home,
                formiga_core::colony_cottage_list(&save.creatures).as_slice(),
                &self.monitor,
                save.settings.display_scale,
                &save.settings.habitat,
            )
            .is_some();
        let cottages = formiga_core::colony_cottage_list(&save.creatures);
        let object_visible = shelter_visible
            && ((!save.objects.objects.is_empty()
                && formiga_core::home_object_positions(
                    &save.home,
                    cottages.as_slice(),
                    std::slice::from_ref(&self.monitor),
                    &save.settings.habitat,
                    save.settings.display_scale,
                )
                .iter()
                .any(Option::is_some))
                || save.home.has_ground_items());
        creature_visible || shelter_visible || object_visible || wonder_here
    }

    #[allow(clippy::type_complexity)]
    fn vertices_for(
        &self,
        creature: &Creature,
        display_scale: u8,
        sprite: &SpriteGpu,
        face_state: FaceRenderState,
        (windows, settings, village): (
            &[DesktopWindow],
            &formiga_core::Settings,
            Option<VillageStrip>,
        ),
    ) -> (
        Option<[Vertex; 6]>,
        [Vertex; 6],
        [Vertex; 6],
        Option<[Vertex; 6]>,
        [Option<[Vertex; 6]>; 2],
        Option<([Vertex; 6], CarriedSheet)>,
        Option<[Vertex; 6]>,
    ) {
        // Creature scale is expressed in physical pixels. Applying the monitor scale factor a
        // second time made a 3x creature twice the intended size on Retina displays.
        let (local_x, ground_y) = self.drawn_contact(creature, display_scale);
        // Floating or bouncing under a spell, or sat with its legs over a ledge, it is drawn that
        // far up from where it stands; its shadow stays on the ground.
        let contact_y =
            ground_y - self.snap(creature.state.drawn_lift() * f32::from(display_scale));
        // Placed the way the climb sheet places it, from the one shared rule.
        let drawn = FramePlacement::for_creature(creature, sprite.resting_baseline).frame_rect(
            local_x,
            contact_y,
            display_scale as f32,
        );
        let sprite_size = drawn.height;
        let frame_top = drawn.top;
        let frame_bottom = frame_top + sprite_size;
        let sprite_width = drawn.width;
        let left = (local_x - sprite_width / 2.0) / self.layout.width as f32 * 2.0 - 1.0;
        let right = (local_x + sprite_width / 2.0) / self.layout.width as f32 * 2.0 - 1.0;
        let top = 1.0 - frame_top / self.layout.height as f32 * 2.0;
        let bottom = 1.0 - frame_bottom / self.layout.height as f32 * 2.0;
        // Each creature keeps its own cadence and phase; the atlas and slots are unchanged. A
        // gesture, a celebration or a habit shows its own baked clip in place of the action's,
        // and a twirl or a turn round flips the way it faces while it lasts.
        let BodyPresentation {
            clip,
            frame,
            facing_right,
        } = self.presented(creature);
        let slot = atlas_slot(clip, frame);
        // However finely the atlas was baked, its frame fills the same quad on the screen.
        let [mut u_left, mut u_right, v_top, v_bottom] = cell_uv(
            u32::from(sprite.body_cells[slot as usize]),
            ATLAS_COLUMNS,
            FRAME_SIZE * sprite.detail,
            sprite.body_atlas_width,
            sprite.body_atlas_height,
        );
        if !facing_right {
            std::mem::swap(&mut u_left, &mut u_right);
        }
        let occlusion_enabled = (creature.state.action != ActionKind::Dragged) as u8 as f32;
        // Its shadow, under it on whatever it stands on, occluded wherever its body is.
        let grounds = ShadowGrounds {
            monitor: &self.monitor,
            render_divisor: self.render_divisor,
            windows,
            settings,
            village,
        };
        let shadow = grounds
            .spot(
                creature,
                self.placed(creature),
                sprite.silhouette[slot as usize].1,
                (local_x, ground_y),
                frame_top,
                display_scale,
            )
            .and_then(|spot| {
                shadow_quad(
                    sprite.feet[slot as usize],
                    facing_right,
                    spot,
                    self.layout,
                    occlusion_enabled,
                    |value| self.snap(value),
                )
            });
        let mut body = [
            Vertex {
                position: [left, top],
                uv: [u_left, v_top],
                occlusion_enabled,
            },
            Vertex {
                position: [right, top],
                uv: [u_right, v_top],
                occlusion_enabled,
            },
            Vertex {
                position: [right, bottom],
                uv: [u_right, v_bottom],
                occlusion_enabled,
            },
            Vertex {
                position: [left, top],
                uv: [u_left, v_top],
                occlusion_enabled,
            },
            Vertex {
                position: [right, bottom],
                uv: [u_right, v_bottom],
                occlusion_enabled,
            },
            Vertex {
                position: [left, bottom],
                uv: [u_left, v_bottom],
                occlusion_enabled,
            },
        ];

        let anchor = sprite.face_anchors[slot as usize];
        let anchor_x = if facing_right {
            anchor.x
        } else {
            FRAME_SIZE as i32 - anchor.x
        } as f32;
        let face_center_x = local_x - sprite_size / 2.0 + anchor_x * display_scale as f32;
        let face_center_y = frame_top + anchor.y as f32 * display_scale as f32;
        let face_size = FACE_FRAME_SIZE as f32 * display_scale as f32;
        // A squeeze's frames have the face drawn into them, pinched with the body, so its face
        // quad covers nothing.
        let face_drawn = if clip.face_in_frame() { 0.0 } else { face_size };
        let face_left = (face_center_x - face_drawn / 2.0) / self.layout.width as f32 * 2.0 - 1.0;
        let face_right = (face_center_x + face_drawn / 2.0) / self.layout.width as f32 * 2.0 - 1.0;
        let face_top = 1.0 - (face_center_y - face_drawn / 2.0) / self.layout.height as f32 * 2.0;
        let face_bottom =
            1.0 - (face_center_y + face_drawn / 2.0) / self.layout.height as f32 * 2.0;
        let mut source_face_state = face_state;
        if !facing_right {
            source_face_state.gaze.x = -source_face_state.gaze.x;
        }
        let [mut face_u_left, mut face_u_right, face_v_top, face_v_bottom] = cell_uv(
            u32::from(sprite.face_cells[face_atlas_slot(source_face_state) as usize]),
            FACE_ATLAS_COLUMNS,
            FACE_FRAME_SIZE * sprite.detail,
            sprite.face_atlas_width,
            sprite.face_atlas_height,
        );
        if !facing_right {
            std::mem::swap(&mut face_u_left, &mut face_u_right);
        }
        let mut face = [
            Vertex {
                position: [face_left, face_top],
                uv: [face_u_left, face_v_top],
                occlusion_enabled,
            },
            Vertex {
                position: [face_right, face_top],
                uv: [face_u_right, face_v_top],
                occlusion_enabled,
            },
            Vertex {
                position: [face_right, face_bottom],
                uv: [face_u_right, face_v_bottom],
                occlusion_enabled,
            },
            Vertex {
                position: [face_left, face_top],
                uv: [face_u_left, face_v_top],
                occlusion_enabled,
            },
            Vertex {
                position: [face_right, face_bottom],
                uv: [face_u_right, face_v_bottom],
                occlusion_enabled,
            },
            Vertex {
                position: [face_left, face_bottom],
                uv: [face_u_left, face_v_bottom],
                occlusion_enabled,
            },
        ];
        // Where a frame pixel lands on the overlay, with the frame facing the way it is drawn.
        let on_overlay = |at: PixelPoint| {
            let across = if facing_right {
                at.x
            } else {
                FRAME_SIZE as i32 - at.x
            } as f32;
            (
                local_x - sprite_size / 2.0 + across * display_scale as f32,
                frame_top + at.y as f32 * display_scale as f32,
            )
        };
        // Where this frame holds up a thing it carries: on the paw it drew, or under its mouth,
        // and never over its eyes.
        let hands = on_overlay(formiga_art::held_up_at(
            sprite.hands[slot as usize],
            sprite.face_anchors[slot as usize],
            formiga_art::HELD_UP_REACH,
        ));
        let trinket = (creature.state.action == ActionKind::PresentDiscovery).then(|| {
            // The colony's own sheet, not this creature's face texture: one quad sampling the
            // cell for the variant it found, on the glint frame for part of the presentation.
            let (cell_x, cell_y, _, _) = TrinketAtlasRenderer::cell_rect(
                creature.state.activity_variant,
                trinket_frame(frame),
            );
            let u_left = cell_x as f32 / TRINKET_ATLAS_WIDTH as f32;
            let u_right = (cell_x + TRINKET_CELL) as f32 / TRINKET_ATLAS_WIDTH as f32;
            let v_top = cell_y as f32 / TRINKET_ATLAS_HEIGHT as f32;
            let v_bottom = (cell_y + TRINKET_CELL) as f32 / TRINKET_ATLAS_HEIGHT as f32;
            // Held up in the paw the frame raises it in.
            let (center_x, center_y) = hands;
            let left = (center_x - face_size / 2.0) / self.layout.width as f32 * 2.0 - 1.0;
            let right = (center_x + face_size / 2.0) / self.layout.width as f32 * 2.0 - 1.0;
            let top = 1.0 - (center_y - face_size / 2.0) / self.layout.height as f32 * 2.0;
            let bottom = 1.0 - (center_y + face_size / 2.0) / self.layout.height as f32 * 2.0;
            [
                Vertex {
                    position: [left, top],
                    uv: [u_left, v_top],
                    occlusion_enabled,
                },
                Vertex {
                    position: [right, top],
                    uv: [u_right, v_top],
                    occlusion_enabled,
                },
                Vertex {
                    position: [right, bottom],
                    uv: [u_right, v_bottom],
                    occlusion_enabled,
                },
                Vertex {
                    position: [left, top],
                    uv: [u_left, v_top],
                    occlusion_enabled,
                },
                Vertex {
                    position: [right, bottom],
                    uv: [u_right, v_bottom],
                    occlusion_enabled,
                },
                Vertex {
                    position: [left, bottom],
                    uv: [u_left, v_bottom],
                    occlusion_enabled,
                },
            ]
        });
        // Something the village has put in its hands — a watering can, something just picked —
        // held in the paw the frame draws, as a keepsake is, and the water running out of the can
        // while it waters.
        let mut held = [None, None];
        // What it is eating, sipping or playing with, where this frame holds it.
        // A kite's string, from the paw holding it up to the kite.
        let tether = formiga_art::held_tether(creature, clip, sprite.held[slot as usize]).map(
            |(paw, kite)| {
                self.line_quad(
                    on_overlay(paw),
                    on_overlay(kite),
                    f32::from(display_scale),
                    occlusion_enabled,
                )
            },
        );
        let carried = formiga_art::held_now(creature, clip, sprite.held[slot as usize]).map(
            |HeldPlacement { thing, at }| {
                let across = if facing_right {
                    at.x
                } else {
                    FRAME_SIZE as i32 - at.x
                } as f32;
                let sheet = if thing.find().is_some() {
                    CarriedSheet::Finds
                } else {
                    CarriedSheet::Held
                };
                let quad = self.held_quad_at(
                    thing,
                    (
                        local_x - sprite_size / 2.0 + across * display_scale as f32,
                        frame_top + at.y as f32 * display_scale as f32,
                    ),
                    !facing_right,
                    display_scale,
                    occlusion_enabled,
                );
                (quad, sheet)
            },
        );
        if let Some(prop) = creature.state.beat.and_then(|beat| beat.held) {
            let cells = village_held_cells(prop, clip, frame, hands, facing_right, display_scale);
            for (quad, cell) in held.iter_mut().zip(cells) {
                *quad = cell.map(|(cell, centre)| {
                    self.object_quad_at(
                        cell,
                        centre,
                        !facing_right,
                        display_scale,
                        occlusion_enabled,
                    )
                });
            }
        }
        if let Some(turn) = formiga_art::AirTurn::for_creature(creature) {
            let centre = [(left + right) * 0.5, (top + bottom) * 0.5];
            let aspect = self.layout.width as f32 / self.layout.height as f32;
            for vertex in body.iter_mut().chain(&mut face) {
                // Clip coordinates have y up, with a different pixel scale on each axis.
                let (x, y) = turn.rotate(
                    (vertex.position[0] - centre[0]) * aspect,
                    centre[1] - vertex.position[1],
                );
                vertex.position = [centre[0] + x / aspect, centre[1] - y];
            }
        }
        (shadow, body, face, trinket, held, carried, tether)
    }

    /// A straight line `width` overlay pixels wide from `from` to `to`, in the string colour the
    /// held sheet keeps for a kite's string.
    fn line_quad(
        &self,
        from: (f32, f32),
        to: (f32, f32),
        width: f32,
        occlusion_enabled: f32,
    ) -> [Vertex; 6] {
        let (ax, ay) = (self.snap(from.0), self.snap(from.1));
        let (bx, by) = (self.snap(to.0), self.snap(to.1));
        let length = (bx - ax).hypot(by - ay).max(0.001);
        let (nx, ny) = (
            -(by - ay) / length * width * 0.5,
            (bx - ax) / length * width * 0.5,
        );
        let (left, top, right, bottom) = HeldThing::String.uv();
        let uv = [(left + right) * 0.5, (top + bottom) * 0.5];
        let vertex = |x: f32, y: f32| Vertex {
            position: [
                x / self.layout.width as f32 * 2.0 - 1.0,
                1.0 - y / self.layout.height as f32 * 2.0,
            ],
            uv,
            occlusion_enabled,
        };
        let corners = [
            vertex(ax + nx, ay + ny),
            vertex(bx + nx, by + ny),
            vertex(bx - nx, by - ny),
            vertex(ax - nx, ay - ny),
        ];
        [
            corners[0], corners[1], corners[2], corners[0], corners[2], corners[3],
        ]
    }

    /// One held thing's quad from the held sheet, its cell's middle at `centre`.
    fn held_quad_at(
        &self,
        thing: HeldThing,
        (centre_x, centre_y): (f32, f32),
        mirrored: bool,
        display_scale: u8,
        occlusion_enabled: f32,
    ) -> [Vertex; 6] {
        // A find is a cell of the finds' own sheet, its own size.
        let cell = if thing.find().is_some() {
            TRINKET_CELL
        } else {
            HELD_CELL
        };
        let size = cell as f32 * f32::from(display_scale);
        let centre_x = self.snap(centre_x);
        let centre_y = self.snap(centre_y);
        let left = (centre_x - size * 0.5) / self.layout.width as f32 * 2.0 - 1.0;
        let right = (centre_x + size * 0.5) / self.layout.width as f32 * 2.0 - 1.0;
        let top = 1.0 - (centre_y - size * 0.5) / self.layout.height as f32 * 2.0;
        let bottom = 1.0 - (centre_y + size * 0.5) / self.layout.height as f32 * 2.0;
        let (mut u_left, v_top, mut u_right, v_bottom) = match thing.find() {
            // A find is the colony's own, from its sheet of finds.
            Some(variant) => {
                let (x, y, _, _) = TrinketAtlasRenderer::cell_rect(variant, TRINKET_FRAME_REST);
                let (w, h) = (TRINKET_ATLAS_WIDTH as f32, TRINKET_ATLAS_HEIGHT as f32);
                (
                    x as f32 / w,
                    y as f32 / h,
                    (x + TRINKET_CELL) as f32 / w,
                    (y + TRINKET_CELL) as f32 / h,
                )
            }
            None => thing.uv(),
        };
        if mirrored {
            std::mem::swap(&mut u_left, &mut u_right);
        }
        let vertex = |position, uv| Vertex {
            position,
            uv,
            occlusion_enabled,
        };
        [
            vertex([left, top], [u_left, v_top]),
            vertex([right, top], [u_right, v_top]),
            vertex([right, bottom], [u_right, v_bottom]),
            vertex([left, top], [u_left, v_top]),
            vertex([right, bottom], [u_right, v_bottom]),
            vertex([left, bottom], [u_left, v_bottom]),
        ]
    }
}

/// `physical` rounded onto the grid of a drawable `render_divisor` window pixels to each of its own.
pub(super) fn snap_to(physical: f32, render_divisor: u32) -> f32 {
    let divisor = render_divisor as f32;
    (physical / divisor).round() * divisor
}

fn expanded_vertex_capacity(current: usize, required: usize) -> Option<usize> {
    (required > current).then(|| required.next_power_of_two())
}

fn surface_stalls_require_recovery(stalls: u8) -> bool {
    stalls >= SURFACE_RECOVERY_STALLS
}

/// Transparent composite alpha modes to try, most preferred first.
///
/// Overlay draws use `BlendState::ALPHA_BLENDING`, so the surface texture always ends up holding
/// premultiplied color regardless of platform; only the compositor's interpretation differs.
fn overlay_alpha_preference() -> &'static [wgpu::CompositeAlphaMode] {
    #[cfg(target_os = "windows")]
    {
        // DirectComposition composites `DXGI_ALPHA_MODE_PREMULTIPLIED` only. wgpu maps
        // `PostMultiplied` to `DXGI_ALPHA_MODE_STRAIGHT`, which DXGI does not support for
        // composition swap chains even though it is advertised, leaving creatures invisible.
        &[
            wgpu::CompositeAlphaMode::PreMultiplied,
            wgpu::CompositeAlphaMode::PostMultiplied,
            wgpu::CompositeAlphaMode::Inherit,
        ]
    }
    #[cfg(not(target_os = "windows"))]
    {
        // CAMetalLayer advertises `PostMultiplied` as its only transparent mode but composites it
        // as premultiplied, so it stays first on macOS.
        &[
            wgpu::CompositeAlphaMode::PostMultiplied,
            wgpu::CompositeAlphaMode::PreMultiplied,
            wgpu::CompositeAlphaMode::Inherit,
        ]
    }
}

fn overlay_gpu_instance() -> wgpu::Instance {
    #[cfg(target_os = "windows")]
    {
        // An HWND swap chain cannot retain per-pixel transparency while WS_EX_LAYERED is active.
        // DirectComposition can target a layered HWND, preserving both alpha and Windows' reliable
        // cross-process click-through behavior.
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::DX12;
        descriptor.backend_options.dx12.presentation_system =
            wgpu::Dx12SwapchainKind::DxgiFromVisual;
        wgpu::Instance::new(descriptor)
    }
    #[cfg(not(target_os = "windows"))]
    {
        wgpu::Instance::default()
    }
}

/// The drawable for a window of `layout` physical pixels drawn at `1 / divisor` resolution.
fn drawable_size(layout: PhysicalSize<u32>, divisor: u32) -> (u32, u32) {
    (
        layout.width.div_ceil(divisor).max(1),
        layout.height.div_ceil(divisor).max(1),
    )
}

/// How two companions standing `a` and `b` deep in the village are ordered when drawn: further
/// back first. The sort it is used in is stable, so companions as deep as each other keep colony
/// order, the visitor last, and whoever is drawn later is in front.
pub(crate) fn drawn_before(a: f32, b: f32) -> std::cmp::Ordering {
    b.total_cmp(&a)
}

/// Companions in the order the overlay draws them, back to front (see [`drawn_before`]): where
/// two overlap, the later one is the one the user can see, and is the one a click is for.
pub(crate) fn back_to_front<'a>(
    creatures: impl IntoIterator<Item = &'a Creature>,
) -> Vec<&'a Creature> {
    let mut order: Vec<&Creature> = creatures.into_iter().collect();
    order.sort_by(|a, b| drawn_before(a.state.depth, b.state.depth));
    order
}

/// Whether a companion is drawn from its set-back atlas, smaller: standing far enough back in the
/// village while the village is out. Its grab mask is read at the same size (see
/// `interaction::ProxyRuntimeState::set_back`), so the two always agree on where its body is.
pub(crate) fn drawn_set_back(depth: f32, village_out: bool) -> bool {
    village_out && depth >= formiga_core::SET_BACK_DEPTH
}

/// How many physical pixels each drawable pixel spans: 2, drawing at half the backing resolution,
/// only where the platform allows it and that loses nothing. Every talk bubble is drawn
/// [`TALK_DETAIL`] texture pixels to the art pixel, so halving must still leave each of those
/// texture pixels a whole drawable pixel: an art pixel has to span `2 * TALK_DETAIL` physical
/// pixels or more, or a bubble's finer strokes are thrown away.
pub(crate) fn render_divisor(half_allowed: bool, scale_factor: f32, display_scale: u8) -> u32 {
    if half_allowed
        && scale_factor >= 2.0
        && u32::from(display_scale).is_multiple_of(2 * TALK_DETAIL)
    {
        2
    } else {
        1
    }
}

/// The cells and overlay centres of what the village has put in a companion's paws in `frame` of
/// `clip`: the can, or whatever it picked, centred on `hands`, and then the water, centred on the
/// can's spout while the pour has it tipped over. Both are turned with the frame, so the water
/// still runs from the spout when it faces left.
fn village_held_cells(
    prop: VillageProp,
    clip: BodyClip,
    frame: u8,
    hands: (f32, f32),
    facing_right: bool,
    display_scale: u8,
) -> [Option<(u32, (f32, f32))>; 2] {
    let (sprite, water) = formiga_art::village_held(prop, clip, frame);
    let unit = f32::from(display_scale);
    let ahead = if facing_right { unit } else { -unit };
    [
        Some((ColonyObjectRenderer::prop_cell(sprite), hands)),
        water.map(|(x, y)| {
            (
                ColonyObjectRenderer::prop_cell(PropSprite::Water),
                (hands.0 + x as f32 * ahead, hands.1 + y as f32 * unit),
            )
        }),
    ]
}

#[cfg(test)]
mod tests;
