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
pub struct Frontline01Sheet {
    sheet: Sheet,
}
impl Frontline01Sheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 36usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Frontline01")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Frontline01", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<Frontline01Row> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<Frontline01Row> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for Frontline01Sheet {
    type Row = Frontline01Row;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_u32().copied()?,
            Unknown1: row.columns[18].into_u32().copied()?,
            Unknown2: row.columns[27].into_u32().copied()?,
            Unknown3: row.columns[9].into_u16().copied()?,
            Unknown4: row.columns[1].into_u32().copied()?,
            Unknown5: row.columns[19].into_u32().copied()?,
            Unknown6: row.columns[28].into_u32().copied()?,
            Unknown7: row.columns[10].into_u16().copied()?,
            Unknown8: row.columns[2].into_u32().copied()?,
            Unknown9: row.columns[20].into_u32().copied()?,
            Unknown10: row.columns[29].into_u32().copied()?,
            Unknown11: row.columns[11].into_u16().copied()?,
            Unknown12: row.columns[3].into_u32().copied()?,
            Unknown13: row.columns[21].into_u32().copied()?,
            Unknown14: row.columns[30].into_u32().copied()?,
            Unknown15: row.columns[12].into_u16().copied()?,
            Unknown16: row.columns[4].into_u32().copied()?,
            Unknown17: row.columns[22].into_u32().copied()?,
            Unknown18: row.columns[31].into_u32().copied()?,
            Unknown19: row.columns[13].into_u16().copied()?,
            Unknown20: row.columns[5].into_u32().copied()?,
            Unknown21: row.columns[23].into_u32().copied()?,
            Unknown22: row.columns[32].into_u32().copied()?,
            Unknown23: row.columns[14].into_u16().copied()?,
            Unknown24: row.columns[6].into_u32().copied()?,
            Unknown25: row.columns[24].into_u32().copied()?,
            Unknown26: row.columns[33].into_u32().copied()?,
            Unknown27: row.columns[15].into_u16().copied()?,
            Unknown28: row.columns[7].into_u32().copied()?,
            Unknown29: row.columns[25].into_u32().copied()?,
            Unknown30: row.columns[34].into_u32().copied()?,
            Unknown31: row.columns[16].into_u16().copied()?,
            Unknown32: row.columns[8].into_u32().copied()?,
            Unknown33: row.columns[26].into_u32().copied()?,
            Unknown34: row.columns[35].into_u32().copied()?,
            Unknown35: row.columns[17].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a Frontline01Sheet {
    type Item = (u32, Vec<(u16, Frontline01Row)>);
    type IntoIter = StructuredSheetIterator<'a, Frontline01Sheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, Frontline01Sheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Frontline01Row {
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u16,
    pub Unknown4: u32,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u16,
    pub Unknown8: u32,
    pub Unknown9: u32,
    pub Unknown10: u32,
    pub Unknown11: u16,
    pub Unknown12: u32,
    pub Unknown13: u32,
    pub Unknown14: u32,
    pub Unknown15: u16,
    pub Unknown16: u32,
    pub Unknown17: u32,
    pub Unknown18: u32,
    pub Unknown19: u16,
    pub Unknown20: u32,
    pub Unknown21: u32,
    pub Unknown22: u32,
    pub Unknown23: u16,
    pub Unknown24: u32,
    pub Unknown25: u32,
    pub Unknown26: u32,
    pub Unknown27: u16,
    pub Unknown28: u32,
    pub Unknown29: u32,
    pub Unknown30: u32,
    pub Unknown31: u16,
    pub Unknown32: u32,
    pub Unknown33: u32,
    pub Unknown34: u32,
    pub Unknown35: u16,
}
