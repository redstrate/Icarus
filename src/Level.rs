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
pub struct LevelSheet {
    sheet: Sheet,
}
impl LevelSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1034660u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Level")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Level", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<LevelRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<LevelRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for LevelSheet {
    type Row = LevelRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            X: row.columns[0].into_f32().copied()?,
            Y: row.columns[1].into_f32().copied()?,
            Z: row.columns[2].into_f32().copied()?,
            Yaw: row.columns[3].into_f32().copied()?,
            Radius: row.columns[4].into_f32().copied()?,
            Object: row.columns[6].into_u32().copied()?,
            EventId: row.columns[8].into_u32().copied()?,
            Map: row.columns[7].into_u16().copied()?,
            Territory: row.columns[9].into_u16().copied()?,
            Type: row.columns[5].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a LevelSheet {
    type Item = (u32, Vec<(u16, LevelRow)>);
    type IntoIter = StructuredSheetIterator<'a, LevelSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, LevelSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LevelRow {
    pub X: f32,
    pub Y: f32,
    pub Z: f32,
    pub Yaw: f32,
    pub Radius: f32,
    pub Object: u32,
    pub EventId: u32,
    pub Map: u16,
    pub Territory: u16,
    pub Type: u8,
}
