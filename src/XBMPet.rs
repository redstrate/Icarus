//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone)]
pub struct XBMPetSheet {
    sheet: Sheet,
}
impl XBMPetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 27usize] = [
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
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
        let exh = resolver.read_excel_sheet_header("XBMPet")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "XBMPet", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<XBMPetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<XBMPetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for XBMPetSheet {
    type Row = XBMPetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[8].into_string().cloned()?,
            Unknown1: row.columns[9].into_string().cloned()?,
            Unknown2: row.columns[10].into_string().cloned()?,
            Unknown3: row.columns[4].into_u32().copied()?,
            Pet: row.columns[0].into_i32().copied()?,
            Action: row.columns[5].into_u16().copied()?,
            Location: row.columns[7].into_u16().copied()?,
            Unknown7: row.columns[1].into_u8().copied()?,
            Unknown8: row.columns[2].into_u8().copied()?,
            Unknown9: row.columns[3].into_u8().copied()?,
            LocationKey: row.columns[6].into_u8().copied()?,
            Unknown11: [
                row.columns[22].into_u8().copied()?,
                row.columns[23].into_u8().copied()?,
                row.columns[24].into_u8().copied()?,
                row.columns[25].into_u8().copied()?,
                row.columns[26].into_u8().copied()?,
                row.columns[11].into_bool().copied()?,
                row.columns[12].into_bool().copied()?,
                row.columns[13].into_bool().copied()?,
                row.columns[14].into_bool().copied()?,
                row.columns[15].into_bool().copied()?,
                row.columns[16].into_bool().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a XBMPetSheet {
    type Item = (u32, Vec<(u16, XBMPetRow)>);
    type IntoIter = StructuredSheetIterator<'a, XBMPetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, XBMPetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct XBMPetRow {
    pub Unknown0: SeString,
    pub Unknown1: SeString,
    pub Unknown2: SeString,
    pub Unknown3: u32,
    pub Pet: i32,
    pub Action: u16,
    pub Location: u16,
    pub Unknown7: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub LocationKey: u8,
    pub Unknown11: [u8; 11],
}
