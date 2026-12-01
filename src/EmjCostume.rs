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
pub struct EmjCostumeSheet {
    sheet: Sheet,
}
impl EmjCostumeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("EmjCostume")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "EmjCostume", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EmjCostumeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EmjCostumeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EmjCostumeSheet {
    type Row = EmjCostumeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Scale: row.columns[6].into_f32().copied()?,
            OffsetX: row.columns[7].into_f32().copied()?,
            OffsetY: row.columns[8].into_f32().copied()?,
            Image: row.columns[0].into_u32().copied()?,
            UnlockQuest: row.columns[1].into_u32().copied()?,
            Unknown0: row.columns[2].into_u32().copied()?,
            UnlockText: row.columns[3].into_u32().copied()?,
            Data: row.columns[4].into_u16().copied()?,
            Sort: row.columns[5].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a EmjCostumeSheet {
    type Item = (u32, Vec<(u16, EmjCostumeRow)>);
    type IntoIter = StructuredSheetIterator<'a, EmjCostumeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EmjCostumeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EmjCostumeRow {
    pub Scale: f32,
    pub OffsetX: f32,
    pub OffsetY: f32,
    pub Image: u32,
    pub UnlockQuest: u32,
    pub Unknown0: u32,
    pub UnlockText: u32,
    pub Data: u16,
    pub Sort: u8,
}
