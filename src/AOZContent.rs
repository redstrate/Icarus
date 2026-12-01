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
pub struct AOZContentSheet {
    sheet: Sheet,
}
impl AOZContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 19usize] = [
        ColumnDataType::UInt16,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AOZContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AOZContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AOZContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AOZContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AOZContentSheet {
    type Row = AOZContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            GilReward: row.columns[16].into_u16().copied()?,
            AlliedSealsReward: row.columns[17].into_u16().copied()?,
            TomestonesReward: row.columns[18].into_u16().copied()?,
            ContentEntry: row.columns[14].into_u32().copied()?,
            StandardFinishTime: row.columns[0].into_u16().copied()?,
            IdealFinishTime: row.columns[1].into_u16().copied()?,
            Act1: row.columns[3].into_u16().copied()?,
            Act2: row.columns[7].into_u16().copied()?,
            Act3: row.columns[11].into_u16().copied()?,
            Unknown0: row.columns[5].into_u16().copied()?,
            Unknown1: row.columns[9].into_u16().copied()?,
            Unknown2: row.columns[13].into_u16().copied()?,
            Act1FightType: row.columns[2].into_u8().copied()?,
            Act2FightType: row.columns[6].into_u8().copied()?,
            Act3FightType: row.columns[10].into_u8().copied()?,
            ArenaType1: row.columns[4].into_u8().copied()?,
            ArenaType2: row.columns[8].into_u8().copied()?,
            ArenaType3: row.columns[12].into_u8().copied()?,
            Order: row.columns[15].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AOZContentSheet {
    type Item = (u32, Vec<(u16, AOZContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, AOZContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AOZContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AOZContentRow {
    pub GilReward: u16,
    pub AlliedSealsReward: u16,
    pub TomestonesReward: u16,
    pub ContentEntry: u32,
    pub StandardFinishTime: u16,
    pub IdealFinishTime: u16,
    pub Act1: u16,
    pub Act2: u16,
    pub Act3: u16,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub Act1FightType: u8,
    pub Act2FightType: u8,
    pub Act3FightType: u8,
    pub ArenaType1: u8,
    pub ArenaType2: u8,
    pub ArenaType3: u8,
    pub Order: u8,
}
