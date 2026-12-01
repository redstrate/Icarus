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
pub struct RelicSheet {
    sheet: Sheet,
}
impl RelicSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Relic")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Relic", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RelicRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RelicRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RelicSheet {
    type Row = RelicRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ItemAtma: row.columns[0].into_u32().copied()?,
            ItemAnimus: row.columns[1].into_u32().copied()?,
            Icon: row.columns[2].into_i32().copied()?,
            Materia0: row.columns[3].into_u16().copied()?,
            Materia1: row.columns[7].into_u16().copied()?,
            Materia2: row.columns[11].into_u16().copied()?,
            Materia3: row.columns[14].into_u16().copied()?,
            NoteMain0: row.columns[4].into_u8().copied()?,
            NoteSub0: row.columns[5].into_u8().copied()?,
            NoteSelection10: row.columns[6].into_u8().copied()?,
            NoteMain1: row.columns[8].into_u8().copied()?,
            NoteSub1: row.columns[9].into_u8().copied()?,
            NoteSelection1: row.columns[10].into_u8().copied()?,
            NoteMain2: row.columns[12].into_u8().copied()?,
            NoteSub2: row.columns[13].into_u8().copied()?,
            NoteSelection3: row.columns[15].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RelicSheet {
    type Item = (u32, Vec<(u16, RelicRow)>);
    type IntoIter = StructuredSheetIterator<'a, RelicSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RelicSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for RelicSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ItemAnimus.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RelicRow {
    pub ItemAtma: u32,
    pub ItemAnimus: u32,
    pub Icon: i32,
    pub Materia0: u16,
    pub Materia1: u16,
    pub Materia2: u16,
    pub Materia3: u16,
    pub NoteMain0: u8,
    pub NoteSub0: u8,
    pub NoteSelection10: u8,
    pub NoteMain1: u8,
    pub NoteSub1: u8,
    pub NoteSelection1: u8,
    pub NoteMain2: u8,
    pub NoteSub2: u8,
    pub NoteSelection3: u8,
}
