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
pub struct ClassJobSheet {
    sheet: Sheet,
}
impl ClassJobSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 51usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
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
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ClassJob")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ClassJob", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ClassJobRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ClassJobRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ClassJobSheet {
    type Row = ClassJobRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Abbreviation: row.columns[1].into_string().cloned()?,
            NameFemale: row.columns[2].into_string().cloned()?,
            CanQueueForDuty: row.columns[50].into_bool().copied()?,
            NameEnglish: row.columns[30].into_string().cloned()?,
            ItemSoulCrystal: row.columns[41].into_u32().copied()?,
            UnlockQuest: row.columns[42].into_u32().copied()?,
            RelicQuest: row.columns[43].into_u32().copied()?,
            Prerequisite: row.columns[44].into_u32().copied()?,
            ReplaceAction: row.columns[23].into_i32().copied()?,
            ReplaceActionPvP: row.columns[24].into_i32().copied()?,
            Unknown9: row.columns[25].into_i32().copied()?,
            ItemStartingWeaponMainHand: row.columns[31].into_i32().copied()?,
            ItemStartingWeaponOffHand: row.columns[32].into_i32().copied()?,
            ModifierHitPoints: row.columns[9].into_u16().copied()?,
            ModifierManaPoints: row.columns[10].into_u16().copied()?,
            ModifierStrength: row.columns[11].into_u16().copied()?,
            ModifierVitality: row.columns[12].into_u16().copied()?,
            ModifierDexterity: row.columns[13].into_u16().copied()?,
            ModifierIntelligence: row.columns[14].into_u16().copied()?,
            ModifierMind: row.columns[15].into_u16().copied()?,
            ModifierPiety: row.columns[16].into_u16().copied()?,
            Unknown2: row.columns[17].into_u16().copied()?,
            Unknown3: row.columns[18].into_u16().copied()?,
            Unknown4: row.columns[19].into_u16().copied()?,
            Unknown5: row.columns[20].into_u16().copied()?,
            Unknown6: row.columns[21].into_u16().copied()?,
            Unknown7: row.columns[22].into_u16().copied()?,
            LimitBreak1: row.columns[37].into_u16().copied()?,
            LimitBreak2: row.columns[38].into_u16().copied()?,
            LimitBreak3: row.columns[39].into_u16().copied()?,
            ClassJobCategory: row.columns[3].into_u8().copied()?,
            Unknown8: row.columns[6].into_u8().copied()?,
            JobIndex: row.columns[7].into_u8().copied()?,
            PvPBaseParamValue: row.columns[26].into_u8().copied()?,
            PvPActionSortRow: row.columns[27].into_u8().copied()?,
            PvPInitialSelectActionTrait: row.columns[28].into_u8().copied()?,
            ClassJobParent: row.columns[29].into_u8().copied()?,
            Role: row.columns[33].into_u8().copied()?,
            StartingTown: row.columns[34].into_u8().copied()?,
            PrimaryStat: row.columns[36].into_u8().copied()?,
            UIPriority: row.columns[40].into_u8().copied()?,
            StartingLevel: row.columns[45].into_u8().copied()?,
            PartyBonus: row.columns[46].into_u8().copied()?,
            JobType: row.columns[47].into_u8().copied()?,
            ExpArrayIndex: row.columns[4].into_i8().copied()?,
            BattleClassIndex: row.columns[5].into_i8().copied()?,
            DohDolJobIndex: row.columns[8].into_i8().copied()?,
            MonsterNote: row.columns[35].into_i8().copied()?,
            IsLimitedJob: row.columns[48].into_bool().copied()?,
            CanWearShield: row.columns[49].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ClassJobSheet {
    type Item = (u32, Vec<(u16, ClassJobRow)>);
    type IntoIter = StructuredSheetIterator<'a, ClassJobSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ClassJobSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ClassJobSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ClassJobRow {
    pub Name: SeString,
    pub Abbreviation: SeString,
    pub NameFemale: SeString,
    pub CanQueueForDuty: bool,
    pub NameEnglish: SeString,
    pub ItemSoulCrystal: u32,
    pub UnlockQuest: u32,
    pub RelicQuest: u32,
    pub Prerequisite: u32,
    pub ReplaceAction: i32,
    pub ReplaceActionPvP: i32,
    pub Unknown9: i32,
    pub ItemStartingWeaponMainHand: i32,
    pub ItemStartingWeaponOffHand: i32,
    pub ModifierHitPoints: u16,
    pub ModifierManaPoints: u16,
    pub ModifierStrength: u16,
    pub ModifierVitality: u16,
    pub ModifierDexterity: u16,
    pub ModifierIntelligence: u16,
    pub ModifierMind: u16,
    pub ModifierPiety: u16,
    pub Unknown2: u16,
    pub Unknown3: u16,
    pub Unknown4: u16,
    pub Unknown5: u16,
    pub Unknown6: u16,
    pub Unknown7: u16,
    pub LimitBreak1: u16,
    pub LimitBreak2: u16,
    pub LimitBreak3: u16,
    pub ClassJobCategory: u8,
    pub Unknown8: u8,
    pub JobIndex: u8,
    pub PvPBaseParamValue: u8,
    pub PvPActionSortRow: u8,
    pub PvPInitialSelectActionTrait: u8,
    pub ClassJobParent: u8,
    pub Role: u8,
    pub StartingTown: u8,
    pub PrimaryStat: u8,
    pub UIPriority: u8,
    pub StartingLevel: u8,
    pub PartyBonus: u8,
    ///"1 = Tank\n /// 2 = Pure Healer\n /// 3 = Melee\n /// 4 = Physical Ranged\n /// 5 = Magical Ranged\n /// 6 = Barrier Healer\n /// "
    pub JobType: u8,
    pub ExpArrayIndex: i8,
    pub BattleClassIndex: i8,
    pub DohDolJobIndex: i8,
    pub MonsterNote: i8,
    pub IsLimitedJob: bool,
    pub CanWearShield: bool,
}
