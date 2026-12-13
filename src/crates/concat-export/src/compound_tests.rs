// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;

const RED: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 64,
    0, 0, 0, 64, 8, 6, 0, 0, 0, 170, 105, 113, 222, 0, 0, 0, 116, 73, 68, 65,
    84, 120, 156, 237, 208, 129, 13, 128, 32, 16, 4, 65, 176, 255, 158, 177, 7, 33, 110, 140,
    51, 5, 124, 246, 111, 12, 0, 0, 0, 224, 111, 230, 238, 129, 53, 198, 58, 17, 242, 212,
    220, 252, 225, 58, 21, 242, 85, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6,
    168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6,
    168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6,
    168, 3, 106, 6, 168, 3, 0, 0, 0, 0, 222, 118, 3, 24, 72, 2, 64, 120, 31, 46,
    104, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130
];

const BLUE: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 64,
    0, 0, 0, 64, 8, 6, 0, 0, 0, 170, 105, 113, 222, 0, 0, 0, 114, 73, 68, 65,
    84, 120, 156, 237, 208, 129, 13, 128, 48, 12, 4, 177, 150, 253, 119, 46, 67, 4, 113, 66,
    216, 3, 68, 151, 95, 11, 0, 0, 0, 248, 155, 61, 63, 113, 206, 252, 198, 196, 30, 253,
    112, 61, 149, 241, 85, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3,
    106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3,
    106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3, 106, 6, 168, 3,
    106, 6, 168, 3, 0, 0, 0, 0, 222, 118, 3, 22, 72, 2, 64, 50, 26, 102, 52, 0,
    0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130
];

const GREEN: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 64,
    0, 0, 0, 64, 8, 6, 0, 0, 0, 170, 105, 113, 222, 0, 0, 0, 149, 73, 68, 65,
    84, 120, 156, 237, 208, 65, 17, 0, 32, 12, 192, 176, 129, 127, 207, 67, 70, 30, 52, 10,
    122, 61, 179, 179, 243, 177, 171, 3, 180, 6, 232, 0, 173, 1, 58, 64, 107, 128, 14, 208,
    26, 160, 3, 180, 6, 232, 0, 173, 1, 58, 64, 107, 128, 14, 208, 26, 160, 3, 180, 6,
    232, 0, 173, 1, 58, 64, 107, 128, 14, 208, 26, 160, 3, 180, 6, 232, 0, 173, 1, 58,
    64, 107, 128, 14, 208, 26, 160, 3, 180, 6, 232, 0, 173, 1, 58, 64, 107, 128, 14, 208,
    26, 160, 3, 180, 6, 232, 0, 173, 1, 58, 64, 107, 128, 14, 208, 26, 160, 3, 180, 6,
    232, 0, 173, 1, 58, 64, 107, 128, 14, 208, 26, 160, 3, 180, 6, 232, 0, 173, 1, 58,
    64, 107, 128, 14, 208, 30, 82, 54, 2, 126, 141, 97, 207, 181, 0, 0, 0, 0, 73, 69,
    78, 68, 174, 66, 96, 130
];

struct Fixture { dir: PathBuf, clips: Vec<ExportClip> }
impl Drop for Fixture {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); }
}
fn fixture(tag: &str, start: f64) -> Fixture {
    let dir = std::env::temp_dir().join(format!("zaracut-compound-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let image = |name: &str, data: &[u8], at: f64, duration: f64, track: usize| {
        let path = dir.join(name);
        std::fs::write(&path, data).unwrap();
        let mut clip = ExportClip::blank(ClipKind::Image, at, duration, track);
        clip.path = path.to_string_lossy().into_owned();
        clip.media_width = Some(64);
        clip.media_height = Some(64);
        clip.has_audio = Some(false);
        clip
    };
    let bg = image("bg.png", GREEN, start, 4.0, 0);
    let red = image("red.png", RED, 0.0, 1.0, 0);
    let blue = image("blue.png", BLUE, 2.0, 1.0, 0);
    let mut group = ExportClip::blank(ClipKind::Video, start + 0.5, 3.0, 1);
    group.path = "compound://test".into();
    group.media_width = Some(64);
    group.media_height = Some(64);
    group.has_audio = Some(false);
    group.muted = true;
    group.animation = vec![
        ExportKey { property: "scale".into(), at: 0.0, value: 0.5, ease: [0., 0., 1., 1.] },
        ExportKey { property: "scale".into(), at: 1.0, value: 1.0, ease: [0., 0., 1., 1.] },
    ];
    group.compound = Some(Ok(vec![red, blue]));
    Fixture { dir: dir.clone(), clips: vec![bg, group] }
}
fn dominant(frame: &Frame, x: u32, y: u32, channel: usize) {
    let p = frame.pixel(x,y).expect("pixel");
    assert!(p[channel] > 170 && (0..3).filter(|i| *i != channel).all(|i| p[i] < 80),
        "expected dominant channel {channel}, got {p:?} at {x},{y}");
}
#[test]
fn compound_preview_alpha_gap_scale_and_far_timeline() {
    for (tag, start) in [("short", 0.0), ("far", 1790.0)] {
        let f = fixture(tag, start);
        validate_compounds(&f.clips, ColorSpace::Sdr).unwrap();
        let pool = concat_media::ReaderPool::new(16 * 1024 * 1024, 4);
        let plan = preview_plan(&f.clips, 64, 64, 30, 1, ColorSpace::Sdr, [0,0,0,255]);
        // Scrub out of chronological order, across a real transparent gap.
        for (t, channel) in [(3.2,2), (0.8,0), (2.0,1), (3.2,2), (0.1,1), (3.8,1)] {
            let sources = preview_sources_of(&pool, &plan, start+t, false, false).unwrap();
            let frame = sources.composite(&mut CpuCompositor);
            dominant(&frame,32,32,channel);
            dominant(&frame,1,1,1); // background stays fixed
            if t == 0.8 { dominant(&frame,21,32,1); }
            if t == 3.2 { dominant(&frame,21,32,2); }
        }
        // A static source is cached, but seeking backwards doesn't hold a later picture.
        let held = plan.built.compound_cache.lock().unwrap();
        assert!(held.is_some());
    }
}
#[test]
fn compound_missing_media_is_an_error_not_an_empty_frame() {
    let f = fixture("missing",0.0);
    std::fs::remove_file(f.dir.join("red.png")).unwrap();
    assert!(validate_compounds(&f.clips, ColorSpace::Sdr).is_err());
    let pool = concat_media::ReaderPool::new(16 * 1024 * 1024, 2);
    let plan = preview_plan(&f.clips, 64, 64, 30, 1, ColorSpace::Sdr, [0,0,0,255]);
    assert!(preview_sources_of(&pool, &plan, 0.8, false, false).is_err());
    assert!(validate_compounds(&f.clips, ColorSpace::Hlg).is_err());
}
#[test]
fn compound_export_mp4_if_gpu_available() {
    let f = fixture("render",0.0);
    let Some(gpu) = WgpuCompositor::new() else {
        eprintln!("COMPOUND GPU EXPORT NOT TESTED: no GPU adapter on runner");
        return;
    };
    assert!(VideoCodec::H264.available(), "H264 unavailable");
    let output = f.dir.join("out.mp4");
    let request = ExportRequest {
        output: output.to_string_lossy().into_owned(), width: 64, height: 64,
        rate_num: 30, rate_den: 1, crf: 18, preset: "ultrafast".into(), codec: VideoCodec::H264,
        ten_bit: false, rate_mode: RateMode::Vbr, bitrate_kbps: 0,
        color_range: concat_media::ColorRange::Limited, color_space: ColorSpace::Sdr,
        hdr: false, effect_time_offset: 0.0, canvas: [0,0,0,255], clips: f.clips.clone(), resume: None,
    };
    let cancel = AtomicBool::new(false);
    render_on(&request,Some(gpu),Reporter { progress: &mut |_,_,_| {}, cancel: &cancel }).expect("compound export");
    let pool = concat_media::ReaderPool::new(16 * 1024 * 1024, 2);
    for (n, channel) in [(24,0), (60,1), (96,2), (114,1)] {
        let frame = pool.frame_at(&output,FrameRate::THIRTY.time_of_frame(n),64,64,false,None,None,None,false).unwrap();
        dominant(&frame,32,32,channel);
        dominant(&frame,1,1,1);
    }
    eprintln!("COMPOUND GPU EXPORT VERIFIED: decoded output samples");
}

#[test]
fn compound_document_flattens_saved_child_times() {
    use concat_doc::commands::Command;
    use concat_doc::model::{Media, MediaKind, Size};
    use crate::test_doc::{Doc, at};
    let f = fixture("document",0.0);
    let mut doc = Doc::new();
    let lane = doc.main_lane();
    let mut ids = Vec::new();
    for (name,start) in [("red.png", 2.0), ("blue.png", 8.0)] {
        let media = doc.media(Media { name: name.into(), path: f.dir.join(name).to_string_lossy().into_owned(),
            kind: MediaKind::Image, size: Size::new(64,64), ..Default::default() });
        ids.push(doc.item(Command::AddClip { media, lane, start: at(start), ripple: false }));
    }
    doc.item(Command::CreateCompound { items: ids });
    let saved = concat_doc::file::write(&doc.0);
    doc.0 = concat_doc::file::read(saved.as_bytes()).expect("reopen").document;
    let flat = doc.flat();
    assert_eq!(flat.len(),1);
    let outer = &flat[0];
    let children = outer.compound.as_ref().unwrap().as_ref().unwrap();
    assert_eq!(children.len(),2);
    assert_eq!(outer.start,2.0);
    assert_eq!(outer.duration,11.0);
    assert_eq!(children[0].start,0.0);
    assert_eq!(children[1].start,6.0);
    validate_compounds(&flat,ColorSpace::Sdr).unwrap();
    let plan = preview_plan(&flat,64,36,30,1,ColorSpace::Sdr,[0,0,0,0]);
    let pool = concat_media::ReaderPool::new(16*1024*1024,2);
    for (t,channel) in [(2.5,0),(8.5,2)] {
        let frame = preview_sources_of(&pool,&plan,t,false,false).unwrap().composite(&mut CpuCompositor);
        dominant(&frame,32,18,channel);
        assert_eq!(frame.pixel(1,1).unwrap()[3],0);
    }
    let gap = preview_sources_of(&pool,&plan,7.5,false,false).unwrap().composite(&mut CpuCompositor);
    assert_eq!(gap.pixel(32,18).unwrap()[3],0);
}
