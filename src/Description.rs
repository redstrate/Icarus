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
pub struct DescriptionSheet {
    sheet: Sheet,
}
impl DescriptionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 3604480u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Description")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Description", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DescriptionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DescriptionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DescriptionSheet {
    type Row = DescriptionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            TextLong: row.columns[2].into_string().cloned()?,
            TextShort: row.columns[3].into_string().cloned()?,
            TextCommentary: row.columns[4].into_string().cloned()?,
            Quest: row.columns[1].into_u32().copied()?,
            Section: row.columns[6].into_u32().copied()?,
            Unknown0: row.columns[0].into_u8().copied()?,
            Unknown1: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DescriptionSheet {
    type Item = (u32, Vec<(u16, DescriptionRow)>);
    type IntoIter = StructuredSheetIterator<'a, DescriptionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DescriptionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DescriptionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.TextLong.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionRow {
    pub TextLong: SeString,
    pub TextShort: SeString,
    pub TextCommentary: SeString,
    pub Quest: u32,
    pub Section: u32,
    pub Unknown0: u8,
    pub Unknown1: bool,
}
