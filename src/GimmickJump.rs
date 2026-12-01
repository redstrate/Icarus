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
pub struct GimmickJumpSheet {
    sheet: Sheet,
}
impl GimmickJumpSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool2,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GimmickJump")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GimmickJump", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GimmickJumpRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GimmickJumpRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GimmickJumpSheet {
    type Row = GimmickJumpRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            LoopMotion: row.columns[2].into_u32().copied()?,
            EndMotion: row.columns[3].into_u32().copied()?,
            FallDamage: row.columns[0].into_u16().copied()?,
            Height: row.columns[1].into_u16().copied()?,
            Unknown1: row.columns[6].into_u16().copied()?,
            Unknown2: row.columns[7].into_u16().copied()?,
            StartClient: row.columns[4].into_bool().copied()?,
            Unknown0: row.columns[5].into_bool().copied()?,
            Unknown3: row.columns[8].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GimmickJumpSheet {
    type Item = (u32, Vec<(u16, GimmickJumpRow)>);
    type IntoIter = StructuredSheetIterator<'a, GimmickJumpSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GimmickJumpSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GimmickJumpRow {
    pub LoopMotion: u32,
    pub EndMotion: u32,
    pub FallDamage: u16,
    pub Height: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub StartClient: bool,
    pub Unknown0: bool,
    pub Unknown3: bool,
}
