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
pub struct ContentRouletteSheet {
    sheet: Sheet,
}
impl ContentRouletteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 49usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool3,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ContentRoulette")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ContentRoulette", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ContentRouletteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ContentRouletteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ContentRouletteSheet {
    type Row = ContentRouletteRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Category: row.columns[1].into_string().cloned()?,
            Unknown0: row.columns[2].into_string().cloned()?,
            Description: row.columns[3].into_string().cloned()?,
            DutyType: row.columns[4].into_string().cloned()?,
            Unknown1: row.columns[6].into_u32().copied()?,
            Image: row.columns[16].into_u32().copied()?,
            RewardPvPExp: row.columns[21].into_u32().copied()?,
            RewardSeriesExp: row.columns[23].into_u32().copied()?,
            Region: row.columns[47].into_i32().copied()?,
            ItemLevelRequired: row.columns[13].into_u16().copied()?,
            ItemLevelSync: row.columns[15].into_u16().copied()?,
            RewardTomeA: row.columns[18].into_u16().copied()?,
            RewardTomeB: row.columns[19].into_u16().copied()?,
            RewardTomeC: row.columns[20].into_u16().copied()?,
            RewardWolfMarks: row.columns[22].into_u16().copied()?,
            InstanceContent: row.columns[41].into_u16().copied()?,
            RequiredExVersion: row.columns[5].into_u8().copied()?,
            OpenRule: row.columns[9].into_u8().copied()?,
            RequiredLevel: row.columns[11].into_u8().copied()?,
            SyncedFromLevel: row.columns[12].into_u8().copied()?,
            ContentRouletteRoleBonus: row.columns[17].into_u8().copied()?,
            SortKey: row.columns[24].into_u8().copied()?,
            ClassJobCategory: row.columns[25].into_u8().copied()?,
            ContentMemberType: row.columns[26].into_u8().copied()?,
            Unknown9: row.columns[27].into_u8().copied()?,
            QueueMaxPlayers: row.columns[28].into_u8().copied()?,
            ContentType: row.columns[31].into_u8().copied()?,
            UICategory: row.columns[32].into_u8().copied()?,
            TimeLimit: row.columns[33].into_u8().copied()?,
            TimeLimitMax: row.columns[34].into_u8().copied()?,
            LootModeType: row.columns[40].into_u8().copied()?,
            Unknown15: row.columns[43].into_u8().copied()?,
            PenaltyTimestampArrayIndex: row.columns[48].into_u8().copied()?,
            CompletionArrayIndex: row.columns[29].into_i8().copied()?,
            IsGoldSaucer: row.columns[7].into_bool().copied()?,
            IsInDutyFinder: row.columns[8].into_bool().copied()?,
            IsPvP: row.columns[10].into_bool().copied()?,
            AppliesHighestAverageDutyItemLevel: row.columns[14].into_bool().copied()?,
            Unknown18: row.columns[30].into_bool().copied()?,
            AllowConsumableItems: row.columns[35].into_bool().copied()?,
            AllowPhoenixDown: row.columns[36].into_bool().copied()?,
            AllowReplacement: row.columns[37].into_bool().copied()?,
            RatedMatch: row.columns[38].into_bool().copied()?,
            Rated: row.columns[39].into_bool().copied()?,
            Unknown22: row.columns[42].into_bool().copied()?,
            Unknown23: row.columns[44].into_bool().copied()?,
            Unknown24: row.columns[45].into_bool().copied()?,
            IsRegistrationAllowedFromAnyDataCenter: row.columns[46].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ContentRouletteSheet {
    type Item = (u32, Vec<(u16, ContentRouletteRow)>);
    type IntoIter = StructuredSheetIterator<'a, ContentRouletteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ContentRouletteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ContentRouletteSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ContentRouletteRow {
    pub Name: SeString,
    pub Category: SeString,
    pub Unknown0: SeString,
    pub Description: SeString,
    pub DutyType: SeString,
    ///"This would show Addon#102618, but the row is empty."
    pub Unknown1: u32,
    pub Image: u32,
    pub RewardPvPExp: u32,
    pub RewardSeriesExp: u32,
    pub Region: i32,
    pub ItemLevelRequired: u16,
    pub ItemLevelSync: u16,
    pub RewardTomeA: u16,
    pub RewardTomeB: u16,
    pub RewardTomeC: u16,
    pub RewardWolfMarks: u16,
    pub InstanceContent: u16,
    pub RequiredExVersion: u8,
    pub OpenRule: u8,
    pub RequiredLevel: u8,
    pub SyncedFromLevel: u8,
    pub ContentRouletteRoleBonus: u8,
    pub SortKey: u8,
    pub ClassJobCategory: u8,
    pub ContentMemberType: u8,
    pub Unknown9: u8,
    pub QueueMaxPlayers: u8,
    pub ContentType: u8,
    pub UICategory: u8,
    ///"In minutes."
    pub TimeLimit: u8,
    ///"In minutes. If 0, only TimeLimit is displayed."
    pub TimeLimitMax: u8,
    pub LootModeType: u8,
    pub Unknown15: u8,
    ///"Index in PlayerState.PenaltyTimestamps"
    pub PenaltyTimestampArrayIndex: u8,
    ///"Index in PlayerState.ContentRouletteCompletion"
    pub CompletionArrayIndex: i8,
    pub IsGoldSaucer: bool,
    pub IsInDutyFinder: bool,
    pub IsPvP: bool,
    ///"Displays Addon#2828."
    pub AppliesHighestAverageDutyItemLevel: bool,
    pub Unknown18: bool,
    pub AllowConsumableItems: bool,
    pub AllowPhoenixDown: bool,
    pub AllowReplacement: bool,
    pub RatedMatch: bool,
    pub Rated: bool,
    ///"This would show Addon#10833, but the row does not exist."
    pub Unknown22: bool,
    pub Unknown23: bool,
    pub Unknown24: bool,
    pub IsRegistrationAllowedFromAnyDataCenter: bool,
}
