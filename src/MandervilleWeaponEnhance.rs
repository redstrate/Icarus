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
pub struct MandervilleWeaponEnhanceSheet {
    sheet: Sheet,
}
impl MandervilleWeaponEnhanceSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 39920u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MandervilleWeaponEnhance")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "MandervilleWeaponEnhance", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MandervilleWeaponEnhanceRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<MandervilleWeaponEnhanceRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MandervilleWeaponEnhanceSheet {
    type Row = MandervilleWeaponEnhanceRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Materia: [
                row.columns[1].into_u32().copied()?,
                row.columns[4].into_u32().copied()?,
                row.columns[7].into_u32().copied()?,
                row.columns[10].into_u32().copied()?,
            ],
            UpgradeItem: row.columns[13].into_u32().copied()?,
            Image: row.columns[15].into_u32().copied()?,
            UpgradeCost: row.columns[14].into_u16().copied()?,
            Unknown7: row.columns[0].into_u8().copied()?,
            MateriaBigValueIndex: [
                row.columns[2].into_u8().copied()?,
                row.columns[5].into_u8().copied()?,
                row.columns[8].into_u8().copied()?,
                row.columns[11].into_u8().copied()?,
            ],
            MateriaSmallValueIndex: [
                row.columns[3].into_u8().copied()?,
                row.columns[6].into_u8().copied()?,
                row.columns[9].into_u8().copied()?,
                row.columns[12].into_u8().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a MandervilleWeaponEnhanceSheet {
    type Item = (u32, Vec<(u16, MandervilleWeaponEnhanceRow)>);
    type IntoIter = StructuredSheetIterator<'a, MandervilleWeaponEnhanceSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MandervilleWeaponEnhanceSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MandervilleWeaponEnhanceRow {
    pub Materia: [u32; 4],
    pub UpgradeItem: u32,
    pub Image: u32,
    pub UpgradeCost: u16,
    pub Unknown7: u8,
    pub MateriaBigValueIndex: [u8; 4],
    pub MateriaSmallValueIndex: [u8; 4],
}
