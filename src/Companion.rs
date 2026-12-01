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
pub struct CompanionSheet {
    sheet: Sheet,
}
impl CompanionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 40usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Companion")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Companion", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CompanionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CompanionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CompanionSheet {
    type Row = CompanionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[0].into_string().cloned()?,
            Plural: row.columns[2].into_string().cloned()?,
            Adjective: row.columns[1].into_i8().copied()?,
            PossessivePronoun: row.columns[3].into_i8().copied()?,
            StartsWithVowel: row.columns[4].into_i8().copied()?,
            Countability: row.columns[5].into_i8().copied()?,
            Pronoun: row.columns[6].into_i8().copied()?,
            Article: row.columns[7].into_i8().copied()?,
            Model: row.columns[8].into_u16().copied()?,
            Priority: row.columns[19].into_u16().copied()?,
            Enemy: row.columns[25].into_u16().copied()?,
            Icon: row.columns[28].into_u16().copied()?,
            Order: row.columns[29].into_u16().copied()?,
            HP: row.columns[33].into_u16().copied()?,
            SkillAngle: row.columns[35].into_u16().copied()?,
            Unknown1: row.columns[38].into_u16().copied()?,
            Scale: row.columns[9].into_u8().copied()?,
            InactiveIdle0: row.columns[10].into_u8().copied()?,
            InactiveIdle1: row.columns[11].into_u8().copied()?,
            InactiveBattle: row.columns[12].into_u8().copied()?,
            InactiveWandering: row.columns[13].into_u8().copied()?,
            Behavior: row.columns[14].into_u8().copied()?,
            Special: row.columns[15].into_u8().copied()?,
            Unknown10: row.columns[16].into_u8().copied()?,
            Unknown11: row.columns[17].into_u8().copied()?,
            WanderingWait: row.columns[18].into_u8().copied()?,
            Unknown2: row.columns[31].into_u8().copied()?,
            Cost: row.columns[32].into_u8().copied()?,
            Unknown3: row.columns[34].into_u8().copied()?,
            SkillCost: row.columns[36].into_u8().copied()?,
            Unknown4: row.columns[37].into_u8().copied()?,
            MinionRace: row.columns[39].into_u8().copied()?,
            Unknown5: row.columns[20].into_bool().copied()?,
            Unknown6: row.columns[21].into_bool().copied()?,
            Unknown7: row.columns[22].into_bool().copied()?,
            Unknown8: row.columns[23].into_bool().copied()?,
            Unknown9: row.columns[24].into_bool().copied()?,
            Battle: row.columns[26].into_bool().copied()?,
            Roulette: row.columns[27].into_bool().copied()?,
            IdleAnimation: row.columns[30].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CompanionSheet {
    type Item = (u32, Vec<(u16, CompanionRow)>);
    type IntoIter = StructuredSheetIterator<'a, CompanionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CompanionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CompanionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Singular.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CompanionRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub Model: u16,
    pub Priority: u16,
    pub Enemy: u16,
    pub Icon: u16,
    pub Order: u16,
    pub HP: u16,
    pub SkillAngle: u16,
    pub Unknown1: u16,
    pub Scale: u8,
    pub InactiveIdle0: u8,
    pub InactiveIdle1: u8,
    pub InactiveBattle: u8,
    pub InactiveWandering: u8,
    pub Behavior: u8,
    pub Special: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub WanderingWait: u8,
    pub Unknown2: u8,
    pub Cost: u8,
    pub Unknown3: u8,
    pub SkillCost: u8,
    pub Unknown4: u8,
    pub MinionRace: u8,
    pub Unknown5: bool,
    pub Unknown6: bool,
    pub Unknown7: bool,
    pub Unknown8: bool,
    pub Unknown9: bool,
    pub Battle: bool,
    pub Roulette: bool,
    pub IdleAnimation: bool,
}
