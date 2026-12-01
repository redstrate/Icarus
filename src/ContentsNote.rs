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
pub struct ContentsNoteSheet {
    sheet: Sheet,
}
impl ContentsNoteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ContentsNote")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ContentsNote", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ContentsNoteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ContentsNoteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ContentsNoteSheet {
    type Row = ContentsNoteRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[11].into_string().cloned()?,
            Description: row.columns[12].into_string().cloned()?,
            ReqUnlock: row.columns[10].into_u32().copied()?,
            Icon: row.columns[1].into_i32().copied()?,
            RequiredAmount: row.columns[3].into_i32().copied()?,
            ExpMultiplier: row.columns[5].into_i32().copied()?,
            GilRward: row.columns[7].into_i32().copied()?,
            ExpCap: row.columns[13].into_i32().copied()?,
            LevelUnlock: row.columns[8].into_u16().copied()?,
            HowTo: row.columns[9].into_u16().copied()?,
            ContentType: row.columns[0].into_u8().copied()?,
            MenuOrder: row.columns[2].into_u8().copied()?,
            Reward0: row.columns[4].into_u8().copied()?,
            Reward1: row.columns[6].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ContentsNoteSheet {
    type Item = (u32, Vec<(u16, ContentsNoteRow)>);
    type IntoIter = StructuredSheetIterator<'a, ContentsNoteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ContentsNoteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ContentsNoteRow {
    pub Name: SeString,
    pub Description: SeString,
    pub ReqUnlock: u32,
    pub Icon: i32,
    pub RequiredAmount: i32,
    pub ExpMultiplier: i32,
    pub GilRward: i32,
    pub ExpCap: i32,
    pub LevelUnlock: u16,
    pub HowTo: u16,
    pub ContentType: u8,
    pub MenuOrder: u8,
    pub Reward0: u8,
    pub Reward1: u8,
}
