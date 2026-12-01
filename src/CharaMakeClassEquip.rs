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
pub struct CharaMakeClassEquipSheet {
    sheet: Sheet,
}
impl CharaMakeClassEquipSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CharaMakeClassEquip")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CharaMakeClassEquip", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CharaMakeClassEquipRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CharaMakeClassEquipRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CharaMakeClassEquipSheet {
    type Row = CharaMakeClassEquipRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Helmet: row.columns[0].into_u64().copied()?,
            Top: row.columns[1].into_u64().copied()?,
            Glove: row.columns[2].into_u64().copied()?,
            Down: row.columns[3].into_u64().copied()?,
            Shoes: row.columns[4].into_u64().copied()?,
            Weapon: row.columns[5].into_u64().copied()?,
            SubWeapon: row.columns[6].into_u64().copied()?,
            Class: row.columns[7].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CharaMakeClassEquipSheet {
    type Item = (u32, Vec<(u16, CharaMakeClassEquipRow)>);
    type IntoIter = StructuredSheetIterator<'a, CharaMakeClassEquipSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CharaMakeClassEquipSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CharaMakeClassEquipRow {
    pub Helmet: u64,
    pub Top: u64,
    pub Glove: u64,
    pub Down: u64,
    pub Shoes: u64,
    pub Weapon: u64,
    pub SubWeapon: u64,
    pub Class: i32,
}
