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
pub struct BehaviorSheet {
    sheet: Sheet,
}
impl BehaviorSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 30000u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 17usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int16,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Behavior")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Behavior", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BehaviorRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BehaviorRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BehaviorSheet {
    type Row = BehaviorRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ContentArgument0: row.columns[11].into_u32().copied()?,
            Unknown0: row.columns[15].into_u32().copied()?,
            Unknown1: row.columns[4].into_i32().copied()?,
            Unknown2: row.columns[6].into_i32().copied()?,
            Unknown3: row.columns[7].into_u16().copied()?,
            Balloon: row.columns[8].into_u16().copied()?,
            Unknown4: row.columns[16].into_u16().copied()?,
            Unknown5: row.columns[5].into_i16().copied()?,
            Unknown6: row.columns[0].into_u8().copied()?,
            Unknown7: row.columns[1].into_u8().copied()?,
            Condition0Target: row.columns[2].into_u8().copied()?,
            Condition0Type: row.columns[3].into_u8().copied()?,
            Condition1Target: row.columns[9].into_u8().copied()?,
            Condition1Type: row.columns[10].into_u8().copied()?,
            ContentArgument1: row.columns[12].into_u8().copied()?,
            Unknown8: row.columns[13].into_u8().copied()?,
            Unknown9: row.columns[14].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BehaviorSheet {
    type Item = (u32, Vec<(u16, BehaviorRow)>);
    type IntoIter = StructuredSheetIterator<'a, BehaviorSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BehaviorSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BehaviorRow {
    pub ContentArgument0: u32,
    pub Unknown0: u32,
    pub Unknown1: i32,
    pub Unknown2: i32,
    pub Unknown3: u16,
    pub Balloon: u16,
    pub Unknown4: u16,
    pub Unknown5: i16,
    pub Unknown6: u8,
    pub Unknown7: u8,
    pub Condition0Target: u8,
    pub Condition0Type: u8,
    pub Condition1Target: u8,
    pub Condition1Type: u8,
    pub ContentArgument1: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
}
