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
pub struct OpenContentDataElement {
    pub CandidateName: u32,
    pub Content: u16,
}
#[derive(Debug, Clone, Default)]
pub struct OpenContentSheet {
    sheet: Sheet,
}
impl OpenContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 32usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("OpenContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "OpenContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<OpenContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<OpenContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for OpenContentSheet {
    type Row = OpenContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            OpenContentData: [
                OpenContentDataElement {
                    CandidateName: row.columns[16].into_u32().copied()?,
                    Content: row.columns[0].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[17].into_u32().copied()?,
                    Content: row.columns[1].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[18].into_u32().copied()?,
                    Content: row.columns[2].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[19].into_u32().copied()?,
                    Content: row.columns[3].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[20].into_u32().copied()?,
                    Content: row.columns[4].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[21].into_u32().copied()?,
                    Content: row.columns[5].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[22].into_u32().copied()?,
                    Content: row.columns[6].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[23].into_u32().copied()?,
                    Content: row.columns[7].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[24].into_u32().copied()?,
                    Content: row.columns[8].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[25].into_u32().copied()?,
                    Content: row.columns[9].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[26].into_u32().copied()?,
                    Content: row.columns[10].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[27].into_u32().copied()?,
                    Content: row.columns[11].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[28].into_u32().copied()?,
                    Content: row.columns[12].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[29].into_u32().copied()?,
                    Content: row.columns[13].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[30].into_u32().copied()?,
                    Content: row.columns[14].into_u16().copied()?,
                },
                OpenContentDataElement {
                    CandidateName: row.columns[31].into_u32().copied()?,
                    Content: row.columns[15].into_u16().copied()?,
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a OpenContentSheet {
    type Item = (u32, Vec<(u16, OpenContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, OpenContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, OpenContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OpenContentRow {
    pub OpenContentData: [OpenContentDataElement; 16],
}
