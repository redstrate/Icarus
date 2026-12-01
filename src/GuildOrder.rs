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
pub struct GuildOrderSheet {
    sheet: Sheet,
}
impl GuildOrderSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 17usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GuildOrder")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GuildOrder", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GuildOrderRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GuildOrderRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GuildOrderSheet {
    type Row = GuildOrderRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Objective: row.columns[1].into_string().cloned()?,
            Description1: row.columns[2].into_string().cloned()?,
            Description2: row.columns[3].into_string().cloned()?,
            Description3: row.columns[4].into_string().cloned()?,
            CompletionBonusExp: row.columns[5].into_u32().copied()?,
            RewardExp: row.columns[6].into_u32().copied()?,
            CompletionBonusGil: row.columns[7].into_u32().copied()?,
            RewardGil: row.columns[8].into_u32().copied()?,
            Unknown0: row.columns[9].into_u32().copied()?,
            Unknown1: row.columns[10].into_u32().copied()?,
            Unknown2: row.columns[11].into_u32().copied()?,
            Unknown3: row.columns[12].into_u32().copied()?,
            Unknown4: row.columns[13].into_u16().copied()?,
            Unknown5: row.columns[14].into_u16().copied()?,
            Unknown6: row.columns[15].into_bool().copied()?,
            Unknown7: row.columns[16].into_bool().copied()?,
            ENpcName: row.columns[0].into_u32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GuildOrderSheet {
    type Item = (u32, Vec<(u16, GuildOrderRow)>);
    type IntoIter = StructuredSheetIterator<'a, GuildOrderSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GuildOrderSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GuildOrderRow {
    pub Objective: SeString,
    pub Description1: SeString,
    pub Description2: SeString,
    pub Description3: SeString,
    pub CompletionBonusExp: u32,
    pub RewardExp: u32,
    pub CompletionBonusGil: u32,
    pub RewardGil: u32,
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u16,
    pub Unknown5: u16,
    pub Unknown6: bool,
    pub Unknown7: bool,
    pub ENpcName: u32,
}
