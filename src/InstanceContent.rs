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
pub struct InstanceContentSheet {
    sheet: Sheet,
}
impl InstanceContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 72usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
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
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt32,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool3,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool5,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("InstanceContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "InstanceContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<InstanceContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<InstanceContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for InstanceContentSheet {
    type Row = InstanceContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            NewPlayerBonusGil: row.columns[16].into_u32().copied()?,
            NewPlayerBonusExp: row.columns[17].into_u32().copied()?,
            FinalBossExp: row.columns[20].into_u32().copied()?,
            Unknown0: row.columns[22].into_u32().copied()?,
            BossExp: [
                row.columns[26].into_u32().copied()?,
                row.columns[27].into_u32().copied()?,
                row.columns[28].into_u32().copied()?,
                row.columns[29].into_u32().copied()?,
                row.columns[30].into_u32().copied()?,
            ],
            InstanceClearExp: row.columns[46].into_u32().copied()?,
            InstanceClearGil: row.columns[47].into_u32().copied()?,
            InstanceContentRewardItem: row.columns[48].into_u32().copied()?,
            NewPlayerBonusA: row.columns[18].into_u16().copied()?,
            NewPlayerBonusB: row.columns[19].into_u16().copied()?,
            FinalBossCurrencyA: row.columns[23].into_u16().copied()?,
            FinalBossCurrencyB: row.columns[24].into_u16().copied()?,
            FinalBossCurrencyC: row.columns[25].into_u16().copied()?,
            BossCurrencyA: [
                row.columns[31].into_u16().copied()?,
                row.columns[32].into_u16().copied()?,
                row.columns[33].into_u16().copied()?,
                row.columns[34].into_u16().copied()?,
                row.columns[35].into_u16().copied()?,
            ],
            BossCurrencyB: [
                row.columns[36].into_u16().copied()?,
                row.columns[37].into_u16().copied()?,
                row.columns[38].into_u16().copied()?,
                row.columns[39].into_u16().copied()?,
                row.columns[40].into_u16().copied()?,
            ],
            BossCurrencyC: [
                row.columns[41].into_u16().copied()?,
                row.columns[42].into_u16().copied()?,
                row.columns[43].into_u16().copied()?,
                row.columns[44].into_u16().copied()?,
                row.columns[45].into_u16().copied()?,
            ],
            Unknown1: row.columns[49].into_u16().copied()?,
            Unknown8: row.columns[21].into_u8().copied()?,
            LimitedTimeBonus: row.columns[50].into_bool().copied()?,
            Cutscene: row.columns[6].into_u32().copied()?,
            LGBEventRange: row.columns[7].into_u32().copied()?,
            InstanceContentTextDataBossStart: row.columns[10].into_u32().copied()?,
            InstanceContentTextDataBossEnd: row.columns[11].into_u32().copied()?,
            BNpcBaseBoss: row.columns[12].into_u32().copied()?,
            InstanceContentTextDataObjectiveStart: row.columns[13].into_u32().copied()?,
            InstanceContentTextDataObjectiveEnd: row.columns[14].into_u32().copied()?,
            Unknown2: row.columns[51].into_u32().copied()?,
            ReqInstance: row.columns[54].into_u32().copied()?,
            InstanceContentBuff: row.columns[52].into_i32().copied()?,
            TimeLimitmin: row.columns[2].into_u16().copied()?,
            BGM: row.columns[4].into_u16().copied()?,
            WinBGM: row.columns[5].into_u16().copied()?,
            ContentFinderCondition: row.columns[8].into_u16().copied()?,
            SortKey: row.columns[15].into_u16().copied()?,
            ContentRoute: row.columns[62].into_u16().copied()?,
            ContentDirectorManagedSG: row.columns[63].into_u16().copied()?,
            ContentTodo: row.columns[64].into_u16().copied()?,
            Unknown6: row.columns[66].into_u16().copied()?,
            LookupIndex: row.columns[67].into_u16().copied()?,
            ContentEventItem: row.columns[69].into_u16().copied()?,
            ContentDirectorBattleTalk: row.columns[70].into_u16().copied()?,
            PartyCondition: row.columns[55].into_i16().copied()?,
            InstanceContentType: row.columns[0].into_u8().copied()?,
            WeekRestriction: row.columns[1].into_u8().copied()?,
            Unknown9: row.columns[56].into_u8().copied()?,
            QTE1: row.columns[57].into_u8().copied()?,
            QTE2: row.columns[58].into_u8().copied()?,
            Unknown12: row.columns[59].into_u8().copied()?,
            ContentAttributeRect: row.columns[60].into_u8().copied()?,
            Unknown13: row.columns[65].into_u8().copied()?,
            Unknown14: row.columns[3].into_bool().copied()?,
            Unknown15: row.columns[9].into_bool().copied()?,
            Unknown16: row.columns[53].into_bool().copied()?,
            Unknown17: row.columns[61].into_bool().copied()?,
            Unknown18: row.columns[68].into_bool().copied()?,
            AllowPhoenixDown: row.columns[71].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a InstanceContentSheet {
    type Item = (u32, Vec<(u16, InstanceContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, InstanceContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, InstanceContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for InstanceContentSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ContentFinderCondition.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceContentRow {
    pub NewPlayerBonusGil: u32,
    pub NewPlayerBonusExp: u32,
    pub FinalBossExp: u32,
    pub Unknown0: u32,
    pub BossExp: [u32; 5],
    pub InstanceClearExp: u32,
    pub InstanceClearGil: u32,
    pub InstanceContentRewardItem: u32,
    pub NewPlayerBonusA: u16,
    pub NewPlayerBonusB: u16,
    pub FinalBossCurrencyA: u16,
    pub FinalBossCurrencyB: u16,
    pub FinalBossCurrencyC: u16,
    pub BossCurrencyA: [u16; 5],
    pub BossCurrencyB: [u16; 5],
    pub BossCurrencyC: [u16; 5],
    pub Unknown1: u16,
    pub Unknown8: u8,
    pub LimitedTimeBonus: bool,
    pub Cutscene: u32,
    ///"Points to the game object ID of the exit range."
    pub LGBEventRange: u32,
    pub InstanceContentTextDataBossStart: u32,
    pub InstanceContentTextDataBossEnd: u32,
    pub BNpcBaseBoss: u32,
    pub InstanceContentTextDataObjectiveStart: u32,
    pub InstanceContentTextDataObjectiveEnd: u32,
    pub Unknown2: u32,
    pub ReqInstance: u32,
    pub InstanceContentBuff: i32,
    pub TimeLimitmin: u16,
    pub BGM: u16,
    pub WinBGM: u16,
    pub ContentFinderCondition: u16,
    pub SortKey: u16,
    pub ContentRoute: u16,
    pub ContentDirectorManagedSG: u16,
    pub ContentTodo: u16,
    pub Unknown6: u16,
    ///"Used for certain duties. If not 0, then the client reads from a special unlock/completed array in PlayerState."
    pub LookupIndex: u16,
    pub ContentEventItem: u16,
    pub ContentDirectorBattleTalk: u16,
    pub PartyCondition: i16,
    pub InstanceContentType: u8,
    pub WeekRestriction: u8,
    pub Unknown9: u8,
    pub QTE1: u8,
    pub QTE2: u8,
    pub Unknown12: u8,
    pub ContentAttributeRect: u8,
    pub Unknown13: u8,
    pub Unknown14: bool,
    pub Unknown15: bool,
    pub Unknown16: bool,
    pub Unknown17: bool,
    pub Unknown18: bool,
    pub AllowPhoenixDown: bool,
}
