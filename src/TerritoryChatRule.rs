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
pub struct TerritoryChatRuleSheet {
    sheet: Sheet,
}
impl TerritoryChatRuleSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("TerritoryChatRule")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "TerritoryChatRule", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TerritoryChatRuleRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<TerritoryChatRuleRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TerritoryChatRuleSheet {
    type Row = TerritoryChatRuleRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Public: row.columns[1].into_u8().copied()?,
            Shout: row.columns[2].into_u8().copied()?,
            DutyTell: row.columns[3].into_u8().copied()?,
            PublicTell: row.columns[4].into_u8().copied()?,
            Party: row.columns[5].into_u8().copied()?,
            Global: row.columns[6].into_u8().copied()?,
            Pvp: row.columns[7].into_u8().copied()?,
            Unknown7: row.columns[0].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TerritoryChatRuleSheet {
    type Item = (u32, Vec<(u16, TerritoryChatRuleRow)>);
    type IntoIter = StructuredSheetIterator<'a, TerritoryChatRuleSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TerritoryChatRuleSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TerritoryChatRuleRow {
    pub Public: u8,
    pub Shout: u8,
    pub DutyTell: u8,
    pub PublicTell: u8,
    pub Party: u8,
    pub Global: u8,
    pub Pvp: u8,
    pub Unknown7: bool,
}
