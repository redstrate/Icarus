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
pub struct WKSMissionUnitSheet {
    sheet: Sheet,
}
impl WKSMissionUnitSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 24usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
        let exh = resolver.read_excel_sheet_header("WKSMissionUnit")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WKSMissionUnit", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSMissionUnitRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WKSMissionUnitRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSMissionUnitSheet {
    type Row = WKSMissionUnitRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            SilverStarRequirement: row.columns[11].into_u32().copied()?,
            GoldStarRequirement: row.columns[12].into_u32().copied()?,
            WKSMissionText: row.columns[1].into_u16().copied()?,
            ClassJobCategory: [
                row.columns[2].into_u16().copied()?,
                row.columns[3].into_u16().copied()?,
            ],
            Unknown1: row.columns[7].into_u16().copied()?,
            MissionTime: row.columns[9].into_u16().copied()?,
            MissionReward: row.columns[10].into_u16().copied()?,
            MissionToDo: [
                row.columns[13].into_u16().copied()?,
                row.columns[14].into_u16().copied()?,
                row.columns[15].into_u16().copied()?,
            ],
            LockedBehind: row.columns[18].into_u16().copied()?,
            WKSMissionSupplyItem: row.columns[19].into_u16().copied()?,
            WKSMissionRecipe: row.columns[21].into_u16().copied()?,
            PlaceName: row.columns[22].into_u16().copied()?,
            SortKey: row.columns[23].into_u16().copied()?,
            WKSFunction: row.columns[4].into_u8().copied()?,
            LevelGroup: row.columns[8].into_u8().copied()?,
            MissionLotteryCond: row.columns[16].into_u8().copied()?,
            WKSMissionLotterySpecialCond: row.columns[17].into_u8().copied()?,
            IsSynced: row.columns[20].into_u8().copied()?,
            IsSpecialQuest: row.columns[5].into_bool().copied()?,
            Unknown2: row.columns[6].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSMissionUnitSheet {
    type Item = (u32, Vec<(u16, WKSMissionUnitRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSMissionUnitSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSMissionUnitSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSMissionUnitRow {
    pub Name: SeString,
    pub SilverStarRequirement: u32,
    pub GoldStarRequirement: u32,
    pub WKSMissionText: u16,
    pub ClassJobCategory: [u16; 2],
    pub Unknown1: u16,
    pub MissionTime: u16,
    pub MissionReward: u16,
    pub MissionToDo: [u16; 3],
    pub LockedBehind: u16,
    pub WKSMissionSupplyItem: u16,
    pub WKSMissionRecipe: u16,
    pub PlaceName: u16,
    pub SortKey: u16,
    pub WKSFunction: u8,
    pub LevelGroup: u8,
    pub MissionLotteryCond: u8,
    pub WKSMissionLotterySpecialCond: u8,
    pub IsSynced: u8,
    pub IsSpecialQuest: bool,
    pub Unknown2: bool,
}
