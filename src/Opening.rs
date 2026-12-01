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
pub struct VariablesElement {
    pub Name: SeString,
    pub Value: u32,
}
#[derive(Debug, Clone, Default)]
pub struct OpeningSheet {
    sheet: Sheet,
}
impl OpeningSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1245184u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 82usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt32,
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
        let exh = resolver.read_excel_sheet_header("Opening")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Opening", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<OpeningRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<OpeningRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for OpeningSheet {
    type Row = OpeningRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Variables: [
                VariablesElement {
                    Name: row.columns[2].into_string().cloned()?,
                    Value: row.columns[42].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[3].into_string().cloned()?,
                    Value: row.columns[43].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[4].into_string().cloned()?,
                    Value: row.columns[44].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[5].into_string().cloned()?,
                    Value: row.columns[45].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[6].into_string().cloned()?,
                    Value: row.columns[46].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[7].into_string().cloned()?,
                    Value: row.columns[47].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[8].into_string().cloned()?,
                    Value: row.columns[48].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[9].into_string().cloned()?,
                    Value: row.columns[49].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[10].into_string().cloned()?,
                    Value: row.columns[50].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[11].into_string().cloned()?,
                    Value: row.columns[51].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[12].into_string().cloned()?,
                    Value: row.columns[52].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[13].into_string().cloned()?,
                    Value: row.columns[53].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[14].into_string().cloned()?,
                    Value: row.columns[54].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[15].into_string().cloned()?,
                    Value: row.columns[55].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[16].into_string().cloned()?,
                    Value: row.columns[56].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[17].into_string().cloned()?,
                    Value: row.columns[57].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[18].into_string().cloned()?,
                    Value: row.columns[58].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[19].into_string().cloned()?,
                    Value: row.columns[59].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[20].into_string().cloned()?,
                    Value: row.columns[60].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[21].into_string().cloned()?,
                    Value: row.columns[61].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[22].into_string().cloned()?,
                    Value: row.columns[62].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[23].into_string().cloned()?,
                    Value: row.columns[63].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[24].into_string().cloned()?,
                    Value: row.columns[64].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[25].into_string().cloned()?,
                    Value: row.columns[65].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[26].into_string().cloned()?,
                    Value: row.columns[66].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[27].into_string().cloned()?,
                    Value: row.columns[67].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[28].into_string().cloned()?,
                    Value: row.columns[68].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[29].into_string().cloned()?,
                    Value: row.columns[69].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[30].into_string().cloned()?,
                    Value: row.columns[70].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[31].into_string().cloned()?,
                    Value: row.columns[71].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[32].into_string().cloned()?,
                    Value: row.columns[72].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[33].into_string().cloned()?,
                    Value: row.columns[73].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[34].into_string().cloned()?,
                    Value: row.columns[74].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[35].into_string().cloned()?,
                    Value: row.columns[75].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[36].into_string().cloned()?,
                    Value: row.columns[76].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[37].into_string().cloned()?,
                    Value: row.columns[77].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[38].into_string().cloned()?,
                    Value: row.columns[78].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[39].into_string().cloned()?,
                    Value: row.columns[79].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[40].into_string().cloned()?,
                    Value: row.columns[80].into_u32().copied()?,
                },
                VariablesElement {
                    Name: row.columns[41].into_string().cloned()?,
                    Value: row.columns[81].into_u32().copied()?,
                },
            ],
            Name: row.columns[0].into_string().cloned()?,
            Quest: row.columns[1].into_u32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a OpeningSheet {
    type Item = (u32, Vec<(u16, OpeningRow)>);
    type IntoIter = StructuredSheetIterator<'a, OpeningSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, OpeningSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for OpeningSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningRow {
    pub Variables: [VariablesElement; 40],
    pub Name: SeString,
    pub Quest: u32,
}
