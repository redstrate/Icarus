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
pub struct MYCWarResultNotebookSheet {
    sheet: Sheet,
}
impl MYCWarResultNotebookSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MYCWarResultNotebook")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MYCWarResultNotebook", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MYCWarResultNotebookRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<MYCWarResultNotebookRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MYCWarResultNotebookSheet {
    type Row = MYCWarResultNotebookRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[9].into_string().cloned()?,
            Description: row.columns[10].into_string().cloned()?,
            NameJP: row.columns[8].into_string().cloned()?,
            Quest: row.columns[3].into_i32().copied()?,
            Unknown0: row.columns[4].into_i32().copied()?,
            Icon: row.columns[5].into_i32().copied()?,
            Image: row.columns[6].into_i32().copied()?,
            Number: row.columns[0].into_u8().copied()?,
            Unknown1: row.columns[1].into_u8().copied()?,
            Link: row.columns[2].into_u8().copied()?,
            Rarity: row.columns[7].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MYCWarResultNotebookSheet {
    type Item = (u32, Vec<(u16, MYCWarResultNotebookRow)>);
    type IntoIter = StructuredSheetIterator<'a, MYCWarResultNotebookSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MYCWarResultNotebookSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for MYCWarResultNotebookSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MYCWarResultNotebookRow {
    pub Name: SeString,
    pub Description: SeString,
    pub NameJP: SeString,
    pub Quest: i32,
    pub Unknown0: i32,
    pub Icon: i32,
    pub Image: i32,
    pub Number: u8,
    pub Unknown1: u8,
    pub Link: u8,
    pub Rarity: u8,
}
