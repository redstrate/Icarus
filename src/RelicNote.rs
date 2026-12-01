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
pub struct RelicNoteSheet {
    sheet: Sheet,
}
impl RelicNoteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 34usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("RelicNote")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "RelicNote", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RelicNoteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RelicNoteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RelicNoteSheet {
    type Row = RelicNoteRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            EventItem: row.columns[0].into_u32().copied()?,
            MonsterNoteTargetCommon: [
                row.columns[1].into_u16().copied()?,
                row.columns[3].into_u16().copied()?,
                row.columns[5].into_u16().copied()?,
                row.columns[7].into_u16().copied()?,
                row.columns[9].into_u16().copied()?,
                row.columns[11].into_u16().copied()?,
                row.columns[13].into_u16().copied()?,
                row.columns[15].into_u16().copied()?,
                row.columns[17].into_u16().copied()?,
                row.columns[19].into_u16().copied()?,
            ],
            MonsterNoteTargetNM: [
                row.columns[21].into_u16().copied()?,
                row.columns[22].into_u16().copied()?,
                row.columns[23].into_u16().copied()?,
            ],
            Unknown0: row.columns[24].into_u16().copied()?,
            Fate: [
                row.columns[25].into_u16().copied()?,
                row.columns[27].into_u16().copied()?,
                row.columns[29].into_u16().copied()?,
            ],
            PlaceNameFate: [
                row.columns[26].into_u16().copied()?,
                row.columns[28].into_u16().copied()?,
                row.columns[30].into_u16().copied()?,
            ],
            Leve: [
                row.columns[31].into_u16().copied()?,
                row.columns[32].into_u16().copied()?,
                row.columns[33].into_u16().copied()?,
            ],
            MonsterCount: [
                row.columns[2].into_u8().copied()?,
                row.columns[4].into_u8().copied()?,
                row.columns[6].into_u8().copied()?,
                row.columns[8].into_u8().copied()?,
                row.columns[10].into_u8().copied()?,
                row.columns[12].into_u8().copied()?,
                row.columns[14].into_u8().copied()?,
                row.columns[16].into_u8().copied()?,
                row.columns[18].into_u8().copied()?,
                row.columns[20].into_u8().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a RelicNoteSheet {
    type Item = (u32, Vec<(u16, RelicNoteRow)>);
    type IntoIter = StructuredSheetIterator<'a, RelicNoteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RelicNoteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for RelicNoteSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.EventItem.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RelicNoteRow {
    pub EventItem: u32,
    pub MonsterNoteTargetCommon: [u16; 10],
    pub MonsterNoteTargetNM: [u16; 3],
    pub Unknown0: u16,
    pub Fate: [u16; 3],
    pub PlaceNameFate: [u16; 3],
    pub Leve: [u16; 3],
    pub MonsterCount: [u8; 10],
}
