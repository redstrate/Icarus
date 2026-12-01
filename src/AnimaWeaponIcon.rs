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
pub struct AnimaWeaponIconSheet {
    sheet: Sheet,
}
impl AnimaWeaponIconSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AnimaWeaponIcon")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AnimaWeaponIcon", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AnimaWeaponIconRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AnimaWeaponIconRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AnimaWeaponIconSheet {
    type Row = AnimaWeaponIconRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Hyperconductive: row.columns[0].into_i32().copied()?,
            Reborn: row.columns[1].into_i32().copied()?,
            Sharpened: row.columns[2].into_i32().copied()?,
            Zodiac: row.columns[3].into_i32().copied()?,
            ZodiacLux: row.columns[4].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AnimaWeaponIconSheet {
    type Item = (u32, Vec<(u16, AnimaWeaponIconRow)>);
    type IntoIter = StructuredSheetIterator<'a, AnimaWeaponIconSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AnimaWeaponIconSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AnimaWeaponIconSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ZodiacLux.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AnimaWeaponIconRow {
    pub Hyperconductive: i32,
    pub Reborn: i32,
    pub Sharpened: i32,
    pub Zodiac: i32,
    pub ZodiacLux: i32,
}
