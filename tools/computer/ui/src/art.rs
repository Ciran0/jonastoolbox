//! The drawings of the scenes, as SVG fragments.
//!
//! Every part of `jt_computer_engine::parts` has one (checked by a test). Drawings use the
//! classes `c-…` (fills) and `l-…` (lines), whose colours are in `style/main.css`. They are
//! constants of the program, never anything typed by a user, so they can be inserted as raw
//! markup. Parts are drawn in the order of the list: large ones first, what lies on them
//! after.

/// The drawing of a part.
#[derive(Debug)]
pub struct PartArt {
    /// The id of the part.
    pub id: &'static str,
    /// What is clickable and highlighted: x, y, width, height.
    pub area: (f32, f32, f32, f32),
    /// The drawing.
    pub svg: &'static str,
}

/// The drawing of a scene.
#[derive(Debug)]
pub struct SceneArt {
    /// Width and height.
    pub size: (f32, f32),
    /// What is behind the parts and not clickable.
    pub back: &'static str,
    /// The parts.
    pub parts: &'static [PartArt],
}

impl SceneArt {
    /// The drawing of a part.
    pub fn part(&self, id: &str) -> Option<&'static PartArt> {
        self.parts.iter().find(|p| p.id == id)
    }
}

/// The drawing of a scene of the engine.
pub fn scene_art(id: &str) -> Option<&'static SceneArt> {
    Some(match id {
        "desk" => &DESK,
        "ports" => &PORTS,
        "inside" => &INSIDE,
        "desktop" => &DESKTOP,
        "explorer" => &EXPLORER,
        _ => return None,
    })
}

/// The plug of a cable, in a 120 × 80 box.
pub fn plug(cable: &str) -> Option<&'static str> {
    PLUGS
        .iter()
        .find(|(id, _)| *id == cable)
        .map(|(_, svg)| *svg)
}

static DESK: SceneArt = SceneArt {
    size: (900.0, 470.0),
    back: r#"<rect x="0" y="0" width="900" height="470" class="c-wall"/><rect x="24" y="104" width="232" height="8" rx="2" class="c-wood"/><rect x="24" y="396" width="712" height="12" rx="3" class="c-wood"/><rect x="44" y="408" width="14" height="62" class="c-wood2"/><rect x="702" y="408" width="14" height="62" class="c-wood2"/><rect x="746" y="310" width="146" height="8" rx="2" class="c-wood"/><rect x="746" y="396" width="146" height="10" rx="2" class="c-wood"/><rect x="746" y="318" width="8" height="152" class="c-wood2"/><rect x="884" y="318" width="8" height="152" class="c-wood2"/><path d="M160 330 q12 60 40 62" class="l-cable"/><rect x="170" y="430" width="104" height="7" rx="3" class="c-wood2"/>"#,
    parts: &[
        PartArt {
            id: "tower",
            area: (60.0, 160.0, 100.0, 240.0),
            svg: r#"<rect x="60" y="160" width="100" height="236" rx="8" class="c-dark"/><rect x="70" y="172" width="80" height="12" rx="3" class="c-mid"/><rect x="70" y="190" width="80" height="12" rx="3" class="c-mid"/><circle cx="110" cy="222" r="9" class="c-green"/><path d="M110 216 v6" class="l-dark"/><rect x="76" y="240" width="14" height="6" rx="1" class="c-blue"/><rect x="96" y="240" width="14" height="6" rx="1" class="c-blue"/><circle cx="124" cy="243" r="3" class="c-pink"/><circle cx="136" cy="243" r="3" class="c-green"/><rect x="76" y="262" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="276" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="290" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="304" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="318" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="332" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="346" width="68" height="5" rx="2" class="c-mid"/><rect x="76" y="360" width="68" height="5" rx="2" class="c-mid"/><rect x="66" y="394" width="18" height="6" class="c-mid"/><rect x="136" y="394" width="18" height="6" class="c-mid"/>"#,
        },
        PartArt {
            id: "router",
            area: (40.0, 52.0, 95.0, 53.0),
            svg: r#"<path d="M58 84 L50 54 M117 84 L125 54" class="l-metal"/><rect x="44" y="82" width="87" height="20" rx="6" class="c-white"/><circle cx="58" cy="92" r="2.5" class="c-green"/><circle cx="68" cy="92" r="2.5" class="c-green"/><circle cx="78" cy="92" r="2.5" class="c-yellow"/><path d="M78 74 q9 -9 18 0 M72 67 q15 -15 30 0" class="l-accent"/>"#,
        },
        PartArt {
            id: "external-drive",
            area: (155.0, 68.0, 80.0, 36.0),
            svg: r#"<rect x="155" y="70" width="80" height="32" rx="6" class="c-metal"/><rect x="163" y="78" width="40" height="5" rx="2" class="c-mid"/><circle cx="224" cy="90" r="3" class="c-blue"/><path d="M235 86 q14 2 12 16" class="l-dark"/>"#,
        },
        PartArt {
            id: "projector",
            area: (560.0, 8.0, 140.0, 72.0),
            svg: r#"<path d="M630 0 v24" class="l-metal"/><rect x="560" y="22" width="140" height="46" rx="10" class="c-white"/><circle cx="594" cy="45" r="17" class="c-dark"/><circle cx="594" cy="45" r="11" class="c-blue"/><circle cx="590" cy="41" r="3" class="c-white"/><rect x="630" y="34" width="54" height="4" rx="2" class="c-metal"/><rect x="630" y="43" width="54" height="4" rx="2" class="c-metal"/><rect x="630" y="52" width="54" height="4" rx="2" class="c-metal"/><rect x="576" y="68" width="14" height="8" class="c-metal"/><rect x="670" y="68" width="14" height="8" class="c-metal"/>"#,
        },
        PartArt {
            id: "monitor",
            area: (265.0, 128.0, 250.0, 202.0),
            svg: r#"<rect x="372" y="300" width="36" height="24" class="c-metal"/><rect x="335" y="320" width="110" height="9" rx="4" class="c-metal"/><rect x="265" y="128" width="250" height="172" rx="9" class="c-dark"/><rect x="274" y="137" width="232" height="150" rx="3" class="c-screen"/><path d="M274 250 l60 -50 45 38 50 -62 77 70 v41 h-232z" class="c-hill"/><circle cx="460" cy="170" r="13" class="c-yellow"/><circle cx="390" cy="294" r="2" class="c-green"/>"#,
        },
        PartArt {
            id: "webcam",
            area: (366.0, 104.0, 48.0, 26.0),
            svg: r#"<rect x="368" y="106" width="44" height="18" rx="9" class="c-mid"/><circle cx="390" cy="115" r="7" class="c-dark"/><circle cx="390" cy="115" r="3.5" class="c-blue"/><circle cx="404" cy="115" r="1.8" class="c-green"/><rect x="382" y="123" width="16" height="6" class="c-mid"/>"#,
        },
        PartArt {
            id: "keyboard",
            area: (278.0, 338.0, 224.0, 56.0),
            svg: r#"<rect x="278" y="338" width="224" height="56" rx="7" class="c-dark"/><rect x="288" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="305" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="322" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="339" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="356" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="373" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="390" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="407" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="424" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="441" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="458" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="475" y="346" width="14" height="8" rx="2" class="c-key"/><rect x="291" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="308" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="325" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="342" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="359" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="376" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="393" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="410" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="427" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="444" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="461" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="478" y="357" width="14" height="8" rx="2" class="c-key"/><rect x="294" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="311" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="328" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="345" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="362" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="379" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="396" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="413" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="430" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="447" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="464" y="368" width="14" height="8" rx="2" class="c-key"/><rect x="340" y="380" width="100" height="8" rx="2" class="c-key"/>"#,
        },
        PartArt {
            id: "mouse",
            area: (514.0, 338.0, 40.0, 56.0),
            svg: r#"<path d="M534 338 q-4 -14 -24 -18" class="l-dark"/><rect x="515" y="340" width="38" height="54" rx="18" class="c-white"/><path d="M534 340 v22 M515 362 h38" class="l-dark"/><rect x="531" y="346" width="6" height="12" rx="3" class="c-mid"/>"#,
        },
        PartArt {
            id: "speakers",
            area: (180.0, 250.0, 62.0, 146.0),
            svg: r#"<rect x="180" y="250" width="62" height="146" rx="7" class="c-dark"/><circle cx="211" cy="284" r="15" class="c-mid"/><circle cx="211" cy="284" r="6" class="c-light"/><circle cx="211" cy="342" r="24" class="c-mid"/><circle cx="211" cy="342" r="13" class="c-light"/><circle cx="211" cy="342" r="5" class="c-dark"/><circle cx="211" cy="383" r="2.5" class="c-green"/>"#,
        },
        PartArt {
            id: "headset",
            area: (768.0, 92.0, 100.0, 112.0),
            svg: r#"<path d="M818 84 v14" class="l-metal"/><path d="M780 160 v-18 a38 40 0 0 1 76 0 v18" class="l-thick"/><rect x="770" y="148" width="22" height="42" rx="9" class="c-accent"/><rect x="844" y="148" width="22" height="42" rx="9" class="c-accent"/><path d="M781 188 q2 16 26 12" class="l-dark2"/><rect x="804" y="194" width="18" height="8" rx="4" class="c-mid"/>"#,
        },
        PartArt {
            id: "microphone",
            area: (570.0, 232.0, 42.0, 164.0),
            svg: r#"<rect x="572" y="388" width="38" height="8" rx="4" class="c-metal"/><path d="M591 388 V296" class="l-metal"/><rect x="578" y="240" width="26" height="50" rx="13" class="c-dark"/><path d="M579 252 h24 M578 262 h26 M579 272 h24" class="l-metal"/><path d="M572 262 q0 34 19 34 q19 0 19 -34" class="l-metal"/>"#,
        },
        PartArt {
            id: "touchscreen",
            area: (628.0, 258.0, 104.0, 138.0),
            svg: r#"<path d="M700 390 l26 6 h-90 l20 -6z" class="c-metal"/><rect x="630" y="260" width="100" height="130" rx="10" class="c-dark"/><rect x="638" y="269" width="84" height="110" rx="3" class="c-screen"/><rect x="648" y="282" width="16" height="16" rx="4" class="c-green"/><rect x="672" y="282" width="16" height="16" rx="4" class="c-yellow"/><rect x="696" y="282" width="16" height="16" rx="4" class="c-pink"/><rect x="648" y="308" width="16" height="16" rx="4" class="c-blue"/><rect x="672" y="308" width="16" height="16" rx="4" class="c-purple"/><rect x="696" y="308" width="16" height="16" rx="4" class="c-accent"/><path d="M686 372 v-26 q0 -7 6 -7 t6 7 v10 l14 4 q5 2 4 8 l-3 12 h-20 l-12 -14 q5 -5 11 2" class="c-skin"/><circle cx="692" cy="338" r="10" class="l-accent"/>"#,
        },
        PartArt {
            id: "printer",
            area: (756.0, 236.0, 126.0, 74.0),
            svg: r#"<rect x="776" y="236" width="86" height="24" rx="2" class="c-white"/><rect x="756" y="254" width="126" height="48" rx="8" class="c-light"/><rect x="770" y="286" width="98" height="8" rx="2" class="c-dark"/><path d="M776 292 h86 l6 18 h-98z" class="c-white"/><circle cx="868" cy="266" r="3.5" class="c-green"/><rect x="770" y="262" width="30" height="8" rx="2" class="c-screen"/>"#,
        },
        PartArt {
            id: "scanner",
            area: (756.0, 344.0, 126.0, 52.0),
            svg: r#"<path d="M760 360 l16 -16 h100 l4 16z" class="c-metal"/><rect x="756" y="360" width="126" height="34" rx="6" class="c-light"/><path d="M764 367 h110" class="l-accent"/><circle cx="868" cy="383" r="3.5" class="c-blue"/><rect x="770" y="378" width="24" height="8" rx="2" class="c-screen"/>"#,
        },
        PartArt {
            id: "usb-stick",
            area: (184.0, 402.0, 68.0, 28.0),
            svg: r#"<rect x="184" y="405" width="46" height="22" rx="5" class="c-purple"/><rect x="230" y="409" width="20" height="14" rx="1" class="c-metal"/><rect x="236" y="412" width="4" height="3" class="c-dark"/><rect x="236" y="417" width="4" height="3" class="c-dark"/><circle cx="192" cy="416" r="3" class="c-dark"/>"#,
        },
    ],
};

static PORTS: SceneArt = SceneArt {
    size: (800.0, 420.0),
    back: r#"<rect x="0" y="0" width="800" height="420" class="c-wall"/><rect x="12" y="14" width="776" height="392" rx="12" class="c-case"/><rect x="44" y="32" width="732" height="106" rx="6" class="c-casedark"/><circle cx="290" cy="64" r="4" class="c-black"/><circle cx="306" cy="64" r="4" class="c-black"/><circle cx="322" cy="64" r="4" class="c-black"/><circle cx="338" cy="64" r="4" class="c-black"/><circle cx="354" cy="64" r="4" class="c-black"/><circle cx="370" cy="64" r="4" class="c-black"/><circle cx="386" cy="64" r="4" class="c-black"/><circle cx="402" cy="64" r="4" class="c-black"/><circle cx="418" cy="64" r="4" class="c-black"/><circle cx="434" cy="64" r="4" class="c-black"/><circle cx="450" cy="64" r="4" class="c-black"/><circle cx="466" cy="64" r="4" class="c-black"/><circle cx="482" cy="64" r="4" class="c-black"/><circle cx="498" cy="64" r="4" class="c-black"/><circle cx="514" cy="64" r="4" class="c-black"/><circle cx="530" cy="64" r="4" class="c-black"/><circle cx="546" cy="64" r="4" class="c-black"/><circle cx="562" cy="64" r="4" class="c-black"/><circle cx="578" cy="64" r="4" class="c-black"/><circle cx="594" cy="64" r="4" class="c-black"/><circle cx="610" cy="64" r="4" class="c-black"/><circle cx="626" cy="64" r="4" class="c-black"/><circle cx="642" cy="64" r="4" class="c-black"/><circle cx="658" cy="64" r="4" class="c-black"/><circle cx="674" cy="64" r="4" class="c-black"/><circle cx="690" cy="64" r="4" class="c-black"/><circle cx="706" cy="64" r="4" class="c-black"/><circle cx="722" cy="64" r="4" class="c-black"/><circle cx="738" cy="64" r="4" class="c-black"/><circle cx="754" cy="64" r="4" class="c-black"/><circle cx="290" cy="78" r="4" class="c-black"/><circle cx="306" cy="78" r="4" class="c-black"/><circle cx="322" cy="78" r="4" class="c-black"/><circle cx="338" cy="78" r="4" class="c-black"/><circle cx="354" cy="78" r="4" class="c-black"/><circle cx="370" cy="78" r="4" class="c-black"/><circle cx="386" cy="78" r="4" class="c-black"/><circle cx="402" cy="78" r="4" class="c-black"/><circle cx="418" cy="78" r="4" class="c-black"/><circle cx="434" cy="78" r="4" class="c-black"/><circle cx="450" cy="78" r="4" class="c-black"/><circle cx="466" cy="78" r="4" class="c-black"/><circle cx="482" cy="78" r="4" class="c-black"/><circle cx="498" cy="78" r="4" class="c-black"/><circle cx="514" cy="78" r="4" class="c-black"/><circle cx="530" cy="78" r="4" class="c-black"/><circle cx="546" cy="78" r="4" class="c-black"/><circle cx="562" cy="78" r="4" class="c-black"/><circle cx="578" cy="78" r="4" class="c-black"/><circle cx="594" cy="78" r="4" class="c-black"/><circle cx="610" cy="78" r="4" class="c-black"/><circle cx="626" cy="78" r="4" class="c-black"/><circle cx="642" cy="78" r="4" class="c-black"/><circle cx="658" cy="78" r="4" class="c-black"/><circle cx="674" cy="78" r="4" class="c-black"/><circle cx="690" cy="78" r="4" class="c-black"/><circle cx="706" cy="78" r="4" class="c-black"/><circle cx="722" cy="78" r="4" class="c-black"/><circle cx="738" cy="78" r="4" class="c-black"/><circle cx="754" cy="78" r="4" class="c-black"/><circle cx="290" cy="92" r="4" class="c-black"/><circle cx="306" cy="92" r="4" class="c-black"/><circle cx="322" cy="92" r="4" class="c-black"/><circle cx="338" cy="92" r="4" class="c-black"/><circle cx="354" cy="92" r="4" class="c-black"/><circle cx="370" cy="92" r="4" class="c-black"/><circle cx="386" cy="92" r="4" class="c-black"/><circle cx="402" cy="92" r="4" class="c-black"/><circle cx="418" cy="92" r="4" class="c-black"/><circle cx="434" cy="92" r="4" class="c-black"/><circle cx="450" cy="92" r="4" class="c-black"/><circle cx="466" cy="92" r="4" class="c-black"/><circle cx="482" cy="92" r="4" class="c-black"/><circle cx="498" cy="92" r="4" class="c-black"/><circle cx="514" cy="92" r="4" class="c-black"/><circle cx="530" cy="92" r="4" class="c-black"/><circle cx="546" cy="92" r="4" class="c-black"/><circle cx="562" cy="92" r="4" class="c-black"/><circle cx="578" cy="92" r="4" class="c-black"/><circle cx="594" cy="92" r="4" class="c-black"/><circle cx="610" cy="92" r="4" class="c-black"/><circle cx="626" cy="92" r="4" class="c-black"/><circle cx="642" cy="92" r="4" class="c-black"/><circle cx="658" cy="92" r="4" class="c-black"/><circle cx="674" cy="92" r="4" class="c-black"/><circle cx="690" cy="92" r="4" class="c-black"/><circle cx="706" cy="92" r="4" class="c-black"/><circle cx="722" cy="92" r="4" class="c-black"/><circle cx="738" cy="92" r="4" class="c-black"/><circle cx="754" cy="92" r="4" class="c-black"/><circle cx="290" cy="106" r="4" class="c-black"/><circle cx="306" cy="106" r="4" class="c-black"/><circle cx="322" cy="106" r="4" class="c-black"/><circle cx="338" cy="106" r="4" class="c-black"/><circle cx="354" cy="106" r="4" class="c-black"/><circle cx="370" cy="106" r="4" class="c-black"/><circle cx="386" cy="106" r="4" class="c-black"/><circle cx="402" cy="106" r="4" class="c-black"/><circle cx="418" cy="106" r="4" class="c-black"/><circle cx="434" cy="106" r="4" class="c-black"/><circle cx="450" cy="106" r="4" class="c-black"/><circle cx="466" cy="106" r="4" class="c-black"/><circle cx="482" cy="106" r="4" class="c-black"/><circle cx="498" cy="106" r="4" class="c-black"/><circle cx="514" cy="106" r="4" class="c-black"/><circle cx="530" cy="106" r="4" class="c-black"/><circle cx="546" cy="106" r="4" class="c-black"/><circle cx="562" cy="106" r="4" class="c-black"/><circle cx="578" cy="106" r="4" class="c-black"/><circle cx="594" cy="106" r="4" class="c-black"/><circle cx="610" cy="106" r="4" class="c-black"/><circle cx="626" cy="106" r="4" class="c-black"/><circle cx="642" cy="106" r="4" class="c-black"/><circle cx="658" cy="106" r="4" class="c-black"/><circle cx="674" cy="106" r="4" class="c-black"/><circle cx="690" cy="106" r="4" class="c-black"/><circle cx="706" cy="106" r="4" class="c-black"/><circle cx="722" cy="106" r="4" class="c-black"/><circle cx="738" cy="106" r="4" class="c-black"/><circle cx="754" cy="106" r="4" class="c-black"/><rect x="44" y="152" width="732" height="104" rx="6" class="c-casedark"/><rect x="44" y="296" width="732" height="88" rx="6" class="c-casedark"/><circle cx="28" cy="26" r="5" class="c-metal"/><circle cx="772" cy="26" r="5" class="c-metal"/><circle cx="28" cy="394" r="5" class="c-metal"/><circle cx="772" cy="394" r="5" class="c-metal"/><rect x="44" y="268" width="732" height="5" class="c-casedark"/><rect x="44" y="280" width="732" height="5" class="c-casedark"/>"#,
    parts: &[
        PartArt {
            id: "power-socket",
            area: (64.0, 46.0, 104.0, 78.0),
            svg: r#"<rect x="66" y="48" width="100" height="74" rx="8" class="c-dark"/><path d="M80 62 h72 v34 l-12 14 h-48 l-12 -14z" class="c-black"/><rect x="92" y="72" width="8" height="20" class="c-metal"/><rect x="112" y="66" width="8" height="20" class="c-metal"/><rect x="132" y="72" width="8" height="20" class="c-metal"/>"#,
        },
        PartArt {
            id: "power-switch",
            area: (192.0, 46.0, 54.0, 78.0),
            svg: r#"<rect x="194" y="48" width="50" height="74" rx="6" class="c-dark"/><rect x="202" y="58" width="34" height="54" rx="4" class="c-mid"/><path d="M219 66 v14" class="l-white"/><circle cx="219" cy="98" r="7" class="l-white"/>"#,
        },
        PartArt {
            id: "ps2",
            area: (62.0, 172.0, 64.0, 64.0),
            svg: r#"<circle cx="94" cy="204" r="30" class="c-metal"/><circle cx="94" cy="204" r="24" class="c-purple"/><rect x="88" y="184" width="12" height="9" class="c-dark"/><circle cx="80" cy="200" r="3" class="c-dark"/><circle cx="108" cy="200" r="3" class="c-dark"/><circle cx="82" cy="214" r="3" class="c-dark"/><circle cx="106" cy="214" r="3" class="c-dark"/><circle cx="90" cy="222" r="3" class="c-dark"/><circle cx="98" cy="222" r="3" class="c-dark"/>"#,
        },
        PartArt {
            id: "usb-a",
            area: (150.0, 170.0, 78.0, 70.0),
            svg: r#"<rect x="152" y="172" width="74" height="28" rx="3" class="c-metal"/><rect x="157" y="177" width="64" height="18" rx="1" class="c-black"/><rect x="161" y="179" width="56" height="7" class="c-mid"/><rect x="168" y="186" width="6" height="3" class="c-gold"/><rect x="181" y="186" width="6" height="3" class="c-gold"/><rect x="194" y="186" width="6" height="3" class="c-gold"/><rect x="207" y="186" width="6" height="3" class="c-gold"/><rect x="152" y="208" width="74" height="28" rx="3" class="c-metal"/><rect x="157" y="213" width="64" height="18" rx="1" class="c-black"/><rect x="161" y="215" width="56" height="7" class="c-mid"/><rect x="168" y="222" width="6" height="3" class="c-gold"/><rect x="181" y="222" width="6" height="3" class="c-gold"/><rect x="194" y="222" width="6" height="3" class="c-gold"/><rect x="207" y="222" width="6" height="3" class="c-gold"/>"#,
        },
        PartArt {
            id: "usb3",
            area: (246.0, 170.0, 78.0, 70.0),
            svg: r#"<rect x="248" y="172" width="74" height="28" rx="3" class="c-metal"/><rect x="253" y="177" width="64" height="18" rx="1" class="c-black"/><rect x="257" y="179" width="56" height="7" class="c-usb3"/><rect x="264" y="186" width="6" height="3" class="c-gold"/><rect x="277" y="186" width="6" height="3" class="c-gold"/><rect x="290" y="186" width="6" height="3" class="c-gold"/><rect x="303" y="186" width="6" height="3" class="c-gold"/><rect x="248" y="208" width="74" height="28" rx="3" class="c-metal"/><rect x="253" y="213" width="64" height="18" rx="1" class="c-black"/><rect x="257" y="215" width="56" height="7" class="c-usb3"/><rect x="264" y="222" width="6" height="3" class="c-gold"/><rect x="277" y="222" width="6" height="3" class="c-gold"/><rect x="290" y="222" width="6" height="3" class="c-gold"/><rect x="303" y="222" width="6" height="3" class="c-gold"/>"#,
        },
        PartArt {
            id: "usb-c",
            area: (344.0, 186.0, 62.0, 34.0),
            svg: r#"<rect x="346" y="188" width="58" height="30" rx="15" class="c-metal"/><rect x="352" y="194" width="46" height="18" rx="9" class="c-black"/><rect x="360" y="201" width="30" height="4" rx="2" class="c-gold"/>"#,
        },
        PartArt {
            id: "ethernet",
            area: (428.0, 166.0, 78.0, 76.0),
            svg: r#"<rect x="430" y="168" width="74" height="72" rx="3" class="c-metal"/><path d="M438 228 V190 h14 v-8 h30 v8 h14 v38z" class="c-black"/><rect x="446" y="220" width="3" height="9" class="c-gold"/><rect x="452" y="220" width="3" height="9" class="c-gold"/><rect x="458" y="220" width="3" height="9" class="c-gold"/><rect x="464" y="220" width="3" height="9" class="c-gold"/><rect x="470" y="220" width="3" height="9" class="c-gold"/><rect x="476" y="220" width="3" height="9" class="c-gold"/><rect x="482" y="220" width="3" height="9" class="c-gold"/><rect x="488" y="220" width="3" height="9" class="c-gold"/><rect x="434" y="172" width="12" height="7" rx="1" class="c-green"/><rect x="488" y="172" width="12" height="7" rx="1" class="c-yellow"/>"#,
        },
        PartArt {
            id: "antenna",
            area: (530.0, 178.0, 104.0, 54.0),
            svg: r#"<circle cx="556" cy="205" r="21" class="c-metal"/><circle cx="556" cy="205" r="15" class="c-gold"/><circle cx="556" cy="205" r="12" class="l-dark"/><circle cx="556" cy="205" r="4" class="c-dark"/><circle cx="608" cy="205" r="21" class="c-metal"/><circle cx="608" cy="205" r="15" class="c-gold"/><circle cx="608" cy="205" r="12" class="l-dark"/><circle cx="608" cy="205" r="4" class="c-dark"/>"#,
        },
        PartArt {
            id: "mic-in",
            area: (660.0, 180.0, 50.0, 50.0),
            svg: r#"<circle cx="685" cy="205" r="23" class="c-pink"/><circle cx="685" cy="205" r="10" class="c-black"/><circle cx="685" cy="205" r="13" class="l-metal"/>"#,
        },
        PartArt {
            id: "audio-out",
            area: (726.0, 180.0, 50.0, 50.0),
            svg: r#"<circle cx="751" cy="205" r="23" class="c-jackgreen"/><circle cx="751" cy="205" r="10" class="c-black"/><circle cx="751" cy="205" r="13" class="l-metal"/>"#,
        },
        PartArt {
            id: "hdmi",
            area: (70.0, 316.0, 104.0, 46.0),
            svg: r#"<path d="M72 318 h100 v24 l-12 18 h-76 l-12 -18z" class="c-metal"/><path d="M80 325 h84 v15 l-9 13 h-66 l-9 -13z" class="c-black"/><rect x="92" y="335" width="60" height="7" class="c-mid"/><rect x="95" y="342" width="4" height="3" class="c-gold"/><rect x="103" y="342" width="4" height="3" class="c-gold"/><rect x="111" y="342" width="4" height="3" class="c-gold"/><rect x="119" y="342" width="4" height="3" class="c-gold"/><rect x="127" y="342" width="4" height="3" class="c-gold"/><rect x="135" y="342" width="4" height="3" class="c-gold"/><rect x="143" y="342" width="4" height="3" class="c-gold"/>"#,
        },
        PartArt {
            id: "displayport",
            area: (204.0, 316.0, 104.0, 46.0),
            svg: r#"<path d="M206 318 h100 v42 h-84 l-16 -15z" class="c-metal"/><path d="M214 325 h84 v28 h-73 l-11 -11z" class="c-black"/><rect x="226" y="335" width="60" height="7" class="c-mid"/><rect x="229" y="342" width="4" height="3" class="c-gold"/><rect x="237" y="342" width="4" height="3" class="c-gold"/><rect x="245" y="342" width="4" height="3" class="c-gold"/><rect x="253" y="342" width="4" height="3" class="c-gold"/><rect x="261" y="342" width="4" height="3" class="c-gold"/><rect x="269" y="342" width="4" height="3" class="c-gold"/><rect x="277" y="342" width="4" height="3" class="c-gold"/>"#,
        },
        PartArt {
            id: "dvi",
            area: (338.0, 308.0, 178.0, 62.0),
            svg: r#"<rect x="340" y="310" width="174" height="58" rx="6" class="c-metal"/><circle cx="354" cy="339" r="7" class="c-gold"/><circle cx="500" cy="339" r="7" class="c-gold"/><path d="M372 318 h110 l-4 42 h-102z" class="c-white"/><circle cx="384" cy="327" r="2.4" class="c-dark"/><circle cx="394" cy="327" r="2.4" class="c-dark"/><circle cx="404" cy="327" r="2.4" class="c-dark"/><circle cx="414" cy="327" r="2.4" class="c-dark"/><circle cx="424" cy="327" r="2.4" class="c-dark"/><circle cx="434" cy="327" r="2.4" class="c-dark"/><circle cx="444" cy="327" r="2.4" class="c-dark"/><circle cx="384" cy="339" r="2.4" class="c-dark"/><circle cx="394" cy="339" r="2.4" class="c-dark"/><circle cx="404" cy="339" r="2.4" class="c-dark"/><circle cx="414" cy="339" r="2.4" class="c-dark"/><circle cx="424" cy="339" r="2.4" class="c-dark"/><circle cx="434" cy="339" r="2.4" class="c-dark"/><circle cx="444" cy="339" r="2.4" class="c-dark"/><circle cx="384" cy="351" r="2.4" class="c-dark"/><circle cx="394" cy="351" r="2.4" class="c-dark"/><circle cx="404" cy="351" r="2.4" class="c-dark"/><circle cx="414" cy="351" r="2.4" class="c-dark"/><circle cx="424" cy="351" r="2.4" class="c-dark"/><circle cx="434" cy="351" r="2.4" class="c-dark"/><circle cx="444" cy="351" r="2.4" class="c-dark"/><rect x="456" y="337" width="20" height="4" class="c-dark"/>"#,
        },
        PartArt {
            id: "vga",
            area: (546.0, 308.0, 158.0, 62.0),
            svg: r#"<rect x="548" y="310" width="154" height="58" rx="6" class="c-metal"/><circle cx="562" cy="339" r="7" class="c-gold"/><circle cx="688" cy="339" r="7" class="c-gold"/><path d="M578 318 h94 l-9 42 h-76z" class="c-vga"/><circle cx="594" cy="328" r="2.6" class="c-dark"/><circle cx="609" cy="328" r="2.6" class="c-dark"/><circle cx="624" cy="328" r="2.6" class="c-dark"/><circle cx="639" cy="328" r="2.6" class="c-dark"/><circle cx="654" cy="328" r="2.6" class="c-dark"/><circle cx="599" cy="339" r="2.6" class="c-dark"/><circle cx="614" cy="339" r="2.6" class="c-dark"/><circle cx="629" cy="339" r="2.6" class="c-dark"/><circle cx="644" cy="339" r="2.6" class="c-dark"/><circle cx="659" cy="339" r="2.6" class="c-dark"/><circle cx="592" cy="350" r="2.6" class="c-dark"/><circle cx="607" cy="350" r="2.6" class="c-dark"/><circle cx="622" cy="350" r="2.6" class="c-dark"/><circle cx="637" cy="350" r="2.6" class="c-dark"/><circle cx="652" cy="350" r="2.6" class="c-dark"/>"#,
        },
    ],
};

static INSIDE: SceneArt = SceneArt {
    size: (800.0, 520.0),
    back: r#"<rect x="0" y="0" width="800" height="520" class="c-wall"/>"#,
    parts: &[
        PartArt {
            id: "case",
            area: (16.0, 12.0, 768.0, 496.0),
            svg: r#"<rect x="16" y="12" width="768" height="496" rx="10" class="c-case"/><rect x="30" y="26" width="740" height="468" rx="6" class="c-casedark"/><circle cx="23" cy="19" r="4" class="c-metal"/><circle cx="777" cy="19" r="4" class="c-metal"/><circle cx="23" cy="501" r="4" class="c-metal"/><circle cx="777" cy="501" r="4" class="c-metal"/><rect x="754" y="40" width="10" height="440" class="c-case"/>"#,
        },
        PartArt {
            id: "motherboard",
            area: (200.0, 46.0, 366.0, 338.0),
            svg: r#"<rect x="200" y="46" width="366" height="338" rx="6" class="c-pcb"/><path d="M215 100 h60 l20 20 v60" class="l-trace"/><path d="M215 112 h54 l16 16 v70" class="l-trace"/><path d="M300 370 v-40 l30 -30" class="l-trace"/><path d="M312 370 v-34 l30 -30" class="l-trace"/><path d="M470 370 v-50 l-20 -20" class="l-trace"/><path d="M540 280 h-50 l-20 20" class="l-trace"/><path d="M230 210 h40 l12 12" class="l-trace"/><rect x="206" y="54" width="44" height="100" rx="3" class="c-metal"/><rect x="262" y="56" width="120" height="26" rx="3" class="c-metal"/><rect x="462" y="318" width="48" height="48" rx="4" class="c-metal"/><rect x="262" y="190" width="7" height="7" class="c-gold"/><rect x="276" y="190" width="7" height="7" class="c-gold"/><rect x="290" y="240" width="7" height="7" class="c-gold"/><rect x="540" y="200" width="7" height="7" class="c-gold"/><rect x="540" y="214" width="7" height="7" class="c-gold"/><rect x="410" y="300" width="7" height="7" class="c-gold"/><rect x="424" y="300" width="7" height="7" class="c-gold"/><circle cx="292" cy="96" r="5" class="c-metal"/><circle cx="306" cy="96" r="5" class="c-metal"/><circle cx="320" cy="96" r="5" class="c-metal"/><circle cx="334" cy="96" r="5" class="c-metal"/><circle cx="208" cy="376" r="4" class="c-gold"/><circle cx="558" cy="376" r="4" class="c-gold"/><circle cx="558" cy="54" r="4" class="c-gold"/>"#,
        },
        PartArt {
            id: "cpu",
            area: (318.0, 112.0, 84.0, 84.0),
            svg: r#"<rect x="318" y="112" width="84" height="84" rx="4" class="c-metal"/><rect x="326" y="120" width="68" height="68" rx="2" class="c-gold"/><rect x="333" y="127" width="54" height="54" rx="3" class="c-light"/><path d="M340 134 h14 M340 140 h24" class="l-dark"/><circle cx="380" cy="174" r="2.5" class="c-dark"/>"#,
        },
        PartArt {
            id: "ram",
            area: (424.0, 70.0, 56.0, 140.0),
            svg: r#"<rect x="426" y="70" width="22" height="140" rx="2" class="c-dark"/><rect x="430" y="78" width="14" height="124" rx="2" class="c-accent"/><rect x="432" y="84" width="10" height="16" rx="1" class="c-dark"/><rect x="432" y="108" width="10" height="16" rx="1" class="c-dark"/><rect x="432" y="132" width="10" height="16" rx="1" class="c-dark"/><rect x="432" y="156" width="10" height="16" rx="1" class="c-dark"/><rect x="432" y="180" width="10" height="16" rx="1" class="c-dark"/><rect x="456" y="70" width="22" height="140" rx="2" class="c-dark"/><rect x="460" y="78" width="14" height="124" rx="2" class="c-accent"/><rect x="462" y="84" width="10" height="16" rx="1" class="c-dark"/><rect x="462" y="108" width="10" height="16" rx="1" class="c-dark"/><rect x="462" y="132" width="10" height="16" rx="1" class="c-dark"/><rect x="462" y="156" width="10" height="16" rx="1" class="c-dark"/><rect x="462" y="180" width="10" height="16" rx="1" class="c-dark"/>"#,
        },
        PartArt {
            id: "power-connector",
            area: (524.0, 92.0, 34.0, 96.0),
            svg: r#"<path d="M541 100 C600 90 590 300 560 400 S300 470 250 440" class="l-bundle"/><rect x="526" y="94" width="30" height="92" rx="3" class="c-white"/><rect x="531" y="100" width="7" height="8" rx="1" class="c-dark"/><rect x="542" y="100" width="7" height="8" rx="1" class="c-dark"/><rect x="531" y="114" width="7" height="8" rx="1" class="c-dark"/><rect x="542" y="114" width="7" height="8" rx="1" class="c-dark"/><rect x="531" y="128" width="7" height="8" rx="1" class="c-dark"/><rect x="542" y="128" width="7" height="8" rx="1" class="c-dark"/><rect x="531" y="142" width="7" height="8" rx="1" class="c-dark"/><rect x="542" y="142" width="7" height="8" rx="1" class="c-dark"/><rect x="531" y="156" width="7" height="8" rx="1" class="c-dark"/><rect x="542" y="156" width="7" height="8" rx="1" class="c-dark"/><rect x="531" y="170" width="7" height="8" rx="1" class="c-dark"/><rect x="542" y="170" width="7" height="8" rx="1" class="c-dark"/>"#,
        },
        PartArt {
            id: "sata",
            area: (520.0, 226.0, 40.0, 54.0),
            svg: r#"<rect x="522" y="228" width="36" height="22" rx="2" class="c-red"/><path d="M528 236 h22 v6" class="l-dark"/><rect x="522" y="256" width="36" height="22" rx="2" class="c-red"/><path d="M528 264 h22 v6" class="l-dark"/>"#,
        },
        PartArt {
            id: "ssd",
            area: (300.0, 214.0, 118.0, 26.0),
            svg: r#"<rect x="300" y="214" width="118" height="26" rx="2" class="c-black"/><rect x="312" y="219" width="26" height="16" rx="1" class="c-mid"/><rect x="344" y="219" width="26" height="16" rx="1" class="c-mid"/><rect x="374" y="219" width="16" height="16" rx="1" class="c-blue"/><rect x="300" y="217" width="5" height="20" class="c-gold"/><circle cx="412" cy="227" r="5" class="c-gold"/>"#,
        },
        PartArt {
            id: "battery",
            area: (524.0, 290.0, 38.0, 38.0),
            svg: r#"<circle cx="543" cy="309" r="18" class="c-metal"/><circle cx="543" cy="309" r="13" class="c-light"/><path d="M537 309 h12 M543 303 v12" class="l-dark"/>"#,
        },
        PartArt {
            id: "gpu",
            area: (212.0, 254.0, 276.0, 62.0),
            svg: r#"<rect x="206" y="250" width="8" height="70" class="c-metal"/><rect x="212" y="254" width="276" height="58" rx="6" class="c-dark"/><circle cx="270" cy="283" r="23" class="c-mid"/><g class="pc-fan"><path d="M270 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(0 270 283)"/><path d="M270 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(60 270 283)"/><path d="M270 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(120 270 283)"/><path d="M270 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(180 270 283)"/><path d="M270 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(240 270 283)"/><path d="M270 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(300 270 283)"/></g><circle cx="270" cy="283" r="4.6000000000000005" class="c-dark"/><circle cx="350" cy="283" r="23" class="c-mid"/><g class="pc-fan"><path d="M350 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(0 350 283)"/><path d="M350 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(60 350 283)"/><path d="M350 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(120 350 283)"/><path d="M350 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(180 350 283)"/><path d="M350 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(240 350 283)"/><path d="M350 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(300 350 283)"/></g><circle cx="350" cy="283" r="4.6000000000000005" class="c-dark"/><circle cx="430" cy="283" r="23" class="c-mid"/><g class="pc-fan"><path d="M430 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(0 430 283)"/><path d="M430 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(60 430 283)"/><path d="M430 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(120 430 283)"/><path d="M430 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(180 430 283)"/><path d="M430 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(240 430 283)"/><path d="M430 283 q6 -17 17 -12 q-2 10 -17 12" class="c-light" transform="rotate(300 430 283)"/></g><circle cx="430" cy="283" r="4.6000000000000005" class="c-dark"/><rect x="240" y="312" width="110" height="5" class="c-gold"/>"#,
        },
        PartArt {
            id: "pcie",
            area: (226.0, 338.0, 190.0, 22.0),
            svg: r#"<rect x="226" y="338" width="190" height="20" rx="3" class="c-black"/><rect x="232" y="346" width="176" height="4" class="c-gold"/><rect x="290" y="340" width="5" height="16" class="c-black"/><rect x="412" y="342" width="10" height="12" rx="2" class="c-white"/>"#,
        },
        PartArt {
            id: "cooler",
            area: (602.0, 48.0, 136.0, 136.0),
            svg: r#"<rect x="604" y="50" width="132" height="132" rx="5" class="c-metal"/><rect x="608" y="54" width="3" height="124" class="c-light"/><rect x="617" y="54" width="3" height="124" class="c-light"/><rect x="626" y="54" width="3" height="124" class="c-light"/><rect x="635" y="54" width="3" height="124" class="c-light"/><rect x="644" y="54" width="3" height="124" class="c-light"/><rect x="653" y="54" width="3" height="124" class="c-light"/><rect x="662" y="54" width="3" height="124" class="c-light"/><rect x="671" y="54" width="3" height="124" class="c-light"/><rect x="680" y="54" width="3" height="124" class="c-light"/><rect x="689" y="54" width="3" height="124" class="c-light"/><rect x="698" y="54" width="3" height="124" class="c-light"/><rect x="707" y="54" width="3" height="124" class="c-light"/><rect x="716" y="54" width="3" height="124" class="c-light"/><rect x="725" y="54" width="3" height="124" class="c-light"/><circle cx="670" cy="116" r="54" class="c-mid"/><g class="pc-fan"><path d="M670 116 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(0 670 116)"/><path d="M670 116 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(60 670 116)"/><path d="M670 116 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(120 670 116)"/><path d="M670 116 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(180 670 116)"/><path d="M670 116 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(240 670 116)"/><path d="M670 116 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(300 670 116)"/></g><circle cx="670" cy="116" r="10.8" class="c-dark"/><circle cx="612" cy="58" r="3.5" class="c-dark"/><circle cx="728" cy="58" r="3.5" class="c-dark"/><circle cx="612" cy="174" r="3.5" class="c-dark"/><circle cx="728" cy="174" r="3.5" class="c-dark"/>"#,
        },
        PartArt {
            id: "fan",
            area: (44.0, 86.0, 128.0, 128.0),
            svg: r#"<rect x="46" y="88" width="124" height="124" rx="8" class="c-dark"/><circle cx="108" cy="150" r="54" class="c-mid"/><g class="pc-fan"><path d="M108 150 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(0 108 150)"/><path d="M108 150 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(60 108 150)"/><path d="M108 150 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(120 108 150)"/><path d="M108 150 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(180 108 150)"/><path d="M108 150 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(240 108 150)"/><path d="M108 150 q14 -40 39 -28 q-5 24 -39 28" class="c-light" transform="rotate(300 108 150)"/></g><circle cx="108" cy="150" r="10.8" class="c-dark"/><circle cx="56" cy="98" r="4" class="c-metal"/><circle cx="160" cy="98" r="4" class="c-metal"/><circle cx="56" cy="202" r="4" class="c-metal"/><circle cx="160" cy="202" r="4" class="c-metal"/>"#,
        },
        PartArt {
            id: "psu",
            area: (44.0, 398.0, 230.0, 92.0),
            svg: r#"<rect x="44" y="398" width="230" height="92" rx="4" class="c-black"/><circle cx="110" cy="444" r="36" class="c-dark"/><circle cx="110" cy="444" r="34" class="l-metal"/><circle cx="110" cy="444" r="24" class="l-metal"/><circle cx="110" cy="444" r="14" class="l-metal"/><circle cx="110" cy="444" r="5" class="l-metal"/><rect x="168" y="416" width="92" height="50" rx="3" class="c-yellow"/><path d="M222 420 l-20 24 h12 l-6 18 22 -26 h-12z" class="c-dark"/>"#,
        },
        PartArt {
            id: "hdd",
            area: (606.0, 356.0, 138.0, 112.0),
            svg: r#"<rect x="606" y="356" width="138" height="112" rx="6" class="c-metal"/><circle cx="662" cy="412" r="44" class="c-light"/><circle cx="662" cy="412" r="13" class="c-mid"/><circle cx="662" cy="412" r="5" class="c-dark"/><path d="M728 450 L674 420" class="l-thick"/><circle cx="728" cy="450" r="9" class="c-mid"/><circle cx="613" cy="363" r="3" class="c-dark"/><circle cx="737" cy="363" r="3" class="c-dark"/><circle cx="613" cy="461" r="3" class="c-dark"/><circle cx="737" cy="461" r="3" class="c-dark"/>"#,
        },
    ],
};

static DESKTOP: SceneArt = SceneArt {
    size: (800.0, 500.0),
    back: r#""#,
    parts: &[
        PartArt {
            id: "desktop",
            area: (0.0, 0.0, 800.0, 452.0),
            svg: r#"<rect x="0" y="0" width="800" height="452" class="c-sky"/><path d="M0 330 Q160 200 340 300 T800 240 V452 H0z" class="c-hill"/><path d="M0 400 Q260 290 480 380 T800 340 V452 H0z" class="c-hill2"/><circle cx="660" cy="90" r="34" class="c-moon"/>"#,
        },
        PartArt {
            id: "recycle-bin",
            area: (18.0, 14.0, 84.0, 82.0),
            svg: r#"<path d="M40 28 h40 l-5 44 h-30z" class="c-bin"/><path d="M40 28 h40" class="l-white"/><path d="M52 42 l8 -9 8 9 M68 50 l4 11 h-12 M50 61 l-3 -11 9 0" class="pc-recycle"/><text x="60" y="90" class="c-textw" text-anchor="middle" font-size="12">Corbeille</text>"#,
        },
        PartArt {
            id: "folder",
            area: (18.0, 108.0, 84.0, 80.0),
            svg: r#"<g transform="translate(34 114) scale(1)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="60" y="180" class="c-textw" text-anchor="middle" font-size="12">École</text>"#,
        },
        PartArt {
            id: "file",
            area: (18.0, 200.0, 84.0, 84.0),
            svg: r#"<path d="M41 204 h26 l12 12 v36 h-38z" class="c-white"/><path d="M67 204 v12 h12z" class="c-light"/><rect x="47" y="222" width="20" height="3" class="c-blue"/><rect x="47" y="229" width="26" height="3" class="c-blue"/><rect x="47" y="236" width="22" height="3" class="c-blue"/><rect x="47" y="243" width="26" height="3" class="c-blue"/><text x="60" y="278" class="c-textw" text-anchor="middle" font-size="12">lettre.docx</text>"#,
        },
        PartArt {
            id: "shortcut",
            area: (18.0, 296.0, 84.0, 84.0),
            svg: r#"<rect x="38" y="302" width="44" height="44" rx="10" class="c-accent"/><path d="M50 324 l8 8 14 -16" class="l-dark2"/><rect x="34" y="332" width="19" height="19" rx="3" class="c-white"/><path d="M38 347 q0 -9 9 -9 m-4 -4 l5 4 -5 5" class="l-blue"/><text x="60" y="372" class="c-textw" text-anchor="middle" font-size="12">Jeu</text>"#,
        },
        PartArt {
            id: "context-menu",
            area: (420.0, 96.0, 186.0, 166.0),
            svg: r#"<rect x="420" y="96" width="186" height="164" rx="8" class="c-win"/><rect x="434" y="110" width="15" height="15" rx="4" class="c-blue"/><rect x="460" y="114" width="80" height="7" rx="3" class="c-mid"/><rect x="434" y="139" width="15" height="15" rx="4" class="c-accent"/><rect x="460" y="143" width="56" height="7" rx="3" class="c-mid"/><rect x="434" y="168" width="15" height="15" rx="4" class="c-yellow"/><rect x="460" y="172" width="92" height="7" rx="3" class="c-mid"/><rect x="434" y="197" width="15" height="15" rx="4" class="c-purple"/><rect x="460" y="201" width="66" height="7" rx="3" class="c-mid"/><rect x="434" y="226" width="15" height="15" rx="4" class="c-metal"/><rect x="460" y="230" width="74" height="7" rx="3" class="c-mid"/><path d="M430 190 h166" class="l-thin"/><path d="M588 115 l5 4 -5 4" class="l-thin2"/>"#,
        },
        PartArt {
            id: "pointer",
            area: (398.0, 70.0, 36.0, 42.0),
            svg: r#"<path d="M402 74 v30 l8 -7 5 12 6 -3 -5 -11 h11z" class="c-pointer"/>"#,
        },
        PartArt {
            id: "taskbar",
            area: (0.0, 452.0, 800.0, 48.0),
            svg: r#"<rect x="0" y="452" width="800" height="48" class="c-bar"/>"#,
        },
        PartArt {
            id: "start",
            area: (214.0, 456.0, 40.0, 40.0),
            svg: r#"<rect x="221" y="463" width="12" height="12" rx="2" class="c-accent"/><rect x="235" y="463" width="12" height="12" rx="2" class="c-accent"/><rect x="221" y="477" width="12" height="12" rx="2" class="c-accent"/><rect x="235" y="477" width="12" height="12" rx="2" class="c-accent"/>"#,
        },
        PartArt {
            id: "search",
            area: (262.0, 460.0, 146.0, 32.0),
            svg: r#"<rect x="264" y="462" width="142" height="28" rx="14" class="c-field"/><circle cx="280" cy="475" r="5.5" class="l-white"/><path d="M284 479 l5 5" class="l-white"/><rect x="298" y="473" width="66" height="6" rx="3" class="c-mid"/>"#,
        },
        PartArt {
            id: "pinned",
            area: (416.0, 456.0, 144.0, 42.0),
            svg: r#"<g transform="translate(424 463) scale(0.6)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><rect x="468" y="462" width="28" height="28" rx="14" class="c-blue"/><path d="M468 476 h28 M482 462 q-12 14 0 28 q12 -14 0 -28" class="l-white"/><rect x="510" y="462" width="26" height="28" rx="3" class="c-white"/><rect x="515" y="469" width="16" height="3" class="c-blue"/><rect x="515" y="475" width="16" height="3" class="c-blue"/><rect x="515" y="481" width="10" height="3" class="c-blue"/><rect x="432" y="494" width="16" height="3" rx="1" class="c-accent"/>"#,
        },
        PartArt {
            id: "network",
            area: (622.0, 460.0, 36.0, 34.0),
            svg: r#"<path d="M627 473 q13 -12 26 0 M632 479 q8 -7 16 0" class="l-white"/><circle cx="640" cy="485" r="2.8" class="c-white"/>"#,
        },
        PartArt {
            id: "volume",
            area: (662.0, 460.0, 38.0, 34.0),
            svg: r#"<path d="M668 472 h6 l8 -7 v24 l-8 -7 h-6z" class="c-white"/><path d="M687 470 q6 7 0 14 M691 466 q9 11 0 22" class="l-white"/>"#,
        },
        PartArt {
            id: "clock",
            area: (708.0, 456.0, 84.0, 42.0),
            svg: r#"<text x="750" y="474" class="c-textw" text-anchor="middle" font-size="13">10:42</text><text x="750" y="490" class="c-textw" text-anchor="middle" font-size="11">14/09/2026</text>"#,
        },
    ],
};

static EXPLORER: SceneArt = SceneArt {
    size: (800.0, 500.0),
    back: r#"<rect x="0" y="0" width="800" height="500" class="c-sky"/><rect x="10" y="10" width="780" height="478" rx="10" class="c-win"/><g transform="translate(374 168) scale(1.25)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="406" y="250" class="c-text" text-anchor="middle" font-size="12">Maths</text><rect x="500" y="172" width="62" height="48" rx="4" class="c-white"/><rect x="504" y="176" width="54" height="40" rx="2" class="c-screen"/><path d="M504 216 l16 -18 12 11 12 -16 14 15 v8z" class="c-hill"/><circle cx="546" cy="186" r="5" class="c-yellow"/><text x="512" y="250" class="c-text" text-anchor="end" font-size="12">plage</text><path d="M646 170 h26 l12 12 v36 h-38z" class="c-white"/><path d="M672 170 v12 h12z" class="c-light"/><rect x="652" y="188" width="20" height="3" class="c-red"/><rect x="652" y="195" width="26" height="3" class="c-red"/><rect x="652" y="202" width="22" height="3" class="c-red"/><rect x="652" y="209" width="26" height="3" class="c-red"/><text x="665" y="250" class="c-text" text-anchor="middle" font-size="12">horaire</text><path d="M244 300 h26 l12 12 v36 h-38z" class="c-white"/><path d="M270 300 v12 h12z" class="c-light"/><rect x="250" y="318" width="20" height="3" class="c-blue"/><rect x="250" y="325" width="26" height="3" class="c-blue"/><rect x="250" y="332" width="22" height="3" class="c-blue"/><rect x="250" y="339" width="26" height="3" class="c-blue"/><text x="263" y="372" class="c-text" text-anchor="middle" font-size="12">lettre</text><path d="M378 300 h26 l12 12 v36 h-38z" class="c-white"/><path d="M404 300 v12 h12z" class="c-light"/><rect x="384" y="318" width="20" height="3" class="c-jackgreen"/><rect x="384" y="325" width="26" height="3" class="c-jackgreen"/><rect x="384" y="332" width="22" height="3" class="c-jackgreen"/><rect x="384" y="339" width="26" height="3" class="c-jackgreen"/><text x="398" y="372" class="c-text" text-anchor="middle" font-size="12">notes</text>"#,
    parts: &[
        PartArt {
            id: "title-bar",
            area: (10.0, 10.0, 780.0, 44.0),
            svg: r#"<rect x="10" y="10" width="780" height="44" rx="10" class="c-titlebar"/>"#,
        },
        PartArt {
            id: "tab",
            area: (22.0, 16.0, 176.0, 38.0),
            svg: r#"<path d="M22 54 V26 q0 -10 10 -10 h156 q10 0 10 10 V54z" class="c-win"/><g transform="translate(34 26) scale(0.36)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="62" y="40" class="c-text" text-anchor="start" font-size="13">Documents</text><path d="M180 31 l8 8 m0 -8 l-8 8" class="l-thin2"/>"#,
        },
        PartArt {
            id: "minimize",
            area: (642.0, 12.0, 46.0, 38.0),
            svg: r#"<path d="M657 32 h16" class="l-white"/>"#,
        },
        PartArt {
            id: "maximize",
            area: (690.0, 12.0, 46.0, 38.0),
            svg: r#"<rect x="706" y="25" width="14" height="13" rx="2" class="l-white"/>"#,
        },
        PartArt {
            id: "close",
            area: (738.0, 12.0, 48.0, 38.0),
            svg: r#"<rect x="740" y="14" width="44" height="34" rx="6" class="c-close"/><path d="M755 24 l14 14 m0 -14 l-14 14" class="l-white"/>"#,
        },
        PartArt {
            id: "back",
            area: (18.0, 60.0, 110.0, 34.0),
            svg: r#"<path d="M44 77 h-16 m6 -6 l-6 6 6 6 M62 77 h16 m-6 -6 l6 6 -6 6 M108 85 v-16 m-6 6 l6 -6 6 6" class="l-thin3"/>"#,
        },
        PartArt {
            id: "address-bar",
            area: (136.0, 60.0, 412.0, 34.0),
            svg: r#"<rect x="138" y="62" width="408" height="30" rx="6" class="c-field"/><g transform="translate(146 69) scale(0.34)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="172" y="82" class="c-text" text-anchor="start" font-size="13">›  Documents  ›  École</text>"#,
        },
        PartArt {
            id: "exp-search",
            area: (558.0, 60.0, 226.0, 34.0),
            svg: r#"<rect x="560" y="62" width="222" height="30" rx="6" class="c-field"/><circle cx="765" cy="76" r="5.5" class="l-thin3"/><path d="M769 80 l5 5" class="l-thin3"/><rect x="572" y="74" width="70" height="6" rx="3" class="c-mid"/>"#,
        },
        PartArt {
            id: "command-bar",
            area: (12.0, 100.0, 776.0, 40.0),
            svg: r#"<rect x="12" y="100" width="776" height="40" class="c-bar2"/><circle cx="34" cy="120" r="9" class="l-accent"/><path d="M34 115 v10 M29 120 h10" class="l-accent"/><path d="M76 111 l10 16 m0 -16 l-10 16" class="l-thin3"/><rect x="116" y="112" width="11" height="13" rx="2" class="l-thin3"/><rect x="121" y="116" width="11" height="13" rx="2" class="l-thin3"/><rect x="160" y="112" width="15" height="17" rx="2" class="l-thin3"/><rect x="164" y="109" width="7" height="5" rx="1" class="c-accent"/><path d="M204 127 l3 -8 9 -9 5 5 -9 9z" class="l-thin3"/><path d="M250 114 h16 m-13 0 l1 15 h8 l1 -15 m-7 0 v-4 h4 v4" class="l-thin3"/><path d="M290 108 v24" class="l-thin"/><rect x="304" y="113" width="42" height="4" rx="2" class="c-mid"/><rect x="304" y="120" width="30" height="4" rx="2" class="c-mid"/>"#,
        },
        PartArt {
            id: "nav-pane",
            area: (12.0, 142.0, 182.0, 308.0),
            svg: r#"<rect x="12" y="142" width="182" height="308" class="c-pane"/><g transform="translate(34 158) scale(0.38)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="66" y="171" class="c-text" text-anchor="start" font-size="13">Accueil</text><g transform="translate(48 192) scale(0.38)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="80" y="205" class="c-text" text-anchor="start" font-size="13">Documents</text><g transform="translate(48 226) scale(0.38)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="80" y="239" class="c-text" text-anchor="start" font-size="13">Images</text><g transform="translate(48 260) scale(0.38)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="80" y="273" class="c-text" text-anchor="start" font-size="13">Vidéos</text><path d="M24 163 l5 5 -5 5" class="l-thin2"/><path d="M24 197 l5 5 -5 5" class="l-thin2"/><path d="M24 231 l5 5 -5 5" class="l-thin2"/><path d="M24 265 l5 5 -5 5" class="l-thin2"/><path d="M24 304 h158" class="l-thin"/><text x="44" y="330" class="c-text" text-anchor="start" font-size="13">PC</text>"#,
        },
        PartArt {
            id: "drive",
            area: (28.0, 344.0, 158.0, 36.0),
            svg: r#"<rect x="36" y="353" width="24" height="16" rx="3" class="c-metal"/><circle cx="55" cy="361" r="2" class="c-green"/><text x="68" y="366" class="c-text" text-anchor="start" font-size="13">Windows (C:)</text>"#,
        },
        PartArt {
            id: "exp-folder",
            area: (222.0, 160.0, 108.0, 104.0),
            svg: r#"<g transform="translate(244 168) scale(1.25)"><path d="M0 6 q0 -6 6 -6 h14 l6 7 h20 q6 0 6 6 v24 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder2"/><path d="M0 16 h52 v22 q0 5 -6 5 h-40 q-6 0 -6 -5z" class="c-folder"/></g><text x="276" y="250" class="c-text" text-anchor="middle" font-size="12">Français</text>"#,
        },
        PartArt {
            id: "extension",
            area: (514.0, 234.0, 46.0, 24.0),
            svg: r#"<text x="516" y="250" class="c-textb" text-anchor="start" font-size="14">.jpg</text>"#,
        },
        PartArt {
            id: "scrollbar",
            area: (770.0, 142.0, 20.0, 308.0),
            svg: r#"<rect x="770" y="142" width="18" height="308" class="c-pane"/><rect x="774" y="160" width="10" height="120" rx="5" class="c-metal"/><path d="M775 152 l4 -5 4 5 M775 440 l4 5 4 -5" class="l-thin2"/>"#,
        },
        PartArt {
            id: "status-bar",
            area: (12.0, 452.0, 776.0, 34.0),
            svg: r#"<path d="M12 452 h776 v24 q0 10 -10 10 h-756 q-10 0 -10 -10z" class="c-bar2"/><text x="30" y="473" class="c-text" text-anchor="start" font-size="13">6 éléments</text><path d="M120 460 v18" class="l-thin"/><text x="136" y="473" class="c-text" text-anchor="start" font-size="13">1 élément sélectionné  2,4 Mo</text><rect x="744" y="462" width="14" height="2.5" class="c-mid"/><rect x="744" y="467" width="14" height="2.5" class="c-mid"/><rect x="744" y="472" width="14" height="2.5" class="c-mid"/><rect x="766" y="462" width="13" height="13" rx="2" class="c-mid"/>"#,
        },
    ],
};

static PLUGS: [(&str, &str); 13] = [
    (
        "cable-power",
        r#"<path d="M60 80 V62" class="l-thick"/><path d="M22 14 h76 v30 l-14 18 h-48 l-14 -18z" class="c-black"/><rect x="36" y="26" width="8" height="16" class="c-dark"/><rect x="56" y="20" width="8" height="16" class="c-dark"/><rect x="76" y="26" width="8" height="16" class="c-dark"/>"#,
    ),
    (
        "cable-hdmi",
        r#"<path d="M60 80 V62" class="l-thick"/><path d="M14 20 h92 v22 l-12 18 h-68 l-12 -18z" class="c-metal"/><path d="M22 27 h76 v13 l-9 13 h-58 l-9 -13z" class="c-black"/>"#,
    ),
    (
        "cable-displayport",
        r#"<path d="M60 80 V62" class="l-thick"/><path d="M14 20 h92 v40 h-76 l-16 -15z" class="c-metal"/><path d="M22 27 h76 v26 h-65 l-11 -11z" class="c-black"/>"#,
    ),
    (
        "cable-vga",
        r#"<path d="M60 80 V62" class="l-thick"/><path d="M10 16 h100 l-10 46 h-80z" class="c-vga"/><path d="M22 23 h76 l-7 32 h-62z" class="c-metal"/><circle cx="36" cy="31" r="1.8" class="c-dark"/><circle cx="48" cy="31" r="1.8" class="c-dark"/><circle cx="60" cy="31" r="1.8" class="c-dark"/><circle cx="72" cy="31" r="1.8" class="c-dark"/><circle cx="84" cy="31" r="1.8" class="c-dark"/><circle cx="36" cy="39" r="1.8" class="c-dark"/><circle cx="48" cy="39" r="1.8" class="c-dark"/><circle cx="60" cy="39" r="1.8" class="c-dark"/><circle cx="72" cy="39" r="1.8" class="c-dark"/><circle cx="84" cy="39" r="1.8" class="c-dark"/><circle cx="36" cy="47" r="1.8" class="c-dark"/><circle cx="48" cy="47" r="1.8" class="c-dark"/><circle cx="60" cy="47" r="1.8" class="c-dark"/><circle cx="72" cy="47" r="1.8" class="c-dark"/><circle cx="84" cy="47" r="1.8" class="c-dark"/>"#,
    ),
    (
        "cable-dvi",
        r#"<path d="M60 80 V62" class="l-thick"/><path d="M6 16 h108 l-5 46 h-98z" class="c-white"/><circle cx="20" cy="28" r="2.2" class="c-gold"/><circle cx="29" cy="28" r="2.2" class="c-gold"/><circle cx="38" cy="28" r="2.2" class="c-gold"/><circle cx="47" cy="28" r="2.2" class="c-gold"/><circle cx="56" cy="28" r="2.2" class="c-gold"/><circle cx="65" cy="28" r="2.2" class="c-gold"/><circle cx="74" cy="28" r="2.2" class="c-gold"/><circle cx="20" cy="39" r="2.2" class="c-gold"/><circle cx="29" cy="39" r="2.2" class="c-gold"/><circle cx="38" cy="39" r="2.2" class="c-gold"/><circle cx="47" cy="39" r="2.2" class="c-gold"/><circle cx="56" cy="39" r="2.2" class="c-gold"/><circle cx="65" cy="39" r="2.2" class="c-gold"/><circle cx="74" cy="39" r="2.2" class="c-gold"/><circle cx="20" cy="50" r="2.2" class="c-gold"/><circle cx="29" cy="50" r="2.2" class="c-gold"/><circle cx="38" cy="50" r="2.2" class="c-gold"/><circle cx="47" cy="50" r="2.2" class="c-gold"/><circle cx="56" cy="50" r="2.2" class="c-gold"/><circle cx="65" cy="50" r="2.2" class="c-gold"/><circle cx="74" cy="50" r="2.2" class="c-gold"/><rect x="84" y="37" width="20" height="4" class="c-gold"/>"#,
    ),
    (
        "cable-mouse",
        r#"<path d="M60 80 V58" class="l-thick"/><rect x="36" y="40" width="48" height="24" rx="4" class="c-dark"/><rect x="40" y="14" width="40" height="26" rx="2" class="c-metal"/><rect x="47" y="20" width="8" height="7" class="c-dark"/><rect x="65" y="20" width="8" height="7" class="c-dark"/>"#,
    ),
    (
        "cable-drive",
        r#"<path d="M60 80 V58" class="l-thick"/><rect x="36" y="40" width="48" height="24" rx="4" class="c-usb3"/><rect x="40" y="14" width="40" height="26" rx="2" class="c-metal"/><rect x="47" y="20" width="8" height="7" class="c-usb3"/><rect x="65" y="20" width="8" height="7" class="c-usb3"/>"#,
    ),
    (
        "cable-phone",
        r#"<path d="M60 80 V58" class="l-thick"/><rect x="38" y="38" width="44" height="26" rx="6" class="c-white"/><rect x="43" y="16" width="34" height="22" rx="9" class="c-metal"/><rect x="50" y="19" width="20" height="5" rx="2" class="c-black"/>"#,
    ),
    (
        "cable-network",
        r#"<path d="M60 80 V58" class="l-accent"/><rect x="36" y="14" width="48" height="46" rx="3" class="c-white"/><rect x="41" y="17" width="2.5" height="14" class="c-gold"/><rect x="46" y="17" width="2.5" height="14" class="c-gold"/><rect x="51" y="17" width="2.5" height="14" class="c-gold"/><rect x="56" y="17" width="2.5" height="14" class="c-gold"/><rect x="61" y="17" width="2.5" height="14" class="c-gold"/><rect x="66" y="17" width="2.5" height="14" class="c-gold"/><rect x="71" y="17" width="2.5" height="14" class="c-gold"/><rect x="76" y="17" width="2.5" height="14" class="c-gold"/><rect x="52" y="38" width="16" height="24" rx="2" class="c-light"/>"#,
    ),
    (
        "cable-speakers",
        r#"<path d="M60 80 V62" class="l-thick"/><rect x="50" y="38" width="20" height="26" rx="4" class="c-jackgreen"/><rect x="54" y="12" width="12" height="26" rx="5" class="c-gold"/><rect x="54" y="20" width="12" height="2" class="c-dark"/><rect x="54" y="27" width="12" height="2" class="c-dark"/>"#,
    ),
    (
        "cable-microphone",
        r#"<path d="M60 80 V62" class="l-thick"/><rect x="50" y="38" width="20" height="26" rx="4" class="c-pink"/><rect x="54" y="12" width="12" height="26" rx="5" class="c-gold"/><rect x="54" y="20" width="12" height="2" class="c-dark"/><rect x="54" y="27" width="12" height="2" class="c-dark"/>"#,
    ),
    (
        "cable-antenna",
        r#"<rect x="54" y="4" width="12" height="48" rx="6" class="c-dark"/><rect x="50" y="52" width="20" height="10" rx="2" class="c-gold"/><rect x="52" y="62" width="16" height="12" rx="2" class="c-gold"/>"#,
    ),
    (
        "cable-old-keyboard",
        r#"<path d="M60 80 V66" class="l-thick"/><circle cx="60" cy="38" r="28" class="c-purple"/><circle cx="60" cy="38" r="21" class="c-metal"/><circle cx="48" cy="34" r="2.6" class="c-dark"/><circle cx="72" cy="34" r="2.6" class="c-dark"/><circle cx="50" cy="46" r="2.6" class="c-dark"/><circle cx="70" cy="46" r="2.6" class="c-dark"/><circle cx="56" cy="53" r="2.6" class="c-dark"/><circle cx="64" cy="53" r="2.6" class="c-dark"/><rect x="55" y="20" width="10" height="7" class="c-dark"/>"#,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use jt_computer_engine::{SCENES, bank::CABLES};

    #[test]
    fn every_part_is_drawn_inside_its_scene() {
        for s in SCENES {
            let art = scene_art(s.id).expect("a drawing");
            for p in s.parts {
                let a = art
                    .part(p.id)
                    .unwrap_or_else(|| panic!("{} is not drawn", p.id));
                let (x, y, w, h) = a.area;
                assert!(w >= 20.0 && h >= 20.0, "{} is too small to click", p.id);
                assert!(
                    x >= 0.0 && y >= 0.0 && x + w <= art.size.0 && y + h <= art.size.1,
                    "{}",
                    p.id
                );
            }
            assert_eq!(art.parts.len(), s.parts.len(), "{}", s.id);
        }
    }

    #[test]
    fn every_cable_has_a_plug() {
        assert!(CABLES.iter().all(|c| plug(c.id).is_some()));
    }
}
