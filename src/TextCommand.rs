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
pub struct TextCommandSheet {
    sheet: Sheet,
}
impl TextCommandSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("TextCommand")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "TextCommand", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TextCommandRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<TextCommandRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TextCommandSheet {
    type Row = TextCommandRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Description: row.columns[7].into_string().cloned()?,
            Alias: row.columns[8].into_string().cloned()?,
            ShortAlias: row.columns[9].into_string().cloned()?,
            Command: row.columns[5].into_string().cloned()?,
            ShortCommand: row.columns[6].into_string().cloned()?,
            Unknown0: row.columns[11].into_u32().copied()?,
            Param: row.columns[10].into_u16().copied()?,
            Unknown1: row.columns[0].into_u8().copied()?,
            Unknown2: row.columns[1].into_u8().copied()?,
            Unknown3: row.columns[2].into_i8().copied()?,
            Unknown4: row.columns[3].into_i8().copied()?,
            Unknown5: row.columns[4].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TextCommandSheet {
    type Item = (u32, Vec<(u16, TextCommandRow)>);
    type IntoIter = StructuredSheetIterator<'a, TextCommandSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TextCommandSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for TextCommandSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Command.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TextCommandRow {
    pub Description: SeString,
    pub Alias: SeString,
    pub ShortAlias: SeString,
    pub Command: SeString,
    pub ShortCommand: SeString,
    pub Unknown0: u32,
    pub Param: u16,
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: i8,
    pub Unknown4: i8,
    pub Unknown5: i8,
}
