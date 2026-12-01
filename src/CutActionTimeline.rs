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
pub struct CutActionTimelineSheet {
    sheet: Sheet,
}
impl CutActionTimelineSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CutActionTimeline")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CutActionTimeline", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CutActionTimelineRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CutActionTimelineRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CutActionTimelineSheet {
    type Row = CutActionTimelineRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_string().cloned()?,
            Unknown1: row.columns[2].into_i32().copied()?,
            Unknown2: row.columns[1].into_u8().copied()?,
            Unknown3: row.columns[4].into_u8().copied()?,
            Unknown4: row.columns[3].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CutActionTimelineSheet {
    type Item = (u32, Vec<(u16, CutActionTimelineRow)>);
    type IntoIter = StructuredSheetIterator<'a, CutActionTimelineSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CutActionTimelineSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CutActionTimelineRow {
    pub Unknown0: SeString,
    pub Unknown1: i32,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub Unknown4: i8,
}
