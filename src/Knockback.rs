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
pub struct KnockbackSheet {
    sheet: Sheet,
}
impl KnockbackSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Knockback")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Knockback", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<KnockbackRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<KnockbackRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for KnockbackSheet {
    type Row = KnockbackRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Distance: row.columns[0].into_u8().copied()?,
            Speed: row.columns[1].into_u8().copied()?,
            NearDistance: row.columns[3].into_u8().copied()?,
            Direction: row.columns[4].into_u8().copied()?,
            DirectionArg: row.columns[5].into_u8().copied()?,
            Motion: row.columns[2].into_bool().copied()?,
            CancelMove: row.columns[6].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a KnockbackSheet {
    type Item = (u32, Vec<(u16, KnockbackRow)>);
    type IntoIter = StructuredSheetIterator<'a, KnockbackSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, KnockbackSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct KnockbackRow {
    pub Distance: u8,
    pub Speed: u8,
    pub NearDistance: u8,
    pub Direction: u8,
    pub DirectionArg: u8,
    pub Motion: bool,
    pub CancelMove: bool,
}
