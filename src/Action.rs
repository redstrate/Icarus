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
pub struct ActionSheet {
    sheet: Sheet,
}
impl ActionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 71usize] = [
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Action")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Action", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ActionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ActionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ActionSheet {
    type Row = ActionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            UnlockLink: row.columns[49].into_u32().copied()?,
            Icon: row.columns[2].into_u16().copied()?,
            VFX: row.columns[6].into_u16().copied()?,
            ActionTimelineHit: row.columns[8].into_u16().copied()?,
            PrimaryCostValue: row.columns[33].into_u16().copied()?,
            SecondaryCostValue: row.columns[35].into_u16().copied()?,
            ActionCombo: row.columns[36].into_u16().copied()?,
            Cast100ms: row.columns[38].into_u16().copied()?,
            Recast100ms: row.columns[40].into_u16().copied()?,
            ActionProcStatus: row.columns[46].into_u16().copied()?,
            StatusGainSelf: row.columns[48].into_u16().copied()?,
            Omen: row.columns[54].into_u16().copied()?,
            OmenAlt: row.columns[55].into_u16().copied()?,
            AnimationEnd: row.columns[7].into_i16().copied()?,
            ActionCategory: row.columns[3].into_u8().copied()?,
            Unknown1: row.columns[4].into_u8().copied()?,
            AnimationStart: row.columns[5].into_u8().copied()?,
            Unknown2: row.columns[9].into_u8().copied()?,
            BehaviourType: row.columns[11].into_u8().copied()?,
            ClassJobLevel: row.columns[12].into_u8().copied()?,
            CastType: row.columns[28].into_u8().copied()?,
            EffectRange: row.columns[29].into_u8().copied()?,
            XAxisModifier: row.columns[30].into_u8().copied()?,
            PrimaryCostType: row.columns[32].into_u8().copied()?,
            SecondaryCostType: row.columns[34].into_u8().copied()?,
            ExtraCastTime100ms: row.columns[39].into_u8().copied()?,
            CooldownGroup: row.columns[41].into_u8().copied()?,
            AdditionalCooldownGroup: row.columns[42].into_u8().copied()?,
            MaxCharges: row.columns[43].into_u8().copied()?,
            Aspect: row.columns[45].into_u8().copied()?,
            Unknown4: row.columns[47].into_u8().copied()?,
            ClassJobCategory: row.columns[50].into_u8().copied()?,
            AutoAttackBehaviour: row.columns[51].into_u8().copied()?,
            EquivalenceGroup: row.columns[65].into_u8().copied()?,
            Unknown_70: row.columns[70].into_u8().copied()?,
            ClassJob: row.columns[10].into_i8().copied()?,
            Range: row.columns[15].into_i8().copied()?,
            DeadTargetBehaviour: row.columns[25].into_i8().copied()?,
            AttackType: row.columns[44].into_i8().copied()?,
            Unknown8: row.columns[1].into_bool().copied()?,
            IsRoleAction: row.columns[13].into_bool().copied()?,
            Unknown28: row.columns[14].into_bool().copied()?,
            CanTargetSelf: row.columns[16].into_bool().copied()?,
            CanTargetParty: row.columns[17].into_bool().copied()?,
            CanTargetAlliance: row.columns[18].into_bool().copied()?,
            CanTargetHostile: row.columns[19].into_bool().copied()?,
            CanTargetAlly: row.columns[20].into_bool().copied()?,
            Unknown10: row.columns[21].into_bool().copied()?,
            TargetArea: row.columns[22].into_bool().copied()?,
            CanTargetOwnPet: row.columns[23].into_bool().copied()?,
            CanTargetPartyPet: row.columns[24].into_bool().copied()?,
            RequiresLineOfSight: row.columns[26].into_bool().copied()?,
            NeedToFaceTarget: row.columns[27].into_bool().copied()?,
            Unknown14: row.columns[31].into_bool().copied()?,
            PreservesCombo: row.columns[37].into_bool().copied()?,
            Unknown15: row.columns[52].into_bool().copied()?,
            AffectsPosition: row.columns[53].into_bool().copied()?,
            IsPvP: row.columns[56].into_bool().copied()?,
            Unknown16: row.columns[57].into_bool().copied()?,
            LogCastMessage: row.columns[58].into_bool().copied()?,
            Unknown18: row.columns[59].into_bool().copied()?,
            LogMissMessage: row.columns[60].into_bool().copied()?,
            LogActionMessage: row.columns[61].into_bool().copied()?,
            Unknown21: row.columns[62].into_bool().copied()?,
            Unknown22: row.columns[63].into_bool().copied()?,
            Unknown23: row.columns[64].into_bool().copied()?,
            CanUseWhileMounted: row.columns[66].into_bool().copied()?,
            Unknown25: row.columns[67].into_bool().copied()?,
            IsPlayerAction: row.columns[68].into_bool().copied()?,
            Unknown27: row.columns[69].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ActionSheet {
    type Item = (u32, Vec<(u16, ActionRow)>);
    type IntoIter = StructuredSheetIterator<'a, ActionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ActionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ActionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ActionRow {
    pub Name: SeString,
    pub UnlockLink: u32,
    pub Icon: u16,
    pub VFX: u16,
    pub ActionTimelineHit: u16,
    pub PrimaryCostValue: u16,
    pub SecondaryCostValue: u16,
    pub ActionCombo: u16,
    pub Cast100ms: u16,
    pub Recast100ms: u16,
    pub ActionProcStatus: u16,
    pub StatusGainSelf: u16,
    pub Omen: u16,
    pub OmenAlt: u16,
    pub AnimationEnd: i16,
    pub ActionCategory: u8,
    pub Unknown1: u8,
    pub AnimationStart: u8,
    pub Unknown2: u8,
    pub BehaviourType: u8,
    pub ClassJobLevel: u8,
    pub CastType: u8,
    pub EffectRange: u8,
    pub XAxisModifier: u8,
    pub PrimaryCostType: u8,
    pub SecondaryCostType: u8,
    pub ExtraCastTime100ms: u8,
    pub CooldownGroup: u8,
    pub AdditionalCooldownGroup: u8,
    pub MaxCharges: u8,
    pub Aspect: u8,
    pub Unknown4: u8,
    pub ClassJobCategory: u8,
    ///"0 = no effect on auto attacks, 1 = typical cast (unsheathe weapon, but don't touch autos), 2 = typical weaponskill (unsheathe, start autos if action target is primary target), 3 = sleep-like effect (unsheathe, stop autos), 4 = typical point-blank aoe (unsheathe, start autos if primary target is within action range), 5 = ??? (doesn't touch weapon state), 6 = typical channeled action (unsheathe, stop autos, do not auto-face target), 7 = force sheathe and stop autos, 8 = ??? (unused)"
    pub AutoAttackBehaviour: u8,
    ///"set for eg crafting actions, when different jobs have different rows, but they need to be considered interchangeable"
    pub EquivalenceGroup: u8,
    pub Unknown_70: u8,
    pub ClassJob: i8,
    pub Range: i8,
    ///"0 = can not target dead, 1 = can only target dead players (+ some other conditions), 2 = ???"
    pub DeadTargetBehaviour: i8,
    pub AttackType: i8,
    pub Unknown8: bool,
    pub IsRoleAction: bool,
    pub Unknown28: bool,
    pub CanTargetSelf: bool,
    pub CanTargetParty: bool,
    pub CanTargetAlliance: bool,
    pub CanTargetHostile: bool,
    pub CanTargetAlly: bool,
    pub Unknown10: bool,
    pub TargetArea: bool,
    pub CanTargetOwnPet: bool,
    pub CanTargetPartyPet: bool,
    pub RequiresLineOfSight: bool,
    pub NeedToFaceTarget: bool,
    pub Unknown14: bool,
    pub PreservesCombo: bool,
    pub Unknown15: bool,
    pub AffectsPosition: bool,
    pub IsPvP: bool,
    pub Unknown16: bool,
    pub LogCastMessage: bool,
    pub Unknown18: bool,
    pub LogMissMessage: bool,
    pub LogActionMessage: bool,
    pub Unknown21: bool,
    pub Unknown22: bool,
    pub Unknown23: bool,
    pub CanUseWhileMounted: bool,
    pub Unknown25: bool,
    pub IsPlayerAction: bool,
    pub Unknown27: bool,
}
