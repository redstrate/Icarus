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
pub struct Relic3Sheet {
    sheet: Sheet,
}
impl Relic3Sheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 6usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::Int8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Relic3")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Relic3", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<Relic3Row> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<Relic3Row> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for Relic3Sheet {
    type Row = Relic3Row;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ItemAnimus: row.columns[0].into_u32().copied()?,
            ItemScroll: row.columns[1].into_u32().copied()?,
            ItemNovus: row.columns[3].into_u32().copied()?,
            Icon: row.columns[4].into_i32().copied()?,
            MateriaLimit: row.columns[2].into_u8().copied()?,
            Unknown0: row.columns[5].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a Relic3Sheet {
    type Item = (u32, Vec<(u16, Relic3Row)>);
    type IntoIter = StructuredSheetIterator<'a, Relic3Sheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, Relic3Sheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for Relic3Sheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ItemNovus.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Relic3Row {
    pub ItemAnimus: u32,
    pub ItemScroll: u32,
    pub ItemNovus: u32,
    pub Icon: i32,
    pub MateriaLimit: u8,
    pub Unknown0: i8,
}
