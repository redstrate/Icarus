//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Clone, Debug, PartialEq)]
pub struct OvooDataElement {
    pub EmptyIcon: u32,
    pub MaelstromIcon: u32,
    pub TwinAdderIcon: u32,
    pub ImmortalFlamesIcon: u32,
    pub Unknown0: u8,
    pub Unknown1: u8,
    pub Unknown2: u8,
}
#[derive(Debug, Clone, Default)]
pub struct Frontline03Sheet {
    sheet: Sheet,
}
impl Frontline03Sheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 21usize] = [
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
        let exh = resolver.read_excel_sheet_header("Frontline03")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Frontline03", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<Frontline03Row> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<Frontline03Row> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for Frontline03Sheet {
    type Row = Frontline03Row;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            OvooData: [
                OvooDataElement {
                    EmptyIcon: row.columns[9].into_u32().copied()?,
                    MaelstromIcon: row.columns[12].into_u32().copied()?,
                    TwinAdderIcon: row.columns[15].into_u32().copied()?,
                    ImmortalFlamesIcon: row.columns[18].into_u32().copied()?,
                    Unknown0: row.columns[0].into_u8().copied()?,
                    Unknown1: row.columns[3].into_u8().copied()?,
                    Unknown2: row.columns[6].into_u8().copied()?,
                },
                OvooDataElement {
                    EmptyIcon: row.columns[10].into_u32().copied()?,
                    MaelstromIcon: row.columns[13].into_u32().copied()?,
                    TwinAdderIcon: row.columns[16].into_u32().copied()?,
                    ImmortalFlamesIcon: row.columns[19].into_u32().copied()?,
                    Unknown0: row.columns[1].into_u8().copied()?,
                    Unknown1: row.columns[4].into_u8().copied()?,
                    Unknown2: row.columns[7].into_u8().copied()?,
                },
                OvooDataElement {
                    EmptyIcon: row.columns[11].into_u32().copied()?,
                    MaelstromIcon: row.columns[14].into_u32().copied()?,
                    TwinAdderIcon: row.columns[17].into_u32().copied()?,
                    ImmortalFlamesIcon: row.columns[20].into_u32().copied()?,
                    Unknown0: row.columns[2].into_u8().copied()?,
                    Unknown1: row.columns[5].into_u8().copied()?,
                    Unknown2: row.columns[8].into_u8().copied()?,
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a Frontline03Sheet {
    type Item = (u32, Vec<(u16, Frontline03Row)>);
    type IntoIter = StructuredSheetIterator<'a, Frontline03Sheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, Frontline03Sheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Frontline03Row {
    pub OvooData: [OvooDataElement; 3],
}
