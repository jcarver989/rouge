use rouge::core::Size;
use rouge_stories::Frame;

#[test]
fn a_frame_reads_a_preset_in_any_case_or_a_width_and_a_height() -> Result<(), String> {
    assert_eq!("phone".parse::<Frame>()?, Frame::Phone);
    assert_eq!("Desktop".parse::<Frame>()?, Frame::Desktop);
    assert_eq!("390x844".parse::<Frame>()?, Frame::Sized(390.0, 844.0));
    assert_eq!(
        Frame::Sized(390.0, 844.0).size(),
        Some(Size::new(390.0, 844.0))
    );
    assert_eq!(Frame::Fit.size(), None);
    Ok(())
}

#[test]
fn a_frame_that_is_neither_names_the_choices() {
    for text in ["watch", "0x10", "390x", "x"] {
        let error = text.parse::<Frame>().expect_err(text);
        assert!(error.contains("fit, phone, tablet, desktop"), "{error}");
    }
}

#[test]
fn every_preset_prints_the_name_it_reads() -> Result<(), String> {
    for preset in Frame::PRESETS {
        assert_eq!(preset.to_string().parse::<Frame>()?, preset);
    }
    Ok(())
}
