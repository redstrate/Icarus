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
pub struct SpotElement {
    pub X: f32,
    pub Y: f32,
    pub Z: f32,
    pub DirH: f32,
    pub DirV: f32,
}
#[derive(Debug, Clone, Default)]
pub struct SpectatorSheet {
    sheet: Sheet,
}
impl SpectatorSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 41usize] = [
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Spectator")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Spectator", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SpectatorRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SpectatorRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SpectatorSheet {
    type Row = SpectatorRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Spot: [
                SpotElement {
                    X: row.columns[0].into_f32().copied()?,
                    Y: row.columns[8].into_f32().copied()?,
                    Z: row.columns[16].into_f32().copied()?,
                    DirH: row.columns[24].into_f32().copied()?,
                    DirV: row.columns[32].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[1].into_f32().copied()?,
                    Y: row.columns[9].into_f32().copied()?,
                    Z: row.columns[17].into_f32().copied()?,
                    DirH: row.columns[25].into_f32().copied()?,
                    DirV: row.columns[33].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[2].into_f32().copied()?,
                    Y: row.columns[10].into_f32().copied()?,
                    Z: row.columns[18].into_f32().copied()?,
                    DirH: row.columns[26].into_f32().copied()?,
                    DirV: row.columns[34].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[3].into_f32().copied()?,
                    Y: row.columns[11].into_f32().copied()?,
                    Z: row.columns[19].into_f32().copied()?,
                    DirH: row.columns[27].into_f32().copied()?,
                    DirV: row.columns[35].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[4].into_f32().copied()?,
                    Y: row.columns[12].into_f32().copied()?,
                    Z: row.columns[20].into_f32().copied()?,
                    DirH: row.columns[28].into_f32().copied()?,
                    DirV: row.columns[36].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[5].into_f32().copied()?,
                    Y: row.columns[13].into_f32().copied()?,
                    Z: row.columns[21].into_f32().copied()?,
                    DirH: row.columns[29].into_f32().copied()?,
                    DirV: row.columns[37].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[6].into_f32().copied()?,
                    Y: row.columns[14].into_f32().copied()?,
                    Z: row.columns[22].into_f32().copied()?,
                    DirH: row.columns[30].into_f32().copied()?,
                    DirV: row.columns[38].into_f32().copied()?,
                },
                SpotElement {
                    X: row.columns[7].into_f32().copied()?,
                    Y: row.columns[15].into_f32().copied()?,
                    Z: row.columns[23].into_f32().copied()?,
                    DirH: row.columns[31].into_f32().copied()?,
                    DirV: row.columns[39].into_f32().copied()?,
                },
            ],
            Unknown40: row.columns[40].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SpectatorSheet {
    type Item = (u32, Vec<(u16, SpectatorRow)>);
    type IntoIter = StructuredSheetIterator<'a, SpectatorSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SpectatorSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SpectatorRow {
    pub Spot: [SpotElement; 8],
    pub Unknown40: u8,
}
