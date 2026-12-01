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
pub struct QuestCustomTodoSheet {
    sheet: Sheet,
}
impl QuestCustomTodoSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("QuestCustomTodo")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "QuestCustomTodo", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<QuestCustomTodoRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<QuestCustomTodoRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for QuestCustomTodoSheet {
    type Row = QuestCustomTodoRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Index: [
                row.columns[1].into_u16().copied()?,
                row.columns[3].into_u16().copied()?,
                row.columns[5].into_u16().copied()?,
                row.columns[7].into_u16().copied()?,
                row.columns[9].into_u16().copied()?,
                row.columns[11].into_u16().copied()?,
                row.columns[13].into_u16().copied()?,
            ],
            MaxValue: [
                row.columns[2].into_u16().copied()?,
                row.columns[4].into_u16().copied()?,
                row.columns[6].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
                row.columns[10].into_u16().copied()?,
                row.columns[12].into_u16().copied()?,
                row.columns[14].into_u16().copied()?,
            ],
            DataType: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a QuestCustomTodoSheet {
    type Item = (u32, Vec<(u16, QuestCustomTodoRow)>);
    type IntoIter = StructuredSheetIterator<'a, QuestCustomTodoSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, QuestCustomTodoSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestCustomTodoRow {
    ///"65535 if unused. Index in the CustomTodoManager."
    pub Index: [u16; 7],
    pub MaxValue: [u16; 7],
    ///"Which array to choose in the CustomTodoManager and how big the values can be. 0 = Byte, 1 = UShort"
    pub DataType: u8,
}
