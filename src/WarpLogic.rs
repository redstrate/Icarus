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
pub struct WarpParamsElement {
    pub Function: SeString,
    pub Argument: u32,
}
#[derive(Debug, Clone, Default)]
pub struct WarpLogicSheet {
    sheet: Sheet,
}
impl WarpLogicSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 26usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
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
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WarpLogic")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WarpLogic", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WarpLogicRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WarpLogicRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WarpLogicSheet {
    type Row = WarpLogicRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            WarpParams: [
                WarpParamsElement {
                    Function: row.columns[3].into_string().cloned()?,
                    Argument: row.columns[13].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[4].into_string().cloned()?,
                    Argument: row.columns[14].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[5].into_string().cloned()?,
                    Argument: row.columns[15].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[6].into_string().cloned()?,
                    Argument: row.columns[16].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[7].into_string().cloned()?,
                    Argument: row.columns[17].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[8].into_string().cloned()?,
                    Argument: row.columns[18].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[9].into_string().cloned()?,
                    Argument: row.columns[19].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[10].into_string().cloned()?,
                    Argument: row.columns[20].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[11].into_string().cloned()?,
                    Argument: row.columns[21].into_u32().copied()?,
                },
                WarpParamsElement {
                    Function: row.columns[12].into_string().cloned()?,
                    Argument: row.columns[22].into_u32().copied()?,
                },
            ],
            Question: row.columns[23].into_string().cloned()?,
            ResponseYes: row.columns[24].into_string().cloned()?,
            ResponseNo: row.columns[25].into_string().cloned()?,
            WarpName: row.columns[1].into_string().cloned()?,
            Icon: row.columns[0].into_u32().copied()?,
            CanSkipCutscene: row.columns[2].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WarpLogicSheet {
    type Item = (u32, Vec<(u16, WarpLogicRow)>);
    type IntoIter = StructuredSheetIterator<'a, WarpLogicSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WarpLogicSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for WarpLogicSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.WarpName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WarpLogicRow {
    pub WarpParams: [WarpParamsElement; 10],
    pub Question: SeString,
    pub ResponseYes: SeString,
    pub ResponseNo: SeString,
    pub WarpName: SeString,
    pub Icon: u32,
    pub CanSkipCutscene: bool,
}
