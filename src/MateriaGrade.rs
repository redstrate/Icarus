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
pub struct MateriaGradeSheet {
    sheet: Sheet,
}
impl MateriaGradeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MateriaGrade")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MateriaGrade", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MateriaGradeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MateriaGradeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MateriaGradeSheet {
    type Row = MateriaGradeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            MeldFee: row.columns[1].into_u16().copied()?,
            ReturnRate: row.columns[0].into_u8().copied()?,
            OvermeldNQPercent: [
                row.columns[2].into_u8().copied()?,
                row.columns[3].into_u8().copied()?,
                row.columns[4].into_u8().copied()?,
                row.columns[5].into_u8().copied()?,
            ],
            OvermeldHQPercent: [
                row.columns[6].into_u8().copied()?,
                row.columns[7].into_u8().copied()?,
                row.columns[8].into_u8().copied()?,
                row.columns[9].into_u8().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a MateriaGradeSheet {
    type Item = (u32, Vec<(u16, MateriaGradeRow)>);
    type IntoIter = StructuredSheetIterator<'a, MateriaGradeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MateriaGradeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MateriaGradeRow {
    pub MeldFee: u16,
    pub ReturnRate: u8,
    pub OvermeldNQPercent: [u8; 4],
    pub OvermeldHQPercent: [u8; 4],
}
