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
pub struct PetMirageSheet {
    sheet: Sheet,
}
impl PetMirageSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 63usize] = [
        ColumnDataType::Float32,
        ColumnDataType::UInt16,
        ColumnDataType::String,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("PetMirage")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "PetMirage", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PetMirageRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PetMirageRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PetMirageSheet {
    type Row = PetMirageRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[2].into_string().cloned()?,
            Unknown0: row.columns[3].into_u16().copied()?,
            Unknown1: row.columns[33].into_u16().copied()?,
            Unknown2: row.columns[48].into_u16().copied()?,
            Unknown3: row.columns[18].into_u8().copied()?,
            Unknown4: row.columns[4].into_u16().copied()?,
            Unknown5: row.columns[34].into_u16().copied()?,
            Unknown6: row.columns[49].into_u16().copied()?,
            Unknown7: row.columns[19].into_u8().copied()?,
            Unknown8: row.columns[5].into_u16().copied()?,
            Unknown9: row.columns[35].into_u16().copied()?,
            Unknown10: row.columns[50].into_u16().copied()?,
            Unknown11: row.columns[20].into_u8().copied()?,
            Unknown12: row.columns[6].into_u16().copied()?,
            Unknown13: row.columns[36].into_u16().copied()?,
            Unknown14: row.columns[51].into_u16().copied()?,
            Unknown15: row.columns[21].into_u8().copied()?,
            Unknown16: row.columns[7].into_u16().copied()?,
            Unknown17: row.columns[37].into_u16().copied()?,
            Unknown18: row.columns[52].into_u16().copied()?,
            Unknown19: row.columns[22].into_u8().copied()?,
            Unknown20: row.columns[8].into_u16().copied()?,
            Unknown21: row.columns[38].into_u16().copied()?,
            Unknown22: row.columns[53].into_u16().copied()?,
            Unknown23: row.columns[23].into_u8().copied()?,
            Unknown24: row.columns[9].into_u16().copied()?,
            Unknown25: row.columns[39].into_u16().copied()?,
            Unknown26: row.columns[54].into_u16().copied()?,
            Unknown27: row.columns[24].into_u8().copied()?,
            Unknown28: row.columns[10].into_u16().copied()?,
            Unknown29: row.columns[40].into_u16().copied()?,
            Unknown30: row.columns[55].into_u16().copied()?,
            Unknown31: row.columns[25].into_u8().copied()?,
            Unknown32: row.columns[11].into_u16().copied()?,
            Unknown33: row.columns[41].into_u16().copied()?,
            Unknown34: row.columns[56].into_u16().copied()?,
            Unknown35: row.columns[26].into_u8().copied()?,
            Unknown36: row.columns[12].into_u16().copied()?,
            Unknown37: row.columns[42].into_u16().copied()?,
            Unknown38: row.columns[57].into_u16().copied()?,
            Unknown39: row.columns[27].into_u8().copied()?,
            Unknown40: row.columns[13].into_u16().copied()?,
            Unknown41: row.columns[43].into_u16().copied()?,
            Unknown42: row.columns[58].into_u16().copied()?,
            Unknown43: row.columns[28].into_u8().copied()?,
            Unknown44: row.columns[14].into_u16().copied()?,
            Unknown45: row.columns[44].into_u16().copied()?,
            Unknown46: row.columns[59].into_u16().copied()?,
            Unknown47: row.columns[29].into_u8().copied()?,
            Unknown48: row.columns[15].into_u16().copied()?,
            Unknown49: row.columns[45].into_u16().copied()?,
            Unknown50: row.columns[60].into_u16().copied()?,
            Unknown51: row.columns[30].into_u8().copied()?,
            Unknown52: row.columns[16].into_u16().copied()?,
            Unknown53: row.columns[46].into_u16().copied()?,
            Unknown54: row.columns[61].into_u16().copied()?,
            Unknown55: row.columns[31].into_u8().copied()?,
            Unknown56: row.columns[17].into_u16().copied()?,
            Unknown57: row.columns[47].into_u16().copied()?,
            Unknown58: row.columns[62].into_u16().copied()?,
            Unknown59: row.columns[32].into_u8().copied()?,
            Scale: row.columns[0].into_f32().copied()?,
            ModelChara: row.columns[1].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PetMirageSheet {
    type Item = (u32, Vec<(u16, PetMirageRow)>);
    type IntoIter = StructuredSheetIterator<'a, PetMirageSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PetMirageSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for PetMirageSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PetMirageRow {
    pub Name: SeString,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub Unknown3: u8,
    pub Unknown4: u16,
    pub Unknown5: u16,
    pub Unknown6: u16,
    pub Unknown7: u8,
    pub Unknown8: u16,
    pub Unknown9: u16,
    pub Unknown10: u16,
    pub Unknown11: u8,
    pub Unknown12: u16,
    pub Unknown13: u16,
    pub Unknown14: u16,
    pub Unknown15: u8,
    pub Unknown16: u16,
    pub Unknown17: u16,
    pub Unknown18: u16,
    pub Unknown19: u8,
    pub Unknown20: u16,
    pub Unknown21: u16,
    pub Unknown22: u16,
    pub Unknown23: u8,
    pub Unknown24: u16,
    pub Unknown25: u16,
    pub Unknown26: u16,
    pub Unknown27: u8,
    pub Unknown28: u16,
    pub Unknown29: u16,
    pub Unknown30: u16,
    pub Unknown31: u8,
    pub Unknown32: u16,
    pub Unknown33: u16,
    pub Unknown34: u16,
    pub Unknown35: u8,
    pub Unknown36: u16,
    pub Unknown37: u16,
    pub Unknown38: u16,
    pub Unknown39: u8,
    pub Unknown40: u16,
    pub Unknown41: u16,
    pub Unknown42: u16,
    pub Unknown43: u8,
    pub Unknown44: u16,
    pub Unknown45: u16,
    pub Unknown46: u16,
    pub Unknown47: u8,
    pub Unknown48: u16,
    pub Unknown49: u16,
    pub Unknown50: u16,
    pub Unknown51: u8,
    pub Unknown52: u16,
    pub Unknown53: u16,
    pub Unknown54: u16,
    pub Unknown55: u8,
    pub Unknown56: u16,
    pub Unknown57: u16,
    pub Unknown58: u16,
    pub Unknown59: u8,
    pub Scale: f32,
    pub ModelChara: u16,
}
