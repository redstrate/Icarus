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
pub struct ItemActionSheet {
    sheet: Sheet,
}
impl ItemActionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 23usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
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
        let exh = resolver.read_excel_sheet_header("ItemAction")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ItemAction", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ItemActionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ItemActionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ItemActionSheet {
    type Row = ItemActionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Action: row.columns[4].into_u16().copied()?,
            Data: [
                row.columns[5].into_u16().copied()?,
                row.columns[6].into_u16().copied()?,
                row.columns[7].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
                row.columns[9].into_u16().copied()?,
                row.columns[10].into_u16().copied()?,
                row.columns[11].into_u16().copied()?,
                row.columns[12].into_u16().copied()?,
                row.columns[13].into_u16().copied()?,
            ],
            DataHQ: [
                row.columns[14].into_u16().copied()?,
                row.columns[15].into_u16().copied()?,
                row.columns[16].into_u16().copied()?,
                row.columns[17].into_u16().copied()?,
                row.columns[18].into_u16().copied()?,
                row.columns[19].into_u16().copied()?,
                row.columns[20].into_u16().copied()?,
                row.columns[21].into_u16().copied()?,
                row.columns[22].into_u16().copied()?,
            ],
            CondLv: row.columns[0].into_u8().copied()?,
            CondBattle: row.columns[1].into_bool().copied()?,
            CondPVP: row.columns[2].into_bool().copied()?,
            CondPVPOnly: row.columns[3].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ItemActionSheet {
    type Item = (u32, Vec<(u16, ItemActionRow)>);
    type IntoIter = StructuredSheetIterator<'a, ItemActionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ItemActionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ItemActionRow {
    pub Action: u16,
    pub Data: [u16; 9],
    pub DataHQ: [u16; 9],
    pub CondLv: u8,
    pub CondBattle: bool,
    pub CondPVP: bool,
    pub CondPVPOnly: bool,
}
