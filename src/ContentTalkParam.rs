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
pub struct ContentTalkParamSheet {
    sheet: Sheet,
}
impl ContentTalkParamSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 6usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ContentTalkParam")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ContentTalkParam", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ContentTalkParamRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ContentTalkParamRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ContentTalkParamSheet {
    type Row = ContentTalkParamRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            TestAction: row.columns[2].into_u32().copied()?,
            Unknown0: row.columns[1].into_u8().copied()?,
            Unknown1: row.columns[5].into_u8().copied()?,
            Unknown2: row.columns[3].into_i8().copied()?,
            Unknown3: row.columns[4].into_i8().copied()?,
            Param: row.columns[0].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ContentTalkParamSheet {
    type Item = (u32, Vec<(u16, ContentTalkParamRow)>);
    type IntoIter = StructuredSheetIterator<'a, ContentTalkParamSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ContentTalkParamSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ContentTalkParamRow {
    pub TestAction: u32,
    pub Unknown0: u8,
    pub Unknown1: u8,
    pub Unknown2: i8,
    pub Unknown3: i8,
    pub Param: bool,
}
