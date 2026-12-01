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
pub struct RelicItemSheet {
    sheet: Sheet,
}
impl RelicItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 17usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("RelicItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "RelicItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RelicItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RelicItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RelicItemSheet {
    type Row = RelicItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            GladiatorItem: row.columns[1].into_u32().copied()?,
            PugilistItem: row.columns[2].into_u32().copied()?,
            MarauderItem: row.columns[3].into_u32().copied()?,
            LancerItem: row.columns[4].into_u32().copied()?,
            ArcherItem: row.columns[5].into_u32().copied()?,
            ConjurerItem: row.columns[6].into_u32().copied()?,
            ThaumaturgeItem: row.columns[7].into_u32().copied()?,
            ArcanistSMNItem: row.columns[8].into_u32().copied()?,
            ArcanistSCHItem: row.columns[9].into_u32().copied()?,
            ShieldItem: row.columns[10].into_u32().copied()?,
            RogueItem: row.columns[11].into_u32().copied()?,
            Unknown0: row.columns[12].into_u32().copied()?,
            Unknown1: row.columns[13].into_u32().copied()?,
            Unknown2: row.columns[14].into_u32().copied()?,
            Unknown3: row.columns[15].into_u32().copied()?,
            Unknown4: row.columns[16].into_u32().copied()?,
            Unknown5: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RelicItemSheet {
    type Item = (u32, Vec<(u16, RelicItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, RelicItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RelicItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RelicItemRow {
    pub GladiatorItem: u32,
    pub PugilistItem: u32,
    pub MarauderItem: u32,
    pub LancerItem: u32,
    pub ArcherItem: u32,
    pub ConjurerItem: u32,
    pub ThaumaturgeItem: u32,
    pub ArcanistSMNItem: u32,
    pub ArcanistSCHItem: u32,
    pub ShieldItem: u32,
    pub RogueItem: u32,
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Unknown5: u8,
}
