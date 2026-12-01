//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone, Default)]
pub struct BannerPresetSheet {
    sheet: Sheet,
}
impl BannerPresetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 26usize] = [
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::Float32,
        ColumnDataType::Int32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BannerPreset")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BannerPreset", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BannerPresetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BannerPresetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BannerPresetSheet {
    type Row = BannerPresetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            CameraPositionX: row.columns[0].into_f32().copied()?,
            CameraPositionY: row.columns[1].into_f32().copied()?,
            CameraPositionZ: row.columns[2].into_f32().copied()?,
            CameraTargetX: row.columns[3].into_f32().copied()?,
            CameraTargetY: row.columns[4].into_f32().copied()?,
            CameraTargetZ: row.columns[5].into_f32().copied()?,
            AnimationProgress: row.columns[9].into_f32().copied()?,
            HeadDirectionX: row.columns[11].into_f32().copied()?,
            HeadDirectionY: row.columns[12].into_f32().copied()?,
            EyeDirectionX: row.columns[13].into_f32().copied()?,
            EyeDirectionY: row.columns[14].into_f32().copied()?,
            Expression: row.columns[10].into_i32().copied()?,
            BannerTimeline: row.columns[8].into_u16().copied()?,
            ImageRotation: row.columns[6].into_i16().copied()?,
            DirectionalLightingVerticalAngle: row.columns[20].into_i16().copied()?,
            DirectionalLightingHorizontalAngle: row.columns[21].into_i16().copied()?,
            CameraZoom: row.columns[7].into_u8().copied()?,
            BannerDesignPreset: row.columns[15].into_u8().copied()?,
            DirectionalLightingColorRed: row.columns[16].into_u8().copied()?,
            DirectionalLightingColorGreen: row.columns[17].into_u8().copied()?,
            DirectionalLightingColorBlue: row.columns[18].into_u8().copied()?,
            DirectionalLightingBrightness: row.columns[19].into_u8().copied()?,
            AmbientLightingColorRed: row.columns[22].into_u8().copied()?,
            AmbientLightingColorGreen: row.columns[23].into_u8().copied()?,
            AmbientLightingColorBlue: row.columns[24].into_u8().copied()?,
            AmbientLightingBrightness: row.columns[25].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BannerPresetSheet {
    type Item = (u32, Vec<(u16, BannerPresetRow)>);
    type IntoIter = StructuredSheetIterator<'a, BannerPresetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BannerPresetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BannerPresetRow {
    pub CameraPositionX: f32,
    pub CameraPositionY: f32,
    pub CameraPositionZ: f32,
    pub CameraTargetX: f32,
    pub CameraTargetY: f32,
    pub CameraTargetZ: f32,
    pub AnimationProgress: f32,
    pub HeadDirectionX: f32,
    pub HeadDirectionY: f32,
    pub EyeDirectionX: f32,
    pub EyeDirectionY: f32,
    pub Expression: i32,
    pub BannerTimeline: u16,
    pub ImageRotation: i16,
    pub DirectionalLightingVerticalAngle: i16,
    pub DirectionalLightingHorizontalAngle: i16,
    pub CameraZoom: u8,
    pub BannerDesignPreset: u8,
    pub DirectionalLightingColorRed: u8,
    pub DirectionalLightingColorGreen: u8,
    pub DirectionalLightingColorBlue: u8,
    pub DirectionalLightingBrightness: u8,
    pub AmbientLightingColorRed: u8,
    pub AmbientLightingColorGreen: u8,
    pub AmbientLightingColorBlue: u8,
    pub AmbientLightingBrightness: u8,
}
