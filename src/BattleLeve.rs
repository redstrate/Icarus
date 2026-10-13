//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Clone, Debug, PartialEq)]
pub struct LeveDataElement {
    pub BNpcName: u32,
    pub ToDoNumberInvolved: u32,
    pub ToDoParam: [u32; 5],
    pub BaseID: i32,
    pub ItemsInvolved: i32,
    pub EnemyLevel: u16,
    pub ItemsInvolvedQty: u8,
    pub ItemDropRate: u8,
    pub NumOfAppearance: [u8; 8],
}
#[derive(Debug, Clone)]
pub struct BattleLeveSheet {
    sheet: Sheet,
}
impl BattleLeveSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 65536u32;
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BattleLeve")?;
        let sheet = resolver.read_excel_sheet(&exh, "BattleLeve", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BattleLeveRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BattleLeveRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BattleLeveSheet {
    type Row = BattleLeveRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Time: [
                row
                    .columns[0]
                    .into_u16()
                    .copied()
                    .expect("Expected column 0 to be a uint16!"),
                row
                    .columns[1]
                    .into_u16()
                    .copied()
                    .expect("Expected column 1 to be a uint16!"),
                row
                    .columns[2]
                    .into_u16()
                    .copied()
                    .expect("Expected column 2 to be a uint16!"),
                row
                    .columns[3]
                    .into_u16()
                    .copied()
                    .expect("Expected column 3 to be a uint16!"),
                row
                    .columns[4]
                    .into_u16()
                    .copied()
                    .expect("Expected column 4 to be a uint16!"),
                row
                    .columns[5]
                    .into_u16()
                    .copied()
                    .expect("Expected column 5 to be a uint16!"),
                row
                    .columns[6]
                    .into_u16()
                    .copied()
                    .expect("Expected column 6 to be a uint16!"),
                row
                    .columns[7]
                    .into_u16()
                    .copied()
                    .expect("Expected column 7 to be a uint16!"),
            ],
            LeveData: [
                LeveDataElement {
                    BNpcName: row
                        .columns[24]
                        .into_u32()
                        .copied()
                        .expect("Expected column 24 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[56]
                        .into_u32()
                        .copied()
                        .expect("Expected column 56 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[64]
                            .into_u32()
                            .copied()
                            .expect("Expected column 64 to be a uint32!"),
                        row
                            .columns[72]
                            .into_u32()
                            .copied()
                            .expect("Expected column 72 to be a uint32!"),
                        row
                            .columns[80]
                            .into_u32()
                            .copied()
                            .expect("Expected column 80 to be a uint32!"),
                        row
                            .columns[88]
                            .into_u32()
                            .copied()
                            .expect("Expected column 88 to be a uint32!"),
                        row
                            .columns[96]
                            .into_u32()
                            .copied()
                            .expect("Expected column 96 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[8]
                        .into_i32()
                        .copied()
                        .expect("Expected column 8 to be a int32!"),
                    ItemsInvolved: row
                        .columns[32]
                        .into_i32()
                        .copied()
                        .expect("Expected column 32 to be a int32!"),
                    EnemyLevel: row
                        .columns[16]
                        .into_u16()
                        .copied()
                        .expect("Expected column 16 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[40]
                        .into_u8()
                        .copied()
                        .expect("Expected column 40 to be a uint8!"),
                    ItemDropRate: row
                        .columns[48]
                        .into_u8()
                        .copied()
                        .expect("Expected column 48 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[104]
                            .into_u8()
                            .copied()
                            .expect("Expected column 104 to be a uint8!"),
                        row
                            .columns[112]
                            .into_u8()
                            .copied()
                            .expect("Expected column 112 to be a uint8!"),
                        row
                            .columns[120]
                            .into_u8()
                            .copied()
                            .expect("Expected column 120 to be a uint8!"),
                        row
                            .columns[128]
                            .into_u8()
                            .copied()
                            .expect("Expected column 128 to be a uint8!"),
                        row
                            .columns[136]
                            .into_u8()
                            .copied()
                            .expect("Expected column 136 to be a uint8!"),
                        row
                            .columns[144]
                            .into_u8()
                            .copied()
                            .expect("Expected column 144 to be a uint8!"),
                        row
                            .columns[152]
                            .into_u8()
                            .copied()
                            .expect("Expected column 152 to be a uint8!"),
                        row
                            .columns[160]
                            .into_u8()
                            .copied()
                            .expect("Expected column 160 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[25]
                        .into_u32()
                        .copied()
                        .expect("Expected column 25 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[57]
                        .into_u32()
                        .copied()
                        .expect("Expected column 57 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[65]
                            .into_u32()
                            .copied()
                            .expect("Expected column 65 to be a uint32!"),
                        row
                            .columns[73]
                            .into_u32()
                            .copied()
                            .expect("Expected column 73 to be a uint32!"),
                        row
                            .columns[81]
                            .into_u32()
                            .copied()
                            .expect("Expected column 81 to be a uint32!"),
                        row
                            .columns[89]
                            .into_u32()
                            .copied()
                            .expect("Expected column 89 to be a uint32!"),
                        row
                            .columns[97]
                            .into_u32()
                            .copied()
                            .expect("Expected column 97 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[9]
                        .into_i32()
                        .copied()
                        .expect("Expected column 9 to be a int32!"),
                    ItemsInvolved: row
                        .columns[33]
                        .into_i32()
                        .copied()
                        .expect("Expected column 33 to be a int32!"),
                    EnemyLevel: row
                        .columns[17]
                        .into_u16()
                        .copied()
                        .expect("Expected column 17 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[41]
                        .into_u8()
                        .copied()
                        .expect("Expected column 41 to be a uint8!"),
                    ItemDropRate: row
                        .columns[49]
                        .into_u8()
                        .copied()
                        .expect("Expected column 49 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[105]
                            .into_u8()
                            .copied()
                            .expect("Expected column 105 to be a uint8!"),
                        row
                            .columns[113]
                            .into_u8()
                            .copied()
                            .expect("Expected column 113 to be a uint8!"),
                        row
                            .columns[121]
                            .into_u8()
                            .copied()
                            .expect("Expected column 121 to be a uint8!"),
                        row
                            .columns[129]
                            .into_u8()
                            .copied()
                            .expect("Expected column 129 to be a uint8!"),
                        row
                            .columns[137]
                            .into_u8()
                            .copied()
                            .expect("Expected column 137 to be a uint8!"),
                        row
                            .columns[145]
                            .into_u8()
                            .copied()
                            .expect("Expected column 145 to be a uint8!"),
                        row
                            .columns[153]
                            .into_u8()
                            .copied()
                            .expect("Expected column 153 to be a uint8!"),
                        row
                            .columns[161]
                            .into_u8()
                            .copied()
                            .expect("Expected column 161 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[26]
                        .into_u32()
                        .copied()
                        .expect("Expected column 26 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[58]
                        .into_u32()
                        .copied()
                        .expect("Expected column 58 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[66]
                            .into_u32()
                            .copied()
                            .expect("Expected column 66 to be a uint32!"),
                        row
                            .columns[74]
                            .into_u32()
                            .copied()
                            .expect("Expected column 74 to be a uint32!"),
                        row
                            .columns[82]
                            .into_u32()
                            .copied()
                            .expect("Expected column 82 to be a uint32!"),
                        row
                            .columns[90]
                            .into_u32()
                            .copied()
                            .expect("Expected column 90 to be a uint32!"),
                        row
                            .columns[98]
                            .into_u32()
                            .copied()
                            .expect("Expected column 98 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[10]
                        .into_i32()
                        .copied()
                        .expect("Expected column 10 to be a int32!"),
                    ItemsInvolved: row
                        .columns[34]
                        .into_i32()
                        .copied()
                        .expect("Expected column 34 to be a int32!"),
                    EnemyLevel: row
                        .columns[18]
                        .into_u16()
                        .copied()
                        .expect("Expected column 18 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[42]
                        .into_u8()
                        .copied()
                        .expect("Expected column 42 to be a uint8!"),
                    ItemDropRate: row
                        .columns[50]
                        .into_u8()
                        .copied()
                        .expect("Expected column 50 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[106]
                            .into_u8()
                            .copied()
                            .expect("Expected column 106 to be a uint8!"),
                        row
                            .columns[114]
                            .into_u8()
                            .copied()
                            .expect("Expected column 114 to be a uint8!"),
                        row
                            .columns[122]
                            .into_u8()
                            .copied()
                            .expect("Expected column 122 to be a uint8!"),
                        row
                            .columns[130]
                            .into_u8()
                            .copied()
                            .expect("Expected column 130 to be a uint8!"),
                        row
                            .columns[138]
                            .into_u8()
                            .copied()
                            .expect("Expected column 138 to be a uint8!"),
                        row
                            .columns[146]
                            .into_u8()
                            .copied()
                            .expect("Expected column 146 to be a uint8!"),
                        row
                            .columns[154]
                            .into_u8()
                            .copied()
                            .expect("Expected column 154 to be a uint8!"),
                        row
                            .columns[162]
                            .into_u8()
                            .copied()
                            .expect("Expected column 162 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[27]
                        .into_u32()
                        .copied()
                        .expect("Expected column 27 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[59]
                        .into_u32()
                        .copied()
                        .expect("Expected column 59 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[67]
                            .into_u32()
                            .copied()
                            .expect("Expected column 67 to be a uint32!"),
                        row
                            .columns[75]
                            .into_u32()
                            .copied()
                            .expect("Expected column 75 to be a uint32!"),
                        row
                            .columns[83]
                            .into_u32()
                            .copied()
                            .expect("Expected column 83 to be a uint32!"),
                        row
                            .columns[91]
                            .into_u32()
                            .copied()
                            .expect("Expected column 91 to be a uint32!"),
                        row
                            .columns[99]
                            .into_u32()
                            .copied()
                            .expect("Expected column 99 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[11]
                        .into_i32()
                        .copied()
                        .expect("Expected column 11 to be a int32!"),
                    ItemsInvolved: row
                        .columns[35]
                        .into_i32()
                        .copied()
                        .expect("Expected column 35 to be a int32!"),
                    EnemyLevel: row
                        .columns[19]
                        .into_u16()
                        .copied()
                        .expect("Expected column 19 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[43]
                        .into_u8()
                        .copied()
                        .expect("Expected column 43 to be a uint8!"),
                    ItemDropRate: row
                        .columns[51]
                        .into_u8()
                        .copied()
                        .expect("Expected column 51 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[107]
                            .into_u8()
                            .copied()
                            .expect("Expected column 107 to be a uint8!"),
                        row
                            .columns[115]
                            .into_u8()
                            .copied()
                            .expect("Expected column 115 to be a uint8!"),
                        row
                            .columns[123]
                            .into_u8()
                            .copied()
                            .expect("Expected column 123 to be a uint8!"),
                        row
                            .columns[131]
                            .into_u8()
                            .copied()
                            .expect("Expected column 131 to be a uint8!"),
                        row
                            .columns[139]
                            .into_u8()
                            .copied()
                            .expect("Expected column 139 to be a uint8!"),
                        row
                            .columns[147]
                            .into_u8()
                            .copied()
                            .expect("Expected column 147 to be a uint8!"),
                        row
                            .columns[155]
                            .into_u8()
                            .copied()
                            .expect("Expected column 155 to be a uint8!"),
                        row
                            .columns[163]
                            .into_u8()
                            .copied()
                            .expect("Expected column 163 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[28]
                        .into_u32()
                        .copied()
                        .expect("Expected column 28 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[60]
                        .into_u32()
                        .copied()
                        .expect("Expected column 60 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[68]
                            .into_u32()
                            .copied()
                            .expect("Expected column 68 to be a uint32!"),
                        row
                            .columns[76]
                            .into_u32()
                            .copied()
                            .expect("Expected column 76 to be a uint32!"),
                        row
                            .columns[84]
                            .into_u32()
                            .copied()
                            .expect("Expected column 84 to be a uint32!"),
                        row
                            .columns[92]
                            .into_u32()
                            .copied()
                            .expect("Expected column 92 to be a uint32!"),
                        row
                            .columns[100]
                            .into_u32()
                            .copied()
                            .expect("Expected column 100 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[12]
                        .into_i32()
                        .copied()
                        .expect("Expected column 12 to be a int32!"),
                    ItemsInvolved: row
                        .columns[36]
                        .into_i32()
                        .copied()
                        .expect("Expected column 36 to be a int32!"),
                    EnemyLevel: row
                        .columns[20]
                        .into_u16()
                        .copied()
                        .expect("Expected column 20 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[44]
                        .into_u8()
                        .copied()
                        .expect("Expected column 44 to be a uint8!"),
                    ItemDropRate: row
                        .columns[52]
                        .into_u8()
                        .copied()
                        .expect("Expected column 52 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[108]
                            .into_u8()
                            .copied()
                            .expect("Expected column 108 to be a uint8!"),
                        row
                            .columns[116]
                            .into_u8()
                            .copied()
                            .expect("Expected column 116 to be a uint8!"),
                        row
                            .columns[124]
                            .into_u8()
                            .copied()
                            .expect("Expected column 124 to be a uint8!"),
                        row
                            .columns[132]
                            .into_u8()
                            .copied()
                            .expect("Expected column 132 to be a uint8!"),
                        row
                            .columns[140]
                            .into_u8()
                            .copied()
                            .expect("Expected column 140 to be a uint8!"),
                        row
                            .columns[148]
                            .into_u8()
                            .copied()
                            .expect("Expected column 148 to be a uint8!"),
                        row
                            .columns[156]
                            .into_u8()
                            .copied()
                            .expect("Expected column 156 to be a uint8!"),
                        row
                            .columns[164]
                            .into_u8()
                            .copied()
                            .expect("Expected column 164 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[29]
                        .into_u32()
                        .copied()
                        .expect("Expected column 29 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[61]
                        .into_u32()
                        .copied()
                        .expect("Expected column 61 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[69]
                            .into_u32()
                            .copied()
                            .expect("Expected column 69 to be a uint32!"),
                        row
                            .columns[77]
                            .into_u32()
                            .copied()
                            .expect("Expected column 77 to be a uint32!"),
                        row
                            .columns[85]
                            .into_u32()
                            .copied()
                            .expect("Expected column 85 to be a uint32!"),
                        row
                            .columns[93]
                            .into_u32()
                            .copied()
                            .expect("Expected column 93 to be a uint32!"),
                        row
                            .columns[101]
                            .into_u32()
                            .copied()
                            .expect("Expected column 101 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[13]
                        .into_i32()
                        .copied()
                        .expect("Expected column 13 to be a int32!"),
                    ItemsInvolved: row
                        .columns[37]
                        .into_i32()
                        .copied()
                        .expect("Expected column 37 to be a int32!"),
                    EnemyLevel: row
                        .columns[21]
                        .into_u16()
                        .copied()
                        .expect("Expected column 21 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[45]
                        .into_u8()
                        .copied()
                        .expect("Expected column 45 to be a uint8!"),
                    ItemDropRate: row
                        .columns[53]
                        .into_u8()
                        .copied()
                        .expect("Expected column 53 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[109]
                            .into_u8()
                            .copied()
                            .expect("Expected column 109 to be a uint8!"),
                        row
                            .columns[117]
                            .into_u8()
                            .copied()
                            .expect("Expected column 117 to be a uint8!"),
                        row
                            .columns[125]
                            .into_u8()
                            .copied()
                            .expect("Expected column 125 to be a uint8!"),
                        row
                            .columns[133]
                            .into_u8()
                            .copied()
                            .expect("Expected column 133 to be a uint8!"),
                        row
                            .columns[141]
                            .into_u8()
                            .copied()
                            .expect("Expected column 141 to be a uint8!"),
                        row
                            .columns[149]
                            .into_u8()
                            .copied()
                            .expect("Expected column 149 to be a uint8!"),
                        row
                            .columns[157]
                            .into_u8()
                            .copied()
                            .expect("Expected column 157 to be a uint8!"),
                        row
                            .columns[165]
                            .into_u8()
                            .copied()
                            .expect("Expected column 165 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[30]
                        .into_u32()
                        .copied()
                        .expect("Expected column 30 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[62]
                        .into_u32()
                        .copied()
                        .expect("Expected column 62 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[70]
                            .into_u32()
                            .copied()
                            .expect("Expected column 70 to be a uint32!"),
                        row
                            .columns[78]
                            .into_u32()
                            .copied()
                            .expect("Expected column 78 to be a uint32!"),
                        row
                            .columns[86]
                            .into_u32()
                            .copied()
                            .expect("Expected column 86 to be a uint32!"),
                        row
                            .columns[94]
                            .into_u32()
                            .copied()
                            .expect("Expected column 94 to be a uint32!"),
                        row
                            .columns[102]
                            .into_u32()
                            .copied()
                            .expect("Expected column 102 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[14]
                        .into_i32()
                        .copied()
                        .expect("Expected column 14 to be a int32!"),
                    ItemsInvolved: row
                        .columns[38]
                        .into_i32()
                        .copied()
                        .expect("Expected column 38 to be a int32!"),
                    EnemyLevel: row
                        .columns[22]
                        .into_u16()
                        .copied()
                        .expect("Expected column 22 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[46]
                        .into_u8()
                        .copied()
                        .expect("Expected column 46 to be a uint8!"),
                    ItemDropRate: row
                        .columns[54]
                        .into_u8()
                        .copied()
                        .expect("Expected column 54 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[110]
                            .into_u8()
                            .copied()
                            .expect("Expected column 110 to be a uint8!"),
                        row
                            .columns[118]
                            .into_u8()
                            .copied()
                            .expect("Expected column 118 to be a uint8!"),
                        row
                            .columns[126]
                            .into_u8()
                            .copied()
                            .expect("Expected column 126 to be a uint8!"),
                        row
                            .columns[134]
                            .into_u8()
                            .copied()
                            .expect("Expected column 134 to be a uint8!"),
                        row
                            .columns[142]
                            .into_u8()
                            .copied()
                            .expect("Expected column 142 to be a uint8!"),
                        row
                            .columns[150]
                            .into_u8()
                            .copied()
                            .expect("Expected column 150 to be a uint8!"),
                        row
                            .columns[158]
                            .into_u8()
                            .copied()
                            .expect("Expected column 158 to be a uint8!"),
                        row
                            .columns[166]
                            .into_u8()
                            .copied()
                            .expect("Expected column 166 to be a uint8!"),
                    ],
                },
                LeveDataElement {
                    BNpcName: row
                        .columns[31]
                        .into_u32()
                        .copied()
                        .expect("Expected column 31 to be a uint32!"),
                    ToDoNumberInvolved: row
                        .columns[63]
                        .into_u32()
                        .copied()
                        .expect("Expected column 63 to be a uint32!"),
                    ToDoParam: [
                        row
                            .columns[71]
                            .into_u32()
                            .copied()
                            .expect("Expected column 71 to be a uint32!"),
                        row
                            .columns[79]
                            .into_u32()
                            .copied()
                            .expect("Expected column 79 to be a uint32!"),
                        row
                            .columns[87]
                            .into_u32()
                            .copied()
                            .expect("Expected column 87 to be a uint32!"),
                        row
                            .columns[95]
                            .into_u32()
                            .copied()
                            .expect("Expected column 95 to be a uint32!"),
                        row
                            .columns[103]
                            .into_u32()
                            .copied()
                            .expect("Expected column 103 to be a uint32!"),
                    ],
                    BaseID: row
                        .columns[15]
                        .into_i32()
                        .copied()
                        .expect("Expected column 15 to be a int32!"),
                    ItemsInvolved: row
                        .columns[39]
                        .into_i32()
                        .copied()
                        .expect("Expected column 39 to be a int32!"),
                    EnemyLevel: row
                        .columns[23]
                        .into_u16()
                        .copied()
                        .expect("Expected column 23 to be a uint16!"),
                    ItemsInvolvedQty: row
                        .columns[47]
                        .into_u8()
                        .copied()
                        .expect("Expected column 47 to be a uint8!"),
                    ItemDropRate: row
                        .columns[55]
                        .into_u8()
                        .copied()
                        .expect("Expected column 55 to be a uint8!"),
                    NumOfAppearance: [
                        row
                            .columns[111]
                            .into_u8()
                            .copied()
                            .expect("Expected column 111 to be a uint8!"),
                        row
                            .columns[119]
                            .into_u8()
                            .copied()
                            .expect("Expected column 119 to be a uint8!"),
                        row
                            .columns[127]
                            .into_u8()
                            .copied()
                            .expect("Expected column 127 to be a uint8!"),
                        row
                            .columns[135]
                            .into_u8()
                            .copied()
                            .expect("Expected column 135 to be a uint8!"),
                        row
                            .columns[143]
                            .into_u8()
                            .copied()
                            .expect("Expected column 143 to be a uint8!"),
                        row
                            .columns[151]
                            .into_u8()
                            .copied()
                            .expect("Expected column 151 to be a uint8!"),
                        row
                            .columns[159]
                            .into_u8()
                            .copied()
                            .expect("Expected column 159 to be a uint8!"),
                        row
                            .columns[167]
                            .into_u8()
                            .copied()
                            .expect("Expected column 167 to be a uint8!"),
                    ],
                },
            ],
            ToDoSequence: [
                row
                    .columns[168]
                    .into_u8()
                    .copied()
                    .expect("Expected column 168 to be a uint8!"),
                row
                    .columns[169]
                    .into_u8()
                    .copied()
                    .expect("Expected column 169 to be a uint8!"),
                row
                    .columns[170]
                    .into_u8()
                    .copied()
                    .expect("Expected column 170 to be a uint8!"),
                row
                    .columns[171]
                    .into_u8()
                    .copied()
                    .expect("Expected column 171 to be a uint8!"),
                row
                    .columns[172]
                    .into_u8()
                    .copied()
                    .expect("Expected column 172 to be a uint8!"),
                row
                    .columns[173]
                    .into_u8()
                    .copied()
                    .expect("Expected column 173 to be a uint8!"),
                row
                    .columns[174]
                    .into_u8()
                    .copied()
                    .expect("Expected column 174 to be a uint8!"),
                row
                    .columns[175]
                    .into_u8()
                    .copied()
                    .expect("Expected column 175 to be a uint8!"),
            ],
            Rule: row
                .columns[176]
                .into_i32()
                .copied()
                .expect("Expected column 176 to be a int32!"),
            Objectives: [
                row
                    .columns[178]
                    .into_u16()
                    .copied()
                    .expect("Expected column 178 to be a uint16!"),
                row
                    .columns[179]
                    .into_u16()
                    .copied()
                    .expect("Expected column 179 to be a uint16!"),
                row
                    .columns[180]
                    .into_u16()
                    .copied()
                    .expect("Expected column 180 to be a uint16!"),
            ],
            Help: [
                row
                    .columns[181]
                    .into_u16()
                    .copied()
                    .expect("Expected column 181 to be a uint16!"),
                row
                    .columns[182]
                    .into_u16()
                    .copied()
                    .expect("Expected column 182 to be a uint16!"),
            ],
            Variant: row
                .columns[177]
                .into_u8()
                .copied()
                .expect("Expected column 177 to be a uint8!"),
        })
    }
}
impl<'a> IntoIterator for &'a BattleLeveSheet {
    type Item = (u32, Vec<(u16, BattleLeveRow)>);
    type IntoIter = StructuredSheetIterator<'a, BattleLeveSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BattleLeveSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BattleLeveRow {
    ///""
    pub Time: [u16; 8],
    ///""
    pub LeveData: [LeveDataElement; 8],
    ///""
    pub ToDoSequence: [u8; 8],
    ///""
    pub Rule: i32,
    ///""
    pub Objectives: [u16; 3],
    ///""
    pub Help: [u16; 2],
    ///""
    pub Variant: u8,
}
