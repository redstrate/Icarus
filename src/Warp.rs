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
pub struct WarpSheet {
    sheet: Sheet,
}
impl WarpSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 131072u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Warp")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Warp", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WarpRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WarpRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WarpSheet {
    type Row = WarpRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[10].into_string().cloned()?,
            Question: row.columns[11].into_string().cloned()?,
            PopRange: row.columns[0].into_u32().copied()?,
            ConditionSuccessEvent: row.columns[2].into_u32().copied()?,
            ConditionFailEvent: row.columns[3].into_u32().copied()?,
            ConfirmEvent: row.columns[4].into_u32().copied()?,
            TerritoryType: row.columns[1].into_u16().copied()?,
            WarpCondition: row.columns[5].into_u16().copied()?,
            WarpLogic: row.columns[6].into_u16().copied()?,
            StartCutscene: row.columns[7].into_u16().copied()?,
            EndCutscene: row.columns[8].into_u16().copied()?,
            CanSkipCutscene: row.columns[9].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WarpSheet {
    type Item = (u32, Vec<(u16, WarpRow)>);
    type IntoIter = StructuredSheetIterator<'a, WarpSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WarpSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WarpRow {
    pub Name: SeString,
    pub Question: SeString,
    pub PopRange: u32,
    pub ConditionSuccessEvent: u32,
    pub ConditionFailEvent: u32,
    pub ConfirmEvent: u32,
    pub TerritoryType: u16,
    pub WarpCondition: u16,
    pub WarpLogic: u16,
    pub StartCutscene: u16,
    pub EndCutscene: u16,
    pub CanSkipCutscene: bool,
}
