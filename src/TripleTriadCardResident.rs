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
pub struct TripleTriadCardResidentSheet {
    sheet: Sheet,
}
impl TripleTriadCardResidentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("TripleTriadCardResident")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "TripleTriadCardResident", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TripleTriadCardResidentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<TripleTriadCardResidentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TripleTriadCardResidentSheet {
    type Row = TripleTriadCardResidentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Acquisition: row.columns[13].into_u32().copied()?,
            Location: row.columns[14].into_u32().copied()?,
            Quest: row.columns[15].into_u32().copied()?,
            Unknown0: row.columns[0].into_u16().copied()?,
            SaleValue: row.columns[7].into_u16().copied()?,
            Order: row.columns[9].into_u16().copied()?,
            Top: row.columns[1].into_u8().copied()?,
            Bottom: row.columns[2].into_u8().copied()?,
            Left: row.columns[3].into_u8().copied()?,
            Right: row.columns[4].into_u8().copied()?,
            TripleTriadCardRarity: row.columns[5].into_u8().copied()?,
            TripleTriadCardType: row.columns[6].into_u8().copied()?,
            SortKey: row.columns[8].into_u8().copied()?,
            UIPriority: row.columns[10].into_u8().copied()?,
            AcquisitionType: row.columns[12].into_u8().copied()?,
            Unknown1: row.columns[11].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TripleTriadCardResidentSheet {
    type Item = (u32, Vec<(u16, TripleTriadCardResidentRow)>);
    type IntoIter = StructuredSheetIterator<'a, TripleTriadCardResidentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TripleTriadCardResidentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TripleTriadCardResidentRow {
    pub Acquisition: u32,
    pub Location: u32,
    pub Quest: u32,
    pub Unknown0: u16,
    pub SaleValue: u16,
    pub Order: u16,
    pub Top: u8,
    pub Bottom: u8,
    pub Left: u8,
    pub Right: u8,
    pub TripleTriadCardRarity: u8,
    pub TripleTriadCardType: u8,
    pub SortKey: u8,
    pub UIPriority: u8,
    pub AcquisitionType: u8,
    pub Unknown1: bool,
}
