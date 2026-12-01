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
pub struct CharaCardHeaderSheet {
    sheet: Sheet,
}
impl CharaCardHeaderSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 13usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CharaCardHeader")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CharaCardHeader", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CharaCardHeaderRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CharaCardHeaderRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CharaCardHeaderSheet {
    type Row = CharaCardHeaderRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[12].into_string().cloned()?,
            TopImage: row.columns[0].into_i32().copied()?,
            BottomImage: row.columns[1].into_i32().copied()?,
            UnlockCondition: row.columns[6].into_u16().copied()?,
            Unknown_70_1: row.columns[7].into_u16().copied()?,
            Unknown_70_2: row.columns[8].into_u16().copied()?,
            Unknown4: row.columns[9].into_u16().copied()?,
            Unknown5: row.columns[11].into_u16().copied()?,
            FontColor: row.columns[2].into_u8().copied()?,
            Unknown2: row.columns[3].into_u8().copied()?,
            Unknown1: row.columns[4].into_u8().copied()?,
            Unknown0: row.columns[5].into_u8().copied()?,
            Category: row.columns[10].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CharaCardHeaderSheet {
    type Item = (u32, Vec<(u16, CharaCardHeaderRow)>);
    type IntoIter = StructuredSheetIterator<'a, CharaCardHeaderSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CharaCardHeaderSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CharaCardHeaderSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CharaCardHeaderRow {
    pub Name: SeString,
    pub TopImage: i32,
    pub BottomImage: i32,
    pub UnlockCondition: u16,
    pub Unknown_70_1: u16,
    pub Unknown_70_2: u16,
    pub Unknown4: u16,
    pub Unknown5: u16,
    pub FontColor: u8,
    pub Unknown2: u8,
    pub Unknown1: u8,
    pub Unknown0: u8,
    pub Category: u8,
}
