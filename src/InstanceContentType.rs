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
pub struct InstanceContentTypeSheet {
    sheet: Sheet,
}
impl InstanceContentTypeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("InstanceContentType")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "InstanceContentType", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<InstanceContentTypeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<InstanceContentTypeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for InstanceContentTypeSheet {
    type Row = InstanceContentTypeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            StartLogMessage: row.columns[3].into_u32().copied()?,
            LookupIndex: row.columns[1].into_u8().copied()?,
            Unknown2: row.columns[0].into_bool().copied()?,
            Unknown3: row.columns[2].into_bool().copied()?,
            Unknown4: row.columns[4].into_bool().copied()?,
            Unknown5: row.columns[5].into_bool().copied()?,
            Unknown6: row.columns[6].into_bool().copied()?,
            SupportsPartyMemberPortraits: row.columns[7].into_bool().copied()?,
            Unknown8: row.columns[8].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a InstanceContentTypeSheet {
    type Item = (u32, Vec<(u16, InstanceContentTypeRow)>);
    type IntoIter = StructuredSheetIterator<'a, InstanceContentTypeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, InstanceContentTypeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceContentTypeRow {
    pub StartLogMessage: u32,
    ///"Used for certain duties. If not 0, then the client reads from a special unlock/completed array in PlayerState."
    pub LookupIndex: u8,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub Unknown6: bool,
    pub SupportsPartyMemberPortraits: bool,
    pub Unknown8: bool,
}
