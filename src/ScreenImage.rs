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
pub struct ScreenImageSheet {
    sheet: Sheet,
}
impl ScreenImageSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::Int16,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool0,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ScreenImage")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ScreenImage", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ScreenImageRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ScreenImageRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ScreenImageSheet {
    type Row = ScreenImageRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Image: row.columns[0].into_u32().copied()?,
            Unknown0: row.columns[4].into_i32().copied()?,
            Jingle: row.columns[1].into_i16().copied()?,
            Type: row.columns[2].into_i8().copied()?,
            Lang: row.columns[3].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ScreenImageSheet {
    type Item = (u32, Vec<(u16, ScreenImageRow)>);
    type IntoIter = StructuredSheetIterator<'a, ScreenImageSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ScreenImageSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenImageRow {
    pub Image: u32,
    pub Unknown0: i32,
    pub Jingle: i16,
    pub Type: i8,
    pub Lang: bool,
}
