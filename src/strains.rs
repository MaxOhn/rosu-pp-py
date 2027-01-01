use pyo3::pyclass;
use rosu_pp::{
    any::{StrainSegment, Strains},
    catch::CatchStrains,
    mania::ManiaStrains,
    osu::OsuStrains,
    taiko::TaikoStrains,
};

use crate::mode::PyGameMode;

type SegmentList = Vec<PyStrainSegment>;

define_class! {
    #[pyclass(name = "StrainSegment", frozen, skip_from_py_object)]
    #[derive(Clone)]
    pub struct PyStrainSegment {
        pub start: f64!,
        pub end: f64!,
        pub strain: f64!,
    }
}

define_class! {
    #[pyclass(name = "Strains", frozen)]
    #[derive(Default)]
    pub struct PyStrains {
        pub mode: PyGameMode!,
        pub aim: SegmentList?,
        pub aim_no_sliders: SegmentList?,
        pub speed: SegmentList?,
        pub flashlight: SegmentList?,
        pub color: SegmentList?,
        pub reading: SegmentList?,
        pub rhythm: SegmentList?,
        pub stamina: SegmentList?,
        pub single_color_stamina: SegmentList?,
        pub movement: SegmentList?,
        pub strains: SegmentList?,
    }
}

fn to_segments(segments: Vec<StrainSegment>) -> Vec<PyStrainSegment> {
    segments
        .into_iter()
        .map(|segment| PyStrainSegment {
            start: segment.start,
            end: segment.end,
            strain: segment.strain,
        })
        .collect()
}

impl From<OsuStrains> for PyStrains {
    fn from(strains: OsuStrains) -> Self {
        let OsuStrains {
            aim,
            aim_no_sliders,
            speed,
            flashlight,
            reading,
        } = strains;

        Self {
            mode: PyGameMode::Osu,
            aim: Some(to_segments(aim)),
            aim_no_sliders: Some(to_segments(aim_no_sliders)),
            speed: Some(to_segments(speed)),
            flashlight: Some(to_segments(flashlight)),
            reading: Some(to_segments(reading)),
            ..Self::default()
        }
    }
}

impl From<TaikoStrains> for PyStrains {
    fn from(strains: TaikoStrains) -> Self {
        let TaikoStrains {
            color,
            reading,
            rhythm,
            stamina,
            single_color_stamina,
        } = strains;

        Self {
            mode: PyGameMode::Taiko,
            color: Some(to_segments(color)),
            reading: Some(to_segments(reading)),
            rhythm: Some(to_segments(rhythm)),
            stamina: Some(to_segments(stamina)),
            single_color_stamina: Some(to_segments(single_color_stamina)),
            ..Self::default()
        }
    }
}

impl From<CatchStrains> for PyStrains {
    fn from(strains: CatchStrains) -> Self {
        let CatchStrains { movement } = strains;

        Self {
            mode: PyGameMode::Catch,
            movement: Some(to_segments(movement)),
            ..Self::default()
        }
    }
}

impl From<ManiaStrains> for PyStrains {
    fn from(strains: ManiaStrains) -> Self {
        let ManiaStrains { strains } = strains;

        Self {
            mode: PyGameMode::Mania,
            strains: Some(to_segments(strains)),
            ..Self::default()
        }
    }
}

impl From<Strains> for PyStrains {
    fn from(strains: Strains) -> Self {
        match strains {
            Strains::Osu(strains) => strains.into(),
            Strains::Taiko(strains) => strains.into(),
            Strains::Catch(strains) => strains.into(),
            Strains::Mania(strains) => strains.into(),
        }
    }
}
