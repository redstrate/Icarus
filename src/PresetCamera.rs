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
pub struct PresetCameraSheet {
    sheet: Sheet,
}
impl PresetCameraSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 19usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("PresetCamera")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "PresetCamera", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PresetCameraRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PresetCameraRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PresetCameraSheet {
    type Row = PresetCameraRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            PosX: row.columns[1].into_f32().copied()?,
            PosY: row.columns[2].into_f32().copied()?,
            PosZ: row.columns[3].into_f32().copied()?,
            Elezen: row.columns[4].into_f32().copied()?,
            Lalafell: row.columns[5].into_f32().copied()?,
            Miqote: row.columns[6].into_f32().copied()?,
            Roe: row.columns[7].into_f32().copied()?,
            Hrothgar: row.columns[8].into_f32().copied()?,
            Viera: row.columns[9].into_f32().copied()?,
            Unknown0: row.columns[10].into_f32().copied()?,
            Hyur_F: row.columns[11].into_f32().copied()?,
            Elezen_F: row.columns[12].into_f32().copied()?,
            Lalafell_F: row.columns[13].into_f32().copied()?,
            Miqote_F: row.columns[14].into_f32().copied()?,
            Roe_F: row.columns[15].into_f32().copied()?,
            Hrothgar_F: row.columns[16].into_f32().copied()?,
            Viera_F: row.columns[17].into_f32().copied()?,
            Unknown_70: row.columns[18].into_f32().copied()?,
            EID: row.columns[0].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PresetCameraSheet {
    type Item = (u32, Vec<(u16, PresetCameraRow)>);
    type IntoIter = StructuredSheetIterator<'a, PresetCameraSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PresetCameraSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PresetCameraRow {
    pub PosX: f32,
    pub PosY: f32,
    pub PosZ: f32,
    pub Elezen: f32,
    pub Lalafell: f32,
    pub Miqote: f32,
    pub Roe: f32,
    pub Hrothgar: f32,
    pub Viera: f32,
    pub Unknown0: f32,
    pub Hyur_F: f32,
    pub Elezen_F: f32,
    pub Lalafell_F: f32,
    pub Miqote_F: f32,
    pub Roe_F: f32,
    pub Hrothgar_F: f32,
    pub Viera_F: f32,
    pub Unknown_70: f32,
    pub EID: u16,
}
