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
pub struct DeepDungeonLayerSheet {
    sheet: Sheet,
}
impl DeepDungeonLayerSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DeepDungeonLayer")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DeepDungeonLayer", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DeepDungeonLayerRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DeepDungeonLayerRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DeepDungeonLayerSheet {
    type Row = DeepDungeonLayerRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            RoomA: row.columns[2].into_u16().copied()?,
            RoomB: row.columns[3].into_u16().copied()?,
            RoomC: row.columns[4].into_u16().copied()?,
            DeepDungeon: row.columns[0].into_u8().copied()?,
            FloorSet: row.columns[1].into_u8().copied()?,
            WepMinLv: row.columns[5].into_u8().copied()?,
            ArmourMinLv: row.columns[6].into_u8().copied()?,
            Unknown0: row.columns[7].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DeepDungeonLayerSheet {
    type Item = (u32, Vec<(u16, DeepDungeonLayerRow)>);
    type IntoIter = StructuredSheetIterator<'a, DeepDungeonLayerSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DeepDungeonLayerSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DeepDungeonLayerRow {
    pub RoomA: u16,
    pub RoomB: u16,
    pub RoomC: u16,
    pub DeepDungeon: u8,
    pub FloorSet: u8,
    pub WepMinLv: u8,
    pub ArmourMinLv: u8,
    pub Unknown0: bool,
}
