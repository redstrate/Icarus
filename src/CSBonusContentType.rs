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
pub struct CSBonusContentTypeSheet {
    sheet: Sheet,
}
impl CSBonusContentTypeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CSBonusContentType")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CSBonusContentType", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CSBonusContentTypeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CSBonusContentTypeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CSBonusContentTypeSheet {
    type Row = CSBonusContentTypeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Dialogue: [
                row.columns[1].into_u32().copied()?,
                row.columns[2].into_u32().copied()?,
                row.columns[3].into_u32().copied()?,
                row.columns[4].into_u32().copied()?,
            ],
            Image: row.columns[5].into_u32().copied()?,
            Level: row.columns[6].into_u32().copied()?,
            UnlockQuest: row.columns[8].into_u32().copied()?,
            UnlockLink: row.columns[9].into_u32().copied()?,
            ContentFinderCondition: row.columns[10].into_u32().copied()?,
            ContentType: row.columns[0].into_u8().copied()?,
            Unknown6: row.columns[7].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CSBonusContentTypeSheet {
    type Item = (u32, Vec<(u16, CSBonusContentTypeRow)>);
    type IntoIter = StructuredSheetIterator<'a, CSBonusContentTypeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CSBonusContentTypeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CSBonusContentTypeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ContentType.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CSBonusContentTypeRow {
    pub Dialogue: [u32; 4],
    pub Image: u32,
    pub Level: u32,
    pub UnlockQuest: u32,
    pub UnlockLink: u32,
    pub ContentFinderCondition: u32,
    pub ContentType: u8,
    pub Unknown6: bool,
}
