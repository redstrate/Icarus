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
pub struct MiniGameTurnBreakStatusSheet {
    sheet: Sheet,
}
impl MiniGameTurnBreakStatusSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 6usize] = [
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MiniGameTurnBreakStatus")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "MiniGameTurnBreakStatus", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MiniGameTurnBreakStatusRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<MiniGameTurnBreakStatusRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MiniGameTurnBreakStatusSheet {
    type Row = MiniGameTurnBreakStatusRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[4].into_string().cloned()?,
            Unknown1: row.columns[5].into_string().cloned()?,
            Unknown2: row.columns[0].into_i32().copied()?,
            Unknown3: row.columns[1].into_u8().copied()?,
            Unknown4: row.columns[3].into_u8().copied()?,
            Unknown5: row.columns[2].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MiniGameTurnBreakStatusSheet {
    type Item = (u32, Vec<(u16, MiniGameTurnBreakStatusRow)>);
    type IntoIter = StructuredSheetIterator<'a, MiniGameTurnBreakStatusSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MiniGameTurnBreakStatusSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MiniGameTurnBreakStatusRow {
    pub Unknown0: SeString,
    pub Unknown1: SeString,
    pub Unknown2: i32,
    pub Unknown3: u8,
    pub Unknown4: u8,
    pub Unknown5: bool,
}
