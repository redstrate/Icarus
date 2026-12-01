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
pub struct QuestRedoChapterUISheet {
    sheet: Sheet,
}
impl QuestRedoChapterUISheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("QuestRedoChapterUI")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "QuestRedoChapterUI", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<QuestRedoChapterUIRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<QuestRedoChapterUIRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for QuestRedoChapterUISheet {
    type Row = QuestRedoChapterUIRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ChapterName: row.columns[8].into_string().cloned()?,
            ChapterPart: row.columns[9].into_string().cloned()?,
            Transient: row.columns[10].into_string().cloned()?,
            Quest: row.columns[0].into_u32().copied()?,
            Unknown0: row.columns[1].into_u32().copied()?,
            QuestRedoUISmall: row.columns[5].into_u32().copied()?,
            QuestRedoUILarge: row.columns[6].into_u32().copied()?,
            QuestRedoUIWide: row.columns[7].into_u32().copied()?,
            UITab: row.columns[2].into_u8().copied()?,
            Category: row.columns[3].into_u8().copied()?,
            Unknown1: row.columns[4].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a QuestRedoChapterUISheet {
    type Item = (u32, Vec<(u16, QuestRedoChapterUIRow)>);
    type IntoIter = StructuredSheetIterator<'a, QuestRedoChapterUISheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, QuestRedoChapterUISheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for QuestRedoChapterUISheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Quest.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestRedoChapterUIRow {
    pub ChapterName: SeString,
    pub ChapterPart: SeString,
    pub Transient: SeString,
    pub Quest: u32,
    pub Unknown0: u32,
    pub QuestRedoUISmall: u32,
    pub QuestRedoUILarge: u32,
    pub QuestRedoUIWide: u32,
    pub UITab: u8,
    pub Category: u8,
    pub Unknown1: u8,
}
