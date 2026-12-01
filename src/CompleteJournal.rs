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
pub struct CompleteJournalSheet {
    sheet: Sheet,
}
impl CompleteJournalSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 30usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CompleteJournal")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CompleteJournal", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CompleteJournalRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CompleteJournalRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CompleteJournalSheet {
    type Row = CompleteJournalRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[5].into_string().cloned()?,
            Unknown0: row.columns[0].into_u32().copied()?,
            Unknown1: row.columns[4].into_u32().copied()?,
            Icon: row.columns[3].into_i32().copied()?,
            Cutscene: [
                row.columns[6].into_i32().copied()?,
                row.columns[7].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
                row.columns[11].into_i32().copied()?,
                row.columns[12].into_i32().copied()?,
                row.columns[13].into_i32().copied()?,
                row.columns[14].into_i32().copied()?,
                row.columns[15].into_i32().copied()?,
                row.columns[16].into_i32().copied()?,
                row.columns[17].into_i32().copied()?,
                row.columns[18].into_i32().copied()?,
                row.columns[19].into_i32().copied()?,
                row.columns[20].into_i32().copied()?,
                row.columns[21].into_i32().copied()?,
                row.columns[22].into_i32().copied()?,
                row.columns[23].into_i32().copied()?,
                row.columns[24].into_i32().copied()?,
                row.columns[25].into_i32().copied()?,
                row.columns[26].into_i32().copied()?,
                row.columns[27].into_i32().copied()?,
                row.columns[28].into_i32().copied()?,
                row.columns[29].into_i32().copied()?,
            ],
            RequiredLevel: row.columns[1].into_u16().copied()?,
            Unknown2: row.columns[2].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CompleteJournalSheet {
    type Item = (u32, Vec<(u16, CompleteJournalRow)>);
    type IntoIter = StructuredSheetIterator<'a, CompleteJournalSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CompleteJournalSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CompleteJournalSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CompleteJournalRow {
    pub Name: SeString,
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Icon: i32,
    pub Cutscene: [i32; 24],
    pub RequiredLevel: u16,
    pub Unknown2: u8,
}
