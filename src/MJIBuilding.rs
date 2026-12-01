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
pub struct MJIBuildingSheet {
    sheet: Sheet,
}
impl MJIBuildingSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 32usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
        let exh = resolver.read_excel_sheet_header("MJIBuilding")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MJIBuilding", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MJIBuildingRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MJIBuildingRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MJIBuildingSheet {
    type Row = MJIBuildingRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[29].into_u32().copied()?,
            Unknown0: row.columns[30].into_u32().copied()?,
            Icon: row.columns[31].into_u32().copied()?,
            Sgb: [
                row.columns[1].into_u16().copied()?,
                row.columns[4].into_u16().copied()?,
                row.columns[6].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
                row.columns[10].into_u16().copied()?,
            ],
            Unknown1: row.columns[0].into_u8().copied()?,
            Unknown2: row.columns[2].into_u8().copied()?,
            Unknown3: row.columns[3].into_u8().copied()?,
            Unknown4: row.columns[5].into_u8().copied()?,
            Unknown5: row.columns[7].into_u8().copied()?,
            Unknown6: row.columns[9].into_u8().copied()?,
            Unknown7: row.columns[11].into_u8().copied()?,
            Unknown8: row.columns[12].into_u8().copied()?,
            Unknown9: row.columns[13].into_u8().copied()?,
            Unknown10: row.columns[14].into_u8().copied()?,
            Unknown11: row.columns[15].into_u8().copied()?,
            Unknown12: row.columns[16].into_u8().copied()?,
            Unknown13: row.columns[17].into_u8().copied()?,
            Unknown14: row.columns[18].into_u8().copied()?,
            Material: [
                row.columns[19].into_u8().copied()?,
                row.columns[20].into_u8().copied()?,
                row.columns[21].into_u8().copied()?,
                row.columns[22].into_u8().copied()?,
                row.columns[23].into_u8().copied()?,
            ],
            Amount: [
                row.columns[24].into_u8().copied()?,
                row.columns[25].into_u8().copied()?,
                row.columns[26].into_u8().copied()?,
                row.columns[27].into_u8().copied()?,
                row.columns[28].into_u8().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a MJIBuildingSheet {
    type Item = (u32, Vec<(u16, MJIBuildingRow)>);
    type IntoIter = StructuredSheetIterator<'a, MJIBuildingSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MJIBuildingSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MJIBuildingRow {
    pub Name: u32,
    pub Unknown0: u32,
    pub Icon: u32,
    pub Sgb: [u16; 5],
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub Unknown4: u8,
    pub Unknown5: u8,
    pub Unknown6: u8,
    pub Unknown7: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
    pub Unknown14: u8,
    pub Material: [u8; 5],
    pub Amount: [u8; 5],
}
