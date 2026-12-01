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
pub struct BeastTribeSheet {
    sheet: Sheet,
}
impl BeastTribeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 20usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BeastTribe")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BeastTribe", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BeastTribeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BeastTribeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BeastTribeSheet {
    type Row = BeastTribeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[11].into_string().cloned()?,
            Plural: row.columns[13].into_string().cloned()?,
            NameRelation: row.columns[19].into_string().cloned()?,
            Adjective: row.columns[12].into_i8().copied()?,
            PossessivePronoun: row.columns[14].into_i8().copied()?,
            StartsWithVowel: row.columns[15].into_i8().copied()?,
            Pronoun: row.columns[16].into_i8().copied()?,
            Article: row.columns[17].into_i8().copied()?,
            DEF: row.columns[18].into_i8().copied()?,
            IconReputation: row.columns[3].into_u32().copied()?,
            Icon: row.columns[4].into_u32().copied()?,
            IntersocietalQuest: row.columns[7].into_u32().copied()?,
            Level: row.columns[8].into_u32().copied()?,
            CurrencyItem: row.columns[9].into_u32().copied()?,
            MinLevel: row.columns[1].into_u8().copied()?,
            BeastRankBonus: row.columns[2].into_u8().copied()?,
            MaxRank: row.columns[5].into_u8().copied()?,
            Expansion: row.columns[6].into_u8().copied()?,
            DisplayOrder: row.columns[10].into_u8().copied()?,
            Unknown0: row.columns[0].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BeastTribeSheet {
    type Item = (u32, Vec<(u16, BeastTribeRow)>);
    type IntoIter = StructuredSheetIterator<'a, BeastTribeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BeastTribeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for BeastTribeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BeastTribeRow {
    pub Name: SeString,
    pub Plural: SeString,
    pub NameRelation: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub DEF: i8,
    pub IconReputation: u32,
    pub Icon: u32,
    pub IntersocietalQuest: u32,
    pub Level: u32,
    pub CurrencyItem: u32,
    pub MinLevel: u8,
    pub BeastRankBonus: u8,
    pub MaxRank: u8,
    pub Expansion: u8,
    pub DisplayOrder: u8,
    pub Unknown0: bool,
}
