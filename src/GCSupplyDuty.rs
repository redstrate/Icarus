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
pub struct SupplyDataElement {
    pub Item: [i32; 3],
    pub ItemCount: [u8; 3],
}
#[derive(Debug, Clone, Default)]
pub struct GCSupplyDutySheet {
    sheet: Sheet,
}
impl GCSupplyDutySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 66usize] = [
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GCSupplyDuty")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GCSupplyDuty", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GCSupplyDutyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GCSupplyDutyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GCSupplyDutySheet {
    type Row = GCSupplyDutyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            SupplyData: [
                SupplyDataElement {
                    Item: [
                        row.columns[0].into_i32().copied()?,
                        row.columns[2].into_i32().copied()?,
                        row.columns[4].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[1].into_u8().copied()?,
                        row.columns[3].into_u8().copied()?,
                        row.columns[5].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[6].into_i32().copied()?,
                        row.columns[8].into_i32().copied()?,
                        row.columns[10].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[7].into_u8().copied()?,
                        row.columns[9].into_u8().copied()?,
                        row.columns[11].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[12].into_i32().copied()?,
                        row.columns[14].into_i32().copied()?,
                        row.columns[16].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[13].into_u8().copied()?,
                        row.columns[15].into_u8().copied()?,
                        row.columns[17].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[18].into_i32().copied()?,
                        row.columns[20].into_i32().copied()?,
                        row.columns[22].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[19].into_u8().copied()?,
                        row.columns[21].into_u8().copied()?,
                        row.columns[23].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[24].into_i32().copied()?,
                        row.columns[26].into_i32().copied()?,
                        row.columns[28].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[25].into_u8().copied()?,
                        row.columns[27].into_u8().copied()?,
                        row.columns[29].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[30].into_i32().copied()?,
                        row.columns[32].into_i32().copied()?,
                        row.columns[34].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[31].into_u8().copied()?,
                        row.columns[33].into_u8().copied()?,
                        row.columns[35].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[36].into_i32().copied()?,
                        row.columns[38].into_i32().copied()?,
                        row.columns[40].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[37].into_u8().copied()?,
                        row.columns[39].into_u8().copied()?,
                        row.columns[41].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[42].into_i32().copied()?,
                        row.columns[44].into_i32().copied()?,
                        row.columns[46].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[43].into_u8().copied()?,
                        row.columns[45].into_u8().copied()?,
                        row.columns[47].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[48].into_i32().copied()?,
                        row.columns[50].into_i32().copied()?,
                        row.columns[52].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[49].into_u8().copied()?,
                        row.columns[51].into_u8().copied()?,
                        row.columns[53].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[54].into_i32().copied()?,
                        row.columns[56].into_i32().copied()?,
                        row.columns[58].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[55].into_u8().copied()?,
                        row.columns[57].into_u8().copied()?,
                        row.columns[59].into_u8().copied()?,
                    ],
                },
                SupplyDataElement {
                    Item: [
                        row.columns[60].into_i32().copied()?,
                        row.columns[62].into_i32().copied()?,
                        row.columns[64].into_i32().copied()?,
                    ],
                    ItemCount: [
                        row.columns[61].into_u8().copied()?,
                        row.columns[63].into_u8().copied()?,
                        row.columns[65].into_u8().copied()?,
                    ],
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a GCSupplyDutySheet {
    type Item = (u32, Vec<(u16, GCSupplyDutyRow)>);
    type IntoIter = StructuredSheetIterator<'a, GCSupplyDutySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GCSupplyDutySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GCSupplyDutyRow {
    pub SupplyData: [SupplyDataElement; 11],
}
