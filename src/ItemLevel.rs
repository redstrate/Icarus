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
pub struct ItemLevelSheet {
    sheet: Sheet,
}
impl ItemLevelSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 74usize] = [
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ItemLevel")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ItemLevel", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ItemLevelRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ItemLevelRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ItemLevelSheet {
    type Row = ItemLevelRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Strength: row.columns[0].into_u16().copied()?,
            Dexterity: row.columns[1].into_u16().copied()?,
            Vitality: row.columns[2].into_u16().copied()?,
            Intelligence: row.columns[3].into_u16().copied()?,
            Mind: row.columns[4].into_u16().copied()?,
            Piety: row.columns[5].into_u16().copied()?,
            HP: row.columns[6].into_u16().copied()?,
            MP: row.columns[7].into_u16().copied()?,
            TP: row.columns[8].into_u16().copied()?,
            GP: row.columns[9].into_u16().copied()?,
            CP: row.columns[10].into_u16().copied()?,
            PhysicalDamage: row.columns[11].into_u16().copied()?,
            MagicalDamage: row.columns[12].into_u16().copied()?,
            Delay: row.columns[13].into_u16().copied()?,
            AdditionalEffect: row.columns[14].into_u16().copied()?,
            AttackSpeed: row.columns[15].into_u16().copied()?,
            BlockRate: row.columns[16].into_u16().copied()?,
            BlockStrength: row.columns[17].into_u16().copied()?,
            Tenacity: row.columns[18].into_u16().copied()?,
            AttackPower: row.columns[19].into_u16().copied()?,
            Defense: row.columns[20].into_u16().copied()?,
            DirectHitRate: row.columns[21].into_u16().copied()?,
            Evasion: row.columns[22].into_u16().copied()?,
            MagicDefense: row.columns[23].into_u16().copied()?,
            CriticalHitPower: row.columns[24].into_u16().copied()?,
            CriticalHitResilience: row.columns[25].into_u16().copied()?,
            CriticalHit: row.columns[26].into_u16().copied()?,
            CriticalHitEvasion: row.columns[27].into_u16().copied()?,
            SlashingResistance: row.columns[28].into_u16().copied()?,
            PiercingResistance: row.columns[29].into_u16().copied()?,
            BluntResistance: row.columns[30].into_u16().copied()?,
            ProjectileResistance: row.columns[31].into_u16().copied()?,
            AttackMagicPotency: row.columns[32].into_u16().copied()?,
            HealingMagicPotency: row.columns[33].into_u16().copied()?,
            EnhancementMagicPotency: row.columns[34].into_u16().copied()?,
            EnfeeblingMagicPotency: row.columns[35].into_u16().copied()?,
            FireResistance: row.columns[36].into_u16().copied()?,
            IceResistance: row.columns[37].into_u16().copied()?,
            WindResistance: row.columns[38].into_u16().copied()?,
            EarthResistance: row.columns[39].into_u16().copied()?,
            LightningResistance: row.columns[40].into_u16().copied()?,
            WaterResistance: row.columns[41].into_u16().copied()?,
            MagicResistance: row.columns[42].into_u16().copied()?,
            Determination: row.columns[43].into_u16().copied()?,
            SkillSpeed: row.columns[44].into_u16().copied()?,
            SpellSpeed: row.columns[45].into_u16().copied()?,
            Haste: row.columns[46].into_u16().copied()?,
            Morale: row.columns[47].into_u16().copied()?,
            Enmity: row.columns[48].into_u16().copied()?,
            EnmityReduction: row.columns[49].into_u16().copied()?,
            CarefulDesynthesis: row.columns[50].into_u16().copied()?,
            EXPBonus: row.columns[51].into_u16().copied()?,
            Regen: row.columns[52].into_u16().copied()?,
            Refresh: row.columns[53].into_u16().copied()?,
            MovementSpeed: row.columns[54].into_u16().copied()?,
            Spikes: row.columns[55].into_u16().copied()?,
            SlowResistance: row.columns[56].into_u16().copied()?,
            PetrificationResistance: row.columns[57].into_u16().copied()?,
            ParalysisResistance: row.columns[58].into_u16().copied()?,
            SilenceResistance: row.columns[59].into_u16().copied()?,
            BlindResistance: row.columns[60].into_u16().copied()?,
            PoisonResistance: row.columns[61].into_u16().copied()?,
            StunResistance: row.columns[62].into_u16().copied()?,
            SleepResistance: row.columns[63].into_u16().copied()?,
            BindResistance: row.columns[64].into_u16().copied()?,
            HeavyResistance: row.columns[65].into_u16().copied()?,
            DoomResistance: row.columns[66].into_u16().copied()?,
            ReducedDurabilityLoss: row.columns[67].into_u16().copied()?,
            IncreasedSpiritbondGain: row.columns[68].into_u16().copied()?,
            Craftsmanship: row.columns[69].into_u16().copied()?,
            Control: row.columns[70].into_u16().copied()?,
            Gathering: row.columns[71].into_u16().copied()?,
            Perception: row.columns[72].into_u16().copied()?,
            Unknown0: row.columns[73].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ItemLevelSheet {
    type Item = (u32, Vec<(u16, ItemLevelRow)>);
    type IntoIter = StructuredSheetIterator<'a, ItemLevelSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ItemLevelSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ItemLevelRow {
    pub Strength: u16,
    pub Dexterity: u16,
    pub Vitality: u16,
    pub Intelligence: u16,
    pub Mind: u16,
    pub Piety: u16,
    pub HP: u16,
    pub MP: u16,
    pub TP: u16,
    pub GP: u16,
    pub CP: u16,
    pub PhysicalDamage: u16,
    pub MagicalDamage: u16,
    pub Delay: u16,
    pub AdditionalEffect: u16,
    pub AttackSpeed: u16,
    pub BlockRate: u16,
    pub BlockStrength: u16,
    pub Tenacity: u16,
    pub AttackPower: u16,
    pub Defense: u16,
    pub DirectHitRate: u16,
    pub Evasion: u16,
    pub MagicDefense: u16,
    pub CriticalHitPower: u16,
    pub CriticalHitResilience: u16,
    pub CriticalHit: u16,
    pub CriticalHitEvasion: u16,
    pub SlashingResistance: u16,
    pub PiercingResistance: u16,
    pub BluntResistance: u16,
    pub ProjectileResistance: u16,
    pub AttackMagicPotency: u16,
    pub HealingMagicPotency: u16,
    pub EnhancementMagicPotency: u16,
    pub EnfeeblingMagicPotency: u16,
    pub FireResistance: u16,
    pub IceResistance: u16,
    pub WindResistance: u16,
    pub EarthResistance: u16,
    pub LightningResistance: u16,
    pub WaterResistance: u16,
    pub MagicResistance: u16,
    pub Determination: u16,
    pub SkillSpeed: u16,
    pub SpellSpeed: u16,
    pub Haste: u16,
    pub Morale: u16,
    pub Enmity: u16,
    pub EnmityReduction: u16,
    pub CarefulDesynthesis: u16,
    pub EXPBonus: u16,
    pub Regen: u16,
    pub Refresh: u16,
    pub MovementSpeed: u16,
    pub Spikes: u16,
    pub SlowResistance: u16,
    pub PetrificationResistance: u16,
    pub ParalysisResistance: u16,
    pub SilenceResistance: u16,
    pub BlindResistance: u16,
    pub PoisonResistance: u16,
    pub StunResistance: u16,
    pub SleepResistance: u16,
    pub BindResistance: u16,
    pub HeavyResistance: u16,
    pub DoomResistance: u16,
    pub ReducedDurabilityLoss: u16,
    pub IncreasedSpiritbondGain: u16,
    pub Craftsmanship: u16,
    pub Control: u16,
    pub Gathering: u16,
    pub Perception: u16,
    pub Unknown0: u16,
}
