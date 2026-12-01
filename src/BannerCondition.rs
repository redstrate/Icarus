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
pub struct BannerConditionSheet {
    sheet: Sheet,
}
impl BannerConditionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BannerCondition")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BannerCondition", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BannerConditionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BannerConditionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BannerConditionSheet {
    type Row = BannerConditionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            UnlockCriteria1: [
                row.columns[1].into_u32().copied()?,
                row.columns[2].into_u32().copied()?,
            ],
            UnlockCriteria2: row.columns[4].into_u32().copied()?,
            UnlockCriteria3: row.columns[5].into_u32().copied()?,
            UnlockCriteria4: row.columns[6].into_u32().copied()?,
            Unknown1: row.columns[7].into_u32().copied()?,
            Prerequisite: row.columns[9].into_u32().copied()?,
            UnlockType1: row.columns[0].into_u8().copied()?,
            UnlockType2: row.columns[3].into_u8().copied()?,
            PrerequisiteType: row.columns[8].into_u8().copied()?,
            UnlockHint: row.columns[10].into_u8().copied()?,
            Unknown0: row.columns[11].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BannerConditionSheet {
    type Item = (u32, Vec<(u16, BannerConditionRow)>);
    type IntoIter = StructuredSheetIterator<'a, BannerConditionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BannerConditionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BannerConditionRow {
    pub UnlockCriteria1: [u32; 2],
    pub UnlockCriteria2: u32,
    pub UnlockCriteria3: u32,
    pub UnlockCriteria4: u32,
    pub Unknown1: u32,
    pub Prerequisite: u32,
    pub UnlockType1: u8,
    pub UnlockType2: u8,
    pub PrerequisiteType: u8,
    pub UnlockHint: u8,
    pub Unknown0: bool,
}
