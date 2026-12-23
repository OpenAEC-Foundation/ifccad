use super::*;

record!(IfccadMesh;
0 => vertices: Vec<[f64;3]> = None,
1 => faces: Vec<Vec<u32>> = None,
2 => subdivision_level: u32 = Some(0_u32),
3 => creases: Vec<IfccadMeshCrease> = Some(Vec::new()),
);
record!(IfccadMeshCrease;
0 => edge: [u32;2] = None,
1 => sharpness: Option<f64> = Some(None),
);
record!(IfccadImage;
0 => source_id: IfccadExternalSourceId = None,
1 => origin: [f64;3] = None,
2 => pixel_x: [f64;3] = None,
3 => pixel_y: [f64;3] = None,
4 => size: [f64;2] = None,
5 => clip: Option<IfccadImageClip> = Some(None),
6 => brightness: u8 = Some(IfccadImage::DEFAULT_BRIGHTNESS),
7 => contrast: u8 = Some(IfccadImage::DEFAULT_CONTRAST),
8 => fade: u8 = Some(0_u8),
9 => shown: bool = Some(true),
10 => shown_unaligned: bool = Some(true),
11 => transparent: bool = Some(false),
);
record!(IfccadImageClip;
0 => outline: IfccadClipOutline = None,
1 => inverted: bool = Some(false),
2 => enabled: bool = Some(true),
);
