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
pub struct QuestRedoParamElement {
    pub Quest: u32,
    pub UnknownParam: u8,
}
#[derive(Debug, Clone, Default)]
pub struct QuestRedoSheet {
    sheet: Sheet,
}
impl QuestRedoSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 68usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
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
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("QuestRedo")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "QuestRedo", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<QuestRedoRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<QuestRedoRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for QuestRedoSheet {
    type Row = QuestRedoRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            QuestRedoParam: [
                QuestRedoParamElement {
                    Quest: row.columns[4].into_u32().copied()?,
                    UnknownParam: row.columns[36].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[5].into_u32().copied()?,
                    UnknownParam: row.columns[37].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[6].into_u32().copied()?,
                    UnknownParam: row.columns[38].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[7].into_u32().copied()?,
                    UnknownParam: row.columns[39].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[8].into_u32().copied()?,
                    UnknownParam: row.columns[40].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[9].into_u32().copied()?,
                    UnknownParam: row.columns[41].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[10].into_u32().copied()?,
                    UnknownParam: row.columns[42].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[11].into_u32().copied()?,
                    UnknownParam: row.columns[43].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[12].into_u32().copied()?,
                    UnknownParam: row.columns[44].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[13].into_u32().copied()?,
                    UnknownParam: row.columns[45].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[14].into_u32().copied()?,
                    UnknownParam: row.columns[46].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[15].into_u32().copied()?,
                    UnknownParam: row.columns[47].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[16].into_u32().copied()?,
                    UnknownParam: row.columns[48].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[17].into_u32().copied()?,
                    UnknownParam: row.columns[49].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[18].into_u32().copied()?,
                    UnknownParam: row.columns[50].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[19].into_u32().copied()?,
                    UnknownParam: row.columns[51].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[20].into_u32().copied()?,
                    UnknownParam: row.columns[52].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[21].into_u32().copied()?,
                    UnknownParam: row.columns[53].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[22].into_u32().copied()?,
                    UnknownParam: row.columns[54].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[23].into_u32().copied()?,
                    UnknownParam: row.columns[55].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[24].into_u32().copied()?,
                    UnknownParam: row.columns[56].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[25].into_u32().copied()?,
                    UnknownParam: row.columns[57].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[26].into_u32().copied()?,
                    UnknownParam: row.columns[58].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[27].into_u32().copied()?,
                    UnknownParam: row.columns[59].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[28].into_u32().copied()?,
                    UnknownParam: row.columns[60].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[29].into_u32().copied()?,
                    UnknownParam: row.columns[61].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[30].into_u32().copied()?,
                    UnknownParam: row.columns[62].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[31].into_u32().copied()?,
                    UnknownParam: row.columns[63].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[32].into_u32().copied()?,
                    UnknownParam: row.columns[64].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[33].into_u32().copied()?,
                    UnknownParam: row.columns[65].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[34].into_u32().copied()?,
                    UnknownParam: row.columns[66].into_u8().copied()?,
                },
                QuestRedoParamElement {
                    Quest: row.columns[35].into_u32().copied()?,
                    UnknownParam: row.columns[67].into_u8().copied()?,
                },
            ],
            FinalQuest: row.columns[0].into_u32().copied()?,
            Unknown0: row.columns[1].into_u32().copied()?,
            Chapter: row.columns[3].into_u16().copied()?,
            Unknown1: row.columns[2].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a QuestRedoSheet {
    type Item = (u32, Vec<(u16, QuestRedoRow)>);
    type IntoIter = StructuredSheetIterator<'a, QuestRedoSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, QuestRedoSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for QuestRedoSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.FinalQuest.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestRedoRow {
    pub QuestRedoParam: [QuestRedoParamElement; 32],
    pub FinalQuest: u32,
    pub Unknown0: u32,
    pub Chapter: u16,
    pub Unknown1: u8,
}
