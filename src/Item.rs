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
pub struct ItemSheet {
    sheet: Sheet,
}
impl ItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 91usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool5,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Item")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Item", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ItemSheet {
    type Row = ItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[0].into_string().cloned()?,
            Plural: row.columns[2].into_string().cloned()?,
            Description: row.columns[8].into_string().cloned()?,
            Name: row.columns[9].into_string().cloned()?,
            Adjective: row.columns[1].into_i8().copied()?,
            PossessivePronoun: row.columns[3].into_i8().copied()?,
            StartsWithVowel: row.columns[4].into_i8().copied()?,
            Countability: row.columns[5].into_i8().copied()?,
            Pronoun: row.columns[6].into_i8().copied()?,
            Article: row.columns[7].into_i8().copied()?,
            ModelMain: row.columns[47].into_u64().copied()?,
            ModelSub: row.columns[48].into_u64().copied()?,
            DamagePhys: row.columns[51].into_u16().copied()?,
            DamageMag: row.columns[52].into_u16().copied()?,
            Delayms: row.columns[53].into_u16().copied()?,
            BlockRate: row.columns[55].into_u16().copied()?,
            Block: row.columns[56].into_u16().copied()?,
            DefensePhys: row.columns[57].into_u16().copied()?,
            DefenseMag: row.columns[58].into_u16().copied()?,
            BaseParamValue: [
                row.columns[60].into_i16().copied()?,
                row.columns[62].into_i16().copied()?,
                row.columns[64].into_i16().copied()?,
                row.columns[66].into_i16().copied()?,
                row.columns[68].into_i16().copied()?,
                row.columns[70].into_i16().copied()?,
            ],
            BaseParamValueSpecial: [
                row.columns[74].into_i16().copied()?,
                row.columns[76].into_i16().copied()?,
                row.columns[78].into_i16().copied()?,
                row.columns[80].into_i16().copied()?,
                row.columns[82].into_i16().copied()?,
                row.columns[84].into_i16().copied()?,
            ],
            LevelEquip: row.columns[40].into_u8().copied()?,
            RequiredPvpRank: row.columns[41].into_u8().copied()?,
            EquipRestriction: row.columns[42].into_u8().copied()?,
            ClassJobCategory: row.columns[43].into_u8().copied()?,
            GrandCompany: row.columns[44].into_u8().copied()?,
            ItemSeries: row.columns[45].into_u8().copied()?,
            BaseParamModifier: row.columns[46].into_u8().copied()?,
            ClassJobUse: row.columns[49].into_u8().copied()?,
            DamagePhysType: row.columns[50].into_u8().copied()?,
            DefaultActionRange: row.columns[54].into_u8().copied()?,
            BaseParam: [
                row.columns[59].into_u8().copied()?,
                row.columns[61].into_u8().copied()?,
                row.columns[63].into_u8().copied()?,
                row.columns[65].into_u8().copied()?,
                row.columns[67].into_u8().copied()?,
                row.columns[69].into_u8().copied()?,
            ],
            ItemSpecialBonus: row.columns[71].into_u8().copied()?,
            ItemSpecialBonusParam: row.columns[72].into_u8().copied()?,
            BaseParamSpecial: [
                row.columns[73].into_u8().copied()?,
                row.columns[75].into_u8().copied()?,
                row.columns[77].into_u8().copied()?,
                row.columns[79].into_u8().copied()?,
                row.columns[81].into_u8().copied()?,
                row.columns[83].into_u8().copied()?,
            ],
            MaterializeType: row.columns[85].into_u8().copied()?,
            MateriaSlotCount: row.columns[86].into_u8().copied()?,
            SubStatCategory: row.columns[89].into_u8().copied()?,
            IsAdvancedMeldingPermitted: row.columns[87].into_bool().copied()?,
            IsPvP: row.columns[88].into_bool().copied()?,
            IsGlamorous: row.columns[90].into_bool().copied()?,
            AdditionalData: row.columns[14].into_u32().copied()?,
            StackSize: row.columns[20].into_u32().copied()?,
            PriceMid: row.columns[25].into_u32().copied()?,
            PriceLow: row.columns[26].into_u32().copied()?,
            ItemRepair: row.columns[34].into_i32().copied()?,
            ItemGlamour: row.columns[35].into_i32().copied()?,
            Icon: row.columns[10].into_u16().copied()?,
            LevelItem: row.columns[11].into_u16().copied()?,
            SubcategorySort: row.columns[19].into_u16().copied()?,
            ItemAction: row.columns[30].into_u16().copied()?,
            Cooldowns: row.columns[32].into_u16().copied()?,
            Desynth: row.columns[36].into_u16().copied()?,
            AetherialReduce: row.columns[39].into_u16().copied()?,
            Rarity: row.columns[12].into_u8().copied()?,
            FilterGroup: row.columns[13].into_u8().copied()?,
            ItemUICategory: row.columns[15].into_u8().copied()?,
            ItemSearchCategory: row.columns[16].into_u8().copied()?,
            EquipSlotCategory: row.columns[17].into_u8().copied()?,
            ItemSortCategory: row.columns[18].into_u8().copied()?,
            DyeCount: row.columns[28].into_u8().copied()?,
            CastTimeSeconds: row.columns[31].into_u8().copied()?,
            ClassJobRepair: row.columns[33].into_u8().copied()?,
            IsUnique: row.columns[21].into_bool().copied()?,
            IsUntradable: row.columns[22].into_bool().copied()?,
            IsIndisposable: row.columns[23].into_bool().copied()?,
            Lot: row.columns[24].into_bool().copied()?,
            CanBeHq: row.columns[27].into_bool().copied()?,
            IsCrestWorthy: row.columns[29].into_bool().copied()?,
            IsCollectable: row.columns[37].into_bool().copied()?,
            AlwaysCollectable: row.columns[38].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ItemSheet {
    type Item = (u32, Vec<(u16, ItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, ItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ItemRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Description: SeString,
    pub Name: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub ModelMain: u64,
    pub ModelSub: u64,
    pub DamagePhys: u16,
    pub DamageMag: u16,
    pub Delayms: u16,
    pub BlockRate: u16,
    pub Block: u16,
    pub DefensePhys: u16,
    pub DefenseMag: u16,
    pub BaseParamValue: [i16; 6],
    pub BaseParamValueSpecial: [i16; 6],
    pub LevelEquip: u8,
    pub RequiredPvpRank: u8,
    pub EquipRestriction: u8,
    pub ClassJobCategory: u8,
    pub GrandCompany: u8,
    pub ItemSeries: u8,
    pub BaseParamModifier: u8,
    pub ClassJobUse: u8,
    ///"1 = slashing (GLA/PLD, MRD/WAR, ROG/NIN, DRK, SAM, GNB, RPR, VPR, AST; CRP saw, LTW knife, BTN hatchet)\n /// 2 = piercing (LNC/DRG, ARC/BRD, MCH, DNC, RDM; WVR needle)\n /// 3 = blunt (PGL/MNK, CNJ/WHM, THM/BLM, ACN/SMN, SCH, SGE, BLU, PCT; BSM/ARM/GSM hammers, ALC, CUL, MIN pick, FSH rod)\n /// "
    pub DamagePhysType: u8,
    pub DefaultActionRange: u8,
    pub BaseParam: [u8; 6],
    pub ItemSpecialBonus: u8,
    pub ItemSpecialBonusParam: u8,
    pub BaseParamSpecial: [u8; 6],
    pub MaterializeType: u8,
    pub MateriaSlotCount: u8,
    pub SubStatCategory: u8,
    pub IsAdvancedMeldingPermitted: bool,
    pub IsPvP: bool,
    pub IsGlamorous: bool,
    pub AdditionalData: u32,
    pub StackSize: u32,
    pub PriceMid: u32,
    pub PriceLow: u32,
    pub ItemRepair: i32,
    pub ItemGlamour: i32,
    pub Icon: u16,
    pub LevelItem: u16,
    ///"Used in conjunction with the ItemUICategory sortkeys to sort things like vendor lists"
    pub SubcategorySort: u16,
    pub ItemAction: u16,
    pub Cooldowns: u16,
    pub Desynth: u16,
    pub AetherialReduce: u16,
    pub Rarity: u8,
    ///"1 = Physical Weapon\n /// 2 = Magical Weapon\n /// 3 = Shield\n /// 4 = Gear\n /// 5 = Meal\n /// 6 = Medicine\n /// 7 = Deep Dungeon Usable (Manuals, Medicine, Potions)\n /// 8 = Potion (HP)\n /// 9 = Ether (MP)\n /// 10 = Elixir (HP+MP)\n /// 11 = Crystal\n /// 12 = Crafting Material\n /// 13 = Materia\n /// 14 = Housing\n /// 15 = Dyes\n /// 16 = Misc (Various stuff)\n /// 17 = Fishing Bait\n /// 18 = Treasure Map\n /// 19 = Useables (Various stuff)\n /// 20 = Gardening Seed\n /// 21 = Gardening Soil\n /// 22 = Gardening Fertilizer\n /// 23 = Secret Recipe Book\n /// 24 = unused\n /// 25 = Aetherial Wheel\n /// 26 = Primed Aetherial Wheel\n /// 27 = Triple Triad Card\n /// 28 = Airship Component\n /// 29 = Currency\n /// 30 = Folklore Book\n /// 31 = Soul Crystal\n /// 32 = Orchestrion Roll\n /// 33 = Aquarium Tank Trimming\n /// 34 = Painting\n /// 35 = Tales Of Adventure Retainer\n /// 36 = Submersible Component\n /// 37 = Eureka Logos Action Ingredient\n /// 38 = Bozja Mettle\n /// 39 = Bozja Lost Action\n /// 40 = Bozjan Cluster\n /// 41 = unused\n /// 42 = unused\n /// 43 = Placeholder Item\n /// 44 = Belts\n /// 45 = ArchiveItem (RowId in AdditionalData)\n /// 46 = unused\n /// 47 = Sanctuary Cowrie\n /// 48 = Sanctuary Material\n /// 49 = Adventurers Parcel\n /// 50 = Cosmic Exploration Material\n /// 51 = Outfit\n /// 52 = Occult Crescent Knowledge\n /// 53 = Occult Crescent Phantom Experience\n /// 54 = Occult Crescent Enlightenment Piece\n /// 55 = Cosmic Exploration Cosmocredit\n /// 56 = Cosmic Exploration Lunar Credit\n /// 57 = Occult Crescent Sanguine Cipher\n /// 58 = Cosmic Exploration Dronebits\n /// 59 = Cosmic Exploration Tool Mastery Points\n /// 60 = Old Dyes\n /// "
    pub FilterGroup: u8,
    pub ItemUICategory: u8,
    pub ItemSearchCategory: u8,
    pub EquipSlotCategory: u8,
    pub ItemSortCategory: u8,
    pub DyeCount: u8,
    pub CastTimeSeconds: u8,
    ///"This applies to both repairs and desynthesis, so irreparable but desynthesizable items such as fish or furniture will have a ClassJobRepair value."
    pub ClassJobRepair: u8,
    pub IsUnique: bool,
    pub IsUntradable: bool,
    pub IsIndisposable: bool,
    pub Lot: bool,
    pub CanBeHq: bool,
    pub IsCrestWorthy: bool,
    pub IsCollectable: bool,
    pub AlwaysCollectable: bool,
}
