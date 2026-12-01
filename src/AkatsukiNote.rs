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
pub struct AkatsukiNoteSheet {
    sheet: Sheet,
}
impl AkatsukiNoteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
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
        let exh = resolver.read_excel_sheet_header("AkatsukiNote")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AkatsukiNote", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AkatsukiNoteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AkatsukiNoteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AkatsukiNoteSheet {
    type Row = AkatsukiNoteRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_i32().copied()?,
            Unknown1: row.columns[1].into_i32().copied()?,
            ListName: row.columns[2].into_i32().copied()?,
            UnlockOnQuest: row.columns[3].into_i32().copied()?,
            Unknown4: row.columns[4].into_i32().copied()?,
            Title: row.columns[5].into_i32().copied()?,
            Icon: row.columns[6].into_i32().copied()?,
            Subtitle: row.columns[7].into_i32().copied()?,
            Text: row.columns[8].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AkatsukiNoteSheet {
    type Item = (u32, Vec<(u16, AkatsukiNoteRow)>);
    type IntoIter = StructuredSheetIterator<'a, AkatsukiNoteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AkatsukiNoteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AkatsukiNoteSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ListName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AkatsukiNoteRow {
    pub Unknown0: i32,
    pub Unknown1: i32,
    pub ListName: i32,
    pub UnlockOnQuest: i32,
    pub Unknown4: i32,
    pub Title: i32,
    pub Icon: i32,
    pub Subtitle: i32,
    pub Text: i32,
}
