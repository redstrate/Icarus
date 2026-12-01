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
pub struct CSBonusContentIdentifierSheet {
    sheet: Sheet,
}
impl CSBonusContentIdentifierSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CSBonusContentIdentifier")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "CSBonusContentIdentifier", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CSBonusContentIdentifierRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<CSBonusContentIdentifierRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CSBonusContentIdentifierSheet {
    type Row = CSBonusContentIdentifierRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Content: row.columns[1].into_u32().copied()?,
            UnlockQuest0: row.columns[3].into_u32().copied()?,
            UnlockQuest1: row.columns[4].into_u32().copied()?,
            UnlockQuest2: row.columns[5].into_u32().copied()?,
            Unknown6: row.columns[6].into_u32().copied()?,
            Map: row.columns[7].into_u32().copied()?,
            Icon: row.columns[8].into_i32().copied()?,
            ContentLinkType: row.columns[0].into_u8().copied()?,
            Unknown2: row.columns[2].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CSBonusContentIdentifierSheet {
    type Item = (u32, Vec<(u16, CSBonusContentIdentifierRow)>);
    type IntoIter = StructuredSheetIterator<'a, CSBonusContentIdentifierSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CSBonusContentIdentifierSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CSBonusContentIdentifierSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Content.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CSBonusContentIdentifierRow {
    pub Content: u32,
    pub UnlockQuest0: u32,
    pub UnlockQuest1: u32,
    pub UnlockQuest2: u32,
    pub Unknown6: u32,
    pub Map: u32,
    pub Icon: i32,
    pub ContentLinkType: u8,
    pub Unknown2: bool,
}
