// (c) Copyright 2019-2025 OLX
// (c) Copyright 2025 mrdkprj
#![allow(clippy::too_many_arguments)]
#![allow(clippy::upper_case_acronyms)]
use crate::enums::*;
use crate::error::*;
use crate::utils;
use crate::voption::{call, Setter, VOption};
use crate::Result;
use crate::VipsImage;
use crate::VipsSource;
use crate::VipsTarget;
use std::{path::Path, ptr::null_mut};

impl VipsImage {
    /// VipsCICP2scRGB (CICP2scRGB), transform CICP to scRGB
    /// returns `VipsImage` - Output image
    pub fn CICP2scRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "CICP2scRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Cicp2ScRgb (vips_CICP2scRGB) failed".to_string()),
        )
    }

    /// VipsCICP2scRGB (CICP2scRGB), transform CICP to scRGB
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// colour_primaries: [`CICPColourPrimaries`] -> CICP colour primaries (H.273 Table 2)
    ///
    /// transfer_characteristics: [`CICPTransferCharacteristics`] -> CICP transfer characteristics (H.273 Table 3)
    ///
    /// matrix_coefficients: [`CICPMatrixCoefficients`] -> CICP matrix coefficients (H.273 Table 4)
    pub fn CICP2scRGB_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "CICP2scRGB",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Cicp2ScRgb (vips_CICP2scRGB) failed".to_string()),
        )
    }

    /// VipsCMC2LCh (CMC2LCh), transform LCh to CMC
    /// returns `VipsImage` - Output image
    pub fn CMC2LCh(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "CMC2LCh",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Cmc2LCh (vips_CMC2LCh) failed".to_string()),
        )
    }

    /// VipsCMYK2XYZ (CMYK2XYZ), transform CMYK to XYZ
    /// returns `VipsImage` - Output image
    pub fn CMYK2XYZ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "CMYK2XYZ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Cmyk2Xyz (vips_CMYK2XYZ) failed".to_string()),
        )
    }

    /// VipsHSV2sRGB (HSV2sRGB), transform HSV to sRGB
    /// returns `VipsImage` - Output image
    pub fn HSV2sRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "HSV2sRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Hsv2SRgb (vips_HSV2sRGB) failed".to_string()),
        )
    }

    /// VipsLCh2CMC (LCh2CMC), transform LCh to CMC
    /// returns `VipsImage` - Output image
    pub fn LCh2CMC(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LCh2CMC",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LCh2Cmc (vips_LCh2CMC) failed".to_string()),
        )
    }

    /// VipsLCh2Lab (LCh2Lab), transform LCh to Lab
    /// returns `VipsImage` - Output image
    pub fn LCh2Lab(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LCh2Lab",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LCh2Lab (vips_LCh2Lab) failed".to_string()),
        )
    }

    /// VipsLab2LCh (Lab2LCh), transform Lab to LCh
    /// returns `VipsImage` - Output image
    pub fn Lab2LCh(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Lab2LCh",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Lab2LCh (vips_Lab2LCh) failed".to_string()),
        )
    }

    /// VipsLab2LabQ (Lab2LabQ), transform float Lab to LabQ coding
    /// returns `VipsImage` - Output image
    pub fn Lab2LabQ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Lab2LabQ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Lab2LabQ (vips_Lab2LabQ) failed".to_string()),
        )
    }

    /// VipsLab2LabS (Lab2LabS), transform float Lab to signed short
    /// returns `VipsImage` - Output image
    pub fn Lab2LabS(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Lab2LabS",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Lab2LabSs (vips_Lab2LabS) failed".to_string()),
        )
    }

    /// VipsLab2XYZ (Lab2XYZ), transform CIELAB to XYZ
    /// returns `VipsImage` - Output image
    pub fn Lab2XYZ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Lab2XYZ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Lab2Xyz (vips_Lab2XYZ) failed".to_string()),
        )
    }

    /// VipsLab2XYZ (Lab2XYZ), transform CIELAB to XYZ
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// temp: `&[f64]` -> Color temperature
    pub fn Lab2XYZ_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Lab2XYZ",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Lab2Xyz (vips_Lab2XYZ) failed".to_string()),
        )
    }

    /// VipsLabQ2Lab (LabQ2Lab), unpack a LabQ image to float Lab
    /// returns `VipsImage` - Output image
    pub fn LabQ2Lab(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LabQ2Lab",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LabQ2Lab (vips_LabQ2Lab) failed".to_string()),
        )
    }

    /// VipsLabQ2LabS (LabQ2LabS), unpack a LabQ image to short Lab
    /// returns `VipsImage` - Output image
    pub fn LabQ2LabS(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LabQ2LabS",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LabQ2LabSs (vips_LabQ2LabS) failed".to_string()),
        )
    }

    /// VipsLabQ2sRGB (LabQ2sRGB), convert a LabQ image to sRGB
    /// returns `VipsImage` - Output image
    pub fn LabQ2sRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LabQ2sRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LabQ2SRgb (vips_LabQ2sRGB) failed".to_string()),
        )
    }

    /// VipsLabS2Lab (LabS2Lab), transform signed short Lab to float
    /// returns `VipsImage` - Output image
    pub fn LabS2Lab(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LabS2Lab",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LabS2Lab (vips_LabS2Lab) failed".to_string()),
        )
    }

    /// VipsLabS2LabQ (LabS2LabQ), transform short Lab to LabQ coding
    /// returns `VipsImage` - Output image
    pub fn LabS2LabQ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "LabS2LabQ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("LabS2LabQ (vips_LabS2LabQ) failed".to_string()),
        )
    }

    /// VipsOklab2Oklch (Oklab2Oklch), transform Oklab to Oklch
    /// returns `VipsImage` - Output image
    pub fn Oklab2Oklch(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Oklab2Oklch",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Oklab2Oklch (vips_Oklab2Oklch) failed".to_string()),
        )
    }

    /// VipsOklab2XYZ (Oklab2XYZ), transform Oklab to XYZ
    /// returns `VipsImage` - Output image
    pub fn Oklab2XYZ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Oklab2XYZ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Oklab2Xyz (vips_Oklab2XYZ) failed".to_string()),
        )
    }

    /// VipsOklch2Oklab (Oklch2Oklab), transform Oklch to Oklab
    /// returns `VipsImage` - Output image
    pub fn Oklch2Oklab(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Oklch2Oklab",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Oklch2Oklab (vips_Oklch2Oklab) failed".to_string()),
        )
    }

    /// VipsUHDR2scRGB (UHDR2scRGB), transform UHDR to scRGB
    /// returns `VipsImage` - Output image
    pub fn UHDR2scRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "UHDR2scRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Uhdr2ScRgb (vips_UHDR2scRGB) failed".to_string()),
        )
    }

    /// VipsXYZ2CMYK (XYZ2CMYK), transform XYZ to CMYK
    /// returns `VipsImage` - Output image
    pub fn XYZ2CMYK(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "XYZ2CMYK",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz2Cmyk (vips_XYZ2CMYK) failed".to_string()),
        )
    }

    /// VipsXYZ2Lab (XYZ2Lab), transform XYZ to Lab
    /// returns `VipsImage` - Output image
    pub fn XYZ2Lab(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "XYZ2Lab",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz2Lab (vips_XYZ2Lab) failed".to_string()),
        )
    }

    /// VipsXYZ2Lab (XYZ2Lab), transform XYZ to Lab
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// temp: `&[f64]` -> Colour temperature
    pub fn XYZ2Lab_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "XYZ2Lab",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz2Lab (vips_XYZ2Lab) failed".to_string()),
        )
    }

    /// VipsXYZ2Oklab (XYZ2Oklab), transform XYZ to Oklab
    /// returns `VipsImage` - Output image
    pub fn XYZ2Oklab(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "XYZ2Oklab",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz2Oklab (vips_XYZ2Oklab) failed".to_string()),
        )
    }

    /// VipsXYZ2Yxy (XYZ2Yxy), transform XYZ to Yxy
    /// returns `VipsImage` - Output image
    pub fn XYZ2Yxy(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "XYZ2Yxy",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz2Yxy (vips_XYZ2Yxy) failed".to_string()),
        )
    }

    /// VipsXYZ2scRGB (XYZ2scRGB), transform XYZ to scRGB
    /// returns `VipsImage` - Output image
    pub fn XYZ2scRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "XYZ2scRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz2ScRgb (vips_XYZ2scRGB) failed".to_string()),
        )
    }

    /// VipsYxy2XYZ (Yxy2XYZ), transform Yxy to XYZ
    /// returns `VipsImage` - Output image
    pub fn Yxy2XYZ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "Yxy2XYZ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Yxy2Xyz (vips_Yxy2XYZ) failed".to_string()),
        )
    }

    /// VipsAbs (abs), absolute value of an image
    /// returns `VipsImage` - Output image
    pub fn abs(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "abs",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Abs (vips_abs) failed".to_string()),
        )
    }

    /// VipsAdd (add), add two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn add(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "add",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Add (vips_add) failed".to_string()),
        )
    }

    /// VipsAddAlpha (addalpha), append an alpha channel
    /// returns `VipsImage` - Output image
    pub fn addalpha(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "addalpha",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Addalpha (vips_addalpha) failed".to_string()),
        )
    }

    /// VipsAffine (affine), affine transform of an image
    /// returns `VipsImage` - Output image
    ///
    /// matrix: `&[f64]` -> Transformation matrix
    pub fn affine(&self, matrix: &[f64]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "affine",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "matrix",
                    matrix,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Affine (vips_affine) failed".to_string()),
        )
    }

    /// VipsAffine (affine), affine transform of an image
    /// returns `VipsImage` - Output image
    ///
    /// matrix: `&[f64]` -> Transformation matrix
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate pixels with this
    ///
    /// oarea: `&[i32]` -> Area of output to generate
    ///
    /// odx: `f64` -> Horizontal output displacement
    ///
    /// ody: `f64` -> Vertical output displacement
    ///
    /// idx: `f64` -> Horizontal input displacement
    ///
    /// idy: `f64` -> Vertical input displacement
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// premultiplied: `bool` -> Images have premultiplied alpha
    ///
    /// extend: [`Extend`] -> How to generate the extra pixels
    pub fn affine_with_opts(&self, matrix: &[f64], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "affine",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "matrix",
                    matrix,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Affine (vips_affine) failed".to_string()),
        )
    }

    /// VipsForeignLoadAnalyze (analyzeload), load an Analyze6 image (.img, .hdr), priority=-50, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn analyzeload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "analyzeload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Analyzeload (vips_analyzeload) failed".to_string()),
        )
    }

    /// VipsForeignLoadAnalyze (analyzeload), load an Analyze6 image (.img, .hdr), priority=-50, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn analyzeload_with_opts<P: AsRef<Path>>(
        filename: P,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "analyzeload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Analyzeload (vips_analyzeload) failed".to_string()),
        )
    }

    /// VipsArrayjoin (arrayjoin), join an array of images
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    pub fn arrayjoin(inp: &[&VipsImage]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "arrayjoin",
            VOption::new()
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Arrayjoin (vips_arrayjoin) failed".to_string()),
        )
    }

    /// VipsArrayjoin (arrayjoin), join an array of images
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// across: `i32` -> Number of images across grid
    ///
    /// shim: `i32` -> Pixels between images
    ///
    /// background: `&[f64]` -> Colour for new pixels
    ///
    /// halign: [`Align`] -> Align on the left, centre or right
    ///
    /// valign: [`Align`] -> Align on the top, centre or bottom
    ///
    /// hspacing: `i32` -> Horizontal spacing between images
    ///
    /// vspacing: `i32` -> Vertical spacing between images
    pub fn arrayjoin_with_opts(inp: &[&VipsImage], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "arrayjoin",
            option
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Arrayjoin (vips_arrayjoin) failed".to_string()),
        )
    }

    /// VipsAutorot (autorot), autorotate image by exif tag
    /// returns `VipsImage` - Output image
    pub fn autorot(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "autorot",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Autorot (vips_autorot) failed".to_string()),
        )
    }

    /// VipsAutorot (autorot), autorotate image by exif tag
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// angle: [`Angle`] -> Angle image was rotated by
    ///
    /// flip: `&mut bool` -> Whether the image was flipped or not
    pub fn autorot_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "autorot",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Autorot (vips_autorot) failed".to_string()),
        )
    }

    /// VipsAvg (avg), find image average
    /// returns `f64` - Output value
    pub fn avg(&self) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "avg",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Avg (vips_avg) failed".to_string()),
        )
    }

    /// VipsBandbool (bandbool), boolean operation across image bands
    /// returns `VipsImage` - Output image
    ///
    /// boolean: `OperationBoolean` -> Boolean to perform
    pub fn bandbool(&self, boolean: OperationBoolean) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandbool",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "boolean",
                    boolean,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandbool (vips_bandbool) failed".to_string()),
        )
    }

    /// VipsBandfold (bandfold), fold up x axis into bands
    /// returns `VipsImage` - Output image
    pub fn bandfold(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandfold",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandfold (vips_bandfold) failed".to_string()),
        )
    }

    /// VipsBandfold (bandfold), fold up x axis into bands
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// factor: `i32` -> Fold by this factor
    pub fn bandfold_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandfold",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandfold (vips_bandfold) failed".to_string()),
        )
    }

    /// VipsBandjoin (bandjoin), bandwise join a set of images
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    pub fn bandjoin(inp: &[&VipsImage]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandjoin",
            VOption::new()
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandjoin (vips_bandjoin) failed".to_string()),
        )
    }

    /// VipsBandjoinConst (bandjoin_const), append a constant band to an image
    /// returns `VipsImage` - Output image
    ///
    /// c: `&[f64]` -> Array of constants to add
    pub fn bandjoin_const(&self, c: &[f64]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandjoin_const",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("c", c),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("BandjoinConst (vips_bandjoin_const) failed".to_string()),
        )
    }

    /// VipsBandmean (bandmean), band-wise average
    /// returns `VipsImage` - Output image
    pub fn bandmean(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandmean",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandmean (vips_bandmean) failed".to_string()),
        )
    }

    /// VipsBandrank (bandrank), band-wise rank of a set of images
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    pub fn bandrank(inp: &[&VipsImage]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandrank",
            VOption::new()
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandrank (vips_bandrank) failed".to_string()),
        )
    }

    /// VipsBandrank (bandrank), band-wise rank of a set of images
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// index: `i32` -> Select this band element from sorted list
    pub fn bandrank_with_opts(inp: &[&VipsImage], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandrank",
            option
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandrank (vips_bandrank) failed".to_string()),
        )
    }

    /// VipsBandunfold (bandunfold), unfold image bands into x axis
    /// returns `VipsImage` - Output image
    pub fn bandunfold(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandunfold",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandunfold (vips_bandunfold) failed".to_string()),
        )
    }

    /// VipsBandunfold (bandunfold), unfold image bands into x axis
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// factor: `i32` -> Unfold by this factor
    pub fn bandunfold_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "bandunfold",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Bandunfold (vips_bandunfold) failed".to_string()),
        )
    }

    /// VipsBlack (black), make a black image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn black(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "black",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Black (vips_black) failed".to_string()),
        )
    }

    /// VipsBlack (black), make a black image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// bands: `i32` -> Number of bands in image
    pub fn black_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "black",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Black (vips_black) failed".to_string()),
        )
    }

    /// VipsBoolean (boolean), boolean operation on two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    ///
    /// boolean: `OperationBoolean` -> Boolean to perform
    pub fn boolean(&self, right: &VipsImage, boolean: OperationBoolean) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "boolean",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "boolean",
                    boolean,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Boolean (vips_boolean) failed".to_string()),
        )
    }

    /// VipsBooleanConst (boolean_const), boolean operations against a constant
    /// returns `VipsImage` - Output image
    ///
    /// boolean: `OperationBoolean` -> Boolean to perform
    ///
    /// c: `&[f64]` -> Array of constants
    pub fn boolean_const(&self, boolean: OperationBoolean, c: &[f64]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "boolean_const",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "boolean",
                    boolean,
                )
                .set("c", c),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("BooleanConst (vips_boolean_const) failed".to_string()),
        )
    }

    /// VipsBuildlut (buildlut), build a look-up table
    /// returns `VipsImage` - Output image
    pub fn buildlut(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "buildlut",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Buildlut (vips_buildlut) failed".to_string()),
        )
    }

    /// VipsByteswap (byteswap), byteswap an image
    /// returns `VipsImage` - Output image
    pub fn byteswap(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "byteswap",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Byteswap (vips_byteswap) failed".to_string()),
        )
    }

    /// VipsCanny (canny), Canny edge detector
    /// returns `VipsImage` - Output image
    pub fn canny(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "canny",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Canny (vips_canny) failed".to_string()),
        )
    }

    /// VipsCanny (canny), Canny edge detector
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// sigma: `f64` -> Sigma of Gaussian
    ///
    /// precision: [`Precision`] -> Convolve with this precision
    pub fn canny_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "canny",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Canny (vips_canny) failed".to_string()),
        )
    }

    /// VipsCase (case), use pixel values to pick cases from an array of images
    /// returns `VipsImage` - Output image
    ///
    /// cases: `&[&VipsImage]` -> Array of case images
    pub fn case(&self, cases: &[&VipsImage]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "case",
            VOption::new()
                .set(
                    "index",
                    self,
                )
                .set(
                    "cases",
                    cases,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Case (vips_case) failed".to_string()),
        )
    }

    /// VipsCast (cast), cast an image
    /// returns `VipsImage` - Output image
    ///
    /// format: `BandFormat` -> Format to cast to
    pub fn cast(&self, format: BandFormat) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "cast",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "format",
                    format,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Cast (vips_cast) failed".to_string()),
        )
    }

    /// VipsCast (cast), cast an image
    /// returns `VipsImage` - Output image
    ///
    /// format: `BandFormat` -> Format to cast to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shift: `bool` -> Shift integer values up and down
    pub fn cast_with_opts(&self, format: BandFormat, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "cast",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "format",
                    format,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Cast (vips_cast) failed".to_string()),
        )
    }

    /// VipsClamp (clamp), clamp values of an image
    /// returns `VipsImage` - Output image
    pub fn clamp(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "clamp",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Clamp (vips_clamp) failed".to_string()),
        )
    }

    /// VipsClamp (clamp), clamp values of an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// min: `f64` -> Minimum value
    ///
    /// max: `f64` -> Maximum value
    pub fn clamp_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "clamp",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Clamp (vips_clamp) failed".to_string()),
        )
    }

    /// VipsColourspace (colourspace), convert to a new colorspace
    /// returns `VipsImage` - Output image
    ///
    /// space: `Interpretation` -> Destination color space
    pub fn colourspace(&self, space: Interpretation) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "colourspace",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "space",
                    space,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Colourspace (vips_colourspace) failed".to_string()),
        )
    }

    /// VipsColourspace (colourspace), convert to a new colorspace
    /// returns `VipsImage` - Output image
    ///
    /// space: `Interpretation` -> Destination color space
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// source_space: [`Interpretation`] -> Source color space
    pub fn colourspace_with_opts(
        &self,
        space: Interpretation,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "colourspace",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "space",
                    space,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Colourspace (vips_colourspace) failed".to_string()),
        )
    }

    /// VipsCompass (compass), convolve with rotating mask
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn compass(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "compass",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Compass (vips_compass) failed".to_string()),
        )
    }

    /// VipsCompass (compass), convolve with rotating mask
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// times: `i32` -> Rotate and convolve this many times
    ///
    /// angle: [`Angle45`] -> Rotate mask by this much between convolutions
    ///
    /// combine: [`Combine`] -> Combine convolution results like this
    ///
    /// precision: [`Precision`] -> Convolve with this precision
    ///
    /// layers: `i32` -> Use this many layers in approximation
    ///
    /// cluster: `i32` -> Cluster lines closer than this in approximation
    pub fn compass_with_opts(&self, mask: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "compass",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Compass (vips_compass) failed".to_string()),
        )
    }

    /// VipsComplex2 (complex2), complex binary operations on two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    ///
    /// cmplx: `OperationComplex2` -> Binary complex operation to perform
    pub fn complex2(&self, right: &VipsImage, cmplx: OperationComplex2) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "complex2",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "cmplx",
                    cmplx,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Complex2 (vips_complex2) failed".to_string()),
        )
    }

    /// VipsComplex (complex), perform a complex operation on an image
    /// returns `VipsImage` - Output image
    ///
    /// cmplx: `OperationComplex` -> Complex to perform
    pub fn complex(&self, cmplx: OperationComplex) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "complex",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "cmplx",
                    cmplx,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Complex (vips_complex) failed".to_string()),
        )
    }

    /// VipsComplexform (complexform), form a complex image from two real images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn complexform(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "complexform",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Complexform (vips_complexform) failed".to_string()),
        )
    }

    /// VipsComplexget (complexget), get a component from a complex image
    /// returns `VipsImage` - Output image
    ///
    /// get: `OperationComplexget` -> Complex to perform
    pub fn complexget(&self, get: OperationComplexget) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "complexget",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("get", get),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Complexget (vips_complexget) failed".to_string()),
        )
    }

    /// VipsComposite2 (composite2), blend a pair of images with a blend mode
    /// returns `VipsImage` - Output image
    ///
    /// overlay: `&VipsImage` -> Overlay image
    ///
    /// mode: `BlendMode` -> VipsBlendMode to join with
    pub fn composite2(&self, overlay: &VipsImage, mode: BlendMode) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "composite2",
            VOption::new()
                .set(
                    "base",
                    self,
                )
                .set(
                    "overlay",
                    overlay,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mode",
                    mode,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Composite2 (vips_composite2) failed".to_string()),
        )
    }

    /// VipsComposite2 (composite2), blend a pair of images with a blend mode
    /// returns `VipsImage` - Output image
    ///
    /// overlay: `&VipsImage` -> Overlay image
    ///
    /// mode: `BlendMode` -> VipsBlendMode to join with
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// x: `i32` -> x position of overlay
    ///
    /// y: `i32` -> y position of overlay
    ///
    /// compositing_space: [`Interpretation`] -> Composite images in this colour space
    ///
    /// premultiplied: `bool` -> Images have premultiplied alpha
    pub fn composite2_with_opts(
        &self,
        overlay: &VipsImage,
        mode: BlendMode,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "composite2",
            option
                .set(
                    "base",
                    self,
                )
                .set(
                    "overlay",
                    overlay,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mode",
                    mode,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Composite2 (vips_composite2) failed".to_string()),
        )
    }

    /// VipsComposite (composite), blend an array of images with an array of blend modes
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    ///
    /// mode: `&[i32]` -> Array of VipsBlendMode to join with
    pub fn composite(inp: &[&VipsImage], mode: &[i32]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "composite",
            VOption::new()
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mode",
                    mode,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Composite (vips_composite) failed".to_string()),
        )
    }

    /// VipsComposite (composite), blend an array of images with an array of blend modes
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    ///
    /// mode: `&[i32]` -> Array of VipsBlendMode to join with
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// x: `&[i32]` -> Array of x coordinates to join at
    ///
    /// y: `&[i32]` -> Array of y coordinates to join at
    ///
    /// compositing_space: [`Interpretation`] -> Composite images in this colour space
    ///
    /// premultiplied: `bool` -> Images have premultiplied alpha
    pub fn composite_with_opts(
        inp: &[&VipsImage],
        mode: &[i32],
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "composite",
            option
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mode",
                    mode,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Composite (vips_composite) failed".to_string()),
        )
    }

    /// VipsConv (conv), convolution operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn conv(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "conv",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Conv (vips_conv) failed".to_string()),
        )
    }

    /// VipsConv (conv), convolution operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// precision: [`Precision`] -> Convolve with this precision
    ///
    /// layers: `i32` -> Use this many layers in approximation
    ///
    /// cluster: `i32` -> Cluster lines closer than this in approximation
    pub fn conv_with_opts(&self, mask: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "conv",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Conv (vips_conv) failed".to_string()),
        )
    }

    /// VipsConva (conva), approximate integer convolution
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn conva(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "conva",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Conva (vips_conva) failed".to_string()),
        )
    }

    /// VipsConva (conva), approximate integer convolution
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// layers: `i32` -> Use this many layers in approximation
    ///
    /// cluster: `i32` -> Cluster lines closer than this in approximation
    pub fn conva_with_opts(&self, mask: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "conva",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Conva (vips_conva) failed".to_string()),
        )
    }

    /// VipsConvasep (convasep), approximate separable integer convolution
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn convasep(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "convasep",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Convasep (vips_convasep) failed".to_string()),
        )
    }

    /// VipsConvasep (convasep), approximate separable integer convolution
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// layers: `i32` -> Use this many layers in approximation
    pub fn convasep_with_opts(&self, mask: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "convasep",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Convasep (vips_convasep) failed".to_string()),
        )
    }

    /// VipsConvf (convf), float convolution operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn convf(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "convf",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Convf (vips_convf) failed".to_string()),
        )
    }

    /// VipsConvi (convi), int convolution operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn convi(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "convi",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Convi (vips_convi) failed".to_string()),
        )
    }

    /// VipsConvsep (convsep), separable convolution operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    pub fn convsep(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "convsep",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Convsep (vips_convsep) failed".to_string()),
        )
    }

    /// VipsConvsep (convsep), separable convolution operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// precision: [`Precision`] -> Convolve with this precision
    ///
    /// layers: `i32` -> Use this many layers in approximation
    ///
    /// cluster: `i32` -> Cluster lines closer than this in approximation
    pub fn convsep_with_opts(&self, mask: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "convsep",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Convsep (vips_convsep) failed".to_string()),
        )
    }

    /// VipsCopy (copy), copy an image, nocache
    /// returns `VipsImage` - Output image
    pub fn copy(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "copy",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Copy (vips_copy) failed".to_string()),
        )
    }

    /// VipsCopy (copy), copy an image, nocache
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// bands: `i32` -> Number of bands in image
    ///
    /// format: [`BandFormat`] -> Pixel format in image
    ///
    /// coding: [`Coding`] -> Pixel coding
    ///
    /// interpretation: [`Interpretation`] -> Pixel interpretation
    ///
    /// xres: `f64` -> Horizontal resolution in pixels/mm
    ///
    /// yres: `f64` -> Vertical resolution in pixels/mm
    ///
    /// xoffset: `i32` -> Horizontal offset of origin
    ///
    /// yoffset: `i32` -> Vertical offset of origin
    pub fn copy_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "copy",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Copy (vips_copy) failed".to_string()),
        )
    }

    /// VipsCountlines (countlines), count lines in an image
    /// returns `f64` - Number of lines
    ///
    /// direction: `Direction` -> Countlines left-right or up-down
    pub fn countlines(&self, direction: Direction) -> Result<f64> {
        let mut nolines_out: f64 = 0.0;
        let vips_op_response = call(
            "countlines",
            VOption::new()
                .set("in", self)
                .set(
                    "nolines",
                    &mut nolines_out,
                )
                .set(
                    "direction",
                    direction,
                ),
        )?;
        utils::result(
            vips_op_response,
            nolines_out,
            Error::OperationError("Countlines (vips_countlines) failed".to_string()),
        )
    }

    /// VipsForeignLoadCsvFile (csvload), load csv (.csv), priority=0, untrusted, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn csvload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "csvload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Csvload (vips_csvload) failed".to_string()),
        )
    }

    /// VipsForeignLoadCsvFile (csvload), load csv (.csv), priority=0, untrusted, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// skip: `i32` -> Skip this many lines at the start of the file
    ///
    /// lines: `i32` -> Read this many lines from the file
    ///
    /// whitespace: `&str` -> Set of whitespace characters
    ///
    /// separator: `&str` -> Set of separator characters
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn csvload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "csvload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Csvload (vips_csvload) failed".to_string()),
        )
    }

    /// VipsForeignLoadCsvSource (csvload_source), load csv, nocache, priority=0, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn csvload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "csvload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("CsvloadSource (vips_csvload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadCsvSource (csvload_source), load csv, nocache, priority=0, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// skip: `i32` -> Skip this many lines at the start of the file
    ///
    /// lines: `i32` -> Read this many lines from the file
    ///
    /// whitespace: `&str` -> Set of whitespace characters
    ///
    /// separator: `&str` -> Set of separator characters
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn csvload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "csvload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("CsvloadSource (vips_csvload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveCsvFile (csvsave), save image to csv, nocache (.csv), priority=0, mono
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn csvsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "csvsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Csvsave (vips_csvsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveCsvFile (csvsave), save image to csv, nocache (.csv), priority=0, mono
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// separator: `&str` -> Separator characters
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn csvsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "csvsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Csvsave (vips_csvsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveCsvTarget (csvsave_target), save image to csv, nocache (.csv), priority=0, mono
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn csvsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "csvsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("CsvsaveTarget (vips_csvsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveCsvTarget (csvsave_target), save image to csv, nocache (.csv), priority=0, mono
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// separator: `&str` -> Separator characters
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn csvsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "csvsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("CsvsaveTarget (vips_csvsave_target) failed".to_string()),
        )
    }

    /// VipsdE00 (dE00), calculate dE00
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand input image
    pub fn dE00(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dE00",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DE00 (vips_dE00) failed".to_string()),
        )
    }

    /// VipsdE76 (dE76), calculate dE76
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand input image
    pub fn dE76(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dE76",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DE76 (vips_dE76) failed".to_string()),
        )
    }

    /// VipsdECMC (dECMC), calculate dECMC
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand input image
    pub fn dECMC(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dECMC",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DEcmc (vips_dECMC) failed".to_string()),
        )
    }

    /// VipsForeignLoadDcRawFile (dcrawload), load RAW camera files (.3fr, .ari, .arw, .cap, .cin, .cr2, .cr3, .crw, .dcr, .dng, .erf, .fff, .iiq, .k25, .kdc, .mdc, .mos, .mrw, .nef, .nrw, .orf, .ori, .pef, .pxn, .raf, .raw, .rw2, .rwl, .sr2, .srf, .srw, .x3f), priority=100, untrusted, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn dcrawload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dcrawload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Dcrawload (vips_dcrawload) failed".to_string()),
        )
    }

    /// VipsForeignLoadDcRawFile (dcrawload), load RAW camera files (.3fr, .ari, .arw, .cap, .cin, .cr2, .cr3, .crw, .dcr, .dng, .erf, .fff, .iiq, .k25, .kdc, .mdc, .mos, .mrw, .nef, .nrw, .orf, .ori, .pef, .pxn, .raf, .raw, .rw2, .rwl, .sr2, .srf, .srw, .x3f), priority=100, untrusted, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// bitdepth: `i32` -> Number of bits to decode to
    ///
    /// half_size: `bool` -> Decode image at half size
    ///
    /// auto_brightness: `bool` -> Applies histogram based auto-brightness
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn dcrawload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dcrawload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Dcrawload (vips_dcrawload) failed".to_string()),
        )
    }

    /// VipsForeignLoadDcRawBuffer (dcrawload_buffer), load RAW camera files, priority=100, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn dcrawload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dcrawload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DcrawloadBuffer (vips_dcrawload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadDcRawBuffer (dcrawload_buffer), load RAW camera files, priority=100, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// bitdepth: `i32` -> Number of bits to decode to
    ///
    /// half_size: `bool` -> Decode image at half size
    ///
    /// auto_brightness: `bool` -> Applies histogram based auto-brightness
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn dcrawload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dcrawload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DcrawloadBuffer (vips_dcrawload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadDcRawSource (dcrawload_source), load RAW camera files, nocache, priority=100, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn dcrawload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dcrawload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DcrawloadSource (vips_dcrawload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadDcRawSource (dcrawload_source), load RAW camera files, nocache, priority=100, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// bitdepth: `i32` -> Number of bits to decode to
    ///
    /// half_size: `bool` -> Decode image at half size
    ///
    /// auto_brightness: `bool` -> Applies histogram based auto-brightness
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn dcrawload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "dcrawload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("DcrawloadSource (vips_dcrawload_source) failed".to_string()),
        )
    }

    /// VipsDeviate (deviate), find image standard deviation
    /// returns `f64` - Output value
    pub fn deviate(&self) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "deviate",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Deviate (vips_deviate) failed".to_string()),
        )
    }

    /// VipsDivide (divide), divide two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn divide(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "divide",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Divide (vips_divide) failed".to_string()),
        )
    }

    /// VipsDrawCircle (draw_circle), draw a circle on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// cx: `i32` -> Centre of draw_circle
    ///
    /// cy: `i32` -> Centre of draw_circle
    ///
    /// radius: `i32` -> Radius in pixels
    pub fn draw_circle(&self, ink: &[f64], cx: i32, cy: i32, radius: i32) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_circle",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set("cx", cx)
                .set("cy", cy)
                .set(
                    "radius",
                    radius,
                ),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawCircle (vips_draw_circle) failed".to_string()),
        )
    }

    /// VipsDrawCircle (draw_circle), draw a circle on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// cx: `i32` -> Centre of draw_circle
    ///
    /// cy: `i32` -> Centre of draw_circle
    ///
    /// radius: `i32` -> Radius in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// fill: `bool` -> Draw a solid object
    pub fn draw_circle_with_opts(
        &self,
        ink: &[f64],
        cx: i32,
        cy: i32,
        radius: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_circle",
            option
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set("cx", cx)
                .set("cy", cy)
                .set(
                    "radius",
                    radius,
                ),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawCircle (vips_draw_circle) failed".to_string()),
        )
    }

    /// VipsDrawFlood (draw_flood), flood-fill an area, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// x: `i32` -> DrawFlood start point
    ///
    /// y: `i32` -> DrawFlood start point
    pub fn draw_flood(&self, ink: &[f64], x: i32, y: i32) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_flood",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawFlood (vips_draw_flood) failed".to_string()),
        )
    }

    /// VipsDrawFlood (draw_flood), flood-fill an area, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// x: `i32` -> DrawFlood start point
    ///
    /// y: `i32` -> DrawFlood start point
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// test: `&VipsImage` -> Test pixels in this image
    ///
    /// equal: `bool` -> DrawFlood while equal to edge
    ///
    /// left: `&mut i32` -> Left edge of modified area
    ///
    /// top: `&mut i32` -> Top edge of modified area
    ///
    /// width: `&mut i32` -> Width of modified area
    ///
    /// height: `&mut i32` -> Height of modified area
    pub fn draw_flood_with_opts(
        &self,
        ink: &[f64],
        x: i32,
        y: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_flood",
            option
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawFlood (vips_draw_flood) failed".to_string()),
        )
    }

    /// VipsDrawImage (draw_image), paint an image into another image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// sub: `&VipsImage` -> Sub-image to insert into main image
    ///
    /// x: `i32` -> Draw image here
    ///
    /// y: `i32` -> Draw image here
    pub fn draw_image(&self, sub: &VipsImage, x: i32, y: i32) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_image",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set("sub", sub)
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawImage (vips_draw_image) failed".to_string()),
        )
    }

    /// VipsDrawImage (draw_image), paint an image into another image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// sub: `&VipsImage` -> Sub-image to insert into main image
    ///
    /// x: `i32` -> Draw image here
    ///
    /// y: `i32` -> Draw image here
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// mode: [`CombineMode`] -> Combining mode
    pub fn draw_image_with_opts(
        &self,
        sub: &VipsImage,
        x: i32,
        y: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_image",
            option
                .set(
                    "image",
                    &mut image_out,
                )
                .set("sub", sub)
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawImage (vips_draw_image) failed".to_string()),
        )
    }

    /// VipsDrawLine (draw_line), draw a line on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// x1: `i32` -> Start of draw_line
    ///
    /// y1: `i32` -> Start of draw_line
    ///
    /// x2: `i32` -> End of draw_line
    ///
    /// y2: `i32` -> End of draw_line
    pub fn draw_line(&self, ink: &[f64], x1: i32, y1: i32, x2: i32, y2: i32) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_line",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set("x1", x1)
                .set("y1", y1)
                .set("x2", x2)
                .set("y2", y2),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawLine (vips_draw_line) failed".to_string()),
        )
    }

    /// VipsDrawMask (draw_mask), draw a mask on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// mask: `&VipsImage` -> Mask of pixels to draw
    ///
    /// x: `i32` -> Draw mask here
    ///
    /// y: `i32` -> Draw mask here
    pub fn draw_mask(&self, ink: &[f64], mask: &VipsImage, x: i32, y: i32) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_mask",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set(
                    "mask",
                    mask,
                )
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawMask (vips_draw_mask) failed".to_string()),
        )
    }

    /// VipsDrawRect (draw_rect), paint a rectangle on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// left: `i32` -> Rect to fill
    ///
    /// top: `i32` -> Rect to fill
    ///
    /// width: `i32` -> Rect to fill
    ///
    /// height: `i32` -> Rect to fill
    pub fn draw_rect(
        &self,
        ink: &[f64],
        left: i32,
        top: i32,
        width: i32,
        height: i32,
    ) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_rect",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set(
                    "left",
                    left,
                )
                .set("top", top)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawRect (vips_draw_rect) failed".to_string()),
        )
    }

    /// VipsDrawRect (draw_rect), paint a rectangle on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// ink: `&[f64]` -> Color for pixels
    ///
    /// left: `i32` -> Rect to fill
    ///
    /// top: `i32` -> Rect to fill
    ///
    /// width: `i32` -> Rect to fill
    ///
    /// height: `i32` -> Rect to fill
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// fill: `bool` -> Draw a solid object
    pub fn draw_rect_with_opts(
        &self,
        ink: &[f64],
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_rect",
            option
                .set(
                    "image",
                    &mut image_out,
                )
                .set("ink", ink)
                .set(
                    "left",
                    left,
                )
                .set("top", top)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawRect (vips_draw_rect) failed".to_string()),
        )
    }

    /// VipsDrawSmudge (draw_smudge), blur a rectangle on an image, nocache
    /// returns `VipsImage` - Image to draw on
    ///
    /// left: `i32` -> Rect to fill
    ///
    /// top: `i32` -> Rect to fill
    ///
    /// width: `i32` -> Rect to fill
    ///
    /// height: `i32` -> Rect to fill
    pub fn draw_smudge(&self, left: i32, top: i32, width: i32, height: i32) -> Result<VipsImage> {
        let mut image_out = self.prepare_draw()?;
        let vips_op_response = call(
            "draw_smudge",
            VOption::new()
                .set(
                    "image",
                    &mut image_out,
                )
                .set(
                    "left",
                    left,
                )
                .set("top", top)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            image_out,
            Error::OperationError("DrawSmudge (vips_draw_smudge) failed".to_string()),
        )
    }

    /// VipsForeignSaveDzFile (dzsave), save image to deepzoom file, nocache (.dz, .szi), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn dzsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "dzsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Dzsave (vips_dzsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveDzFile (dzsave), save image to deepzoom file, nocache (.dz, .szi), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// imagename: `&str` -> Image name
    ///
    /// layout: [`ForeignDzLayout`] -> Directory layout
    ///
    /// suffix: `&str` -> Filename suffix for tiles
    ///
    /// overlap: `i32` -> Tile overlap in pixels
    ///
    /// tile_size: `i32` -> Tile size in pixels
    ///
    /// centre: `bool` -> Center image in tile
    ///
    /// depth: [`ForeignDzDepth`] -> Pyramid depth
    ///
    /// angle: [`Angle`] -> Rotate image during save
    ///
    /// container: [`ForeignDzContainer`] -> Pyramid container type
    ///
    /// compression: `i32` -> ZIP deflate compression level
    ///
    /// region_shrink: [`RegionShrink`] -> Method to shrink regions
    ///
    /// skip_blanks: `i32` -> Skip tiles which are nearly equal to the background
    ///
    /// id: `&str` -> Resource ID
    ///
    /// Q: `i32` -> Q factor
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn dzsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "dzsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Dzsave (vips_dzsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveDzBuffer (dzsave_buffer), save image to dz buffer, nocache (.dz, .szi), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    pub fn dzsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "dzsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("DzsaveBuffer (vips_dzsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveDzBuffer (dzsave_buffer), save image to dz buffer, nocache (.dz, .szi), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// imagename: `&str` -> Image name
    ///
    /// layout: [`ForeignDzLayout`] -> Directory layout
    ///
    /// suffix: `&str` -> Filename suffix for tiles
    ///
    /// overlap: `i32` -> Tile overlap in pixels
    ///
    /// tile_size: `i32` -> Tile size in pixels
    ///
    /// centre: `bool` -> Center image in tile
    ///
    /// depth: [`ForeignDzDepth`] -> Pyramid depth
    ///
    /// angle: [`Angle`] -> Rotate image during save
    ///
    /// container: [`ForeignDzContainer`] -> Pyramid container type
    ///
    /// compression: `i32` -> ZIP deflate compression level
    ///
    /// region_shrink: [`RegionShrink`] -> Method to shrink regions
    ///
    /// skip_blanks: `i32` -> Skip tiles which are nearly equal to the background
    ///
    /// id: `&str` -> Resource ID
    ///
    /// Q: `i32` -> Q factor
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn dzsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "dzsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("DzsaveBuffer (vips_dzsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveDzTarget (dzsave_target), save image to deepzoom target, nocache (.dz, .szi), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn dzsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "dzsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("DzsaveTarget (vips_dzsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveDzTarget (dzsave_target), save image to deepzoom target, nocache (.dz, .szi), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// imagename: `&str` -> Image name
    ///
    /// layout: [`ForeignDzLayout`] -> Directory layout
    ///
    /// suffix: `&str` -> Filename suffix for tiles
    ///
    /// overlap: `i32` -> Tile overlap in pixels
    ///
    /// tile_size: `i32` -> Tile size in pixels
    ///
    /// centre: `bool` -> Center image in tile
    ///
    /// depth: [`ForeignDzDepth`] -> Pyramid depth
    ///
    /// angle: [`Angle`] -> Rotate image during save
    ///
    /// container: [`ForeignDzContainer`] -> Pyramid container type
    ///
    /// compression: `i32` -> ZIP deflate compression level
    ///
    /// region_shrink: [`RegionShrink`] -> Method to shrink regions
    ///
    /// skip_blanks: `i32` -> Skip tiles which are nearly equal to the background
    ///
    /// id: `&str` -> Resource ID
    ///
    /// Q: `i32` -> Q factor
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn dzsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "dzsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("DzsaveTarget (vips_dzsave_target) failed".to_string()),
        )
    }

    /// VipsEmbed (embed), embed an image in a larger image
    /// returns `VipsImage` - Output image
    ///
    /// x: `i32` -> Left edge of input in output
    ///
    /// y: `i32` -> Top edge of input in output
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn embed(&self, x: i32, y: i32, width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "embed",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("x", x)
                .set("y", y)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Embed (vips_embed) failed".to_string()),
        )
    }

    /// VipsEmbed (embed), embed an image in a larger image
    /// returns `VipsImage` - Output image
    ///
    /// x: `i32` -> Left edge of input in output
    ///
    /// y: `i32` -> Top edge of input in output
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// extend: [`Extend`] -> How to generate the extra pixels
    ///
    /// background: `&[f64]` -> Color for background pixels
    pub fn embed_with_opts(
        &self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "embed",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("x", x)
                .set("y", y)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Embed (vips_embed) failed".to_string()),
        )
    }

    /// VipsExtractArea (extract_area), extract an area from an image
    /// returns `VipsImage` - Output image
    ///
    /// left: `i32` -> Left edge of extract area
    ///
    /// top: `i32` -> Top edge of extract area
    ///
    /// width: `i32` -> Width of extract area
    ///
    /// height: `i32` -> Height of extract area
    pub fn extract_area(&self, left: i32, top: i32, width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "extract_area",
            VOption::new()
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "left",
                    left,
                )
                .set("top", top)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ExtractArea (vips_extract_area) failed".to_string()),
        )
    }

    /// crop (extract_area), extract an area from an image
    /// returns `VipsImage` - Output image
    ///
    /// left: `i32` -> Left edge of extract area
    ///
    /// top: `i32` -> Top edge of extract area
    ///
    /// width: `i32` -> Width of extract area
    ///
    /// height: `i32` -> Height of extract area
    pub fn crop(&self, left: i32, top: i32, width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "crop",
            VOption::new()
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "left",
                    left,
                )
                .set("top", top)
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Crop (vips_crop) failed".to_string()),
        )
    }

    /// VipsExtractBand (extract_band), extract band from an image
    /// returns `VipsImage` - Output image
    ///
    /// band: `i32` -> Band to extract
    pub fn extract_band(&self, band: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "extract_band",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "band",
                    band,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ExtractBand (vips_extract_band) failed".to_string()),
        )
    }

    /// VipsExtractBand (extract_band), extract band from an image
    /// returns `VipsImage` - Output image
    ///
    /// band: `i32` -> Band to extract
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// n: `i32` -> Number of bands to extract
    pub fn extract_band_with_opts(&self, band: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "extract_band",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "band",
                    band,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ExtractBand (vips_extract_band) failed".to_string()),
        )
    }

    /// VipsEye (eye), make an image showing the eye's spatial response
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn eye(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "eye",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Eye (vips_eye) failed".to_string()),
        )
    }

    /// VipsEye (eye), make an image showing the eye's spatial response
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// factor: `f64` -> Maximum spatial frequency
    pub fn eye_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "eye",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Eye (vips_eye) failed".to_string()),
        )
    }

    /// VipsFalsecolour (falsecolour), false-color an image
    /// returns `VipsImage` - Output image
    pub fn falsecolour(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "falsecolour",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Falsecolour (vips_falsecolour) failed".to_string()),
        )
    }

    /// VipsFastcor (fastcor), fast correlation
    /// returns `VipsImage` - Output image
    ///
    /// refp: `&VipsImage` -> Input reference image
    pub fn fastcor(&self, refp: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fastcor",
            VOption::new()
                .set("in", self)
                .set(
                    "ref", refp,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Fastcor (vips_fastcor) failed".to_string()),
        )
    }

    /// VipsFillNearest (fill_nearest), fill image zeros with nearest non-zero pixel
    /// returns `VipsImage` - Value of nearest non-zero pixel
    pub fn fill_nearest(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fill_nearest",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("FillNearest (vips_fill_nearest) failed".to_string()),
        )
    }

    /// VipsFillNearest (fill_nearest), fill image zeros with nearest non-zero pixel
    /// returns `VipsImage` - Value of nearest non-zero pixel
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// distance: `&mut VipsImage` -> Distance to nearest non-zero pixel
    pub fn fill_nearest_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fill_nearest",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("FillNearest (vips_fill_nearest) failed".to_string()),
        )
    }

    /// VipsFindTrim (find_trim), search an image for non-edge areas
    /// Tuple (
    /// i32 - Left edge of image
    /// i32 - Top edge of extract area
    /// i32 - Width of extract area
    /// i32 - Height of extract area
    ///)
    pub fn find_trim(
        &self,
    ) -> Result<(
        i32,
        i32,
        i32,
        i32,
    )> {
        let mut left_out: i32 = 1;
        let mut top_out: i32 = 0;
        let mut width_out: i32 = 1;
        let mut height_out: i32 = 1;
        let vips_op_response = call(
            "find_trim",
            VOption::new()
                .set("in", self)
                .set(
                    "left",
                    &mut left_out,
                )
                .set(
                    "top",
                    &mut top_out,
                )
                .set(
                    "width",
                    &mut width_out,
                )
                .set(
                    "height",
                    &mut height_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            (
                left_out,
                top_out,
                width_out,
                height_out,
            ),
            Error::OperationError("FindTrim (vips_find_trim) failed".to_string()),
        )
    }

    /// VipsFindTrim (find_trim), search an image for non-edge areas
    /// Tuple (
    /// i32 - Left edge of image
    /// i32 - Top edge of extract area
    /// i32 - Width of extract area
    /// i32 - Height of extract area
    ///)
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// threshold: `f64` -> Object threshold
    ///
    /// background: `&[f64]` -> Color for background pixels
    ///
    /// line_art: `bool` -> Enable line art mode
    pub fn find_trim_with_opts(
        &self,
        option: VOption,
    ) -> Result<(
        i32,
        i32,
        i32,
        i32,
    )> {
        let mut left_out: i32 = 1;
        let mut top_out: i32 = 0;
        let mut width_out: i32 = 1;
        let mut height_out: i32 = 1;
        let vips_op_response = call(
            "find_trim",
            option
                .set("in", self)
                .set(
                    "left",
                    &mut left_out,
                )
                .set(
                    "top",
                    &mut top_out,
                )
                .set(
                    "width",
                    &mut width_out,
                )
                .set(
                    "height",
                    &mut height_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            (
                left_out,
                top_out,
                width_out,
                height_out,
            ),
            Error::OperationError("FindTrim (vips_find_trim) failed".to_string()),
        )
    }

    /// VipsForeignLoadFitsFile (fitsload), load a FITS image (.fits, .fit, .fts), priority=-50, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn fitsload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fitsload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Fitsload (vips_fitsload) failed".to_string()),
        )
    }

    /// VipsForeignLoadFitsFile (fitsload), load a FITS image (.fits, .fit, .fts), priority=-50, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn fitsload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fitsload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Fitsload (vips_fitsload) failed".to_string()),
        )
    }

    /// VipsForeignLoadFitsSource (fitsload_source), load FITS from a source, nocache, priority=-50, untrusted, is_a, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn fitsload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fitsload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("FitsloadSource (vips_fitsload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadFitsSource (fitsload_source), load FITS from a source, nocache, priority=-50, untrusted, is_a, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn fitsload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fitsload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("FitsloadSource (vips_fitsload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveFits (fitssave), save image to fits file, nocache (.fits, .fit, .fts), priority=0, untrusted,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn fitssave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "fitssave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Fitssave (vips_fitssave) failed".to_string()),
        )
    }

    /// VipsForeignSaveFits (fitssave), save image to fits file, nocache (.fits, .fit, .fts), priority=0, untrusted,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn fitssave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "fitssave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Fitssave (vips_fitssave) failed".to_string()),
        )
    }

    /// VipsFlatten (flatten), flatten alpha out of an image
    /// returns `VipsImage` - Output image
    pub fn flatten(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "flatten",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Flatten (vips_flatten) failed".to_string()),
        )
    }

    /// VipsFlatten (flatten), flatten alpha out of an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// max_alpha: `f64` -> Maximum value of alpha channel
    pub fn flatten_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "flatten",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Flatten (vips_flatten) failed".to_string()),
        )
    }

    /// VipsFlip (flip), flip an image
    /// returns `VipsImage` - Output image
    ///
    /// direction: `Direction` -> Direction to flip image
    pub fn flip(&self, direction: Direction) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "flip",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Flip (vips_flip) failed".to_string()),
        )
    }

    /// VipsFloat2rad (float2rad), transform float RGB to Radiance coding
    /// returns `VipsImage` - Output image
    pub fn float2rad(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "float2rad",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Float2Rad (vips_float2rad) failed".to_string()),
        )
    }

    /// VipsFractsurf (fractsurf), make a fractal surface
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// fractal_dimension: `f64` -> Fractal dimension
    pub fn fractsurf(width: i32, height: i32, fractal_dimension: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fractsurf",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "fractal_dimension",
                    fractal_dimension,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Fractsurf (vips_fractsurf) failed".to_string()),
        )
    }

    /// VipsFreqmult (freqmult), frequency-domain filtering
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input mask image
    pub fn freqmult(&self, mask: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "freqmult",
            VOption::new()
                .set("in", self)
                .set(
                    "mask",
                    mask,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Freqmult (vips_freqmult) failed".to_string()),
        )
    }

    /// VipsFwfft (fwfft), forward FFT
    /// returns `VipsImage` - Output image
    pub fn fwfft(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "fwfft",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Fwfft (vips_fwfft) failed".to_string()),
        )
    }

    /// VipsGamma (gamma), gamma an image
    /// returns `VipsImage` - Output image
    pub fn gamma(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gamma",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gamma (vips_gamma) failed".to_string()),
        )
    }

    /// VipsGamma (gamma), gamma an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// exponent: `f64` -> Gamma factor
    pub fn gamma_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gamma",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gamma (vips_gamma) failed".to_string()),
        )
    }

    /// VipsGaussblur (gaussblur), gaussian blur
    /// returns `VipsImage` - Output image
    ///
    /// sigma: `f64` -> Sigma of Gaussian
    pub fn gaussblur(&self, sigma: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gaussblur",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "sigma",
                    sigma,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gaussblur (vips_gaussblur) failed".to_string()),
        )
    }

    /// VipsGaussblur (gaussblur), gaussian blur
    /// returns `VipsImage` - Output image
    ///
    /// sigma: `f64` -> Sigma of Gaussian
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// min_ampl: `f64` -> Minimum amplitude of Gaussian
    ///
    /// precision: [`Precision`] -> Convolve with this precision
    pub fn gaussblur_with_opts(&self, sigma: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gaussblur",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "sigma",
                    sigma,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gaussblur (vips_gaussblur) failed".to_string()),
        )
    }

    /// VipsGaussmat (gaussmat), make a gaussian image
    /// returns `VipsImage` - Output image
    ///
    /// sigma: `f64` -> Sigma of Gaussian
    ///
    /// min_ampl: `f64` -> Minimum amplitude of Gaussian
    pub fn gaussmat(sigma: f64, min_ampl: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gaussmat",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "sigma",
                    sigma,
                )
                .set(
                    "min_ampl",
                    min_ampl,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gaussmat (vips_gaussmat) failed".to_string()),
        )
    }

    /// VipsGaussmat (gaussmat), make a gaussian image
    /// returns `VipsImage` - Output image
    ///
    /// sigma: `f64` -> Sigma of Gaussian
    ///
    /// min_ampl: `f64` -> Minimum amplitude of Gaussian
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// separable: `bool` -> Generate separable Gaussian
    ///
    /// precision: [`Precision`] -> Generate with this precision
    pub fn gaussmat_with_opts(sigma: f64, min_ampl: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gaussmat",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "sigma",
                    sigma,
                )
                .set(
                    "min_ampl",
                    min_ampl,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gaussmat (vips_gaussmat) failed".to_string()),
        )
    }

    /// VipsGaussnoise (gaussnoise), make a gaussnoise image, nocache
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn gaussnoise(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gaussnoise",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gaussnoise (vips_gaussnoise) failed".to_string()),
        )
    }

    /// VipsGaussnoise (gaussnoise), make a gaussnoise image, nocache
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// sigma: `f64` -> Standard deviation of pixels in generated image
    ///
    /// mean: `f64` -> Mean of pixels in generated image
    ///
    /// seed: `i32` -> Random number seed
    pub fn gaussnoise_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gaussnoise",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gaussnoise (vips_gaussnoise) failed".to_string()),
        )
    }

    /// VipsGetpoint (getpoint), read a point from an image
    /// returns `Vec<f64>` - Array of output values
    ///
    /// x: `i32` -> Point to read
    ///
    /// y: `i32` -> Point to read
    pub fn getpoint(&self, x: i32, y: i32) -> Result<Vec<f64>> {
        let mut out_array_out: Vec<f64> = Vec::new();
        let vips_op_response = call(
            "getpoint",
            VOption::new()
                .set("in", self)
                .set(
                    "out_array",
                    &mut out_array_out,
                )
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            out_array_out,
            Error::OperationError("Getpoint (vips_getpoint) failed".to_string()),
        )
    }

    /// VipsGetpoint (getpoint), read a point from an image
    /// returns `Vec<f64>` - Array of output values
    ///
    /// x: `i32` -> Point to read
    ///
    /// y: `i32` -> Point to read
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// unpack_complex: `bool` -> Complex pixels should be unpacked
    pub fn getpoint_with_opts(&self, x: i32, y: i32, option: VOption) -> Result<Vec<f64>> {
        let mut out_array_out: Vec<f64> = Vec::new();
        let vips_op_response = call(
            "getpoint",
            option
                .set("in", self)
                .set(
                    "out_array",
                    &mut out_array_out,
                )
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            out_array_out,
            Error::OperationError("Getpoint (vips_getpoint) failed".to_string()),
        )
    }

    /// VipsForeignLoadNsgifFile (gifload), load GIF with libnsgif (.gif), priority=50, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn gifload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gifload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gifload (vips_gifload) failed".to_string()),
        )
    }

    /// VipsForeignLoadNsgifFile (gifload), load GIF with libnsgif (.gif), priority=50, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// page: `i32` -> First page to load
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn gifload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gifload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gifload (vips_gifload) failed".to_string()),
        )
    }

    /// VipsForeignLoadNsgifBuffer (gifload_buffer), load GIF with libnsgif, priority=50, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn gifload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gifload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("GifloadBuffer (vips_gifload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadNsgifBuffer (gifload_buffer), load GIF with libnsgif, priority=50, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// page: `i32` -> First page to load
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn gifload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gifload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("GifloadBuffer (vips_gifload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadNsgifSource (gifload_source), load gif from source, nocache, priority=50, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn gifload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gifload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("GifloadSource (vips_gifload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadNsgifSource (gifload_source), load gif from source, nocache, priority=50, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// page: `i32` -> First page to load
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn gifload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gifload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("GifloadSource (vips_gifload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveCgifFile (gifsave), save as gif, nocache (.gif), priority=0, rgb alpha
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn gifsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "gifsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Gifsave (vips_gifsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveCgifFile (gifsave), save as gif, nocache (.gif), priority=0, rgb alpha
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// dither: `f64` -> Amount of dithering
    ///
    /// effort: `i32` -> Quantisation effort
    ///
    /// bitdepth: `i32` -> Number of bits per pixel
    ///
    /// interframe_maxerror: `f64` -> Maximum inter-frame error for transparency
    ///
    /// reuse: `bool` -> Reuse palette from input
    ///
    /// interpalette_maxerror: `f64` -> Maximum inter-palette error for palette reusage
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) GIF
    ///
    /// keep_duplicate_frames: `bool` -> Keep duplicate frames in the output instead of combining them
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn gifsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "gifsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Gifsave (vips_gifsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveCgifBuffer (gifsave_buffer), save as gif, nocache (.gif), priority=0, rgb alpha
    /// returns `Vec<u8>` - Buffer to save to
    pub fn gifsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "gifsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("GifsaveBuffer (vips_gifsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveCgifBuffer (gifsave_buffer), save as gif, nocache (.gif), priority=0, rgb alpha
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// dither: `f64` -> Amount of dithering
    ///
    /// effort: `i32` -> Quantisation effort
    ///
    /// bitdepth: `i32` -> Number of bits per pixel
    ///
    /// interframe_maxerror: `f64` -> Maximum inter-frame error for transparency
    ///
    /// reuse: `bool` -> Reuse palette from input
    ///
    /// interpalette_maxerror: `f64` -> Maximum inter-palette error for palette reusage
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) GIF
    ///
    /// keep_duplicate_frames: `bool` -> Keep duplicate frames in the output instead of combining them
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn gifsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "gifsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("GifsaveBuffer (vips_gifsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveCgifTarget (gifsave_target), save as gif, nocache (.gif), priority=0, rgb alpha
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn gifsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "gifsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("GifsaveTarget (vips_gifsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveCgifTarget (gifsave_target), save as gif, nocache (.gif), priority=0, rgb alpha
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// dither: `f64` -> Amount of dithering
    ///
    /// effort: `i32` -> Quantisation effort
    ///
    /// bitdepth: `i32` -> Number of bits per pixel
    ///
    /// interframe_maxerror: `f64` -> Maximum inter-frame error for transparency
    ///
    /// reuse: `bool` -> Reuse palette from input
    ///
    /// interpalette_maxerror: `f64` -> Maximum inter-palette error for palette reusage
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) GIF
    ///
    /// keep_duplicate_frames: `bool` -> Keep duplicate frames in the output instead of combining them
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn gifsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "gifsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("GifsaveTarget (vips_gifsave_target) failed".to_string()),
        )
    }

    /// VipsGlobalbalance (globalbalance), global balance an image mosaic
    /// returns `VipsImage` - Output image
    pub fn globalbalance(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "globalbalance",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Globalbalance (vips_globalbalance) failed".to_string()),
        )
    }

    /// VipsGlobalbalance (globalbalance), global balance an image mosaic
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// gamma: `f64` -> Image gamma
    ///
    /// int_output: `bool` -> Integer output
    pub fn globalbalance_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "globalbalance",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Globalbalance (vips_globalbalance) failed".to_string()),
        )
    }

    /// VipsGravity (gravity), place an image within a larger image with a certain gravity
    /// returns `VipsImage` - Output image
    ///
    /// direction: `CompassDirection` -> Direction to place image within width/height
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn gravity(
        &self,
        direction: CompassDirection,
        width: i32,
        height: i32,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gravity",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gravity (vips_gravity) failed".to_string()),
        )
    }

    /// VipsGravity (gravity), place an image within a larger image with a certain gravity
    /// returns `VipsImage` - Output image
    ///
    /// direction: `CompassDirection` -> Direction to place image within width/height
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// extend: [`Extend`] -> How to generate the extra pixels
    ///
    /// background: `&[f64]` -> Color for background pixels
    pub fn gravity_with_opts(
        &self,
        direction: CompassDirection,
        width: i32,
        height: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "gravity",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Gravity (vips_gravity) failed".to_string()),
        )
    }

    /// VipsGrey (grey), make a grey ramp image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn grey(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "grey",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Grey (vips_grey) failed".to_string()),
        )
    }

    /// VipsGrey (grey), make a grey ramp image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    pub fn grey_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "grey",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Grey (vips_grey) failed".to_string()),
        )
    }

    /// VipsGrid (grid), grid an image
    /// returns `VipsImage` - Output image
    ///
    /// tile_height: `i32` -> Chop into tiles this high
    ///
    /// across: `i32` -> Number of tiles across
    ///
    /// down: `i32` -> Number of tiles down
    pub fn grid(&self, tile_height: i32, across: i32, down: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "grid",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "tile_height",
                    tile_height,
                )
                .set(
                    "across",
                    across,
                )
                .set(
                    "down",
                    down,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Grid (vips_grid) failed".to_string()),
        )
    }

    /// VipsForeignLoadHeifFile (heifload), load a HEIF image (.heic, .heif, .avif), priority=150, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn heifload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "heifload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Heifload (vips_heifload) failed".to_string()),
        )
    }

    /// VipsForeignLoadHeifFile (heifload), load a HEIF image (.heic, .heif, .avif), priority=150, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// thumbnail: `bool` -> Fetch thumbnail image
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn heifload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "heifload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Heifload (vips_heifload) failed".to_string()),
        )
    }

    /// VipsForeignLoadHeifBuffer (heifload_buffer), load a HEIF image, priority=150, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn heifload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "heifload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HeifloadBuffer (vips_heifload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadHeifBuffer (heifload_buffer), load a HEIF image, priority=150, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// thumbnail: `bool` -> Fetch thumbnail image
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn heifload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "heifload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HeifloadBuffer (vips_heifload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadHeifSource (heifload_source), load a HEIF image, nocache, priority=150, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn heifload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "heifload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HeifloadSource (vips_heifload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadHeifSource (heifload_source), load a HEIF image, nocache, priority=150, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// thumbnail: `bool` -> Fetch thumbnail image
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn heifload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "heifload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HeifloadSource (vips_heifload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveHeifFile (heifsave), save image in HEIF format, nocache (.heic, .heif, .avif), priority=0, rgb alpha cicp
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn heifsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "heifsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Heifsave (vips_heifsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveHeifFile (heifsave), save image in HEIF format, nocache (.heic, .heif, .avif), priority=0, rgb alpha cicp
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// bitdepth: `i32` -> Number of bits per pixel
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// compression: [`ForeignHeifCompression`] -> Compression format
    ///
    /// effort: `i32` -> CPU effort
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// encoder: [`ForeignHeifEncoder`] -> Select encoder to use
    ///
    /// tune: `&str` -> Tuning parameters
    ///
    /// options: `&str` -> Encoder-specific options
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn heifsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "heifsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Heifsave (vips_heifsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveHeifBuffer (heifsave_buffer), save image in HEIF format, nocache (.heic, .heif), priority=0, rgb alpha cicp
    /// returns `Vec<u8>` - Buffer to save to
    pub fn heifsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "heifsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("HeifsaveBuffer (vips_heifsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveHeifBuffer (heifsave_buffer), save image in HEIF format, nocache (.heic, .heif), priority=0, rgb alpha cicp
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// bitdepth: `i32` -> Number of bits per pixel
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// compression: [`ForeignHeifCompression`] -> Compression format
    ///
    /// effort: `i32` -> CPU effort
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// encoder: [`ForeignHeifEncoder`] -> Select encoder to use
    ///
    /// tune: `&str` -> Tuning parameters
    ///
    /// options: `&str` -> Encoder-specific options
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn heifsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "heifsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("HeifsaveBuffer (vips_heifsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveHeifTarget (heifsave_target), save image in HEIF format, nocache (.heic, .heif), priority=0, rgb alpha cicp
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn heifsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "heifsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("HeifsaveTarget (vips_heifsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveHeifTarget (heifsave_target), save image in HEIF format, nocache (.heic, .heif), priority=0, rgb alpha cicp
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// bitdepth: `i32` -> Number of bits per pixel
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// compression: [`ForeignHeifCompression`] -> Compression format
    ///
    /// effort: `i32` -> CPU effort
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// encoder: [`ForeignHeifEncoder`] -> Select encoder to use
    ///
    /// tune: `&str` -> Tuning parameters
    ///
    /// options: `&str` -> Encoder-specific options
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn heifsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "heifsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("HeifsaveTarget (vips_heifsave_target) failed".to_string()),
        )
    }

    /// VipsHistCum (hist_cum), form cumulative histogram
    /// returns `VipsImage` - Output image
    pub fn hist_cum(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_cum",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistCum (vips_hist_cum) failed".to_string()),
        )
    }

    /// VipsHistEntropy (hist_entropy), estimate image entropy
    /// returns `f64` - Output value
    pub fn hist_entropy(&self) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "hist_entropy",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistEntropy (vips_hist_entropy) failed".to_string()),
        )
    }

    /// VipsHistEqual (hist_equal), histogram equalisation
    /// returns `VipsImage` - Output image
    pub fn hist_equal(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_equal",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistEqual (vips_hist_equal) failed".to_string()),
        )
    }

    /// VipsHistEqual (hist_equal), histogram equalisation
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// band: `i32` -> Equalise with this band
    pub fn hist_equal_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_equal",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistEqual (vips_hist_equal) failed".to_string()),
        )
    }

    /// VipsHistFind (hist_find), find image histogram
    /// returns `VipsImage` - Output histogram
    pub fn hist_find(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_find",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistFind (vips_hist_find) failed".to_string()),
        )
    }

    /// VipsHistFind (hist_find), find image histogram
    /// returns `VipsImage` - Output histogram
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// band: `i32` -> Find histogram of band
    pub fn hist_find_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_find",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistFind (vips_hist_find) failed".to_string()),
        )
    }

    /// VipsHistFindIndexed (hist_find_indexed), find indexed image histogram
    /// returns `VipsImage` - Output histogram
    ///
    /// index: `&VipsImage` -> Index image
    pub fn hist_find_indexed(&self, index: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_find_indexed",
            VOption::new()
                .set("in", self)
                .set(
                    "index",
                    index,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistFindIndexed (vips_hist_find_indexed) failed".to_string()),
        )
    }

    /// VipsHistFindIndexed (hist_find_indexed), find indexed image histogram
    /// returns `VipsImage` - Output histogram
    ///
    /// index: `&VipsImage` -> Index image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// combine: [`Combine`] -> Combine bins like this
    pub fn hist_find_indexed_with_opts(
        &self,
        index: &VipsImage,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_find_indexed",
            option
                .set("in", self)
                .set(
                    "index",
                    index,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistFindIndexed (vips_hist_find_indexed) failed".to_string()),
        )
    }

    /// VipsHistFindNDim (hist_find_ndim), find n-dimensional image histogram
    /// returns `VipsImage` - Output histogram
    pub fn hist_find_ndim(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_find_ndim",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistFindNdim (vips_hist_find_ndim) failed".to_string()),
        )
    }

    /// VipsHistFindNDim (hist_find_ndim), find n-dimensional image histogram
    /// returns `VipsImage` - Output histogram
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// bins: `i32` -> Number of bins in each dimension
    pub fn hist_find_ndim_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_find_ndim",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistFindNdim (vips_hist_find_ndim) failed".to_string()),
        )
    }

    /// VipsHistIsmonotonic (hist_ismonotonic), test for monotonicity
    /// returns `bool` - true if in is monotonic
    pub fn hist_ismonotonic(&self) -> Result<bool> {
        let mut monotonic_out: bool = false;
        let vips_op_response = call(
            "hist_ismonotonic",
            VOption::new()
                .set("in", self)
                .set(
                    "monotonic",
                    &mut monotonic_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            monotonic_out,
            Error::OperationError("HistIsmonotonic (vips_hist_ismonotonic) failed".to_string()),
        )
    }

    /// VipsHistLocal (hist_local), local histogram equalisation
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Window width in pixels
    ///
    /// height: `i32` -> Window height in pixels
    pub fn hist_local(&self, width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_local",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistLocal (vips_hist_local) failed".to_string()),
        )
    }

    /// VipsHistLocal (hist_local), local histogram equalisation
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Window width in pixels
    ///
    /// height: `i32` -> Window height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// max_slope: `i32` -> Maximum slope (CLAHE)
    pub fn hist_local_with_opts(
        &self,
        width: i32,
        height: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_local",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistLocal (vips_hist_local) failed".to_string()),
        )
    }

    /// VipsHistMatch (hist_match), match two histograms
    /// returns `VipsImage` - Output image
    ///
    /// refp: `&VipsImage` -> Reference histogram
    pub fn hist_match(&self, refp: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_match",
            VOption::new()
                .set("in", self)
                .set(
                    "ref", refp,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistMatch (vips_hist_match) failed".to_string()),
        )
    }

    /// VipsHistNorm (hist_norm), normalise histogram
    /// returns `VipsImage` - Output image
    pub fn hist_norm(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_norm",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistNorm (vips_hist_norm) failed".to_string()),
        )
    }

    /// VipsHistPlot (hist_plot), plot histogram
    /// returns `VipsImage` - Output image
    pub fn hist_plot(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hist_plot",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HistPlot (vips_hist_plot) failed".to_string()),
        )
    }

    /// VipsHoughCircle (hough_circle), find hough circle transform
    /// returns `VipsImage` - Output image
    pub fn hough_circle(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hough_circle",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HoughCircle (vips_hough_circle) failed".to_string()),
        )
    }

    /// VipsHoughCircle (hough_circle), find hough circle transform
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// scale: `i32` -> Scale down dimensions by this factor
    ///
    /// min_radius: `i32` -> Smallest radius to search for
    ///
    /// max_radius: `i32` -> Largest radius to search for
    pub fn hough_circle_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hough_circle",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HoughCircle (vips_hough_circle) failed".to_string()),
        )
    }

    /// VipsHoughLine (hough_line), find hough line transform
    /// returns `VipsImage` - Output image
    pub fn hough_line(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hough_line",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HoughLine (vips_hough_line) failed".to_string()),
        )
    }

    /// VipsHoughLine (hough_line), find hough line transform
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// width: `i32` -> Horizontal size of parameter space
    ///
    /// height: `i32` -> Vertical size of parameter space
    pub fn hough_line_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "hough_line",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("HoughLine (vips_hough_line) failed".to_string()),
        )
    }

    /// VipsIccExport (icc_export), output to device with ICC profile
    /// returns `VipsImage` - Output image
    pub fn icc_export(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "icc_export",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("IccExport (vips_icc_export) failed".to_string()),
        )
    }

    /// VipsIccExport (icc_export), output to device with ICC profile
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// pcs: [`PCS`] -> Set Profile Connection Space
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// black_point_compensation: `bool` -> Enable black point compensation
    ///
    /// output_profile: `&str` -> Filename to load output profile from
    ///
    /// depth: `i32` -> Output device space depth in bits
    pub fn icc_export_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "icc_export",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("IccExport (vips_icc_export) failed".to_string()),
        )
    }

    /// VipsIccImport (icc_import), import from device with ICC profile
    /// returns `VipsImage` - Output image
    pub fn icc_import(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "icc_import",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("IccImport (vips_icc_import) failed".to_string()),
        )
    }

    /// VipsIccImport (icc_import), import from device with ICC profile
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// pcs: [`PCS`] -> Set Profile Connection Space
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// black_point_compensation: `bool` -> Enable black point compensation
    ///
    /// embedded: `bool` -> Use embedded input profile, if available
    ///
    /// input_profile: `&str` -> Filename to load input profile from
    pub fn icc_import_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "icc_import",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("IccImport (vips_icc_import) failed".to_string()),
        )
    }

    /// VipsIccTransform (icc_transform), transform between devices with ICC profiles
    /// returns `VipsImage` - Output image
    ///
    /// output_profile: `&str` -> Filename to load output profile from
    pub fn icc_transform(&self, output_profile: &str) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "icc_transform",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "output_profile",
                    output_profile,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("IccTransform (vips_icc_transform) failed".to_string()),
        )
    }

    /// VipsIccTransform (icc_transform), transform between devices with ICC profiles
    /// returns `VipsImage` - Output image
    ///
    /// output_profile: `&str` -> Filename to load output profile from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// pcs: [`PCS`] -> Set Profile Connection Space
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// black_point_compensation: `bool` -> Enable black point compensation
    ///
    /// embedded: `bool` -> Use embedded input profile, if available
    ///
    /// input_profile: `&str` -> Filename to load input profile from
    ///
    /// depth: `i32` -> Output device space depth in bits
    pub fn icc_transform_with_opts(
        &self,
        output_profile: &str,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "icc_transform",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "output_profile",
                    output_profile,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("IccTransform (vips_icc_transform) failed".to_string()),
        )
    }

    /// VipsIdentity (identity), make a 1D image where pixel values are indexes
    /// returns `VipsImage` - Output image
    pub fn identity() -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "identity",
            VOption::new().set(
                "out",
                &mut out_out,
            ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Identity (vips_identity) failed".to_string()),
        )
    }

    /// VipsIdentity (identity), make a 1D image where pixel values are indexes
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// bands: `i32` -> Number of bands in LUT
    ///
    /// ushort: `bool` -> Create a 16-bit LUT
    ///
    /// size: `i32` -> Size of 16-bit LUT
    pub fn identity_with_opts(option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "identity",
            option.set(
                "out",
                &mut out_out,
            ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Identity (vips_identity) failed".to_string()),
        )
    }

    /// VipsIfthenelse (ifthenelse), ifthenelse an image
    /// returns `VipsImage` - Output image
    ///
    /// in1: `&VipsImage` -> Source for TRUE pixels
    ///
    /// in2: `&VipsImage` -> Source for FALSE pixels
    pub fn ifthenelse(&self, in1: &VipsImage, in2: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ifthenelse",
            VOption::new()
                .set(
                    "cond",
                    self,
                )
                .set("in1", in1)
                .set("in2", in2)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Ifthenelse (vips_ifthenelse) failed".to_string()),
        )
    }

    /// VipsIfthenelse (ifthenelse), ifthenelse an image
    /// returns `VipsImage` - Output image
    ///
    /// in1: `&VipsImage` -> Source for TRUE pixels
    ///
    /// in2: `&VipsImage` -> Source for FALSE pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// blend: `bool` -> Blend smoothly between then and else parts
    pub fn ifthenelse_with_opts(
        &self,
        in1: &VipsImage,
        in2: &VipsImage,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ifthenelse",
            option
                .set(
                    "cond",
                    self,
                )
                .set("in1", in1)
                .set("in2", in2)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Ifthenelse (vips_ifthenelse) failed".to_string()),
        )
    }

    /// VipsInsert (insert), insert image @sub into @main at @x, @y
    /// returns `VipsImage` - Output image
    ///
    /// sub: `&VipsImage` -> Sub-image to insert into main image
    ///
    /// x: `i32` -> Left edge of sub in main
    ///
    /// y: `i32` -> Top edge of sub in main
    pub fn insert(&self, sub: &VipsImage, x: i32, y: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "insert",
            VOption::new()
                .set(
                    "main",
                    self,
                )
                .set("sub", sub)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Insert (vips_insert) failed".to_string()),
        )
    }

    /// VipsInsert (insert), insert image @sub into @main at @x, @y
    /// returns `VipsImage` - Output image
    ///
    /// sub: `&VipsImage` -> Sub-image to insert into main image
    ///
    /// x: `i32` -> Left edge of sub in main
    ///
    /// y: `i32` -> Top edge of sub in main
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// expand: `bool` -> Expand output to hold all of both inputs
    ///
    /// background: `&[f64]` -> Color for new pixels
    pub fn insert_with_opts(
        &self,
        sub: &VipsImage,
        x: i32,
        y: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "insert",
            option
                .set(
                    "main",
                    self,
                )
                .set("sub", sub)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("x", x)
                .set("y", y),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Insert (vips_insert) failed".to_string()),
        )
    }

    /// VipsInvert (invert), invert an image
    /// returns `VipsImage` - Output image
    pub fn invert(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "invert",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Invert (vips_invert) failed".to_string()),
        )
    }

    /// VipsInvertlut (invertlut), build an inverted look-up table
    /// returns `VipsImage` - Output image
    pub fn invertlut(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "invertlut",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Invertlut (vips_invertlut) failed".to_string()),
        )
    }

    /// VipsInvertlut (invertlut), build an inverted look-up table
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// size: `i32` -> LUT size to generate
    pub fn invertlut_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "invertlut",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Invertlut (vips_invertlut) failed".to_string()),
        )
    }

    /// VipsInvfft (invfft), inverse FFT
    /// returns `VipsImage` - Output image
    pub fn invfft(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "invfft",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Invfft (vips_invfft) failed".to_string()),
        )
    }

    /// VipsInvfft (invfft), inverse FFT
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// real: `bool` -> Output only the real part of the transform
    pub fn invfft_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "invfft",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Invfft (vips_invfft) failed".to_string()),
        )
    }

    /// VipsJoin (join), join a pair of images
    /// returns `VipsImage` - Output image
    ///
    /// in2: `&VipsImage` -> Second input image
    ///
    /// direction: `Direction` -> Join left-right or up-down
    pub fn join(&self, in2: &VipsImage, direction: Direction) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "join",
            VOption::new()
                .set(
                    "in1", self,
                )
                .set("in2", in2)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Join (vips_join) failed".to_string()),
        )
    }

    /// VipsJoin (join), join a pair of images
    /// returns `VipsImage` - Output image
    ///
    /// in2: `&VipsImage` -> Second input image
    ///
    /// direction: `Direction` -> Join left-right or up-down
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// expand: `bool` -> Expand output to hold all of both inputs
    ///
    /// shim: `i32` -> Pixels between images
    ///
    /// background: `&[f64]` -> Colour for new pixels
    ///
    /// align: [`Align`] -> Align on the low, centre or high coordinate edge
    pub fn join_with_opts(
        &self,
        in2: &VipsImage,
        direction: Direction,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "join",
            option
                .set(
                    "in1", self,
                )
                .set("in2", in2)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Join (vips_join) failed".to_string()),
        )
    }

    /// VipsForeignLoadJp2kFile (jp2kload), load JPEG2000 image (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn jp2kload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jp2kload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jp2Kload (vips_jp2kload) failed".to_string()),
        )
    }

    /// VipsForeignLoadJp2kFile (jp2kload), load JPEG2000 image (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> Load this page from the image
    ///
    /// oneshot: `bool` -> Load images a frame at a time
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jp2kload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jp2kload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jp2Kload (vips_jp2kload) failed".to_string()),
        )
    }

    /// VipsForeignLoadJp2kBuffer (jp2kload_buffer), load JPEG2000 image, priority=0, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn jp2kload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jp2kload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jp2KloadBuffer (vips_jp2kload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadJp2kBuffer (jp2kload_buffer), load JPEG2000 image, priority=0, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> Load this page from the image
    ///
    /// oneshot: `bool` -> Load images a frame at a time
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jp2kload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jp2kload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jp2KloadBuffer (vips_jp2kload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadJp2kSource (jp2kload_source), load JPEG2000 image, nocache, priority=0, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn jp2kload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jp2kload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jp2KloadSource (vips_jp2kload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadJp2kSource (jp2kload_source), load JPEG2000 image, nocache, priority=0, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> Load this page from the image
    ///
    /// oneshot: `bool` -> Load images a frame at a time
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jp2kload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jp2kload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jp2KloadSource (vips_jp2kload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveJp2kFile (jp2ksave), save image in JPEG2000 format, nocache (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn jp2ksave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "jp2ksave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jp2Ksave (vips_jp2ksave) failed".to_string()),
        )
    }

    /// VipsForeignSaveJp2kFile (jp2ksave), save image in JPEG2000 format, nocache (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// Q: `i32` -> Q factor
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jp2ksave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jp2ksave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jp2Ksave (vips_jp2ksave) failed".to_string()),
        )
    }

    /// VipsForeignSaveJp2kBuffer (jp2ksave_buffer), save image in JPEG2000 format, nocache (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted,
    /// returns `Vec<u8>` - Buffer to save to
    pub fn jp2ksave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "jp2ksave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("Jp2KsaveBuffer (vips_jp2ksave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveJp2kBuffer (jp2ksave_buffer), save image in JPEG2000 format, nocache (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted,
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// Q: `i32` -> Q factor
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jp2ksave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "jp2ksave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("Jp2KsaveBuffer (vips_jp2ksave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveJp2kTarget (jp2ksave_target), save image in JPEG2000 format, nocache (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn jp2ksave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "jp2ksave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jp2KsaveTarget (vips_jp2ksave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveJp2kTarget (jp2ksave_target), save image in JPEG2000 format, nocache (.j2k, .jp2, .jpt, .j2c, .jpc), priority=0, untrusted,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// Q: `i32` -> Q factor
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jp2ksave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jp2ksave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jp2KsaveTarget (vips_jp2ksave_target) failed".to_string()),
        )
    }

    /// VipsForeignLoadJpegFile (jpegload), load jpeg from file (.jpg, .jpeg, .jpe, .jfif), priority=150, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn jpegload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jpegload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jpegload (vips_jpegload) failed".to_string()),
        )
    }

    /// VipsForeignLoadJpegFile (jpegload), load jpeg from file (.jpg, .jpeg, .jpe, .jfif), priority=150, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shrink: `i32` -> Shrink factor on load
    ///
    /// autorotate: `bool` -> Rotate image using exif orientation
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jpegload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jpegload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jpegload (vips_jpegload) failed".to_string()),
        )
    }

    /// VipsForeignLoadJpegBuffer (jpegload_buffer), load jpeg from buffer, priority=150, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn jpegload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jpegload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JpegloadBuffer (vips_jpegload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadJpegBuffer (jpegload_buffer), load jpeg from buffer, priority=150, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shrink: `i32` -> Shrink factor on load
    ///
    /// autorotate: `bool` -> Rotate image using exif orientation
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jpegload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jpegload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JpegloadBuffer (vips_jpegload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadJpegSource (jpegload_source), load image from jpeg source, nocache, priority=150, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn jpegload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jpegload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JpegloadSource (vips_jpegload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadJpegSource (jpegload_source), load image from jpeg source, nocache, priority=150, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shrink: `i32` -> Shrink factor on load
    ///
    /// autorotate: `bool` -> Rotate image using exif orientation
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jpegload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jpegload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JpegloadSource (vips_jpegload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegFile (jpegsave), save as jpeg, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn jpegsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "jpegsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jpegsave (vips_jpegsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegFile (jpegsave), save as jpeg, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jpegsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jpegsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jpegsave (vips_jpegsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegBuffer (jpegsave_buffer), save as jpeg, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    pub fn jpegsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "jpegsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("JpegsaveBuffer (vips_jpegsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegBuffer (jpegsave_buffer), save as jpeg, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jpegsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "jpegsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("JpegsaveBuffer (vips_jpegsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegMime (jpegsave_mime), save image to jpeg mime, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    pub fn jpegsave_mime(&self) -> Result<()> {
        let vips_op_response = call(
            "jpegsave_mime",
            VOption::new().set("in", self),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("JpegsaveMime (vips_jpegsave_mime) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegMime (jpegsave_mime), save image to jpeg mime, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jpegsave_mime_with_opts(&self, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jpegsave_mime",
            option.set("in", self),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("JpegsaveMime (vips_jpegsave_mime) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegTarget (jpegsave_target), save as jpeg, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn jpegsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "jpegsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("JpegsaveTarget (vips_jpegsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveJpegTarget (jpegsave_target), save as jpeg, nocache (.jpg, .jpeg, .jpe, .jfif), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jpegsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jpegsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("JpegsaveTarget (vips_jpegsave_target) failed".to_string()),
        )
    }

    /// VipsForeignLoadJxlFile (jxlload), load JPEG-XL image (.jxl), priority=0, untrusted, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn jxlload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jxlload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jxlload (vips_jxlload) failed".to_string()),
        )
    }

    /// VipsForeignLoadJxlFile (jxlload), load JPEG-XL image (.jxl), priority=0, untrusted, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jxlload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jxlload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Jxlload (vips_jxlload) failed".to_string()),
        )
    }

    /// VipsForeignLoadJxlBuffer (jxlload_buffer), load JPEG-XL image, priority=0, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn jxlload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jxlload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JxlloadBuffer (vips_jxlload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadJxlBuffer (jxlload_buffer), load JPEG-XL image, priority=0, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jxlload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jxlload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JxlloadBuffer (vips_jxlload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadJxlSource (jxlload_source), load JPEG-XL image, nocache, priority=0, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn jxlload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jxlload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JxlloadSource (vips_jxlload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadJxlSource (jxlload_source), load JPEG-XL image, nocache, priority=0, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn jxlload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "jxlload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("JxlloadSource (vips_jxlload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveJxlFile (jxlsave), save image in JPEG-XL format, nocache (.jxl), priority=0, untrusted, mono rgb alpha cicp scrgb
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn jxlsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "jxlsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jxlsave (vips_jxlsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveJxlFile (jxlsave), save image in JPEG-XL format, nocache (.jxl), priority=0, untrusted, mono rgb alpha cicp scrgb
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tier: `i32` -> Decode speed tier
    ///
    /// distance: `f64` -> Target butteraugli distance
    ///
    /// effort: `i32` -> Encoding effort
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// Q: `i32` -> Quality factor
    ///
    /// bitdepth: `i32` -> Bit depth
    ///
    /// interlace: `bool` -> Enable progressive (interlaced) encoding
    ///
    /// progressive: `bool` -> Enable progressive encoding
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jxlsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jxlsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Jxlsave (vips_jxlsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveJxlBuffer (jxlsave_buffer), save image in JPEG-XL format, nocache (.jxl), priority=0, untrusted, mono rgb alpha cicp scrgb
    /// returns `Vec<u8>` - Buffer to save to
    pub fn jxlsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "jxlsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("JxlsaveBuffer (vips_jxlsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveJxlBuffer (jxlsave_buffer), save image in JPEG-XL format, nocache (.jxl), priority=0, untrusted, mono rgb alpha cicp scrgb
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tier: `i32` -> Decode speed tier
    ///
    /// distance: `f64` -> Target butteraugli distance
    ///
    /// effort: `i32` -> Encoding effort
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// Q: `i32` -> Quality factor
    ///
    /// bitdepth: `i32` -> Bit depth
    ///
    /// interlace: `bool` -> Enable progressive (interlaced) encoding
    ///
    /// progressive: `bool` -> Enable progressive encoding
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jxlsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "jxlsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("JxlsaveBuffer (vips_jxlsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveJxlTarget (jxlsave_target), save image in JPEG-XL format, nocache (.jxl), priority=0, untrusted, mono rgb alpha cicp scrgb
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn jxlsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "jxlsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("JxlsaveTarget (vips_jxlsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveJxlTarget (jxlsave_target), save image in JPEG-XL format, nocache (.jxl), priority=0, untrusted, mono rgb alpha cicp scrgb
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tier: `i32` -> Decode speed tier
    ///
    /// distance: `f64` -> Target butteraugli distance
    ///
    /// effort: `i32` -> Encoding effort
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// Q: `i32` -> Quality factor
    ///
    /// bitdepth: `i32` -> Bit depth
    ///
    /// interlace: `bool` -> Enable progressive (interlaced) encoding
    ///
    /// progressive: `bool` -> Enable progressive encoding
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn jxlsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "jxlsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("JxlsaveTarget (vips_jxlsave_target) failed".to_string()),
        )
    }

    /// VipsLabelregions (labelregions), label regions in an image
    /// returns `VipsImage` - Mask of region labels
    pub fn labelregions(&self) -> Result<VipsImage> {
        let mut mask_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "labelregions",
            VOption::new()
                .set("in", self)
                .set(
                    "mask",
                    &mut mask_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            mask_out,
            Error::OperationError("Labelregions (vips_labelregions) failed".to_string()),
        )
    }

    /// VipsLabelregions (labelregions), label regions in an image
    /// returns `VipsImage` - Mask of region labels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// segments: `&mut i32` -> Number of discrete contiguous regions
    pub fn labelregions_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut mask_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "labelregions",
            option
                .set("in", self)
                .set(
                    "mask",
                    &mut mask_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            mask_out,
            Error::OperationError("Labelregions (vips_labelregions) failed".to_string()),
        )
    }

    /// VipsLinear (linear), calculate (a * in + b)
    /// returns `VipsImage` - Output image
    ///
    /// a: `&[f64]` -> Multiply by this
    ///
    /// b: `&[f64]` -> Add this
    pub fn linear(&self, a: &[f64], b: &[f64]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "linear",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("a", a)
                .set("b", b),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Linear (vips_linear) failed".to_string()),
        )
    }

    /// VipsLinear (linear), calculate (a * in + b)
    /// returns `VipsImage` - Output image
    ///
    /// a: `&[f64]` -> Multiply by this
    ///
    /// b: `&[f64]` -> Add this
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output should be uchar
    pub fn linear_with_opts(&self, a: &[f64], b: &[f64], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "linear",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("a", a)
                .set("b", b),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Linear (vips_linear) failed".to_string()),
        )
    }

    /// VipsLineCache (linecache), cache an image as a set of lines
    /// returns `VipsImage` - Output image
    pub fn linecache(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "linecache",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Linecache (vips_linecache) failed".to_string()),
        )
    }

    /// VipsLineCache (linecache), cache an image as a set of lines
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// access: [`Access`] -> Expected access pattern
    ///
    /// threaded: `bool` -> Allow threaded access
    ///
    /// persistent: `bool` -> Keep cache between evaluations
    pub fn linecache_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "linecache",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Linecache (vips_linecache) failed".to_string()),
        )
    }

    /// VipsLogmat (logmat), make a Laplacian of Gaussian image
    /// returns `VipsImage` - Output image
    ///
    /// sigma: `f64` -> Radius of Gaussian
    ///
    /// min_ampl: `f64` -> Minimum amplitude of Gaussian
    pub fn logmat(sigma: f64, min_ampl: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "logmat",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "sigma",
                    sigma,
                )
                .set(
                    "min_ampl",
                    min_ampl,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Logmat (vips_logmat) failed".to_string()),
        )
    }

    /// VipsLogmat (logmat), make a Laplacian of Gaussian image
    /// returns `VipsImage` - Output image
    ///
    /// sigma: `f64` -> Radius of Gaussian
    ///
    /// min_ampl: `f64` -> Minimum amplitude of Gaussian
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// separable: `bool` -> Generate separable Gaussian
    ///
    /// precision: [`Precision`] -> Generate with this precision
    pub fn logmat_with_opts(sigma: f64, min_ampl: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "logmat",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "sigma",
                    sigma,
                )
                .set(
                    "min_ampl",
                    min_ampl,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Logmat (vips_logmat) failed".to_string()),
        )
    }

    /// VipsMapim (mapim), resample with a map image
    /// returns `VipsImage` - Output image
    ///
    /// index: `&VipsImage` -> Index pixels with this
    pub fn mapim(&self, index: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mapim",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "index",
                    index,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Mapim (vips_mapim) failed".to_string()),
        )
    }

    /// VipsMapim (mapim), resample with a map image
    /// returns `VipsImage` - Output image
    ///
    /// index: `&VipsImage` -> Index pixels with this
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate pixels with this
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// premultiplied: `bool` -> Images have premultiplied alpha
    ///
    /// extend: [`Extend`] -> How to generate the extra pixels
    pub fn mapim_with_opts(&self, index: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mapim",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "index",
                    index,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Mapim (vips_mapim) failed".to_string()),
        )
    }

    /// VipsMaplut (maplut), map an image though a lut
    /// returns `VipsImage` - Output image
    ///
    /// lut: `&VipsImage` -> Look-up table image
    pub fn maplut(&self, lut: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "maplut",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("lut", lut),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Maplut (vips_maplut) failed".to_string()),
        )
    }

    /// VipsMaplut (maplut), map an image though a lut
    /// returns `VipsImage` - Output image
    ///
    /// lut: `&VipsImage` -> Look-up table image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// band: `i32` -> Apply one-band lut to this band of in
    pub fn maplut_with_opts(&self, lut: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "maplut",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("lut", lut),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Maplut (vips_maplut) failed".to_string()),
        )
    }

    /// VipsMaskButterworth (mask_butterworth), make a butterworth filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// order: `f64` -> Filter order
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    pub fn mask_butterworth(
        width: i32,
        height: i32,
        order: f64,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_butterworth",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "order",
                    order,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskButterworth (vips_mask_butterworth) failed".to_string()),
        )
    }

    /// VipsMaskButterworth (mask_butterworth), make a butterworth filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// order: `f64` -> Filter order
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_butterworth_with_opts(
        width: i32,
        height: i32,
        order: f64,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_butterworth",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "order",
                    order,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskButterworth (vips_mask_butterworth) failed".to_string()),
        )
    }

    /// VipsMaskButterworthBand (mask_butterworth_band), make a butterworth_band filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// order: `f64` -> Filter order
    ///
    /// frequency_cutoff_x: `f64` -> Frequency cutoff x
    ///
    /// frequency_cutoff_y: `f64` -> Frequency cutoff y
    ///
    /// radius: `f64` -> Radius of circle
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    pub fn mask_butterworth_band(
        width: i32,
        height: i32,
        order: f64,
        frequency_cutoff_x: f64,
        frequency_cutoff_y: f64,
        radius: f64,
        amplitude_cutoff: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_butterworth_band",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "order",
                    order,
                )
                .set(
                    "frequency_cutoff_x",
                    frequency_cutoff_x,
                )
                .set(
                    "frequency_cutoff_y",
                    frequency_cutoff_y,
                )
                .set(
                    "radius",
                    radius,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError(
                "MaskButterworthBand (vips_mask_butterworth_band) failed".to_string(),
            ),
        )
    }

    /// VipsMaskButterworthBand (mask_butterworth_band), make a butterworth_band filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// order: `f64` -> Filter order
    ///
    /// frequency_cutoff_x: `f64` -> Frequency cutoff x
    ///
    /// frequency_cutoff_y: `f64` -> Frequency cutoff y
    ///
    /// radius: `f64` -> Radius of circle
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_butterworth_band_with_opts(
        width: i32,
        height: i32,
        order: f64,
        frequency_cutoff_x: f64,
        frequency_cutoff_y: f64,
        radius: f64,
        amplitude_cutoff: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_butterworth_band",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "order",
                    order,
                )
                .set(
                    "frequency_cutoff_x",
                    frequency_cutoff_x,
                )
                .set(
                    "frequency_cutoff_y",
                    frequency_cutoff_y,
                )
                .set(
                    "radius",
                    radius,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError(
                "MaskButterworthBand (vips_mask_butterworth_band) failed".to_string(),
            ),
        )
    }

    /// VipsMaskButterworthRing (mask_butterworth_ring), make a butterworth ring filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// order: `f64` -> Filter order
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// ringwidth: `f64` -> Ringwidth
    pub fn mask_butterworth_ring(
        width: i32,
        height: i32,
        order: f64,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
        ringwidth: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_butterworth_ring",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "order",
                    order,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                )
                .set(
                    "ringwidth",
                    ringwidth,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError(
                "MaskButterworthRing (vips_mask_butterworth_ring) failed".to_string(),
            ),
        )
    }

    /// VipsMaskButterworthRing (mask_butterworth_ring), make a butterworth ring filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// order: `f64` -> Filter order
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// ringwidth: `f64` -> Ringwidth
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_butterworth_ring_with_opts(
        width: i32,
        height: i32,
        order: f64,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
        ringwidth: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_butterworth_ring",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "order",
                    order,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                )
                .set(
                    "ringwidth",
                    ringwidth,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError(
                "MaskButterworthRing (vips_mask_butterworth_ring) failed".to_string(),
            ),
        )
    }

    /// VipsMaskFractal (mask_fractal), make fractal filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// fractal_dimension: `f64` -> Fractal dimension
    pub fn mask_fractal(width: i32, height: i32, fractal_dimension: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_fractal",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "fractal_dimension",
                    fractal_dimension,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskFractal (vips_mask_fractal) failed".to_string()),
        )
    }

    /// VipsMaskFractal (mask_fractal), make fractal filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// fractal_dimension: `f64` -> Fractal dimension
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_fractal_with_opts(
        width: i32,
        height: i32,
        fractal_dimension: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_fractal",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "fractal_dimension",
                    fractal_dimension,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskFractal (vips_mask_fractal) failed".to_string()),
        )
    }

    /// VipsMaskGaussian (mask_gaussian), make a gaussian filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    pub fn mask_gaussian(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_gaussian",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskGaussian (vips_mask_gaussian) failed".to_string()),
        )
    }

    /// VipsMaskGaussian (mask_gaussian), make a gaussian filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_gaussian_with_opts(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_gaussian",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskGaussian (vips_mask_gaussian) failed".to_string()),
        )
    }

    /// VipsMaskGaussianBand (mask_gaussian_band), make a gaussian filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff_x: `f64` -> Frequency cutoff x
    ///
    /// frequency_cutoff_y: `f64` -> Frequency cutoff y
    ///
    /// radius: `f64` -> Radius of circle
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    pub fn mask_gaussian_band(
        width: i32,
        height: i32,
        frequency_cutoff_x: f64,
        frequency_cutoff_y: f64,
        radius: f64,
        amplitude_cutoff: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_gaussian_band",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff_x",
                    frequency_cutoff_x,
                )
                .set(
                    "frequency_cutoff_y",
                    frequency_cutoff_y,
                )
                .set(
                    "radius",
                    radius,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskGaussianBand (vips_mask_gaussian_band) failed".to_string()),
        )
    }

    /// VipsMaskGaussianBand (mask_gaussian_band), make a gaussian filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff_x: `f64` -> Frequency cutoff x
    ///
    /// frequency_cutoff_y: `f64` -> Frequency cutoff y
    ///
    /// radius: `f64` -> Radius of circle
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_gaussian_band_with_opts(
        width: i32,
        height: i32,
        frequency_cutoff_x: f64,
        frequency_cutoff_y: f64,
        radius: f64,
        amplitude_cutoff: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_gaussian_band",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff_x",
                    frequency_cutoff_x,
                )
                .set(
                    "frequency_cutoff_y",
                    frequency_cutoff_y,
                )
                .set(
                    "radius",
                    radius,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskGaussianBand (vips_mask_gaussian_band) failed".to_string()),
        )
    }

    /// VipsMaskGaussianRing (mask_gaussian_ring), make a gaussian ring filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// ringwidth: `f64` -> Ringwidth
    pub fn mask_gaussian_ring(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
        ringwidth: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_gaussian_ring",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                )
                .set(
                    "ringwidth",
                    ringwidth,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskGaussianRing (vips_mask_gaussian_ring) failed".to_string()),
        )
    }

    /// VipsMaskGaussianRing (mask_gaussian_ring), make a gaussian ring filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// amplitude_cutoff: `f64` -> Amplitude cutoff
    ///
    /// ringwidth: `f64` -> Ringwidth
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_gaussian_ring_with_opts(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        amplitude_cutoff: f64,
        ringwidth: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_gaussian_ring",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "amplitude_cutoff",
                    amplitude_cutoff,
                )
                .set(
                    "ringwidth",
                    ringwidth,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskGaussianRing (vips_mask_gaussian_ring) failed".to_string()),
        )
    }

    /// VipsMaskIdeal (mask_ideal), make an ideal filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    pub fn mask_ideal(width: i32, height: i32, frequency_cutoff: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_ideal",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskIdeal (vips_mask_ideal) failed".to_string()),
        )
    }

    /// VipsMaskIdeal (mask_ideal), make an ideal filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_ideal_with_opts(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_ideal",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskIdeal (vips_mask_ideal) failed".to_string()),
        )
    }

    /// VipsMaskIdealBand (mask_ideal_band), make an ideal band filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff_x: `f64` -> Frequency cutoff x
    ///
    /// frequency_cutoff_y: `f64` -> Frequency cutoff y
    ///
    /// radius: `f64` -> Radius of circle
    pub fn mask_ideal_band(
        width: i32,
        height: i32,
        frequency_cutoff_x: f64,
        frequency_cutoff_y: f64,
        radius: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_ideal_band",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff_x",
                    frequency_cutoff_x,
                )
                .set(
                    "frequency_cutoff_y",
                    frequency_cutoff_y,
                )
                .set(
                    "radius",
                    radius,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskIdealBand (vips_mask_ideal_band) failed".to_string()),
        )
    }

    /// VipsMaskIdealBand (mask_ideal_band), make an ideal band filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff_x: `f64` -> Frequency cutoff x
    ///
    /// frequency_cutoff_y: `f64` -> Frequency cutoff y
    ///
    /// radius: `f64` -> Radius of circle
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_ideal_band_with_opts(
        width: i32,
        height: i32,
        frequency_cutoff_x: f64,
        frequency_cutoff_y: f64,
        radius: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_ideal_band",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff_x",
                    frequency_cutoff_x,
                )
                .set(
                    "frequency_cutoff_y",
                    frequency_cutoff_y,
                )
                .set(
                    "radius",
                    radius,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskIdealBand (vips_mask_ideal_band) failed".to_string()),
        )
    }

    /// VipsMaskIdealRing (mask_ideal_ring), make an ideal ring filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// ringwidth: `f64` -> Ringwidth
    pub fn mask_ideal_ring(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        ringwidth: f64,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_ideal_ring",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "ringwidth",
                    ringwidth,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskIdealRing (vips_mask_ideal_ring) failed".to_string()),
        )
    }

    /// VipsMaskIdealRing (mask_ideal_ring), make an ideal ring filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// frequency_cutoff: `f64` -> Frequency cutoff
    ///
    /// ringwidth: `f64` -> Ringwidth
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// nodc: `bool` -> Remove DC component
    ///
    /// reject: `bool` -> Invert the sense of the filter
    ///
    /// optical: `bool` -> Rotate quadrants to optical space
    pub fn mask_ideal_ring_with_opts(
        width: i32,
        height: i32,
        frequency_cutoff: f64,
        ringwidth: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mask_ideal_ring",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "frequency_cutoff",
                    frequency_cutoff,
                )
                .set(
                    "ringwidth",
                    ringwidth,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MaskIdealRing (vips_mask_ideal_ring) failed".to_string()),
        )
    }

    /// VipsMatch (match), first-order match of two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// xr1: `i32` -> Position of first reference tie-point
    ///
    /// yr1: `i32` -> Position of first reference tie-point
    ///
    /// xs1: `i32` -> Position of first secondary tie-point
    ///
    /// ys1: `i32` -> Position of first secondary tie-point
    ///
    /// xr2: `i32` -> Position of second reference tie-point
    ///
    /// yr2: `i32` -> Position of second reference tie-point
    ///
    /// xs2: `i32` -> Position of second secondary tie-point
    ///
    /// ys2: `i32` -> Position of second secondary tie-point
    pub fn matches(
        &self,
        sec: &VipsImage,
        xr1: i32,
        yr1: i32,
        xs1: i32,
        ys1: i32,
        xr2: i32,
        yr2: i32,
        xs2: i32,
        ys2: i32,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "match",
            VOption::new()
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("xr1", xr1)
                .set("yr1", yr1)
                .set("xs1", xs1)
                .set("ys1", ys1)
                .set("xr2", xr2)
                .set("yr2", yr2)
                .set("xs2", xs2)
                .set("ys2", ys2),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matchs (vips_match) failed".to_string()),
        )
    }

    /// VipsMatch (match), first-order match of two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// xr1: `i32` -> Position of first reference tie-point
    ///
    /// yr1: `i32` -> Position of first reference tie-point
    ///
    /// xs1: `i32` -> Position of first secondary tie-point
    ///
    /// ys1: `i32` -> Position of first secondary tie-point
    ///
    /// xr2: `i32` -> Position of second reference tie-point
    ///
    /// yr2: `i32` -> Position of second reference tie-point
    ///
    /// xs2: `i32` -> Position of second secondary tie-point
    ///
    /// ys2: `i32` -> Position of second secondary tie-point
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// hwindow: `i32` -> Half window size
    ///
    /// harea: `i32` -> Half area size
    ///
    /// search: `bool` -> Search to improve tie-points
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate pixels with this
    pub fn matches_with_opts(
        &self,
        sec: &VipsImage,
        xr1: i32,
        yr1: i32,
        xs1: i32,
        ys1: i32,
        xr2: i32,
        yr2: i32,
        xs2: i32,
        ys2: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "match",
            option
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("xr1", xr1)
                .set("yr1", yr1)
                .set("xs1", xs1)
                .set("ys1", ys1)
                .set("xr2", xr2)
                .set("yr2", yr2)
                .set("xs2", xs2)
                .set("ys2", ys2),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matchs (vips_match) failed".to_string()),
        )
    }

    /// VipsMath2 (math2), binary math operations
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    ///
    /// math2: `OperationMath2` -> Math to perform
    pub fn math2(&self, right: &VipsImage, math2: OperationMath2) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "math2",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "math2",
                    math2,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Math2 (vips_math2) failed".to_string()),
        )
    }

    /// VipsMath2Const (math2_const), binary math operations with a constant
    /// returns `VipsImage` - Output image
    ///
    /// math2: `OperationMath2` -> Math to perform
    ///
    /// c: `&[f64]` -> Array of constants
    pub fn math2_const(&self, math2: OperationMath2, c: &[f64]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "math2_const",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "math2",
                    math2,
                )
                .set("c", c),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Math2Const (vips_math2_const) failed".to_string()),
        )
    }

    /// VipsMath (math), apply a math operation to an image
    /// returns `VipsImage` - Output image
    ///
    /// math: `OperationMath` -> Math to perform
    pub fn math(&self, math: OperationMath) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "math",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "math",
                    math,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Math (vips_math) failed".to_string()),
        )
    }

    /// VipsForeignLoadMat (matload), load mat from file (.mat), priority=0, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn matload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matload (vips_matload) failed".to_string()),
        )
    }

    /// VipsForeignLoadMat (matload), load mat from file (.mat), priority=0, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn matload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matload (vips_matload) failed".to_string()),
        )
    }

    /// VipsMatrixinvert (matrixinvert), invert a matrix
    /// returns `VipsImage` - Output matrix
    pub fn matrixinvert(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matrixinvert",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matrixinvert (vips_matrixinvert) failed".to_string()),
        )
    }

    /// VipsForeignLoadMatrixFile (matrixload), load matrix (.mat), priority=0, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn matrixload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matrixload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matrixload (vips_matrixload) failed".to_string()),
        )
    }

    /// VipsForeignLoadMatrixFile (matrixload), load matrix (.mat), priority=0, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn matrixload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matrixload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matrixload (vips_matrixload) failed".to_string()),
        )
    }

    /// VipsForeignLoadMatrixSource (matrixload_source), load matrix, nocache, priority=0, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn matrixload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matrixload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MatrixloadSource (vips_matrixload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadMatrixSource (matrixload_source), load matrix, nocache, priority=0, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn matrixload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matrixload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("MatrixloadSource (vips_matrixload_source) failed".to_string()),
        )
    }

    /// VipsMatrixmultiply (matrixmultiply), multiply two matrices
    /// returns `VipsImage` - Output matrix
    ///
    /// right: `&VipsImage` -> Second matrix to multiply
    pub fn matrixmultiply(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "matrixmultiply",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Matrixmultiply (vips_matrixmultiply) failed".to_string()),
        )
    }

    /// VipsForeignPrintMatrix (matrixprint), print matrix, nocache (.mat), priority=0, mono
    pub fn matrixprint(&self) -> Result<()> {
        let vips_op_response = call(
            "matrixprint",
            VOption::new().set("in", self),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Matrixprint (vips_matrixprint) failed".to_string()),
        )
    }

    /// VipsForeignPrintMatrix (matrixprint), print matrix, nocache (.mat), priority=0, mono
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn matrixprint_with_opts(&self, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "matrixprint",
            option.set("in", self),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Matrixprint (vips_matrixprint) failed".to_string()),
        )
    }

    /// VipsForeignSaveMatrixFile (matrixsave), save image to matrix, nocache (.mat), priority=0, mono
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn matrixsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "matrixsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Matrixsave (vips_matrixsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveMatrixFile (matrixsave), save image to matrix, nocache (.mat), priority=0, mono
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn matrixsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "matrixsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Matrixsave (vips_matrixsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveMatrixTarget (matrixsave_target), save image to matrix, nocache (.mat), priority=0, mono
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn matrixsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "matrixsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("MatrixsaveTarget (vips_matrixsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveMatrixTarget (matrixsave_target), save image to matrix, nocache (.mat), priority=0, mono
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn matrixsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "matrixsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("MatrixsaveTarget (vips_matrixsave_target) failed".to_string()),
        )
    }

    /// VipsMax (max), find image maximum
    /// returns `f64` - Output value
    pub fn max(&self) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "max",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Max (vips_max) failed".to_string()),
        )
    }

    /// VipsMax (max), find image maximum
    /// returns `f64` - Output value
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// x: `&mut i32` -> Horizontal position of maximum
    ///
    /// y: `&mut i32` -> Vertical position of maximum
    ///
    /// size: `i32` -> Number of maximum values to find
    ///
    /// out_array: `&mut Vec<f64>` -> Array of output values
    ///
    /// x_array: `&[i32]` -> Array of horizontal positions
    ///
    /// y_array: `&[i32]` -> Array of vertical positions
    pub fn max_with_opts(&self, option: VOption) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "max",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Max (vips_max) failed".to_string()),
        )
    }

    /// VipsMaxpair (maxpair), maximum of a pair of images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn maxpair(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "maxpair",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Maxpair (vips_maxpair) failed".to_string()),
        )
    }

    /// VipsMeasure (measure), measure a set of patches on a color chart
    /// returns `VipsImage` - Output array of statistics
    ///
    /// h: `i32` -> Number of patches across chart
    ///
    /// v: `i32` -> Number of patches down chart
    pub fn measure(&self, h: i32, v: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "measure",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("h", h)
                .set("v", v),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Measure (vips_measure) failed".to_string()),
        )
    }

    /// VipsMeasure (measure), measure a set of patches on a color chart
    /// returns `VipsImage` - Output array of statistics
    ///
    /// h: `i32` -> Number of patches across chart
    ///
    /// v: `i32` -> Number of patches down chart
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// left: `i32` -> Left edge of extract area
    ///
    /// top: `i32` -> Top edge of extract area
    ///
    /// width: `i32` -> Width of extract area
    ///
    /// height: `i32` -> Height of extract area
    pub fn measure_with_opts(&self, h: i32, v: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "measure",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("h", h)
                .set("v", v),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Measure (vips_measure) failed".to_string()),
        )
    }

    /// VipsMerge (merge), merge two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// direction: `Direction` -> Horizontal or vertical merge
    ///
    /// dx: `i32` -> Horizontal displacement from sec to ref
    ///
    /// dy: `i32` -> Vertical displacement from sec to ref
    pub fn merge(
        &self,
        sec: &VipsImage,
        direction: Direction,
        dx: i32,
        dy: i32,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "merge",
            VOption::new()
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set("dx", dx)
                .set("dy", dy),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Merge (vips_merge) failed".to_string()),
        )
    }

    /// VipsMerge (merge), merge two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// direction: `Direction` -> Horizontal or vertical merge
    ///
    /// dx: `i32` -> Horizontal displacement from sec to ref
    ///
    /// dy: `i32` -> Vertical displacement from sec to ref
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// mblend: `i32` -> Maximum blend size
    pub fn merge_with_opts(
        &self,
        sec: &VipsImage,
        direction: Direction,
        dx: i32,
        dy: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "merge",
            option
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set("dx", dx)
                .set("dy", dy),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Merge (vips_merge) failed".to_string()),
        )
    }

    /// VipsMin (min), find image minimum
    /// returns `f64` - Output value
    pub fn min(&self) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "min",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Min (vips_min) failed".to_string()),
        )
    }

    /// VipsMin (min), find image minimum
    /// returns `f64` - Output value
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// x: `&mut i32` -> Horizontal position of minimum
    ///
    /// y: `&mut i32` -> Vertical position of minimum
    ///
    /// size: `i32` -> Number of minimum values to find
    ///
    /// out_array: `&mut Vec<f64>` -> Array of output values
    ///
    /// x_array: `&[i32]` -> Array of horizontal positions
    ///
    /// y_array: `&[i32]` -> Array of vertical positions
    pub fn min_with_opts(&self, option: VOption) -> Result<f64> {
        let mut out_out: f64 = 0.0;
        let vips_op_response = call(
            "min",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Min (vips_min) failed".to_string()),
        )
    }

    /// VipsMinpair (minpair), minimum of a pair of images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn minpair(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "minpair",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Minpair (vips_minpair) failed".to_string()),
        )
    }

    /// VipsMorph (morph), morphology operation
    /// returns `VipsImage` - Output image
    ///
    /// mask: `&VipsImage` -> Input matrix image
    ///
    /// morph: `OperationMorphology` -> Morphological operation to perform
    pub fn morph(&self, mask: &VipsImage, morph: OperationMorphology) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "morph",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "mask",
                    mask,
                )
                .set(
                    "morph",
                    morph,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Morph (vips_morph) failed".to_string()),
        )
    }

    /// VipsMosaic1 (mosaic1), first-order mosaic of two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// direction: `Direction` -> Horizontal or vertical mosaic
    ///
    /// xr1: `i32` -> Position of first reference tie-point
    ///
    /// yr1: `i32` -> Position of first reference tie-point
    ///
    /// xs1: `i32` -> Position of first secondary tie-point
    ///
    /// ys1: `i32` -> Position of first secondary tie-point
    ///
    /// xr2: `i32` -> Position of second reference tie-point
    ///
    /// yr2: `i32` -> Position of second reference tie-point
    ///
    /// xs2: `i32` -> Position of second secondary tie-point
    ///
    /// ys2: `i32` -> Position of second secondary tie-point
    pub fn mosaic1(
        &self,
        sec: &VipsImage,
        direction: Direction,
        xr1: i32,
        yr1: i32,
        xs1: i32,
        ys1: i32,
        xr2: i32,
        yr2: i32,
        xs2: i32,
        ys2: i32,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mosaic1",
            VOption::new()
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set("xr1", xr1)
                .set("yr1", yr1)
                .set("xs1", xs1)
                .set("ys1", ys1)
                .set("xr2", xr2)
                .set("yr2", yr2)
                .set("xs2", xs2)
                .set("ys2", ys2),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Mosaic1 (vips_mosaic1) failed".to_string()),
        )
    }

    /// VipsMosaic1 (mosaic1), first-order mosaic of two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// direction: `Direction` -> Horizontal or vertical mosaic
    ///
    /// xr1: `i32` -> Position of first reference tie-point
    ///
    /// yr1: `i32` -> Position of first reference tie-point
    ///
    /// xs1: `i32` -> Position of first secondary tie-point
    ///
    /// ys1: `i32` -> Position of first secondary tie-point
    ///
    /// xr2: `i32` -> Position of second reference tie-point
    ///
    /// yr2: `i32` -> Position of second reference tie-point
    ///
    /// xs2: `i32` -> Position of second secondary tie-point
    ///
    /// ys2: `i32` -> Position of second secondary tie-point
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// hwindow: `i32` -> Half window size
    ///
    /// harea: `i32` -> Half area size
    ///
    /// search: `bool` -> Search to improve tie-points
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate pixels with this
    ///
    /// mblend: `i32` -> Maximum blend size
    pub fn mosaic1_with_opts(
        &self,
        sec: &VipsImage,
        direction: Direction,
        xr1: i32,
        yr1: i32,
        xs1: i32,
        ys1: i32,
        xr2: i32,
        yr2: i32,
        xs2: i32,
        ys2: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mosaic1",
            option
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set("xr1", xr1)
                .set("yr1", yr1)
                .set("xs1", xs1)
                .set("ys1", ys1)
                .set("xr2", xr2)
                .set("yr2", yr2)
                .set("xs2", xs2)
                .set("ys2", ys2),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Mosaic1 (vips_mosaic1) failed".to_string()),
        )
    }

    /// VipsMosaic (mosaic), mosaic two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// direction: `Direction` -> Horizontal or vertical mosaic
    ///
    /// xref: `i32` -> Position of reference tie-point
    ///
    /// yref: `i32` -> Position of reference tie-point
    ///
    /// xsec: `i32` -> Position of secondary tie-point
    ///
    /// ysec: `i32` -> Position of secondary tie-point
    pub fn mosaic(
        &self,
        sec: &VipsImage,
        direction: Direction,
        xref: i32,
        yref: i32,
        xsec: i32,
        ysec: i32,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mosaic",
            VOption::new()
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set(
                    "xref",
                    xref,
                )
                .set(
                    "yref",
                    yref,
                )
                .set(
                    "xsec",
                    xsec,
                )
                .set(
                    "ysec",
                    ysec,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Mosaic (vips_mosaic) failed".to_string()),
        )
    }

    /// VipsMosaic (mosaic), mosaic two images
    /// returns `VipsImage` - Output image
    ///
    /// sec: `&VipsImage` -> Secondary image
    ///
    /// direction: `Direction` -> Horizontal or vertical mosaic
    ///
    /// xref: `i32` -> Position of reference tie-point
    ///
    /// yref: `i32` -> Position of reference tie-point
    ///
    /// xsec: `i32` -> Position of secondary tie-point
    ///
    /// ysec: `i32` -> Position of secondary tie-point
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// hwindow: `i32` -> Half window size
    ///
    /// harea: `i32` -> Half area size
    ///
    /// mblend: `i32` -> Maximum blend size
    ///
    /// bandno: `i32` -> Band to search for features on
    ///
    /// dx0: `&mut i32` -> Detected integer offset
    ///
    /// dy0: `&mut i32` -> Detected integer offset
    ///
    /// scale1: `&mut f64` -> Detected scale
    ///
    /// angle1: `&mut f64` -> Detected rotation
    ///
    /// dy1: `&mut f64` -> Detected first-order displacement
    ///
    /// dx1: `&mut f64` -> Detected first-order displacement
    pub fn mosaic_with_opts(
        &self,
        sec: &VipsImage,
        direction: Direction,
        xref: i32,
        yref: i32,
        xsec: i32,
        ysec: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "mosaic",
            option
                .set(
                    "ref", self,
                )
                .set("sec", sec)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "direction",
                    direction,
                )
                .set(
                    "xref",
                    xref,
                )
                .set(
                    "yref",
                    yref,
                )
                .set(
                    "xsec",
                    xsec,
                )
                .set(
                    "ysec",
                    ysec,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Mosaic (vips_mosaic) failed".to_string()),
        )
    }

    /// VipsMsb (msb), pick most-significant byte from an image
    /// returns `VipsImage` - Output image
    pub fn msb(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "msb",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Msb (vips_msb) failed".to_string()),
        )
    }

    /// VipsMsb (msb), pick most-significant byte from an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// band: `i32` -> Band to msb
    pub fn msb_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "msb",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Msb (vips_msb) failed".to_string()),
        )
    }

    /// VipsMultiply (multiply), multiply two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn multiply(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "multiply",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Multiply (vips_multiply) failed".to_string()),
        )
    }

    /// VipsForeignLoadOpenexr (openexrload), load an OpenEXR image (.exr), priority=200, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn openexrload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "openexrload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Openexrload (vips_openexrload) failed".to_string()),
        )
    }

    /// VipsForeignLoadOpenexr (openexrload), load an OpenEXR image (.exr), priority=200, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn openexrload_with_opts<P: AsRef<Path>>(
        filename: P,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "openexrload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Openexrload (vips_openexrload) failed".to_string()),
        )
    }

    /// VipsForeignLoadOpenslideFile (openslideload), load file with OpenSlide (.svs, .vms, .vmu, .ndpi, .scn, .mrxs, .svslide, .tif, .bif, .dcm), priority=152, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn openslideload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "openslideload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Openslideload (vips_openslideload) failed".to_string()),
        )
    }

    /// VipsForeignLoadOpenslideFile (openslideload), load file with OpenSlide (.svs, .vms, .vmu, .ndpi, .scn, .mrxs, .svslide, .tif, .bif, .dcm), priority=152, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// level: `i32` -> Load this level from the file
    ///
    /// autocrop: `bool` -> Crop to image bounds
    ///
    /// associated: `&str` -> Load this associated image
    ///
    /// attach_associated: `bool` -> Attach all associated images
    ///
    /// rgb: `bool` -> Output RGB (not RGBA)
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn openslideload_with_opts<P: AsRef<Path>>(
        filename: P,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "openslideload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Openslideload (vips_openslideload) failed".to_string()),
        )
    }

    /// VipsForeignLoadOpenslideSource (openslideload_source), load source with OpenSlide, nocache, priority=152, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn openslideload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "openslideload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError(
                "OpenslideloadSource (vips_openslideload_source) failed".to_string(),
            ),
        )
    }

    /// VipsForeignLoadOpenslideSource (openslideload_source), load source with OpenSlide, nocache, priority=152, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// level: `i32` -> Load this level from the file
    ///
    /// autocrop: `bool` -> Crop to image bounds
    ///
    /// associated: `&str` -> Load this associated image
    ///
    /// attach_associated: `bool` -> Attach all associated images
    ///
    /// rgb: `bool` -> Output RGB (not RGBA)
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn openslideload_source_with_opts(
        source: &VipsSource,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "openslideload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError(
                "OpenslideloadSource (vips_openslideload_source) failed".to_string(),
            ),
        )
    }

    /// VipsForeignLoadPdfFile (pdfload), load PDF from file (poppler) (.pdf), priority=0, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn pdfload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pdfload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Pdfload (vips_pdfload) failed".to_string()),
        )
    }

    /// VipsForeignLoadPdfFile (pdfload), load PDF from file (poppler) (.pdf), priority=0, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// dpi: `f64` -> DPI to render at
    ///
    /// scale: `f64` -> Factor to scale by
    ///
    /// background: `&[f64]` -> Background colour
    ///
    /// password: `&str` -> Password to decrypt with
    ///
    /// page_box: [`ForeignPdfPageBox`] -> The region of the page to render
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn pdfload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pdfload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Pdfload (vips_pdfload) failed".to_string()),
        )
    }

    /// VipsForeignLoadPdfBuffer (pdfload_buffer), load PDF from buffer (poppler), priority=0, untrusted, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn pdfload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pdfload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PdfloadBuffer (vips_pdfload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadPdfBuffer (pdfload_buffer), load PDF from buffer (poppler), priority=0, untrusted, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// dpi: `f64` -> DPI to render at
    ///
    /// scale: `f64` -> Factor to scale by
    ///
    /// background: `&[f64]` -> Background colour
    ///
    /// password: `&str` -> Password to decrypt with
    ///
    /// page_box: [`ForeignPdfPageBox`] -> The region of the page to render
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn pdfload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pdfload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PdfloadBuffer (vips_pdfload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadPdfSource (pdfload_source), load PDF from source (poppler), nocache, priority=0, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn pdfload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pdfload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PdfloadSource (vips_pdfload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadPdfSource (pdfload_source), load PDF from source (poppler), nocache, priority=0, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// dpi: `f64` -> DPI to render at
    ///
    /// scale: `f64` -> Factor to scale by
    ///
    /// background: `&[f64]` -> Background colour
    ///
    /// password: `&str` -> Password to decrypt with
    ///
    /// page_box: [`ForeignPdfPageBox`] -> The region of the page to render
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn pdfload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pdfload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PdfloadSource (vips_pdfload_source) failed".to_string()),
        )
    }

    /// VipsPercent (percent), find threshold for percent of pixels
    /// returns `i32` - Threshold above which lie percent of pixels
    ///
    /// percent: `f64` -> Percent of pixels
    pub fn percent(&self, percent: f64) -> Result<i32> {
        let mut threshold_out: i32 = 0;
        let vips_op_response = call(
            "percent",
            VOption::new()
                .set("in", self)
                .set(
                    "percent",
                    percent,
                )
                .set(
                    "threshold",
                    &mut threshold_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            threshold_out,
            Error::OperationError("Percent (vips_percent) failed".to_string()),
        )
    }

    /// VipsPercentLum (percent_lum), find threshold for percent of pixels by BT.709 luminance
    /// returns `f64` - Luminance value at the requested percentile in input unit
    ///
    /// percent: `f64` -> Percentile (0-100) of luminance to return
    pub fn percent_lum(&self, percent: f64) -> Result<f64> {
        let mut threshold_out: f64 = 0.0;
        let vips_op_response = call(
            "percent_lum",
            VOption::new()
                .set("in", self)
                .set(
                    "percent",
                    percent,
                )
                .set(
                    "threshold",
                    &mut threshold_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            threshold_out,
            Error::OperationError("PercentLum (vips_percent_lum) failed".to_string()),
        )
    }

    /// VipsPercentLum (percent_lum), find threshold for percent of pixels by BT.709 luminance
    /// returns `f64` - Luminance value at the requested percentile in input unit
    ///
    /// percent: `f64` -> Percentile (0-100) of luminance to return
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// max: `f64` -> Histogram upper bound in input unit; values above clamp to the top bin
    pub fn percent_lum_with_opts(&self, percent: f64, option: VOption) -> Result<f64> {
        let mut threshold_out: f64 = 0.0;
        let vips_op_response = call(
            "percent_lum",
            option
                .set("in", self)
                .set(
                    "percent",
                    percent,
                )
                .set(
                    "threshold",
                    &mut threshold_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            threshold_out,
            Error::OperationError("PercentLum (vips_percent_lum) failed".to_string()),
        )
    }

    /// VipsPerlin (perlin), make a perlin noise image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn perlin(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "perlin",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Perlin (vips_perlin) failed".to_string()),
        )
    }

    /// VipsPerlin (perlin), make a perlin noise image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// cell_size: `i32` -> Size of Perlin cells
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// seed: `i32` -> Random number seed
    pub fn perlin_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "perlin",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Perlin (vips_perlin) failed".to_string()),
        )
    }

    /// VipsPhasecor (phasecor), calculate phase correlation
    /// returns `VipsImage` - Output image
    ///
    /// in2: `&VipsImage` -> Second input image
    pub fn phasecor(&self, in2: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "phasecor",
            VOption::new()
                .set("in", self)
                .set("in2", in2)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Phasecor (vips_phasecor) failed".to_string()),
        )
    }

    /// VipsForeignLoadPngFile (pngload), load png from file (.png), priority=200, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn pngload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pngload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Pngload (vips_pngload) failed".to_string()),
        )
    }

    /// VipsForeignLoadPngFile (pngload), load png from file (.png), priority=200, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn pngload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pngload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Pngload (vips_pngload) failed".to_string()),
        )
    }

    /// VipsForeignLoadPngBuffer (pngload_buffer), load png from buffer, priority=200, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn pngload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pngload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PngloadBuffer (vips_pngload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadPngBuffer (pngload_buffer), load png from buffer, priority=200, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn pngload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pngload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PngloadBuffer (vips_pngload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadPngSource (pngload_source), load png from source, nocache, priority=200, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn pngload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pngload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PngloadSource (vips_pngload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadPngSource (pngload_source), load png from source, nocache, priority=200, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn pngload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "pngload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PngloadSource (vips_pngload_source) failed".to_string()),
        )
    }

    /// VipsForeignSavePngFile (pngsave), save image to file as png, nocache (.png), priority=0, mono rgb alpha cicp
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn pngsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "pngsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Pngsave (vips_pngsave) failed".to_string()),
        )
    }

    /// VipsForeignSavePngFile (pngsave), save image to file as png, nocache (.png), priority=0, mono rgb alpha cicp
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// compression: `i32` -> Compression factor
    ///
    /// interlace: `bool` -> Interlace image
    ///
    /// filter: [`ForeignPngFilter`] -> libpng row filter flag(s)
    ///
    /// palette: `bool` -> Quantise to 8bpp palette
    ///
    /// Q: `i32` -> Quantisation quality
    ///
    /// dither: `f64` -> Amount of dithering
    ///
    /// bitdepth: `i32` -> Write as a 1, 2, 4, 8 or 16 bit image
    ///
    /// effort: `i32` -> Quantisation CPU effort
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn pngsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "pngsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Pngsave (vips_pngsave) failed".to_string()),
        )
    }

    /// VipsForeignSavePngBuffer (pngsave_buffer), save image to buffer as png, nocache (.png), priority=0, mono rgb alpha cicp
    /// returns `Vec<u8>` - Buffer to save to
    pub fn pngsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "pngsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("PngsaveBuffer (vips_pngsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSavePngBuffer (pngsave_buffer), save image to buffer as png, nocache (.png), priority=0, mono rgb alpha cicp
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// compression: `i32` -> Compression factor
    ///
    /// interlace: `bool` -> Interlace image
    ///
    /// filter: [`ForeignPngFilter`] -> libpng row filter flag(s)
    ///
    /// palette: `bool` -> Quantise to 8bpp palette
    ///
    /// Q: `i32` -> Quantisation quality
    ///
    /// dither: `f64` -> Amount of dithering
    ///
    /// bitdepth: `i32` -> Write as a 1, 2, 4, 8 or 16 bit image
    ///
    /// effort: `i32` -> Quantisation CPU effort
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn pngsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "pngsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("PngsaveBuffer (vips_pngsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSavePngTarget (pngsave_target), save image to target as PNG, nocache (.png), priority=0, mono rgb alpha cicp
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn pngsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "pngsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("PngsaveTarget (vips_pngsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSavePngTarget (pngsave_target), save image to target as PNG, nocache (.png), priority=0, mono rgb alpha cicp
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// compression: `i32` -> Compression factor
    ///
    /// interlace: `bool` -> Interlace image
    ///
    /// filter: [`ForeignPngFilter`] -> libpng row filter flag(s)
    ///
    /// palette: `bool` -> Quantise to 8bpp palette
    ///
    /// Q: `i32` -> Quantisation quality
    ///
    /// dither: `f64` -> Amount of dithering
    ///
    /// bitdepth: `i32` -> Write as a 1, 2, 4, 8 or 16 bit image
    ///
    /// effort: `i32` -> Quantisation CPU effort
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn pngsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "pngsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("PngsaveTarget (vips_pngsave_target) failed".to_string()),
        )
    }

    /// VipsForeignLoadPpmFile (ppmload), load ppm from file (.pbm, .pgm, .ppm, .pfm, .pnm), priority=200, untrusted, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn ppmload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ppmload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Ppmload (vips_ppmload) failed".to_string()),
        )
    }

    /// VipsForeignLoadPpmFile (ppmload), load ppm from file (.pbm, .pgm, .ppm, .pfm, .pnm), priority=200, untrusted, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn ppmload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ppmload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Ppmload (vips_ppmload) failed".to_string()),
        )
    }

    /// VipsForeignLoadPpmBuffer (ppmload_buffer), load ppm from buffer (.pbm, .pgm, .ppm, .pfm, .pnm), priority=200, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn ppmload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ppmload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PpmloadBuffer (vips_ppmload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadPpmBuffer (ppmload_buffer), load ppm from buffer (.pbm, .pgm, .ppm, .pfm, .pnm), priority=200, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn ppmload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ppmload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PpmloadBuffer (vips_ppmload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadPpmSource (ppmload_source), load ppm from source, nocache (.pbm, .pgm, .ppm, .pfm, .pnm), priority=200, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn ppmload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ppmload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PpmloadSource (vips_ppmload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadPpmSource (ppmload_source), load ppm from source, nocache (.pbm, .pgm, .ppm, .pfm, .pnm), priority=200, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn ppmload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "ppmload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("PpmloadSource (vips_ppmload_source) failed".to_string()),
        )
    }

    /// VipsForeignSavePpmFile (ppmsave), save image to ppm file, nocache (.pbm, .pgm, .ppm, .pfm, .pnm), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn ppmsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "ppmsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Ppmsave (vips_ppmsave) failed".to_string()),
        )
    }

    /// VipsForeignSavePpmFile (ppmsave), save image to ppm file, nocache (.pbm, .pgm, .ppm, .pfm, .pnm), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// format: [`ForeignPpmFormat`] -> Format to save in
    ///
    /// ascii: `bool` -> Save as ascii
    ///
    /// bitdepth: `i32` -> Set to 1 to write as a 1 bit image
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn ppmsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "ppmsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Ppmsave (vips_ppmsave) failed".to_string()),
        )
    }

    /// VipsForeignSavePpmTarget (ppmsave_target), save to ppm, nocache (.ppm), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn ppmsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "ppmsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("PpmsaveTarget (vips_ppmsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSavePpmTarget (ppmsave_target), save to ppm, nocache (.ppm), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// format: [`ForeignPpmFormat`] -> Format to save in
    ///
    /// ascii: `bool` -> Save as ascii
    ///
    /// bitdepth: `i32` -> Set to 1 to write as a 1 bit image
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn ppmsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "ppmsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("PpmsaveTarget (vips_ppmsave_target) failed".to_string()),
        )
    }

    /// VipsPremultiply (premultiply), premultiply image alpha
    /// returns `VipsImage` - Output image
    pub fn premultiply(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "premultiply",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Premultiply (vips_premultiply) failed".to_string()),
        )
    }

    /// VipsPremultiply (premultiply), premultiply image alpha
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// max_alpha: `f64` -> Maximum value of alpha channel
    ///
    /// uchar: `bool` -> Output should be uchar
    pub fn premultiply_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "premultiply",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Premultiply (vips_premultiply) failed".to_string()),
        )
    }

    /// VipsPrewitt (prewitt), Prewitt edge detector
    /// returns `VipsImage` - Output image
    pub fn prewitt(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "prewitt",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Prewitt (vips_prewitt) failed".to_string()),
        )
    }

    /// VipsProfile (profile), find image profiles
    /// Tuple (
    /// VipsImage - First non-zero pixel in column
    /// VipsImage - First non-zero pixel in row
    ///)
    pub fn profile(
        &self,
    ) -> Result<(
        VipsImage,
        VipsImage,
    )> {
        let mut columns_out = VipsImage::from(null_mut());
        let mut rows_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "profile",
            VOption::new()
                .set("in", self)
                .set(
                    "columns",
                    &mut columns_out,
                )
                .set(
                    "rows",
                    &mut rows_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            (
                columns_out,
                rows_out,
            ),
            Error::OperationError("Profile (vips_profile) failed".to_string()),
        )
    }

    /// VipsProfileLoad (profile_load), load named ICC profile
    /// returns `Vec<u8>` - Loaded profile
    ///
    /// name: `&str` -> Profile name
    pub fn profile_load(name: &str) -> Result<Vec<u8>> {
        let mut profile_out = Vec::new();
        let vips_op_response = call(
            "profile_load",
            VOption::new()
                .set(
                    "name",
                    name,
                )
                .set(
                    "profile",
                    &mut profile_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            profile_out,
            Error::OperationError("ProfileLoad (vips_profile_load) failed".to_string()),
        )
    }

    /// VipsProject (project), find image projections
    /// Tuple (
    /// VipsImage - Sums of columns
    /// VipsImage - Sums of rows
    ///)
    pub fn project(
        &self,
    ) -> Result<(
        VipsImage,
        VipsImage,
    )> {
        let mut columns_out = VipsImage::from(null_mut());
        let mut rows_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "project",
            VOption::new()
                .set("in", self)
                .set(
                    "columns",
                    &mut columns_out,
                )
                .set(
                    "rows",
                    &mut rows_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            (
                columns_out,
                rows_out,
            ),
            Error::OperationError("Project (vips_project) failed".to_string()),
        )
    }

    /// VipsProject (project), find image projections
    /// Tuple (
    /// VipsImage - Sums of columns
    /// VipsImage - Sums of rows
    ///)
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// combine: [`Combine`] -> Combine values with this
    pub fn project_with_opts(
        &self,
        option: VOption,
    ) -> Result<(
        VipsImage,
        VipsImage,
    )> {
        let mut columns_out = VipsImage::from(null_mut());
        let mut rows_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "project",
            option
                .set("in", self)
                .set(
                    "columns",
                    &mut columns_out,
                )
                .set(
                    "rows",
                    &mut rows_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            (
                columns_out,
                rows_out,
            ),
            Error::OperationError("Project (vips_project) failed".to_string()),
        )
    }

    /// VipsForeignLoadQoiFile (qoiload), load qoi from file (.qoi), priority=200, untrusted, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn qoiload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "qoiload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Qoiload (vips_qoiload) failed".to_string()),
        )
    }

    /// VipsForeignLoadQoiFile (qoiload), load qoi from file (.qoi), priority=200, untrusted, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn qoiload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "qoiload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Qoiload (vips_qoiload) failed".to_string()),
        )
    }

    /// VipsForeignLoadQoiBuffer (qoiload_buffer), load qoi from buffer (.qoi), priority=200, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn qoiload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "qoiload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("QoiloadBuffer (vips_qoiload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadQoiBuffer (qoiload_buffer), load qoi from buffer (.qoi), priority=200, untrusted, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn qoiload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "qoiload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("QoiloadBuffer (vips_qoiload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadQoiSource (qoiload_source), load qoi from source, nocache (.qoi), priority=200, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn qoiload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "qoiload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("QoiloadSource (vips_qoiload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadQoiSource (qoiload_source), load qoi from source, nocache (.qoi), priority=200, untrusted, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn qoiload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "qoiload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("QoiloadSource (vips_qoiload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveQoiFile (qoisave), save image to file as QOI (.qoi), priority=0, untrusted, rgb alpha
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn qoisave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "qoisave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Qoisave (vips_qoisave) failed".to_string()),
        )
    }

    /// VipsForeignSaveQoiFile (qoisave), save image to file as QOI (.qoi), priority=0, untrusted, rgb alpha
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn qoisave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "qoisave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Qoisave (vips_qoisave) failed".to_string()),
        )
    }

    /// VipsForeignSaveQoiBuffer (qoisave_buffer), save image to buffer as QOI (.qoi), priority=0, untrusted, rgb alpha
    /// returns `Vec<u8>` - Buffer to save to
    pub fn qoisave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "qoisave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("QoisaveBuffer (vips_qoisave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveQoiBuffer (qoisave_buffer), save image to buffer as QOI (.qoi), priority=0, untrusted, rgb alpha
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn qoisave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "qoisave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("QoisaveBuffer (vips_qoisave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveQoiTarget (qoisave_target), save image to target as QOI (.qoi), priority=0, untrusted, rgb alpha
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn qoisave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "qoisave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("QoisaveTarget (vips_qoisave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveQoiTarget (qoisave_target), save image to target as QOI (.qoi), priority=0, untrusted, rgb alpha
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn qoisave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "qoisave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("QoisaveTarget (vips_qoisave_target) failed".to_string()),
        )
    }

    /// VipsQuadratic (quadratic), resample an image with a quadratic transform
    /// returns `VipsImage` - Output image
    ///
    /// coeff: `&VipsImage` -> Coefficient matrix
    pub fn quadratic(&self, coeff: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "quadratic",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "coeff",
                    coeff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Quadratic (vips_quadratic) failed".to_string()),
        )
    }

    /// VipsQuadratic (quadratic), resample an image with a quadratic transform
    /// returns `VipsImage` - Output image
    ///
    /// coeff: `&VipsImage` -> Coefficient matrix
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate values with this
    pub fn quadratic_with_opts(&self, coeff: &VipsImage, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "quadratic",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "coeff",
                    coeff,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Quadratic (vips_quadratic) failed".to_string()),
        )
    }

    /// VipsRad2float (rad2float), unpack Radiance coding to float RGB
    /// returns `VipsImage` - Output image
    pub fn rad2float(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rad2float",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rad2Float (vips_rad2float) failed".to_string()),
        )
    }

    /// VipsForeignLoadRadFile (radload), load a Radiance image from a file (.hdr), priority=-50, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn radload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "radload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Radload (vips_radload) failed".to_string()),
        )
    }

    /// VipsForeignLoadRadFile (radload), load a Radiance image from a file (.hdr), priority=-50, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn radload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "radload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Radload (vips_radload) failed".to_string()),
        )
    }

    /// VipsForeignLoadRadBuffer (radload_buffer), load rad from buffer, priority=-50, untrusted, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn radload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "radload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("RadloadBuffer (vips_radload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadRadBuffer (radload_buffer), load rad from buffer, priority=-50, untrusted, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn radload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "radload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("RadloadBuffer (vips_radload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadRadSource (radload_source), load rad from source, nocache, priority=-50, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn radload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "radload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("RadloadSource (vips_radload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadRadSource (radload_source), load rad from source, nocache, priority=-50, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn radload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "radload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("RadloadSource (vips_radload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveRadFile (radsave), save image to Radiance file, nocache (.hdr), priority=0, mono rgb
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn radsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "radsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Radsave (vips_radsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveRadFile (radsave), save image to Radiance file, nocache (.hdr), priority=0, mono rgb
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn radsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "radsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Radsave (vips_radsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveRadBuffer (radsave_buffer), save image to Radiance buffer, nocache (.hdr), priority=0, mono rgb
    /// returns `Vec<u8>` - Buffer to save to
    pub fn radsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "radsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("RadsaveBuffer (vips_radsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveRadBuffer (radsave_buffer), save image to Radiance buffer, nocache (.hdr), priority=0, mono rgb
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn radsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "radsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("RadsaveBuffer (vips_radsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveRadTarget (radsave_target), save image to Radiance target, nocache (.hdr), priority=0, mono rgb
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn radsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "radsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("RadsaveTarget (vips_radsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveRadTarget (radsave_target), save image to Radiance target, nocache (.hdr), priority=0, mono rgb
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn radsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "radsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("RadsaveTarget (vips_radsave_target) failed".to_string()),
        )
    }

    /// VipsRank (rank), rank filter
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Window width in pixels
    ///
    /// height: `i32` -> Window height in pixels
    ///
    /// index: `i32` -> Select pixel at index
    pub fn rank(&self, width: i32, height: i32, index: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rank",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "index",
                    index,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rank (vips_rank) failed".to_string()),
        )
    }

    /// VipsForeignLoadRaw (rawload), load raw data from a file, priority=0, untrusted, get_flags, get_flags_filename, header
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// bands: `i32` -> Number of bands in image
    pub fn rawload<P: AsRef<Path>>(
        filename: P,
        width: i32,
        height: i32,
        bands: i32,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rawload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "bands",
                    bands,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rawload (vips_rawload) failed".to_string()),
        )
    }

    /// VipsForeignLoadRaw (rawload), load raw data from a file, priority=0, untrusted, get_flags, get_flags_filename, header
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// bands: `i32` -> Number of bands in image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// offset: `u64` -> Offset in bytes from start of file
    ///
    /// format: [`BandFormat`] -> Pixel format in image
    ///
    /// interpretation: [`Interpretation`] -> Pixel interpretation
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn rawload_with_opts<P: AsRef<Path>>(
        filename: P,
        width: i32,
        height: i32,
        bands: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rawload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "bands",
                    bands,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rawload (vips_rawload) failed".to_string()),
        )
    }

    /// VipsForeignSaveRawFile (rawsave), save image to raw file, nocache (.raw), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn rawsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "rawsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Rawsave (vips_rawsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveRawFile (rawsave), save image to raw file, nocache (.raw), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn rawsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "rawsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Rawsave (vips_rawsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveRawBuffer (rawsave_buffer), write raw image to buffer, nocache (.raw), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    pub fn rawsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "rawsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("RawsaveBuffer (vips_rawsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveRawBuffer (rawsave_buffer), write raw image to buffer, nocache (.raw), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn rawsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "rawsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("RawsaveBuffer (vips_rawsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveRawTarget (rawsave_target), write raw image to target, nocache (.raw), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn rawsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "rawsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("RawsaveTarget (vips_rawsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveRawTarget (rawsave_target), write raw image to target, nocache (.raw), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn rawsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "rawsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("RawsaveTarget (vips_rawsave_target) failed".to_string()),
        )
    }

    /// VipsRecomb (recomb), linear recombination with matrix
    /// returns `VipsImage` - Output image
    ///
    /// m: `&VipsImage` -> Matrix of coefficients
    pub fn recomb(&self, m: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "recomb",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("m", m),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Recomb (vips_recomb) failed".to_string()),
        )
    }

    /// VipsReduce (reduce), reduce an image
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `f64` -> Horizontal shrink factor
    ///
    /// vshrink: `f64` -> Vertical shrink factor
    pub fn reduce(&self, hshrink: f64, vshrink: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "reduce",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Reduce (vips_reduce) failed".to_string()),
        )
    }

    /// VipsReduce (reduce), reduce an image
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `f64` -> Horizontal shrink factor
    ///
    /// vshrink: `f64` -> Vertical shrink factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// kernel: [`Kernel`] -> Resampling kernel
    ///
    /// gap: `f64` -> Reducing gap
    pub fn reduce_with_opts(
        &self,
        hshrink: f64,
        vshrink: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "reduce",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Reduce (vips_reduce) failed".to_string()),
        )
    }

    /// VipsReduceh (reduceh), shrink an image horizontally
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `f64` -> Horizontal shrink factor
    pub fn reduceh(&self, hshrink: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "reduceh",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Reduceh (vips_reduceh) failed".to_string()),
        )
    }

    /// VipsReduceh (reduceh), shrink an image horizontally
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `f64` -> Horizontal shrink factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// kernel: [`Kernel`] -> Resampling kernel
    ///
    /// gap: `f64` -> Reducing gap
    pub fn reduceh_with_opts(&self, hshrink: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "reduceh",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Reduceh (vips_reduceh) failed".to_string()),
        )
    }

    /// VipsReducev (reducev), shrink an image vertically
    /// returns `VipsImage` - Output image
    ///
    /// vshrink: `f64` -> Vertical shrink factor
    pub fn reducev(&self, vshrink: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "reducev",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Reducev (vips_reducev) failed".to_string()),
        )
    }

    /// VipsReducev (reducev), shrink an image vertically
    /// returns `VipsImage` - Output image
    ///
    /// vshrink: `f64` -> Vertical shrink factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// kernel: [`Kernel`] -> Resampling kernel
    ///
    /// gap: `f64` -> Reducing gap
    pub fn reducev_with_opts(&self, vshrink: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "reducev",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Reducev (vips_reducev) failed".to_string()),
        )
    }

    /// VipsRelational (relational), relational operation on two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    ///
    /// relational: `OperationRelational` -> Relational to perform
    pub fn relational(
        &self,
        right: &VipsImage,
        relational: OperationRelational,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "relational",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "relational",
                    relational,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Relational (vips_relational) failed".to_string()),
        )
    }

    /// VipsRelationalConst (relational_const), relational operations against a constant
    /// returns `VipsImage` - Output image
    ///
    /// relational: `OperationRelational` -> Relational to perform
    ///
    /// c: `&[f64]` -> Array of constants
    pub fn relational_const(
        &self,
        relational: OperationRelational,
        c: &[f64],
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "relational_const",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "relational",
                    relational,
                )
                .set("c", c),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("RelationalConst (vips_relational_const) failed".to_string()),
        )
    }

    /// VipsRemainder (remainder), remainder after integer division of two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn remainder(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "remainder",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Remainder (vips_remainder) failed".to_string()),
        )
    }

    /// VipsRemainderConst (remainder_const), remainder after integer division of an image and a constant
    /// returns `VipsImage` - Output image
    ///
    /// c: `&[f64]` -> Array of constants
    pub fn remainder_const(&self, c: &[f64]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "remainder_const",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set("c", c),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("RemainderConst (vips_remainder_const) failed".to_string()),
        )
    }

    /// VipsRemosaic (remosaic), rebuild an mosaiced image
    /// returns `VipsImage` - Output image
    ///
    /// old_str: `&str` -> Search for this string
    ///
    /// new_str: `&str` -> And swap for this string
    pub fn remosaic(&self, old_str: &str, new_str: &str) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "remosaic",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "old_str",
                    old_str,
                )
                .set(
                    "new_str",
                    new_str,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Remosaic (vips_remosaic) failed".to_string()),
        )
    }

    /// VipsReplicate (replicate), replicate an image
    /// returns `VipsImage` - Output image
    ///
    /// across: `i32` -> Repeat this many times horizontally
    ///
    /// down: `i32` -> Repeat this many times vertically
    pub fn replicate(&self, across: i32, down: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "replicate",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "across",
                    across,
                )
                .set(
                    "down",
                    down,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Replicate (vips_replicate) failed".to_string()),
        )
    }

    /// VipsResize (resize), resize an image
    /// returns `VipsImage` - Output image
    ///
    /// scale: `f64` -> Scale image by this factor
    pub fn resize(&self, scale: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "resize",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "scale",
                    scale,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Resize (vips_resize) failed".to_string()),
        )
    }

    /// VipsResize (resize), resize an image
    /// returns `VipsImage` - Output image
    ///
    /// scale: `f64` -> Scale image by this factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// kernel: [`Kernel`] -> Resampling kernel
    ///
    /// gap: `f64` -> Reducing gap
    ///
    /// vscale: `f64` -> Vertical scale image by this factor
    pub fn resize_with_opts(&self, scale: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "resize",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "scale",
                    scale,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Resize (vips_resize) failed".to_string()),
        )
    }

    /// VipsRot45 (rot45), rotate an image
    /// returns `VipsImage` - Output image
    pub fn rot45(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rot45",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rot45 (vips_rot45) failed".to_string()),
        )
    }

    /// VipsRot45 (rot45), rotate an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// angle: [`Angle45`] -> Angle to rotate image
    pub fn rot45_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rot45",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rot45 (vips_rot45) failed".to_string()),
        )
    }

    /// VipsRot (rot), rotate an image
    /// returns `VipsImage` - Output image
    ///
    /// angle: `Angle` -> Angle to rotate image
    pub fn rot(&self, angle: Angle) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rot",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "angle",
                    angle,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rot (vips_rot) failed".to_string()),
        )
    }

    /// VipsRotate (rotate), rotate an image by a number of degrees
    /// returns `VipsImage` - Output image
    ///
    /// angle: `f64` -> Rotate clockwise by this many degrees
    pub fn rotate(&self, angle: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rotate",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "angle",
                    angle,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rotate (vips_rotate) failed".to_string()),
        )
    }

    /// VipsRotate (rotate), rotate an image by a number of degrees
    /// returns `VipsImage` - Output image
    ///
    /// angle: `f64` -> Rotate clockwise by this many degrees
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate pixels with this
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// odx: `f64` -> Horizontal output displacement
    ///
    /// ody: `f64` -> Vertical output displacement
    ///
    /// idx: `f64` -> Horizontal input displacement
    ///
    /// idy: `f64` -> Vertical input displacement
    pub fn rotate_with_opts(&self, angle: f64, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "rotate",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "angle",
                    angle,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Rotate (vips_rotate) failed".to_string()),
        )
    }

    /// VipsRound (round), perform a round function on an image
    /// returns `VipsImage` - Output image
    ///
    /// round: `OperationRound` -> Rounding operation to perform
    pub fn round(&self, round: OperationRound) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "round",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "round",
                    round,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Round (vips_round) failed".to_string()),
        )
    }

    /// VipssRGB2HSV (sRGB2HSV), transform sRGB to HSV
    /// returns `VipsImage` - Output image
    pub fn sRGB2HSV(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sRGB2HSV",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("SRgb2Hsv (vips_sRGB2HSV) failed".to_string()),
        )
    }

    /// VipssRGB2scRGB (sRGB2scRGB), convert an sRGB image to scRGB
    /// returns `VipsImage` - Output image
    pub fn sRGB2scRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sRGB2scRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("SRgb2ScRgb (vips_sRGB2scRGB) failed".to_string()),
        )
    }

    /// VipsscRGB2BW (scRGB2BW), convert scRGB to BW
    /// returns `VipsImage` - Output image
    pub fn scRGB2BW(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2BW",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2Bw (vips_scRGB2BW) failed".to_string()),
        )
    }

    /// VipsscRGB2BW (scRGB2BW), convert scRGB to BW
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// depth: `i32` -> Output device space depth in bits
    pub fn scRGB2BW_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2BW",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2Bw (vips_scRGB2BW) failed".to_string()),
        )
    }

    /// VipsscRGB2CICP (scRGB2CICP), transform scRGB to CICP
    /// returns `VipsImage` - Output image
    pub fn scRGB2CICP(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2CICP",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2Cicp (vips_scRGB2CICP) failed".to_string()),
        )
    }

    /// VipsscRGB2CICP (scRGB2CICP), transform scRGB to CICP
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// colour_primaries: [`CICPColourPrimaries`] -> CICP colour primaries (H.273 Table 2)
    ///
    /// transfer_characteristics: [`CICPTransferCharacteristics`] -> CICP transfer characteristics (H.273 Table 3)
    ///
    /// matrix_coefficients: [`CICPMatrixCoefficients`] -> CICP matrix coefficients (H.273 Table 4)
    ///
    /// depth: `i32` -> Output device space depth in bits
    pub fn scRGB2CICP_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2CICP",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2Cicp (vips_scRGB2CICP) failed".to_string()),
        )
    }

    /// VipsscRGB2XYZ (scRGB2XYZ), transform scRGB to XYZ
    /// returns `VipsImage` - Output image
    pub fn scRGB2XYZ(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2XYZ",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2Xyz (vips_scRGB2XYZ) failed".to_string()),
        )
    }

    /// VipsscRGB2sRGB (scRGB2sRGB), convert scRGB to sRGB
    /// returns `VipsImage` - Output image
    pub fn scRGB2sRGB(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2sRGB",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2SRgb (vips_scRGB2sRGB) failed".to_string()),
        )
    }

    /// VipsscRGB2sRGB (scRGB2sRGB), convert scRGB to sRGB
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// depth: `i32` -> Output device space depth in bits
    pub fn scRGB2sRGB_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scRGB2sRGB",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ScRgb2SRgb (vips_scRGB2sRGB) failed".to_string()),
        )
    }

    /// VipsScale (scale), scale an image to uchar
    /// returns `VipsImage` - Output image
    pub fn scale(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scale",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Scale (vips_scale) failed".to_string()),
        )
    }

    /// VipsScale (scale), scale an image to uchar
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// exp: `f64` -> Exponent for log scale
    ///
    /// log: `bool` -> Log scale
    pub fn scale_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scale",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Scale (vips_scale) failed".to_string()),
        )
    }

    /// VipsScharr (scharr), Scharr edge detector
    /// returns `VipsImage` - Output image
    pub fn scharr(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "scharr",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Scharr (vips_scharr) failed".to_string()),
        )
    }

    /// VipsSdf (sdf), create an SDF image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// shape: `SdfShape` -> SDF shape to create
    pub fn sdf(width: i32, height: i32, shape: SdfShape) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sdf",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "shape",
                    shape,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sdf (vips_sdf) failed".to_string()),
        )
    }

    /// VipsSdf (sdf), create an SDF image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// shape: `SdfShape` -> SDF shape to create
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// r: `f64` -> Radius
    ///
    /// a: `&[f64]` -> Point a
    ///
    /// b: `&[f64]` -> Point b
    ///
    /// corners: `&[f64]` -> Corner radii
    pub fn sdf_with_opts(
        width: i32,
        height: i32,
        shape: SdfShape,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sdf",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                )
                .set(
                    "shape",
                    shape,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sdf (vips_sdf) failed".to_string()),
        )
    }

    /// VipsSequential (sequential), check sequential access
    /// returns `VipsImage` - Output image
    pub fn sequential(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sequential",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sequential (vips_sequential) failed".to_string()),
        )
    }

    /// VipsSequential (sequential), check sequential access
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tile_height: `i32` -> Tile height in pixels
    pub fn sequential_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sequential",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sequential (vips_sequential) failed".to_string()),
        )
    }

    /// VipsSharpen (sharpen), unsharp masking for print
    /// returns `VipsImage` - Output image
    pub fn sharpen(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sharpen",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sharpen (vips_sharpen) failed".to_string()),
        )
    }

    /// VipsSharpen (sharpen), unsharp masking for print
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// sigma: `f64` -> Sigma of Gaussian
    ///
    /// x1: `f64` -> Flat/jaggy threshold
    ///
    /// y2: `f64` -> Maximum brightening
    ///
    /// y3: `f64` -> Maximum darkening
    ///
    /// m1: `f64` -> Slope for flat areas
    ///
    /// m2: `f64` -> Slope for jaggy areas
    pub fn sharpen_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sharpen",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sharpen (vips_sharpen) failed".to_string()),
        )
    }

    /// VipsShrink (shrink), shrink an image
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `f64` -> Horizontal shrink factor
    ///
    /// vshrink: `f64` -> Vertical shrink factor
    pub fn shrink(&self, hshrink: f64, vshrink: f64) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "shrink",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Shrink (vips_shrink) failed".to_string()),
        )
    }

    /// VipsShrink (shrink), shrink an image
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `f64` -> Horizontal shrink factor
    ///
    /// vshrink: `f64` -> Vertical shrink factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// ceil: `bool` -> Round-up output dimensions
    pub fn shrink_with_opts(
        &self,
        hshrink: f64,
        vshrink: f64,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "shrink",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Shrink (vips_shrink) failed".to_string()),
        )
    }

    /// VipsShrinkh (shrinkh), shrink an image horizontally
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `i32` -> Horizontal shrink factor
    pub fn shrinkh(&self, hshrink: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "shrinkh",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Shrinkh (vips_shrinkh) failed".to_string()),
        )
    }

    /// VipsShrinkh (shrinkh), shrink an image horizontally
    /// returns `VipsImage` - Output image
    ///
    /// hshrink: `i32` -> Horizontal shrink factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// ceil: `bool` -> Round-up output dimensions
    pub fn shrinkh_with_opts(&self, hshrink: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "shrinkh",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "hshrink",
                    hshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Shrinkh (vips_shrinkh) failed".to_string()),
        )
    }

    /// VipsShrinkv (shrinkv), shrink an image vertically
    /// returns `VipsImage` - Output image
    ///
    /// vshrink: `i32` -> Vertical shrink factor
    pub fn shrinkv(&self, vshrink: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "shrinkv",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Shrinkv (vips_shrinkv) failed".to_string()),
        )
    }

    /// VipsShrinkv (shrinkv), shrink an image vertically
    /// returns `VipsImage` - Output image
    ///
    /// vshrink: `i32` -> Vertical shrink factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// ceil: `bool` -> Round-up output dimensions
    pub fn shrinkv_with_opts(&self, vshrink: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "shrinkv",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "vshrink",
                    vshrink,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Shrinkv (vips_shrinkv) failed".to_string()),
        )
    }

    /// VipsSign (sign), unit vector of pixel
    /// returns `VipsImage` - Output image
    pub fn sign(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sign",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sign (vips_sign) failed".to_string()),
        )
    }

    /// VipsSimilarity (similarity), similarity transform of an image
    /// returns `VipsImage` - Output image
    pub fn similarity(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "similarity",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Similarity (vips_similarity) failed".to_string()),
        )
    }

    /// VipsSimilarity (similarity), similarity transform of an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// scale: `f64` -> Scale by this factor
    ///
    /// angle: `f64` -> Rotate clockwise by this many degrees
    ///
    /// interpolate: `&VipsInterpolate` -> Interpolate pixels with this
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// odx: `f64` -> Horizontal output displacement
    ///
    /// ody: `f64` -> Vertical output displacement
    ///
    /// idx: `f64` -> Horizontal input displacement
    ///
    /// idy: `f64` -> Vertical input displacement
    pub fn similarity_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "similarity",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Similarity (vips_similarity) failed".to_string()),
        )
    }

    /// VipsSines (sines), make a 2D sine wave
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn sines(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sines",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sines (vips_sines) failed".to_string()),
        )
    }

    /// VipsSines (sines), make a 2D sine wave
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    ///
    /// hfreq: `f64` -> Horizontal spatial frequency
    ///
    /// vfreq: `f64` -> Vertical spatial frequency
    pub fn sines_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sines",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sines (vips_sines) failed".to_string()),
        )
    }

    /// VipsSmartcrop (smartcrop), extract an area from an image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Width of extract area
    ///
    /// height: `i32` -> Height of extract area
    pub fn smartcrop(&self, width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "smartcrop",
            VOption::new()
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Smartcrop (vips_smartcrop) failed".to_string()),
        )
    }

    /// VipsSmartcrop (smartcrop), extract an area from an image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Width of extract area
    ///
    /// height: `i32` -> Height of extract area
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// attention_x: `&mut i32` -> Horizontal position of attention centre
    ///
    /// attention_y: `&mut i32` -> Vertical position of attention centre
    ///
    /// interesting: [`Interesting`] -> How to measure interestingness
    ///
    /// interesting_x: `i32` -> Horizontal position of the specific point of interest
    ///
    /// interesting_y: `i32` -> Vertical position of the specific point of interest
    ///
    /// premultiplied: `bool` -> Input image already has premultiplied alpha
    pub fn smartcrop_with_opts(
        &self,
        width: i32,
        height: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "smartcrop",
            option
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Smartcrop (vips_smartcrop) failed".to_string()),
        )
    }

    /// VipsSobel (sobel), Sobel edge detector
    /// returns `VipsImage` - Output image
    pub fn sobel(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sobel",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sobel (vips_sobel) failed".to_string()),
        )
    }

    /// VipsSpcor (spcor), spatial correlation
    /// returns `VipsImage` - Output image
    ///
    /// refp: `&VipsImage` -> Input reference image
    pub fn spcor(&self, refp: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "spcor",
            VOption::new()
                .set("in", self)
                .set(
                    "ref", refp,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Spcor (vips_spcor) failed".to_string()),
        )
    }

    /// VipsSpectrum (spectrum), make displayable power spectrum
    /// returns `VipsImage` - Output image
    pub fn spectrum(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "spectrum",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Spectrum (vips_spectrum) failed".to_string()),
        )
    }

    /// VipsStats (stats), find many image stats
    /// returns `VipsImage` - Output array of statistics
    pub fn stats(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "stats",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Stats (vips_stats) failed".to_string()),
        )
    }

    /// VipsStdif (stdif), statistical difference
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Window width in pixels
    ///
    /// height: `i32` -> Window height in pixels
    pub fn stdif(&self, width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "stdif",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Stdif (vips_stdif) failed".to_string()),
        )
    }

    /// VipsStdif (stdif), statistical difference
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Window width in pixels
    ///
    /// height: `i32` -> Window height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// s0: `f64` -> New deviation
    ///
    /// b: `f64` -> Weight of new deviation
    ///
    /// m0: `f64` -> New mean
    ///
    /// a: `f64` -> Weight of new mean
    pub fn stdif_with_opts(&self, width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "stdif",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Stdif (vips_stdif) failed".to_string()),
        )
    }

    /// VipsSubsample (subsample), subsample an image
    /// returns `VipsImage` - Output image
    ///
    /// xfac: `i32` -> Horizontal subsample factor
    ///
    /// yfac: `i32` -> Vertical subsample factor
    pub fn subsample(&self, xfac: i32, yfac: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "subsample",
            VOption::new()
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "xfac",
                    xfac,
                )
                .set(
                    "yfac",
                    yfac,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Subsample (vips_subsample) failed".to_string()),
        )
    }

    /// VipsSubsample (subsample), subsample an image
    /// returns `VipsImage` - Output image
    ///
    /// xfac: `i32` -> Horizontal subsample factor
    ///
    /// yfac: `i32` -> Vertical subsample factor
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// point: `bool` -> Point sample
    pub fn subsample_with_opts(&self, xfac: i32, yfac: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "subsample",
            option
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "xfac",
                    xfac,
                )
                .set(
                    "yfac",
                    yfac,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Subsample (vips_subsample) failed".to_string()),
        )
    }

    /// VipsSubtract (subtract), subtract two images
    /// returns `VipsImage` - Output image
    ///
    /// right: `&VipsImage` -> Right-hand image argument
    pub fn subtract(&self, right: &VipsImage) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "subtract",
            VOption::new()
                .set(
                    "left",
                    self,
                )
                .set(
                    "right",
                    right,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Subtract (vips_subtract) failed".to_string()),
        )
    }

    /// VipsSum (sum), sum an array of images
    /// returns `VipsImage` - Output image
    ///
    /// inp: `&[&VipsImage]` -> Array of input images
    pub fn sum(inp: &[&VipsImage]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "sum",
            VOption::new()
                .set("in", inp)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Sum (vips_sum) failed".to_string()),
        )
    }

    /// VipsForeignLoadSvgFile (svgload), load SVG with rsvg (.svg, .svgz, .svg.gz), priority=-5, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn svgload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "svgload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Svgload (vips_svgload) failed".to_string()),
        )
    }

    /// VipsForeignLoadSvgFile (svgload), load SVG with rsvg (.svg, .svgz, .svg.gz), priority=-5, untrusted, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// dpi: `f64` -> Render at this DPI
    ///
    /// scale: `f64` -> Scale output by this factor
    ///
    /// unlimited: `bool` -> Allow SVG of any size
    ///
    /// stylesheet: `&str` -> Custom CSS
    ///
    /// high_bitdepth: `bool` -> Enable scRGB 128-bit output (32-bit per channel)
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn svgload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "svgload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Svgload (vips_svgload) failed".to_string()),
        )
    }

    /// VipsForeignLoadSvgBuffer (svgload_buffer), load SVG with rsvg, priority=-5, untrusted, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn svgload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "svgload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("SvgloadBuffer (vips_svgload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadSvgBuffer (svgload_buffer), load SVG with rsvg, priority=-5, untrusted, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// dpi: `f64` -> Render at this DPI
    ///
    /// scale: `f64` -> Scale output by this factor
    ///
    /// unlimited: `bool` -> Allow SVG of any size
    ///
    /// stylesheet: `&str` -> Custom CSS
    ///
    /// high_bitdepth: `bool` -> Enable scRGB 128-bit output (32-bit per channel)
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn svgload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "svgload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("SvgloadBuffer (vips_svgload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadSvgSource (svgload_source), load svg from source, nocache, priority=-5, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn svgload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "svgload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("SvgloadSource (vips_svgload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadSvgSource (svgload_source), load svg from source, nocache, priority=-5, untrusted, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// dpi: `f64` -> Render at this DPI
    ///
    /// scale: `f64` -> Scale output by this factor
    ///
    /// unlimited: `bool` -> Allow SVG of any size
    ///
    /// stylesheet: `&str` -> Custom CSS
    ///
    /// high_bitdepth: `bool` -> Enable scRGB 128-bit output (32-bit per channel)
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn svgload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "svgload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("SvgloadSource (vips_svgload_source) failed".to_string()),
        )
    }

    /// VipsSwitch (switch), find the index of the first non-zero pixel in tests
    /// returns `VipsImage` - Output image
    ///
    /// tests: `&[&VipsImage]` -> Table of images to test
    pub fn switch(tests: &[&VipsImage]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "switch",
            VOption::new()
                .set(
                    "tests",
                    tests,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Switch (vips_switch) failed".to_string()),
        )
    }

    /// VipsSystem (system), run an external command, nocache
    ///
    /// cmd_format: `&str` -> Command to run
    pub fn system(cmd_format: &str) -> Result<()> {
        let vips_op_response = call(
            "system",
            VOption::new().set(
                "cmd_format",
                cmd_format,
            ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("System (vips_system) failed".to_string()),
        )
    }

    /// VipsSystem (system), run an external command, nocache
    ///
    /// cmd_format: `&str` -> Command to run
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// in: `&[&VipsImage]` -> Array of input images
    ///
    /// out: `&mut VipsImage` -> Output image
    ///
    /// in_format: `&str` -> Format for input filename
    ///
    /// out_format: `&str` -> Format for output filename
    ///
    /// cache: `bool` -> Cache this call
    ///
    /// log: `&str` -> Command log
    pub fn system_with_opts(cmd_format: &str, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "system",
            option.set(
                "cmd_format",
                cmd_format,
            ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("System (vips_system) failed".to_string()),
        )
    }

    /// VipsText (text), make a text image
    /// returns `VipsImage` - Output image
    ///
    /// text: `&str` -> Text to render
    pub fn text(text: &str) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "text",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "text",
                    text,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Text (vips_text) failed".to_string()),
        )
    }

    /// VipsText (text), make a text image
    /// returns `VipsImage` - Output image
    ///
    /// text: `&str` -> Text to render
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// font: `&str` -> Font to render with
    ///
    /// width: `i32` -> Maximum image width in pixels
    ///
    /// height: `i32` -> Maximum image height in pixels
    ///
    /// align: [`Align`] -> Align on the low, centre or high edge
    ///
    /// justify: `bool` -> Justify lines
    ///
    /// dpi: `i32` -> DPI to render at
    ///
    /// autofit_dpi: `&mut i32` -> DPI selected by autofit
    ///
    /// spacing: `i32` -> Line spacing
    ///
    /// fontfile: `&str` -> Load this font file
    ///
    /// rgba: `bool` -> Enable RGBA output
    ///
    /// wrap: [`TextWrap`] -> Wrap lines on word or character boundaries
    pub fn text_with_opts(text: &str, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "text",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "text",
                    text,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Text (vips_text) failed".to_string()),
        )
    }

    /// VipsThumbnailFile (thumbnail), generate thumbnail from file, nocache
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to read from
    ///
    /// width: `i32` -> Size to this width
    pub fn thumbnail<P: AsRef<Path>>(filename: P, width: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Thumbnail (vips_thumbnail) failed".to_string()),
        )
    }

    /// VipsThumbnailFile (thumbnail), generate thumbnail from file, nocache
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to read from
    ///
    /// width: `i32` -> Size to this width
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// height: `i32` -> Size to this height
    ///
    /// size: [`Size`] -> Only upsize, only downsize, or both
    ///
    /// no_rotate: `bool` -> Don't use orientation tags to rotate image upright
    ///
    /// crop: [`Interesting`] -> Reduce to fill target rectangle, then crop
    ///
    /// interesting_x: `i32` -> Horizontal position of the specific point of interest for cropping
    ///
    /// interesting_y: `i32` -> Vertical position of the specific point of interest for cropping
    ///
    /// linear: `bool` -> Reduce in linear light
    ///
    /// input_profile: `&str` -> Fallback input profile
    ///
    /// output_profile: `&str` -> Fallback output profile
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    pub fn thumbnail_with_opts<P: AsRef<Path>>(
        filename: P,
        width: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Thumbnail (vips_thumbnail) failed".to_string()),
        )
    }

    /// VipsThumbnailBuffer (thumbnail_buffer), generate thumbnail from buffer, nocache
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// width: `i32` -> Size to this width
    pub fn thumbnail_buffer(buffer: &[u8], width: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ThumbnailBuffer (vips_thumbnail_buffer) failed".to_string()),
        )
    }

    /// VipsThumbnailBuffer (thumbnail_buffer), generate thumbnail from buffer, nocache
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// width: `i32` -> Size to this width
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// option_string: `&str` -> Options that are passed on to the underlying loader
    ///
    /// height: `i32` -> Size to this height
    ///
    /// size: [`Size`] -> Only upsize, only downsize, or both
    ///
    /// no_rotate: `bool` -> Don't use orientation tags to rotate image upright
    ///
    /// crop: [`Interesting`] -> Reduce to fill target rectangle, then crop
    ///
    /// interesting_x: `i32` -> Horizontal position of the specific point of interest for cropping
    ///
    /// interesting_y: `i32` -> Vertical position of the specific point of interest for cropping
    ///
    /// linear: `bool` -> Reduce in linear light
    ///
    /// input_profile: `&str` -> Fallback input profile
    ///
    /// output_profile: `&str` -> Fallback output profile
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    pub fn thumbnail_buffer_with_opts(
        buffer: &[u8],
        width: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ThumbnailBuffer (vips_thumbnail_buffer) failed".to_string()),
        )
    }

    /// VipsThumbnailImage (thumbnail_image), generate thumbnail from image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Size to this width
    pub fn thumbnail_image(&self, width: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail_image",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ThumbnailImage (vips_thumbnail_image) failed".to_string()),
        )
    }

    /// VipsThumbnailImage (thumbnail_image), generate thumbnail from image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Size to this width
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// height: `i32` -> Size to this height
    ///
    /// size: [`Size`] -> Only upsize, only downsize, or both
    ///
    /// no_rotate: `bool` -> Don't use orientation tags to rotate image upright
    ///
    /// crop: [`Interesting`] -> Reduce to fill target rectangle, then crop
    ///
    /// interesting_x: `i32` -> Horizontal position of the specific point of interest for cropping
    ///
    /// interesting_y: `i32` -> Vertical position of the specific point of interest for cropping
    ///
    /// linear: `bool` -> Reduce in linear light
    ///
    /// input_profile: `&str` -> Fallback input profile
    ///
    /// output_profile: `&str` -> Fallback output profile
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    pub fn thumbnail_image_with_opts(&self, width: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail_image",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ThumbnailImage (vips_thumbnail_image) failed".to_string()),
        )
    }

    /// VipsThumbnailSource (thumbnail_source), generate thumbnail from source, nocache
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// width: `i32` -> Size to this width
    pub fn thumbnail_source(source: &VipsSource, width: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ThumbnailSource (vips_thumbnail_source) failed".to_string()),
        )
    }

    /// VipsThumbnailSource (thumbnail_source), generate thumbnail from source, nocache
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// width: `i32` -> Size to this width
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// option_string: `&str` -> Options that are passed on to the underlying loader
    ///
    /// height: `i32` -> Size to this height
    ///
    /// size: [`Size`] -> Only upsize, only downsize, or both
    ///
    /// no_rotate: `bool` -> Don't use orientation tags to rotate image upright
    ///
    /// crop: [`Interesting`] -> Reduce to fill target rectangle, then crop
    ///
    /// interesting_x: `i32` -> Horizontal position of the specific point of interest for cropping
    ///
    /// interesting_y: `i32` -> Vertical position of the specific point of interest for cropping
    ///
    /// linear: `bool` -> Reduce in linear light
    ///
    /// input_profile: `&str` -> Fallback input profile
    ///
    /// output_profile: `&str` -> Fallback output profile
    ///
    /// intent: [`Intent`] -> Rendering intent
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    pub fn thumbnail_source_with_opts(
        source: &VipsSource,
        width: i32,
        option: VOption,
    ) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "thumbnail_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("ThumbnailSource (vips_thumbnail_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadTiffFile (tiffload), load tiff from file (.tif, .tiff), priority=50, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn tiffload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tiffload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Tiffload (vips_tiffload) failed".to_string()),
        )
    }

    /// VipsForeignLoadTiffFile (tiffload), load tiff from file (.tif, .tiff), priority=50, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// autorotate: `bool` -> Rotate image using orientation tag
    ///
    /// subifd: `i32` -> Subifd index
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn tiffload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tiffload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Tiffload (vips_tiffload) failed".to_string()),
        )
    }

    /// VipsForeignLoadTiffBuffer (tiffload_buffer), load tiff from buffer, priority=50, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn tiffload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tiffload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("TiffloadBuffer (vips_tiffload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadTiffBuffer (tiffload_buffer), load tiff from buffer, priority=50, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// autorotate: `bool` -> Rotate image using orientation tag
    ///
    /// subifd: `i32` -> Subifd index
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn tiffload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tiffload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("TiffloadBuffer (vips_tiffload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadTiffSource (tiffload_source), load tiff from source, nocache, priority=50, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn tiffload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tiffload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("TiffloadSource (vips_tiffload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadTiffSource (tiffload_source), load tiff from source, nocache, priority=50, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// autorotate: `bool` -> Rotate image using orientation tag
    ///
    /// subifd: `i32` -> Subifd index
    ///
    /// unlimited: `bool` -> Remove all denial of service limits
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn tiffload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tiffload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("TiffloadSource (vips_tiffload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveTiffFile (tiffsave), save image to tiff file, nocache (.tif, .tiff), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn tiffsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "tiffsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Tiffsave (vips_tiffsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveTiffFile (tiffsave), save image to tiff file, nocache (.tif, .tiff), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// compression: [`ForeignTiffCompression`] -> Compression for this file
    ///
    /// Q: `i32` -> Q factor
    ///
    /// predictor: [`ForeignTiffPredictor`] -> Compression prediction
    ///
    /// tile: `bool` -> Write a tiled tiff
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// pyramid: `bool` -> Write a pyramidal tiff
    ///
    /// miniswhite: `bool` -> Use 0 for white in 1-bit images
    ///
    /// bitdepth: `i32` -> Write as a 1, 2, 4 or 8 bit image
    ///
    /// resunit: [`ForeignTiffResunit`] -> Resolution unit
    ///
    /// xres: `f64` -> Horizontal resolution in pixels/mm
    ///
    /// yres: `f64` -> Vertical resolution in pixels/mm
    ///
    /// bigtiff: `bool` -> Write a bigtiff image
    ///
    /// properties: `bool` -> Write a properties document to IMAGEDESCRIPTION
    ///
    /// region_shrink: [`RegionShrink`] -> Method to shrink regions
    ///
    /// level: `i32` -> Deflate (1-9, default 6) or ZSTD (1-22, default 9) compression level
    ///
    /// lossless: `bool` -> Enable WEBP lossless mode
    ///
    /// depth: [`ForeignDzDepth`] -> Pyramid depth
    ///
    /// subifd: `bool` -> Save pyr layers as sub-IFDs
    ///
    /// premultiply: `bool` -> Save with premultiplied alpha
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn tiffsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "tiffsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Tiffsave (vips_tiffsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveTiffBuffer (tiffsave_buffer), save image to tiff buffer, nocache (.tif, .tiff), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    pub fn tiffsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "tiffsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("TiffsaveBuffer (vips_tiffsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveTiffBuffer (tiffsave_buffer), save image to tiff buffer, nocache (.tif, .tiff), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// compression: [`ForeignTiffCompression`] -> Compression for this file
    ///
    /// Q: `i32` -> Q factor
    ///
    /// predictor: [`ForeignTiffPredictor`] -> Compression prediction
    ///
    /// tile: `bool` -> Write a tiled tiff
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// pyramid: `bool` -> Write a pyramidal tiff
    ///
    /// miniswhite: `bool` -> Use 0 for white in 1-bit images
    ///
    /// bitdepth: `i32` -> Write as a 1, 2, 4 or 8 bit image
    ///
    /// resunit: [`ForeignTiffResunit`] -> Resolution unit
    ///
    /// xres: `f64` -> Horizontal resolution in pixels/mm
    ///
    /// yres: `f64` -> Vertical resolution in pixels/mm
    ///
    /// bigtiff: `bool` -> Write a bigtiff image
    ///
    /// properties: `bool` -> Write a properties document to IMAGEDESCRIPTION
    ///
    /// region_shrink: [`RegionShrink`] -> Method to shrink regions
    ///
    /// level: `i32` -> Deflate (1-9, default 6) or ZSTD (1-22, default 9) compression level
    ///
    /// lossless: `bool` -> Enable WEBP lossless mode
    ///
    /// depth: [`ForeignDzDepth`] -> Pyramid depth
    ///
    /// subifd: `bool` -> Save pyr layers as sub-IFDs
    ///
    /// premultiply: `bool` -> Save with premultiplied alpha
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn tiffsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "tiffsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("TiffsaveBuffer (vips_tiffsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveTiffTarget (tiffsave_target), save image to tiff target, nocache (.tif, .tiff), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn tiffsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "tiffsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("TiffsaveTarget (vips_tiffsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveTiffTarget (tiffsave_target), save image to tiff target, nocache (.tif, .tiff), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// compression: [`ForeignTiffCompression`] -> Compression for this file
    ///
    /// Q: `i32` -> Q factor
    ///
    /// predictor: [`ForeignTiffPredictor`] -> Compression prediction
    ///
    /// tile: `bool` -> Write a tiled tiff
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// pyramid: `bool` -> Write a pyramidal tiff
    ///
    /// miniswhite: `bool` -> Use 0 for white in 1-bit images
    ///
    /// bitdepth: `i32` -> Write as a 1, 2, 4 or 8 bit image
    ///
    /// resunit: [`ForeignTiffResunit`] -> Resolution unit
    ///
    /// xres: `f64` -> Horizontal resolution in pixels/mm
    ///
    /// yres: `f64` -> Vertical resolution in pixels/mm
    ///
    /// bigtiff: `bool` -> Write a bigtiff image
    ///
    /// properties: `bool` -> Write a properties document to IMAGEDESCRIPTION
    ///
    /// region_shrink: [`RegionShrink`] -> Method to shrink regions
    ///
    /// level: `i32` -> Deflate (1-9, default 6) or ZSTD (1-22, default 9) compression level
    ///
    /// lossless: `bool` -> Enable WEBP lossless mode
    ///
    /// depth: [`ForeignDzDepth`] -> Pyramid depth
    ///
    /// subifd: `bool` -> Save pyr layers as sub-IFDs
    ///
    /// premultiply: `bool` -> Save with premultiplied alpha
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn tiffsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "tiffsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("TiffsaveTarget (vips_tiffsave_target) failed".to_string()),
        )
    }

    /// VipsTileCache (tilecache), cache an image as a set of tiles
    /// returns `VipsImage` - Output image
    pub fn tilecache(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tilecache",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Tilecache (vips_tilecache) failed".to_string()),
        )
    }

    /// VipsTileCache (tilecache), cache an image as a set of tiles
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// tile_width: `i32` -> Tile width in pixels
    ///
    /// tile_height: `i32` -> Tile height in pixels
    ///
    /// max_tiles: `i32` -> Maximum number of tiles to cache
    ///
    /// access: [`Access`] -> Expected access pattern
    ///
    /// threaded: `bool` -> Allow threaded access
    ///
    /// persistent: `bool` -> Keep cache between evaluations
    pub fn tilecache_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tilecache",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Tilecache (vips_tilecache) failed".to_string()),
        )
    }

    /// VipsTonelut (tonelut), build a look-up table
    /// returns `VipsImage` - Output image
    pub fn tonelut() -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tonelut",
            VOption::new().set(
                "out",
                &mut out_out,
            ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Tonelut (vips_tonelut) failed".to_string()),
        )
    }

    /// VipsTonelut (tonelut), build a look-up table
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// in_max: `i32` -> Size of LUT to build
    ///
    /// out_max: `i32` -> Maximum value in output LUT
    ///
    /// Lb: `f64` -> Lowest value in output
    ///
    /// Lw: `f64` -> Highest value in output
    ///
    /// Ps: `f64` -> Position of shadow
    ///
    /// Pm: `f64` -> Position of mid-tones
    ///
    /// Ph: `f64` -> Position of highlights
    ///
    /// S: `f64` -> Adjust shadows by this much
    ///
    /// M: `f64` -> Adjust mid-tones by this much
    ///
    /// H: `f64` -> Adjust highlights by this much
    pub fn tonelut_with_opts(option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "tonelut",
            option.set(
                "out",
                &mut out_out,
            ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Tonelut (vips_tonelut) failed".to_string()),
        )
    }

    /// VipsTranspose3d (transpose3d), transpose3d an image
    /// returns `VipsImage` - Output image
    pub fn transpose3d(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "transpose3d",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Transpose3D (vips_transpose3d) failed".to_string()),
        )
    }

    /// VipsTranspose3d (transpose3d), transpose3d an image
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page_height: `i32` -> Height of each input page
    pub fn transpose3d_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "transpose3d",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Transpose3D (vips_transpose3d) failed".to_string()),
        )
    }

    /// VipsForeignLoadUhdrFile (uhdrload), load a UHDR image (.jpg, .jpeg, .jpe, .jfif), priority=151, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn uhdrload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "uhdrload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Uhdrload (vips_uhdrload) failed".to_string()),
        )
    }

    /// VipsForeignLoadUhdrFile (uhdrload), load a UHDR image (.jpg, .jpeg, .jpe, .jfif), priority=151, is_a, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shrink: `i32` -> Shrink factor on load
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn uhdrload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "uhdrload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Uhdrload (vips_uhdrload) failed".to_string()),
        )
    }

    /// VipsForeignLoadUhdrBuffer (uhdrload_buffer), load a UHDR image, priority=151, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn uhdrload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "uhdrload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("UhdrloadBuffer (vips_uhdrload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadUhdrBuffer (uhdrload_buffer), load a UHDR image, priority=151, is_a_buffer, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shrink: `i32` -> Shrink factor on load
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn uhdrload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "uhdrload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("UhdrloadBuffer (vips_uhdrload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadUhdrSource (uhdrload_source), load a UHDR image, nocache, priority=151, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn uhdrload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "uhdrload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("UhdrloadSource (vips_uhdrload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadUhdrSource (uhdrload_source), load a UHDR image, nocache, priority=151, is_a_source, get_flags, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// shrink: `i32` -> Shrink factor on load
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn uhdrload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "uhdrload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("UhdrloadSource (vips_uhdrload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveUhdrFile (uhdrsave), save image in UltraHDR format, nocache (), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn uhdrsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "uhdrsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Uhdrsave (vips_uhdrsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveUhdrFile (uhdrsave), save image in UltraHDR format, nocache (), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// gainmap_scale_factor: `i32` -> The scale factor of base image to gainmap image
    ///
    /// peak_brightness: `f64` -> Target display peak brightness in nits
    ///
    /// max_content_boost: `f64` -> Maximum content boost for the gainmap
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn uhdrsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "uhdrsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Uhdrsave (vips_uhdrsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveUhdrBuffer (uhdrsave_buffer), save image in UltraHDR format, nocache (), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    pub fn uhdrsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "uhdrsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("UhdrsaveBuffer (vips_uhdrsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveUhdrBuffer (uhdrsave_buffer), save image in UltraHDR format, nocache (), priority=0,
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// gainmap_scale_factor: `i32` -> The scale factor of base image to gainmap image
    ///
    /// peak_brightness: `f64` -> Target display peak brightness in nits
    ///
    /// max_content_boost: `f64` -> Maximum content boost for the gainmap
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn uhdrsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "uhdrsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("UhdrsaveBuffer (vips_uhdrsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveUhdrTarget (uhdrsave_target), save image in UltraHDR format, nocache (), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn uhdrsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "uhdrsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("UhdrsaveTarget (vips_uhdrsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveUhdrTarget (uhdrsave_target), save image in UltraHDR format, nocache (), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// gainmap_scale_factor: `i32` -> The scale factor of base image to gainmap image
    ///
    /// peak_brightness: `f64` -> Target display peak brightness in nits
    ///
    /// max_content_boost: `f64` -> Maximum content boost for the gainmap
    ///
    /// optimize_coding: `bool` -> Compute optimal Huffman coding tables
    ///
    /// interlace: `bool` -> Generate an interlaced (progressive) jpeg
    ///
    /// subsample_mode: [`ForeignSubsample`] -> Select chroma subsample operation mode
    ///
    /// trellis_quant: `bool` -> Apply trellis quantisation to each 8x8 block
    ///
    /// overshoot_deringing: `bool` -> Apply overshooting to samples with extreme values
    ///
    /// optimize_scans: `bool` -> Split spectrum of DCT coefficients into separate scans
    ///
    /// quant_table: `i32` -> Use predefined quantization table with given index
    ///
    /// restart_interval: `i32` -> Add restart markers every specified number of mcu
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn uhdrsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "uhdrsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("UhdrsaveTarget (vips_uhdrsave_target) failed".to_string()),
        )
    }

    /// VipsUnpremultiply (unpremultiply), unpremultiply image alpha
    /// returns `VipsImage` - Output image
    pub fn unpremultiply(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "unpremultiply",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Unpremultiply (vips_unpremultiply) failed".to_string()),
        )
    }

    /// VipsUnpremultiply (unpremultiply), unpremultiply image alpha
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// max_alpha: `f64` -> Maximum value of alpha channel
    ///
    /// alpha_band: `i32` -> Unpremultiply with this alpha
    ///
    /// uchar: `bool` -> Output should be uchar
    pub fn unpremultiply_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "unpremultiply",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Unpremultiply (vips_unpremultiply) failed".to_string()),
        )
    }

    /// VipsForeignLoadVipsFile (vipsload), load vips from file (.v, .vips), priority=200, untrusted, is_a, get_flags, get_flags_filename, header
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn vipsload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "vipsload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Vipsload (vips_vipsload) failed".to_string()),
        )
    }

    /// VipsForeignLoadVipsFile (vipsload), load vips from file (.v, .vips), priority=200, untrusted, is_a, get_flags, get_flags_filename, header
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn vipsload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "vipsload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Vipsload (vips_vipsload) failed".to_string()),
        )
    }

    /// VipsForeignLoadVipsSource (vipsload_source), load vips from source, nocache, priority=200, untrusted, is_a_source, get_flags, get_flags_filename, header
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn vipsload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "vipsload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("VipsloadSource (vips_vipsload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadVipsSource (vipsload_source), load vips from source, nocache, priority=200, untrusted, is_a_source, get_flags, get_flags_filename, header
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn vipsload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "vipsload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("VipsloadSource (vips_vipsload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveVipsFile (vipssave), save image to file in vips format, nocache (.v, .vips), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn vipssave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "vipssave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Vipssave (vips_vipssave) failed".to_string()),
        )
    }

    /// VipsForeignSaveVipsFile (vipssave), save image to file in vips format, nocache (.v, .vips), priority=0,
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn vipssave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "vipssave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Vipssave (vips_vipssave) failed".to_string()),
        )
    }

    /// VipsForeignSaveVipsTarget (vipssave_target), save image to target in vips format, nocache (.v, .vips), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn vipssave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "vipssave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("VipssaveTarget (vips_vipssave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveVipsTarget (vipssave_target), save image to target in vips format, nocache (.v, .vips), priority=0,
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn vipssave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "vipssave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("VipssaveTarget (vips_vipssave_target) failed".to_string()),
        )
    }

    /// VipsForeignLoadWebpFile (webpload), load webp from file (.webp), priority=200, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    pub fn webpload<P: AsRef<Path>>(filename: P) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "webpload",
            VOption::new()
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Webpload (vips_webpload) failed".to_string()),
        )
    }

    /// VipsForeignLoadWebpFile (webpload), load webp from file (.webp), priority=200, is_a, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// filename: `AsRef<Path>` -> Filename to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// scale: `f64` -> Factor to scale by
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn webpload_with_opts<P: AsRef<Path>>(filename: P, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "webpload",
            option
                .set(
                    "filename",
                    filename.as_ref(),
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Webpload (vips_webpload) failed".to_string()),
        )
    }

    /// VipsForeignLoadWebpBuffer (webpload_buffer), load webp from buffer, priority=200, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    pub fn webpload_buffer(buffer: &[u8]) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "webpload_buffer",
            VOption::new()
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("WebploadBuffer (vips_webpload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadWebpBuffer (webpload_buffer), load webp from buffer, priority=200, is_a_buffer, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// buffer: `&[u8]` -> Buffer to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// scale: `f64` -> Factor to scale by
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn webpload_buffer_with_opts(buffer: &[u8], option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "webpload_buffer",
            option
                .set(
                    "buffer",
                    buffer,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("WebploadBuffer (vips_webpload_buffer) failed".to_string()),
        )
    }

    /// VipsForeignLoadWebpSource (webpload_source), load webp from source, nocache, priority=200, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    pub fn webpload_source(source: &VipsSource) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "webpload_source",
            VOption::new()
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("WebploadSource (vips_webpload_source) failed".to_string()),
        )
    }

    /// VipsForeignLoadWebpSource (webpload_source), load webp from source, nocache, priority=200, is_a_source, get_flags, get_flags_filename, header, load
    /// returns `VipsImage` - Output image
    ///
    /// source: `&VipsSource` -> Source to load from
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// page: `i32` -> First page to load
    ///
    /// n: `i32` -> Number of pages to load, -1 for all
    ///
    /// scale: `f64` -> Factor to scale by
    ///
    /// flags: [`ForeignFlags`] -> Flags for this file
    ///
    /// memory: `bool` -> Force open via memory
    ///
    /// access: [`Access`] -> Required access pattern for this file
    ///
    /// fail_on: [`FailOn`] -> Error level to fail on
    ///
    /// revalidate: `bool` -> Don't use a cached result for this operation
    pub fn webpload_source_with_opts(source: &VipsSource, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "webpload_source",
            option
                .set(
                    "source",
                    source,
                )
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("WebploadSource (vips_webpload_source) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpFile (webpsave), save as WebP, nocache (.webp), priority=0, rgb alpha
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    pub fn webpsave<P: AsRef<Path>>(&self, filename: P) -> Result<()> {
        let vips_op_response = call(
            "webpsave",
            VOption::new()
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Webpsave (vips_webpsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpFile (webpsave), save as WebP, nocache (.webp), priority=0, rgb alpha
    ///
    /// filename: `AsRef<Path>` -> Filename to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// exact: `bool` -> Preserve color values from transparent pixels
    ///
    /// preset: [`ForeignWebpPreset`] -> Preset for lossy compression
    ///
    /// smart_subsample: `bool` -> Enable high quality chroma subsampling
    ///
    /// near_lossless: `bool` -> Enable preprocessing in lossless mode (uses Q)
    ///
    /// alpha_q: `i32` -> Change alpha plane fidelity for lossy compression
    ///
    /// min_size: `bool` -> Optimise for minimum size
    ///
    /// kmin: `i32` -> Minimum number of frames between key frames
    ///
    /// kmax: `i32` -> Maximum number of frames between key frames
    ///
    /// effort: `i32` -> Level of CPU effort to reduce file size
    ///
    /// target_size: `i32` -> Desired target size in bytes
    ///
    /// mixed: `bool` -> Allow mixed encoding (might reduce file size)
    ///
    /// smart_deblock: `bool` -> Enable auto-adjusting of the deblocking filter
    ///
    /// passes: `i32` -> Number of entropy-analysis passes (in [1..10])
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn webpsave_with_opts<P: AsRef<Path>>(&self, filename: P, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "webpsave",
            option
                .set("in", self)
                .set(
                    "filename",
                    filename.as_ref(),
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("Webpsave (vips_webpsave) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpBuffer (webpsave_buffer), save as WebP, nocache (.webp), priority=0, rgb alpha
    /// returns `Vec<u8>` - Buffer to save to
    pub fn webpsave_buffer(&self) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "webpsave_buffer",
            VOption::new()
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("WebpsaveBuffer (vips_webpsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpBuffer (webpsave_buffer), save as WebP, nocache (.webp), priority=0, rgb alpha
    /// returns `Vec<u8>` - Buffer to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// exact: `bool` -> Preserve color values from transparent pixels
    ///
    /// preset: [`ForeignWebpPreset`] -> Preset for lossy compression
    ///
    /// smart_subsample: `bool` -> Enable high quality chroma subsampling
    ///
    /// near_lossless: `bool` -> Enable preprocessing in lossless mode (uses Q)
    ///
    /// alpha_q: `i32` -> Change alpha plane fidelity for lossy compression
    ///
    /// min_size: `bool` -> Optimise for minimum size
    ///
    /// kmin: `i32` -> Minimum number of frames between key frames
    ///
    /// kmax: `i32` -> Maximum number of frames between key frames
    ///
    /// effort: `i32` -> Level of CPU effort to reduce file size
    ///
    /// target_size: `i32` -> Desired target size in bytes
    ///
    /// mixed: `bool` -> Allow mixed encoding (might reduce file size)
    ///
    /// smart_deblock: `bool` -> Enable auto-adjusting of the deblocking filter
    ///
    /// passes: `i32` -> Number of entropy-analysis passes (in [1..10])
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn webpsave_buffer_with_opts(&self, option: VOption) -> Result<Vec<u8>> {
        let mut buffer_out = Vec::new();
        let vips_op_response = call(
            "webpsave_buffer",
            option
                .set("in", self)
                .set(
                    "buffer",
                    &mut buffer_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            buffer_out,
            Error::OperationError("WebpsaveBuffer (vips_webpsave_buffer) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpMime (webpsave_mime), save image to webp mime, nocache (.webp), priority=0, rgb alpha
    pub fn webpsave_mime(&self) -> Result<()> {
        let vips_op_response = call(
            "webpsave_mime",
            VOption::new().set("in", self),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("WebpsaveMime (vips_webpsave_mime) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpMime (webpsave_mime), save image to webp mime, nocache (.webp), priority=0, rgb alpha
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// exact: `bool` -> Preserve color values from transparent pixels
    ///
    /// preset: [`ForeignWebpPreset`] -> Preset for lossy compression
    ///
    /// smart_subsample: `bool` -> Enable high quality chroma subsampling
    ///
    /// near_lossless: `bool` -> Enable preprocessing in lossless mode (uses Q)
    ///
    /// alpha_q: `i32` -> Change alpha plane fidelity for lossy compression
    ///
    /// min_size: `bool` -> Optimise for minimum size
    ///
    /// kmin: `i32` -> Minimum number of frames between key frames
    ///
    /// kmax: `i32` -> Maximum number of frames between key frames
    ///
    /// effort: `i32` -> Level of CPU effort to reduce file size
    ///
    /// target_size: `i32` -> Desired target size in bytes
    ///
    /// mixed: `bool` -> Allow mixed encoding (might reduce file size)
    ///
    /// smart_deblock: `bool` -> Enable auto-adjusting of the deblocking filter
    ///
    /// passes: `i32` -> Number of entropy-analysis passes (in [1..10])
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn webpsave_mime_with_opts(&self, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "webpsave_mime",
            option.set("in", self),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("WebpsaveMime (vips_webpsave_mime) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpTarget (webpsave_target), save as WebP, nocache (.webp), priority=0, rgb alpha
    ///
    /// target: `&VipsTarget` -> Target to save to
    pub fn webpsave_target(&self, target: &VipsTarget) -> Result<()> {
        let vips_op_response = call(
            "webpsave_target",
            VOption::new()
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("WebpsaveTarget (vips_webpsave_target) failed".to_string()),
        )
    }

    /// VipsForeignSaveWebpTarget (webpsave_target), save as WebP, nocache (.webp), priority=0, rgb alpha
    ///
    /// target: `&VipsTarget` -> Target to save to
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// Q: `i32` -> Q factor
    ///
    /// lossless: `bool` -> Enable lossless compression
    ///
    /// exact: `bool` -> Preserve color values from transparent pixels
    ///
    /// preset: [`ForeignWebpPreset`] -> Preset for lossy compression
    ///
    /// smart_subsample: `bool` -> Enable high quality chroma subsampling
    ///
    /// near_lossless: `bool` -> Enable preprocessing in lossless mode (uses Q)
    ///
    /// alpha_q: `i32` -> Change alpha plane fidelity for lossy compression
    ///
    /// min_size: `bool` -> Optimise for minimum size
    ///
    /// kmin: `i32` -> Minimum number of frames between key frames
    ///
    /// kmax: `i32` -> Maximum number of frames between key frames
    ///
    /// effort: `i32` -> Level of CPU effort to reduce file size
    ///
    /// target_size: `i32` -> Desired target size in bytes
    ///
    /// mixed: `bool` -> Allow mixed encoding (might reduce file size)
    ///
    /// smart_deblock: `bool` -> Enable auto-adjusting of the deblocking filter
    ///
    /// passes: `i32` -> Number of entropy-analysis passes (in [1..10])
    ///
    /// keep: [`ForeignKeep`] -> Which metadata to retain
    ///
    /// background: `&[f64]` -> Background value
    ///
    /// page_height: `i32` -> Set page height for multipage save
    ///
    /// profile: `&str` -> Filename of ICC profile to embed
    pub fn webpsave_target_with_opts(&self, target: &VipsTarget, option: VOption) -> Result<()> {
        let vips_op_response = call(
            "webpsave_target",
            option
                .set("in", self)
                .set(
                    "target",
                    target,
                ),
        )?;
        utils::result(
            vips_op_response,
            (),
            Error::OperationError("WebpsaveTarget (vips_webpsave_target) failed".to_string()),
        )
    }

    /// VipsWorley (worley), make a worley noise image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn worley(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "worley",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Worley (vips_worley) failed".to_string()),
        )
    }

    /// VipsWorley (worley), make a worley noise image
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// cell_size: `i32` -> Size of Worley cells
    ///
    /// seed: `i32` -> Random number seed
    pub fn worley_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "worley",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Worley (vips_worley) failed".to_string()),
        )
    }

    /// VipsWrap (wrap), wrap image origin
    /// returns `VipsImage` - Output image
    pub fn wrap(&self) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "wrap",
            VOption::new()
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Wrap (vips_wrap) failed".to_string()),
        )
    }

    /// VipsWrap (wrap), wrap image origin
    /// returns `VipsImage` - Output image
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// x: `i32` -> Left edge of input in output
    ///
    /// y: `i32` -> Top edge of input in output
    pub fn wrap_with_opts(&self, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "wrap",
            option
                .set("in", self)
                .set(
                    "out",
                    &mut out_out,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Wrap (vips_wrap) failed".to_string()),
        )
    }

    /// VipsXyz (xyz), make an image where pixel values are coordinates
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn xyz(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "xyz",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz (vips_xyz) failed".to_string()),
        )
    }

    /// VipsXyz (xyz), make an image where pixel values are coordinates
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// csize: `i32` -> Size of third dimension
    ///
    /// dsize: `i32` -> Size of fourth dimension
    ///
    /// esize: `i32` -> Size of fifth dimension
    pub fn xyz_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "xyz",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Xyz (vips_xyz) failed".to_string()),
        )
    }

    /// VipsZone (zone), make a zone plate
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    pub fn zone(width: i32, height: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "zone",
            VOption::new()
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Zone (vips_zone) failed".to_string()),
        )
    }

    /// VipsZone (zone), make a zone plate
    /// returns `VipsImage` - Output image
    ///
    /// width: `i32` -> Image width in pixels
    ///
    /// height: `i32` -> Image height in pixels
    ///
    /// <ins>Optional arguments</ins>
    ///
    /// uchar: `bool` -> Output an unsigned char image
    pub fn zone_with_opts(width: i32, height: i32, option: VOption) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "zone",
            option
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "width",
                    width,
                )
                .set(
                    "height",
                    height,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Zone (vips_zone) failed".to_string()),
        )
    }

    /// VipsZoom (zoom), zoom an image
    /// returns `VipsImage` - Output image
    ///
    /// xfac: `i32` -> Horizontal zoom factor
    ///
    /// yfac: `i32` -> Vertical zoom factor
    pub fn zoom(&self, xfac: i32, yfac: i32) -> Result<VipsImage> {
        let mut out_out = VipsImage::from(null_mut());
        let vips_op_response = call(
            "zoom",
            VOption::new()
                .set(
                    "input",
                    self,
                )
                .set(
                    "out",
                    &mut out_out,
                )
                .set(
                    "xfac",
                    xfac,
                )
                .set(
                    "yfac",
                    yfac,
                ),
        )?;
        utils::result(
            vips_op_response,
            out_out,
            Error::OperationError("Zoom (vips_zoom) failed".to_string()),
        )
    }

    // Alias for operator overload
    pub(crate) fn add_image(&self, right: &VipsImage) -> Result<VipsImage> {
        self.add(right)
    }

    /// VipsBandjoin (bandjoin), bandwise join two images
    /// returns `VipsImage` - Output image
    ///
    /// other: `VipsImage` -> Input images
    pub fn bandjoin2(&self, other: &VipsImage) -> Result<VipsImage> {
        Self::bandjoin(&[self, other])
    }

    /// VipsMedian (median), median filter of the specified size.
    pub fn median(&self, size: i32) -> Result<VipsImage> {
        self.rank(
            size,
            size,
            (size * size) / 2,
        )
    }
}
