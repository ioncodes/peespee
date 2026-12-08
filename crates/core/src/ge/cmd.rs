use std::fmt;

#[chapa::bitfield(u32, order = lsb0)]
pub struct Command {
    #[bits(31..=24)]
    pub opcode: Opcode,

    // CMD_NOP, CMD_END, CMD_SIGNAL, CMD_FINISH
    #[bits(23..=0, overlay = "cmd_nop")]
    pub label: u32,

    // CMD_VADR
    #[bits(23..=0, overlay = "cmd_vadr")]
    pub vadr: u32,

    // CMD_IADR
    #[bits(23..=0, overlay = "cmd_iadr")]
    pub iadr: u32,

    // CMD_PRIM
    #[bits(18..=16, overlay = "cmd_prim")]
    pub prim: Primitive,
    #[bits(15..=0, overlay = "cmd_prim")]
    pub count: u16,

    // CMD_BEZIER, CMD_SPLINE
    #[bits(15..=8, overlay = "cmd_bezier")]
    pub vcount: u8,
    #[bits(7..=0, overlay = "cmd_bezier")]
    pub ucount: u8,

    // CMD_SPLINE
    #[bits(19..=18, overlay = "cmd_spline")]
    pub vf: KnotType,
    #[bits(17..=16, overlay = "cmd_spline")]
    pub uf: KnotType,

    // CMD_BBOX
    #[bits(7..=0, overlay = "cmd_bbox")]
    pub bbox_count: u8,

    // CMD_JUMP, CMD_BJUMP, CMD_CALL, CMD_OFFSET
    #[bits(23..=0, overlay = "cmd_jump")]
    pub addr: u32,

    // CMD_BASE, CMD_FBW, CMD_ZBW, CMD_TBW0-7, CMD_CBW
    #[bits(23..=16, overlay = "cmd_base")]
    pub base: u8,

    // CMD_VTYPE
    #[bits(23, overlay = "cmd_vtype")]
    pub tru: TransformMode,
    #[bits(20..=18, overlay = "cmd_vtype")]
    pub mc: u8,
    #[bits(16..=14, overlay = "cmd_vtype")]
    pub wc: u8,
    #[bits(12..=11, overlay = "cmd_vtype")]
    pub it: IndexType,
    #[bits(10..=9, overlay = "cmd_vtype")]
    pub wt: WeightType,
    #[bits(8..=7, overlay = "cmd_vtype")]
    pub vt: ModelCoordinateType,
    #[bits(6..=5, overlay = "cmd_vtype")]
    pub nt: NormalType,
    #[bits(4..=2, overlay = "cmd_vtype")]
    pub ct: VertexColorType,
    #[bits(1..=0, overlay = "cmd_vtype")]
    pub tt: TextureCoordinateType,

    // CMD_REGION1, CMD_SCISSOR1, CMD_XPOS1
    #[bits(19..=10, overlay = "cmd_region1")]
    pub sy1: u16,
    #[bits(9..=0, overlay = "cmd_region1")]
    pub sx1: u16,

    // CMD_REGION2, CMD_SCISSOR2, CMD_XPOS2
    #[bits(19..=10, overlay = "cmd_region2")]
    pub sy2: u16,
    #[bits(9..=0, overlay = "cmd_region2")]
    pub sx2: u16,

    // CMD_LTE
    #[bits(0, overlay = "cmd_lte")]
    pub lte: bool,

    // CMD_LE0-3
    #[bits(0, overlay = "cmd_le")]
    pub le: bool,

    // CMD_CLE
    #[bits(0, overlay = "cmd_cle")]
    pub cle: bool,

    // CMD_BCE
    #[bits(0, overlay = "cmd_bce")]
    pub bce: bool,

    // CMD_TME
    #[bits(0, overlay = "cmd_tme")]
    pub tme: bool,

    // CMD_FGE
    #[bits(0, overlay = "cmd_fge")]
    pub fge: bool,

    // CMD_DTE
    #[bits(0, overlay = "cmd_dte")]
    pub dte: bool,

    // CMD_ABE
    #[bits(0, overlay = "cmd_abe")]
    pub abe: bool,

    // CMD_ATE
    #[bits(0, overlay = "cmd_ate")]
    pub ate: bool,

    // CMD_ZTE
    #[bits(0, overlay = "cmd_zte")]
    pub zte: bool,

    // CMD_STE
    #[bits(0, overlay = "cmd_ste")]
    pub ste: bool,

    // CMD_AAE
    #[bits(0, overlay = "cmd_aae")]
    pub aae: bool,

    // CMD_PCE
    #[bits(0, overlay = "cmd_pce")]
    pub pce: bool,

    // CMD_CTE
    #[bits(0, overlay = "cmd_cte")]
    pub cte: bool,

    // CMD_LOE
    #[bits(0, overlay = "cmd_loe")]
    pub loe: bool,

    // CMD_BONEN
    #[bits(6..=0, overlay = "cmd_bonen")]
    pub bonen_num: u8,

    // CMD_BONED
    #[bits(23..=0, overlay = "cmd_boned")]
    pub bone: u32,

    // CMD_WEIGHT0-7
    #[bits(23..=0, overlay = "cmd_weight")]
    pub weight: u32,

    // CMD_DIVIDE
    #[bits(14..=8, overlay = "cmd_divide")]
    pub vdiv: u8,
    #[bits(6..=0, overlay = "cmd_divide")]
    pub udiv: u8,

    // CMD_PPM
    #[bits(1..=0, overlay = "cmd_ppm")]
    pub ppm: PatchPrimitive,

    // CMD_PFACE
    #[bits(0, overlay = "cmd_pface")]
    pub pface: PatchFace,

    // CMD_WORLDN, CMD_VIEWN, CMD_PROJN, CMD_TGENN
    #[bits(3..=0, overlay = "cmd_worldn")]
    pub num: u8,

    // CMD_WORLDD
    #[bits(23..=0, overlay = "cmd_worldd")]
    pub world: u32,

    // CMD_VIEWD
    #[bits(23..=0, overlay = "cmd_viewd")]
    pub view: u32,

    // CMD_PROJD
    #[bits(23..=0, overlay = "cmd_projd")]
    pub proj: u32,

    // CMD_TGEND
    #[bits(23..=0, overlay = "cmd_tgend")]
    pub texgen: u32,

    // CMD_SX
    #[bits(23..=0, overlay = "cmd_sx")]
    pub sx: u32,

    // CMD_SY
    #[bits(23..=0, overlay = "cmd_sy")]
    pub sy: u32,

    // CMD_SZ
    #[bits(23..=0, overlay = "cmd_sz")]
    pub sz: u32,

    // CMD_TX
    #[bits(23..=0, overlay = "cmd_tx")]
    pub tx: u32,

    // CMD_TY
    #[bits(23..=0, overlay = "cmd_ty")]
    pub ty: u32,

    // CMD_TZ
    #[bits(23..=0, overlay = "cmd_tz")]
    pub tz: u32,

    // CMD_SU
    #[bits(23..=0, overlay = "cmd_su")]
    pub su: u32,

    // CMD_SV
    #[bits(23..=0, overlay = "cmd_sv")]
    pub sv: u32,

    // CMD_TU
    #[bits(23..=0, overlay = "cmd_tu")]
    pub tu: u32,

    // CMD_TV
    #[bits(23..=0, overlay = "cmd_tv")]
    pub tv: u32,

    // CMD_OFFSETX
    #[bits(15..=0, overlay = "cmd_offsetx")]
    pub offx: u16,

    // CMD_OFFSETY
    #[bits(15..=0, overlay = "cmd_offsety")]
    pub offy: u16,

    // CMD_SHADE
    #[bits(0, overlay = "cmd_shade")]
    pub iip: ShadingMode,

    // CMD_NREV
    #[bits(0, overlay = "cmd_nrev")]
    pub nrev: bool,

    // CMD_MATERIAL
    #[bits(2, overlay = "cmd_material")]
    pub sc: bool,
    #[bits(1, overlay = "cmd_material")]
    pub dc: bool,
    #[bits(0, overlay = "cmd_material")]
    pub ac: bool,

    // CMD_MEC, CMD_MAC, CMD_MDC, CMD_MSC, CMD_AC, CMD_LAC0-3, CMD_LDC0-3, CMD_LSC0-3, CMD_TEC,
    // CMD_FC, CMD_CREF, CMD_FIXA, CMD_FIXB
    #[bits(23..=16, overlay = "cmd_mec")]
    pub b: u8,
    #[bits(15..=8, overlay = "cmd_mec")]
    pub g: u8,
    #[bits(7..=0, overlay = "cmd_mec")]
    pub r: u8,

    // CMD_MAA, CMD_AA
    #[bits(7..=0, overlay = "cmd_maa")]
    pub a: u8,

    // CMD_MK
    #[bits(23..=0, overlay = "cmd_mk")]
    pub k: u32,

    // CMD_LMODE
    #[bits(0, overlay = "cmd_lmode")]
    pub ssc: LightMode,

    // CMD_LTYPE0-3
    #[bits(9..=8, overlay = "cmd_ltype")]
    pub light_type: LightType,
    #[bits(1..=0, overlay = "cmd_ltype")]
    pub comp: LightComponents,

    // CMD_LX0-3
    #[bits(23..=0, overlay = "cmd_lx")]
    pub lx: u32,

    // CMD_LY0-3
    #[bits(23..=0, overlay = "cmd_ly")]
    pub ly: u32,

    // CMD_LZ0-3
    #[bits(23..=0, overlay = "cmd_lz")]
    pub lz: u32,

    // CMD_LDX0-3
    #[bits(23..=0, overlay = "cmd_ldx")]
    pub ldx: u32,

    // CMD_LDY0-3
    #[bits(23..=0, overlay = "cmd_ldy")]
    pub ldy: u32,

    // CMD_LDZ0-3
    #[bits(23..=0, overlay = "cmd_ldz")]
    pub ldz: u32,

    // CMD_LKA0-3
    #[bits(23..=0, overlay = "cmd_lka")]
    pub lka: u32,

    // CMD_LKB0-3
    #[bits(23..=0, overlay = "cmd_lkb")]
    pub lkb: u32,

    // CMD_LKC0-3
    #[bits(23..=0, overlay = "cmd_lkc")]
    pub lkc: u32,

    // CMD_LKS0-3
    #[bits(23..=0, overlay = "cmd_lks")]
    pub lks: u32,

    // CMD_LKO0-3
    #[bits(23..=0, overlay = "cmd_lko")]
    pub lko: u32,

    // CMD_CULL
    #[bits(0, overlay = "cmd_cull")]
    pub cis: CullingOrder,

    // CMD_FBP
    #[bits(23..=0, overlay = "cmd_fbp")]
    pub fbp: u32,

    // CMD_FBW
    #[bits(10..=0, overlay = "cmd_fbw")]
    pub fbw: u16,

    // CMD_ZBP
    #[bits(23..=0, overlay = "cmd_zbp")]
    pub zbp: u32,

    // CMD_ZBW
    #[bits(10..=0, overlay = "cmd_zbw")]
    pub zbw: u16,

    // CMD_TBP0-7
    #[bits(23..=0, overlay = "cmd_tbp")]
    pub tbp: u32,

    // CMD_TBW0-7
    #[bits(10..=0, overlay = "cmd_tbw")]
    pub tbw: u16,

    // CMD_CBP
    #[bits(23..=0, overlay = "cmd_cbp")]
    pub cbp: u32,

    // CMD_XBP1
    #[bits(23..=0, overlay = "cmd_xbp1")]
    pub xbp1: u32,

    // CMD_XBW1
    #[bits(23..=16, overlay = "cmd_xbw1")]
    pub base1: u8,
    #[bits(10..=0, overlay = "cmd_xbw1")]
    pub xbw1: u16,

    // CMD_XBP2
    #[bits(23..=0, overlay = "cmd_xbp2")]
    pub xbp2: u32,

    // CMD_XBW2
    #[bits(23..=16, overlay = "cmd_xbw2")]
    pub base2: u8,
    #[bits(10..=0, overlay = "cmd_xbw2")]
    pub xbw2: u16,

    // CMD_TSIZE0-7
    #[bits(11..=8, overlay = "cmd_tsize")]
    pub th: u8,
    #[bits(3..=0, overlay = "cmd_tsize")]
    pub tw: u8,

    // CMD_TMAP
    #[bits(9..=8, overlay = "cmd_tmap")]
    pub tmi: ProjectionMapping,
    #[bits(1..=0, overlay = "cmd_tmap")]
    pub tmn: TextureMapMode,

    // CMD_TSHADE
    #[bits(9..=8, overlay = "cmd_tshade")]
    pub v: u8,
    #[bits(1..=0, overlay = "cmd_tshade")]
    pub u: u8,

    // CMD_TMODE
    #[bits(18..=16, overlay = "cmd_tmode")]
    pub mxl: u8,
    #[bits(8, overlay = "cmd_tmode")]
    pub tmode_mc: bool,
    #[bits(0, overlay = "cmd_tmode")]
    pub hsm: TextureStorageMode,

    // CMD_TPF
    #[bits(8, overlay = "cmd_tpf")]
    pub ext: DxtExpansion,
    #[bits(3..=0, overlay = "cmd_tpf")]
    pub tpf: TexturePixelFormat,

    // CMD_CLOAD
    #[bits(5..=0, overlay = "cmd_cload")]
    pub np: u8,

    // CMD_CLUT
    #[bits(20..=16, overlay = "cmd_clut")]
    pub csa: u8,
    #[bits(15..=8, overlay = "cmd_clut")]
    pub msk: u8,
    #[bits(6..=2, overlay = "cmd_clut")]
    pub sft: u8,
    #[bits(1..=0, overlay = "cmd_clut")]
    pub cpf: ColorFormat,

    // CMD_TFILTER
    #[bits(8, overlay = "cmd_tfilter")]
    pub mag: MagnifyingFilter,
    #[bits(2..=0, overlay = "cmd_tfilter")]
    pub min: MinimizingFilter,

    // CMD_TWRAP
    #[bits(8, overlay = "cmd_twrap")]
    pub wmt: WrapMode,
    #[bits(0, overlay = "cmd_twrap")]
    pub wms: WrapMode,

    // CMD_TLEVEL
    #[bits(23..=16, overlay = "cmd_tlevel")]
    pub offl: i8,
    #[bits(1..=0, overlay = "cmd_tlevel")]
    pub lcm: TextureLevelMode,

    // CMD_TFUNC
    #[bits(16, overlay = "cmd_tfunc")]
    pub cd: bool,
    #[bits(8, overlay = "cmd_tfunc")]
    pub tcc: TextureColorComponents,
    #[bits(2..=0, overlay = "cmd_tfunc")]
    pub txf: TextureFunction,

    // CMD_FOG1
    #[bits(23..=0, overlay = "cmd_fog1")]
    pub fog1: u32,

    // CMD_FOG2
    #[bits(23..=0, overlay = "cmd_fog2")]
    pub fog2: u32,

    // CMD_TSLOPE
    #[bits(23..=0, overlay = "cmd_tslope")]
    pub tslope: u32,

    // CMD_FPF
    #[bits(1..=0, overlay = "cmd_fpf")]
    pub fpf: ColorFormat,

    // CMD_CMODE
    #[bits(10, overlay = "cmd_cmode")]
    pub zen: bool,
    #[bits(9, overlay = "cmd_cmode")]
    pub aen: bool,
    #[bits(8, overlay = "cmd_cmode")]
    pub cen: bool,
    #[bits(0, overlay = "cmd_cmode")]
    pub set: ClearMode,

    // CMD_MINZ
    #[bits(15..=0, overlay = "cmd_minz")]
    pub minz: u16,

    // CMD_MAXZ
    #[bits(15..=0, overlay = "cmd_maxz")]
    pub maxz: u16,

    // CMD_CTEST
    #[bits(1..=0, overlay = "cmd_ctest")]
    pub ctf: ColorTestFunction,

    // CMD_CMSK, CMD_PMSK1
    #[bits(23..=16, overlay = "cmd_cmsk")]
    pub bmsk: u8,
    #[bits(15..=8, overlay = "cmd_cmsk")]
    pub gmsk: u8,
    #[bits(7..=0, overlay = "cmd_cmsk")]
    pub rmsk: u8,

    // CMD_ATEST
    #[bits(23..=16, overlay = "cmd_atest")]
    pub amsk: u8,
    #[bits(15..=8, overlay = "cmd_atest")]
    pub aref: u8,
    #[bits(2..=0, overlay = "cmd_atest")]
    pub atf: TestFunction,

    // CMD_STEST
    #[bits(23..=16, overlay = "cmd_stest")]
    pub smsk: u8,
    #[bits(15..=8, overlay = "cmd_stest")]
    pub sref: u8,
    #[bits(2..=0, overlay = "cmd_stest")]
    pub stf: TestFunction,

    // CMD_SOP
    #[bits(18..=16, overlay = "cmd_sop")]
    pub zpass: StencilOperation,
    #[bits(10..=8, overlay = "cmd_sop")]
    pub zfail: StencilOperation,
    #[bits(2..=0, overlay = "cmd_sop")]
    pub sfail: StencilOperation,

    // CMD_ZTEST
    #[bits(2..=0, overlay = "cmd_ztest")]
    pub ztf: TestFunction,

    // CMD_BLEND
    #[bits(10..=8, overlay = "cmd_blend")]
    pub equ: BlendEquation,
    #[bits(7..=4, overlay = "cmd_blend")]
    pub blend_b: BlendFactorB,
    #[bits(3..=0, overlay = "cmd_blend")]
    pub blend_a: BlendFactorA,

    // CMD_DITH1
    #[bits(15..=12, overlay = "cmd_dith1")]
    pub dm03: i8,
    #[bits(11..=8, overlay = "cmd_dith1")]
    pub dm02: i8,
    #[bits(7..=4, overlay = "cmd_dith1")]
    pub dm01: i8,
    #[bits(3..=0, overlay = "cmd_dith1")]
    pub dm00: i8,

    // CMD_DITH2
    #[bits(15..=12, overlay = "cmd_dith2")]
    pub dm07: i8,
    #[bits(11..=8, overlay = "cmd_dith2")]
    pub dm06: i8,
    #[bits(7..=4, overlay = "cmd_dith2")]
    pub dm05: i8,
    #[bits(3..=0, overlay = "cmd_dith2")]
    pub dm04: i8,

    // CMD_DITH3
    #[bits(15..=12, overlay = "cmd_dith3")]
    pub dm11: i8,
    #[bits(11..=8, overlay = "cmd_dith3")]
    pub dm10: i8,
    #[bits(7..=4, overlay = "cmd_dith3")]
    pub dm09: i8,
    #[bits(3..=0, overlay = "cmd_dith3")]
    pub dm08: i8,

    // CMD_DITH4
    #[bits(15..=12, overlay = "cmd_dith4")]
    pub dm15: i8,
    #[bits(11..=8, overlay = "cmd_dith4")]
    pub dm14: i8,
    #[bits(7..=4, overlay = "cmd_dith4")]
    pub dm13: i8,
    #[bits(3..=0, overlay = "cmd_dith4")]
    pub dm12: i8,

    // CMD_LOP
    #[bits(3..=0, overlay = "cmd_lop")]
    pub lop: LogicalOperation,

    // CMD_ZMSK
    #[bits(0, overlay = "cmd_zmsk")]
    pub zmsk: bool,

    // CMD_PMSK2
    #[bits(7..=0, overlay = "cmd_pmsk2")]
    pub pmsk2_amsk: u8,

    // CMD_XSTART
    #[bits(0, overlay = "cmd_xstart")]
    pub xpf: TransferPixelFormat,

    // CMD_XSIZE
    #[bits(19..=10, overlay = "cmd_xsize")]
    pub height: u16,
    #[bits(9..=0, overlay = "cmd_xsize")]
    pub width: u16,
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let raw_opcode = ((self.raw() & Self::OPCODE_MASK) >> Self::OPCODE_SHIFT) as u8;
        let Ok(opcode) = Opcode::try_from(raw_opcode) else {
            return write!(f, "Command({:#010X})", self.raw());
        };

        let name = format!("{opcode:?}");
        let mut s = f.debug_struct(&name);
        match opcode {
            Opcode::NoOperation
            | Opcode::EndReading
            | Opcode::SignalInterrupt
            | Opcode::FinishDrawing => s.field("label", &self.label()),
            Opcode::SetVertexData => s.field("vadr", &self.vadr()),
            Opcode::SetIndexData => s.field("iadr", &self.iadr()),
            Opcode::DrawPrimitive => s.field("prim", &self.prim()).field("count", &self.count()),
            Opcode::DrawBezierSurface => s
                .field("vcount", &self.vcount())
                .field("ucount", &self.ucount()),
            Opcode::DrawSplineSurface => s
                .field("vf", &self.vf())
                .field("uf", &self.uf())
                .field("vcount", &self.vcount())
                .field("ucount", &self.ucount()),
            Opcode::SetBoundingBox => s.field("bbox_count", &self.bbox_count()),
            Opcode::Jump
            | Opcode::ConditionalJump
            | Opcode::ListCall
            | Opcode::SetOffsetAddress => s.field("addr", &self.addr()),
            Opcode::ListReturn
            | Opcode::SetOriginAddress
            | Opcode::TextureFlush
            | Opcode::TextureSynchronization => &mut s,
            Opcode::SetAddressBase | Opcode::SetClutBufferBaseAddress => {
                s.field("base", &self.base())
            }
            Opcode::SetVertexType => s
                .field("tru", &self.tru())
                .field("mc", &self.mc())
                .field("wc", &self.wc())
                .field("it", &self.it())
                .field("wt", &self.wt())
                .field("vt", &self.vt())
                .field("nt", &self.nt())
                .field("ct", &self.ct())
                .field("tt", &self.tt()),
            Opcode::SetDrawingRegion1
            | Opcode::SetScissoringArea1
            | Opcode::SetSourceBufferTransferPosition => {
                s.field("sy1", &self.sy1()).field("sx1", &self.sx1())
            }
            Opcode::SetDrawingRegion2
            | Opcode::SetScissoringArea2
            | Opcode::SetDestinationBufferTransferPosition => {
                s.field("sy2", &self.sy2()).field("sx2", &self.sx2())
            }
            Opcode::LightingEnable => s.field("lte", &self.lte()),
            Opcode::LightEnable0
            | Opcode::LightEnable1
            | Opcode::LightEnable2
            | Opcode::LightEnable3 => s.field("le", &self.le()),
            Opcode::ClippingEnable => s.field("cle", &self.cle()),
            Opcode::CullingEnable => s.field("bce", &self.bce()),
            Opcode::TextureEnable => s.field("tme", &self.tme()),
            Opcode::FogEnable => s.field("fge", &self.fge()),
            Opcode::DitherEnable => s.field("dte", &self.dte()),
            Opcode::AlphaBlendingEnable => s.field("abe", &self.abe()),
            Opcode::AlphaTestEnable => s.field("ate", &self.ate()),
            Opcode::DepthTestEnable => s.field("zte", &self.zte()),
            Opcode::StencilTestEnable => s.field("ste", &self.ste()),
            Opcode::AntialiasingEnable => s.field("aae", &self.aae()),
            Opcode::PatchCullingEnable => s.field("pce", &self.pce()),
            Opcode::ColorTestEnable => s.field("cte", &self.cte()),
            Opcode::LogicalOperationEnable => s.field("loe", &self.loe()),
            Opcode::SetBoneMatrixNumber => s.field("bonen_num", &self.bonen_num()),
            Opcode::SetBoneMatrixData => s.field("bone", &self.bone()),
            Opcode::SetVertexWeight0
            | Opcode::SetVertexWeight1
            | Opcode::SetVertexWeight2
            | Opcode::SetVertexWeight3
            | Opcode::SetVertexWeight4
            | Opcode::SetVertexWeight5
            | Opcode::SetVertexWeight6
            | Opcode::SetVertexWeight7 => s.field("weight", &self.weight()),
            Opcode::SetPatchDivisionCount => {
                s.field("vdiv", &self.vdiv()).field("udiv", &self.udiv())
            }
            Opcode::SetPatchPrimitive => s.field("ppm", &self.ppm()),
            Opcode::PatchFace => s.field("pface", &self.pface()),
            Opcode::SetWorldMatrixNumber
            | Opcode::SetViewMatrixNumber
            | Opcode::SetPerspectiveMatrixNumber
            | Opcode::SetTextureGenerationMatrixNumber => s.field("num", &self.num()),
            Opcode::SetWorldMatrixData => s.field("world", &self.world()),
            Opcode::SetViewMatrixData => s.field("view", &self.view()),
            Opcode::SetPerspectiveMatrixData => s.field("proj", &self.proj()),
            Opcode::TextureGenerationMatrixData => s.field("texgen", &self.texgen()),
            Opcode::SetViewportSx => s.field("sx", &self.sx()),
            Opcode::SetViewportSy => s.field("sy", &self.sy()),
            Opcode::SetViewportSz => s.field("sz", &self.sz()),
            Opcode::SetViewportTx => s.field("tx", &self.tx()),
            Opcode::SetViewportTy => s.field("ty", &self.ty()),
            Opcode::SetViewportTz => s.field("tz", &self.tz()),
            Opcode::SetTextureScaleU => s.field("su", &self.su()),
            Opcode::SetTextureScaleV => s.field("sv", &self.sv()),
            Opcode::SetTextureOffsetU => s.field("tu", &self.tu()),
            Opcode::SetTextureOffsetV => s.field("tv", &self.tv()),
            Opcode::SetScreenOffsetX => s.field("offx", &self.offx()),
            Opcode::SetScreenOffsetY => s.field("offy", &self.offy()),
            Opcode::SetShadingMode => s.field("iip", &self.iip()),
            Opcode::NormalReverse => s.field("nrev", &self.nrev()),
            Opcode::Material => s
                .field("sc", &self.sc())
                .field("dc", &self.dc())
                .field("ac", &self.ac()),
            Opcode::SetModelColorEmissive
            | Opcode::SetModelColorAmbient
            | Opcode::SetModelColorDiffuse
            | Opcode::SetModelColorSpecular
            | Opcode::SetAmbientLightColor
            | Opcode::SetLightColorAmbient0
            | Opcode::SetLightColorDiffuse0
            | Opcode::SetLightColorSpecular0
            | Opcode::SetLightColorAmbient1
            | Opcode::SetLightColorDiffuse1
            | Opcode::SetLightColorSpecular1
            | Opcode::SetLightColorAmbient2
            | Opcode::SetLightColorDiffuse2
            | Opcode::SetLightColorSpecular2
            | Opcode::SetLightColorAmbient3
            | Opcode::SetLightColorDiffuse3
            | Opcode::SetLightColorSpecular3
            | Opcode::SetTextureEnvironmentColor
            | Opcode::SetFogColor
            | Opcode::SetColorTestReference
            | Opcode::SetFixedColorA
            | Opcode::SetFixedColorB => s
                .field("b", &self.b())
                .field("g", &self.g())
                .field("r", &self.r()),
            Opcode::SetModelColorAlpha | Opcode::SetAmbientLightColorAlpha => {
                s.field("a", &self.a())
            }
            Opcode::SetModelSpecular => s.field("k", &self.k()),
            Opcode::SetLightMode => s.field("ssc", &self.ssc()),
            Opcode::SetLightType0
            | Opcode::SetLightType1
            | Opcode::SetLightType2
            | Opcode::SetLightType3 => s
                .field("light_type", &self.light_type())
                .field("comp", &self.comp()),
            Opcode::SetLightVectorX0
            | Opcode::SetLightVectorX1
            | Opcode::SetLightVectorX2
            | Opcode::SetLightVectorX3 => s.field("lx", &self.lx()),
            Opcode::SetLightVectorY0
            | Opcode::SetLightVectorY1
            | Opcode::SetLightVectorY2
            | Opcode::SetLightVectorY3 => s.field("ly", &self.ly()),
            Opcode::SetLightVectorZ0
            | Opcode::SetLightVectorZ1
            | Opcode::SetLightVectorZ2
            | Opcode::SetLightVectorZ3 => s.field("lz", &self.lz()),
            Opcode::SetLightDirectionX0
            | Opcode::SetLightDirectionX1
            | Opcode::SetLightDirectionX2
            | Opcode::SetLightDirectionX3 => s.field("ldx", &self.ldx()),
            Opcode::SetLightDirectionY0
            | Opcode::SetLightDirectionY1
            | Opcode::SetLightDirectionY2
            | Opcode::SetLightDirectionY3 => s.field("ldy", &self.ldy()),
            Opcode::SetLightDirectionZ0
            | Opcode::SetLightDirectionZ1
            | Opcode::SetLightDirectionZ2
            | Opcode::SetLightDirectionZ3 => s.field("ldz", &self.ldz()),
            Opcode::SetLightDistanceAttenuationFactorA0
            | Opcode::SetLightDistanceAttenuationFactorA1
            | Opcode::SetLightDistanceAttenuationFactorA2
            | Opcode::SetLightDistanceAttenuationFactorA3 => s.field("lka", &self.lka()),
            Opcode::SetLightDistanceAttenuationFactorB0
            | Opcode::SetLightDistanceAttenuationFactorB1
            | Opcode::SetLightDistanceAttenuationFactorB2
            | Opcode::SetLightDistanceAttenuationFactorB3 => s.field("lkb", &self.lkb()),
            Opcode::SetLightDistanceAttenuationFactorC0
            | Opcode::SetLightDistanceAttenuationFactorC1
            | Opcode::SetLightDistanceAttenuationFactorC2
            | Opcode::SetLightDistanceAttenuationFactorC3 => s.field("lkc", &self.lkc()),
            Opcode::SetLightConvergenceFactor0
            | Opcode::SetLightConvergenceFactor1
            | Opcode::SetLightConvergenceFactor2
            | Opcode::SetLightConvergenceFactor3 => s.field("lks", &self.lks()),
            Opcode::SetLightCutOffDotProductCoefficient0
            | Opcode::SetLightCutOffDotProductCoefficient1
            | Opcode::SetLightCutOffDotProductCoefficient2
            | Opcode::SetLightCutOffDotProductCoefficient3 => s.field("lko", &self.lko()),
            Opcode::CullingSurface => s.field("cis", &self.cis()),
            Opcode::SetFrameBufferBasePoint => s.field("fbp", &self.fbp()),
            Opcode::SetFrameBufferWidthBase => {
                s.field("base", &self.base()).field("fbw", &self.fbw())
            }
            Opcode::SetDepthBufferBasePoint => s.field("zbp", &self.zbp()),
            Opcode::SetDepthBufferWidthBase => {
                s.field("base", &self.base()).field("zbw", &self.zbw())
            }
            Opcode::SetTextureBufferBasePoint0
            | Opcode::SetTextureBufferBasePoint1
            | Opcode::SetTextureBufferBasePoint2
            | Opcode::SetTextureBufferBasePoint3
            | Opcode::SetTextureBufferBasePoint4
            | Opcode::SetTextureBufferBasePoint5
            | Opcode::SetTextureBufferBasePoint6
            | Opcode::SetTextureBufferBasePoint7 => s.field("tbp", &self.tbp()),
            Opcode::SetTextureBufferWidthBase0
            | Opcode::SetTextureBufferWidthBase1
            | Opcode::SetTextureBufferWidthBase2
            | Opcode::SetTextureBufferWidthBase3
            | Opcode::SetTextureBufferWidthBase4
            | Opcode::SetTextureBufferWidthBase5
            | Opcode::SetTextureBufferWidthBase6
            | Opcode::SetTextureBufferWidthBase7 => {
                s.field("base", &self.base()).field("tbw", &self.tbw())
            }
            Opcode::SetClutBufferBasePoint => s.field("cbp", &self.cbp()),
            Opcode::SetTransferBufferBasePointSource => s.field("xbp1", &self.xbp1()),
            Opcode::SetTransferBufferWidthBaseSource => {
                s.field("base1", &self.base1()).field("xbw1", &self.xbw1())
            }
            Opcode::SetTransferBufferBasePointDestination => s.field("xbp2", &self.xbp2()),
            Opcode::SetTransferBufferWidthDestination => {
                s.field("base2", &self.base2()).field("xbw2", &self.xbw2())
            }
            Opcode::SetTextureSize0
            | Opcode::SetTextureSize1
            | Opcode::SetTextureSize2
            | Opcode::SetTextureSize3
            | Opcode::SetTextureSize4
            | Opcode::SetTextureSize5
            | Opcode::SetTextureSize6
            | Opcode::SetTextureSize7 => s.field("th", &self.th()).field("tw", &self.tw()),
            Opcode::SetTextureMapMode => s.field("tmi", &self.tmi()).field("tmn", &self.tmn()),
            Opcode::SetShadeMapping => s.field("v", &self.v()).field("u", &self.u()),
            Opcode::SetTextureMode => s
                .field("mxl", &self.mxl())
                .field("tmode_mc", &self.tmode_mc())
                .field("hsm", &self.hsm()),
            Opcode::SetTexturePixelFormat => s.field("ext", &self.ext()).field("tpf", &self.tpf()),
            Opcode::ClutLoad => s.field("np", &self.np()),
            Opcode::SetClut => s
                .field("csa", &self.csa())
                .field("msk", &self.msk())
                .field("sft", &self.sft())
                .field("cpf", &self.cpf()),
            Opcode::SetTextureFilter => s.field("mag", &self.mag()).field("min", &self.min()),
            Opcode::SetTextureWrapMode => s.field("wmt", &self.wmt()).field("wms", &self.wms()),
            Opcode::SetTextureLevelMode => s.field("offl", &self.offl()).field("lcm", &self.lcm()),
            Opcode::SetTextureFunction => s
                .field("cd", &self.cd())
                .field("tcc", &self.tcc())
                .field("txf", &self.txf()),
            Opcode::SetFogParameter1 => s.field("fog1", &self.fog1()),
            Opcode::SetFogParameter2 => s.field("fog2", &self.fog2()),
            Opcode::SetTextureSlope => s.field("tslope", &self.tslope()),
            Opcode::SetFramePixelFormat => s.field("fpf", &self.fpf()),
            Opcode::SetClearMode => s
                .field("zen", &self.zen())
                .field("aen", &self.aen())
                .field("cen", &self.cen())
                .field("set", &self.set()),
            Opcode::SetDepthRangeMin => s.field("minz", &self.minz()),
            Opcode::SetDepthRangeMax => s.field("maxz", &self.maxz()),
            Opcode::SetColorTestParameter => s.field("ctf", &self.ctf()),
            Opcode::SetColorTestMask | Opcode::SetPlaneMask1 => s
                .field("bmsk", &self.bmsk())
                .field("gmsk", &self.gmsk())
                .field("rmsk", &self.rmsk()),
            Opcode::SetAlphaTestParameters => s
                .field("amsk", &self.amsk())
                .field("aref", &self.aref())
                .field("atf", &self.atf()),
            Opcode::SetStencilTestParameters => s
                .field("smsk", &self.smsk())
                .field("sref", &self.sref())
                .field("stf", &self.stf()),
            Opcode::SetStencilOperation => s
                .field("zpass", &self.zpass())
                .field("zfail", &self.zfail())
                .field("sfail", &self.sfail()),
            Opcode::SetDepthTestParameter => s.field("ztf", &self.ztf()),
            Opcode::SetAlphaBlendingParameters => s
                .field("equ", &self.equ())
                .field("blend_b", &self.blend_b())
                .field("blend_a", &self.blend_a()),
            Opcode::SetDitherCoefficients1 => s
                .field("dm03", &self.dm03())
                .field("dm02", &self.dm02())
                .field("dm01", &self.dm01())
                .field("dm00", &self.dm00()),
            Opcode::SetDitherCoefficients2 => s
                .field("dm07", &self.dm07())
                .field("dm06", &self.dm06())
                .field("dm05", &self.dm05())
                .field("dm04", &self.dm04()),
            Opcode::SetDitherCoefficients3 => s
                .field("dm11", &self.dm11())
                .field("dm10", &self.dm10())
                .field("dm09", &self.dm09())
                .field("dm08", &self.dm08()),
            Opcode::SetDitherCoefficients4 => s
                .field("dm15", &self.dm15())
                .field("dm14", &self.dm14())
                .field("dm13", &self.dm13())
                .field("dm12", &self.dm12()),
            Opcode::SetLogicalOperationParameter => s.field("lop", &self.lop()),
            Opcode::DepthMask => s.field("zmsk", &self.zmsk()),
            Opcode::SetPlaneMask2 => s.field("pmsk2_amsk", &self.pmsk2_amsk()),
            Opcode::InterBufferTransferStart => s.field("xpf", &self.xpf()),
            Opcode::SetTransferSize => s
                .field("height", &self.height())
                .field("width", &self.width()),
        };
        s.finish()
    }
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum Opcode {
    #[fallback]
    NoOperation = 0x00, // CMD_NOP
    SetVertexData = 0x01,                         // CMD_VADR
    SetIndexData = 0x02,                          // CMD_IADR
    DrawPrimitive = 0x04,                         // CMD_PRIM
    DrawBezierSurface = 0x05,                     // CMD_BEZIER
    DrawSplineSurface = 0x06,                     // CMD_SPLINE
    SetBoundingBox = 0x07,                        // CMD_BBOX
    Jump = 0x08,                                  // CMD_JUMP
    ConditionalJump = 0x09,                       // CMD_BJUMP
    ListCall = 0x0A,                              // CMD_CALL
    ListReturn = 0x0B,                            // CMD_RET
    EndReading = 0x0C,                            // CMD_END
    SignalInterrupt = 0x0E,                       // CMD_SIGNAL
    FinishDrawing = 0x0F,                         // CMD_FINISH
    SetAddressBase = 0x10,                        // CMD_BASE
    SetVertexType = 0x12,                         // CMD_VTYPE
    SetOffsetAddress = 0x13,                      // CMD_OFFSET
    SetOriginAddress = 0x14,                      // CMD_ORIGIN
    SetDrawingRegion1 = 0x15,                     // CMD_REGION1
    SetDrawingRegion2 = 0x16,                     // CMD_REGION2
    LightingEnable = 0x17,                        // CMD_LTE
    LightEnable0 = 0x18,                          // CMD_LE0
    LightEnable1 = 0x19,                          // CMD_LE1
    LightEnable2 = 0x1A,                          // CMD_LE2
    LightEnable3 = 0x1B,                          // CMD_LE3
    ClippingEnable = 0x1C,                        // CMD_CLE
    CullingEnable = 0x1D,                         // CMD_BCE
    TextureEnable = 0x1E,                         // CMD_TME
    FogEnable = 0x1F,                             // CMD_FGE
    DitherEnable = 0x20,                          // CMD_DTE
    AlphaBlendingEnable = 0x21,                   // CMD_ABE
    AlphaTestEnable = 0x22,                       // CMD_ATE
    DepthTestEnable = 0x23,                       // CMD_ZTE
    StencilTestEnable = 0x24,                     // CMD_STE
    AntialiasingEnable = 0x25,                    // CMD_AAE
    PatchCullingEnable = 0x26,                    // CMD_PCE
    ColorTestEnable = 0x27,                       // CMD_CTE
    LogicalOperationEnable = 0x28,                // CMD_LOE
    SetBoneMatrixNumber = 0x2A,                   // CMD_BONEN
    SetBoneMatrixData = 0x2B,                     // CMD_BONED
    SetVertexWeight0 = 0x2C,                      // CMD_WEIGHT0
    SetVertexWeight1 = 0x2D,                      // CMD_WEIGHT1
    SetVertexWeight2 = 0x2E,                      // CMD_WEIGHT2
    SetVertexWeight3 = 0x2F,                      // CMD_WEIGHT3
    SetVertexWeight4 = 0x30,                      // CMD_WEIGHT4
    SetVertexWeight5 = 0x31,                      // CMD_WEIGHT5
    SetVertexWeight6 = 0x32,                      // CMD_WEIGHT6
    SetVertexWeight7 = 0x33,                      // CMD_WEIGHT7
    SetPatchDivisionCount = 0x36,                 // CMD_DIVIDE
    SetPatchPrimitive = 0x37,                     // CMD_PPM
    PatchFace = 0x38,                             // CMD_PFACE
    SetWorldMatrixNumber = 0x3A,                  // CMD_WORLDN
    SetWorldMatrixData = 0x3B,                    // CMD_WORLDD
    SetViewMatrixNumber = 0x3C,                   // CMD_VIEWN
    SetViewMatrixData = 0x3D,                     // CMD_VIEWD
    SetPerspectiveMatrixNumber = 0x3E,            // CMD_PROJN
    SetPerspectiveMatrixData = 0x3F,              // CMD_PROJD
    SetTextureGenerationMatrixNumber = 0x40,      // CMD_TGENN
    TextureGenerationMatrixData = 0x41,           // CMD_TGEND
    SetViewportSx = 0x42,                         // CMD_SX
    SetViewportSy = 0x43,                         // CMD_SY
    SetViewportSz = 0x44,                         // CMD_SZ
    SetViewportTx = 0x45,                         // CMD_TX
    SetViewportTy = 0x46,                         // CMD_TY
    SetViewportTz = 0x47,                         // CMD_TZ
    SetTextureScaleU = 0x48,                      // CMD_SU
    SetTextureScaleV = 0x49,                      // CMD_SV
    SetTextureOffsetU = 0x4A,                     // CMD_TU
    SetTextureOffsetV = 0x4B,                     // CMD_TV
    SetScreenOffsetX = 0x4C,                      // CMD_OFFSETX
    SetScreenOffsetY = 0x4D,                      // CMD_OFFSETY
    SetShadingMode = 0x50,                        // CMD_SHADE
    NormalReverse = 0x51,                         // CMD_NREV
    Material = 0x53,                              // CMD_MATERIAL
    SetModelColorEmissive = 0x54,                 // CMD_MEC
    SetModelColorAmbient = 0x55,                  // CMD_MAC
    SetModelColorDiffuse = 0x56,                  // CMD_MDC
    SetModelColorSpecular = 0x57,                 // CMD_MSC
    SetModelColorAlpha = 0x58,                    // CMD_MAA
    SetModelSpecular = 0x5B,                      // CMD_MK
    SetAmbientLightColor = 0x5C,                  // CMD_AC
    SetAmbientLightColorAlpha = 0x5D,             // CMD_AA
    SetLightMode = 0x5E,                          // CMD_LMODE
    SetLightType0 = 0x5F,                         // CMD_LTYPE0
    SetLightType1 = 0x60,                         // CMD_LTYPE1
    SetLightType2 = 0x61,                         // CMD_LTYPE2
    SetLightType3 = 0x62,                         // CMD_LTYPE3
    SetLightVectorX0 = 0x63,                      // CMD_LX0
    SetLightVectorY0 = 0x64,                      // CMD_LY0
    SetLightVectorZ0 = 0x65,                      // CMD_LZ0
    SetLightVectorX1 = 0x66,                      // CMD_LX1
    SetLightVectorY1 = 0x67,                      // CMD_LY1
    SetLightVectorZ1 = 0x68,                      // CMD_LZ1
    SetLightVectorX2 = 0x69,                      // CMD_LX2
    SetLightVectorY2 = 0x6A,                      // CMD_LY2
    SetLightVectorZ2 = 0x6B,                      // CMD_LZ2
    SetLightVectorX3 = 0x6C,                      // CMD_LX3
    SetLightVectorY3 = 0x6D,                      // CMD_LY3
    SetLightVectorZ3 = 0x6E,                      // CMD_LZ3
    SetLightDirectionX0 = 0x6F,                   // CMD_LDX0
    SetLightDirectionY0 = 0x70,                   // CMD_LDY0
    SetLightDirectionZ0 = 0x71,                   // CMD_LDZ0
    SetLightDirectionX1 = 0x72,                   // CMD_LDX1
    SetLightDirectionY1 = 0x73,                   // CMD_LDY1
    SetLightDirectionZ1 = 0x74,                   // CMD_LDZ1
    SetLightDirectionX2 = 0x75,                   // CMD_LDX2
    SetLightDirectionY2 = 0x76,                   // CMD_LDY2
    SetLightDirectionZ2 = 0x77,                   // CMD_LDZ2
    SetLightDirectionX3 = 0x78,                   // CMD_LDX3
    SetLightDirectionY3 = 0x79,                   // CMD_LDY3
    SetLightDirectionZ3 = 0x7A,                   // CMD_LDZ3
    SetLightDistanceAttenuationFactorA0 = 0x7B,   // CMD_LKA0
    SetLightDistanceAttenuationFactorB0 = 0x7C,   // CMD_LKB0
    SetLightDistanceAttenuationFactorC0 = 0x7D,   // CMD_LKC0
    SetLightDistanceAttenuationFactorA1 = 0x7E,   // CMD_LKA1
    SetLightDistanceAttenuationFactorB1 = 0x7F,   // CMD_LKB1
    SetLightDistanceAttenuationFactorC1 = 0x80,   // CMD_LKC1
    SetLightDistanceAttenuationFactorA2 = 0x81,   // CMD_LKA2
    SetLightDistanceAttenuationFactorB2 = 0x82,   // CMD_LKB2
    SetLightDistanceAttenuationFactorC2 = 0x83,   // CMD_LKC2
    SetLightDistanceAttenuationFactorA3 = 0x84,   // CMD_LKA3
    SetLightDistanceAttenuationFactorB3 = 0x85,   // CMD_LKB3
    SetLightDistanceAttenuationFactorC3 = 0x86,   // CMD_LKC3
    SetLightConvergenceFactor0 = 0x87,            // CMD_LKS0
    SetLightConvergenceFactor1 = 0x88,            // CMD_LKS1
    SetLightConvergenceFactor2 = 0x89,            // CMD_LKS2
    SetLightConvergenceFactor3 = 0x8A,            // CMD_LKS3
    SetLightCutOffDotProductCoefficient0 = 0x8B,  // CMD_LKO0
    SetLightCutOffDotProductCoefficient1 = 0x8C,  // CMD_LKO1
    SetLightCutOffDotProductCoefficient2 = 0x8D,  // CMD_LKO2
    SetLightCutOffDotProductCoefficient3 = 0x8E,  // CMD_LKO3
    SetLightColorAmbient0 = 0x8F,                 // CMD_LAC0
    SetLightColorDiffuse0 = 0x90,                 // CMD_LDC0
    SetLightColorSpecular0 = 0x91,                // CMD_LSC0
    SetLightColorAmbient1 = 0x92,                 // CMD_LAC1
    SetLightColorDiffuse1 = 0x93,                 // CMD_LDC1
    SetLightColorSpecular1 = 0x94,                // CMD_LSC1
    SetLightColorAmbient2 = 0x95,                 // CMD_LAC2
    SetLightColorDiffuse2 = 0x96,                 // CMD_LDC2
    SetLightColorSpecular2 = 0x97,                // CMD_LSC2
    SetLightColorAmbient3 = 0x98,                 // CMD_LAC3
    SetLightColorDiffuse3 = 0x99,                 // CMD_LDC3
    SetLightColorSpecular3 = 0x9A,                // CMD_LSC3
    CullingSurface = 0x9B,                        // CMD_CULL
    SetFrameBufferBasePoint = 0x9C,               // CMD_FBP
    SetFrameBufferWidthBase = 0x9D,               // CMD_FBW
    SetDepthBufferBasePoint = 0x9E,               // CMD_ZBP
    SetDepthBufferWidthBase = 0x9F,               // CMD_ZBW
    SetTextureBufferBasePoint0 = 0xA0,            // CMD_TBP0
    SetTextureBufferBasePoint1 = 0xA1,            // CMD_TBP1
    SetTextureBufferBasePoint2 = 0xA2,            // CMD_TBP2
    SetTextureBufferBasePoint3 = 0xA3,            // CMD_TBP3
    SetTextureBufferBasePoint4 = 0xA4,            // CMD_TBP4
    SetTextureBufferBasePoint5 = 0xA5,            // CMD_TBP5
    SetTextureBufferBasePoint6 = 0xA6,            // CMD_TBP6
    SetTextureBufferBasePoint7 = 0xA7,            // CMD_TBP7
    SetTextureBufferWidthBase0 = 0xA8,            // CMD_TBW0
    SetTextureBufferWidthBase1 = 0xA9,            // CMD_TBW1
    SetTextureBufferWidthBase2 = 0xAA,            // CMD_TBW2
    SetTextureBufferWidthBase3 = 0xAB,            // CMD_TBW3
    SetTextureBufferWidthBase4 = 0xAC,            // CMD_TBW4
    SetTextureBufferWidthBase5 = 0xAD,            // CMD_TBW5
    SetTextureBufferWidthBase6 = 0xAE,            // CMD_TBW6
    SetTextureBufferWidthBase7 = 0xAF,            // CMD_TBW7
    SetClutBufferBasePoint = 0xB0,                // CMD_CBP
    SetClutBufferBaseAddress = 0xB1,              // CMD_CBW
    SetTransferBufferBasePointSource = 0xB2,      // CMD_XBP1
    SetTransferBufferWidthBaseSource = 0xB3,      // CMD_XBW1
    SetTransferBufferBasePointDestination = 0xB4, // CMD_XBP2
    SetTransferBufferWidthDestination = 0xB5,     // CMD_XBW2
    SetTextureSize0 = 0xB8,                       // CMD_TSIZE0
    SetTextureSize1 = 0xB9,                       // CMD_TSIZE1
    SetTextureSize2 = 0xBA,                       // CMD_TSIZE2
    SetTextureSize3 = 0xBB,                       // CMD_TSIZE3
    SetTextureSize4 = 0xBC,                       // CMD_TSIZE4
    SetTextureSize5 = 0xBD,                       // CMD_TSIZE5
    SetTextureSize6 = 0xBE,                       // CMD_TSIZE6
    SetTextureSize7 = 0xBF,                       // CMD_TSIZE7
    SetTextureMapMode = 0xC0,                     // CMD_TMAP
    SetShadeMapping = 0xC1,                       // CMD_TSHADE
    SetTextureMode = 0xC2,                        // CMD_TMODE
    SetTexturePixelFormat = 0xC3,                 // CMD_TPF
    ClutLoad = 0xC4,                              // CMD_CLOAD
    SetClut = 0xC5,                               // CMD_CLUT
    SetTextureFilter = 0xC6,                      // CMD_TFILTER
    SetTextureWrapMode = 0xC7,                    // CMD_TWRAP
    SetTextureLevelMode = 0xC8,                   // CMD_TLEVEL
    SetTextureFunction = 0xC9,                    // CMD_TFUNC
    SetTextureEnvironmentColor = 0xCA,            // CMD_TEC
    TextureFlush = 0xCB,                          // CMD_TFLUSH
    TextureSynchronization = 0xCC,                // CMD_TSYNC
    SetFogParameter1 = 0xCD,                      // CMD_FOG1
    SetFogParameter2 = 0xCE,                      // CMD_FOG2
    SetFogColor = 0xCF,                           // CMD_FC
    SetTextureSlope = 0xD0,                       // CMD_TSLOPE
    SetFramePixelFormat = 0xD2,                   // CMD_FPF
    SetClearMode = 0xD3,                          // CMD_CMODE
    SetScissoringArea1 = 0xD4,                    // CMD_SCISSOR1
    SetScissoringArea2 = 0xD5,                    // CMD_SCISSOR2
    SetDepthRangeMin = 0xD6,                      // CMD_MINZ
    SetDepthRangeMax = 0xD7,                      // CMD_MAXZ
    SetColorTestParameter = 0xD8,                 // CMD_CTEST
    SetColorTestReference = 0xD9,                 // CMD_CREF
    SetColorTestMask = 0xDA,                      // CMD_CMSK
    SetAlphaTestParameters = 0xDB,                // CMD_ATEST
    SetStencilTestParameters = 0xDC,              // CMD_STEST
    SetStencilOperation = 0xDD,                   // CMD_SOP
    SetDepthTestParameter = 0xDE,                 // CMD_ZTEST
    SetAlphaBlendingParameters = 0xDF,            // CMD_BLEND
    SetFixedColorA = 0xE0,                        // CMD_FIXA
    SetFixedColorB = 0xE1,                        // CMD_FIXB
    SetDitherCoefficients1 = 0xE2,                // CMD_DITH1
    SetDitherCoefficients2 = 0xE3,                // CMD_DITH2
    SetDitherCoefficients3 = 0xE4,                // CMD_DITH3
    SetDitherCoefficients4 = 0xE5,                // CMD_DITH4
    SetLogicalOperationParameter = 0xE6,          // CMD_LOP
    DepthMask = 0xE7,                             // CMD_ZMSK
    SetPlaneMask1 = 0xE8,                         // CMD_PMSK1
    SetPlaneMask2 = 0xE9,                         // CMD_PMSK2
    InterBufferTransferStart = 0xEA,              // CMD_XSTART
    SetSourceBufferTransferPosition = 0xEB,       // CMD_XPOS1
    SetDestinationBufferTransferPosition = 0xEC,  // CMD_XPOS2
    SetTransferSize = 0xEE,                       // CMD_XSIZE
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum Primitive {
    Points = 0b000,
    Lines = 0b001,
    LineStrip = 0b010,
    Triangles = 0b011,
    TriangleStrip = 0b100,
    TriangleFan = 0b101,
    Rectangles = 0b110,
    #[fallback]
    Reserved = 0b111,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum KnotType {
    #[fallback]
    CloseClose = 0b00,
    OpenClose = 0b01,
    CloseOpen = 0b10,
    OpenOpen = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TransformMode {
    #[fallback]
    Normal = 0,
    Through = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum IndexType {
    None = 0b00,
    Integer8 = 0b01,
    Integer16 = 0b10,
    #[fallback]
    Reserved = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum WeightType {
    #[fallback]
    None = 0b00,
    Fixed8 = 0b01,
    Fixed16 = 0b10,
    Float32 = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum ModelCoordinateType {
    #[fallback]
    Reserved = 0b00,
    Fixed8 = 0b01,
    Fixed16 = 0b10,
    Float32 = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum NormalType {
    #[fallback]
    None = 0b00,
    Fixed8 = 0b01,
    Fixed16 = 0b10,
    Float32 = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum VertexColorType {
    None = 0b000,
    #[fallback]
    Reserved = 0b001,
    Color5650 = 0b100,
    Color5551 = 0b101,
    Color4444 = 0b110,
    Color8888 = 0b111,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TextureCoordinateType {
    #[fallback]
    None = 0b00,
    Fixed8 = 0b01,
    Fixed16 = 0b10,
    Float32 = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum PatchPrimitive {
    Triangle = 0b00,
    Line = 0b01,
    Point = 0b10,
    #[fallback]
    Reserved = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum PatchFace {
    #[fallback]
    Clockwise = 0,
    Counterclockwise = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum ShadingMode {
    #[fallback]
    Flat = 0,
    Gouraud = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum LightMode {
    #[fallback]
    SingleColor = 0,
    SeparateSpecularColor = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum LightType {
    Directional = 0b00,
    Point = 0b01,
    Spotlight = 0b10,
    #[fallback]
    Reserved = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum LightComponents {
    Diffuse = 0b00,
    DiffuseSpecular = 0b01,
    PoweredDiffuseSpecular = 0b10,
    #[fallback]
    Reserved = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum CullingOrder {
    #[fallback]
    Counterclockwise = 0,
    Clockwise = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum ProjectionMapping {
    #[fallback]
    Coordinates = 0b00,
    TextureCoordinates = 0b01,
    NormalizedNormal = 0b10,
    NonNormalizedNormal = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TextureMapMode {
    Uv = 0b00,
    Projection = 0b01,
    Shade = 0b10,
    #[fallback]
    Reserved = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum TextureStorageMode {
    #[fallback]
    Normal = 0,
    Fast = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum DxtExpansion {
    #[fallback]
    Zero = 0,
    HighOrderBit = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum TexturePixelFormat {
    Color5650 = 0b0000,
    Color5551 = 0b0001,
    Color4444 = 0b0010,
    Color8888 = 0b0011,
    Index4 = 0b0100,
    Index8 = 0b0101,
    Index16 = 0b0110,
    Index32 = 0b0111,
    Dxt1 = 0b1000,
    Dxt3 = 0b1001,
    Dxt5 = 0b1010,
    #[fallback]
    Reserved = 0b1011,
}

impl TexturePixelFormat {
    pub fn bits_per_texel(&self) -> usize {
        match self {
            TexturePixelFormat::Color5650 => 16,
            TexturePixelFormat::Color5551 => 16,
            TexturePixelFormat::Color4444 => 16,
            TexturePixelFormat::Color8888 => 32,
            TexturePixelFormat::Index4 => 4,
            TexturePixelFormat::Index8 => 8,
            TexturePixelFormat::Index16 => 16,
            TexturePixelFormat::Index32 => 32,
            TexturePixelFormat::Dxt1 => 4,
            TexturePixelFormat::Dxt3 => 8,
            TexturePixelFormat::Dxt5 => 8,
            TexturePixelFormat::Reserved => {
                unimplemented!("unsupported texture pixel format Reserved")
            }
        }
    }
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum ColorFormat {
    #[fallback]
    Color5650 = 0b00,
    Color5551 = 0b01,
    Color4444 = 0b10,
    Color8888 = 0b11,
}

impl ColorFormat {
    pub fn expand(self, color: u16) -> [u8; 4] {
        match self {
            ColorFormat::Color5650 => PackedColor5650::from(color).rgba(),
            ColorFormat::Color5551 => PackedColor5551::from(color).rgba(),
            ColorFormat::Color4444 => PackedColor4444::from(color).rgba(),
            ColorFormat::Color8888 => unreachable!("8888 colors are 32 bits wide"),
        }
    }

    pub fn stencil_bits(self) -> u32 {
        match self {
            ColorFormat::Color5650 => 0,
            ColorFormat::Color5551 => 1,
            ColorFormat::Color4444 => 4,
            ColorFormat::Color8888 => 8,
        }
    }
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum MagnifyingFilter {
    #[fallback]
    Nearest = 0,
    Linear = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum MinimizingFilter {
    #[fallback]
    Nearest = 0b000,
    Linear = 0b001,
    NearestMipmapNearest = 0b100,
    LinearMipmapNearest = 0b101,
    NearestMipmapLinear = 0b110,
    LinearMipmapLinear = 0b111,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum WrapMode {
    #[fallback]
    Repeat = 0,
    Clamp = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TextureLevelMode {
    Variable1 = 0,
    Fixed = 1,
    Variable2 = 2,
    #[fallback]
    Reserved = 3,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TextureColorComponents {
    #[fallback]
    Rgb = 0,
    Rgba = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TextureFunction {
    Modulate = 0b000,
    Decal = 0b001,
    Blend = 0b010,
    Replace = 0b011,
    Add = 0b100,
    #[fallback]
    Reserved = 0b101,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum ClearMode {
    #[fallback]
    Normal = 0,
    Clear = 1,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum ColorTestFunction {
    #[fallback]
    Never = 0b00,
    Always = 0b01,
    Equal = 0b10,
    NotEqual = 0b11,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TestFunction {
    #[fallback]
    Never = 0b000,
    Always = 0b001,
    Equal = 0b010,
    NotEqual = 0b011,
    Less = 0b100,
    LessEqual = 0b101,
    Greater = 0b110,
    GreaterEqual = 0b111,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum StencilOperation {
    Keep = 0b000,
    Zero = 0b001,
    Replace = 0b010,
    Invert = 0b011,
    Increment = 0b100,
    Decrement = 0b101,
    #[fallback]
    Reserved = 0b110,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum BlendEquation {
    Add = 0b000,
    Subtract = 0b001,
    ReverseSubtract = 0b010,
    Min = 0b011,
    Max = 0b100,
    AbsoluteDifference = 0b101,
    #[fallback]
    Reserved = 0b110,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum BlendFactorA {
    DestinationColor = 0b0000,
    InverseDestinationColor = 0b0001,
    SourceAlpha = 0b0010,
    InverseSourceAlpha = 0b0011,
    DestinationAlpha = 0b0100,
    InverseDestinationAlpha = 0b0101,
    DoubleSourceAlpha = 0b0110,
    InverseDoubleSourceAlpha = 0b0111,
    DoubleDestinationAlpha = 0b1000,
    InverseDoubleDestinationAlpha = 0b1001,
    FixA = 0b1010,
    #[fallback]
    Reserved = 0b1011,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum BlendFactorB {
    SourceColor = 0b0000,
    InverseSourceColor = 0b0001,
    SourceAlpha = 0b0010,
    InverseSourceAlpha = 0b0011,
    DestinationAlpha = 0b0100,
    InverseDestinationAlpha = 0b0101,
    DoubleSourceAlpha = 0b0110,
    InverseDoubleSourceAlpha = 0b0111,
    DoubleDestinationAlpha = 0b1000,
    InverseDoubleDestinationAlpha = 0b1001,
    FixB = 0b1010,
    #[fallback]
    Reserved = 0b1011,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum LogicalOperation {
    #[fallback]
    Clear = 0b0000,
    And = 0b0001,
    AndReverse = 0b0010,
    Copy = 0b0011,
    AndInverted = 0b0100,
    Noop = 0b0101,
    Xor = 0b0110,
    Or = 0b0111,
    Nor = 0b1000,
    Equiv = 0b1001,
    Invert = 0b1010,
    OrReverse = 0b1011,
    CopyInverted = 0b1100,
    OrInverted = 0b1101,
    Nand = 0b1110,
    Set = 0b1111,
}

#[chapa::bitenum]
#[derive(Debug, PartialEq, Eq)]
pub enum TransferPixelFormat {
    #[fallback]
    Color16 = 0,
    Color32 = 1,
}

#[chapa::bitfield(u16, order = lsb0)]
pub struct PackedColor5650 {
    #[bits(4..=0)]
    pub r: u8,
    #[bits(10..=5)]
    pub g: u8,
    #[bits(15..=11)]
    pub b: u8,
}

impl PackedColor5650 {
    pub fn rgba(self) -> [u8; 4] {
        [
            widen(self.r(), 5),
            widen(self.g(), 6),
            widen(self.b(), 5),
            u8::MAX,
        ]
    }
}

#[chapa::bitfield(u16, order = lsb0)]
pub struct PackedColor5551 {
    #[bits(4..=0)]
    pub r: u8,
    #[bits(9..=5)]
    pub g: u8,
    #[bits(14..=10)]
    pub b: u8,
    #[bits(15)]
    pub a: bool,
}

impl PackedColor5551 {
    pub fn rgba(self) -> [u8; 4] {
        [
            widen(self.r(), 5),
            widen(self.g(), 5),
            widen(self.b(), 5),
            if self.a() { u8::MAX } else { 0 },
        ]
    }
}

#[chapa::bitfield(u16, order = lsb0)]
pub struct PackedColor4444 {
    #[bits(3..=0)]
    pub r: u8,
    #[bits(7..=4)]
    pub g: u8,
    #[bits(11..=8)]
    pub b: u8,
    #[bits(15..=12)]
    pub a: u8,
}

impl PackedColor4444 {
    pub fn rgba(self) -> [u8; 4] {
        [
            widen(self.r(), 4),
            widen(self.g(), 4),
            widen(self.b(), 4),
            widen(self.a(), 4),
        ]
    }
}

fn widen(value: u8, bits: u32) -> u8 {
    (value << (8 - bits)) | (value >> (2 * bits - 8))
}
