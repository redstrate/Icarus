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
pub struct EventParametersElement {
    pub Gesture: u32,
    pub LipSync: i32,
    pub Facial: i32,
    pub Shape: i32,
    pub Turn: u8,
    pub WidgetType: u8,
    pub IsAutoShake: bool,
}
#[derive(Debug, Clone, Default)]
pub struct FateEventSheet {
    sheet: Sheet,
}
impl FateEventSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 64usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("FateEvent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "FateEvent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<FateEventRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<FateEventRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for FateEventSheet {
    type Row = FateEventRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            EventParameters: [
                EventParametersElement {
                    Gesture: row.columns[8].into_u32().copied()?,
                    LipSync: row.columns[16].into_i32().copied()?,
                    Facial: row.columns[24].into_i32().copied()?,
                    Shape: row.columns[32].into_i32().copied()?,
                    Turn: row.columns[0].into_u8().copied()?,
                    WidgetType: row.columns[48].into_u8().copied()?,
                    IsAutoShake: row.columns[40].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[9].into_u32().copied()?,
                    LipSync: row.columns[17].into_i32().copied()?,
                    Facial: row.columns[25].into_i32().copied()?,
                    Shape: row.columns[33].into_i32().copied()?,
                    Turn: row.columns[1].into_u8().copied()?,
                    WidgetType: row.columns[49].into_u8().copied()?,
                    IsAutoShake: row.columns[41].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[10].into_u32().copied()?,
                    LipSync: row.columns[18].into_i32().copied()?,
                    Facial: row.columns[26].into_i32().copied()?,
                    Shape: row.columns[34].into_i32().copied()?,
                    Turn: row.columns[2].into_u8().copied()?,
                    WidgetType: row.columns[50].into_u8().copied()?,
                    IsAutoShake: row.columns[42].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[11].into_u32().copied()?,
                    LipSync: row.columns[19].into_i32().copied()?,
                    Facial: row.columns[27].into_i32().copied()?,
                    Shape: row.columns[35].into_i32().copied()?,
                    Turn: row.columns[3].into_u8().copied()?,
                    WidgetType: row.columns[51].into_u8().copied()?,
                    IsAutoShake: row.columns[43].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[12].into_u32().copied()?,
                    LipSync: row.columns[20].into_i32().copied()?,
                    Facial: row.columns[28].into_i32().copied()?,
                    Shape: row.columns[36].into_i32().copied()?,
                    Turn: row.columns[4].into_u8().copied()?,
                    WidgetType: row.columns[52].into_u8().copied()?,
                    IsAutoShake: row.columns[44].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[13].into_u32().copied()?,
                    LipSync: row.columns[21].into_i32().copied()?,
                    Facial: row.columns[29].into_i32().copied()?,
                    Shape: row.columns[37].into_i32().copied()?,
                    Turn: row.columns[5].into_u8().copied()?,
                    WidgetType: row.columns[53].into_u8().copied()?,
                    IsAutoShake: row.columns[45].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[14].into_u32().copied()?,
                    LipSync: row.columns[22].into_i32().copied()?,
                    Facial: row.columns[30].into_i32().copied()?,
                    Shape: row.columns[38].into_i32().copied()?,
                    Turn: row.columns[6].into_u8().copied()?,
                    WidgetType: row.columns[54].into_u8().copied()?,
                    IsAutoShake: row.columns[46].into_bool().copied()?,
                },
                EventParametersElement {
                    Gesture: row.columns[15].into_u32().copied()?,
                    LipSync: row.columns[23].into_i32().copied()?,
                    Facial: row.columns[31].into_i32().copied()?,
                    Shape: row.columns[39].into_i32().copied()?,
                    Turn: row.columns[7].into_u8().copied()?,
                    WidgetType: row.columns[55].into_u8().copied()?,
                    IsAutoShake: row.columns[47].into_bool().copied()?,
                },
            ],
            Text: [
                row.columns[56].into_string().cloned()?,
                row.columns[57].into_string().cloned()?,
                row.columns[58].into_string().cloned()?,
                row.columns[59].into_string().cloned()?,
                row.columns[60].into_string().cloned()?,
                row.columns[61].into_string().cloned()?,
                row.columns[62].into_string().cloned()?,
                row.columns[63].into_string().cloned()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a FateEventSheet {
    type Item = (u32, Vec<(u16, FateEventRow)>);
    type IntoIter = StructuredSheetIterator<'a, FateEventSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, FateEventSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FateEventRow {
    pub EventParameters: [EventParametersElement; 8],
    pub Text: [SeString; 8],
}
