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
pub struct ParamGrowSheet {
    sheet: Sheet,
}
impl ParamGrowSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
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
        let exh = resolver.read_excel_sheet_header("ParamGrow")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ParamGrow", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ParamGrowRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ParamGrowRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ParamGrowSheet {
    type Row = ParamGrowRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ExpToNext: row.columns[0].into_i32().copied()?,
            MpModifier: row.columns[4].into_i32().copied()?,
            BaseSpeed: row.columns[5].into_i32().copied()?,
            LevelModifier: row.columns[6].into_i32().copied()?,
            HuntingLogExpReward: row.columns[9].into_i32().copied()?,
            MonsterNoteSeals: row.columns[10].into_i32().copied()?,
            ScaledQuestXP: row.columns[3].into_u16().copied()?,
            HpModifier: row.columns[8].into_u16().copied()?,
            ItemLevelSync: row.columns[11].into_u16().copied()?,
            ProperDungeon: row.columns[12].into_u16().copied()?,
            ProperGuildOrder: row.columns[13].into_u16().copied()?,
            CraftingLevel: row.columns[14].into_u16().copied()?,
            AdditionalActions: row.columns[1].into_u8().copied()?,
            ApplyAction: row.columns[2].into_u8().copied()?,
            QuestExpModifier: row.columns[7].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ParamGrowSheet {
    type Item = (u32, Vec<(u16, ParamGrowRow)>);
    type IntoIter = StructuredSheetIterator<'a, ParamGrowSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ParamGrowSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ParamGrowRow {
    pub ExpToNext: i32,
    pub MpModifier: i32,
    pub BaseSpeed: i32,
    pub LevelModifier: i32,
    pub HuntingLogExpReward: i32,
    pub MonsterNoteSeals: i32,
    pub ScaledQuestXP: u16,
    pub HpModifier: u16,
    pub ItemLevelSync: u16,
    pub ProperDungeon: u16,
    pub ProperGuildOrder: u16,
    pub CraftingLevel: u16,
    pub AdditionalActions: u8,
    pub ApplyAction: u8,
    pub QuestExpModifier: u8,
}
