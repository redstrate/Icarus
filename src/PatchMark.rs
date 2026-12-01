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
pub struct PatchMarkSheet {
    sheet: Sheet,
}
impl PatchMarkSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("PatchMark")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "PatchMark", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PatchMarkRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PatchMarkRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PatchMarkSheet {
    type Row = PatchMarkRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Requirement: row.columns[4].into_u32().copied()?,
            MarkID: row.columns[5].into_u32().copied()?,
            SubCategory: row.columns[2].into_u16().copied()?,
            Unknown1: row.columns[7].into_u16().copied()?,
            SubCategoryType: row.columns[1].into_u8().copied()?,
            RequirementType: row.columns[3].into_u8().copied()?,
            Version: row.columns[6].into_u8().copied()?,
            Category: row.columns[0].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PatchMarkSheet {
    type Item = (u32, Vec<(u16, PatchMarkRow)>);
    type IntoIter = StructuredSheetIterator<'a, PatchMarkSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PatchMarkSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PatchMarkRow {
    pub Requirement: u32,
    pub MarkID: u32,
    pub SubCategory: u16,
    pub Unknown1: u16,
    pub SubCategoryType: u8,
    ///"1 = Some Housing Permission 1\n /// 2 = Some Housing Permission 2\n /// 3 = Quest\n /// 4 = UnlockLink\n /// 5 = InstanceContent 50001 unlocked, but 50003 not\n /// 6 = LocalPlayer has a FreeCompanyTag\n /// "
    pub RequirementType: u8,
    pub Version: u8,
    pub Category: i8,
}
