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
pub struct GcArmyCaptureSheet {
    sheet: Sheet,
}
impl GcArmyCaptureSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GcArmyCapture")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GcArmyCapture", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GcArmyCaptureRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GcArmyCaptureRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GcArmyCaptureSheet {
    type Row = GcArmyCaptureRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Content: row.columns[0].into_u32().copied()?,
            Unknown1: row.columns[5].into_i32().copied()?,
            ItemLevelRequired: row.columns[3].into_u16().copied()?,
            ItemLevelSync: row.columns[4].into_u16().copied()?,
            RequiredSeals: row.columns[6].into_u16().copied()?,
            RewardExperience: row.columns[7].into_u16().copied()?,
            ClassJobLevelRequired: row.columns[1].into_u8().copied()?,
            ClassJobLevelSync: row.columns[2].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GcArmyCaptureSheet {
    type Item = (u32, Vec<(u16, GcArmyCaptureRow)>);
    type IntoIter = StructuredSheetIterator<'a, GcArmyCaptureSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GcArmyCaptureSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GcArmyCaptureRow {
    pub Content: u32,
    pub Unknown1: i32,
    pub ItemLevelRequired: u16,
    pub ItemLevelSync: u16,
    pub RequiredSeals: u16,
    pub RewardExperience: u16,
    pub ClassJobLevelRequired: u8,
    pub ClassJobLevelSync: u8,
}
