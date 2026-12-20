# Записи 635001–636000

[По модулям](README.md) · [Предыдущий том](symbols-0635.md) · [Следующий том](symbols-0637.md)

<a id="sym-635001"></a>

## FCodecV1Decoder::FCodecV1Decoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 288 · function

```
FCodecV1Decoder::FCodecV1Decoder()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-635002"></a>

## FCodecV1Decoder::InitLUT

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 290 · prototype

```
void FCodecV1Decoder::InitLUT()
```

[Разбор связанной реализации](symbols-0635.md#sym-634963)

<a id="sym-635003"></a>

## FCodecV1Decoder::DecodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 298 · prototype

```
bool FCodecV1Decoder::DecodeFrameData(FBufferReader & Reader,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0635.md#sym-634964)

Комментарий исходника

```
Read a frame's bit stream and decode the frame

@param Reader - Reader holding the frame's bit stream
@param OutMeshData - Decoded mesh
```

<a id="sym-635004"></a>

## FCodecV1Decoder::DecodeIndexStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 302 · prototype

```
void FCodecV1Decoder::DecodeIndexStream(FHuffmanBitStreamReader & Reader,uint32 * Stream,uint64 ElementOffset,uint32 ElementCount)
```

[Разбор связанной реализации](symbols-0635.md#sym-634955)

Комментарий исходника

```
Decode a buffer of vertex indices from abitstream
```

<a id="sym-635005"></a>

## FCodecV1Decoder::DecodePositionStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 304 · prototype

```
void FCodecV1Decoder::DecodePositionStream(FHuffmanBitStreamReader & Reader,FVector3f * VertexStream,uint64 VertexElementOffset,uint32 VertexElementCount)
```

[Разбор связанной реализации](symbols-0635.md#sym-634960)

Комментарий исходника

```
Decode a buffer of vertex positions from a bitstream
```

<a id="sym-635006"></a>

## FCodecV1Decoder::DecodeColorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 306 · prototype

```
void FCodecV1Decoder::DecodeColorStream(FHuffmanBitStreamReader & Reader,FColor * Stream,uint64 ElementOffset,uint32 ElementCount)
```

[Разбор связанной реализации](symbols-0635.md#sym-634959)

Комментарий исходника

```
Decode a buffer of vertex colors from a bitstream
```

<a id="sym-635007"></a>

## FCodecV1Decoder::DecodeNormalStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 308 · prototype

```
void FCodecV1Decoder::DecodeNormalStream(FHuffmanBitStreamReader & Reader,FPackedNormal * Stream,uint64 ElementOffset,uint32 ElementCount,FHuffmanDecodeTable & Table)
```

[Разбор связанной реализации](symbols-0635.md#sym-634958)

Комментарий исходника

```
Decode a buffer of vertex normals from a bitstream
```

<a id="sym-635008"></a>

## FCodecV1Decoder::DecodeUVStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 310 · prototype

```
void FCodecV1Decoder::DecodeUVStream(FHuffmanBitStreamReader & Reader,FVector2f * Stream,uint64 ElementOffset,uint32 ElementCount)
```

[Разбор связанной реализации](symbols-0635.md#sym-634957)

Комментарий исходника

```
Decode a buffer of vertex texture coordinates from a bitstream
```

<a id="sym-635009"></a>

## FCodecV1Decoder::DecodeMotionVectorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 312 · prototype

```
void FCodecV1Decoder::DecodeMotionVectorStream(FHuffmanBitStreamReader & Reader,FVector3f * Stream,uint64 ElementOffset,uint32 ElementCount)
```

[Разбор связанной реализации](symbols-0635.md#sym-634956)

Комментарий исходника

```
Decode a buffer of vertex motion vectors from a bitstream
```

<a id="sym-635010"></a>

## FCodecV1Decoder::SetupAndReadTables

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 315 · prototype

```
void FCodecV1Decoder::SetupAndReadTables(FHuffmanBitStreamReader & Reader)
```

[Разбор связанной реализации](symbols-0635.md#sym-634961)

Комментарий исходника

```
Initialize and read Huffman tables from a bitstream
```

<a id="sym-635011"></a>

## FCodecV1Decoder::ReadBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 318 · prototype

```
void FCodecV1Decoder::ReadBytes(FHuffmanBitStreamReader & Reader,void * Data,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-0635.md#sym-634966)

Комментарий исходника

```
Read a given number of bytes from a bit stream using a Huffman bitreader
```

<a id="sym-635012"></a>

## FCodecV1Decoder::ReadInt32

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 321 · prototype

```
int32 FCodecV1Decoder::ReadInt32(FHuffmanBitStreamReader & Reader,FHuffmanDecodeTable & ValueTable)
```

[Разбор связанной реализации](symbols-0635.md#sym-634967)

Комментарий исходника

```
Read a 32-bit signed value from a bit stream using a Huffman coder
```

<a id="sym-635013"></a>

## FCodecV1Decoder::ReadSymbol

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 324 · function

```
int32 FCodecV1Decoder::ReadSymbol(FHuffmanBitStreamReader & Reader,FHuffmanDecodeTable & table)
```

Возвращает результат table.Decode с аргументами Reader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает table.Decode(Reader)
```

<a id="sym-635014"></a>

## FCodecV1Decoder::ReadBits

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 330 · function

```
int32 FCodecV1Decoder::ReadBits(FHuffmanBitStreamReader & Reader,uint32 NumBits)
```

Возвращает результат Reader.Read с аргументами NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает Reader.Read(NumBits)
```

<a id="sym-635015"></a>

## FCodecV1Decoder::ReadBitsNoRefill

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 336 · function

```
int32 FCodecV1Decoder::ReadBitsNoRefill(FHuffmanBitStreamReader & Reader,uint32 NumBits)
```

Возвращает результат Reader.ReadNoRefill с аргументами NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает Reader.ReadNoRefill(NumBits)
```

<a id="sym-635016"></a>

## FCodecV1Decoder::ReadCodedStreamDescription

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 342 · prototype

```
void FCodecV1Decoder::ReadCodedStreamDescription(FHuffmanBitStreamReader & Reader,uint32 Version)
```

[Разбор связанной реализации](symbols-0635.md#sym-634962)

Комментарий исходника

```
Read info on the available streams from a bit stream
```

<a id="sym-635017"></a>

## CodecV1Test::CodecV1Test

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1Test.h, строка 18 · function

```
CodecV1Test::CodecV1Test(const FString & FrameDirectoryPath)
```

AST · строки 18–28

```
20 Цикл — for (int32 FrameIndex = 0; FrameIndex < 10; ++FrameIndex) // Test 10 frames
22   Ветка препроцессора — #if WITH_EDITOR
23     Вызывает TestEncoder(FrameIndex, FrameDirectoryPath, FCodecV1EncoderConfig::DefaultConfig())
25   Вызывает TestDecoder(FrameIndex, FrameDirectoryPath)
26   Вызывает CompareData(FrameIndex, FrameDirectoryPath)
```

<a id="sym-635018"></a>

## CodecV1Test::TestEncoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1Test.h, строка 30 · function

```
void CodecV1Test::TestEncoder(int32 FrameIndex,const FString & FrameDirectoryPath,const FCodecV1EncoderConfig & Config)
```

AST · строки 30–50

```
33 Объявляет — FGeometryCacheMeshData MeshData;
34 Объявляет — FString FileNameRaw = FrameDirectoryPath + TEXT("frame_") + FString::FormatAsNumber(FrameIndex) + TEXT("_raw.dump");
35 Объявляет — bool bLoadedFile = ReadRawMeshDataFromFile(MeshData, FileNameRaw);
37 Если (bLoadedFile)
40   Объявляет — FCodecV1Encoder Encoder(Config);
41   Объявляет — TArray<uint8> Bytes;
42   Объявляет — FMemoryWriter Writer(Bytes, /*bIsPersistent=*/ true);
43   Объявляет — FGeometryCacheCodecEncodeArguments Args(MeshData, 0.0f, false);
44   Вызывает Encoder.EncodeFrameData(Writer, Args)
47   Объявляет — FString FileNameEncoded = FrameDirectoryPath + TEXT("frame_") + FString::FormatAsNumber(FrameIndex) + TEXT("_encoded.dump");
48   Вызывает FFileHelper::SaveArrayToFile(Bytes, *FileNameEncoded)
```

<a id="sym-635019"></a>

## CodecV1Test::TestDecoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1Test.h, строка 53 · function

```
void CodecV1Test::TestDecoder(int32 FrameIndex,const FString & FrameDirectoryPath)
```

AST · строки 53–72

```
56 Объявляет — FString FileNameEncoded = FrameDirectoryPath + TEXT("frame_") + FString::FormatAsNumber(FrameIndex) + TEXT("_encoded.dump");
57 Объявляет — TArray<uint8> Data;
58 Объявляет — bool bLoadedFile = FFileHelper::LoadFileToArray(Data, *FileNameEncoded, FILEREAD_Silent);
60 Если (bLoadedFile)
63   Объявляет — FCodecV1Decoder Decoder;
64   Объявляет — FBufferReader Reader(Data.GetData(), Data.Num(), /*bInFreeOnClose=*/ false, /*bIsPersistent=*/ true);
65   Объявляет — FGeometryCacheMeshData MeshDataOut;
66   Вызывает Decoder.DecodeFrameData(Reader, MeshDataOut)
69   Объявляет — FString FileNameDecoded = FrameDirectoryPath + TEXT("frame_") + FString::FormatAsNumber(FrameIndex) + TEXT("_decoded.dump");
70   Вызывает WriteRawMeshDataToFile(MeshDataOut, FileNameDecoded)
```

<a id="sym-635020"></a>

## CodecV1Test::CompareData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1Test.h, строка 74 · function

```
void CodecV1Test::CompareData(int32 FrameIndex,const FString & FrameDirectoryPath)
```

AST · строки 74–141

```
76 Объявляет — FGeometryCacheMeshData OriginalMeshData;
77 Объявляет — FString FileNameRaw = FrameDirectoryPath + TEXT("frame_") + FString::FormatAsNumber(FrameIndex) + TEXT("_raw.dump");
78 Объявляет — bool bLoadedFile = ReadRawMeshDataFromFile(OriginalMeshData, FileNameRaw);
79 Если (bLoadedFile)
81   Объявляет — FString FileNameDecoded = FrameDirectoryPath + TEXT("frame_") + FString::FormatAsNumber(FrameIndex) + TEXT("_decoded.dump");
82   Объявляет — FGeometryCacheMeshData DecodedMeshData;
83   Записывает в bLoadedFile значение ReadRawMeshDataFromFile(DecodedMeshData, FileNameDecoded)
85   Если (bLoadedFile)
87     Объявляет — const int32 NumVertices = OriginalMeshData.Positions.Num();
88     Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
90       Объявляет — const FVector3f& PositionA = OriginalMeshData.Positions[Index];
91       Объявляет — const FVector3f& PositionB = DecodedMeshData.Positions[Index];
93       Если (!PointsEqual(PositionA, PositionB, true))
95         Вызывает check(true)
98       Объявляет — const FPackedNormal& TangentXA = OriginalMeshData.TangentsX[Index];
99       Объявляет — const FPackedNormal& TangentXB = DecodedMeshData.TangentsX[Index];
101       Если (TangentXA != TangentXB)
103         Вызывает check(true)
106       Объявляет — const FPackedNormal& TangentZA = OriginalMeshData.TangentsZ[Index];
107       Объявляет — const FPackedNormal& TangentZB = DecodedMeshData.TangentsZ[Index];
109       Если (TangentZA != TangentZB)
111         Вызывает check(true)
114       Объявляет — const FColor& ColorA = OriginalMeshData.Colors[Index];
115       Объявляет — const FColor& ColorB = DecodedMeshData.Colors[Index];
117       Если (ColorA != ColorB)
119         Вызывает check(true)
122       Объявляет — const FVector2f& UVA = OriginalMeshData.TextureCoordinates[Index];
123       Объявляет — const FVector2f& UVB = DecodedMeshData.TextureCoordinates[Index];
125       Если (!UVsEqual(UVA, UVB))
127         Вызывает check(true)
131       Если (OriginalMeshData.Positions.Num() == OriginalMeshData.MotionVectors.Num())
133         Если (!PointsEqual(OriginalMeshData.MotionVectors[Index], DecodedMeshData.MotionVectors[Index]))
135           Вызывает check(true)
```

<a id="sym-635021"></a>

## CodecV1Test::WriteRawMeshDataToFile

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1Test.h, строка 143 · function

```
void CodecV1Test::WriteRawMeshDataToFile(const FGeometryCacheMeshData & MeshData,const FString & FileName)
```

AST · строки 143–151

```
145 Объявляет — TArray<uint8> Bytes;
146 Объявляет — FMemoryWriter Writer(Bytes, /*bIsPersistent=*/ true);
148 Операция — Writer << MeshData
150 Вызывает FFileHelper::SaveArrayToFile(Bytes, *FileName)
```

<a id="sym-635022"></a>

## CodecV1Test::ReadRawMeshDataFromFile

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1Test.h, строка 153 · function

```
bool CodecV1Test::ReadRawMeshDataFromFile(FGeometryCacheMeshData & MeshData,const FString & FileName)
```

AST · строки 153–165

```
155 Объявляет — TArray<uint8> Bytes;
156 Объявляет — bool bLoadedFile = FFileHelper::LoadFileToArray(Bytes, *FileName, FILEREAD_Silent);
158 Если (bLoadedFile)
160   Объявляет — FBufferReader Reader(Bytes.GetData(), Bytes.Num(),/*bInFreeOnClose=*/ false, /*bIsPersistent=*/ true);
161   Операция — Reader << MeshData
164 Возвращает bLoadedFile
```

<a id="sym-635023"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlankProgram,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-635024"></a>

## PadData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 16 · function

```
TArray<uint8> PadData(const TArray<uint8> & Data)
```

AST · строки 16–22

```
18 Объявляет — TArray<uint8> PaddedData;
19 Вызывает PaddedData.SetNumUninitialized(Data.Num() + 16)
20 Вызывает FMemory::Memcpy(&PaddedData[0], Data.GetData(), Data.Num())
21 Возвращает PaddedData
```

<a id="sym-635025"></a>

## FloatCoder::FloatCoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 40 · function

```
FloatCoder::FloatCoder()
```

Передаёт управление BitlengthsEncodeTable.Initialize с аргументами 256. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает BitlengthsEncodeTable.Initialize(256)
```

<a id="sym-635026"></a>

## FloatCoder::Encode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 48 · function

```
void FloatCoder::Encode(float * Values,int32 NumValues)
```

AST · строки 48–58

```
50 Вызывает BitlengthsEncodeTable.SetPrepass(true)
51 Вызывает EncodePass(Values, NumValues)
52 Вызывает BitlengthsEncodeTable.SetPrepass(false)
53 Вызывает EncodePass(Values, NumValues)
55 Объявляет — uint32 bytes = Stream.GetNumBytes();
56 Объявляет — uint32 originalBytes = sizeof(float) * NumValues;
57 Объявляет — float rate = static_cast<float>(originalBytes) / static_cast<float>(bytes);
```

<a id="sym-635027"></a>

## FloatCoder::GetData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 63 · function

```
TArray<uint8> FloatCoder::GetData()
```

Возвращает результат Stream.GetBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Stream.GetBytes()
```

<a id="sym-635028"></a>

## FloatCoder::Decode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 68 · function

```
void FloatCoder::Decode(TArray<uint8> Data,float * Values,int32 NumValues)
```

AST · строки 68–97

```
70 Объявляет — FHuffmanBitStreamReader InputStream(Data.GetData(), Data.Num());
72 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
74   Объявляет — float Pred = (Index > 0) ? Values[Index - 1] : 0.0f;
75   Объявляет — uint32 PredInt = IntEncode(Pred);
76   Объявляет — uint32 PackedK = BitlengthsDecodeTable.Decode(InputStream);
77   Объявляет — uint32 Value = 0;
78   Если (PackedK == Zero)
80     Записывает в Value значение PredInt
82   Иначе
82     Если (PackedK > Zero)
84       Объявляет — uint32 NumBits = PackedK - 1 - Zero;
85       Объявляет — uint32 Delta = InputStream.Read(NumBits) + (1 << NumBits);
86       Записывает в Value значение PredInt + Delta
88     Иначе
90       Объявляет — uint32 NumBits = Zero - PackedK - 1;
91       Объявляет — uint32 Delta = InputStream.Read(NumBits) + (1 << NumBits);
92       Записывает в Value значение PredInt - Delta
95   Записывает в Values[Index] значение IntDecode(Value)
```

<a id="sym-635029"></a>

## FloatCoder::IntEncode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 104 · function

```
uint32 FloatCoder::IntEncode(float Input)
```

AST · строки 104–122

```
106 Объявляет — const uint32 ISNEGATIVEBIT = 0x80000000;
107 Объявляет — uint32 IntInput = *((int32 *)&Input);
108 Объявляет — uint32 Output = 0;
109 Если (IntInput&ISNEGATIVEBIT)
111   Записывает в Output значение ~IntInput
113 Иначе
115   Записывает в Output значение IntInput | ISNEGATIVEBIT
120 Записывает в Output значение Output >> QuantizationShift
121 Возвращает Output
```

<a id="sym-635030"></a>

## FloatCoder::IntDecode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 127 · function

```
float FloatCoder::IntDecode(uint32 Input)
```

AST · строки 127–141

```
129 Объявляет — const uint32 ISNEGATIVEBIT = 0x80000000;
130 Объявляет — uint32 Output;
131 Записывает в Input значение Input << QuantizationShift
132 Если (Input&ISNEGATIVEBIT)
134   Записывает в Output значение Input & ~ISNEGATIVEBIT
136 Иначе
138   Записывает в Output значение ~Input
140 Возвращает *((float *)(&Output))
```

<a id="sym-635031"></a>

## FloatCoder::HighestSetBit

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 152 · function

```
int32 FloatCoder::HighestSetBit(uint32 Value)
```

AST · строки 152–157

```
154 Вызывает check(Value != 0)
156 Возвращает FPlatformMath::FloorLog2(Value)
```

<a id="sym-635032"></a>

## FloatCoder::EncodePass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 162 · function

```
void FloatCoder::EncodePass(float * Values,int32 NumValues)
```

AST · строки 162–196

```
164 Вызывает Stream.Clear()
166 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
168   Объявляет — float value = Values[Index];
169   Объявляет — float pred = (Index > 0) ? Values[Index - 1] : 0.0f;
170   Объявляет — uint32 CodedValue = IntEncode(value);
171   Объявляет — uint32 PredValue = IntEncode(pred);
173   Если (PredValue < CodedValue)
176     Объявляет — uint32 Delta = CodedValue - PredValue;
177     Объявляет — uint32 HiBit = HighestSetBit(Delta);
178     Вызывает BitlengthsEncodeTable.Encode(Stream, Zero + (HiBit + 1))
179     Вызывает Stream.Write(Delta - (1 << HiBit), HiBit)
181   Иначе
181     Если (PredValue > CodedValue)
184       Объявляет — uint32 Delta = PredValue - CodedValue;
185       Объявляет — uint32 HiBit = HighestSetBit(Delta);
186       Вызывает BitlengthsEncodeTable.Encode(Stream, Zero - (HiBit + 1))
187       Вызывает Stream.Write(Delta - (1 << HiBit), HiBit)
189     Иначе
192       Вызывает BitlengthsEncodeTable.Encode(Stream, Zero)
195 Вызывает Stream.Close()
```

<a id="sym-635033"></a>

## BitstreamTest

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 204 · function

```
void BitstreamTest()
```

AST · строки 204–273

```
206 Объявляет — FHuffmanBitStreamWriter TableStream;
209 Объявляет — uint32 TestValue = 11;
210 Вызывает TableStream.Write(TestValue, 4)
211 Вызывает TableStream.Close()
215 Объявляет — TArray<uint8> PaddedTableData = PadData(TableStream.GetBytes());
216 Объявляет — FHuffmanBitStreamReader TableStreamReader(PaddedTableData.GetData(), PaddedTableData.Num());
217 Объявляет — uint32 Result = TableStreamReader.Read(4);
218 Вызывает check(Result == 11)
223 Объявляет — TArray<uint8> PaddedTableData = PadData(TableStream.GetBytes());
224 Объявляет — FHuffmanBitStreamReader TableStreamReader(PaddedTableData.GetData(), PaddedTableData.Num());
225 Объявляет — uint32 Result = TableStreamReader.Read();
226 Вызывает check(Result == 1)
227 Записывает в Result значение TableStreamReader.Read()
228 Вызывает check(Result == 0)
229 Записывает в Result значение TableStreamReader.Read()
230 Вызывает check(Result == 1)
231 Записывает в Result значение TableStreamReader.Read()
232 Вызывает check(Result == 1)
237 Объявляет — TArray<uint8> PaddedTableData = PadData(TableStream.GetBytes());
238 Объявляет — FHuffmanBitStreamReader TableStreamReader(PaddedTableData.GetData(), PaddedTableData.Num());
239 Объявляет — uint32 Result = TableStreamReader.Read(3);
240 Записывает в Result значение Result << 1
241 Обновляет Result операцией |= с TableStreamReader.Read()
242 Вызывает check(Result == 11)
247 Объявляет — TArray<uint8> PaddedTableData = PadData(TableStream.GetBytes());
248 Объявляет — FHuffmanBitStreamReader TableStreamReader(PaddedTableData.GetData(), PaddedTableData.Num());
249 Объявляет — uint32 Result = TableStreamReader.Peek(8);
250 Вызывает check(Result == 0xB0)
253 Вызывает TableStream.Clear()
254 Вызывает TableStream.Write(TestValue, 4)
256 Записывает в TestValue значение 0x9E
257 Вызывает TableStream.Write(TestValue, 17)
259 Записывает в TestValue значение 0xEC
260 Вызывает TableStream.Write(TestValue, 9)
261 Вызывает TableStream.Close()
264 Объявляет — TArray<uint8> PaddedTableData = PadData(TableStream.GetBytes());
265 Объявляет — FHuffmanBitStreamReader TableStreamReader(PaddedTableData.GetData(), PaddedTableData.Num());
266 Объявляет — uint32 Result = TableStreamReader.Read(4);
267 Вызывает check(Result == 11)
268 Записывает в Result значение TableStreamReader.Read(17)
269 Вызывает check(Result == 0x9E)
270 Записывает в Result значение TableStreamReader.Read(9)
271 Вызывает check(Result == 0xEC)
```

<a id="sym-635034"></a>

## IntegerTest

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 280 · function

```
void IntegerTest()
```

AST · строки 280–335

```
284 Объявляет — int32 NumValues = 1024 * 1024;
285 Объявляет — int32* IntValues = new int32[NumValues];
286 Объявляет — int32* OutIntValues = new int32[NumValues];
288 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
290   Объявляет — float f = static_cast<float>(Index) / 1024.0f;
291   Объявляет — float sf = static_cast<float>(sin(f));
292   Записывает в IntValues[Index] значение (uint32)((sf*0.5 + 0.5) * 3999)
295 Объявляет — FHuffmanEncodeTable Tab;
296 Вызывает Tab.Initialize(4000)
297 Объявляет — FHuffmanBitStreamWriter Writer;
298 Вызывает Tab.SetPrepass(true)
299 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
301   Вызывает Tab.Encode(Writer, IntValues[Index])
303 Вызывает Tab.SetPrepass(false)
304 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
306   Вызывает Tab.Encode(Writer, IntValues[Index])
308 Вызывает Writer.Close()
310 Объявляет — TArray<uint8> PaddedWriterData = PadData(Writer.GetBytes());
311 Объявляет — FHuffmanBitStreamReader Reader(PaddedWriterData.GetData(), PaddedWriterData.Num());
315 Объявляет — FHuffmanBitStreamWriter TableStream;
316 Вызывает Tab.Serialize(TableStream)
317 Вызывает TableStream.Close()
318 Объявляет — TArray<uint8> PaddedTableData = PadData(TableStream.GetBytes());
319 Объявляет — FHuffmanBitStreamReader TableStreamReader(PaddedTableData.GetData(), PaddedTableData.Num());
320 Объявляет — FHuffmanDecodeTable ReadTable;
321 Вызывает ReadTable.Initialize(TableStreamReader)
323 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
325   Записывает в OutIntValues[Index] значение ReadTable.Decode(Reader)
328 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
330   Вызывает check(OutIntValues[Index] == IntValues[Index])
333 Операция — delete[] IntValues
334 Операция — delete[] OutIntValues
```

<a id="sym-635035"></a>

## FloatTest

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/FloatCompression.cpp, строка 341 · function

```
void FloatTest()
```

AST · строки 341–367

```
344 Объявляет — int32 NumValues = 1024 * 1024;
345 Объявляет — float* Values = new float[NumValues];
346 Объявляет — float* OutValues = new float[NumValues];
348 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
350   Записывает в Values[Index] значение static_cast<float>(sin(static_cast<float>(Index) / 1024.0f))
354 Объявляет — FloatCoder<0> coder;
356 Вызывает coder.Encode(Values, NumValues)
357 Объявляет — TArray<uint8> PaddedData = PadData(coder.GetData());
358 Вызывает coder.Decode(PaddedData, OutValues, NumValues)
360 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
362   Вызывает check(Values[Index] == OutValues[Index])
365 Операция — delete[] Values
366 Операция — delete[] OutValues
```

<a id="sym-635036"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogGeometryCache)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-635037"></a>

## UGeometryCache::UGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 23 · function

```
UGeometryCache::UGeometryCache(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–28

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в StartFrame значение 0
26 Записывает в EndFrame значение 0
27 Записывает в Hash значение 0
```

<a id="sym-635038"></a>

## UGeometryCache::PostInitProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 30 · function

```
void UGeometryCache::PostInitProperties()
```

AST · строки 30–39

```
32 Ветка препроцессора — #if WITH_EDITORONLY_DATA
33   Если (!HasAnyFlags(RF_ClassDefaultObject))
35     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
38 Вызывает Super::PostInitProperties()
```

<a id="sym-635039"></a>

## UGeometryCache::PreSave

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 41 · function

```
void UGeometryCache::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 41–46

```
43 Вызывает OnPreSave.ExecuteIfBound(this)
45 Вызывает Super::PreSave(SaveContext)
```

<a id="sym-635040"></a>

## UGeometryCache::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 48 · function

```
void UGeometryCache::Serialize(FArchive & Ar)
```

AST · строки 48–97

```
50 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
51 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
53 Объявляет — auto ShowDeprecationNotification = [this]() { Tracks.Empty(); Materials.Empty(); const FText ErrorText = LOCTEXT("GeometryCacheEmptied", "Geometry Cache asset has been emptied as it does not support backwards compatibility"); FNotificationInfo Info(ErrorText); Info.ExpireDuration = 5.0f; FSlateNotificationManager::Get().AddNotification(Info); UE_LOGF(LogGeometryCache, Warning, "(%ls) %ls", *ErrorText.ToString(), *GetName()); };
66 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) >= FAnimPhysObjectVersion::GeometryCacheAssetDeprecation)
68   Вызывает Super::Serialize(Ar)
70   Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::GeometryCacheFastDecoder)
72     Вызывает ShowDeprecationNotification()
75 Иначе
77   Ветка препроцессора — #if WITH_EDITORONLY_DATA
78     Если (!Ar.IsCooking() || (Ar.CookingTarget() && Ar.CookingTarget()->HasEditorOnlyData()))
80       Операция — Ar << AssetImportData
83   Операция — Ar << Tracks
85   Объявляет — uint32 NumVertexAnimationTracks;
86   Объявляет — uint32 NumTransformAnimationTracks;
87   Операция — Ar << NumVertexAnimationTracks
88   Операция — Ar << NumTransformAnimationTracks
90   Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::GeometryCacheMissingMaterials)
92     Операция — Ar << Materials
95   Вызывает ShowDeprecationNotification()
```

<a id="sym-635041"></a>

## UGeometryCache::Serialize::__anon521923a20102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 54 · function

```
UGeometryCache::Serialize::__anon521923a20102()
```

Лямбда AST · строки 54–64

```
53 Захват лямбды — [this]
55 Вызывает Tracks.Empty()
56 Вызывает Materials.Empty()
58 Объявляет — const FText ErrorText = LOCTEXT("GeometryCacheEmptied", "Geometry Cache asset has been emptied as it does not support backwards compatibility");
59 Объявляет — FNotificationInfo Info(ErrorText);
60 Записывает в Info.ExpireDuration значение 5.0f
61 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
63 Вызывает UE_LOGF(LogGeometryCache, Warning, "(%ls) %ls", *ErrorText.ToString(), *GetName())
```

<a id="sym-635042"></a>

## UGeometryCache::GetDesc

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 99 · function

```
FString UGeometryCache::GetDesc()
```

AST · строки 99–103

```
101 Объявляет — const int32 NumTracks = Tracks.Num();
102 Возвращает FString::Printf(TEXT("%d Tracks"), NumTracks)
```

<a id="sym-635043"></a>

## UGeometryCache::GetAssetRegistryTags

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 105 · function

```
void UGeometryCache::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 105–110

```
107 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
108 Вызывает Super::GetAssetRegistryTags(OutTags)
109 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-635044"></a>

## UGeometryCache::GetAssetRegistryTags

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 112 · function

```
void UGeometryCache::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 112–126

```
115 Объявляет — const int32 NumTracks = Tracks.Num();
116 Вызывает Context.AddTag(FAssetRegistryTag("Total Tracks", FString::FromInt(NumTracks), FAssetRegistryTag::TT_Numerical))
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
119   Если (AssetImportData)
121     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
125 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-635045"></a>

## UGeometryCache::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 128 · function

```
void UGeometryCache::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 128–139

```
130 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
132 Перебор — for(TObjectPtr<UGeometryCacheTrack> Track : Tracks)
134   Если (Track)
136     Вызывает Track->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-635046"></a>

## UGeometryCache::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 141 · function

```
void UGeometryCache::BeginDestroy()
```

AST · строки 141–145

```
143 Вызывает Super::BeginDestroy()
144 Вызывает ReleaseResourcesFence.BeginFence()
```

<a id="sym-635047"></a>

## UGeometryCache::ClearForReimporting

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 147 · function

```
void UGeometryCache::ClearForReimporting()
```

AST · строки 147–155

```
149 Вызывает Materials.Reset()
150 Вызывает MaterialSlotNames.Reset()
151 Вызывает Tracks.Empty()
154 Вызывает ReleaseResourcesFence.Wait()
```

<a id="sym-635048"></a>

## UGeometryCache::IsReadyForFinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 157 · function

```
bool UGeometryCache::IsReadyForFinishDestroy()
```

Возвращает результат ReleaseResourcesFence.IsFenceComplete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-635049"></a>

## UGeometryCache::PreEditChange

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 163 · function

```
void UGeometryCache::PreEditChange(FProperty * PropertyAboutToChange)
```

Передаёт управление ReleaseResourcesFence.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–167

```
166 Вызывает ReleaseResourcesFence.Wait()
```

<a id="sym-635050"></a>

## UGeometryCache::AddTrack

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 170 · function

```
void UGeometryCache::AddTrack(UGeometryCacheTrack * Track)
```

AST · строки 170–179

```
172 Вызывает Tracks.Add(Track)
174 Объявляет — uint64 TmpHash = Track->GetHash();
175 Если (TmpHash)
177   Записывает в Hash значение CityHash64WithSeed((char*) &TmpHash, sizeof(uint64), Hash)
```

<a id="sym-635051"></a>

## UGeometryCache::SetFrameStartEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 181 · function

```
void UGeometryCache::SetFrameStartEnd(int32 InStartFrame,int32 InEndFrame)
```

AST · строки 181–185

```
183 Записывает в StartFrame значение InStartFrame
184 Записывает в EndFrame значение InEndFrame
```

<a id="sym-635052"></a>

## UGeometryCache::GetStartFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 187 · function

```
int32 UGeometryCache::GetStartFrame() const
```

AST · строки 187–190

```
189 Возвращает StartFrame
```

<a id="sym-635053"></a>

## UGeometryCache::GetEndFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 192 · function

```
int32 UGeometryCache::GetEndFrame() const
```

AST · строки 192–195

```
194 Возвращает EndFrame
```

<a id="sym-635054"></a>

## UGeometryCache::CalculateDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 197 · function

```
float UGeometryCache::CalculateDuration() const
```

AST · строки 197–208

```
199 Объявляет — int32 NumTracks = Tracks.Num();
200 Объявляет — float Duration = 0.0f;
202 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
204   Объявляет — const float TrackDuration = Tracks[TrackIndex]->GetDuration();
205   Записывает в Duration значение FMath::Max(Duration, TrackDuration)
207 Возвращает Duration
```

<a id="sym-635055"></a>

## UGeometryCache::GetFrameAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 210 · function

```
int32 UGeometryCache::GetFrameAtTime(const float Time) const
```

AST · строки 210–218

```
212 Объявляет — const float Duration = CalculateDuration();
213 Объявляет — const int32 NumberOfFrames = GetEndFrame() - GetStartFrame() + 1;
213 Операция — ;
214 Объявляет — const float FrameTime = NumberOfFrames > 1 ? Duration / (float)(NumberOfFrames - 1) : 0.0f;
215 Объявляет — const int32 NormalizedFrame = FMath::Clamp(FMath::RoundToInt(Time / FrameTime), 0, NumberOfFrames - 1);
216 Возвращает StartFrame + NormalizedFrame
```

<a id="sym-635056"></a>

## UGeometryCache::GetMeshDataAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 220 · function

```
void UGeometryCache::GetMeshDataAtTime(float Time,TArray<FGeometryCacheMeshData> & OutMeshData) const
```

AST · строки 220–230

```
222 Перебор — for (UGeometryCacheTrack* Track : Tracks)
224   Объявляет — FGeometryCacheMeshData MeshData;
225   Если (Track->GetMeshDataAtTime(Time, MeshData))
227     Вызывает OutMeshData.Add(MoveTemp(MeshData))
```

<a id="sym-635057"></a>

## UGeometryCache::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 232 · function

```
FString UGeometryCache::GetHash() const
```

AST · строки 232–260

```
234 Если (Hash != 0)
236   Возвращает LexToString(Hash)
240 Объявляет — uint64 TmpHash = 0;
242 Объявляет — auto HashFrame = [this, &TmpHash](float Time) { TArray<FGeometryCacheMeshData> MeshesData; GetMeshDataAtTime(Time, MeshesData); for (const FGeometryCacheMeshData& MeshData : MeshesData) { uint64 MeshHash = MeshData.GetHash(); if (MeshHash) { TmpHash = CityHash64WithSeed((char*) &MeshHash, sizeof(uint64), TmpHash); } } };
256 Вызывает HashFrame(0.0f)
257 Вызывает HashFrame(CalculateDuration())
259 Возвращает LexToString(TmpHash)
```

<a id="sym-635058"></a>

## UGeometryCache::GetHash::__anon521923a20202

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 243 · function

```
UGeometryCache::GetHash::__anon521923a20202(float Time)
```

Лямбда AST · строки 243–254

```
242 Захват лямбды — [this, &TmpHash]
244 Объявляет — TArray<FGeometryCacheMeshData> MeshesData;
245 Вызывает GetMeshDataAtTime(Time, MeshesData)
246 Перебор — for (const FGeometryCacheMeshData& MeshData : MeshesData)
248   Объявляет — uint64 MeshHash = MeshData.GetHash();
249   Если (MeshHash)
251     Записывает в TmpHash значение CityHash64WithSeed((char*) &MeshHash, sizeof(uint64), TmpHash)
```

<a id="sym-635059"></a>

## UGeometryCache::AddAssetUserData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 262 · function

```
void UGeometryCache::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 262–273

```
264 Если (InUserData != nullptr)
266   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
267   Если (ExistingData != nullptr)
269     Вызывает AssetUserData.Remove(ExistingData)
271   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-635060"></a>

## UGeometryCache::GetAssetUserDataOfClass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 275 · function

```
UAssetUserData * UGeometryCache::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 275–286

```
277 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
279   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
280   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
282     Возвращает Datum
285 Возвращает nullptr
```

<a id="sym-635061"></a>

## UGeometryCache::RemoveUserDataOfClass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 288 · function

```
void UGeometryCache::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 288–299

```
290 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
292   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
293   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
295     Вызывает AssetUserData.RemoveAt(DataIdx)
296     Завершает вызов без значения
```

<a id="sym-635062"></a>

## UGeometryCache::GetAssetUserDataArray

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCache.cpp, строка 301 · function

```
const TArray<UAssetUserData * > * UGeometryCache::GetAssetUserDataArray() const
```

AST · строки 301–304

```
303 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-635063"></a>

## AGeometryCacheActor::AGeometryCacheActor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheActor.cpp, строка 9 · function

```
AGeometryCacheActor::AGeometryCacheActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в GeometryCacheComponent значение CreateDefaultSubobject<UGeometryCacheComponent>(TEXT("GeometryCacheComponent"))
13 Записывает в RootComponent значение GeometryCacheComponent
```

<a id="sym-635064"></a>

## AGeometryCacheActor::GetGeometryCacheComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheActor.cpp, строка 16 · function

```
UGeometryCacheComponent * AGeometryCacheActor::GetGeometryCacheComponent() const
```

AST · строки 16–19

```
18 Возвращает GeometryCacheComponent
```

<a id="sym-635065"></a>

## AGeometryCacheActor::GetReferencedContentObjects

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheActor.cpp, строка 22 · function

```
bool AGeometryCacheActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 22–32

```
24 Вызывает Super::GetReferencedContentObjects(Objects)
26 Если (GeometryCacheComponent && GeometryCacheComponent->GeometryCache)
28   Вызывает Objects.Add(GeometryCacheComponent->GeometryCache)
31 Возвращает true
```

<a id="sym-635066"></a>

## FStreamedGeometryCacheChunk::FStreamedGeometryCacheChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 11 · function

```
FStreamedGeometryCacheChunk::FStreamedGeometryCacheChunk()
```

AST · строки 11–13

```
11 Инициализирует — : DataSize(0), FirstFrame(0), LastFrame(0)
12 Пустое тело функции.
```

<a id="sym-635067"></a>

## FStreamedGeometryCacheChunk::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 15 · function

```
void FStreamedGeometryCacheChunk::Serialize(FArchive & Ar,UObject * Owner,int32 ChunkIndex)
```

AST · строки 15–26

```
17 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStreamedGeometryCacheChunk::Serialize"), STAT_StreamedGeometryCacheChunk_Serialize, STATGROUP_LoadTime)
21 Вызывает BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
22 Вызывает BulkData.Serialize(Ar, Owner, ChunkIndex,false)
23 Операция — Ar << DataSize
24 Операция — Ar << FirstFrame
25 Операция — Ar << LastFrame
```

<a id="sym-635068"></a>

## FStreamedGeometryCacheChunk::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 28 · function

```
void FStreamedGeometryCacheChunk::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 28–32

```
31 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(DataSize))
```

<a id="sym-635069"></a>

## UGeometryCacheCodecBase::UGeometryCacheCodecBase

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 38 · function

```
UGeometryCacheCodecBase::UGeometryCacheCodecBase(const FObjectInitializer & ObjectInitializer)
```

Границы Ctags · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-635070"></a>

## UGeometryCacheCodecBase::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 44 · function

```
void UGeometryCacheCodecBase::BeginCoding(TArray<FStreamedGeometryCacheChunk> & AppendChunksTo)
```

Выполняет присваивание EncoderBaseData.FrameId из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в EncoderBaseData.FrameId значение -1
```

<a id="sym-635071"></a>

## UGeometryCacheCodecBase::CodeFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 49 · function

```
void UGeometryCacheCodecBase::CodeFrame(const FGeometryCacheCodecEncodeArguments & Args)
```

AST · строки 49–57

```
51 Операция — EncoderBaseData.FrameId++
53 Если (!Args.bSameTopologyAsPrevious)
55   Вызывает TopologyRanges.Add(EncoderBaseData.FrameId)
```

<a id="sym-635072"></a>

## UGeometryCacheCodecBase::IsSameTopology

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 60 · function

```
bool UGeometryCacheCodecBase::IsSameTopology(const TArray<int32> & TopologyRanges,int32 FrameA,int32 FrameB)
```

AST · строки 60–107

```
63 Если (TopologyRanges.Num() <= 1)
65   Возвращает true
69 Объявляет — uint32 MinIndex = 0;
70 Объявляет — uint32 MaxIndex = TopologyRanges.Num()-1;
73 Если (FrameA >= TopologyRanges[MaxIndex])
76   Возвращает (FrameB >= TopologyRanges[MaxIndex])
79 Иначе
79   Если (FrameA < TopologyRanges[MinIndex])
81     Возвращает (FrameB < TopologyRanges[MinIndex])
84 Цикл с условием — while (MaxIndex > 0 && MaxIndex > MinIndex)
86   Объявляет — int32 Mid = (MinIndex + MaxIndex + 1) / 2;
87   Если (FrameA < TopologyRanges[Mid])
89     Записывает в MaxIndex значение Mid - 1
91   Иначе
93     Записывает в MinIndex значение Mid
97 Объявляет — int32 Range = MinIndex;
99 Если (FrameB >= TopologyRanges[Range] && FrameB < TopologyRanges[Range + 1])
101   Возвращает true
103 Иначе
105   Возвращает false
```

<a id="sym-635073"></a>

## FGeometryCacheCodecRenderStateBase::IsTopologyCompatible

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecBase.cpp, строка 109 · function

```
bool FGeometryCacheCodecRenderStateBase::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

Возвращает результат UGeometryCacheCodecBase::IsSameTopology с аргументами TopologyRanges, SampleIndexA, SampleIndexB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает UGeometryCacheCodecBase::IsSameTopology(TopologyRanges, SampleIndexA, SampleIndexB)
```

<a id="sym-635074"></a>

## UGeometryCacheCodecRaw::UGeometryCacheCodecRaw

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 12 · function

```
UGeometryCacheCodecRaw::UGeometryCacheCodecRaw(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
12 Инициализирует — : UGeometryCacheCodecBase(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-635075"></a>

## UGeometryCacheCodecRaw::CreateRenderState

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 17 · function

```
FGeometryCacheCodecRenderStateBase * UGeometryCacheCodecRaw::CreateRenderState()
```

AST · строки 17–20

```
19 Возвращает new FGeometryCacheCodecRenderStateRaw(TopologyRanges)
```

<a id="sym-635076"></a>

## UGeometryCacheCodecRaw::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 22 · function

```
bool UGeometryCacheCodecRaw::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

AST · строки 22–26

```
24 Объявляет — FGeometryCacheCodecRenderStateRaw RenderState(TopologyRanges);
25 Возвращает RenderState.DecodeSingleFrame(Args)
```

<a id="sym-635077"></a>

## UGeometryCacheCodecRaw::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 29 · function

```
void UGeometryCacheCodecRaw::BeginCoding(TArray<FStreamedGeometryCacheChunk> & AppendChunksTo)
```

AST · строки 29–34

```
31 Вызывает UGeometryCacheCodecBase::BeginCoding(AppendChunksTo)
32 Записывает в EncoderData.AppendChunksTo значение &AppendChunksTo
33 Записывает в EncoderData.CurrentChunkId значение -1
```

<a id="sym-635078"></a>

## UGeometryCacheCodecRaw::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 36 · function

```
void UGeometryCacheCodecRaw::EndCoding()
```

Передаёт управление UGeometryCacheCodecBase::EndCoding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает UGeometryCacheCodecBase::EndCoding()
```

<a id="sym-635079"></a>

## UGeometryCacheCodecRaw::CodeFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 41 · function

```
void UGeometryCacheCodecRaw::CodeFrame(const FGeometryCacheCodecEncodeArguments & Args)
```

AST · строки 41–74

```
43 Вызывает UGeometryCacheCodecBase::CodeFrame(Args)
47 Объявляет — TArray<uint8> TempBytes;
48 Объявляет — FMemoryWriter Ar(TempBytes, /*bIsPersistent=*/ true);
49 Операция — Ar << Args.MeshData
52 Если (EncoderData.CurrentChunkId >= 0)
54   Записывает в (*EncoderData.AppendChunksTo)[EncoderData.CurrentChunkId].LastFrame значение static_cast<float>(GetEncoderFrameNumer() - 1)
58 Объявляет — FStreamedGeometryCacheChunk* NewChunk = new(*EncoderData.AppendChunksTo)FStreamedGeometryCacheChunk();
59 Записывает в EncoderData.CurrentChunkId значение EncoderData.AppendChunksTo->Num() - 1
62 Вызывает check(EncoderData.CurrentChunkId == GetEncoderFrameNumer())
64 Записывает в NewChunk->DataSize значение TempBytes.Num()
65 Вызывает NewChunk->BulkData.Lock(LOCK_READ_WRITE)
66 Объявляет — void* NewChunkData = NewChunk->BulkData.Realloc(TempBytes.Num());
67 Вызывает FMemory::Memcpy(NewChunkData, TempBytes.GetData(), TempBytes.Num())
68 Вызывает NewChunk->BulkData.Unlock()
72 Записывает в NewChunk->FirstFrame значение static_cast<float>(GetEncoderFrameNumer())
73 Записывает в NewChunk->LastFrame значение static_cast<float>(GetEncoderFrameNumer())
```

<a id="sym-635080"></a>

## FGeometryCacheCodecRenderStateRaw::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecRaw.cpp, строка 79 · function

```
bool FGeometryCacheCodecRenderStateRaw::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

AST · строки 79–102

```
82 Вызывает check(Args.Chunks[Args.FrameIdentifier].FirstFrame == static_cast<float>(Args.FrameIdentifier))
84 Объявляет — uint32 DataSize = 0;
85 Объявляет — const uint8 *data = IGeometryCacheStreamingManager::Get().MapChunk(Args.Track.GetTrack(), Args.FrameIdentifier, &DataSize);
86 Если (!data)
88   Возвращает false
91 Объявляет — FBufferReader Ar((void *)data, DataSize, /*bInFreeOnClose=*/ false, /*bIsPersistent=*/ true );
97 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeserializeMesh)
98 Операция — Ar << Args.OutMeshData
100 Вызывает IGeometryCacheStreamingManager::Get().UnmapChunk(Args.Track.GetTrack(), Args.FrameIdentifier)
101 Возвращает true
```

<a id="sym-635081"></a>

## UGeometryCacheCodecV1::UGeometryCacheCodecV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 14 · function

```
UGeometryCacheCodecV1::UGeometryCacheCodecV1(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
14 Инициализирует — : UGeometryCacheCodecBase(ObjectInitializer)
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Записывает в NextContextId значение 1
21 Записывает в Decoder значение new FCodecV1Decoder()
```

<a id="sym-635082"></a>

## UGeometryCacheCodecV1::CreateRenderState

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 24 · function

```
FGeometryCacheCodecRenderStateBase * UGeometryCacheCodecV1::CreateRenderState()
```

AST · строки 24–27

```
26 Возвращает new FGeometryCacheCodecRenderStateV1(TopologyRanges)
```

<a id="sym-635083"></a>

## UGeometryCacheCodecV1::InitializeEncoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 29 · function

```
void UGeometryCacheCodecV1::InitializeEncoder(float InVertexQuantizationPrecision,int32 InUVQuantizationBitRange)
```

AST · строки 29–35

```
31 Объявляет — FCodecV1EncoderConfig Config = FCodecV1EncoderConfig::DefaultConfig();
32 Записывает в Config.VertexQuantizationPrecision значение InVertexQuantizationPrecision
33 Записывает в Config.UVQuantizationBitRange значение InUVQuantizationBitRange
34 Записывает в Encoder значение new FCodecV1Encoder(Config)
```

<a id="sym-635084"></a>

## UGeometryCacheCodecV1::~UGeometryCacheCodecV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 38 · function

```
UGeometryCacheCodecV1::~UGeometryCacheCodecV1()
```

AST · строки 38–47

```
40 Операция — delete Decoder
41 Записывает в Decoder значение nullptr
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Операция — delete Encoder
45   Записывает в Encoder значение nullptr
```

<a id="sym-635085"></a>

## UGeometryCacheCodecV1::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 49 · function

```
bool UGeometryCacheCodecV1::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

AST · строки 49–60

```
52 Вызывает check(Args.Chunks[Args.FrameIdentifier].FirstFrame == static_cast<float>(Args.FrameIdentifier))
54 Объявляет — uint32 DataSize = 0;
55 Объявляет — const uint8 *data = IGeometryCacheStreamingManager::Get().MapChunk(Args.Track.GetTrack(), Args.FrameIdentifier, &DataSize);
57 Объявляет — bool bResult = DecodeBuffer(data, DataSize, Args.OutMeshData);
58 Вызывает IGeometryCacheStreamingManager::Get().UnmapChunk(Args.Track.GetTrack(), Args.FrameIdentifier)
59 Возвращает bResult
```

<a id="sym-635086"></a>

## UGeometryCacheCodecV1::DecodeBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 62 · function

```
bool UGeometryCacheCodecV1::DecodeBuffer(const uint8 * Buffer,uint32 BufferSize,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 62–78

```
64 Если (!Buffer)
66   Возвращает false
69 Вызывает check(Decoder != nullptr)
71 Объявляет — FBufferReader Ar((void *) Buffer, BufferSize, /*bInFreeOnClose=*/ false, /*bIsPersistent=*/ true );
76 Вызывает Decoder->DecodeFrameData(Ar, OutMeshData)
77 Возвращает true
```

<a id="sym-635087"></a>

## UGeometryCacheCodecV1::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 81 · function

```
void UGeometryCacheCodecV1::BeginCoding(TArray<FStreamedGeometryCacheChunk> & AppendChunksTo)
```

AST · строки 81–86

```
83 Вызывает UGeometryCacheCodecBase::BeginCoding(AppendChunksTo)
84 Записывает в EncoderData.AppendChunksTo значение &AppendChunksTo
85 Записывает в EncoderData.CurrentChunkId значение -1
```

<a id="sym-635088"></a>

## UGeometryCacheCodecV1::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 88 · function

```
void UGeometryCacheCodecV1::EndCoding()
```

Передаёт управление UGeometryCacheCodecBase::EndCoding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает UGeometryCacheCodecBase::EndCoding()
```

<a id="sym-635089"></a>

## UGeometryCacheCodecV1::CodeFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 93 · function

```
void UGeometryCacheCodecV1::CodeFrame(const FGeometryCacheCodecEncodeArguments & Args)
```

AST · строки 93–127

```
95 Вызывает UGeometryCacheCodecBase::CodeFrame(Args)
99 Объявляет — TArray<uint8> TempBytes;
100 Объявляет — FMemoryWriter Ar(TempBytes, /*bIsPersistent=*/ true);
101 Вызывает check(Encoder != nullptr)
102 Вызывает Encoder->EncodeFrameData(Ar, Args)
105 Если (EncoderData.CurrentChunkId >= 0)
107   Записывает в (*EncoderData.AppendChunksTo)[EncoderData.CurrentChunkId].LastFrame значение static_cast<float>(GetEncoderFrameNumer()-1)
111 Объявляет — FStreamedGeometryCacheChunk* NewChunk = new(*EncoderData.AppendChunksTo)FStreamedGeometryCacheChunk();
112 Записывает в EncoderData.CurrentChunkId значение EncoderData.AppendChunksTo->Num() - 1
115 Вызывает check(EncoderData.CurrentChunkId == GetEncoderFrameNumer())
117 Записывает в NewChunk->DataSize значение TempBytes.Num()
118 Вызывает NewChunk->BulkData.Lock(LOCK_READ_WRITE)
119 Объявляет — void* NewChunkData = NewChunk->BulkData.Realloc(TempBytes.Num());
120 Вызывает FMemory::Memcpy(NewChunkData, TempBytes.GetData(), TempBytes.Num())
121 Вызывает NewChunk->BulkData.Unlock()
125 Записывает в NewChunk->FirstFrame значение static_cast<float>(GetEncoderFrameNumer())
126 Записывает в NewChunk->LastFrame значение static_cast<float>(GetEncoderFrameNumer())
```

<a id="sym-635090"></a>

## FGeometryCacheCodecRenderStateV1::FGeometryCacheCodecRenderStateV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 131 · function

```
FGeometryCacheCodecRenderStateV1::FGeometryCacheCodecRenderStateV1(const TArray<int32> & SetTopologyRanges)
```

AST · строки 131–133

```
131 Инициализирует — : FGeometryCacheCodecRenderStateBase(SetTopologyRanges)
132 Пустое тело функции.
```

<a id="sym-635091"></a>

## FGeometryCacheCodecRenderStateV1::~FGeometryCacheCodecRenderStateV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 135 · function

```
FGeometryCacheCodecRenderStateV1::~FGeometryCacheCodecRenderStateV1()
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-635092"></a>

## FGeometryCacheCodecRenderStateV1::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheCodecV1.cpp, строка 141 · function

```
bool FGeometryCacheCodecRenderStateV1::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

AST · строки 141–165

```
144 Вызывает check(Args.Chunks[Args.FrameIdentifier].FirstFrame == static_cast<float>(Args.FrameIdentifier))
146 Объявляет — uint32 DataSize = 0;
147 Объявляет — const uint8 *data = IGeometryCacheStreamingManager::Get().MapChunk(Args.Track.GetTrack(), Args.FrameIdentifier, &DataSize);
148 Если (!data)
150   Возвращает false
153 Объявляет — FBufferReader Ar((void *)data, DataSize, /*bInFreeOnClose=*/ false, /*bIsPersistent=*/ true );
159 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeserializeMeshV1)
160 Объявляет — FCodecV1Decoder Decoder;
161 Вызывает Decoder.DecodeFrameData(Ar, Args.OutMeshData)
163 Вызывает IGeometryCacheStreamingManager::Get().UnmapChunk(Args.Track.GetTrack(), Args.FrameIdentifier)
164 Возвращает true
```

<a id="sym-635093"></a>

## UGeometryCacheComponent::UGeometryCacheComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 22 · function

```
UGeometryCacheComponent::UGeometryCacheComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–39

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в PrimaryComponentTick.bCanEverTick значение true
26 Записывает в ElapsedTime значение 0.0f
27 Записывает в bRunning значение true
28 Записывает в bLooping значение true
29 Записывает в bInterpolateFrames значение true
30 Записывает в bExtrapolateFrames значение true
31 Записывает в PlayDirection значение 1.0f
32 Записывает в StartTimeOffset значение 0.0f
33 Записывает в PlaybackSpeed значение 1.0f
34 Записывает в Duration значение 0.0f
35 Записывает в bManualTick значение false
36 Записывает в MotionVectorScale значение 1.f
37 Записывает в bOverrideWireframeColor значение false
38 Записывает в WireframeOverrideColor значение FLinearColor::Green
```

<a id="sym-635094"></a>

## UGeometryCacheComponent::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 41 · function

```
void UGeometryCacheComponent::BeginDestroy()
```

AST · строки 41–49

```
43 Вызывает Super::BeginDestroy()
44 Вызывает ReleaseResources()
48 Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(this)
```

<a id="sym-635095"></a>

## UGeometryCacheComponent::FinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 51 · function

```
void UGeometryCacheComponent::FinishDestroy()
```

Передаёт управление Super::FinishDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Super::FinishDestroy()
```

<a id="sym-635096"></a>

## UGeometryCacheComponent::PostLoad

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 56 · function

```
void UGeometryCacheComponent::PostLoad()
```

AST · строки 56–62

```
58 Вызывает Super::PostLoad()
61 Вызывает PrecachePSOs()
```

<a id="sym-635097"></a>

## UGeometryCacheComponent::OnRegister

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 64 · function

```
void UGeometryCacheComponent::OnRegister()
```

AST · строки 64–73

```
66 Вызывает ClearTrackData()
67 Вызывает SetupTrackData()
68 Вызывает IGeometryCacheStreamingManager::Get().AddStreamingComponent(this)
69 Вызывает Super::OnRegister()
72 Вызывает PrecachePSOs()
```

<a id="sym-635098"></a>

## UGeometryCacheComponent::ClearTrackData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 75 · function

```
void UGeometryCacheComponent::ClearTrackData()
```

AST · строки 75–79

```
77 Записывает в NumTracks значение 0
78 Вызывает TrackSections.Empty()
```

<a id="sym-635099"></a>

## UGeometryCacheComponent::JumpAnimationToTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 81 · function

```
void UGeometryCacheComponent::JumpAnimationToTime(float Time,bool bInIsRunning,bool bInBackwards,bool bInIsLooping)
```

AST · строки 81–125

```
83 Записывает в ElapsedTime значение Time
87 Объявляет — bool bUpdatedBoundsOrMatrix = false;
88 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
90   Обновляет bUpdatedBoundsOrMatrix операцией |= с UpdateTrackSection(TrackIndex, Time)
93 Если (bUpdatedBoundsOrMatrix)
95   Вызывает UpdateLocalBounds()
97   Вызывает MarkRenderTransformDirty()
104 Объявляет — float ActualPlaybackSpeed = (bInIsRunning) ? PlaybackSpeed : 0.0f;
107 Если (FGeometryCacheSceneProxy* CastedProxy = static_cast<FGeometryCacheSceneProxy*>(SceneProxy))
109   Объявляет — FGeometryCacheSceneProxy* InSceneProxy = CastedProxy;
110   Объявляет — FGeometryCacheSceneProxy::FAnimationUpdateParameters UpdatedValues = { Time, bInIsLooping, bInBackwards, ActualPlaybackSpeed, GetMotionVectorScale(), IsInterpolatingFrames() };
119   Вызывает ENQUEUE_RENDER_COMMAND(FGeometryCacheUpdateAnimation)( [InSceneProxy, UpdatedValues](FRHICommandList& RHICmdList) { InSceneProxy->UpdateAnimation(RHICmdList, UpdatedValues); })
```

<a id="sym-635100"></a>

## UGeometryCacheComponent::JumpAnimationToTime::__anon6abc4f950102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 121 · function

```
UGeometryCacheComponent::JumpAnimationToTime::__anon6abc4f950102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [InSceneProxy, UpdatedValues]
122 Вызывает InSceneProxy->UpdateAnimation(RHICmdList, UpdatedValues)
```

<a id="sym-635101"></a>

## UGeometryCacheComponent::StepAnimationFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 127 · function

```
void UGeometryCacheComponent::StepAnimationFrame(bool bInBackwards)
```

AST · строки 127–137

```
129 Объявляет — const FFrameRate TargetFramerate = FFrameRate(FMath::RoundToInt32((float)GetNumberOfFrames() / GetDuration()), 1);
130 Объявляет — const float DeltaTime = static_cast<float>(TargetFramerate.AsInterval());
131 Объявляет — const float UnclampedTime = ElapsedTime + (DeltaTime * PlayDirection * GetPlaybackSpeed());
132 Объявляет — const float NewTickedTime = IsLooping() ? GeometyCacheHelpers::WrapAnimationTime(UnclampedTime, Duration) : FMath::Clamp(UnclampedTime, 0.0f, Duration);
136 Вызывает JumpAnimationToTime(NewTickedTime, IsPlaying(), bInBackwards, IsLooping())
```

<a id="sym-635102"></a>

## UGeometryCacheComponent::SetupTrackData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 139 · function

```
void UGeometryCacheComponent::SetupTrackData()
```

AST · строки 139–158

```
141 Если (GeometryCache != nullptr)
144   Записывает в NumTracks значение GeometryCache->Tracks.Num()
146   Записывает в Duration значение 0.0f
148   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
151     Вызывает CreateTrackSection(TrackIndex)
153     Объявляет — const float TrackDuration = GeometryCache->Tracks[TrackIndex]->GetDuration();
154     Записывает в Duration значение FMath::Max(Duration, TrackDuration)
157 Вызывает UpdateLocalBounds()
```

<a id="sym-635103"></a>

## UGeometryCacheComponent::OnUnregister

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 160 · function

```
void UGeometryCacheComponent::OnUnregister()
```

AST · строки 160–165

```
162 Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(this)
163 Вызывает Super::OnUnregister()
164 Вызывает ClearTrackData()
```

<a id="sym-635104"></a>

## UGeometryCacheComponent::TickComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 167 · function

```
void UGeometryCacheComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 167–234

```
169 Вызывает SCOPE_CYCLE_COUNTER(STAT_GeometryCacheComponent_TickComponent)
170 Если (GeometryCache && bRunning && !bManualTick)
173   Обновляет ElapsedTime операцией += с (DeltaTime * PlayDirection * GetPlaybackSpeed())
175   Если (bLooping && (ElapsedTime < 0.0f))
177     Обновляет ElapsedTime операцией += с Duration
179   Иначе
179     Если (!bLooping)
181       Если (ElapsedTime < 0.0f)
183         Записывает в ElapsedTime значение 0.0f
184         Записывает в bRunning значение false
186       Иначе
186         Если (ElapsedTime > Duration)
188           Записывает в ElapsedTime значение Duration
189           Записывает в bRunning значение false
195   Объявляет — bool bUpdatedBoundsOrMatrix = false;
196   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
198     Обновляет bUpdatedBoundsOrMatrix операцией |= с UpdateTrackSection(TrackIndex, GetAnimationTime())
201   Если (bUpdatedBoundsOrMatrix)
203     Вызывает UpdateLocalBounds()
206   Вызывает MarkRenderTransformDirty()
212   Объявляет — float ActualPlaybackSpeed = (bRunning) ? PlaybackSpeed : 0.0f;
215   Если (FGeometryCacheSceneProxy* CastedProxy = static_cast<FGeometryCacheSceneProxy*>(SceneProxy))
217     Объявляет — FGeometryCacheSceneProxy* InSceneProxy = CastedProxy;
218     Объявляет — FGeometryCacheSceneProxy::FAnimationUpdateParameters UpdatedValues = { GetAnimationTime(), IsLooping(), IsPlayingReversed(), ActualPlaybackSpeed, GetMotionVectorScale(), IsInterpolatingFrames() };
227     Вызывает ENQUEUE_RENDER_COMMAND(FGeometryCacheUpdateAnimation)( [InSceneProxy, UpdatedValues](FRHICommandList& RHICmdList) { InSceneProxy->UpdateAnimation(RHICmdList, UpdatedValues); })
```

<a id="sym-635105"></a>

## UGeometryCacheComponent::TickComponent::__anon6abc4f950202

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 229 · function

```
UGeometryCacheComponent::TickComponent::__anon6abc4f950202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [InSceneProxy, UpdatedValues]
230 Вызывает InSceneProxy->UpdateAnimation(RHICmdList, UpdatedValues)
```

<a id="sym-635106"></a>

## UGeometryCacheComponent::SetManualTick

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 236 · function

```
void UGeometryCacheComponent::SetManualTick(bool bInManualTick)
```

Выполняет присваивание bManualTick из bInManualTick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–239

```
238 Записывает в bManualTick значение bInManualTick
```

<a id="sym-635107"></a>

## UGeometryCacheComponent::GetManualTick

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 240 · function

```
bool UGeometryCacheComponent::GetManualTick() const
```

AST · строки 240–243

```
242 Возвращает bManualTick
```

<a id="sym-635108"></a>

## UGeometryCacheComponent::ResetAnimationTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 245 · function

```
void UGeometryCacheComponent::ResetAnimationTime()
```

Выполняет присваивание ElapsedTime из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в ElapsedTime значение 0.0f
```

<a id="sym-635109"></a>

## UGeometryCacheComponent::TickAtThisTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 250 · function

```
void UGeometryCacheComponent::TickAtThisTime(const float Time,bool bInIsRunning,bool bInBackwards,bool bInIsLooping)
```

AST · строки 250–256

```
252 Если (bManualTick && GeometryCache && bRunning)
254   Вызывает JumpAnimationToTime(Time, bInIsRunning, bInBackwards, bInIsLooping)
```

<a id="sym-635110"></a>

## UGeometryCacheComponent::CalcBounds

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 258 · function

```
FBoxSphereBounds UGeometryCacheComponent::CalcBounds(const FTransform & LocalToWorld) const
```

Возвращает результат LocalBounds.TransformBy с аргументами LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает LocalBounds.TransformBy(LocalToWorld)
```

<a id="sym-635111"></a>

## UGeometryCacheComponent::UpdateLocalBounds

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 267 · function

```
void UGeometryCacheComponent::UpdateLocalBounds()
```

AST · строки 267–281

```
269 Объявляет — FBox LocalBox(ForceInit);
271 Перебор — for (const FTrackRenderData& Section : TrackSections)
274   Обновляет LocalBox операцией += с (Section.BoundingBox.TransformBy(Section.Matrix))
277 Записывает в LocalBounds значение LocalBox.IsValid ? FBoxSphereBounds(LocalBox) : FBoxSphereBounds(FVector(0, 0, 0), FVector(0, 0, 0), 0)
280 Вызывает UpdateBounds()
```

<a id="sym-635112"></a>

## UGeometryCacheComponent::CollectPSOPrecacheData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 283 · function

```
void UGeometryCacheComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 283–318

```
285 Объявляет — FGeometryCacheVertexVertexFactory::FDataType Data;
286 Вызывает FGeomCacheVertexFactory::InitDummyComponentVF(Data)
288 Объявляет — FVertexDeclarationElementList Elements;
289 Вызывает FGeometryCacheVertexVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, Data, Elements)
291 Объявляет — const bool bReverseCulling = GetRenderMatrix().Determinant() < 0;
293 Перебор — for (UMaterialInterface* Material : GetMaterials())
295   Если (Material == nullptr || !Material->CheckMaterialUsage_Concurrent(MATUSAGE_GeometryCache))
297     Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
300   Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
301   Записывает в ComponentParams.Priority значение EPSOPrecachePriority::Medium
302   Записывает в ComponentParams.MaterialInterface значение Material
303   Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FGeometryCacheVertexVertexFactory::StaticType, Elements))
304   Записывает в ComponentParams.PSOPrecacheParams значение BasePrecachePSOParams
305   Обновляет ComponentParams.PSOPrecacheParams.bReverseCulling операцией |= с bReverseCulling
308 Объявляет — UMaterialInterface* OverlayMaterialInterface = GetOverlayMaterial();
309 Если (OverlayMaterialInterface && OverlayMaterialInterface->CheckMaterialUsage_Concurrent(MATUSAGE_GeometryCache))
311   Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams.AddDefaulted_GetRef();
312   Записывает в ComponentParams.Priority значение EPSOPrecachePriority::Medium
313   Записывает в ComponentParams.MaterialInterface значение OverlayMaterialInterface
314   Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FGeometryCacheVertexVertexFactory::StaticType, Elements))
315   Записывает в ComponentParams.PSOPrecacheParams значение BasePrecachePSOParams
316   Обновляет ComponentParams.PSOPrecacheParams.bReverseCulling операцией |= с bReverseCulling
```

<a id="sym-635113"></a>

## UGeometryCacheComponent::CreateSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 320 · function

```
FPrimitiveSceneProxy * UGeometryCacheComponent::CreateSceneProxy()
```

AST · строки 320–329

```
322 Вызывает IGeometryCacheStreamingManager::Get().PrefetchData(this)
323 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
325   Вызывает UE_LOGF(LogGeometryCache, Verbose, "Skipping CreateSceneProxy for GeometryCacheComponent %ls (PSOs are still compiling)", *GetFullName())
326   Возвращает nullptr
328 Возвращает new FGeometryCacheSceneProxy(this)
```

<a id="sym-635114"></a>

## UGeometryCacheComponent::PostEditChangeProperty

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 332 · function

```
void UGeometryCacheComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 332–337

```
334 Вызывает InvalidateTrackSampleIndices()
335 Вызывает MarkRenderStateDirty()
336 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-635115"></a>

## UGeometryCacheComponent::GetNumMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 340 · function

```
int32 UGeometryCacheComponent::GetNumMaterials() const
```

AST · строки 340–343

```
342 Возвращает GeometryCache ? GeometryCache->Materials.Num() : 0
```

<a id="sym-635116"></a>

## UGeometryCacheComponent::GetMaterial

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 345 · function

```
UMaterialInterface * UGeometryCacheComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 345–357

```
348 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && OverrideMaterials[MaterialIndex])
350   Возвращает OverrideMaterials[MaterialIndex]
353 Иначе
355   Возвращает GeometryCache ? (GeometryCache->Materials.IsValidIndex(MaterialIndex) ? GeometryCache->Materials[MaterialIndex] : nullptr) : nullptr
```

<a id="sym-635117"></a>

## UGeometryCacheComponent::GetMaterialIndex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 359 · function

```
int32 UGeometryCacheComponent::GetMaterialIndex(FName MaterialSlotName) const
```

AST · строки 359–362

```
361 Возвращает GeometryCache ? GeometryCache->MaterialSlotNames.IndexOfByKey(MaterialSlotName) : INDEX_NONE
```

<a id="sym-635118"></a>

## UGeometryCacheComponent::GetMaterialSlotNames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 364 · function

```
TArray<FName> UGeometryCacheComponent::GetMaterialSlotNames() const
```

AST · строки 364–367

```
366 Возвращает GeometryCache ? GeometryCache->MaterialSlotNames : TArray<FName>()
```

<a id="sym-635119"></a>

## UGeometryCacheComponent::IsMaterialSlotNameValid

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 369 · function

```
bool UGeometryCacheComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

AST · строки 369–372

```
371 Возвращает GetMaterialIndex(MaterialSlotName) != INDEX_NONE
```

<a id="sym-635120"></a>

## UGeometryCacheComponent::CreateTrackSection

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 374 · function

```
void UGeometryCacheComponent::CreateTrackSection(int32 TrackIndex)
```

AST · строки 374–384

```
377 Если (TrackSections.Num() <= TrackIndex)
379   Вызывает TrackSections.SetNum(TrackIndex + 1, EAllowShrinking::No)
382 Вызывает UpdateTrackSection(TrackIndex, GetAnimationTime())
383 Вызывает MarkRenderStateDirty()
```

<a id="sym-635121"></a>

## UGeometryCacheComponent::UpdateTrackSection

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 386 · function

```
bool UGeometryCacheComponent::UpdateTrackSection(int32 TrackIndex,float Time)
```

AST · строки 386–417

```
388 Вызывает checkf(TrackIndex < TrackSections.Num() && GeometryCache != nullptr && TrackIndex < GeometryCache->Tracks.Num(), TEXT("Invalid SectionIndex"))
390 Объявляет — UGeometryCacheTrack* Track = GeometryCache->Tracks[TrackIndex];
391 Объявляет — FTrackRenderData& UpdateSection = TrackSections[TrackIndex];
393 Вызывает Track->UpdateTime(Time, bLooping)
395 Объявляет — FMatrix Matrix;
396 Объявляет — FBox TrackBounds;
397 Объявляет — const bool bUpdateMatrix = Track->UpdateMatrixData(Time, bLooping, UpdateSection.MatrixSampleIndex, Matrix);
398 Объявляет — const bool bUpdateBounds = Track->UpdateBoundsData(Time, bLooping, (PlayDirection < 0.0f) ? true : false, UpdateSection.BoundsSampleIndex, TrackBounds);
400 Если (bUpdateBounds)
402   Записывает в UpdateSection.BoundingBox значение TrackBounds
405 Если (bUpdateMatrix)
407   Записывает в UpdateSection.Matrix значение Matrix
411 Если (bUpdateMatrix || bUpdateBounds)
413   Возвращает true
416 Возвращает false
```

<a id="sym-635122"></a>

## UGeometryCacheComponent::OnObjectReimported

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 419 · function

```
void UGeometryCacheComponent::OnObjectReimported(UGeometryCache * ImportedGeometryCache)
```

AST · строки 419–429

```
421 Если (GeometryCache == ImportedGeometryCache)
423   Вызывает ReleaseResources()
424   Вызывает DetachFence.Wait()
426   Записывает в GeometryCache значение ImportedGeometryCache
427   Вызывает MarkRenderStateDirty()
```

<a id="sym-635123"></a>

## UGeometryCacheComponent::Play

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 431 · function

```
void UGeometryCacheComponent::Play()
```

AST · строки 431–436

```
433 Записывает в bRunning значение true
434 Записывает в PlayDirection значение 1.0f
435 Вызывает IGeometryCacheStreamingManager::Get().PrefetchData(this)
```

<a id="sym-635124"></a>

## UGeometryCacheComponent::PlayFromStart

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 438 · function

```
void UGeometryCacheComponent::PlayFromStart()
```

AST · строки 438–444

```
440 Записывает в ElapsedTime значение 0.0f
441 Записывает в bRunning значение true
442 Записывает в PlayDirection значение 1.0f
443 Вызывает IGeometryCacheStreamingManager::Get().PrefetchData(this)
```

<a id="sym-635125"></a>

## UGeometryCacheComponent::Pause

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 446 · function

```
void UGeometryCacheComponent::Pause()
```

AST · строки 446–449

```
448 Записывает в bRunning значение !bRunning
```

<a id="sym-635126"></a>

## UGeometryCacheComponent::Stop

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 451 · function

```
void UGeometryCacheComponent::Stop()
```

Выполняет присваивание bRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 451–454

```
453 Записывает в bRunning значение false
```

<a id="sym-635127"></a>

## UGeometryCacheComponent::IsPlaying

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 456 · function

```
bool UGeometryCacheComponent::IsPlaying() const
```

AST · строки 456–459

```
458 Возвращает bRunning
```

<a id="sym-635128"></a>

## UGeometryCacheComponent::IsLooping

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 461 · function

```
bool UGeometryCacheComponent::IsLooping() const
```

AST · строки 461–464

```
463 Возвращает bLooping
```

<a id="sym-635129"></a>

## UGeometryCacheComponent::SetLooping

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 466 · function

```
void UGeometryCacheComponent::SetLooping(const bool bNewLooping)
```

Выполняет присваивание bLooping из bNewLooping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–469

```
468 Записывает в bLooping значение bNewLooping
```

<a id="sym-635130"></a>

## UGeometryCacheComponent::IsInterpolatingFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 471 · function

```
bool UGeometryCacheComponent::IsInterpolatingFrames() const
```

AST · строки 471–474

```
473 Возвращает bInterpolateFrames
```

<a id="sym-635131"></a>

## UGeometryCacheComponent::SetInterpolateFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 476 · function

```
void UGeometryCacheComponent::SetInterpolateFrames(const bool bNewInterpolating)
```

Выполняет присваивание bInterpolateFrames из bNewInterpolating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 476–479

```
478 Записывает в bInterpolateFrames значение bNewInterpolating
```

<a id="sym-635132"></a>

## UGeometryCacheComponent::IsExtrapolatingFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 481 · function

```
bool UGeometryCacheComponent::IsExtrapolatingFrames() const
```

AST · строки 481–484

```
483 Возвращает bExtrapolateFrames
```

<a id="sym-635133"></a>

## UGeometryCacheComponent::SetExtrapolateFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 486 · function

```
void UGeometryCacheComponent::SetExtrapolateFrames(const bool bNewExtrapolating)
```

Выполняет присваивание bExtrapolateFrames из bNewExtrapolating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 486–489

```
488 Записывает в bExtrapolateFrames значение bNewExtrapolating
```

<a id="sym-635134"></a>

## UGeometryCacheComponent::IsPlayingReversed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 491 · function

```
bool UGeometryCacheComponent::IsPlayingReversed() const
```

Возвращает результат FMath::IsNearlyEqual с аргументами PlayDirection, -1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает FMath::IsNearlyEqual(PlayDirection, -1.0f)
```

<a id="sym-635135"></a>

## UGeometryCacheComponent::GetPlaybackSpeed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 496 · function

```
float UGeometryCacheComponent::GetPlaybackSpeed() const
```

Возвращает результат FMath::Clamp с аргументами PlaybackSpeed, 0.0f, 512.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает FMath::Clamp(PlaybackSpeed, 0.0f, 512.0f)
```

<a id="sym-635136"></a>

## UGeometryCacheComponent::SetPlaybackSpeed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 501 · function

```
void UGeometryCacheComponent::SetPlaybackSpeed(const float NewPlaybackSpeed)
```

AST · строки 501–505

```
504 Записывает в PlaybackSpeed значение FMath::Clamp(NewPlaybackSpeed, 0.0f, 512.0f)
```

<a id="sym-635137"></a>

## UGeometryCacheComponent::GetMotionVectorScale

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 507 · function

```
float UGeometryCacheComponent::GetMotionVectorScale() const
```

Возвращает результат FMath::Clamp с аргументами MotionVectorScale, 0.0f, 100.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает FMath::Clamp(MotionVectorScale, 0.0f, 100.0f)
```

<a id="sym-635138"></a>

## UGeometryCacheComponent::SetMotionVectorScale

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 512 · function

```
void UGeometryCacheComponent::SetMotionVectorScale(const float NewMotionVectorScale)
```

AST · строки 512–515

```
514 Записывает в MotionVectorScale значение FMath::Clamp(NewMotionVectorScale, 0.0f, 100.0f)
```

<a id="sym-635139"></a>

## UGeometryCacheComponent::SetGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 517 · function

```
bool UGeometryCacheComponent::SetGeometryCache(UGeometryCache * NewGeomCache)
```

AST · строки 517–561

```
520 Если (NewGeomCache == GeometryCache)
522   Возвращает false
526 Объявляет — AActor* Owner = GetOwner();
527 Если (!AreDynamicDataChangesAllowed() && Owner != nullptr)
529   Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("SetGeometryCache", "Calling SetGeometryCache on '{0}' but Mobility is Static."), FText::FromString(GetPathName())))
531   Возвращает false
534 Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(this)
536 Вызывает ReleaseResources()
537 Вызывает DetachFence.Wait()
539 Записывает в GeometryCache значение NewGeomCache
541 Вызывает ClearTrackData()
542 Вызывает SetupTrackData()
545 Вызывает IGeometryCacheStreamingManager::Get().AddStreamingComponent(this)
547 Вызывает PrecachePSOs()
550 Вызывает MarkRenderStateDirty()
553 Вызывает RecreatePhysicsState()
556 Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
559 Вызывает UpdateBounds()
560 Возвращает true
```

<a id="sym-635140"></a>

## UGeometryCacheComponent::GetGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 563 · function

```
UGeometryCache * UGeometryCacheComponent::GetGeometryCache() const
```

AST · строки 563–566

```
565 Возвращает GeometryCache
```

<a id="sym-635141"></a>

## UGeometryCacheComponent::GetStartTimeOffset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 568 · function

```
float UGeometryCacheComponent::GetStartTimeOffset() const
```

AST · строки 568–571

```
570 Возвращает StartTimeOffset
```

<a id="sym-635142"></a>

## UGeometryCacheComponent::SetStartTimeOffset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 573 · function

```
void UGeometryCacheComponent::SetStartTimeOffset(const float NewStartTimeOffset)
```

AST · строки 573–580

```
575 Если (!FMath::IsNearlyEqual(StartTimeOffset, NewStartTimeOffset))
577   Записывает в StartTimeOffset значение NewStartTimeOffset
578   Вызывает MarkRenderStateDirty()
```

<a id="sym-635143"></a>

## UGeometryCacheComponent::GetAnimationTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 582 · function

```
float UGeometryCacheComponent::GetAnimationTime() const
```

AST · строки 582–586

```
584 Объявляет — const float ClampedStartTimeOffset = FMath::Clamp(StartTimeOffset, -14400.0f, 14400.0f);
585 Возвращает ElapsedTime + ClampedStartTimeOffset
```

<a id="sym-635144"></a>

## UGeometryCacheComponent::GetElapsedTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 588 · function

```
float UGeometryCacheComponent::GetElapsedTime() const
```

AST · строки 588–591

```
590 Возвращает ElapsedTime
```

<a id="sym-635145"></a>

## UGeometryCacheComponent::GetPlaybackDirection

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 593 · function

```
float UGeometryCacheComponent::GetPlaybackDirection() const
```

AST · строки 593–596

```
595 Возвращает PlayDirection
```

<a id="sym-635146"></a>

## UGeometryCacheComponent::GetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 598 · function

```
float UGeometryCacheComponent::GetDuration() const
```

AST · строки 598–601

```
600 Возвращает Duration
```

<a id="sym-635147"></a>

## UGeometryCacheComponent::PlayReversedFromEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 603 · function

```
void UGeometryCacheComponent::PlayReversedFromEnd()
```

AST · строки 603–609

```
605 Записывает в ElapsedTime значение Duration
606 Записывает в PlayDirection значение -1.0f
607 Записывает в bRunning значение true
608 Вызывает IGeometryCacheStreamingManager::Get().PrefetchData(this)
```

<a id="sym-635148"></a>

## UGeometryCacheComponent::PlayReversed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 611 · function

```
void UGeometryCacheComponent::PlayReversed()
```

AST · строки 611–616

```
613 Записывает в PlayDirection значение -1.0f
614 Записывает в bRunning значение true
615 Вызывает IGeometryCacheStreamingManager::Get().PrefetchData(this)
```

<a id="sym-635149"></a>

## UGeometryCacheComponent::InvalidateTrackSampleIndices

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 618 · function

```
void UGeometryCacheComponent::InvalidateTrackSampleIndices()
```

AST · строки 618–625

```
620 Перебор — for (FTrackRenderData& Track : TrackSections)
622   Записывает в Track.MatrixSampleIndex значение -1
623   Записывает в Track.BoundsSampleIndex значение -1
```

<a id="sym-635150"></a>

## UGeometryCacheComponent::ReleaseResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 627 · function

```
void UGeometryCacheComponent::ReleaseResources()
```

AST · строки 627–633

```
629 Записывает в GeometryCache значение nullptr
630 Записывает в NumTracks значение 0
631 Вызывает TrackSections.Empty()
632 Вызывает DetachFence.BeginFence()
```

<a id="sym-635151"></a>

## UGeometryCacheComponent::GetFrameAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 635 · function

```
int32 UGeometryCacheComponent::GetFrameAtTime(const float Time) const
```

AST · строки 635–641

```
637 Объявляет — const float FrameTime = GetNumberOfFrames() > 1 ? Duration / (float)(GetNumberOfFrames() - 1) : 0.0f;
638 Объявляет — const int32 NormalizedFrame = FMath::Clamp(FMath::RoundToInt(Time / FrameTime), 0, GetNumberOfFrames() - 1);
639 Объявляет — const int32 StartFrame = GeometryCache != nullptr ? GeometryCache->GetStartFrame() : 0;
640 Возвращает StartFrame + NormalizedFrame
```

<a id="sym-635152"></a>

## UGeometryCacheComponent::GetTimeAtFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 643 · function

```
float UGeometryCacheComponent::GetTimeAtFrame(const int32 Frame) const
```

AST · строки 643–649

```
645 Объявляет — const float FrameTime = GetNumberOfFrames() > 1 ? Duration / (float)(GetNumberOfFrames() - 1) : 0.0f;
646 Объявляет — const int32 StartFrame = GeometryCache != nullptr ? GeometryCache->GetStartFrame() : 0;
648 Возвращает FMath::Clamp(FrameTime * static_cast<float>(Frame - StartFrame), 0.0f, Duration)
```

<a id="sym-635153"></a>

## UGeometryCacheComponent::SetCurrentTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 651 · function

```
void UGeometryCacheComponent::SetCurrentTime(const float Time)
```

AST · строки 651–659

```
653 Если (IsPlaying())
655   Вызывает Stop()
658 Вызывает JumpAnimationToTime(FMath::Clamp(Time, 0.0f, Duration), IsPlaying(), IsPlayingReversed(), IsLooping())
```

<a id="sym-635154"></a>

## UGeometryCacheComponent::GetNumberOfFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 661 · function

```
int32 UGeometryCacheComponent::GetNumberOfFrames() const
```

AST · строки 661–668

```
663 Если (GeometryCache)
665   Возвращает GeometryCache->GetEndFrame() - GeometryCache->GetStartFrame() + 1
667 Возвращает 0
```

<a id="sym-635155"></a>

## UGeometryCacheComponent::GetNumberOfTracks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 670 · function

```
int32 UGeometryCacheComponent::GetNumberOfTracks() const
```

AST · строки 670–678

```
672 Если (GeometryCache)
674   Возвращает GeometryCache->Tracks.Num()
677 Возвращает 0
```

<a id="sym-635156"></a>

## UGeometryCacheComponent::SetOverrideWireframeColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 680 · function

```
void UGeometryCacheComponent::SetOverrideWireframeColor(bool bOverride)
```

Выполняет присваивание bOverrideWireframeColor из bOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 680–683

```
682 Записывает в bOverrideWireframeColor значение bOverride
```

<a id="sym-635157"></a>

## UGeometryCacheComponent::GetOverrideWireframeColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 685 · function

```
bool UGeometryCacheComponent::GetOverrideWireframeColor() const
```

AST · строки 685–688

```
687 Возвращает bOverrideWireframeColor
```

<a id="sym-635158"></a>

## UGeometryCacheComponent::SetWireframeOverrideColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 690 · function

```
void UGeometryCacheComponent::SetWireframeOverrideColor(FLinearColor Color)
```

Выполняет присваивание WireframeOverrideColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 690–693

```
692 Записывает в WireframeOverrideColor значение Color
```

<a id="sym-635159"></a>

## UGeometryCacheComponent::GetWireframeOverrideColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 695 · function

```
FLinearColor UGeometryCacheComponent::GetWireframeOverrideColor() const
```

AST · строки 695–698

```
697 Возвращает WireframeOverrideColor
```

<a id="sym-635160"></a>

## UGeometryCacheComponent::PreEditUndo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 701 · function

```
void UGeometryCacheComponent::PreEditUndo()
```

AST · строки 701–705

```
703 Вызывает InvalidateTrackSampleIndices()
704 Вызывает MarkRenderStateDirty()
```

<a id="sym-635161"></a>

## UGeometryCacheComponent::PostEditUndo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 707 · function

```
void UGeometryCacheComponent::PostEditUndo()
```

AST · строки 707–711

```
709 Вызывает InvalidateTrackSampleIndices()
710 Вызывает MarkRenderStateDirty()
```

<a id="sym-635162"></a>

## UGeometryCacheComponent::StepForward

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 713 · function

```
void UGeometryCacheComponent::StepForward()
```

AST · строки 713–722

```
715 Если (IsPlaying())
717   Вызывает Stop()
719 Записывает в PlayDirection значение 1.0f
720 Объявляет — constexpr bool bInBackwards = false;
721 Вызывает StepAnimationFrame(bInBackwards)
```

<a id="sym-635163"></a>

## UGeometryCacheComponent::ForwardEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 724 · function

```
void UGeometryCacheComponent::ForwardEnd()
```

AST · строки 724–731

```
726 Если (IsPlaying())
728   Вызывает Stop()
730 Вызывает JumpAnimationToTime(Duration, IsPlaying(), IsPlayingReversed(), IsLooping())
```

<a id="sym-635164"></a>

## UGeometryCacheComponent::StepBackward

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 733 · function

```
void UGeometryCacheComponent::StepBackward()
```

AST · строки 733–742

```
735 Если (IsPlaying())
737   Вызывает Stop()
739 Записывает в PlayDirection значение -1.0f
740 Объявляет — constexpr bool bInBackwards = true;
741 Вызывает StepAnimationFrame(bInBackwards)
```

<a id="sym-635165"></a>

## UGeometryCacheComponent::BackwardEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 744 · function

```
void UGeometryCacheComponent::BackwardEnd()
```

AST · строки 744–751

```
746 Если (IsPlaying())
748   Вызывает Stop()
750 Вызывает JumpAnimationToTime(0.0f, IsPlaying(), IsPlayingReversed(), IsLooping())
```

<a id="sym-635166"></a>

## UGeometryCacheComponent::ToggleLooping

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 753 · function

```
void UGeometryCacheComponent::ToggleLooping()
```

AST · строки 753–760

```
755 Вызывает SetLooping(!bLooping)
756 Если (!bLooping)
758   Вызывает JumpAnimationToTime(GeometyCacheHelpers::WrapAnimationTime(ElapsedTime, Duration), IsPlaying(), IsPlayingReversed(), IsLooping())
```

<a id="sym-635167"></a>

## UGeometryCacheComponent::GetTrackNames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheComponent.cpp, строка 762 · function

```
TArray<FString> UGeometryCacheComponent::GetTrackNames() const
```

AST · строки 762–770

```
764 Объявляет — TArray<FString> Names;
765 Перебор — for (const TObjectPtr<UGeometryCacheTrack>& Track : GeometryCache->Tracks)
767   Вызывает Names.Add(Track->GetName())
769 Возвращает Names
```

<a id="sym-635168"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeometryCacheWriter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-635169"></a>

## UE::GeometryCacheHelpers::Private::GetBoundingBox

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 24 · function

```
FBox3f UE::GeometryCacheHelpers::Private::GetBoundingBox(const TArray<FVector3f> & Positions)
```

AST · строки 24–32

```
26 Объявляет — FBox3f BoundingBox;
27 Перебор — for (const FVector3f& Position : Positions)
29   Обновляет BoundingBox операцией += с Position
31 Возвращает BoundingBox
```

<a id="sym-635170"></a>

## UE::GeometryCacheHelpers::Private::ComputeNormals

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 34 · function

```
TArray<FVector3f> UE::GeometryCacheHelpers::Private::ComputeNormals(TConstArrayView<uint32> Indices,TConstArrayView<FVector3f> Positions)
```

AST · строки 34–62

```
36 Объявляет — TArray<FVector3f> FaceNormals;
37 Объявляет — const int32 NumFaces = Indices.Num() / 3;
38 Вызывает FaceNormals.SetNumUninitialized(NumFaces)
39 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
41   Объявляет — const FVector3f& A = Positions[Indices[FaceIndex * 3 + 0]];
42   Объявляет — const FVector3f& B = Positions[Indices[FaceIndex * 3 + 1]];
43   Объявляет — const FVector3f& C = Positions[Indices[FaceIndex * 3 + 2]];
44   Записывает в FaceNormals[FaceIndex] значение (C - A).Cross(B - A)
46 Объявляет — TArray<FVector3f> VertexNormals;
47 Объявляет — const int32 NumVertices = Positions.Num();
48 Вызывает VertexNormals.SetNumZeroed(NumVertices)
49 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
51   Объявляет — const FVector3f& FaceNormal = FaceNormals[FaceIndex];
52   Обновляет VertexNormals[Indices[FaceIndex * 3 + 0]] операцией += с FaceNormal
53   Обновляет VertexNormals[Indices[FaceIndex * 3 + 1]] операцией += с FaceNormal
54   Обновляет VertexNormals[Indices[FaceIndex * 3 + 2]] операцией += с FaceNormal
56 Объявляет — const FVector3f DefaultVector(0.0f, 0.0f, 1.0f);
57 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
59   Записывает в VertexNormals[VertexIndex] значение VertexNormals[VertexIndex].GetSafeNormal(UE_SMALL_NUMBER, DefaultVector)
61 Возвращает VertexNormals
```

<a id="sym-635171"></a>

## UE::GeometryCacheHelpers::Private::ComputeTangentsX

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 64 · function

```
TArray<FVector3f> UE::GeometryCacheHelpers::Private::ComputeTangentsX(TConstArrayView<uint32> Indices,TConstArrayView<FVector3f> Positions,TConstArrayView<FVector3f> Normals,TConstArrayView<FVector2f> UVs)
```

AST · строки 64–105

```
66 Объявляет — TArray<FVector3f> Tangents;
67 Объявляет — const int32 NumVertices = Positions.Num();
68 Вызывает Tangents.SetNumZeroed(NumVertices)
69 Объявляет — const int32 NumFaces = Indices.Num() / 3;
70 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
72   Объявляет — const int32 Index0 = Indices[FaceIndex * 3];
73   Объявляет — const int32 Index1 = Indices[FaceIndex * 3 + 1];
74   Объявляет — const int32 Index2 = Indices[FaceIndex * 3 + 2];
75   Объявляет — const FVector3f& P0 = Positions[Index0];
76   Объявляет — const FVector3f& P1 = Positions[Index1];
77   Объявляет — const FVector3f& P2 = Positions[Index2];
78   Объявляет — const FVector2f& UV0 = UVs[Index0];
79   Объявляет — const FVector2f& UV1 = UVs[Index1];
80   Объявляет — const FVector2f& UV2 = UVs[Index2];
82   Объявляет — const FVector3f Edge1 = P1 - P0;
83   Объявляет — const FVector3f Edge2 = P2 - P0;
84   Объявляет — const FVector2f UVEdge1 = UV1 - UV0;
85   Объявляет — const FVector2f UVEdge2 = UV2 - UV0;
86   Объявляет — const float Det = UVEdge1.Y * UVEdge2.X - UVEdge1.X * UVEdge2.Y;
87   Если (FMath::Abs(Det) > UE_SMALL_NUMBER)
89     Объявляет — FVector3f TangentX = (-Edge1 * UVEdge2.Y + Edge2 * UVEdge1.Y) / Det;
90     Вызывает TangentX.Normalize()
91     Обновляет TangentX операцией *= с Edge1.Cross(Edge2).Size()
92     Обновляет Tangents[Index0] операцией += с TangentX
93     Обновляет Tangents[Index1] операцией += с TangentX
94     Обновляет Tangents[Index2] операцией += с TangentX
97 Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
99   Объявляет — FVector3f& TangentX = Tangents[Index];
100   Объявляет — const FVector3f& Normal = Normals[Index];
101   Обновляет TangentX операцией -= с Normal * Normal.Dot(TangentX)
102   Записывает в TangentX значение TangentX.GetSafeNormal(UE_SMALL_NUMBER, FVector3f(1.0f, 0.0f, 0.0f))
104 Возвращает Tangents
```

<a id="sym-635172"></a>

## UE::GeometryCacheHelpers::Private::GetPackedNormals

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 107 · function

```
TArray<FPackedNormal> UE::GeometryCacheHelpers::Private::GetPackedNormals(TConstArrayView<FVector3f> Normals)
```

AST · строки 107–116

```
109 Объявляет — TArray<FPackedNormal> PackedNormals;
110 Вызывает PackedNormals.SetNumUninitialized(Normals.Num())
111 Цикл — for (int32 Index = 0; Index < Normals.Num(); ++Index)
113   Записывает в PackedNormals[Index] значение Normals[Index]
115 Возвращает PackedNormals
```

<a id="sym-635173"></a>

## UE::GeometryCacheHelpers::Private::GetNumVertices

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 118 · function

```
int32 UE::GeometryCacheHelpers::Private::GetNumVertices(const FSkeletalMeshLODRenderData & LODData)
```

AST · строки 118–126

```
120 Объявляет — int32 NumVertices = 0;
121 Перебор — for(const FSkelMeshRenderSection& Section : LODData.RenderSections)
123   Обновляет NumVertices операцией += с Section.NumVertices
125 Возвращает NumVertices
```

<a id="sym-635174"></a>

## UE::GeometryCacheHelpers::Private::GetUV0s

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 128 · function

```
TArray<FVector2f> UE::GeometryCacheHelpers::Private::GetUV0s(const FSkeletalMeshLODRenderData & LODData)
```

AST · строки 128–139

```
130 Объявляет — TArray<FVector2f> UV0s;
131 Объявляет — const FStaticMeshVertexBuffer& StaticMeshVertexBuffer = LODData.StaticVertexBuffers.StaticMeshVertexBuffer;
132 Объявляет — const int32 NumVertices = StaticMeshVertexBuffer.GetNumVertices();
133 Вызывает UV0s.SetNumZeroed(NumVertices)
134 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
136   Записывает в UV0s[Index] значение StaticMeshVertexBuffer.GetVertexUV(Index, 0)
138 Возвращает UV0s
```

<a id="sym-635175"></a>

## UE::GeometryCacheHelpers::Private::GetColors

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 141 · function

```
TArray<FColor> UE::GeometryCacheHelpers::Private::GetColors(const FSkeletalMeshLODRenderData & LODData,int32 NumVertices)
```

AST · строки 141–161

```
143 Объявляет — TArray<FColor> Colors;
144 Вызывает Colors.SetNum(NumVertices)
145 Объявляет — const FColorVertexBuffer& ColorVertexBuffer = LODData.StaticVertexBuffers.ColorVertexBuffer;
146 Если (ColorVertexBuffer.GetNumVertices() == NumVertices)
148   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
150     Записывает в Colors[Index] значение ColorVertexBuffer.VertexColor(Index)
153 Иначе
155   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
157     Записывает в Colors[Index] значение FColor::White
160 Возвращает Colors
```

<a id="sym-635176"></a>

## UE::GeometryCacheHelpers::Private::GetMaterialInterfaces

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 163 · function

```
TArray<TObjectPtr<UMaterialInterface>> UE::GeometryCacheHelpers::Private::GetMaterialInterfaces(const USkinnedAsset & Asset)
```

AST · строки 163–173

```
165 Объявляет — const TArray<FSkeletalMaterial>& Materials = Asset.GetMaterials();
166 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Interfaces;
167 Вызывает Interfaces.SetNum(Materials.Num())
168 Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
170   Записывает в Interfaces[Index] значение Materials[Index].MaterialInterface
172 Возвращает Interfaces
```

<a id="sym-635177"></a>

## UE::GeometryCacheHelpers::Private::GetBatchesInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 175 · function

```
TArray<FGeometryCacheMeshBatchInfo> UE::GeometryCacheHelpers::Private::GetBatchesInfo(const FSkeletalMeshLODRenderData & LODData,int32 MaterialOffset)
```

AST · строки 175–188

```
177 Объявляет — TArray<FGeometryCacheMeshBatchInfo> BatchesInfo;
178 Вызывает BatchesInfo.Reserve(LODData.RenderSections.Num())
179 Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
181   Объявляет — FGeometryCacheMeshBatchInfo BatchInfo;
182   Записывает в BatchInfo.StartIndex значение Section.BaseIndex
183   Записывает в BatchInfo.NumTriangles значение Section.NumTriangles
184   Записывает в BatchInfo.MaterialIndex значение Section.MaterialIndex + MaterialOffset
185   Вызывает BatchesInfo.Add(MoveTemp(BatchInfo))
187 Возвращает BatchesInfo
```

<a id="sym-635178"></a>

## UE::GeometryCacheHelpers::Private::GetImportedVertexNumbers

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 190 · function

```
TArray<uint32> UE::GeometryCacheHelpers::Private::GetImportedVertexNumbers(const USkinnedAsset & Asset,int32 LODIndex)
```

AST · строки 190–200

```
192 Объявляет — const FSkeletalMeshModel* const ImportedModel = Asset.GetImportedModel();
193 Если (!ImportedModel || !ImportedModel->LODModels.IsValidIndex(LODIndex))
195   Возвращает TArray<uint32>()
197 Объявляет — const FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
198 Объявляет — const TArray<int32>& Map = LODModel.MeshToImportVertexMap;
199 Возвращает TArray<uint32>(reinterpret_cast<const uint32*>(Map.GetData()), Map.Num())
```

<a id="sym-635179"></a>

## UE::GeometryCacheHelpers::Private::GetSubArray

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 203 · function

```
TArray<T> UE::GeometryCacheHelpers::Private::GetSubArray(const TArray<T> & Array,int32 Start,int32 End)
```

AST · строки 203–212

```
205 Если (Start >= End || Start >= Array.Num())
207   Возвращает TArray<T>()
209 Записывает в Start значение FMath::Clamp(Start, 0, Array.Num() - 1)
210 Записывает в End значение FMath::Clamp(End, 0, Array.Num())
211 Возвращает TArray<T>(Array.GetData() + Start, End - Start)
```

<a id="sym-635180"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 215 · function

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter(UGeometryCache & OutCache)
```

AST · строки 215–218

```
216 Инициализирует — : FGeometryCacheConstantTopologyWriter(OutCache, FConfig())
217 Пустое тело функции.
```

<a id="sym-635181"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 220 · function

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter(UGeometryCache & OutCache,const FConfig & InConfig)
```

AST · строки 220–226

```
221 Инициализирует — : Cache(&OutCache) , Config(InConfig)
224 Вызывает Cache->ClearForReimporting()
225 Вызывает Cache->Materials.Empty()
```

<a id="sym-635182"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::~FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 228 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::~FGeometryCacheConstantTopologyWriter()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635183"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 231 · function

```
FTrackWriter & UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddTrackWriter(FName TrackName)
```

Возвращает результат TrackWriters.Emplace_GetRef с аргументами *this, TrackName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 231–234

```
233 Возвращает TrackWriters.Emplace_GetRef(*this, TrackName)
```

<a id="sym-635184"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 236 · function

```
FTrackWriter & UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetTrackWriter(int32 TrackIndex)
```

Возвращает результат индексирования TrackWriters значением TrackIndex. Проверка допустимости индекса внутри оператора [] зависит от типа TrackWriters.

Границы Ctags · строки 236–239

```
238 Возвращает TrackWriters[TrackIndex]
```

<a id="sym-635185"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumTracks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 241 · function

```
int32 UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumTracks() const
```

Возвращает результат TrackWriters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает TrackWriters.Num()
```

<a id="sym-635186"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 246 · function

```
void UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddMaterials(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials)
```

AST · строки 246–253

```
248 Если (!Cache.IsValid())
250   Завершает вызов без значения
252 Вызывает Cache->Materials.Append(InMaterials)
```

<a id="sym-635187"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 255 · function

```
int32 UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumMaterials() const
```

AST · строки 255–258

```
257 Возвращает Cache.IsValid() ? Cache->Materials.Num() : 0
```

<a id="sym-635188"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::FTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 260 · function

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::FTrackWriter(FGeometryCacheConstantTopologyWriter & InOwner,FName TrackName)
```

Границы Ctags · строки 260–274

```
263 Объявляет — UGeometryCache* const CachePtr = Owner->Cache.Get();
264 Если (!CachePtr)
266   Завершает вызов без значения
268 Объявляет — const FString BaseName = CachePtr->GetName();
269 Если (TrackName.IsNone())
271   Записывает в TrackName значение MakeUniqueObjectName(CachePtr, UGeometryCacheTrackStreamable::StaticClass(), FName(BaseName + FString(TEXT("_Track"))))
273 Записывает в Track значение TStrongObjectPtr(NewObject<UGeometryCacheTrackStreamable>(CachePtr, TrackName, RF_Public))
```

<a id="sym-635189"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::~FTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 276 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::~FTrackWriter()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635190"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 278 · function

```
bool UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose(TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

Границы Ctags · строки 278–299

```
280 Если (!Owner->Cache.IsValid() || !Track.IsValid())
282   Возвращает false
284 Объявляет — const int32 NumFrames = PositionsToMoveFrom.Num();
285 Если (NumFrames == 0)
287   Возвращает false
289 Объявляет — const uint32 NumVertices = PositionsToMoveFrom[0].Num();
290 Вызывает checkSlow(FMath::Max(Indices) < NumVertices)
292 Объявляет — TArray<FFrameData> Frames;
293 Вызывает Frames.SetNum(NumFrames)
294 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
296   Записывает в Frames[Frame].Positions значение MoveTemp(PositionsToMoveFrom[Frame])
298 Возвращает WriteAndClose(Frames)
```

<a id="sym-635191"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 301 · function

```
bool UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose(TArrayView<FFrameData> FramesToMoveFrom)
```

Возвращает результат WriteAndClose с аргументами FramesToMoveFrom, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 301–304

```
303 Возвращает WriteAndClose(FramesToMoveFrom, {})
```

<a id="sym-635192"></a>

## UE::GeometryCacheHelpers::FTrackWriter::WriteAndClose

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 306 · function

```
bool UE::GeometryCacheHelpers::FTrackWriter::WriteAndClose(TArrayView<FFrameData> FramesToMoveFrom,const TArray<FVisibilitySample> & VisibilitySamples)
```

AST · строки 306–449

```
308 Если (!Owner->Cache.IsValid() || !Track.IsValid())
310   Возвращает false
312 Объявляет — const int32 NumFrames = FramesToMoveFrom.Num();
313 Если (NumFrames == 0)
315   Возвращает false
317 Объявляет — const uint32 NumVertices = FramesToMoveFrom[0].Positions.Num();
318 Вызывает checkSlow(FMath::Max(Indices) < NumVertices)
319 Объявляет — const bool bHasUV0 = !UVs.IsEmpty();
320 Если (bHasUV0 && UVs.Num() != NumVertices)
322   Вызывает UE_LOGF(LogGeometryCacheWriter, Error, "The number of UVs does not match the number of vertices")
323   Возвращает false
325 Объявляет — const bool bHasColor0 = !Colors.IsEmpty();
326 Если (bHasColor0 && Colors.Num() != NumVertices)
328   Вызывает UE_LOGF(LogGeometryCacheWriter, Error, "The number of colors does not match the number of vertices")
329   Возвращает false
331 Объявляет — const bool bHasImportedVertexNumbers = !ImportedVertexNumbers.IsEmpty();
332 Если (bHasImportedVertexNumbers && ImportedVertexNumbers.Num() != NumVertices)
334   Вызывает UE_LOGF(LogGeometryCacheWriter, Error, "The number of imported vertex numbers does not match the number of vertices")
335   Возвращает false
338 Объявляет — UGeometryCacheTrackStreamable* TrackStreamable = CastChecked<UGeometryCacheTrackStreamable>(Track.Get());
339 Если (!TrackStreamable)
341   Возвращает false
344 Объявляет — UGeometryCache* const CachePtr = Owner->Cache.Get();
345 Объявляет — const FString BaseName = CachePtr->GetName();
346 Объявляет — const FName CodecName = MakeUniqueObjectName(CachePtr, UGeometryCacheCodecV1::StaticClass(), FName(BaseName + FString(TEXT("_Codec"))));
347 Объявляет — UGeometryCacheCodecV1* Codec = NewObject<UGeometryCacheCodecV1>(Track.Get(), CodecName, RF_Public);
348 Объявляет — const FConfig& ConfigRef = Owner->Config;
349 Вызывает Codec->InitializeEncoder(ConfigRef.PositionPrecision, ConfigRef.TextureCoordinatesNumberOfBits)
351 Объявляет — constexpr bool bApplyConstantTopologyOptimizations = true;
352 Объявляет — constexpr bool bCalculateMotionVectors = false;
353 Объявляет — constexpr bool bOptimizeIndexBuffers = false;
354 Вызывает TrackStreamable->BeginCoding(Codec, bApplyConstantTopologyOptimizations, bCalculateMotionVectors, bOptimizeIndexBuffers)
356 Объявляет — using namespace Private;
357 Объявляет — int32 MaxRecordedFrame = -1;
358 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
360   Объявляет — const float Time = static_cast<float>(Frame) / ConfigRef.FPS;
361   Объявляет — FFrameData& FrameData = FramesToMoveFrom[Frame];
362   Если (FrameData.Positions.Num() != NumVertices)
364     Вызывает UE_LOGF(LogGeometryCacheWriter, Error, "The number of vertices at Frame %d does not match that at Frame 0. Finishing up.", Frame)
365     Выходит из ближайшего цикла или switch — break;
367   Объявляет — FGeometryCacheMeshData MeshData;
368   Записывает в MeshData.Positions значение MoveTemp(FramesToMoveFrom[Frame].Positions)
369   Записывает в MeshData.Indices значение Indices
370   Записывает в MeshData.BoundingBox значение GetBoundingBox(MeshData.Positions)
372   Записывает в MeshData.VertexInfo.bHasUV0 значение bHasUV0
373   Если (bHasUV0)
375     Записывает в MeshData.TextureCoordinates значение UVs
377   Записывает в MeshData.VertexInfo.bHasColor0 значение bHasColor0
378   Если (bHasColor0)
380     Записывает в MeshData.Colors значение Colors
382   Записывает в MeshData.VertexInfo.bHasImportedVertexNumbers значение bHasImportedVertexNumbers
383   Если (bHasImportedVertexNumbers)
385     Записывает в MeshData.ImportedVertexNumbers значение ImportedVertexNumbers
388   Если (bHasUV0)
390     Если (FrameData.Normals.Num() == NumVertices)
392       Если (FrameData.TangentsX.Num() == NumVertices)
394         Записывает в MeshData.VertexInfo.bHasTangentX значение true
395         Записывает в MeshData.TangentsX значение GetPackedNormals(MoveTemp(FrameData.TangentsX))
397       Иначе
399         Если (!FrameData.TangentsX.IsEmpty())
401           Вызывает UE_LOGF(LogGeometryCacheWriter, Error, "The number of TangentsX at Frame %d does not match that at Frame 0.", Frame)
403         Записывает в MeshData.VertexInfo.bHasTangentX значение true
404         Записывает в MeshData.TangentsX значение GetPackedNormals(ComputeTangentsX(MeshData.Indices, MeshData.Positions, FrameData.Normals, UVs))
406       Записывает в MeshData.VertexInfo.bHasTangentZ значение true
407       Записывает в MeshData.TangentsZ значение GetPackedNormals(MoveTemp(FrameData.Normals))
409     Иначе
411       Если (!FrameData.Normals.IsEmpty())
413         Вызывает UE_LOGF(LogGeometryCacheWriter, Error, "The number of normals at Frame %d does not match that at Frame 0", Frame)
415       Записывает в MeshData.VertexInfo.bHasTangentZ значение true
416       Объявляет — const TArray<FVector3f> Normals = ComputeNormals(MeshData.Indices, MeshData.Positions);
417       Записывает в MeshData.TangentsZ значение GetPackedNormals(Normals)
418       Записывает в MeshData.VertexInfo.bHasTangentX значение true
419       Записывает в MeshData.TangentsX значение GetPackedNormals(ComputeTangentsX(MeshData.Indices, MeshData.Positions, Normals, UVs))
423   Записывает в MeshData.BatchesInfo значение BatchesInfo
425   Объявляет — constexpr bool bConstTopology = true;
426   Вызывает TrackStreamable->AddMeshSample(MeshData, Time, bConstTopology)
428   Записывает в MaxRecordedFrame значение Frame
430 Вызывает check(MaxRecordedFrame >= 0)
431 Объявляет — TArray<FMatrix> Mats { FMatrix::Identity, FMatrix::Identity };
432 Объявляет — TArray<float> MatTimes { 0.0f, static_cast<float>(MaxRecordedFrame) / ConfigRef.FPS };
433 Вызывает TrackStreamable->SetMatrixSamples(Mats, MatTimes)
435 Перебор — for (const FVisibilitySample& Sample : VisibilitySamples)
437   Объявляет — const float Time = static_cast<float>(Sample.FrameIndex) / ConfigRef.FPS;
438   Вызывает TrackStreamable->AddVisibilitySample(Sample.bVisible, Time)
441 Если (ensureAlways(TrackStreamable->EndCoding()))
443   Вызывает CachePtr->AddTrack(TrackStreamable)
444   Вызывает CachePtr->SetFrameStartEnd(0, MaxRecordedFrame)
447 Вызывает Track.Reset()
448 Возвращает true
```

<a id="sym-635193"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 451 · function

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset(FGeometryCacheConstantTopologyWriter & Writer,const USkinnedAsset & Asset)
```

AST · строки 451–455

```
453 Объявляет — constexpr int32 LODIndex = 0;
454 Возвращает AddTrackWriterFromSkinnedAssetAndMaterials(Writer, Asset, LODIndex, {})
```

<a id="sym-635194"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAssetAndMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 457 · function

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAssetAndMaterials(FGeometryCacheConstantTopologyWriter & Writer,const USkinnedAsset & Asset,int32 LODIndex,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

AST · строки 457–492

```
459 Объявляет — const FSkeletalMeshRenderData* RenderData = Asset.GetResourceForRendering();
460 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LODIndex))
462   Возвращает INDEX_NONE
464 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
466 Объявляет — TArray<uint32> Indices;
467 Вызывает LODData.MultiSizeIndexContainer.GetIndexBuffer(Indices)
468 Объявляет — using namespace Private;
469 Объявляет — const int32 NumVertices = GetNumVertices(LODData);
470 Объявляет — const TArray<FVector2f> UVs = GetUV0s(LODData);
471 Объявляет — const TArray<FColor> Colors = GetColors(LODData, NumVertices);
473 Объявляет — FTrackWriter& TrackWriter = Writer.AddTrackWriter();
474 Записывает в TrackWriter.Indices значение Indices
475 Записывает в TrackWriter.UVs значение UVs
476 Записывает в TrackWriter.Colors значение Colors
477 Записывает в TrackWriter.ImportedVertexNumbers значение GetImportedVertexNumbers(Asset, LODIndex)
478 Объявляет — const int32 MaterialOffset = Writer.GetNumMaterials();
479 Записывает в TrackWriter.BatchesInfo значение GetBatchesInfo(LODData, MaterialOffset)
481 Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetMaterials = GetMaterialInterfaces(Asset);
482 Если (Materials.Num() == AssetMaterials.Num())
484   Вызывает Writer.AddMaterials(Materials)
486 Иначе
488   Вызывает Writer.AddMaterials(AssetMaterials)
491 Возвращает Writer.GetNumTracks() - 1
```

<a id="sym-635195"></a>

## UE::GeometryCacheHelpers::AddTrackWritersFromTemplateCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 494 · function

```
int32 UE::GeometryCacheHelpers::AddTrackWritersFromTemplateCache(FGeometryCacheConstantTopologyWriter & Writer,const UGeometryCache & TemplateCache)
```

AST · строки 494–521

```
496 Объявляет — int32 NumAddedTracks = 0;
497 Перебор — for (TObjectPtr<UGeometryCacheTrack> Track : TemplateCache.Tracks)
499   Если (!Track)
501     Переходит к следующей итерации — continue;
503   Объявляет — FGeometryCacheMeshData MeshData;
504   Объявляет — const bool bSuccess = Track->GetMeshDataAtSampleIndex(0, MeshData);
505   Если (!bSuccess)
507     Переходит к следующей итерации — continue;
510   Объявляет — FTrackWriter& TrackWriter = Writer.AddTrackWriter(FName(*Track->GetName()));
511   Записывает в TrackWriter.Indices значение MeshData.Indices
512   Записывает в TrackWriter.UVs значение MeshData.TextureCoordinates
513   Записывает в TrackWriter.Colors значение MeshData.Colors
514   Записывает в TrackWriter.ImportedVertexNumbers значение MeshData.ImportedVertexNumbers
515   Записывает в TrackWriter.BatchesInfo значение MeshData.BatchesInfo
516   Операция — NumAddedTracks++
519 Вызывает Writer.AddMaterials(TemplateCache.Materials)
520 Возвращает NumAddedTracks
```

<a id="sym-635196"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromStaticMesh

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 523 · function

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromStaticMesh(FGeometryCacheConstantTopologyWriter & Writer,const UStaticMesh & Asset)
```

AST · строки 523–527

```
525 Объявляет — constexpr int32 LODIndex = 0;
526 Возвращает AddTrackWriterFromStaticMeshAndMaterials(Writer, Asset, LODIndex, {})
```

<a id="sym-635197"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromStaticMeshAndMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheConstantTopologyWriter.cpp, строка 529 · function

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromStaticMeshAndMaterials(FGeometryCacheConstantTopologyWriter & Writer,const UStaticMesh & StaticMesh,int32 LODIndex,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

AST · строки 529–593

```
535 Объявляет — FMeshDescription* MeshDescription = nullptr;
536 Ветка препроцессора — #if WITH_EDITORONLY_DATA
537   Записывает в MeshDescription значение StaticMesh.GetMeshDescription(LODIndex)
539 Если (!MeshDescription)
541   Возвращает INDEX_NONE
544 Объявляет — FMeshDescriptionToDynamicMesh Converter;
545 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
546 Вызывает Converter.Convert(MeshDescription, DynamicMesh)
547 Объявляет — const int VertexCount = DynamicMesh.VertexCount();
548 Объявляет — const int TriangleCount = DynamicMesh.TriangleCount();
550 Объявляет — FTrackWriter& TrackWriter = Writer.AddTrackWriter();
551 Объявляет — TArray<uint32> Indices;
552 Объявляет — TArray<FVector2f> UVs;
553 Объявляет — TArray<FColor> Colors;
555 Вызывает Indices.SetNumUninitialized(3 * TriangleCount)
556 Цикл — for (int32 TriIdx = 0; TriIdx < TriangleCount; ++TriIdx)
558   Объявляет — const UE::Geometry::FIndex3i& Tri = DynamicMesh.GetTriangle(TriIdx);
559   Цикл — for (int32 CornerIdx = 0; CornerIdx < 3; ++CornerIdx)
561     Записывает в Indices[3 * TriIdx + CornerIdx] значение Tri[CornerIdx]
565 Записывает в TrackWriter.Indices значение MoveTemp(Indices)
566 Вызывает UVs.SetNumUninitialized(VertexCount)
567 Вызывает Colors.SetNumUninitialized(VertexCount)
568 Вызывает TrackWriter.ImportedVertexNumbers.SetNum(VertexCount)
569 Цикл — for (int VertexIdx = 0; VertexIdx < VertexCount; ++VertexIdx)
571   Записывает в TrackWriter.ImportedVertexNumbers[VertexIdx] значение VertexIdx
572   Записывает в UVs[VertexIdx] значение DynamicMesh.GetVertexUV(VertexIdx)
573   Записывает в Colors[VertexIdx] значение FLinearColor(DynamicMesh.GetVertexColor(VertexIdx)).ToFColor(false)
575 Записывает в TrackWriter.UVs значение MoveTemp(UVs)
576 Записывает в TrackWriter.Colors значение MoveTemp(Colors)
578 Объявляет — const int32 MaterialOffset = Writer.GetNumMaterials();
579 Объявляет — const TArray<FStaticMaterial>& AssetMaterials = StaticMesh.GetStaticMaterials();
580 Объявляет — TArray<TObjectPtr<UMaterialInterface>> MaterialPtrs;
581 Перебор — for (const FStaticMaterial& Mat : AssetMaterials)
583   Вызывает MaterialPtrs.Add(Mat.MaterialInterface)
585 Вызывает Writer.AddMaterials(MaterialPtrs)
587 Объявляет — FGeometryCacheMeshBatchInfo BatchInfo;
588 Записывает в BatchInfo.StartIndex значение 0
589 Записывает в BatchInfo.NumTriangles значение TriangleCount
590 Записывает в BatchInfo.MaterialIndex значение MaterialOffset
591 Вызывает TrackWriter.BatchesInfo.Add(BatchInfo)
592 Возвращает Writer.GetNumTracks() - 1
```

<a id="sym-635198"></a>

## UE::GeometryCache::Utils::GetGeometryCacheMeshDataFromMeshDescription

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheHelpers.cpp, строка 12 · function

```
void UE::GeometryCache::Utils::GetGeometryCacheMeshDataFromMeshDescription(FGeometryCacheMeshData & OutMeshData,FMeshDescription & MeshDescription,const FMeshDataConversionArguments & Args)
```

AST · строки 12–136

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetGeometryCacheMeshDataFromMeshDescription)
20 Вызывает OutMeshData.Positions.Reset()
21 Вызывает OutMeshData.TextureCoordinates.Reset()
22 Вызывает OutMeshData.TangentsX.Reset()
23 Вызывает OutMeshData.TangentsZ.Reset()
24 Вызывает OutMeshData.Colors.Reset()
25 Вызывает OutMeshData.Indices.Reset()
27 Вызывает OutMeshData.MotionVectors.Reset()
28 Вызывает OutMeshData.BatchesInfo.Reset()
29 Вызывает OutMeshData.BoundingBox.Init()
31 Записывает в OutMeshData.VertexInfo.bHasColor0 значение true
32 Записывает в OutMeshData.VertexInfo.bHasTangentX значение true
33 Записывает в OutMeshData.VertexInfo.bHasTangentZ значение true
34 Записывает в OutMeshData.VertexInfo.bHasUV0 значение true
36 Объявляет — FStaticMeshAttributes MeshDescriptionAttributes(MeshDescription);
38 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescriptionAttributes.GetVertexPositions();
39 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceNormals = MeshDescriptionAttributes.GetVertexInstanceNormals();
40 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceTangents = MeshDescriptionAttributes.GetVertexInstanceTangents();
41 Объявляет — TVertexInstanceAttributesConstRef<float> VertexInstanceBinormalSigns = MeshDescriptionAttributes.GetVertexInstanceBinormalSigns();
42 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = MeshDescriptionAttributes.GetVertexInstanceColors();
43 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = MeshDescriptionAttributes.GetVertexInstanceUVs();
45 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceVelocities = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Velocity );
49 Объявляет — const bool bHasVelocities = Args.bUseVelocitiesAsMotionVectors && VertexInstanceVelocities.IsValid();
50 Записывает в OutMeshData.VertexInfo.bHasMotionVectors значение bHasVelocities
52 Объявляет — const int32 NumVertices = MeshDescription.Vertices().Num();
53 Объявляет — const int32 NumTriangles = MeshDescription.Triangles().Num();
54 Объявляет — const int32 NumMeshDataVertices = NumTriangles * 3;
56 Вызывает OutMeshData.Positions.Reserve(NumVertices)
57 Вызывает OutMeshData.Indices.Reserve(NumMeshDataVertices)
58 Вызывает OutMeshData.TangentsZ.Reserve(NumMeshDataVertices)
59 Вызывает OutMeshData.Colors.Reserve(NumMeshDataVertices)
60 Вызывает OutMeshData.TextureCoordinates.Reserve(NumMeshDataVertices)
61 Если (bHasVelocities)
63   Вызывает OutMeshData.MotionVectors.Reserve(NumMeshDataVertices)
66 Объявляет — const bool bHasImportedVertexNumbers = (NumVertices > 0) && Args.bStoreImportedVertexNumbers;
67 Если (bHasImportedVertexNumbers)
69   Вызывает OutMeshData.ImportedVertexNumbers.Reserve(NumMeshDataVertices)
72 Объявляет — FBox BoundingBox(EForceInit::ForceInitToZero);
73 Объявляет — int32 VertexIndex = 0;
74 Объявляет — int32 MaterialIndex = Args.MaterialOffset;
75 Перебор — for (FPolygonGroupID PolygonGroupID : MeshDescription.PolygonGroups().GetElementIDs())
78   Если (MeshDescription.GetNumPolygonGroupPolygons(PolygonGroupID) == 0)
80     Переходит к следующей итерации — continue;
83   Объявляет — FGeometryCacheMeshBatchInfo BatchInfo;
84   Записывает в BatchInfo.StartIndex значение OutMeshData.Indices.Num()
85   Записывает в BatchInfo.MaterialIndex значение MaterialIndex++
87   Объявляет — int32 TriangleCount = 0;
88   Перебор — for (FPolygonID PolygonID : MeshDescription.GetPolygonGroupPolygonIDs(PolygonGroupID))
90     Перебор — for (FTriangleID TriangleID : MeshDescription.GetPolygonTriangles(PolygonID))
92       Перебор — for (FVertexInstanceID VertexInstanceID : MeshDescription.GetTriangleVertexInstances(TriangleID))
94         Объявляет — FVertexID VertexID = MeshDescription.GetVertexInstanceVertex(VertexInstanceID);
95         Объявляет — const FVector3f& Position = VertexPositions[VertexID];
96         Вызывает OutMeshData.Positions.Add(Position)
97         Обновляет BoundingBox операцией += с (FVector)Position
99         Если (bHasImportedVertexNumbers)
101           Вызывает OutMeshData.ImportedVertexNumbers.Add(VertexID)
104         Вызывает OutMeshData.Indices.Add(VertexIndex++)
106         Объявляет — FPackedNormal Normal = VertexInstanceNormals[VertexInstanceID];
107         Записывает в Normal.Vector.W значение VertexInstanceBinormalSigns[VertexInstanceID] < 0 ? -127 : 127
108         Вызывает OutMeshData.TangentsZ.Add(Normal)
109         Вызывает OutMeshData.TangentsX.Add(VertexInstanceTangents[VertexInstanceID])
111         Объявляет — const bool bSRGB = true;
112         Вызывает OutMeshData.Colors.Add(FLinearColor(VertexInstanceColors[VertexInstanceID]).ToFColor(bSRGB))
115         Объявляет — const int32 UVIndex = 0;
116         Вызывает OutMeshData.TextureCoordinates.Add(VertexInstanceUVs.Get(VertexInstanceID, UVIndex))
118         Если (bHasVelocities)
120           Объявляет — FVector3f MotionVector = VertexInstanceVelocities[VertexInstanceID];
121           Обновляет MotionVector операцией *= с (-1.f / Args.FramesPerSecond)
123           Вызывает OutMeshData.MotionVectors.Add(MotionVector)
127       Операция — ++TriangleCount
131   Записывает в OutMeshData.BoundingBox значение (FBox3f)BoundingBox
133   Записывает в BatchInfo.NumTriangles значение TriangleCount
134   Вызывает OutMeshData.BatchesInfo.Add(BatchInfo)
```

<a id="sym-635199"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheMeshData.cpp, строка 14 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCacheMeshData & Mesh)
```

Границы Ctags · строки 14–131

```
16 Вызывает Ar.UsingCustomVersion(FGeometryObjectVersion::GUID)
18 Объявляет — int32 NumVertices = 0;
20 Если (Ar.IsSaving())
22   Записывает в NumVertices значение Mesh.Positions.Num()
23   Вызывает checkf(Mesh.VertexInfo.bHasMotionVectors == false || Mesh.MotionVectors.Num() == Mesh.Positions.Num(), TEXT("Mesh is flagged as having motion vectors but the number of motion vectors does not match the number of vertices"))
29 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeserializeMetadata)
30 Операция — Ar << Mesh.BoundingBox
31 Операция — Ar << Mesh.BatchesInfo
32 Операция — Ar << Mesh.VertexInfo
36 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeserializeVertices)
38 Операция — Ar << NumVertices
39 Если (Ar.IsLoading())
41   Вызывает Mesh.Positions.SetNumUninitialized(NumVertices)
43   Если (Mesh.VertexInfo.bHasUV0)
45     Вызывает Mesh.TextureCoordinates.SetNumUninitialized(NumVertices)
48   Если (Mesh.VertexInfo.bHasTangentX)
50     Вызывает Mesh.TangentsX.SetNumUninitialized(NumVertices)
53   Если (Mesh.VertexInfo.bHasTangentZ)
55     Вызывает Mesh.TangentsZ.SetNumUninitialized(NumVertices)
58   Если (Mesh.VertexInfo.bHasColor0)
60     Вызывает Mesh.Colors.SetNumUninitialized(NumVertices)
63   Если (Mesh.VertexInfo.bHasImportedVertexNumbers)
65     Вызывает Mesh.ImportedVertexNumbers.SetNumUninitialized(NumVertices)
68   Если (Mesh.VertexInfo.bHasMotionVectors)
70     Вызывает Mesh.MotionVectors.SetNumUninitialized(NumVertices)
74 Если (Mesh.Positions.Num() > 0)
76   Вызывает Ar.Serialize(&Mesh.Positions[0], Mesh.Positions.Num() * Mesh.Positions.GetTypeSize())
78   Если (Mesh.VertexInfo.bHasUV0)
80     Вызывает Ar.Serialize(&Mesh.TextureCoordinates[0], Mesh.TextureCoordinates.Num() * Mesh.TextureCoordinates.GetTypeSize())
83   Если (Mesh.VertexInfo.bHasTangentX)
85     Вызывает Ar.Serialize(&Mesh.TangentsX[0], Mesh.TangentsX.Num() * Mesh.TangentsX.GetTypeSize())
88   Если (Mesh.VertexInfo.bHasTangentZ)
90     Вызывает Ar.Serialize(&Mesh.TangentsZ[0], Mesh.TangentsZ.Num() * Mesh.TangentsZ.GetTypeSize())
93   Если (Mesh.VertexInfo.bHasColor0)
95     Вызывает Ar.Serialize(&Mesh.Colors[0], Mesh.Colors.Num() * Mesh.Colors.GetTypeSize())
98   Если (Mesh.VertexInfo.bHasImportedVertexNumbers)
100     Вызывает Ar.Serialize(&Mesh.ImportedVertexNumbers[0], Mesh.ImportedVertexNumbers.Num() * Mesh.ImportedVertexNumbers.GetTypeSize())
103   Если (Mesh.VertexInfo.bHasMotionVectors)
105     Вызывает Ar.Serialize(&Mesh.MotionVectors[0], Mesh.MotionVectors.Num()*Mesh.MotionVectors.GetTypeSize())
114 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeserializeIndices)
115 Объявляет — int32 NumIndices = Mesh.Indices.Num();
116 Операция — Ar << NumIndices
118 Если (Ar.IsLoading())
120   Вызывает Mesh.Indices.Empty(NumIndices)
121   Вызывает Mesh.Indices.AddUninitialized(NumIndices)
124 Если (Mesh.Indices.Num() > 0)
126   Вызывает Ar.Serialize(&Mesh.Indices[0], Mesh.Indices.Num() * sizeof(uint32))
130 Возвращает Ar
```

<a id="sym-635200"></a>

## FGeometryCacheMeshData::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheMeshData.cpp, строка 133 · function

```
uint64 FGeometryCacheMeshData::GetHash() const
```

AST · строки 133–161

```
135 Если (Hash != 0)
137   Возвращает Hash
140 Если (Positions.Num() > 0)
142   Записывает в Hash значение CityHash64((char*) Positions.GetData(), Positions.Num() * sizeof(FVector3f))
145 Если (TextureCoordinates.Num() > 0)
147   Записывает в Hash значение CityHash64WithSeed((char*) TextureCoordinates.GetData(), TextureCoordinates.Num() * sizeof(FVector2f), Hash)
150 Если (TangentsZ.Num() > 0)
152   Записывает в Hash значение CityHash64WithSeed((char*) TangentsZ.GetData(), TangentsZ.Num() * sizeof(FPackedNormal), Hash)
155 Если (BatchesInfo.Num() > 0)
157   Записывает в Hash значение CityHash64WithSeed((char*) BatchesInfo.GetData(), BatchesInfo.Num() * sizeof(FGeometryCacheMeshBatchInfo), Hash)
160 Возвращает Hash
```

<a id="sym-635201"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FGeometryCacheModule,GeometryCache)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-635202"></a>

## FGeometryCacheModule::StartupModule

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheModule.cpp, строка 15 · function

```
void FGeometryCacheModule::StartupModule()
```

AST · строки 15–28

```
17 Вызывает LLM_SCOPE_BYTAG(GeometryCache)
19 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — FGeometryCacheEdModule& Module = FModuleManager::LoadModuleChecked<FGeometryCacheEdModule>(TEXT("GeometryCacheEd"));
23 Вызывает IGeometryCacheStreamingManager::Register()
25 Вызывает FCodecV1Decoder::InitLUT()
27 Вызывает UNiagaraGeometryCacheRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

<a id="sym-635203"></a>

## FGeometryCacheModule::ShutdownModule

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheModule.cpp, строка 30 · function

```
void FGeometryCacheModule::ShutdownModule()
```

Передаёт управление IGeometryCacheStreamingManager::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает IGeometryCacheStreamingManager::Unregister()
```

<a id="sym-635204"></a>

## FCodecGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 11 · function

```
void FCodecGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

AST · строки 11–26

```
13 Объявляет — FGeometryCacheCodecEncodeArguments Args( MeshData, SampleTime, bSameTopologyAsPrevious );
19 Вызывает Track->Codec->CodeFrame(Args)
20 Вызывает Track->Samples.Add(FGeometryCacheTrackStreamableSampleInfo( SampleTime, (FBox)MeshData.BoundingBox, MeshData.Positions.Num(), MeshData.Indices.Num() ))
```

<a id="sym-635205"></a>

## FOptimizeGeometryCachePreprocessor::FOptimizeGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 28 · function

```
FOptimizeGeometryCachePreprocessor::FOptimizeGeometryCachePreprocessor(FGeometryCachePreprocessor * SetDownStreamProcessor,bool bSetForceSingleOptimization,bool bInOptimizeIndexBuffers)
```

AST · строки 28–34

```
29 Инициализирует — : FGeometryCachePreprocessor(SetDownStreamProcessor), NumFramesInBuffer(0), MeshUtilities(FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities")), bForceSingleOptimization(bSetForceSingleOptimization), bOptimizeIndexBuffers(bInOptimizeIndexBuffers)
33 Вызывает BufferedFrames.AddDefaulted(64)
```

<a id="sym-635206"></a>

## FOptimizeGeometryCachePreprocessor::~FOptimizeGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 36 · function

```
FOptimizeGeometryCachePreprocessor::~FOptimizeGeometryCachePreprocessor()
```

AST · строки 36–43

```
39 Если (NumFramesInBuffer > 0)
41   Вызывает FlushBufferedFrames()
```

<a id="sym-635207"></a>

## FOptimizeGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 45 · function

```
void FOptimizeGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

AST · строки 45–57

```
48 Если (NumFramesInBuffer == 64 || (bSameTopologyAsPrevious == false && NumFramesInBuffer > 0) )
50   Вызывает FlushBufferedFrames()
54 Записывает в BufferedFrames[NumFramesInBuffer].MeshData значение MeshData
55 Записывает в BufferedFrames[NumFramesInBuffer].Time значение SampleTime
56 Операция — NumFramesInBuffer++
```

<a id="sym-635208"></a>

## FOptimizeGeometryCachePreprocessor::AreIndexedVerticesEqual

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 59 · function

```
bool FOptimizeGeometryCachePreprocessor::AreIndexedVerticesEqual(int32 IndexBufferIndexA,int32 IndexBufferIndexB)
```

AST · строки 59–143

```
62 Если (IndexBufferIndexA == IndexBufferIndexB)
64   Возвращает true
67 Объявляет — int VertexIndexA = BufferedFrames[0].MeshData.Indices[IndexBufferIndexA];
68 Объявляет — int VertexIndexB = BufferedFrames[0].MeshData.Indices[IndexBufferIndexB];
71 Если (VertexIndexA == VertexIndexB)
73   Возвращает true
77 Цикл — for (int32 Frame = 0; Frame < NumFramesInBuffer; Frame++)
79   Объявляет — const FVector3f& PositionA = BufferedFrames[Frame].MeshData.Positions[VertexIndexA];
80   Объявляет — const FVector3f& PositionB = BufferedFrames[Frame].MeshData.Positions[VertexIndexB];
82   Если (!PointsEqual(PositionA, PositionB, true))
84     Возвращает false
87   Если (BufferedFrames[Frame].MeshData.TangentsX.Num() > 0)
90     Объявляет — const FPackedNormal& TangentXA = BufferedFrames[Frame].MeshData.TangentsX[VertexIndexA];
91     Объявляет — const FPackedNormal& TangentXB = BufferedFrames[Frame].MeshData.TangentsX[VertexIndexB];
93     Если (TangentXA != TangentXB)
95       Возвращает false
99   Если (BufferedFrames[Frame].MeshData.TangentsZ.Num() > 0)
101     Объявляет — const FPackedNormal& TangentZA = BufferedFrames[Frame].MeshData.TangentsZ[VertexIndexA];
102     Объявляет — const FPackedNormal& TangentZB = BufferedFrames[Frame].MeshData.TangentsZ[VertexIndexB];
104     Если (TangentZA != TangentZB)
106       Возвращает false
110   Если (BufferedFrames[Frame].MeshData.Positions.Num() == BufferedFrames[Frame].MeshData.Colors.Num())
112     Объявляет — const FColor& ColorA = BufferedFrames[Frame].MeshData.Colors[VertexIndexA];
113     Объявляет — const FColor& ColorB = BufferedFrames[Frame].MeshData.Colors[VertexIndexB];
115     Если (ColorA != ColorB)
117       Возвращает false
121   Если (BufferedFrames[Frame].MeshData.Positions.Num() == BufferedFrames[Frame].MeshData.TextureCoordinates.Num())
123     Объявляет — const FVector2f& UVA = BufferedFrames[Frame].MeshData.TextureCoordinates[VertexIndexA];
124     Объявляет — const FVector2f& UVB = BufferedFrames[Frame].MeshData.TextureCoordinates[VertexIndexB];
126     Если (!UVsEqual(UVA, UVB))
128       Возвращает false
133   Если (BufferedFrames[Frame].MeshData.Positions.Num() == BufferedFrames[Frame].MeshData.MotionVectors.Num())
135     Если (!PointsEqual(BufferedFrames[Frame].MeshData.MotionVectors[VertexIndexA], BufferedFrames[Frame].MeshData.MotionVectors[VertexIndexB]))
137       Возвращает false
142 Возвращает true
```

<a id="sym-635209"></a>

## FOptimizeGeometryCachePreprocessor::FlushBufferedFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 145 · function

```
void FOptimizeGeometryCachePreprocessor::FlushBufferedFrames()
```

AST · строки 145–397

```
148 Вызывает check(NumFramesInBuffer > 0)
149 Цикл — for (int32 Frame = 1; Frame < NumFramesInBuffer; Frame++)
151   Вызывает checkf(BufferedFrames[Frame].MeshData.Positions.Num() == BufferedFrames[0].MeshData.Positions.Num(), TEXT("Topology was reported as constant but the vertex counts didn't match"))
152   Вызывает checkf(BufferedFrames[Frame].MeshData.Indices.Num() == BufferedFrames[0].MeshData.Indices.Num(), TEXT("Topology was reported as constant but the vertex counts didn't match"))
157 Объявляет — bool bSameTopology = false;
158 Если (bForceSingleOptimization == false || NewVerticesReordered.Num() == 0)
162   Объявляет — FOverlappingCorners OverlappingCorners;
164   Объявляет — const TArray<FVector3f>& Positions = BufferedFrames[0].MeshData.Positions;
165   Объявляет — const int32 NumVertices = Positions.Num();
166   Объявляет — const TArray<uint32>& Indices = BufferedFrames[0].MeshData.Indices;
167   Объявляет — const int32 NumIndices = Indices.Num();
169   Вызывает NewIndices.Reset(NumIndices)
171   Вызывает MeshUtilities.FindOverlappingCorners(OverlappingCorners, Positions, Indices, THRESH_POINTS_ARE_SAME)
174   Объявляет — TArray<int32> RemappingVertexList;
175   Вызывает RemappingVertexList.SetNumUninitialized(NumVertices)
176   Объявляет — TMap<int32, int32> FinalVerts;
177   Объявляет — TArray<int32> NewVertices;
180   Объявляет — const int32 NumFaces = NumIndices / 3;
181   Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
183     Объявляет — int32 VertexIndices[3];
185     Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
187       Объявляет — int32 WedgeIndex = FaceIndex * 3 + CornerIndex;
188       Объявляет — const TArray<int32>& SharedVertices = OverlappingCorners.FindIfOverlapping(WedgeIndex);
191       Объявляет — int32 Index = INDEX_NONE;
192       Цикл — for (int32 SharedId = 0; SharedId < SharedVertices.Num(); SharedId++)
194         Если (SharedVertices[SharedId] >= WedgeIndex)
197           Выходит из ближайшего цикла или switch — break;
201         Объявляет — const int32 *Location = FinalVerts.Find(SharedVertices[SharedId]);
202         Если (Location != NULL // if this is null the vertex was already shared and we'll visit it shared copy && AreIndexedVerticesEqual(WedgeIndex, SharedVertices[SharedId]))
205           Записывает в Index значение *Location
206           Выходит из ближайшего цикла или switch — break;
211       Если (Index == INDEX_NONE)
213         Записывает в Index значение NewVertices.Add(Indices[WedgeIndex])
214         Вызывает FinalVerts.Add(WedgeIndex, Index)
216       Записывает в VertexIndices[CornerIndex] значение Index
228     Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; CornerIndex++)
231       Вызывает NewIndices.Add(VertexIndices[CornerIndex])
235   Если (bOptimizeIndexBuffers)
237     Вызывает MeshUtilities.CacheOptimizeIndexBuffer(NewIndices)
242   Ветка препроцессора — #if 0
244     Объявляет — int32 NumTriangles = NewIndices.Num() / 3;
245     Цикл — for (int Idx = NumTriangles - 1; Idx >= 0; --Idx)
247       Объявляет — int32 SwapIdx = FMath::Rand() % (Idx + 1);
249       Цикл — for (int32 VertIdx = 0; VertIdx < 3; VertIdx++)
251         Объявляет — int32 temp = NewIndices[Idx * 3 + VertIdx];
252         Записывает в NewIndices[Idx * 3 + VertIdx] значение NewIndices[SwapIdx * 3 + VertIdx]
253         Записывает в NewIndices[SwapIdx * 3 + VertIdx] значение temp
262   Объявляет — TMap<int32, int32> VertexMapping;
263   Объявляет — int32 NextVertexId = 0;
264   Цикл — for (int32 IndexId = 0; IndexId < NewIndices.Num(); IndexId++)
267     Объявляет — int32 *ReorderedVertIdx = VertexMapping.Find(NewIndices[IndexId]);
268     Если (ReorderedVertIdx == nullptr)
271       Вызывает VertexMapping.Add(NewIndices[IndexId], NextVertexId)
272       Записывает в NewIndices[IndexId] значение NextVertexId
273       Операция — NextVertexId++
275     Иначе
277       Записывает в NewIndices[IndexId] значение *ReorderedVertIdx
281   Объявляет — TArray<int32> OldVerticesReordered(MoveTemp(NewVerticesReordered));
284   Вызывает NewVerticesReordered.SetNumUninitialized(NewVertices.Num())
285   Записывает в bSameTopology значение OldVerticesReordered.Num() == NewVerticesReordered.Num()
287   Перебор — for (const auto& Pair : VertexMapping)
289     Объявляет — int32 RemappedVertId = Pair.Value;
290     Записывает в NewVerticesReordered[RemappedVertId] значение NewVertices[Pair.Key]
291     Записывает в bSameTopology значение bSameTopology && (NewVerticesReordered[RemappedVertId] == OldVerticesReordered[RemappedVertId])
295 Цикл — for (int32 Frame = 0; Frame < NumFramesInBuffer; Frame++)
297   Объявляет — FGeometryCacheMeshData &OldMesh = BufferedFrames[Frame].MeshData;
298   Объявляет — FGeometryCacheMeshData NewMesh;
299   Записывает в NewMesh.BatchesInfo значение OldMesh.BatchesInfo
300   Записывает в NewMesh.BoundingBox значение OldMesh.BoundingBox
301   Записывает в NewMesh.VertexInfo значение OldMesh.VertexInfo
302   Записывает в NewMesh.Indices значение NewIndices
304   Объявляет — const bool bHasTangentsX = OldMesh.TangentsX.Num() > 0;
305   Объявляет — const bool bHasTangentsZ = OldMesh.TangentsZ.Num() > 0;
306   Объявляет — const bool bHasImportedVertexNumbers = OldMesh.ImportedVertexNumbers.Num() > 0;
308   Вызывает NewMesh.Positions.SetNumUninitialized(NewVerticesReordered.Num())
310   Если (bHasImportedVertexNumbers)
312     Вызывает NewMesh.ImportedVertexNumbers.SetNumUninitialized(NewVerticesReordered.Num())
315   Если (bHasTangentsX)
317     Вызывает NewMesh.TangentsX.SetNumUninitialized(NewVerticesReordered.Num())
320   Если (bHasTangentsZ)
322     Вызывает NewMesh.TangentsZ.SetNumUninitialized(NewVerticesReordered.Num())
325   Если (NewMesh.VertexInfo.bHasColor0)
327     Вызывает NewMesh.Colors.SetNumUninitialized(NewVerticesReordered.Num())
330   Если ( NewMesh.VertexInfo.bHasUV0)
332     Вызывает NewMesh.TextureCoordinates.SetNumUninitialized(NewVerticesReordered.Num())
335   Если (NewMesh.VertexInfo.bHasMotionVectors)
337     Вызывает NewMesh.MotionVectors.SetNumUninitialized(NewVerticesReordered.Num())
340   Объявляет — FBox3f Bounds(EForceInit::ForceInit);
341   Цикл — for (int32 i = 0; i < NewMesh.Positions.Num(); i++)
343     Записывает в NewMesh.Positions[i] значение OldMesh.Positions[NewVerticesReordered[i]]
344     Если (bHasImportedVertexNumbers)
346       Записывает в NewMesh.ImportedVertexNumbers[i] значение OldMesh.ImportedVertexNumbers[NewVerticesReordered[i]]
348     Если (bHasTangentsX)
350       Записывает в NewMesh.TangentsX[i] значение OldMesh.TangentsX[NewVerticesReordered[i]]
352     Если (bHasTangentsZ)
354       Записывает в NewMesh.TangentsZ[i] значение OldMesh.TangentsZ[NewVerticesReordered[i]]
356     Если (NewMesh.VertexInfo.bHasColor0)
358       Записывает в NewMesh.Colors[i] значение OldMesh.Colors[NewVerticesReordered[i]]
360     Если (NewMesh.VertexInfo.bHasUV0)
362       Записывает в NewMesh.TextureCoordinates[i] значение OldMesh.TextureCoordinates[NewVerticesReordered[i]]
365     Если (NewMesh.VertexInfo.bHasMotionVectors)
367       Записывает в NewMesh.MotionVectors[i] значение OldMesh.MotionVectors[NewVerticesReordered[i]]
368       Если (NewMesh.MotionVectors[i].ContainsNaN())
370         Записывает в NewMesh.MotionVectors[i] значение i > 0 ? NewMesh.MotionVectors[i - 1] : FVector3f::ZeroVector
373     Обновляет Bounds операцией += с NewMesh.Positions[i]
376   Записывает в NewMesh.BoundingBox значение Bounds
392   Объявляет — bool bIsSameTopologyAsPrevious = (Frame == 0 && !bForceSingleOptimization) ? bSameTopology : true;
393   Вызывает DownStreamProcessor->AddMeshSample(NewMesh, BufferedFrames[Frame].Time, bIsSameTopologyAsPrevious)
396 Записывает в NumFramesInBuffer значение 0
```

<a id="sym-635210"></a>

## FExplicitMotionVectorGeometryCachePreprocessor::~FExplicitMotionVectorGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 399 · function

```
FExplicitMotionVectorGeometryCachePreprocessor::~FExplicitMotionVectorGeometryCachePreprocessor()
```

AST · строки 399–413

```
402 Если (bHasPreviousFrame)
405   Если (PreviousFrame.MotionVectors.Num() != PreviousFrame.Positions.Num())
407     Вызывает PreviousFrame.MotionVectors.SetNumZeroed(PreviousFrame.Positions.Num())
409   Записывает в PreviousFrame.VertexInfo.bHasMotionVectors значение PreviousFrame.MotionVectors.Num() > 0
411   Вызывает DownStreamProcessor->AddMeshSample(PreviousFrame, PreviousFrameTime, bPreviousTopologySame)
```

<a id="sym-635211"></a>

## FExplicitMotionVectorGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.cpp, строка 415 · function

```
void FExplicitMotionVectorGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

AST · строки 415–443

```
417 Если (bHasPreviousFrame)
420   Если (bSameTopologyAsPrevious && PreviousFrame.MotionVectors.Num() != PreviousFrame.Positions.Num())
422     Вызывает PreviousFrame.MotionVectors.SetNumUninitialized(PreviousFrame.Positions.Num())
423     Цикл — for (int32 VertID = 0; VertID < PreviousFrame.Positions.Num(); VertID++)
425       Записывает в PreviousFrame.MotionVectors[VertID] значение MeshData.Positions[VertID] - PreviousFrame.Positions[VertID]
429   Иначе
429     Если (PreviousFrame.MotionVectors.Num() != PreviousFrame.Positions.Num())
431       Вызывает PreviousFrame.MotionVectors.SetNumZeroed(PreviousFrame.Positions.Num())
434   Записывает в PreviousFrame.VertexInfo.bHasMotionVectors значение PreviousFrame.MotionVectors.Num() > 0
435   Вызывает DownStreamProcessor->AddMeshSample(PreviousFrame, PreviousFrameTime, bPreviousTopologySame)
439 Записывает в bHasPreviousFrame значение true
440 Записывает в PreviousFrameTime значение SampleTime
441 Записывает в PreviousFrame значение MeshData
442 Записывает в bPreviousTopologySame значение bSameTopologyAsPrevious
```

<a id="sym-635212"></a>

## FGeometryCachePreprocessor::FGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 22 · function

```
FGeometryCachePreprocessor::FGeometryCachePreprocessor(FGeometryCachePreprocessor * SetDownStreamProcessor)
```

AST · строки 22–22

```
22 Инициализирует — : DownStreamProcessor(SetDownStreamProcessor)
22 Пустое тело функции.
```

<a id="sym-635213"></a>

## FGeometryCachePreprocessor::~FGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 23 · function

```
FGeometryCachePreprocessor::~FGeometryCachePreprocessor()
```

AST · строки 23–28

```
24 Если (DownStreamProcessor != nullptr)
26   Операция — delete DownStreamProcessor
```

<a id="sym-635214"></a>

## FGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 30 · prototype

```
void FGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635215"></a>

## FCodecGeometryCachePreprocessor::FCodecGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 39 · function

```
FCodecGeometryCachePreprocessor::FCodecGeometryCachePreprocessor(UGeometryCacheTrackStreamable * SetTrack)
```

AST · строки 39–39

```
39 Инициализирует — : FGeometryCachePreprocessor(NULL), Track(SetTrack)
39 Пустое тело функции.
```

<a id="sym-635216"></a>

## FCodecGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 40 · prototype

```
void FCodecGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

[Разбор связанной реализации](symbols-0636.md#sym-635204)

<a id="sym-635217"></a>

## FOptimizeGeometryCachePreprocessor::FOptimizeGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 62 · prototype

```
FOptimizeGeometryCachePreprocessor::FOptimizeGeometryCachePreprocessor(FGeometryCachePreprocessor * SetDownStreamProcessor,bool bSetForceSingleOptimization,bool bInOptimizeIndexBuffers)
```

[Разбор связанной реализации](symbols-0636.md#sym-635205)

Комментарий исходника

```
@param SetDownStreamProcessor The downstream processor to pass results to
@param bSetForceSingleOptimization Only run the optimization phase of the preprocessor once. With generic meshes optimizing without looking at the
		whole mesh can give some invalid results (eg. triangles drifting apart, changing smoothing groups for normals in animations, ....)
		this flag tells the system it's ok to ignore all this and just run the optimization once then reuse the results for all frames.
		This may lead to strange artifacts such as parts drifting apart still being connected by triangles, smoothing group creases not appearing, ...
		but in for well behaved meshes it's probably going to be almost invisible.
```

<a id="sym-635218"></a>

## FOptimizeGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 65 · prototype

```
void FOptimizeGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

[Разбор связанной реализации](symbols-0636.md#sym-635207)

<a id="sym-635219"></a>

## FOptimizeGeometryCachePreprocessor::FlushBufferedFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 78 · prototype

```
void FOptimizeGeometryCachePreprocessor::FlushBufferedFrames()
```

[Разбор связанной реализации](symbols-0636.md#sym-635209)

<a id="sym-635220"></a>

## FOptimizeGeometryCachePreprocessor::AreIndexedVerticesEqual

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 79 · prototype

```
bool FOptimizeGeometryCachePreprocessor::AreIndexedVerticesEqual(int32 IndexBufferIndexA,int32 IndexBufferIndexB)
```

[Разбор связанной реализации](symbols-0636.md#sym-635208)

<a id="sym-635221"></a>

## FExplicitMotionVectorGeometryCachePreprocessor::FExplicitMotionVectorGeometryCachePreprocessor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 103 · function

```
FExplicitMotionVectorGeometryCachePreprocessor::FExplicitMotionVectorGeometryCachePreprocessor(FGeometryCachePreprocessor * SetDownStreamProcessor)
```

AST · строки 103–103

```
103 Инициализирует — : FGeometryCachePreprocessor(SetDownStreamProcessor), bHasPreviousFrame(false)
103 Пустое тело функции.
```

<a id="sym-635222"></a>

## FExplicitMotionVectorGeometryCachePreprocessor::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 106 · prototype

```
void FExplicitMotionVectorGeometryCachePreprocessor::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

[Разбор связанной реализации](symbols-0636.md#sym-635211)

<a id="sym-635223"></a>

## FExplicitMotionVectorGeometryCachePreprocessor::FlushBufferedFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCachePreprocessor.h, строка 113 · prototype

```
void FExplicitMotionVectorGeometryCachePreprocessor::FlushBufferedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-635224"></a>

## __anonb758c0d20102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 89 · function

```
__anonb758c0d20102()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Возвращает new FGeomCacheTrackProxy(GetScene().GetFeatureLevel())
```

<a id="sym-635225"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 88 · function

```
FGeometryCacheSceneProxy::FGeometryCacheSceneProxy(UGeometryCacheComponent * Component)
```

AST · строки 88–91

```
89 Инициализирует — : FGeometryCacheSceneProxy(Component, [this]() { return new FGeomCacheTrackProxy(GetScene().GetFeatureLevel()); })
90 Пустое тело функции.
```

<a id="sym-635226"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 93 · function

```
FGeometryCacheSceneProxy::FGeometryCacheSceneProxy(UGeometryCacheComponent * Component,TFunction<FGeomCacheTrackProxy * ()> TrackProxyCreator)
```

AST с фрагментами · строки 93–197

```
94 Инициализирует — : FPrimitiveSceneProxy(Component) , MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())) , CreateTrackProxy(TrackProxyCreator)
98 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
100 Записывает в Time значение Component->GetAnimationTime()
101 Записывает в bLooping значение Component->IsLooping()
102 Записывает в bExtrapolateFrames значение Component->IsExtrapolatingFrames()
103 Записывает в bInterpolateFrames значение Component->IsInterpolatingFrames()
104 Записывает в bAlwaysHasVelocity значение true
105 Записывает в PlaybackSpeed значение (Component->IsPlaying()) ? Component->GetPlaybackSpeed() : 0.0f
106 Записывает в MotionVectorScale значение Component->GetMotionVectorScale()
107 Записывает в bOverrideWireframeColor значение Component->GetOverrideWireframeColor()
108 Записывает в WireframeOverrideColor значение Component->GetWireframeOverrideColor()
110 Записывает в UpdatedFrameNum значение 0
112 Вызывает EnableGPUSceneSupportFlags()
114 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bCanSkipRedundantTransformUpdates = false;
116 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // All tracks use the same array of materials since the MaterialIndex in FGeometryCacheMeshBatchInfo // is an index into the global material array UGeometryCache::Materials TArray<UMaterialInterface*> Materials;
120 Перебор — for (UMaterialInterface* Material : Component->GetMaterials())
122   Если (Material == nullptr || !Material->CheckMaterialUsage_Concurrent(EMaterialUsage::MATUSAGE_GeometryCache))
124     Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
127   Вызывает Materials.Add(Material)
131 Объявляет — const int32 NumTracks = Component->TrackSections.Num();
132 Вызывает Tracks.Reserve(NumTracks)
133 Цикл — for (int32 TrackIdx = 0; TrackIdx < NumTracks; TrackIdx++)
135   Объявляет — FTrackRenderData& SrcSection = Component->TrackSections[TrackIdx];
136   Объявляет — UGeometryCacheTrack* CurrentTrack = Component->GeometryCache->Tracks[TrackIdx];
138   Объявляет — const FGeometryCacheTrackSampleInfo& SampleInfo = CurrentTrack->GetSampleInfo(Time, bLooping);
140   Объявляет — FGeomCacheTrackProxy* NewSection = CreateTrackProxy();
142   Записывает в NewSection->Track значение CurrentTrack
143   Записывает в NewSection->WorldMatrix значение SrcSection.Matrix
144   Записывает в NewSection->FrameIndex значение -1
145   Записывает в NewSection->UploadedSampleIndex значение -1
146   Записывает в NewSection->NextFrameIndex значение -1
147   Записывает в NewSection->PreviousFrameIndex значение -1
148   Записывает в NewSection->InterpolationFactor значение 0.f
149   Записывает в NewSection->PreviousInterpolationFactor значение 0.f
150   Записывает в NewSection->SubframeInterpolationFactor значение 1.f
151   Записывает в NewSection->NextFrameMeshData значение nullptr
152   Записывает в NewSection->bResourcesInitialized значение false
154   Если (SampleInfo.NumVertices > 0)
156     Вызывает ENQUEUE_RENDER_COMMAND(FGeometryCacheInitResources)([NewSection, NumVertices = SampleInfo.NumVertices, NumIndices = SampleInfo.NumIndices] (FRHICommandListBase& RHICmdList) { NewSection->InitRenderResources(RHICmdList, NumVertices, NumIndices); })
163   Объявляет — int32 Dummy = -1;
164   Записывает в NewSection->MeshData значение new FGeometryCacheMeshData()
165   Вызывает NewSection->UpdateMeshData(Time, bLooping, Dummy, *NewSection->MeshData)
166   Записывает в NewSection->NextFrameMeshData значение new FGeometryCacheMeshData()
167   Записывает в NewSection->bNextFrameMeshDataSelected значение false
169   Записывает в NewSection->Materials значение Materials
172   Вызывает Tracks.Add(NewSection)
177 Объявляет — FGeometryCacheSceneProxy* SceneProxy = this;
178 Вызывает ENQUEUE_RENDER_COMMAND(FGeometryCacheUpdateAnimation)( [SceneProxy](FRHICommandListImmediate& RHICmdList) { SceneProxy->FrameUpdate(RHICmdList); })
184 Если (IsRayTracingEnabled())
186   Ветка препроцессора — #if RHI_RAYTRACING
188     Записывает в RayTracingDebugName значение Component->GetFName()
189     Вызывает ENQUEUE_RENDER_COMMAND(FGeometryCacheInitRayTracingGeometry)( [SceneProxy](FRHICommandListImmediate& RHICmdList) { SceneProxy->InitRayTracing(RHICmdList); })
```

<a id="sym-635227"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy::__anonb758c0d20202

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 157 · function

```
FGeometryCacheSceneProxy::FGeometryCacheSceneProxy::__anonb758c0d20202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [NewSection, NumVertices = SampleInfo.NumVertices, NumIndices = SampleInfo.NumIndices]
158 Вызывает NewSection->InitRenderResources(RHICmdList, NumVertices, NumIndices)
```

<a id="sym-635228"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy::__anonb758c0d20302

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 180 · function

```
FGeometryCacheSceneProxy::FGeometryCacheSceneProxy::__anonb758c0d20302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [SceneProxy]
181 Вызывает SceneProxy->FrameUpdate(RHICmdList)
```

<a id="sym-635229"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy::__anonb758c0d20402

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 191 · function

```
FGeometryCacheSceneProxy::FGeometryCacheSceneProxy::__anonb758c0d20402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [SceneProxy]
192 Вызывает SceneProxy->InitRayTracing(RHICmdList)
```

<a id="sym-635230"></a>

## FGeometryCacheSceneProxy::~FGeometryCacheSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 199 · function

```
FGeometryCacheSceneProxy::~FGeometryCacheSceneProxy()
```

AST · строки 199–223

```
201 Перебор — for (FGeomCacheTrackProxy* Section : Tracks)
203   Если (Section != nullptr)
205     Вызывает Section->TangentXBuffer.ReleaseResource()
206     Вызывает Section->TangentZBuffer.ReleaseResource()
207     Вызывает Section->TextureCoordinatesBuffer.ReleaseResource()
208     Вызывает Section->ColorBuffer.ReleaseResource()
209     Вызывает Section->IndexBuffer.ReleaseResource()
210     Вызывает Section->VertexFactory.ReleaseResource()
211     Вызывает Section->PositionBuffers[0].ReleaseResource()
212     Вызывает Section->PositionBuffers[1].ReleaseResource()
213     Ветка препроцессора — #if RHI_RAYTRACING
214       Вызывает Section->RayTracingGeometry.ReleaseResource()
216     Операция — delete Section->MeshData
217     Если (Section->NextFrameMeshData != nullptr)
218       Операция — delete Section->NextFrameMeshData
219     Операция — delete Section
222 Вызывает Tracks.Empty()
```

<a id="sym-635231"></a>

## InterpolatePackedNormal

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 234 · function

```
FPackedNormal InterpolatePackedNormal(const FPackedNormal & A,const FPackedNormal & B,int32 ScaledFactor,int32 OneMinusScaledFactor)
```

AST · строки 234–242

```
236 Объявляет — FPackedNormal result;
237 Записывает в result.Vector.X значение static_cast<int8>(static_cast<float>(A.Vector.X * OneMinusScaledFactor + B.Vector.X * ScaledFactor) * OneOver255)
238 Записывает в result.Vector.Y значение static_cast<int8>(static_cast<float>(A.Vector.Y * OneMinusScaledFactor + B.Vector.Y * ScaledFactor) * OneOver255)
239 Записывает в result.Vector.Z значение static_cast<int8>(static_cast<float>(A.Vector.Z * OneMinusScaledFactor + B.Vector.Z * ScaledFactor) * OneOver255)
240 Записывает в result.Vector.W значение static_cast<int8>(static_cast<float>(A.Vector.W * OneMinusScaledFactor + B.Vector.W * ScaledFactor) * OneOver255)
241 Возвращает result
```

<a id="sym-635232"></a>

## InterpolatePackedColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 245 · function

```
FColor InterpolatePackedColor(const FColor & A,const FColor & B,int32 ScaledFactor,int32 OneMinusScaledFactor)
```

AST · строки 245–253

```
247 Объявляет — FColor result;
248 Записывает в result.R значение static_cast<uint8>(static_cast<float>(A.R * OneMinusScaledFactor + B.R * ScaledFactor) * OneOver255)
249 Записывает в result.G значение static_cast<uint8>(static_cast<float>(A.G * OneMinusScaledFactor + B.G * ScaledFactor) * OneOver255)
250 Записывает в result.B значение static_cast<uint8>(static_cast<float>(A.B * OneMinusScaledFactor + B.B * ScaledFactor) * OneOver255)
251 Записывает в result.A значение static_cast<uint8>(static_cast<float>(A.A * OneMinusScaledFactor + B.A * ScaledFactor) * OneOver255)
252 Возвращает result
```

<a id="sym-635233"></a>

## FGeometryCacheSceneProxy::GetTypeHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 255 · function

```
SIZE_T FGeometryCacheSceneProxy::GetTypeHash() const
```

AST · строки 255–259

```
257 Объявляет — static size_t UniquePointer;
258 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-635234"></a>

## FGeometryCacheSceneProxy::CreateMeshBatch

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 261 · function

```
void FGeometryCacheSceneProxy::CreateMeshBatch(FRHICommandListBase & RHICmdList,const FGeomCacheTrackProxy * TrackProxy,const FGeometryCacheMeshBatchInfo & BatchInfo,FGeometryCacheVertexFactoryUserDataWrapper & UserDataWrapper,FDynamicPrimitiveUniformBuffer & DynamicPrimitiveUniformBuffer,FMeshBatch & Mesh) const
```

AST · строки 261–340

```
269 Объявляет — FGeometryCacheVertexFactoryUserData& UserData = UserDataWrapper.Data;
271 Записывает в UserData.MeshExtension значение FVector3f::OneVector
272 Записывает в UserData.MeshOrigin значение FVector3f::ZeroVector
274 Объявляет — const bool bHasMotionVectors = ( TrackProxy->MeshData->VertexInfo.bHasMotionVectors && TrackProxy->NextFrameMeshData->VertexInfo.bHasMotionVectors && TrackProxy->MeshData->Positions.Num() == TrackProxy->MeshData->MotionVectors.Num()) && (TrackProxy->NextFrameMeshData->Positions.Num() == TrackProxy->NextFrameMeshData->MotionVectors.Num());
280 Если (!bHasMotionVectors)
282   Объявляет — const float PreviousPositionScale = (GFrameNumber <= UpdatedFrameNum) ? 1.f : 0.f;
283   Записывает в UserData.MotionBlurDataExtension значение FVector3f::OneVector * PreviousPositionScale
284   Записывает в UserData.MotionBlurDataOrigin значение FVector3f::ZeroVector
285   Записывает в UserData.MotionBlurPositionScale значение 1.f - PreviousPositionScale
287 Иначе
289   Записывает в UserData.MotionBlurDataExtension значение FVector3f::OneVector * PlaybackSpeed * TrackProxy->SubframeInterpolationFactor
290   Записывает в UserData.MotionBlurDataOrigin значение FVector3f::ZeroVector
291   Записывает в UserData.MotionBlurPositionScale значение 1.0f
294 Если (IsRayTracingEnabled())
298   Вызывает check(UserData.MeshExtension == FVector3f::OneVector)
299   Вызывает check(UserData.MeshOrigin == FVector3f::ZeroVector)
302 Записывает в UserData.PositionBuffer значение &TrackProxy->PositionBuffers[TrackProxy->CurrentPositionBufferIndex % 2]
303 Записывает в UserData.MotionBlurDataBuffer значение &TrackProxy->PositionBuffers[(TrackProxy->CurrentPositionBufferIndex + 1) % 2]
305 Объявляет — FGeometryCacheVertexFactoryUniformBufferParameters UniformBufferParameters;
307 Записывает в UniformBufferParameters.MeshOrigin значение UserData.MeshOrigin
308 Записывает в UniformBufferParameters.MeshExtension значение UserData.MeshExtension
309 Записывает в UniformBufferParameters.MotionBlurDataOrigin значение UserData.MotionBlurDataOrigin
310 Записывает в UniformBufferParameters.MotionBlurDataExtension значение UserData.MotionBlurDataExtension
311 Записывает в UniformBufferParameters.MotionBlurPositionScale значение UserData.MotionBlurPositionScale
313 Записывает в UserData.UniformBuffer значение FGeometryCacheVertexFactoryUniformBufferParametersRef::CreateUniformBufferImmediate(UniformBufferParameters, UniformBuffer_SingleFrame)
314 Вызывает TrackProxy->VertexFactory.CreateManualVertexFetchUniformBuffer(RHICmdList, UserData.PositionBuffer, UserData.MotionBlurDataBuffer, UserData)
317 Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
318 Записывает в BatchElement.IndexBuffer значение &TrackProxy->IndexBuffer
319 Записывает в Mesh.VertexFactory значение &TrackProxy->VertexFactory
320 Записывает в Mesh.SegmentIndex значение 0
322 Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
323 Вызывает BuildUniformShaderParameters(Builder)
324 Вызывает Builder.LocalToWorld(TrackProxy->WorldMatrix * GetLocalToWorld())
325 Вызывает DynamicPrimitiveUniformBuffer.Set(RHICmdList, Builder)
327 Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
329 Объявляет — const FGeometryCacheMeshData* MeshData = TrackProxy->bNextFrameMeshDataSelected ? TrackProxy->NextFrameMeshData : TrackProxy->MeshData;
331 Записывает в BatchElement.FirstIndex значение BatchInfo.StartIndex
332 Записывает в BatchElement.NumPrimitives значение BatchInfo.NumTriangles
333 Записывает в BatchElement.MinVertexIndex значение 0
334 Записывает в BatchElement.MaxVertexIndex значение MeshData->Positions.Num() - 1
335 Записывает в BatchElement.VertexFactoryUserData значение &UserDataWrapper.Data
336 Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
337 Записывает в Mesh.Type значение PT_TriangleList
338 Записывает в Mesh.DepthPriorityGroup значение SDPG_World
339 Записывает в Mesh.bCanApplyViewModeOverrides значение false
```

<a id="sym-635235"></a>

## FGeometryCacheSceneProxy::CreateHitProxies

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 343 · function

```
HHitProxy * FGeometryCacheSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 343–384

```
347 Объявляет — HHitProxy* DefaultHitProxy = FPrimitiveSceneProxy::CreateHitProxies(Component, OutHitProxies);
349 Если (Component->GetOwner() && Tracks.Num() > 0)
351   Объявляет — int32 SectionIndex = 0;
352   Перебор — for (const FGeomCacheTrackProxy* Track : Tracks)
354     Если (Track->MeshData)
356       Перебор — for (const FGeometryCacheMeshBatchInfo& BatchInfo : Track->MeshData->BatchesInfo)
358         Объявляет — HHitProxy* ActorHitProxy;
360         Объявляет — int32 MaterialIndex = BatchInfo.MaterialIndex;
361         Если (Component->GetOwner()->IsA(ABrush::StaticClass()) && Component->IsA(UBrushComponent::StaticClass()))
363           Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, HPP_Wireframe, SectionIndex, MaterialIndex)
365         Иначе
367           Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, Component->HitProxyPriority, SectionIndex, MaterialIndex)
370         Вызывает OutHitProxies.Add(ActorHitProxy)
371         Операция — ++SectionIndex
377 Вызывает HitProxyIds.SetNumUninitialized(OutHitProxies.Num())
378 Цикл — for (int32 Index = 0; Index < HitProxyIds.Num(); ++Index)
380   Записывает в HitProxyIds[Index] значение OutHitProxies[Index]->Id
383 Возвращает DefaultHitProxy
```

<a id="sym-635236"></a>

## FGeometryCacheSceneProxy::GetDynamicMeshElements

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 387 · function

```
void FGeometryCacheSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 387–482

```
389 Вызывает SCOPE_CYCLE_COUNTER(STAT_GeometryCacheSceneProxy_GetMeshElements)
390 Объявляет — FRHICommandListBase& RHICmdList = Collector.GetRHICommandList();
393 Объявляет — const bool bWireframe = AllowDebugViewmodes() && ViewFamily.EngineShowFlags.Wireframe;
395 Объявляет — FColoredMaterialRenderProxy* WireframeMaterialInstance = nullptr;
396 Если (bWireframe)
398   Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
399   Объявляет — const bool bActorColorationEnabled = EngineShowFlags.ActorColoration;
401   Объявляет — const FLinearColor WireColor = bOverrideWireframeColor ? WireframeOverrideColor : GetWireframeColor();
402   Объявляет — const FLinearColor ViewWireframeColor(bActorColorationEnabled ? GetPrimitiveColor() : WireColor);
404   Записывает в WireframeMaterialInstance значение new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : nullptr, GetSelectionColor(ViewWireframeColor, !(GIsEditor && EngineShowFlags.Selection) || IsSelected(), IsHovered(), false) )
409   Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
412 Объявляет — const bool bVisible = [&Views, VisibilityMap]() { for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { return true; } } return false; }();
424 Если (bVisible)
427   Перебор — for (const FGeomCacheTrackProxy* TrackProxy : Tracks)
429     Объявляет — const FVisibilitySample& VisibilitySample = TrackProxy->GetVisibilitySample(Time, bLooping);
430     Если (!VisibilitySample.bVisibilityState)
432       Переходит к следующей итерации — continue;
435     Объявляет — const FGeometryCacheMeshData* MeshData = TrackProxy->bNextFrameMeshDataSelected ? TrackProxy->NextFrameMeshData : TrackProxy->MeshData;
436     Объявляет — const int32 NumBatches = MeshData->BatchesInfo.Num();
438     Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
440       Объявляет — const FGeometryCacheMeshBatchInfo& BatchInfo = MeshData->BatchesInfo[BatchIndex];
442       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
444         Если (VisibilityMap & (1 << ViewIndex))
446           Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
448           Объявляет — FGeometryCacheVertexFactoryUserDataWrapper& UserDataWrapper = Collector.AllocateOneFrameResource<FGeometryCacheVertexFactoryUserDataWrapper>();
449           Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
450           Вызывает CreateMeshBatch(RHICmdList, TrackProxy, BatchInfo, UserDataWrapper, DynamicPrimitiveUniformBuffer, MeshBatch)
452           Ветка препроцессора — #if WITH_EDITOR
454             Если (HitProxyIds.IsValidIndex(BatchIndex))
456               Записывает в MeshBatch.BatchHitProxyId значение HitProxyIds[BatchIndex]
461           Объявляет — const int32 MaterialIndex = TrackProxy->Materials.IsValidIndex(BatchInfo.MaterialIndex) ? BatchInfo.MaterialIndex : BatchIndex;
462           Объявляет — FMaterialRenderProxy* MaterialProxy = bWireframe ? WireframeMaterialInstance : TrackProxy->Materials.IsValidIndex(MaterialIndex) && TrackProxy->Materials[MaterialIndex] != nullptr ? // extra precaution in case of bad data TrackProxy->Materials[MaterialIndex]->GetRenderProxy() : nullptr;
465           Записывает в MeshBatch.bWireframe значение bWireframe
466           Записывает в MeshBatch.MaterialRenderProxy значение MaterialProxy
468           Вызывает Collector.AddMesh(ViewIndex, MeshBatch)
470           Вызывает INC_DWORD_STAT_BY(STAT_GeometryCacheSceneProxy_TriangleCount, MeshBatch.Elements[0].NumPrimitives)
471           Вызывает INC_DWORD_STAT_BY(STAT_GeometryCacheSceneProxy_MeshBatchCount, 1)
473           Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
475             Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-635237"></a>

## FGeometryCacheSceneProxy::GetDynamicMeshElements::__anonb758c0d20502

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 413 · function

```
FGeometryCacheSceneProxy::GetDynamicMeshElements::__anonb758c0d20502()
```

Лямбда AST · строки 413–422

```
412 Захват лямбды — [&Views, VisibilityMap]
414 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
416   Если (VisibilityMap & (1 << ViewIndex))
418     Возвращает true
421 Возвращает false
```

<a id="sym-635238"></a>

## FGeometryCacheSceneProxy::GetDynamicRayTracingInstances

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 485 · function

```
void FGeometryCacheSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 485–545

```
487 Если (!CVarRayTracingGeometryCache.GetValueOnRenderThread())
489   Завершает вызов без значения
492 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
493 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
497 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
498 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
500 Объявляет — const FSceneView* FirstActiveView = Views[FirstActiveViewIndex];
502 Перебор — for (FGeomCacheTrackProxy* TrackProxy : Tracks)
504   Объявляет — const FVisibilitySample& VisibilitySample = TrackProxy->GetVisibilitySample(Time, bLooping);
505   Если (!VisibilitySample.bVisibilityState)
507     Переходит к следующей итерации — continue;
510   Объявляет — FRayTracingInstance RayTracingInstance;
511   Записывает в RayTracingInstance.Geometry значение &TrackProxy->RayTracingGeometry
512   Вызывает RayTracingInstance.InstanceTransforms.Add(GetLocalToWorld())
514   Объявляет — const FGeometryCacheMeshData* MeshData = TrackProxy->bNextFrameMeshDataSelected ? TrackProxy->NextFrameMeshData : TrackProxy->MeshData;
515   Цикл — for (int32 SegmentIndex = 0; SegmentIndex < MeshData->BatchesInfo.Num(); ++SegmentIndex)
517     Объявляет — const FGeometryCacheMeshBatchInfo& BatchInfo = MeshData->BatchesInfo[SegmentIndex];
518     Объявляет — FMeshBatch MeshBatch;
520     Объявляет — FGeometryCacheVertexFactoryUserDataWrapper& UserDataWrapper = Collector.AllocateOneFrameResource<FGeometryCacheVertexFactoryUserDataWrapper>();
521     Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
522     Вызывает CreateMeshBatch(Collector.GetRHICommandList(), TrackProxy, BatchInfo, UserDataWrapper, DynamicPrimitiveUniformBuffer, MeshBatch)
524     Объявляет — const int32 MaterialIndex = TrackProxy->Materials.IsValidIndex(BatchInfo.MaterialIndex) ? BatchInfo.MaterialIndex : SegmentIndex;
525     Записывает в MeshBatch.MaterialRenderProxy значение TrackProxy->Materials[MaterialIndex]->GetRenderProxy()
526     Записывает в MeshBatch.CastRayTracedShadow значение IsShadowCast(FirstActiveView)
527     Записывает в MeshBatch.SegmentIndex значение SegmentIndex
528     Записывает в MeshBatch.ReverseCulling значение false
529     Вызывает RayTracingInstance.Materials.Add(MeshBatch)
532   Если (RayTracingInstance.Materials.Num() > 0)
534     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
536       Если ((VisibilityMap & (1 << ViewIndex)) == 0)
538         Переходит к следующей итерации — continue;
541       Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-635239"></a>

## FGeometryCacheSceneProxy::GetViewRelevance

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 548 · function

```
FPrimitiveViewRelevance FGeometryCacheSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 548–561

```
550 Объявляет — FPrimitiveViewRelevance Result;
551 Записывает в Result.bDrawRelevance значение IsShown(View)
552 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
553 Записывает в Result.bDynamicRelevance значение true
554 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
555 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
556 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
558 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
560 Возвращает Result
```

<a id="sym-635240"></a>

## FGeometryCacheSceneProxy::CanBeOccluded

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 563 · function

```
bool FGeometryCacheSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 563–566

```
565 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-635241"></a>

## FGeometryCacheSceneProxy::IsUsingDistanceCullFade

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 568 · function

```
bool FGeometryCacheSceneProxy::IsUsingDistanceCullFade() const
```

AST · строки 568–571

```
570 Возвращает MaterialRelevance.bUsesDistanceCullFade
```

<a id="sym-635242"></a>

## FGeometryCacheSceneProxy::GetMemoryFootprint

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 573 · function

```
uint32 FGeometryCacheSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 573–576

```
575 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-635243"></a>

## FGeometryCacheSceneProxy::GetAllocatedSize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 578 · function

```
uint32 FGeometryCacheSceneProxy::GetAllocatedSize(void) const
```

AST · строки 578–581

```
580 Возвращает static_cast<uint32>(FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-635244"></a>

## FGeometryCacheSceneProxy::UpdateAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 583 · function

```
void FGeometryCacheSceneProxy::UpdateAnimation(FRHICommandListBase & RHICmdList,float NewTime,bool bNewLooping,bool bNewIsPlayingBackwards,float NewPlaybackSpeed,float NewMotionVectorScale,bool bNewInterpolateFrames)
```

AST · строки 583–595

```
585 Объявляет — FAnimationUpdateParameters UpdatedValues = { NewTime, bNewLooping, bNewIsPlayingBackwards, NewPlaybackSpeed, NewMotionVectorScale, bNewInterpolateFrames };
594 Вызывает UpdateAnimation(RHICmdList, UpdatedValues)
```

<a id="sym-635245"></a>

## FGeometryCacheSceneProxy::UpdateAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 597 · function

```
void FGeometryCacheSceneProxy::UpdateAnimation(FRHICommandListBase & RHICmdList,const FAnimationUpdateParameters & UpdatedValues)
```

AST с фрагментами · строки 597–716

```
599 Записывает в Time значение UpdatedValues.Time
600 Записывает в bLooping значение UpdatedValues.bLooping
601 Записывает в bIsPlayingBackwards значение UpdatedValues.bIsPlayingBackwards
602 Записывает в PlaybackSpeed значение UpdatedValues.PlaybackSpeed
603 Записывает в MotionVectorScale значение UpdatedValues.MotionVectorScale
604 Записывает в UpdatedFrameNum значение GFrameNumber + 1
605 Записывает в bInterpolateFrames значение UpdatedValues.bInterpolateFrames
608 Вызывает FrameUpdate(RHICmdList)
610 Если (IsRayTracingEnabled())
612   Ветка препроцессора — #if RHI_RAYTRACING
613     Перебор — for (FGeomCacheTrackProxy* Section : Tracks)
615       Если (Section != nullptr)
617         Объявляет — const FVisibilitySample& VisibilitySample = Section->GetVisibilitySample(Time, bLooping);
618         Если (!VisibilitySample.bVisibilityState)
620           Переходит к следующей итерации — continue;
623         Если (!Section->bInitializedRayTracing)
625           Вызывает InitRayTracing(RHICmdList)
628         Объявляет — const int PositionBufferIndex = Section->CurrentPositionBufferIndex != -1 ? Section->CurrentPositionBufferIndex % 2 : 0;
629         Объявляет — const FGeometryCacheMeshData* MeshData = Section->bNextFrameMeshDataSelected ? Section->NextFrameMeshData : Section->MeshData;
630         Объявляет — const uint32 IndexBufferNumTriangles = Section->IndexBuffer.NumValidIndices / 3;
632         Объявляет — const FRayTracingGeometryInitializer& RayTracingGeometryInitializer = Section->RayTracingGeometry.GetInitializer();
638         Объявляет — bool bRequireRecreate = false;
639         Записывает в bRequireRecreate значение bRequireRecreate || RayTracingGeometryInitializer.IndexBuffer != Section->IndexBuffer.IndexBufferRHI
640         Записывает в bRequireRecreate значение bRequireRecreate || RayTracingGeometryInitializer.Segments.Num() != MeshData->BatchesInfo.Num()
643         Если (!bRequireRecreate)
645           Цикл — for (int32 SegmentIndex = 0; SegmentIndex < MeshData->BatchesInfo.Num(); ++SegmentIndex)
647             Объявляет — const FGeometryCacheMeshBatchInfo& BatchInfo = MeshData->BatchesInfo[SegmentIndex];
648             Объявляет — const FRayTracingGeometrySegment& Segment = RayTracingGeometryInitializer.Segments[SegmentIndex];
650             Объявляет — int32 MaxSegmentVertices = Section->PositionBuffers[PositionBufferIndex].GetSizeInBytes() / Segment.VertexBufferStride;
651             Записывает в bRequireRecreate значение bRequireRecreate || Segment.MaxVertices != MaxSegmentVertices
655         Объявляет — uint32 TotalPrimitiveCount = 0;
656         Объявляет — TArray<FRayTracingGeometrySegment> Segments;
657         Вызывает Segments.Reserve(MeshData->BatchesInfo.Num())
659         Перебор — for (const FGeometryCacheMeshBatchInfo& BatchInfo : MeshData->BatchesInfo)
661           Объявляет — FRayTracingGeometrySegment Segment;
662           Записывает в Segment.FirstPrimitive значение BatchInfo.StartIndex / 3
663           Записывает в Segment.NumPrimitives значение BatchInfo.NumTriangles
666           Если (!ensureMsgf(Segment.FirstPrimitive + Segment.NumPrimitives <= IndexBufferNumTriangles, TEXT("Ray tracing geometry index buffer is smaller than what's required by FGeometryCacheMeshBatchInfo. ") TEXT("Segment.FirstPrimitive=%d Segment.NumPrimitives=%d RequiredIndexBufferTriangles=%d IndexBufferNumTriangles=%d"), Segment.FirstPrimitive, Segment.NumPrimitives, Segment.FirstPrimitive+Segment.NumPrimitives, IndexBufferNumTriangles))
671             Записывает в Segment.NumPrimitives значение IndexBufferNumTriangles - FMath::Min<uint32>(Segment.FirstPrimitive, IndexBufferNumTriangles)
674           Записывает в Segment.VertexBuffer значение Section->PositionBuffers[PositionBufferIndex].VertexBufferRHI
675           Записывает в Segment.MaxVertices значение Section->PositionBuffers[PositionBufferIndex].GetSizeInBytes() / Segment.VertexBufferStride
677           Вызывает Segments.Add(Segment)
678           Обновляет TotalPrimitiveCount операцией += с Segment.NumPrimitives
681         Записывает в bRequireRecreate значение bRequireRecreate || RayTracingGeometryInitializer.TotalPrimitiveCount != TotalPrimitiveCount
683         Если (bRequireRecreate)
685           Вызывает Section->RayTracingGeometry.ReleaseRHI()
688           Объявляет — FRayTracingGeometryInitializer NewRayTracingGeometryInitializer = RayTracingGeometryInitializer;
689           Записывает в NewRayTracingGeometryInitializer.IndexBuffer значение Section->IndexBuffer.IndexBufferRHI
690           Записывает в NewRayTracingGeometryInitializer.TotalPrimitiveCount значение TotalPrimitiveCount
691           Записывает в NewRayTracingGeometryInitializer.Segments значение MoveTemp(Segments)
693           Вызывает Section->RayTracingGeometry.SetInitializer(MoveTemp(NewRayTracingGeometryInitializer))
696           Вызывает Section->RayTracingGeometry.InitRHI(RHICmdList)
698         Иначе
698           Если (Section->RayTracingGeometry.IsValid() && !Section->RayTracingGeometry.IsEvicted())
700             Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: Shouldn't directly modify FRayTracingGeometry initializer Section->RayTracingGeometry.Initializer.Segments = MoveTemp(Segments);
705             Объявляет — FRayTracingGeometryBuildParams BuildParams;
706             Записывает в BuildParams.Geometry значение Section->RayTracingGeometry.GetRHI()
707             Записывает в BuildParams.BuildMode значение EAccelerationStructureBuildMode::Build
708             Записывает в BuildParams.Segments значение Section->RayTracingGeometry.Initializer.Segments
709             Вызывает FRHIComputeCommandList::Get(RHICmdList).BuildAccelerationStructures(MakeArrayView(&BuildParams, 1))
710             Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-635246"></a>

## FGeometryCacheSceneProxy::FrameUpdate

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 718 · function

```
void FGeometryCacheSceneProxy::FrameUpdate(FRHICommandListBase & RHICmdList) const
```

AST с фрагментами · строки 718–1395

```
720 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeometryCacheSceneProxy::FrameUpdate)
722 Перебор — for (FGeomCacheTrackProxy* TrackProxy : Tracks)
725   Если (TrackProxy != nullptr)
727     Объявляет — const FVisibilitySample& VisibilitySample = TrackProxy->GetVisibilitySample(Time, bLooping);
728     Если (!VisibilitySample.bVisibilityState)
730       Переходит к следующей итерации — continue;
734     Объявляет — int32 FrameIndex;
735     Объявляет — int32 NextFrameIndex;
736     Объявляет — float InterpolationFactor;
737     Записывает в TrackProxy->SubframeInterpolationFactor значение 1.0f
738     Записывает в TrackProxy->PreviousFrameIndex значение TrackProxy->FrameIndex
739     Записывает в TrackProxy->PreviousInterpolationFactor значение TrackProxy->InterpolationFactor
740     Вызывает TrackProxy->FindSampleIndexesFromTime(Time, bLooping, bIsPlayingBackwards, FrameIndex, NextFrameIndex, InterpolationFactor)
741     Объявляет — bool bDecodedAnything = false;
742     Объявляет — bool bSeeked = false;
743     Объявляет — bool bDecoderError = false;
746     Объявляет — bool bFrameIndicesChanged = false;
747     Объявляет — const bool bDifferentRoundedInterpolationFactor = FMath::RoundToInt(InterpolationFactor) != FMath::RoundToInt(TrackProxy->InterpolationFactor);
748     Объявляет — const bool bDifferentInterpolationFactor = !FMath::IsNearlyEqual(InterpolationFactor, TrackProxy->InterpolationFactor);
749     Записывает в TrackProxy->InterpolationFactor значение InterpolationFactor
753     Если (TrackProxy->FrameIndex != FrameIndex || TrackProxy->NextFrameIndex != NextFrameIndex)
756       Если (TrackProxy->NextFrameIndex == FrameIndex)
759         Объявляет — FGeometryCacheMeshData* OldFrameMesh = TrackProxy->MeshData;
760         Записывает в TrackProxy->MeshData значение TrackProxy->NextFrameMeshData
761         Записывает в TrackProxy->NextFrameMeshData значение OldFrameMesh
763         Объявляет — int32 OldFrameIndex = TrackProxy->FrameIndex;
764         Записывает в TrackProxy->FrameIndex значение TrackProxy->NextFrameIndex
765         Записывает в TrackProxy->NextFrameIndex значение OldFrameIndex
768         Если (TrackProxy->GetMeshData(NextFrameIndex, *TrackProxy->NextFrameMeshData))
770           Записывает в bDecodedAnything значение true
772           Записывает в TrackProxy->NextFrameIndex значение NextFrameIndex
774         Иначе
777           Записывает в TrackProxy->NextFrameIndex значение -1
778           Записывает в bDecoderError значение true
782       Иначе
784         Если (TrackProxy->GetMeshData(FrameIndex, *TrackProxy->MeshData))
786           Записывает в TrackProxy->NextFrameMeshData->Indices значение TrackProxy->MeshData->Indices
787           Если (TrackProxy->GetMeshData(NextFrameIndex, *TrackProxy->NextFrameMeshData))
789             Записывает в TrackProxy->FrameIndex значение FrameIndex
790             Записывает в TrackProxy->NextFrameIndex значение NextFrameIndex
791             Записывает в bSeeked значение true
792             Записывает в bDecodedAnything значение true
794           Иначе
798             Записывает в TrackProxy->NextFrameIndex значение -1
799             Записывает в bDecoderError значение true
802         Иначе
804           Записывает в TrackProxy->FrameIndex значение -1
805           Записывает в TrackProxy->PreviousFrameIndex значение -1
806           Записывает в bDecoderError значение true
810       Записывает в bFrameIndicesChanged значение true
814     Объявляет — const bool bCanInterpolate = TrackProxy->IsTopologyCompatible(TrackProxy->FrameIndex, TrackProxy->NextFrameIndex) && bInterpolateFrames;
817     Объявляет — const bool bHasMotionVectors = ( TrackProxy->MeshData->VertexInfo.bHasMotionVectors && TrackProxy->NextFrameMeshData->VertexInfo.bHasMotionVectors && TrackProxy->MeshData->Positions.Num() == TrackProxy->MeshData->MotionVectors.Num()) && (TrackProxy->NextFrameMeshData->Positions.Num() == TrackProxy->NextFrameMeshData->MotionVectors.Num());
824     Если (bCanInterpolate && (bDifferentInterpolationFactor || bFrameIndicesChanged) && !bDecoderError && CVarInterpolateFrames.GetValueOnRenderThread() != 0)
826       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeometryCacheSceneProxy::FrameUpdate::Interpolate)
828       Записывает в TrackProxy->bNextFrameMeshDataSelected значение false
830       Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateFrames)
840       Объявляет — const int32 NumVerts = TrackProxy->MeshData->Positions.Num();
842       Если (NumVerts == 0)
844         Завершает вызов без значения
846       Иначе
846         Если (!TrackProxy->bResourcesInitialized)
848           Вызывает TrackProxy->InitRenderResources(RHICmdList, NumVerts, TrackProxy->MeshData->Indices.Num())
851       Вызывает Scratch.Prepare(NumVerts, bHasMotionVectors)
853       Объявляет — const float OneMinusInterp = 1.0f - InterpolationFactor;
854       Объявляет — const int32 InterpFixed = (int32)(InterpolationFactor * 255.0f);
855       Объявляет — const int32 OneMinusInterpFixed = 255 - InterpFixed;
856       Объявляет — const VectorRegister4Float WeightA = VectorSetFloat1( OneMinusInterp );
857       Объявляет — const VectorRegister4Float WeightB = VectorSetFloat1( InterpolationFactor );
858       Объявляет — const VectorRegister4Float Half = VectorSetFloat1( 0.5f );
860       Операция — #define VALIDATE 0
863       Вызывает check(TrackProxy->MeshData->Positions.Num() >= NumVerts)
864       Вызывает check(TrackProxy->NextFrameMeshData->Positions.Num() >= NumVerts)
865       Вызывает check(Scratch.InterpolatedPositions.Num() >= NumVerts)
866       Объявляет — const FVector3f* PositionAPtr = TrackProxy->MeshData->Positions.GetData();
867       Объявляет — const FVector3f* PositionBPtr = TrackProxy->NextFrameMeshData->Positions.GetData();
868       Объявляет — FVector3f* InterpolatedPositionsPtr = Scratch.InterpolatedPositions.GetData();
870       Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateFramesSIMDPositions)
873       Ветка препроцессора — #if INTEL_ISPC
874         Если (GGeometryCacheSceneProxyUseIspc)
876           Вызывает ispc::InterpolatePositions( (ispc::FVector3f*)PositionAPtr, (ispc::FVector3f*)PositionBPtr, (ispc::FVector3f*)InterpolatedPositionsPtr, NumVerts, OneMinusInterp, InterpolationFactor)
884         Фрагмент с неоднозначным синтаксисом — else
887       Объявляет — const FVector4f* PositionAPtr4 = (const FVector4f*)PositionAPtr;
888       Объявляет — const FVector4f* PositionBPtr4 = (const FVector4f*)PositionBPtr;
889       Объявляет — FVector4f* InterpolatedPositionsPtr4 = (FVector4f*)InterpolatedPositionsPtr;
891       Объявляет — int32 Index = 0;
892       Цикл — for (; Index + 3 < NumVerts; Index += 4)
894         Объявляет — VectorRegister4Float Pos0xyz_Pos1x = VectorMultiplyAdd(VectorLoad(PositionAPtr4 + 0), WeightA, VectorMultiply(VectorLoad(PositionBPtr4 + 0), WeightB));
895         Объявляет — VectorRegister4Float Pos1yz_Pos2xy = VectorMultiplyAdd(VectorLoad(PositionAPtr4 + 1), WeightA, VectorMultiply(VectorLoad(PositionBPtr4 + 1), WeightB));
896         Объявляет — VectorRegister4Float Pos2z_Pos3xyz = VectorMultiplyAdd(VectorLoad(PositionAPtr4 + 2), WeightA, VectorMultiply(VectorLoad(PositionBPtr4 + 2), WeightB));
897         Вызывает VectorStore(Pos0xyz_Pos1x, InterpolatedPositionsPtr4 + 0)
898         Вызывает VectorStore(Pos1yz_Pos2xy, InterpolatedPositionsPtr4 + 1)
899         Вызывает VectorStore(Pos2z_Pos3xyz, InterpolatedPositionsPtr4 + 2)
900         Обновляет PositionAPtr4 операцией += с 3
901         Обновляет PositionBPtr4 операцией += с 3
902         Обновляет InterpolatedPositionsPtr4 операцией += с 3
905       Цикл — for (; Index < NumVerts; Index++)
907         Записывает в InterpolatedPositionsPtr[Index] значение PositionAPtr[Index] * OneMinusInterp + PositionBPtr[Index] * InterpolationFactor
910       Ветка препроцессора — #if VALIDATE
911         Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
913           Объявляет — FVector3f Result = PositionAPtr[Index] * OneMinusInterp + PositionBPtr[Index] * InterpolationFactor;
914           Вызывает check(FMath::Abs(InterpolatedPositionsPtr[Index].X - Result.X) < 0.01f)
915           Вызывает check(FMath::Abs(InterpolatedPositionsPtr[Index].Y - Result.Y) < 0.01f)
916           Вызывает check(FMath::Abs(InterpolatedPositionsPtr[Index].Z - Result.Z) < 0.01f)
922       Вызывает check(TrackProxy->MeshData->TangentsX.Num() >= NumVerts)
923       Вызывает check(TrackProxy->NextFrameMeshData->TangentsX.Num() >= NumVerts)
924       Вызывает check(TrackProxy->MeshData->TangentsZ.Num() >= NumVerts)
925       Вызывает check(TrackProxy->NextFrameMeshData->TangentsZ.Num() >= NumVerts)
926       Вызывает check(Scratch.InterpolatedTangentX.Num() >= NumVerts)
927       Вызывает check(Scratch.InterpolatedTangentZ.Num() >= NumVerts)
928       Объявляет — const FPackedNormal* TangentXAPtr = TrackProxy->MeshData->TangentsX.GetData();
929       Объявляет — const FPackedNormal* TangentXBPtr = TrackProxy->NextFrameMeshData->TangentsX.GetData();
930       Объявляет — const FPackedNormal* TangentZAPtr = TrackProxy->MeshData->TangentsZ.GetData();
931       Объявляет — const FPackedNormal* TangentZBPtr = TrackProxy->NextFrameMeshData->TangentsZ.GetData();
932       Объявляет — FPackedNormal* InterpolatedTangentXPtr = Scratch.InterpolatedTangentX.GetData();
933       Объявляет — FPackedNormal* InterpolatedTangentZPtr = Scratch.InterpolatedTangentZ.GetData();
935       Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateFramesSIMDTangents)
937       Ветка препроцессора — #if INTEL_ISPC
938         Если (GGeometryCacheSceneProxyUseIspc)
940           Вызывает ispc::InterpolateTangents( (uint8*)TangentXAPtr, (uint8*)TangentXBPtr, (uint8*)TangentZAPtr, (uint8*)TangentZBPtr, (uint8*)InterpolatedTangentXPtr, (uint8*)InterpolatedTangentZPtr, NumVerts * sizeof(uint32), OneMinusInterp, InterpolationFactor)
951         Фрагмент с неоднозначным синтаксисом — else
954       Объявляет — const uint32 SignMask = 0x80808080u;
955       Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
969         Объявляет — uint32 TangentXA = TangentXAPtr[Index].Vector.Packed ^ SignMask;
970         Объявляет — uint32 TangentXB = TangentXBPtr[Index].Vector.Packed ^ SignMask;
971         Объявляет — VectorRegister4Float InterpolatedTangentX = VectorMultiplyAdd(VectorLoadByte4(&TangentXA), WeightA, VectorMultiplyAdd(VectorLoadByte4(&TangentXB), WeightB, Half));
973         Объявляет — uint32 PackedInterpolatedTangentX;
974         Вызывает VectorStoreByte4(InterpolatedTangentX, &PackedInterpolatedTangentX)
975         Записывает в InterpolatedTangentXPtr[Index].Vector.Packed значение PackedInterpolatedTangentX ^ SignMask
977         Объявляет — uint32 TangentZA = TangentZAPtr[Index].Vector.Packed ^ SignMask;
978         Объявляет — uint32 TangentZB = TangentZBPtr[Index].Vector.Packed ^ SignMask;
979         Объявляет — VectorRegister4Float InterpolatedTangentZ = VectorMultiplyAdd(VectorLoadByte4(&TangentZA), WeightA, VectorMultiplyAdd(VectorLoadByte4(&TangentZB), WeightB, Half));
981         Объявляет — uint32 PackedInterpolatedTangentZ;
982         Вызывает VectorStoreByte4(InterpolatedTangentZ, &PackedInterpolatedTangentZ)
983         Записывает в InterpolatedTangentZPtr[Index].Vector.Packed значение PackedInterpolatedTangentZ ^ SignMask
985       Вызывает VectorResetFloatRegisters()
987       Ветка препроцессора — #if VALIDATE
988         Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
990           Объявляет — FPackedNormal ResultX = InterpolatePackedNormal(TangentXAPtr[Index], TangentXBPtr[Index], InterpFixed, OneMinusInterpFixed);
991           Объявляет — FPackedNormal ResultZ = InterpolatePackedNormal(TangentZAPtr[Index], TangentZBPtr[Index], InterpFixed, OneMinusInterpFixed);
992           Вызывает check(FMath::Abs(InterpolatedTangentXPtr[Index].Vector.X - ResultX.Vector.X) <= 2)
993           Вызывает check(FMath::Abs(InterpolatedTangentXPtr[Index].Vector.Y - ResultX.Vector.Y) <= 2)
994           Вызывает check(FMath::Abs(InterpolatedTangentXPtr[Index].Vector.Z - ResultX.Vector.Z) <= 2)
995           Вызывает check(FMath::Abs(InterpolatedTangentXPtr[Index].Vector.W - ResultX.Vector.W) <= 2)
997           Вызывает check(FMath::Abs(InterpolatedTangentZPtr[Index].Vector.X - ResultZ.Vector.X) <= 2)
998           Вызывает check(FMath::Abs(InterpolatedTangentZPtr[Index].Vector.Y - ResultZ.Vector.Y) <= 2)
999           Вызывает check(FMath::Abs(InterpolatedTangentZPtr[Index].Vector.Z - ResultZ.Vector.Z) <= 2)
1000           Вызывает check(FMath::Abs(InterpolatedTangentZPtr[Index].Vector.W - ResultZ.Vector.W) <= 2)
1006       Если (TrackProxy->MeshData->VertexInfo.bHasColor0)
1008         Вызывает check(TrackProxy->MeshData->Colors.Num() >= NumVerts)
1009         Вызывает check(TrackProxy->NextFrameMeshData->Colors.Num() >= NumVerts)
1010         Вызывает check(Scratch.InterpolatedColors.Num() >= NumVerts)
1011         Объявляет — const FColor* ColorAPtr = TrackProxy->MeshData->Colors.GetData();
1012         Объявляет — const FColor* ColorBPtr = TrackProxy->NextFrameMeshData->Colors.GetData();
1013         Объявляет — FColor* InterpolatedColorsPtr = Scratch.InterpolatedColors.GetData();
1015         Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateFramesSIMDColors)
1016         Ветка препроцессора — #if INTEL_ISPC
1017           Если (GGeometryCacheSceneProxyUseIspc)
1019             Вызывает ispc::InterpolateColors( (uint8*)ColorAPtr, (uint8*)ColorBPtr, (uint8*)InterpolatedColorsPtr, NumVerts * sizeof(uint32), OneMinusInterp, InterpolationFactor)
1027           Фрагмент с неоднозначным синтаксисом — else
1030         Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
1032           Объявляет — VectorRegister4Float InterpolatedColor = VectorMultiplyAdd(VectorLoadByte4(&ColorAPtr[Index]), WeightA, VectorMultiplyAdd(VectorLoadByte4(&ColorBPtr[Index]), WeightB, Half));
1034           Вызывает VectorStoreByte4(InterpolatedColor, &InterpolatedColorsPtr[Index])
1037         Ветка препроцессора — #if VALIDATE
1038           Цикл — for(int32 Index = 0; Index < NumVerts; ++Index)
1040             Объявляет — const FColor& ColorA = ColorAPtr[Index];
1041             Объявляет — const FColor& ColorB = ColorBPtr[Index];
1042             Объявляет — FColor Result = InterpolatePackedColor(ColorA, ColorB, InterpFixed, OneMinusInterpFixed);
1043             Вызывает check(FMath::Abs(InterpolatedColorsPtr[Index].R - Result.R) <= 1)
1044             Вызывает check(FMath::Abs(InterpolatedColorsPtr[Index].G - Result.G) <= 1)
1045             Вызывает check(FMath::Abs(InterpolatedColorsPtr[Index].B - Result.B) <= 1)
1046             Вызывает check(FMath::Abs(InterpolatedColorsPtr[Index].A - Result.A) <= 1)
1051       Если (TrackProxy->MeshData->VertexInfo.bHasUV0)
1053         Вызывает check(TrackProxy->MeshData->TextureCoordinates.Num() >= NumVerts)
1054         Вызывает check(TrackProxy->NextFrameMeshData->TextureCoordinates.Num() >= NumVerts)
1055         Вызывает check(Scratch.InterpolatedUVs.Num() >= NumVerts)
1056         Объявляет — const FVector2f* UVAPtr = TrackProxy->MeshData->TextureCoordinates.GetData();
1057         Объявляет — const FVector2f* UVBPtr = TrackProxy->NextFrameMeshData->TextureCoordinates.GetData();
1058         Объявляет — FVector2f* InterpolatedUVsPtr = Scratch.InterpolatedUVs.GetData();
1060         Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateFramesSIMDUVs)
1062         Ветка препроцессора — #if INTEL_ISPC
1063           Если (GGeometryCacheSceneProxyUseIspc)
1065             Вызывает ispc::InterpolateUVs( (ispc::FVector2f*)UVAPtr, (ispc::FVector2f*)UVBPtr, (ispc::FVector2f*)InterpolatedUVsPtr, NumVerts, OneMinusInterp, InterpolationFactor)
1073           Фрагмент с неоднозначным синтаксисом — else
1078         Объявляет — int32 Index = 0;
1079         Цикл — for (; Index + 1 < NumVerts; Index += 2)
1081           Объявляет — VectorRegister4Float InterpolatedUVx2 = VectorMultiplyAdd(VectorLoad(&UVAPtr[Index].X), WeightA, VectorMultiply(VectorLoad(&UVBPtr[Index].X), WeightB));
1084           Вызывает VectorStore(InterpolatedUVx2, &(InterpolatedUVsPtr[Index].X))
1087         Если (Index < NumVerts)
1089           Записывает в InterpolatedUVsPtr[Index] значение UVAPtr[Index] * OneMinusInterp + UVBPtr[Index] * InterpolationFactor
1093         Ветка препроцессора — #if VALIDATE
1094           Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
1096             Объявляет — FVector2D Result = UVAPtr[Index] * OneMinusInterp + UVBPtr[Index] * InterpolationFactor;
1097             Вызывает check(FMath::Abs(InterpolatedUVsPtr[Index].X - Result.X) < 0.01f)
1098             Вызывает check(FMath::Abs(InterpolatedUVsPtr[Index].Y - Result.Y) < 0.01f)
1104       Если (bHasMotionVectors)
1106         Вызывает check(TrackProxy->MeshData->MotionVectors.Num() >= NumVerts)
1107         Вызывает check(TrackProxy->NextFrameMeshData->MotionVectors.Num() >= NumVerts)
1108         Вызывает check(Scratch.InterpolatedMotionVectors.Num() >= NumVerts)
1109         Объявляет — const FVector3f* MotionVectorsAPtr = TrackProxy->MeshData->MotionVectors.GetData();
1110         Объявляет — const FVector3f* MotionVectorsBPtr = TrackProxy->NextFrameMeshData->MotionVectors.GetData();
1111         Объявляет — FVector3f* InterpolatedMotionVectorsPtr = Scratch.InterpolatedMotionVectors.GetData();
1116         Объявляет — float DeltaInterpolationFactor = InterpolationFactor - TrackProxy->PreviousInterpolationFactor;
1117         Обновляет DeltaInterpolationFactor операцией += с static_cast<float>(TrackProxy->FrameIndex - TrackProxy->PreviousFrameIndex)
1118         Записывает в DeltaInterpolationFactor значение FMath::Clamp(FMath::Abs(DeltaInterpolationFactor), 0.0f, 1.0f)
1119         Записывает в TrackProxy->SubframeInterpolationFactor значение FMath::IsNearlyEqual(DeltaInterpolationFactor, 1.0f, KINDA_SMALL_NUMBER) ? 1.0f : DeltaInterpolationFactor
1121         Вызывает SCOPE_CYCLE_COUNTER(STAT_InterpolateFramesSIMDMotionVectors)
1123         Ветка препроцессора — #if INTEL_ISPC
1124           Если (GGeometryCacheSceneProxyUseIspc)
1126             Вызывает ispc::InterpolateMotionVectors( (ispc::FVector3f*)MotionVectorsAPtr, (ispc::FVector3f*)MotionVectorsBPtr, (ispc::FVector3f*)InterpolatedMotionVectorsPtr, NumVerts, OneMinusInterp, InterpolationFactor, MotionVectorScale)
1135           Фрагмент с неоднозначным синтаксисом — else
1140         Объявляет — const VectorRegister4Float ScaledWeightA = VectorSetFloat1(OneMinusInterp * MotionVectorScale);
1141         Объявляет — const VectorRegister4Float ScaledWeightB = VectorSetFloat1(InterpolationFactor * MotionVectorScale);
1142         Объявляет — const FVector4f* MotionVectorsAPtr4 = (const FVector4f*)MotionVectorsAPtr;
1143         Объявляет — const FVector4f* MotionVectorsBPtr4 = (const FVector4f*)MotionVectorsBPtr;
1144         Объявляет — FVector4f* InterpolatedMotionVectorsPtr4 = (FVector4f*)InterpolatedMotionVectorsPtr;
1146         Объявляет — int32 Index = 0;
1147         Цикл — for (; Index + 3 < NumVerts; Index += 4)
1149           Объявляет — VectorRegister4Float MotionVector0xyz_MotionVector1x = VectorMultiplyAdd(VectorLoad(MotionVectorsAPtr4 + 0), ScaledWeightA, VectorMultiply(VectorLoad(MotionVectorsBPtr4 + 0), ScaledWeightB));
1150           Объявляет — VectorRegister4Float MotionVector1yz_MotionVector2xy = VectorMultiplyAdd(VectorLoad(MotionVectorsAPtr4 + 1), ScaledWeightA, VectorMultiply(VectorLoad(MotionVectorsBPtr4 + 1), ScaledWeightB));
1151           Объявляет — VectorRegister4Float MotionVector2z_MotionVector3xyz = VectorMultiplyAdd(VectorLoad(MotionVectorsAPtr4 + 2), ScaledWeightA, VectorMultiply(VectorLoad(MotionVectorsBPtr4 + 2), ScaledWeightB));
1152           Вызывает VectorStore(MotionVector0xyz_MotionVector1x, InterpolatedMotionVectorsPtr4 + 0)
1153           Вызывает VectorStore(MotionVector1yz_MotionVector2xy, InterpolatedMotionVectorsPtr4 + 1)
1154           Вызывает VectorStore(MotionVector2z_MotionVector3xyz, InterpolatedMotionVectorsPtr4 + 2)
1155           Обновляет MotionVectorsAPtr4 операцией += с 3
1156           Обновляет MotionVectorsBPtr4 операцией += с 3
1157           Обновляет InterpolatedMotionVectorsPtr4 операцией += с 3
1160         Цикл — for (; Index < NumVerts; Index++)
1162           Записывает в InterpolatedMotionVectorsPtr[Index] значение (MotionVectorsAPtr[Index] * OneMinusInterp + MotionVectorsBPtr[Index] * InterpolationFactor) * MotionVectorScale
1165         Ветка препроцессора — #if VALIDATE
1166           Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
1168             Объявляет — FVector3f Result = (MotionVectorsAPtr[Index] * OneMinusInterp + MotionVectorsBPtr[Index] * InterpolationFactor) * MotionVectorScale;
1169             Вызывает check(FMath::Abs(InterpolatedMotionVectorsPtr[Index].X - Result.X) < 0.01f)
1170             Вызывает check(FMath::Abs(InterpolatedMotionVectorsPtr[Index].Y - Result.Y) < 0.01f)
1171             Вызывает check(FMath::Abs(InterpolatedMotionVectorsPtr[Index].Z - Result.Z) < 0.01f)
1176       Операция — #undef VALIDATE
1179       Если (!TrackProxy->MeshData->VertexInfo.bConstantIndices)
1180         Вызывает TrackProxy->IndexBuffer.Update(RHICmdList, TrackProxy->MeshData->Indices)
1182       Если (TrackProxy->MeshData->VertexInfo.bHasTangentX)
1183         Вызывает TrackProxy->TangentXBuffer.Update(RHICmdList, Scratch.InterpolatedTangentX)
1184       Если (TrackProxy->MeshData->VertexInfo.bHasTangentZ)
1185         Вызывает TrackProxy->TangentZBuffer.Update(RHICmdList, Scratch.InterpolatedTangentZ)
1187       Если (TrackProxy->MeshData->VertexInfo.bHasUV0)
1188         Вызывает TrackProxy->TextureCoordinatesBuffer.Update(RHICmdList, Scratch.InterpolatedUVs)
1190       Если (TrackProxy->MeshData->VertexInfo.bHasColor0)
1191         Вызывает TrackProxy->ColorBuffer.Update(RHICmdList, Scratch.InterpolatedColors)
1193       Объявляет — bool bIsCompatibleWithCachedFrame = TrackProxy->IsTopologyCompatible( TrackProxy->PositionBufferFrameIndices[TrackProxy->CurrentPositionBufferIndex % 2], TrackProxy->FrameIndex);
1197       Если (!bHasMotionVectors)
1200         Если (TrackProxy->CurrentPositionBufferIndex == -1 || !bIsCompatibleWithCachedFrame)
1202           Вызывает TrackProxy->PositionBuffers[0].Update(RHICmdList, Scratch.InterpolatedPositions)
1203           Вызывает TrackProxy->PositionBuffers[1].Update(RHICmdList, Scratch.InterpolatedPositions)
1204           Записывает в TrackProxy->CurrentPositionBufferIndex значение 0
1205           Записывает в TrackProxy->PositionBufferFrameTimes[0] значение Time
1206           Записывает в TrackProxy->PositionBufferFrameTimes[1] значение Time
1211           Записывает в TrackProxy->PositionBufferFrameIndices[0] значение TrackProxy->NextFrameIndex
1212           Записывает в TrackProxy->PositionBufferFrameIndices[1] значение TrackProxy->NextFrameIndex
1214         Иначе
1216           Операция — TrackProxy->CurrentPositionBufferIndex++
1217           Вызывает TrackProxy->PositionBuffers[TrackProxy->CurrentPositionBufferIndex % 2].Update(RHICmdList, Scratch.InterpolatedPositions)
1218           Записывает в TrackProxy->PositionBufferFrameTimes[TrackProxy->CurrentPositionBufferIndex % 2] значение Time
1219           Записывает в TrackProxy->PositionBufferFrameIndices[TrackProxy->CurrentPositionBufferIndex % 2] значение TrackProxy->NextFrameIndex
1222       Иначе
1224         Записывает в TrackProxy->CurrentPositionBufferIndex значение 0
1225         Вызывает TrackProxy->PositionBuffers[0].Update(RHICmdList, Scratch.InterpolatedPositions)
1226         Вызывает TrackProxy->PositionBuffers[1].Update(RHICmdList, Scratch.InterpolatedMotionVectors)
1227         Записывает в TrackProxy->PositionBufferFrameIndices[0] значение TrackProxy->FrameIndex
1228         Записывает в TrackProxy->PositionBufferFrameIndices[1] значение -1
1229         Записывает в TrackProxy->PositionBufferFrameTimes[0] значение Time
1230         Записывает в TrackProxy->PositionBufferFrameTimes[1] значение Time
1233     Иначе
1236       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGeometryCacheSceneProxy::FrameUpdate::NonInterpolate)
1239       Если (bFrameIndicesChanged || bDifferentRoundedInterpolationFactor || (bDifferentInterpolationFactor && bExtrapolateFrames) || bDecodedAnything || bDecoderError)
1241         Объявляет — const bool bNextFrame = !!FMath::RoundToInt(InterpolationFactor) && TrackProxy->NextFrameMeshData->Positions.Num() > 0 && (TrackProxy->NextFrameIndex != -1);
1242         Объявляет — const uint32 FrameIndexToUse = bNextFrame ? TrackProxy->NextFrameIndex : TrackProxy->FrameIndex;
1243         Объявляет — FGeometryCacheMeshData* MeshDataToUse = bNextFrame ? TrackProxy->NextFrameMeshData : TrackProxy->MeshData;
1245         Если (MeshDataToUse->Positions.Num() == 0)
1247           Завершает вызов без значения
1249         Иначе
1249           Если (!TrackProxy->bResourcesInitialized)
1251             Вызывает TrackProxy->InitRenderResources(RHICmdList, MeshDataToUse->Positions.Num(), MeshDataToUse->Indices.Num())
1254         Записывает в TrackProxy->bNextFrameMeshDataSelected значение bNextFrame
1256         Объявляет — const int32 NumVertices = MeshDataToUse->Positions.Num();
1258         Если (MeshDataToUse->VertexInfo.bHasTangentX)
1259           Вызывает TrackProxy->TangentXBuffer.Update(RHICmdList, MeshDataToUse->TangentsX)
1260         Если (MeshDataToUse->VertexInfo.bHasTangentZ)
1261           Вызывает TrackProxy->TangentZBuffer.Update(RHICmdList, MeshDataToUse->TangentsZ)
1263         Если (!MeshDataToUse->VertexInfo.bConstantIndices)
1264           Вызывает TrackProxy->IndexBuffer.Update(RHICmdList, MeshDataToUse->Indices)
1266         Если (MeshDataToUse->VertexInfo.bHasUV0)
1267           Вызывает TrackProxy->TextureCoordinatesBuffer.Update(RHICmdList, MeshDataToUse->TextureCoordinates)
1269         Если (MeshDataToUse->VertexInfo.bHasColor0)
1270           Вызывает TrackProxy->ColorBuffer.Update(RHICmdList, MeshDataToUse->Colors)
1272         Объявляет — const bool bIsCompatibleWithCachedFrame = TrackProxy->IsTopologyCompatible( TrackProxy->PositionBufferFrameIndices[TrackProxy->CurrentPositionBufferIndex % 2], FrameIndexToUse);
1276         Если (!bHasMotionVectors)
1280           Если (TrackProxy->CurrentPositionBufferIndex == -1 || !bIsCompatibleWithCachedFrame || bSeeked)
1282             Вызывает TrackProxy->PositionBuffers[0].Update(RHICmdList, MeshDataToUse->Positions)
1283             Вызывает TrackProxy->PositionBuffers[1].Update(RHICmdList, MeshDataToUse->Positions)
1284             Записывает в TrackProxy->CurrentPositionBufferIndex значение 0
1285             Записывает в TrackProxy->PositionBufferFrameIndices[0] значение FrameIndexToUse
1286             Записывает в TrackProxy->PositionBufferFrameIndices[1] значение FrameIndexToUse
1292           Иначе
1294             Операция — TrackProxy->CurrentPositionBufferIndex++
1295             Вызывает TrackProxy->PositionBuffers[TrackProxy->CurrentPositionBufferIndex % 2].Update(RHICmdList, MeshDataToUse->Positions)
1296             Записывает в TrackProxy->PositionBufferFrameIndices[TrackProxy->CurrentPositionBufferIndex % 2] значение FrameIndexToUse
1299         Иначе
1301           Объявляет — TArray<FVector3f> ScaledMotionVectors;
1302           Объявляет — const bool bScaleMotionVectors = !FMath::IsNearlyEqual(MotionVectorScale, 1.0f);
1303           Если (bScaleMotionVectors)
1305             Объявляет — float InMotionVectorScale = MotionVectorScale;
1306             Вызывает ScaledMotionVectors.SetNum(MeshDataToUse->Positions.Num())
1307             Вызывает ParallelFor(MeshDataToUse->Positions.Num(), [InMotionVectorScale, &ScaledMotionVectors, &MeshDataToUse](int32 Index) { ScaledMotionVectors[Index] = MeshDataToUse->MotionVectors[Index] * InMotionVectorScale; })
1313           Объявляет — const TArray<FVector3f>& MotionVectors = bScaleMotionVectors ? ScaledMotionVectors : MeshDataToUse->MotionVectors;
1315           Объявляет — TArray<FVector3f> ExtrapolatedPositions;
1316           Если (bExtrapolateFrames)
1318             Вызывает ExtrapolatedPositions.SetNum(MeshDataToUse->Positions.Num())
1320             Объявляет — const float ShiftedInterpolationFactor = bNextFrame ? InterpolationFactor - 1.0f : InterpolationFactor;
1321             Вызывает ParallelFor(MeshDataToUse->Positions.Num(), [ShiftedInterpolationFactor, &MeshDataToUse, &ExtrapolatedPositions, &MotionVectors](int32 Index) { ExtrapolatedPositions[Index] = MeshDataToUse->Positions[Index] - ShiftedInterpolationFactor * MotionVectors[Index]; })
1327           Объявляет — float DeltaInterpolationFactor = InterpolationFactor - TrackProxy->PreviousInterpolationFactor;
1328           Обновляет DeltaInterpolationFactor операцией += с static_cast<float>(TrackProxy->FrameIndex - TrackProxy->PreviousFrameIndex)
1329           Записывает в DeltaInterpolationFactor значение FMath::Clamp(FMath::Abs(DeltaInterpolationFactor), 0.0f, 1.0f)
1330           Записывает в TrackProxy->SubframeInterpolationFactor значение FMath::IsNearlyEqual(DeltaInterpolationFactor, 1.0f, KINDA_SMALL_NUMBER) ? 1.0f : DeltaInterpolationFactor
1332           Записывает в TrackProxy->CurrentPositionBufferIndex значение 0
1333           Вызывает TrackProxy->PositionBuffers[0].Update(RHICmdList, bExtrapolateFrames ? ExtrapolatedPositions : MeshDataToUse->Positions)
1334           Вызывает TrackProxy->PositionBuffers[1].Update(RHICmdList, MotionVectors)
1335           Записывает в TrackProxy->PositionBufferFrameIndices[0] значение FrameIndexToUse
1336           Записывает в TrackProxy->PositionBufferFrameIndices[1] значение -1
1337           Записывает в TrackProxy->PositionBufferFrameTimes[0] значение Time
1338           Записывает в TrackProxy->PositionBufferFrameTimes[1] значение Time
1343     Ветка препроцессора — #if 0
1344       Объявляет — bool bOffloadUpdate = CVarOffloadUpdate.GetValueOnRenderThread() != 0;
1345       Если (TrackProxy->SampleIndex != TrackProxy->UploadedSampleIndex)
1347         Записывает в TrackProxy->UploadedSampleIndex значение TrackProxy->SampleIndex
1349         Если (bOffloadUpdate)
1351           Вызывает check(false)
1353           Вызывает TrackProxy->IndexBuffer.UpdateSizeOnly(RHICmdList, TrackProxy->MeshData->Indices.Num())
1354           Вызывает TrackProxy->VertexBuffer.UpdateSizeTyped<FNoPositionVertex>(RHICmdList, TrackProxy->MeshData->Vertices.Num())
1357           Объявляет — FGraphEventRef CompletionFence = FFunctionGraphTask::CreateAndDispatchWhenReady([]() { }, GET_STATID(STAT_BufferUpdateTask), NULL, ENamedThreads::AnyThread);
1363           Операция — new (RHICmdList.AllocCommand<FRHICommandUpdateGeometryCacheBuffer>())FRHICommandUpdateGeometryCacheBuffer( CompletionFence, TrackProxy->VertexBuffer.VertexBufferRHI, TrackProxy->MeshData->Vertices.GetData(), TrackProxy->VertexBuffer.GetSizeInBytes(), TrackProxy->IndexBuffer.IndexBufferRHI, TrackProxy->MeshData->Indices.GetData(), TrackProxy->IndexBuffer.SizeInBytes())
1372         Иначе
1374           Вызывает TrackProxy->IndexBuffer.Update(TrackProxy->MeshData->Indices)
1375           Вызывает TrackProxy->VertexBuffer.Update(TrackProxy->MeshData->Vertices)
1378           Если (TrackProxy->CurrentPositionBufferIndex == -1)
1380             Вызывает TrackProxy->PositonBuffers[0].Update(TrackProxy->MeshData->Vertices)
1381             Вызывает TrackProxy->PositonBuffers[1].Update(TrackProxy->MeshData->Vertices)
1382             Записывает в TrackProxy->CurrentPositionBufferIndex значение 0
1384           Иначе
1386             Операция — TrackProxy->CurrentPositionBufferIndex++
1387             Вызывает TrackProxy->PositonBuffers[TrackProxy->CurrentPositionBufferIndex % 2].Update(TrackProxy->MeshData->Vertices)
```

<a id="sym-635247"></a>

## FGeometryCacheSceneProxy::FrameUpdate::__anonb758c0d20602

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1308 · function

```
FGeometryCacheSceneProxy::FrameUpdate::__anonb758c0d20602(int32 Index)
```

Лямбда AST · строки 1308–1310

```
1307 Захват лямбды — [InMotionVectorScale, &ScaledMotionVectors, &MeshDataToUse]
1309 Записывает в ScaledMotionVectors[Index] значение MeshDataToUse->MotionVectors[Index] * InMotionVectorScale
```

<a id="sym-635248"></a>

## FGeometryCacheSceneProxy::FrameUpdate::__anonb758c0d20702

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1322 · function

```
FGeometryCacheSceneProxy::FrameUpdate::__anonb758c0d20702(int32 Index)
```

Лямбда AST · строки 1322–1324

```
1321 Захват лямбды — [ShiftedInterpolationFactor, &MeshDataToUse, &ExtrapolatedPositions, &MotionVectors]
1323 Записывает в ExtrapolatedPositions[Index] значение MeshDataToUse->Positions[Index] - ShiftedInterpolationFactor * MotionVectors[Index]
```

<a id="sym-635249"></a>

## FGeometryCacheSceneProxy::InitRayTracing

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1398 · function

```
void FGeometryCacheSceneProxy::InitRayTracing(FRHICommandListBase & RHICmdList)
```

AST · строки 1398–1446

```
1400 Перебор — for (FGeomCacheTrackProxy* Section : Tracks)
1402   Если (Section != nullptr)
1404     Объявляет — const FVisibilitySample& VisibilitySample = Section->GetVisibilitySample(Time, bLooping);
1405     Если (!VisibilitySample.bVisibilityState)
1407       Переходит к следующей итерации — continue;
1410     Объявляет — FRayTracingGeometryInitializer Initializer;
1411     Записывает в Initializer.DebugName значение RayTracingDebugName
1412     Объявляет — const int PositionBufferIndex = Section->CurrentPositionBufferIndex != -1 ? Section->CurrentPositionBufferIndex % 2 : 0;
1413     Записывает в Initializer.TotalPrimitiveCount значение 0
1414     Записывает в Initializer.GeometryType значение RTGT_Triangles
1415     Записывает в Initializer.bFastBuild значение false
1416     Записывает в Initializer.bAllowCompaction значение false
1418     Объявляет — TArray<FRayTracingGeometrySegment> Segments;
1419     Объявляет — const FGeometryCacheMeshData* MeshData = Section->bNextFrameMeshDataSelected ? Section->NextFrameMeshData : Section->MeshData;
1420     Перебор — for (const FGeometryCacheMeshBatchInfo& BatchInfo : MeshData->BatchesInfo)
1422       Объявляет — FRayTracingGeometrySegment Segment;
1423       Записывает в Segment.FirstPrimitive значение BatchInfo.StartIndex / 3
1424       Записывает в Segment.NumPrimitives значение BatchInfo.NumTriangles
1425       Записывает в Segment.VertexBuffer значение Section->PositionBuffers[PositionBufferIndex].VertexBufferRHI
1426       Записывает в Segment.MaxVertices значение Section->PositionBuffers[PositionBufferIndex].GetSizeInBytes() / Segment.VertexBufferStride
1427       Вызывает Segments.Add(Segment)
1428       Обновляет Initializer.TotalPrimitiveCount операцией += с BatchInfo.NumTriangles
1431     Записывает в Initializer.Segments значение Segments
1434     Если (Initializer.TotalPrimitiveCount > 0)
1436       Записывает в Initializer.IndexBuffer значение Section->IndexBuffer.IndexBufferRHI
1439     Вызывает Section->RayTracingGeometry.SetInitializer(Initializer)
1440     Вызывает Section->RayTracingGeometry.InitResource(RHICmdList)
1442     Записывает в Section->bInitializedRayTracing значение true
```

<a id="sym-635250"></a>

## FGeometryCacheSceneProxy::UpdateSectionWorldMatrix

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1449 · function

```
void FGeometryCacheSceneProxy::UpdateSectionWorldMatrix(const int32 SectionIndex,const FMatrix & WorldMatrix)
```

AST · строки 1449–1453

```
1451 Вызывает check(SectionIndex < Tracks.Num() && "Section Index out of range")
1452 Записывает в Tracks[SectionIndex]->WorldMatrix значение WorldMatrix
```

<a id="sym-635251"></a>

## FGeometryCacheSceneProxy::ClearSections

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1455 · function

```
void FGeometryCacheSceneProxy::ClearSections()
```

AST · строки 1455–1459

```
1457 Вызывает Tracks.Empty()
1458 Вызывает Scratch.Empty()
```

<a id="sym-635252"></a>

## FGeomCacheTrackProxy::InitRenderResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1461 · function

```
void FGeomCacheTrackProxy::InitRenderResources(FRHICommandListBase & RHICmdList,int32 NumVertices,int32 NumIndices)
```

AST · строки 1461–1498

```
1463 Вызывает check(NumVertices)
1464 Вызывает check(NumIndices)
1467 Вызывает TangentXBuffer.Init(NumVertices * sizeof(FPackedNormal))
1468 Вызывает TangentZBuffer.Init(NumVertices * sizeof(FPackedNormal))
1469 Вызывает TextureCoordinatesBuffer.Init(NumVertices * sizeof(FVector2f))
1470 Вызывает ColorBuffer.Init(NumVertices * sizeof(FColor))
1472 Вызывает PositionBuffers[0].Init(NumVertices * sizeof(FVector3f))
1473 Вызывает PositionBuffers[1].Init(NumVertices * sizeof(FVector3f))
1474 Записывает в CurrentPositionBufferIndex значение -1
1475 Записывает в PositionBufferFrameIndices[0] значение PositionBufferFrameIndices[1] = -1
1476 Записывает в PositionBufferFrameTimes[0] значение PositionBufferFrameTimes[1] = -1.0f
1479 Записывает в IndexBuffer.NumAllocatedIndices значение NumIndices
1480 Записывает в IndexBuffer.NumValidIndices значение 0
1483 Объявляет — FGeometryCacheVertexVertexFactory::FDataType Data;
1484 Вызывает FGeomCacheVertexFactory::InitComponentVF(&PositionBuffers[0], &PositionBuffers[1], &TangentXBuffer, &TangentZBuffer, &TextureCoordinatesBuffer, &ColorBuffer, Data)
1485 Вызывает VertexFactory.SetData(RHICmdList, Data)
1488 Вызывает PositionBuffers[0].InitResource(RHICmdList)
1489 Вызывает PositionBuffers[1].InitResource(RHICmdList)
1490 Вызывает TangentXBuffer.InitResource(RHICmdList)
1491 Вызывает TangentZBuffer.InitResource(RHICmdList)
1492 Вызывает TextureCoordinatesBuffer.InitResource(RHICmdList)
1493 Вызывает ColorBuffer.InitResource(RHICmdList)
1494 Вызывает IndexBuffer.InitResource(RHICmdList)
1495 Вызывает VertexFactory.InitResource(RHICmdList)
1497 Записывает в bResourcesInitialized значение true
```

<a id="sym-635253"></a>

## FGeomCacheTrackProxy::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1500 · function

```
bool FGeomCacheTrackProxy::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 1500–1507

```
1502 Если (UGeometryCacheTrackStreamable* StreamableTrack = Cast<UGeometryCacheTrackStreamable>(Track))
1504   Возвращает StreamableTrack->GetRenderResource()->UpdateMeshData(Time, bLooping, InOutMeshSampleIndex, OutMeshData)
1506 Возвращает false
```

<a id="sym-635254"></a>

## FGeomCacheTrackProxy::GetMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1509 · function

```
bool FGeomCacheTrackProxy::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 1509–1516

```
1511 Если (UGeometryCacheTrackStreamable* StreamableTrack = Cast<UGeometryCacheTrackStreamable>(Track))
1513   Возвращает StreamableTrack->GetRenderResource()->DecodeMeshData(SampleIndex, OutMeshData)
1515 Возвращает false
```

<a id="sym-635255"></a>

## FGeomCacheTrackProxy::IsTopologyCompatible

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1518 · function

```
bool FGeomCacheTrackProxy::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

AST · строки 1518–1525

```
1520 Если (UGeometryCacheTrackStreamable* StreamableTrack = Cast<UGeometryCacheTrackStreamable>(Track))
1522   Возвращает StreamableTrack->GetRenderResource()->IsTopologyCompatible(SampleIndexA, SampleIndexB)
1524 Возвращает false
```

<a id="sym-635256"></a>

## FGeomCacheTrackProxy::GetVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1527 · function

```
const FVisibilitySample & FGeomCacheTrackProxy::GetVisibilitySample(float Time,const bool bLooping) const
```

Границы Ctags · строки 1527–1534

```
1529 Если (UGeometryCacheTrackStreamable* StreamableTrack = Cast<UGeometryCacheTrackStreamable>(Track))
1531   Возвращает StreamableTrack->GetVisibilitySample(Time, bLooping)
1533 Возвращает FVisibilitySample::InvisibleSample
```

<a id="sym-635257"></a>

## FGeomCacheTrackProxy::FindSampleIndexesFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1536 · function

```
void FGeomCacheTrackProxy::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InInterpolationFactor)
```

AST · строки 1536–1542

```
1538 Если (UGeometryCacheTrackStreamable* StreamableTrack = Cast<UGeometryCacheTrackStreamable>(Track))
1540   Вызывает StreamableTrack->FindSampleIndexesFromTime(Time, bLooping, bIsPlayingBackwards, OutFrameIndex, OutNextFrameIndex, InInterpolationFactor)
```

<a id="sym-635258"></a>

## FGeomCacheVertexFactory::FGeomCacheVertexFactory

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1544 · function

```
FGeomCacheVertexFactory::FGeomCacheVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1544–1548

```
1545 Инициализирует — : FGeometryCacheVertexVertexFactory(InFeatureLevel)
1546 Пустое тело функции.
```

<a id="sym-635259"></a>

## FGeomCacheVertexFactory::InitDummyComponentVF

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1550 · function

```
void FGeomCacheVertexFactory::InitDummyComponentVF(FGeometryCacheVertexVertexFactory::FDataType & OutData)
```

AST · строки 1550–1572

```
1552 Записывает в OutData.bIsDummyData значение true
1555 Объявляет — FGeomCacheVertexBuffer PositionBuffers[2];
1556 Объявляет — FGeomCacheTangentBuffer TangentXBuffer;
1557 Объявляет — FGeomCacheTangentBuffer TangentZBuffer;
1558 Объявляет — FGeomCacheVertexBuffer TextureCoordinatesBuffer;
1559 Объявляет — FGeomCacheColorBuffer ColorBuffer;
1560 Вызывает InitComponentVF(&PositionBuffers[0], &PositionBuffers[1], &TangentXBuffer, &TangentZBuffer, &TextureCoordinatesBuffer, &ColorBuffer, OutData)
1563 Записывает в OutData.PositionComponent.VertexBuffer значение nullptr
1564 Перебор — for (FVertexStreamComponent& TextureStreamComponent : OutData.TextureCoordinates)
1566   Записывает в TextureStreamComponent.VertexBuffer значение nullptr
1568 Записывает в OutData.TangentBasisComponents[0].VertexBuffer значение nullptr
1569 Записывает в OutData.TangentBasisComponents[1].VertexBuffer значение nullptr
1570 Записывает в OutData.ColorComponent.VertexBuffer значение nullptr
1571 Записывает в OutData.MotionBlurDataComponent.VertexBuffer значение nullptr
```

<a id="sym-635260"></a>

## FGeomCacheVertexFactory::InitComponentVF

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1574 · function

```
void FGeomCacheVertexFactory::InitComponentVF(const FVertexBuffer * PositionBuffer,const FVertexBuffer * MotionBlurDataBuffer,const FVertexBuffer * TangentXBuffer,const FVertexBuffer * TangentZBuffer,const FVertexBuffer * TextureCoordinateBuffer,const FVertexBuffer * ColorBuffer,FGeometryCacheVertexVertexFactory::FDataType & OutData)
```

AST · строки 1574–1585

```
1577 Записывает в OutData.PositionComponent значение FVertexStreamComponent(PositionBuffer, 0, sizeof(FVector3f), VET_Float3)
1579 Вызывает OutData.TextureCoordinates.Empty()
1580 Вызывает OutData.TextureCoordinates.Add(FVertexStreamComponent(TextureCoordinateBuffer, 0, sizeof(FVector2f), VET_Float2))
1581 Записывает в OutData.TangentBasisComponents[0] значение FVertexStreamComponent(TangentXBuffer, 0, sizeof(FPackedNormal), VET_PackedNormal)
1582 Записывает в OutData.TangentBasisComponents[1] значение FVertexStreamComponent(TangentZBuffer, 0, sizeof(FPackedNormal), VET_PackedNormal)
1583 Записывает в OutData.ColorComponent значение FVertexStreamComponent(ColorBuffer, 0, sizeof(FColor), VET_Color)
1584 Записывает в OutData.MotionBlurDataComponent значение FVertexStreamComponent(MotionBlurDataBuffer, 0, sizeof(FVector3f), VET_Float3)
```

<a id="sym-635261"></a>

## FGeomCacheVertexFactory::Init

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1587 · function

```
void FGeomCacheVertexFactory::Init(FRHICommandListBase & RHICmdList,const FVertexBuffer * PositionBuffer,const FVertexBuffer * MotionBlurDataBuffer,const FVertexBuffer * TangentXBuffer,const FVertexBuffer * TangentZBuffer,const FVertexBuffer * TextureCoordinateBuffer,const FVertexBuffer * ColorBuffer)
```

AST · строки 1587–1593

```
1590 Объявляет — FDataType NewData;
1591 Вызывает InitComponentVF(PositionBuffer, MotionBlurDataBuffer, TangentXBuffer, TangentZBuffer, TextureCoordinateBuffer, ColorBuffer, NewData)
1592 Вызывает SetData(RHICmdList, NewData)
```

<a id="sym-635262"></a>

## CreateGeomCacheIndexBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1595 · function

```
FBufferRHIRef CreateGeomCacheIndexBuffer(FRHICommandListBase & RHICmdList,int32 NumAllocatedIndices)
```

AST · строки 1595–1603

```
1597 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex<uint32>(TEXT("FGeomCacheIndexBuffer"), NumAllocatedIndices) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
1602 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-635263"></a>

## FGeomCacheIndexBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1605 · function

```
void FGeomCacheIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1605–1618

```
1607 Записывает в IndexBufferRHI значение CreateGeomCacheIndexBuffer(RHICmdList, NumAllocatedIndices)
1608 Записывает в NumValidIndices значение 0
1610 Если (IndexBufferRHI && NumAllocatedIndices)
1612   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( IndexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-635264"></a>

## FGeomCacheIndexBuffer::ReleaseRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1620 · function

```
void FGeomCacheIndexBuffer::ReleaseRHI()
```

AST · строки 1620–1624

```
1622 Вызывает BufferSRV.SafeRelease()
1623 Вызывает FIndexBuffer::ReleaseRHI()
```

<a id="sym-635265"></a>

## FGeomCacheIndexBuffer::Update

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1626 · function

```
void FGeomCacheIndexBuffer::Update(FRHICommandListBase & RHICmdList,const TArray<uint32> & Indices)
```

AST · строки 1626–1675

```
1628 Вызывает SCOPE_CYCLE_COUNTER(STAT_IndexBufferUpdate)
1630 Объявляет — void* Buffer = nullptr;
1632 Записывает в NumValidIndices значение 0
1635 Объявляет — bool bReallocate = false;
1636 Если (Indices.Num() > NumAllocatedIndices)
1638   Записывает в NumAllocatedIndices значение Indices.Num()
1639   Записывает в IndexBufferRHI значение CreateGeomCacheIndexBuffer(RHICmdList, NumAllocatedIndices)
1640   Записывает в bReallocate значение true
1643 Если (Indices.Num() > 0)
1646   Записывает в Buffer значение RHICmdList.LockBuffer(IndexBufferRHI, 0, NumAllocatedIndices * sizeof(uint32), RLM_WriteOnly)
1650 Если (Buffer)
1652   Вызывает FMemory::Memcpy(Buffer, Indices.GetData(), Indices.Num() * sizeof(uint32))
1653   Записывает в NumValidIndices значение Indices.Num()
1657   Объявляет — uint32* LockedIndices = reinterpret_cast<uint32*>(Buffer);
1658   Объявляет — uint32 ValidIndexValue = Indices[0];
1659   Цикл — for (int32 i = NumValidIndices; i < NumAllocatedIndices; ++i)
1661     Записывает в LockedIndices[i] значение ValidIndexValue
1664   Вызывает RHICmdList.UnlockBuffer(IndexBufferRHI)
1667 Если (bReallocate && IndexBufferRHI && NumAllocatedIndices)
1669   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( IndexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-635266"></a>

## FGeomCacheIndexBuffer::UpdateSizeOnly

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1677 · function

```
void FGeomCacheIndexBuffer::UpdateSizeOnly(FRHICommandListBase & RHICmdList,int32 NewNumIndices)
```

AST · строки 1677–1697

```
1680 Объявляет — bool bReallocate = false;
1681 Если (NewNumIndices > NumAllocatedIndices)
1683   Записывает в IndexBufferRHI значение CreateGeomCacheIndexBuffer(RHICmdList, NewNumIndices)
1684   Записывает в NumAllocatedIndices значение NewNumIndices
1685   Записывает в NumValidIndices значение 0
1686   Записывает в bReallocate значение true
1689 Если (bReallocate && IndexBufferRHI && NumAllocatedIndices)
1691   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( IndexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-635267"></a>

## CreateGeomCacheVertexBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1699 · function

```
FBufferRHIRef CreateGeomCacheVertexBuffer(FRHICommandListBase & RHICmdList,const TCHAR * Name,int32 SizeInBytes)
```

AST · строки 1699–1707

```
1701 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FGeomCacheVertexBuffer"), SizeInBytes) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
1706 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-635268"></a>

## FGeomCacheVertexBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1709 · function

```
void FGeomCacheVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1709–1721

```
1711 Записывает в VertexBufferRHI значение CreateGeomCacheVertexBuffer(RHICmdList, TEXT("FGeomCacheVertexBuffer"), SizeInBytes)
1713 Если (VertexBufferRHI && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1715   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-635269"></a>

## FGeomCacheVertexBuffer::ReleaseRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1723 · function

```
void FGeomCacheVertexBuffer::ReleaseRHI()
```

AST · строки 1723–1727

```
1725 Вызывает BufferSRV.SafeRelease()
1726 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-635270"></a>

## FGeomCacheTangentBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1729 · function

```
void FGeomCacheTangentBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1729–1741

```
1731 Записывает в VertexBufferRHI значение CreateGeomCacheVertexBuffer(RHICmdList, TEXT("FGeomCacheTangentBuffer"), SizeInBytes)
1733 Если (VertexBufferRHI && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1735   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
```

<a id="sym-635271"></a>

## FGeomCacheColorBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1743 · function

```
void FGeomCacheColorBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1743–1755

```
1745 Записывает в VertexBufferRHI значение CreateGeomCacheVertexBuffer(RHICmdList, TEXT("FGeomCacheColorBuffer"), SizeInBytes)
1747 Если (VertexBufferRHI && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1749   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_B8G8R8A8))
```

<a id="sym-635272"></a>

## FGeomCacheVertexBuffer::UpdateRaw

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1757 · function

```
void FGeomCacheVertexBuffer::UpdateRaw(FRHICommandListBase & RHICmdList,const void * Data,int32 NumItems,int32 ItemSizeBytes,int32 ItemStrideBytes)
```

AST · строки 1757–1802

```
1759 Вызывает SCOPE_CYCLE_COUNTER(STAT_VertexBufferUpdate)
1760 Объявляет — int32 NewSizeInBytes = ItemSizeBytes * NumItems;
1761 Объявляет — bool bCanMemcopy = ItemSizeBytes == ItemStrideBytes;
1764 Объявляет — EPixelFormat Format = BufferSRV ? BufferSRV->GetDesc().Buffer.SRV.Format : PF_R32_FLOAT;
1766 Объявляет — bool bReallocate = false;
1767 Если (NewSizeInBytes > SizeInBytes)
1769   Записывает в SizeInBytes значение NewSizeInBytes
1770   Записывает в VertexBufferRHI значение CreateGeomCacheVertexBuffer(RHICmdList, TEXT("FGeomCacheVertexBuffer"), SizeInBytes)
1771   Записывает в bReallocate значение true
1774 Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBufferRHI, 0, SizeInBytes, RLM_WriteOnly);
1776 Если (bCanMemcopy)
1778   Вызывает FMemory::Memcpy(VertexBufferData, Data, NewSizeInBytes)
1780 Иначе
1782   Объявляет — int8* InBytes = (int8*)Data;
1783   Объявляет — int8* OutBytes = (int8*)VertexBufferData;
1784   Цикл — for (int32 ItemId = 0; ItemId < NumItems; ItemId++)
1786     Вызывает FMemory::Memcpy(OutBytes, InBytes, ItemSizeBytes)
1787     Обновляет InBytes операцией += с ItemStrideBytes
1788     Обновляет OutBytes операцией += с ItemSizeBytes
1792 Вызывает RHICmdList.UnlockBuffer(VertexBufferRHI)
1794 Если (bReallocate && VertexBufferRHI && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1796   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
```

<a id="sym-635273"></a>

## FGeomCacheVertexBuffer::UpdateSize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheSceneProxy.cpp, строка 1804 · function

```
void FGeomCacheVertexBuffer::UpdateSize(FRHICommandListBase & RHICmdList,int32 NewSizeInBytes)
```

AST · строки 1804–1822

```
1806 Объявляет — bool bReallocate = false;
1807 Если (NewSizeInBytes > SizeInBytes)
1809   Записывает в SizeInBytes значение NewSizeInBytes
1810   Записывает в VertexBufferRHI значение CreateGeomCacheVertexBuffer(RHICmdList, TEXT("FGeomCacheVertexBuffer"), SizeInBytes)
1811   Записывает в bReallocate значение true
1814 Если (bReallocate && VertexBufferRHI && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1816   Записывает в BufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-635274"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogGeoCaStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-635275"></a>

## FGeometryCacheStreamingManager::FGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 37 · prototype

```
FGeometryCacheStreamingManager::FGeometryCacheStreamingManager()
```

[Разбор связанной реализации](symbols-0636.md#sym-635296)

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-635276"></a>

## FGeometryCacheStreamingManager::~FGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 39 · prototype

```
FGeometryCacheStreamingManager::~FGeometryCacheStreamingManager()
```

[Разбор связанной реализации](symbols-0636.md#sym-635297)

<a id="sym-635277"></a>

## FGeometryCacheStreamingManager::UpdateResourceStreaming

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 42 · prototype

```
void FGeometryCacheStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-0636.md#sym-635298)

Комментарий исходника

```
IStreamingManager interface
```

<a id="sym-635278"></a>

## FGeometryCacheStreamingManager::BlockTillAllRequestsFinished

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 43 · prototype

```
int32 FGeometryCacheStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-0636.md#sym-635299)

<a id="sym-635279"></a>

## FGeometryCacheStreamingManager::CancelForcedResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 44 · prototype

```
void FGeometryCacheStreamingManager::CancelForcedResources()
```

[Разбор связанной реализации](symbols-0636.md#sym-635300)

<a id="sym-635280"></a>

## FGeometryCacheStreamingManager::NotifyLevelChange

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 45 · prototype

```
void FGeometryCacheStreamingManager::NotifyLevelChange()
```

[Разбор связанной реализации](symbols-0636.md#sym-635301)

<a id="sym-635281"></a>

## FGeometryCacheStreamingManager::SetDisregardWorldResourcesForFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 46 · prototype

```
void FGeometryCacheStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

[Разбор связанной реализации](symbols-0636.md#sym-635302)

<a id="sym-635282"></a>

## FGeometryCacheStreamingManager::AddLevel

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 47 · prototype

```
void FGeometryCacheStreamingManager::AddLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-0636.md#sym-635303)

<a id="sym-635283"></a>

## FGeometryCacheStreamingManager::RemoveLevel

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 48 · prototype

```
void FGeometryCacheStreamingManager::RemoveLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-0636.md#sym-635304)

<a id="sym-635284"></a>

## FGeometryCacheStreamingManager::NotifyLevelOffset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 49 · prototype

```
void FGeometryCacheStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

[Разбор связанной реализации](symbols-0636.md#sym-635305)

<a id="sym-635285"></a>

## FGeometryCacheStreamingManager::AddGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 53 · prototype

```
void FGeometryCacheStreamingManager::AddGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635306)

Комментарий исходника

```
IGeometryCacheStreamingManager interface
```

<a id="sym-635286"></a>

## FGeometryCacheStreamingManager::RemoveGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 54 · prototype

```
void FGeometryCacheStreamingManager::RemoveGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635307)

<a id="sym-635287"></a>

## FGeometryCacheStreamingManager::IsManagedGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 55 · prototype

```
bool FGeometryCacheStreamingManager::IsManagedGeometryCache(const UGeometryCacheTrackStreamable * Cache) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635308)

<a id="sym-635288"></a>

## FGeometryCacheStreamingManager::IsStreamingInProgress

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 56 · prototype

```
bool FGeometryCacheStreamingManager::IsStreamingInProgress(const UGeometryCacheTrackStreamable * Cache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635309)

<a id="sym-635289"></a>

## FGeometryCacheStreamingManager::AddStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 57 · prototype

```
void FGeometryCacheStreamingManager::AddStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635310)

<a id="sym-635290"></a>

## FGeometryCacheStreamingManager::RemoveStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 58 · prototype

```
void FGeometryCacheStreamingManager::RemoveStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635311)

<a id="sym-635291"></a>

## FGeometryCacheStreamingManager::IsManagedComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 59 · prototype

```
bool FGeometryCacheStreamingManager::IsManagedComponent(const UGeometryCacheComponent * CacheComponent) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635315)

<a id="sym-635292"></a>

## FGeometryCacheStreamingManager::PrefetchData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 60 · prototype

```
void FGeometryCacheStreamingManager::PrefetchData(UGeometryCacheComponent * CacheComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635313)

<a id="sym-635293"></a>

## FGeometryCacheStreamingManager::MapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 61 · prototype

```
const uint8 * FGeometryCacheStreamingManager::MapChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex,uint32 * OutChunkSize=nullptr)
```

[Разбор связанной реализации](symbols-0636.md#sym-635316)

<a id="sym-635294"></a>

## FGeometryCacheStreamingManager::UnmapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 62 · prototype

```
void FGeometryCacheStreamingManager::UnmapChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635317)

<a id="sym-635295"></a>

## FGeometryCacheStreamingManager::PrefetchDataInternal

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 67 · prototype

```
void FGeometryCacheStreamingManager::PrefetchDataInternal(UGeometryCacheComponent * CacheComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635312)

<a id="sym-635296"></a>

## FGeometryCacheStreamingManager::FGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 80 · function

```
FGeometryCacheStreamingManager::FGeometryCacheStreamingManager()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-635297"></a>

## FGeometryCacheStreamingManager::~FGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 84 · function

```
FGeometryCacheStreamingManager::~FGeometryCacheStreamingManager()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-635298"></a>

## FGeometryCacheStreamingManager::UpdateResourceStreaming

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 88 · function

```
void FGeometryCacheStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST с фрагментами · строки 88–154

```
90 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateResourceStreaming)
91 Вызывает check(IsInGameThread())
93 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
96 Цикл — for (auto Iter = StreamingGeometryCaches.CreateIterator(); Iter; ++Iter)
98   Объявляет — FStreamingGeometryCacheData* &CacheData = Iter.Value();
99   Вызывает CacheData->ResetNeededChunks()
103 Перебор — for (UGeometryCacheComponent* Component : StreamingComponents)
105   Объявляет — UGeometryCache* GC = Component->GeometryCache;
106   Если (GC)
108     Перебор — for (auto Track : GC->Tracks)
110       Объявляет — UGeometryCacheTrackStreamable* GCTS = Cast<UGeometryCacheTrackStreamable>(Track);
111       Если (GCTS)
113         Объявляет — FStreamingGeometryCacheData** DataPtr = StreamingGeometryCaches.Find(GCTS);
114         Если (DataPtr)
116           Объявляет — float RequestStartTime = Component->GetAnimationTime() - (Component->GetPlaybackDirection() * CVarTrailingSeconds.GetValueOnGameThread());
120           Объявляет — float RequestEndTime = RequestStartTime + Component->GetPlaybackDirection() * CVarLookaheadSeconds.GetValueOnGameThread();
121           Если (RequestStartTime > RequestEndTime)
123             Объявляет — float tmp = RequestEndTime;
124             Записывает в RequestEndTime значение RequestStartTime
125             Записывает в RequestStartTime значение tmp
128           Объявляет — TArray<int32> ChunksNeeded;
129           Вызывает GCTS->GetChunksForTimeRange(RequestStartTime, RequestEndTime, Component->IsLooping(), ChunksNeeded)
131           Перебор — for (int32 ChunkId : ChunksNeeded)
133             Вызывает (*DataPtr)->AddNeededChunk(ChunkId)
141 Объявляет — double ThisTickTime = FPlatformTime::Seconds();
142 Объявляет — double Delta = ThisTickTime - LastTickTime;
143 Объявляет — unsigned BandWidthSinceLastTick = IoBandwidth.Reset();
145 Вызывает SET_MEMORY_STAT(STAT_IOBandwidth, BandWidthSinceLastTick)
146 Записывает в LastTickTime значение ThisTickTime
149 Цикл — for (auto Iter = StreamingGeometryCaches.CreateIterator(); Iter; ++Iter)
151   Объявляет — FStreamingGeometryCacheData* CacheData = Iter.Value();
152   Вызывает CacheData->UpdateStreamingStatus()
```

<a id="sym-635299"></a>

## FGeometryCacheStreamingManager::BlockTillAllRequestsFinished

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 156 · function

```
int32 FGeometryCacheStreamingManager::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST с фрагментами · строки 156–186

```
158 Вызывает SCOPE_CYCLE_COUNTER(STAT_BlockTillAllRequestsFinished)
160 Объявляет — int32 Result = 0;
162 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
163 Если (TimeLimit == 0.0f)
165   Цикл — for (auto Iter = StreamingGeometryCaches.CreateIterator(); Iter; ++Iter)
167     Вызывает Iter.Value()->BlockTillAllRequestsFinished()
170 Иначе
172   Объявляет — double EndTime = FPlatformTime::Seconds() + TimeLimit;
173   Цикл — for (auto Iter = StreamingGeometryCaches.CreateIterator(); Iter; ++Iter)
175     Объявляет — float ThisTimeLimit = static_cast<float>(EndTime - FPlatformTime::Seconds());
176     Если (ThisTimeLimit < .001f || // one ms is the granularity of the platform event system !Iter.Value()->BlockTillAllRequestsFinished(ThisTimeLimit))
179       Записывает в Result значение 1
180       Выходит из ближайшего цикла или switch — break;
185 Возвращает Result
```

<a id="sym-635300"></a>

## FGeometryCacheStreamingManager::CancelForcedResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 188 · function

```
void FGeometryCacheStreamingManager::CancelForcedResources()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-635301"></a>

## FGeometryCacheStreamingManager::NotifyLevelChange

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 192 · function

```
void FGeometryCacheStreamingManager::NotifyLevelChange()
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-635302"></a>

## FGeometryCacheStreamingManager::SetDisregardWorldResourcesForFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 196 · function

```
void FGeometryCacheStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-635303"></a>

## FGeometryCacheStreamingManager::AddLevel

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 200 · function

```
void FGeometryCacheStreamingManager::AddLevel(class ULevel * Level)
```

AST · строки 200–203

```
202 Вызывает check(IsInGameThread())
```

<a id="sym-635304"></a>

## FGeometryCacheStreamingManager::RemoveLevel

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 205 · function

```
void FGeometryCacheStreamingManager::RemoveLevel(class ULevel * Level)
```

AST · строки 205–208

```
207 Вызывает check(IsInGameThread())
```

<a id="sym-635305"></a>

## FGeometryCacheStreamingManager::NotifyLevelOffset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 210 · function

```
void FGeometryCacheStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

AST · строки 210–213

```
212 Вызывает check(IsInGameThread())
```

<a id="sym-635306"></a>

## FGeometryCacheStreamingManager::AddGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 215 · function

```
void FGeometryCacheStreamingManager::AddGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

AST · строки 215–225

```
217 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
219 Объявляет — FRWScopeLock WriteLock(StreamingGeometryCachesLock, SLT_Write);
220 Объявляет — FStreamingGeometryCacheData* &CacheData = StreamingGeometryCaches.FindOrAdd(Cache);
221 Если (CacheData == nullptr)
223   Записывает в CacheData значение new FStreamingGeometryCacheData(Cache)
```

<a id="sym-635307"></a>

## FGeometryCacheStreamingManager::RemoveGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 227 · function

```
void FGeometryCacheStreamingManager::RemoveGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

AST · строки 227–248

```
229 Вызывает check(IsInGameThread())
232 Объявляет — FStreamingGeometryCacheData* CacheData = nullptr;
234 Объявляет — FRWScopeLock WriteLock(StreamingGeometryCachesLock, SLT_Write);
235 Объявляет — FStreamingGeometryCacheData** FoundCacheData = StreamingGeometryCaches.Find(Cache);
236 Если (FoundCacheData)
238   Записывает в CacheData значение *FoundCacheData
239   Вызывает StreamingGeometryCaches.Remove(Cache)
243 Если (CacheData != nullptr)
245   Вызывает check(CacheData != nullptr)
246   Операция — delete CacheData
```

<a id="sym-635308"></a>

## FGeometryCacheStreamingManager::IsManagedGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 250 · function

```
bool FGeometryCacheStreamingManager::IsManagedGeometryCache(const UGeometryCacheTrackStreamable * Cache) const
```

AST · строки 250–256

```
252 Вызывает check(IsInGameThread())
254 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
255 Возвращает StreamingGeometryCaches.Contains(Cache)
```

<a id="sym-635309"></a>

## FGeometryCacheStreamingManager::IsStreamingInProgress

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 258 · function

```
bool FGeometryCacheStreamingManager::IsStreamingInProgress(const UGeometryCacheTrackStreamable * Cache)
```

AST · строки 258–270

```
260 Вызывает check(IsInGameThread())
262 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
263 Объявляет — FStreamingGeometryCacheData** CacheData = StreamingGeometryCaches.Find(Cache);
264 Если (CacheData != nullptr)
266   Вызывает check(*CacheData != nullptr)
267   Возвращает (*CacheData)->IsStreamingInProgress()
269 Возвращает false
```

<a id="sym-635310"></a>

## FGeometryCacheStreamingManager::AddStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 272 · function

```
void FGeometryCacheStreamingManager::AddStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

AST · строки 272–278

```
274 Вызывает check(IsInGameThread())
275 Вызывает StreamingComponents.AddUnique(CacheComponent)
277 Вызывает PrefetchData(CacheComponent)
```

<a id="sym-635311"></a>

## FGeometryCacheStreamingManager::RemoveStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 280 · function

```
void FGeometryCacheStreamingManager::RemoveStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

AST · строки 280–284

```
282 Вызывает check(IsInGameThread())
283 Вызывает StreamingComponents.Remove(CacheComponent)
```

<a id="sym-635312"></a>

## FGeometryCacheStreamingManager::PrefetchDataInternal

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 286 · function

```
void FGeometryCacheStreamingManager::PrefetchDataInternal(UGeometryCacheComponent * CacheComponent)
```

AST · строки 286–305

```
288 Вызывает check(IsInGameThread())
289 Вызывает check(IsManagedComponent(CacheComponent))
291 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
292 Если (CacheComponent->GeometryCache)
294   Перебор — for (UGeometryCacheTrack* Track : CacheComponent->GeometryCache->Tracks)
296     Объявляет — UGeometryCacheTrackStreamable* GCTS = Cast<UGeometryCacheTrackStreamable>(Track);
297     Если (GCTS != nullptr)
299       Объявляет — FStreamingGeometryCacheData** data = StreamingGeometryCaches.Find(GCTS);
300       Вызывает checkf(data != nullptr, TEXT("No data could be prefetched for a track becasue the track was not registered with the manager."))
301       Вызывает (*data)->PrefetchData(CacheComponent)
```

<a id="sym-635313"></a>

## FGeometryCacheStreamingManager::PrefetchData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 307 · function

```
void FGeometryCacheStreamingManager::PrefetchData(UGeometryCacheComponent * CacheComponent)
```

AST · строки 307–326

```
309 Если (IsInGameThread())
311   Вызывает PrefetchDataInternal(CacheComponent)
313 Иначе
316   Объявляет — FWeakObjectPtr WeakComponent(CacheComponent);
317   Вызывает AsyncTask(ENamedThreads::GameThread, [this, WeakComponent]() { UGeometryCacheComponent* Component = Cast<UGeometryCacheComponent>(WeakComponent.Get()); if (Component) { PrefetchDataInternal(Component); } })
```

<a id="sym-635314"></a>

## FGeometryCacheStreamingManager::PrefetchData::__anon4c3e9de70102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 318 · function

```
FGeometryCacheStreamingManager::PrefetchData::__anon4c3e9de70102()
```

Лямбда AST · строки 318–324

```
317 Захват лямбды — [this, WeakComponent]
319 Объявляет — UGeometryCacheComponent* Component = Cast<UGeometryCacheComponent>(WeakComponent.Get());
320 Если (Component)
322   Вызывает PrefetchDataInternal(Component)
```

<a id="sym-635315"></a>

## FGeometryCacheStreamingManager::IsManagedComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 328 · function

```
bool FGeometryCacheStreamingManager::IsManagedComponent(const UGeometryCacheComponent * CacheComponent) const
```

AST · строки 328–332

```
330 Вызывает check(IsInGameThread())
331 Возвращает StreamingComponents.Contains(CacheComponent)
```

<a id="sym-635316"></a>

## FGeometryCacheStreamingManager::MapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 334 · function

```
const uint8 * FGeometryCacheStreamingManager::MapChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex,uint32 * OutChunkSize)
```

AST · строки 334–345

```
336 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
337 Объявляет — FStreamingGeometryCacheData** data = StreamingGeometryCaches.Find(Track);
338 Если (data)
340   Возвращает (*data)->MapChunk(ChunkIndex, OutChunkSize)
343 Вызывает UE_LOGF(LogGeoCaStreaming, Error, "Tried to map a chunk in an unregistered animation track.")
344 Возвращает nullptr
```

<a id="sym-635317"></a>

## FGeometryCacheStreamingManager::UnmapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 347 · function

```
void FGeometryCacheStreamingManager::UnmapChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex)
```

AST · строки 347–355

```
349 Объявляет — FRWScopeLock ReadLock(StreamingGeometryCachesLock, SLT_ReadOnly);
350 Объявляет — FStreamingGeometryCacheData** data = StreamingGeometryCaches.Find(Track);
351 Если (data)
353   Вызывает (*data)->UnmapChunk(ChunkIndex)
```

<a id="sym-635318"></a>

## IGeometryCacheStreamingManager::Get

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 357 · function

```
IGeometryCacheStreamingManager & IGeometryCacheStreamingManager::Get()
```

Границы Ctags · строки 357–361

```
359 Объявляет — static FGeometryCacheStreamingManager Instance;
360 Возвращает Instance
```

<a id="sym-635319"></a>

## IGeometryCacheStreamingManager::Register

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 363 · function

```
void IGeometryCacheStreamingManager::Register()
```

AST · строки 363–366

```
365 Вызывает IStreamingManager::Get().AddStreamingManager(&IGeometryCacheStreamingManager::Get())
```

<a id="sym-635320"></a>

## IGeometryCacheStreamingManager::Unregister

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.cpp, строка 368 · function

```
void IGeometryCacheStreamingManager::Unregister()
```

AST · строки 368–371

```
370 Вызывает IStreamingManager::Get().RemoveStreamingManager(&IGeometryCacheStreamingManager::Get())
```

<a id="sym-635321"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeoCaStreaming,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-635322"></a>

## IGeometryCacheStreamingManager::IGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 26 · function

```
IGeometryCacheStreamingManager::IGeometryCacheStreamingManager()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-635323"></a>

## IGeometryCacheStreamingManager::~IGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 29 · prototype

```
IGeometryCacheStreamingManager::~IGeometryCacheStreamingManager()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635324"></a>

## IGeometryCacheStreamingManager::Get

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 32 · prototype

```
struct:IGeometryCacheStreamingManager & IGeometryCacheStreamingManager::Get()
```

[Разбор связанной реализации](symbols-0636.md#sym-635318)

Комментарий исходника

```
Getter of the singleton
```

<a id="sym-635325"></a>

## IGeometryCacheStreamingManager::Register

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 35 · prototype

```
void IGeometryCacheStreamingManager::Register()
```

[Разбор связанной реализации](symbols-0636.md#sym-635319)

Комментарий исходника

```
Streaming manager interface registration enrollment
```

<a id="sym-635326"></a>

## IGeometryCacheStreamingManager::Unregister

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 38 · prototype

```
void IGeometryCacheStreamingManager::Unregister()
```

[Разбор связанной реализации](symbols-0636.md#sym-635320)

Комментарий исходника

```
Streaming manager interface registration removal
```

<a id="sym-635327"></a>

## IGeometryCacheStreamingManager::AddGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 41 · prototype

```
void IGeometryCacheStreamingManager::AddGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635328"></a>

## IGeometryCacheStreamingManager::RemoveGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 44 · prototype

```
void IGeometryCacheStreamingManager::RemoveGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635329"></a>

## IGeometryCacheStreamingManager::IsManagedGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 47 · prototype

```
bool IGeometryCacheStreamingManager::IsManagedGeometryCache(const UGeometryCacheTrackStreamable * Cache) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635330"></a>

## IGeometryCacheStreamingManager::IsStreamingInProgress

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 50 · prototype

```
bool IGeometryCacheStreamingManager::IsStreamingInProgress(const UGeometryCacheTrackStreamable * Cache)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635331"></a>

## IGeometryCacheStreamingManager::AddStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 53 · prototype

```
void IGeometryCacheStreamingManager::AddStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635332"></a>

## IGeometryCacheStreamingManager::RemoveStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 56 · prototype

```
void IGeometryCacheStreamingManager::RemoveStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635333"></a>

## IGeometryCacheStreamingManager::PrefetchData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 60 · prototype

```
void IGeometryCacheStreamingManager::PrefetchData(UGeometryCacheComponent * CacheComponent)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635334"></a>

## IGeometryCacheStreamingManager::IsManagedComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 63 · prototype

```
bool IGeometryCacheStreamingManager::IsManagedComponent(const UGeometryCacheComponent * CacheComponent) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635335"></a>

## IGeometryCacheStreamingManager::MapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 73 · prototype

```
const uint8 * IGeometryCacheStreamingManager::MapChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex,uint32 * OutChunkSize=nullptr)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635336"></a>

## IGeometryCacheStreamingManager::UnmapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheStreamingManager.h, строка 82 · prototype

```
void IGeometryCacheStreamingManager::UnmapChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-635337"></a>

## FVisibilitySample::VisibleSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 10 · prototype

```
const FVisibilitySample FVisibilitySample::VisibleSample(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-635338"></a>

## FVisibilitySample::InvisibleSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 11 · prototype

```
const FVisibilitySample FVisibilitySample::InvisibleSample(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-635339"></a>

## UGeometryCacheTrack::UGeometryCacheTrack

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 13 · function

```
UGeometryCacheTrack::UGeometryCacheTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
13 Инициализирует — : UObject(ObjectInitializer)
15 Записывает в NumMaterials значение 0
16 Записывает в Duration значение 0
```

<a id="sym-635340"></a>

## UGeometryCacheTrack::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 19 · function

```
const bool UGeometryCacheTrack::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-635341"></a>

## UGeometryCacheTrack::UpdateMatrixData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 24 · function

```
const bool UGeometryCacheTrack::UpdateMatrixData(const float Time,const bool bLooping,int32 & InOutMatrixSampleIndex,FMatrix & OutWorldMatrix)
```

AST · строки 24–38

```
27 Объявляет — const uint32 MatrixSampleIndex = FindSampleIndexFromTime(MatrixSampleTimes, Time, bLooping);
30 Если (MatrixSampleIndex != InOutMatrixSampleIndex)
32   Записывает в InOutMatrixSampleIndex значение MatrixSampleIndex
33   Записывает в OutWorldMatrix значение MatrixSamples[MatrixSampleIndex]
34   Возвращает true
37 Возвращает false
```

<a id="sym-635342"></a>

## UGeometryCacheTrack::UpdateBoundsData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 40 · function

```
const bool UGeometryCacheTrack::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

AST · строки 40–45

```
43 Вызывает check(false)
44 Возвращает false
```

<a id="sym-635343"></a>

## UGeometryCacheTrack::~UGeometryCacheTrack

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 47 · function

```
UGeometryCacheTrack::~UGeometryCacheTrack()
```

AST · строки 47–51

```
49 Вызывает MatrixSamples.Empty()
50 Вызывает MatrixSampleTimes.Empty()
```

<a id="sym-635344"></a>

## UGeometryCacheTrack::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 53 · function

```
void UGeometryCacheTrack::Serialize(FArchive & Ar)
```

AST · строки 53–64

```
55 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
56 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) >= FAnimPhysObjectVersion::GeometryCacheAssetDeprecation)
58   Вызывает Super::Serialize(Ar)
61 Операция — Ar << MatrixSamples
62 Операция — Ar << MatrixSampleTimes
63 Операция — Ar << NumMaterials
```

<a id="sym-635345"></a>

## UGeometryCacheTrack::SetMatrixSamples

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 66 · function

```
void UGeometryCacheTrack::SetMatrixSamples(const TArray<FMatrix> & Matrices,const TArray<float> & SampleTimes)
```

AST · строки 66–71

```
69 Вызывает MatrixSamples.Append(Matrices)
70 Вызывает MatrixSampleTimes.Append(SampleTimes)
```

<a id="sym-635346"></a>

## UGeometryCacheTrack::AddMatrixSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 73 · function

```
void UGeometryCacheTrack::AddMatrixSample(const FMatrix & Matrix,const float SampleTime)
```

AST · строки 73–79

```
75 Вызывает MatrixSamples.Add(Matrix)
76 Вызывает MatrixSampleTimes.Add(SampleTime)
78 Записывает в Duration значение FMath::Max(Duration, SampleTime)
```

<a id="sym-635347"></a>

## UGeometryCacheTrack::SetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 81 · function

```
void UGeometryCacheTrack::SetDuration(float NewDuration)
```

Выполняет присваивание Duration из NewDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Duration значение NewDuration
```

<a id="sym-635348"></a>

## UGeometryCacheTrack::GetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 86 · function

```
float UGeometryCacheTrack::GetDuration()
```

AST · строки 86–89

```
88 Возвращает Duration
```

<a id="sym-635349"></a>

## UGeometryCacheTrack::GetMaxSampleTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 91 · function

```
const float UGeometryCacheTrack::GetMaxSampleTime() const
```

AST · строки 91–101

```
94 Если ( MatrixSampleTimes.Num() > 0 )
96   Возвращает MatrixSampleTimes.Last()
100 Возвращает 0.0f
```

<a id="sym-635350"></a>

## UGeometryCacheTrack::FindSampleIndexFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 103 · function

```
const uint32 UGeometryCacheTrack::FindSampleIndexFromTime(const TArray<float> & SampleTimes,const float Time,const bool bLooping)
```

AST · строки 103–144

```
106 Если (SampleTimes.Num() == 0 || SampleTimes.Num() == 1)
108   Возвращает 0
112 Объявляет — float SampleTime = Time;
113 Если (bLooping)
115   Записывает в SampleTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
119 Объявляет — uint32 MinIndex = 0;
120 Объявляет — uint32 MaxIndex = SampleTimes.Num() - 1;
121 Если (SampleTime >= SampleTimes[MaxIndex])
123   Возвращает MaxIndex
125 Иначе
125   Если (SampleTime <= SampleTimes[MinIndex])
127     Возвращает MinIndex
130 Цикл с условием — while (MaxIndex > 0 && MaxIndex >= MinIndex)
132   Объявляет — uint32 Mid = (MinIndex + MaxIndex) / 2;
133   Если (SampleTime > SampleTimes[Mid])
135     Записывает в MinIndex значение Mid + 1
137   Иначе
139     Записывает в MaxIndex значение Mid - 1
143 Возвращает MinIndex
```

<a id="sym-635351"></a>

## UGeometryCacheTrack::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 146 · function

```
void UGeometryCacheTrack::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 146–153

```
148 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
151 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(MatrixSamples.Num() * sizeof(FMatrix))
152 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(MatrixSampleTimes.Num() * sizeof(float))
```

<a id="sym-635352"></a>

## UGeometryCacheTrack::GetSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrack.cpp, строка 155 · function

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrack::GetSampleInfo(float Time,bool bLooping)
```

Границы Ctags · строки 155–158

```
157 Возвращает FGeometryCacheTrackSampleInfo::EmptySampleInfo
```

<a id="sym-635353"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::UDEPRECATED_GeometryCacheTrack_FlipbookAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 9 · function

```
UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::UDEPRECATED_GeometryCacheTrack_FlipbookAnimation(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание NumMeshSamples из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 9–12

```
11 Записывает в NumMeshSamples значение 0
```

<a id="sym-635354"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::~UDEPRECATED_GeometryCacheTrack_FlipbookAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 14 · function

```
UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::~UDEPRECATED_GeometryCacheTrack_FlipbookAnimation()
```

AST · строки 14–19

```
16 Записывает в NumMeshSamples значение 0
17 Вызывает MeshSamples.Empty()
18 Вызывает MeshSampleTimes.Empty()
```

<a id="sym-635355"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 21 · function

```
void UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 21–34

```
23 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
26 Цикл — for (int32 SampleIndex = 0; SampleIndex < MeshSamples.Num(); ++SampleIndex )
28   Вызывает MeshSamples[SampleIndex].GetResourceSizeEx(CumulativeResourceSize)
30 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(MeshSamples))
31 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(MeshSampleTimes.Num() * sizeof(float))
32 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(MeshSampleTimes))
33 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(NumMeshSamples))
```

<a id="sym-635356"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 36 · function

```
const bool UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

AST · строки 36–51

```
39 Объявляет — const int32 MeshSampleIndex = FindSampleIndexFromTime(MeshSampleTimes, Time, bLooping);
42 Если (MeshSampleIndex != InOutMeshSampleIndex)
44   Записывает в OutMeshData значение &MeshSamples[MeshSampleIndex]
45   Записывает в InOutMeshSampleIndex значение MeshSampleIndex
47   Возвращает true
50 Возвращает false
```

<a id="sym-635357"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetMaxSampleTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 53 · function

```
const float UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetMaxSampleTime() const
```

AST · строки 53–64

```
55 Объявляет — const float BaseTime = UGeometryCacheTrack::GetMaxSampleTime();
57 Если (MeshSampleTimes.Num() > 0)
59   Объявляет — const float MeshSampleTime = MeshSampleTimes.Last();
60   Возвращает (BaseTime > MeshSampleTime) ? BaseTime : MeshSampleTime
63 Возвращает BaseTime
```

<a id="sym-635358"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 66 · function

```
void UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime)
```

AST · строки 66–77

```
68 Вызывает MeshSamples.Add(MeshData)
69 Вызывает MeshSampleTimes.Add(SampleTime)
70 Операция — NumMeshSamples++
73 Если (MeshData.BatchesInfo.Num() > (int32)NumMaterials)
75   Записывает в NumMaterials значение MeshData.BatchesInfo.Num()
```

<a id="sym-635359"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackFlipbookAnimation.cpp, строка 79 · function

```
void UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::BeginDestroy()
```

AST · строки 79–85

```
81 Вызывает Super::BeginDestroy()
82 Записывает в NumMeshSamples значение 0
83 Вызывает MeshSamples.Empty()
84 Вызывает MeshSampleTimes.Empty()
```

<a id="sym-635360"></a>

## UGeometryCacheTrackStreamable::TriggerSerializationCrash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 23 · function

```
void UGeometryCacheTrackStreamable::TriggerSerializationCrash()
```

AST · строки 23–63

```
25 Объявляет — const FString PackageName = TEXT("/Game/CrashTest/CrashTest");
26 Объявляет — UPackage *AssetPackage = CreatePackage(*PackageName);
27 Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone;
29 Объявляет — UGeometryCacheTrackStreamable* Track = NewObject<UGeometryCacheTrackStreamable>(AssetPackage, FName(*FString(TEXT("DeleteMe"))), Flags);
32 Объявляет — const int64 ChunkDataSize = 16 * 1024 * 1024ll;
33 Объявляет — const int64 BulkDataSize = 6 * 1024 * 1024 * 1024ll;
34 Объявляет — const int64 AssetSize = 1024 * 1024 * 1024ll;
37 Объявляет — const int32 NumChunks = static_cast<int32>(FMath::DivideAndRoundUp(BulkDataSize, ChunkDataSize));
38 Цикл — for ( int Count=0; Count<NumChunks;Count++)
41   Объявляет — FStreamedGeometryCacheChunk* NewChunk = new(Track->Chunks)FStreamedGeometryCacheChunk();
42   Записывает в NewChunk->DataSize значение ChunkDataSize
43   Записывает в NewChunk->FirstFrame значение 0
44   Записывает в NewChunk->LastFrame значение 0
46   Вызывает NewChunk->BulkData.Lock(LOCK_READ_WRITE)
47   Объявляет — uint8* NewChunkData = (uint8 *)NewChunk->BulkData.Realloc(ChunkDataSize);
49   Записывает в NewChunkData[0] значение 0xFF
50   Записывает в NewChunkData[ChunkDataSize-1] значение 0xFF
51   Вызывает NewChunk->BulkData.Unlock()
55 Объявляет — const int32 NumSamplesToAdd = static_cast<int32>(FMath::DivideAndRoundUp(AssetSize, (int64)sizeof(FGeometryCacheTrackStreamableSampleInfo)));
56 Вызывает Track->Samples.AddUninitialized(NumSamplesToAdd)
58 Объявляет — FString PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
59 Объявляет — FSavePackageArgs SaveArgs;
60 Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
61 Записывает в SaveArgs.Error значение GLog
62 Вызывает UPackage::SavePackage(AssetPackage, Track, *PackageFileName, SaveArgs)
```

<a id="sym-635361"></a>

## UGeometryCacheTrackStreamable::UGeometryCacheTrackStreamable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 76 · function

```
UGeometryCacheTrackStreamable::UGeometryCacheTrackStreamable(const FObjectInitializer & ObjectInitializer)
```

Границы Ctags · строки 76–80

```
78 Записывает в Codec значение nullptr
79 Записывает в Hash значение 0
```

<a id="sym-635362"></a>

## UGeometryCacheTrackStreamable::~UGeometryCacheTrackStreamable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 82 · function

```
UGeometryCacheTrackStreamable::~UGeometryCacheTrackStreamable()
```

AST · строки 82–86

```
84 Вызывает Chunks.Empty()
85 Вызывает Samples.Empty()
```

<a id="sym-635363"></a>

## UGeometryCacheTrackStreamable::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 88 · function

```
void UGeometryCacheTrackStreamable::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 88–100

```
90 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
93 Цикл — for (int32 ChunksIndex = 0; ChunksIndex < Chunks.Num(); ++ChunksIndex)
95   Вызывает Chunks[ChunksIndex].GetResourceSizeEx(CumulativeResourceSize)
97 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(Chunks))
98 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(FGeometryCacheTrackStreamableSampleInfo) * Samples.Num())
99 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(Samples))
```

<a id="sym-635364"></a>

## UGeometryCacheTrackStreamable::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 102 · function

```
void UGeometryCacheTrackStreamable::Serialize(FArchive & Ar)
```

AST · строки 102–121

```
104 Вызывает Super::Serialize(Ar)
106 Объявляет — int32 NumChunks = Chunks.Num();
107 Операция — Ar << NumChunks
109 Если (Ar.IsLoading())
111   Вызывает Chunks.AddDefaulted(NumChunks)
114 Цикл — for (int32 ChunkId = 0; ChunkId < NumChunks; ChunkId++)
116   Вызывает Chunks[ChunkId].Serialize(Ar, this, ChunkId)
119 Операция — Ar << Samples
120 Операция — Ar << VisibilitySamples
```

<a id="sym-635365"></a>

## UGeometryCacheTrackStreamable::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 123 · function

```
const bool UGeometryCacheTrackStreamable::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

AST · строки 123–127

```
125 Вызывает checkf(false, TEXT("This function is removed. Calls should go through the FGeometryCacheTrackStreamableRenderResource class"))
126 Возвращает false
```

<a id="sym-635366"></a>

## UGeometryCacheTrackStreamable::UpdateBoundsData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 129 · function

```
const bool UGeometryCacheTrackStreamable::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

AST · строки 129–153

```
131 Объявляет — int32 SampleIndex;
132 Объявляет — int32 NextSampleIndex;
133 Объявляет — float Interpolation;
134 Вызывает FindSampleIndexesFromTime(Time, bLooping, bIsPlayingBackward, SampleIndex, NextSampleIndex, Interpolation)
135 Объявляет — FGeometryCacheTrackStreamableSampleInfo SampleInfo = GetSampleInfo(SampleIndex);
136 Объявляет — FGeometryCacheTrackStreamableSampleInfo NextSampleInfo = GetSampleInfo(NextSampleIndex);
141 Записывает в OutBounds значение SampleInfo.BoundingBox + NextSampleInfo.BoundingBox
142 Если (InOutBoundsSampleIndex != SampleIndex)
146   Записывает в InOutBoundsSampleIndex значение SampleIndex
147   Возвращает true
149 Иначе
151   Возвращает false
```

<a id="sym-635367"></a>

## UGeometryCacheTrackStreamable::GetMaxSampleTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 155 · function

```
const float UGeometryCacheTrackStreamable::GetMaxSampleTime() const
```

AST · строки 155–160

```
157 Объявляет — float BaseTime = UGeometryCacheTrack::GetMaxSampleTime();
158 Записывает в BaseTime значение FMath::Max(Samples.Last().SampleTime, BaseTime)
159 Возвращает BaseTime
```

<a id="sym-635368"></a>

## UGeometryCacheTrackStreamable::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 163 · function

```
void UGeometryCacheTrackStreamable::BeginCoding(UGeometryCacheCodecBase * InCodec,bool bForceSingleOptimization,bool bCalculateAndStoreMotionVectors,bool bOptimizeIndexBuffers)
```

AST · строки 163–185

```
166 Вызывает ReleaseRenderResources()
167 Вызывает ReleaseResourcesFence.Wait()
169 Записывает в Codec значение InCodec
170 Если (bCalculateAndStoreMotionVectors)
172   Записывает в Preprocessor значение new FExplicitMotionVectorGeometryCachePreprocessor( new FOptimizeGeometryCachePreprocessor( new FCodecGeometryCachePreprocessor(this), bForceSingleOptimization, bOptimizeIndexBuffers ) )
178 Иначе
180   Записывает в Preprocessor значение new FOptimizeGeometryCachePreprocessor(new FCodecGeometryCachePreprocessor(this), bForceSingleOptimization, bOptimizeIndexBuffers)
182 Вызывает Codec->BeginCoding(Chunks)
184 Вызывает VisibilitySamples.Empty()
```

<a id="sym-635369"></a>

## UGeometryCacheTrackStreamable::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 187 · function

```
bool UGeometryCacheTrackStreamable::EndCoding()
```

AST · строки 187–263

```
191 Операция — delete Preprocessor
193 Вызывает check(Codec != 0)
194 Вызывает Codec->EndCoding()
195 Вызывает InitializeRenderResources()
197 Если (Samples.Num() > 0)
199   Записывает в StartSampleTime значение FMath::Min(Samples[0].SampleTime, 0.0f)
202 Если (ImportVisibilitySamples.Num())
204   Объявляет — float RangeStart = StartSampleTime;
205   Объявляет — bool bVisible = false;
206   Цикл — for (int32 SampleIndex = 0; SampleIndex < ImportVisibilitySamples.Num(); ++SampleIndex)
208     Объявляет — const TPair<float, bool>& VisibilitySample = ImportVisibilitySamples[SampleIndex];
210     Если (SampleIndex == 0)
212       Записывает в bVisible значение VisibilitySample.Value
214       Записывает в RangeStart значение bVisible ? StartSampleTime : VisibilitySample.Key
216     Иначе
216       Если (bVisible != VisibilitySample.Value)
218         Объявляет — TRange<float> VisibilityRange(RangeStart, ImportVisibilitySamples[SampleIndex].Key);
219         Объявляет — FVisibilitySample Sample(bVisible);
220         Записывает в Sample.Range значение VisibilityRange
221         Вызывает VisibilitySamples.Add(Sample)
223         Записывает в bVisible значение ImportVisibilitySamples[SampleIndex].Value
224         Записывает в RangeStart значение VisibilityRange.GetUpperBoundValue()
226       Иначе
226         Если (SampleIndex == ImportVisibilitySamples.Num() - 1)
228           Объявляет — TRange<float> VisibilityRange(RangeStart, ImportVisibilitySamples[SampleIndex].Key);
229           Объявляет — FVisibilitySample Sample(ImportVisibilitySamples[SampleIndex].Value);
230           Записывает в Sample.Range значение VisibilityRange
231           Вызывает VisibilitySamples.Add(Sample)
233           Записывает в bVisible значение ImportVisibilitySamples[SampleIndex].Value
234           Записывает в RangeStart значение VisibilityRange.GetUpperBoundValue()
239   Если (Samples.Num() > 0 && RangeStart < Samples.Last().SampleTime)
241     Объявляет — TRange<float> VisibilityRange(RangeStart, Samples.Last().SampleTime);
242     Объявляет — FVisibilitySample Sample(bVisible);
243     Записывает в Sample.Range значение VisibilityRange
244     Вызывает VisibilitySamples.Add(Sample)
247 Иначе
249   Объявляет — TRange<float> VisibilityRange(StartSampleTime, Samples.Num() > 0 ? Samples.Last().SampleTime : 0.0f);
250   Объявляет — FVisibilitySample Sample(true);
251   Записывает в Sample.Range значение VisibilityRange
253   Вызывает VisibilitySamples.Add(Sample)
257 Если (Samples.Num() > 1)
259   Записывает в Duration значение Samples.Last().SampleTime - Samples[0].SampleTime
262 Возвращает Samples.Num() > 0
```

<a id="sym-635370"></a>

## UGeometryCacheTrackStreamable::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 265 · function

```
void UGeometryCacheTrackStreamable::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

AST · строки 265–289

```
267 Вызывает check(Codec != 0)
269 Объявляет — uint64 TmpHash = MeshData.GetHash();
270 Если (TmpHash)
272   Записывает в Hash значение CityHash64WithSeed((char*) &TmpHash, sizeof(uint64), Hash)
276 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddMeshSample)
279 Вызывает Preprocessor->AddMeshSample(MeshData, SampleTime, bSameTopologyAsPrevious)
282 Записывает в Duration значение FMath::Max(Duration, SampleTime)
285 Если (MeshData.BatchesInfo.Num() > (int32)NumMaterials)
287   Записывает в NumMaterials значение MeshData.BatchesInfo.Num()
```

<a id="sym-635371"></a>

## UGeometryCacheTrackStreamable::AddVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 291 · function

```
void UGeometryCacheTrackStreamable::AddVisibilitySample(const bool bVisible,const float SampleTime)
```

AST · строки 291–294

```
293 Вызывает ImportVisibilitySamples.Add(TPair<float, bool>(SampleTime, bVisible))
```

<a id="sym-635372"></a>

## UGeometryCacheTrackStreamable::SetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 298 · function

```
void UGeometryCacheTrackStreamable::SetDuration(float NewDuration)
```

AST · строки 298–305

```
301 Вызывает ReleaseRenderResources()
302 Вызывает ReleaseResourcesFence.Wait()
303 Записывает в Duration значение NewDuration
304 Вызывает InitializeRenderResources()
```

<a id="sym-635373"></a>

## UGeometryCacheTrackStreamable::ReleaseRenderResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 307 · function

```
void UGeometryCacheTrackStreamable::ReleaseRenderResources()
```

AST · строки 307–311

```
309 Вызывает BeginReleaseResource(&RenderResource)
310 Вызывает ReleaseResourcesFence.BeginFence()
```

<a id="sym-635374"></a>

## UGeometryCacheTrackStreamable::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 313 · function

```
void UGeometryCacheTrackStreamable::BeginDestroy()
```

AST · строки 313–320

```
315 Вызывает Super::BeginDestroy()
316 Вызывает ReleaseRenderResources()
317 Записывает в Codec значение nullptr
318 Вызывает Chunks.Empty()
319 Вызывает Samples.Empty()
```

<a id="sym-635375"></a>

## UGeometryCacheTrackStreamable::IsReadyForFinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 322 · function

```
bool UGeometryCacheTrackStreamable::IsReadyForFinishDestroy()
```

AST · строки 322–332

```
324 Если (Super::IsReadyForFinishDestroy())
326   Возвращает ReleaseResourcesFence.IsFenceComplete()
328 Иначе
330   Возвращает false
```

<a id="sym-635376"></a>

## UGeometryCacheTrackStreamable::FinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 334 · function

```
void UGeometryCacheTrackStreamable::FinishDestroy()
```

AST · строки 334–339

```
336 Вызывает IGeometryCacheStreamingManager::Get().RemoveGeometryCache(this)
337 Вызывает check(!RenderResource.IsInitialized())
338 Вызывает Super::FinishDestroy()
```

<a id="sym-635377"></a>

## UGeometryCacheTrackStreamable::PostLoad

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 341 · function

```
void UGeometryCacheTrackStreamable::PostLoad()
```

AST · строки 341–346

```
343 Вызывает Super::PostLoad()
344 Вызывает IGeometryCacheStreamingManager::Get().AddGeometryCache(this)
345 Вызывает InitializeRenderResources()
```

<a id="sym-635378"></a>

## UGeometryCacheTrackStreamable::PostInitProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 348 · function

```
void UGeometryCacheTrackStreamable::PostInitProperties()
```

AST · строки 348–352

```
350 Вызывает Super::PostInitProperties()
351 Вызывает IGeometryCacheStreamingManager::Get().AddGeometryCache(this)
```

<a id="sym-635379"></a>

## UGeometryCacheTrackStreamable::GetChunksForTimeRange

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 354 · function

```
void UGeometryCacheTrackStreamable::GetChunksForTimeRange(float StartTime,float EndTime,bool bLooping,TArray<int32> & OutChunkIndexes)
```

AST · строки 354–424

```
361 Если (Chunks.Num() == 0)
363   Завершает вызов без значения
366 Вызывает ensureMsgf(StartTime <= EndTime, TEXT("Start time %f is greater than end time %f. Animation duration is %f"), StartTime, EndTime, Duration)
369 Если (!bLooping && EndTime < StartTime)
371   Записывает в EndTime значение StartTime
375 Если (Samples.Num() && EndTime < Samples[0].SampleTime)
377   Записывает в EndTime значение Samples[0].SampleTime
380 Если (bLooping)
382   Объявляет — float IntervalDuration = EndTime - StartTime;
384   Если (IntervalDuration < 0.0f)
386     Записывает в IntervalDuration значение (Duration - StartTime) + EndTime
390   Если (IntervalDuration >= Duration)
392     Цикл — for (int32 ChunkID = 0; ChunkID < Chunks.Num(); ChunkID++)
394       Вызывает OutChunkIndexes.Add(ChunkID)
396     Завершает вызов без значения
400   Записывает в StartTime значение GeometyCacheHelpers::WrapAnimationTime(StartTime, Duration)
401   Записывает в EndTime значение GeometyCacheHelpers::WrapAnimationTime(EndTime, Duration)
405   Если (EndTime < StartTime)
407     Вызывает GetChunksForTimeRange(StartTime, Duration, false, OutChunkIndexes)
408     Вызывает GetChunksForTimeRange(0.0f, EndTime, false, OutChunkIndexes)
409     Завершает вызов без значения
414 Объявляет — uint32 FirstFrame = FindSampleIndexFromTime(StartTime, false);
415 Объявляет — uint32 LastFrame = FindSampleIndexFromTime(EndTime, false);
417 Цикл — for (int32 ChunkID = 0; ChunkID <Chunks.Num(); ChunkID++)
419   Если (Chunks[ChunkID].FirstFrame <= static_cast<float>(LastFrame) && Chunks[ChunkID].LastFrame >= static_cast<float>(FirstFrame))
421     Вызывает OutChunkIndexes.Add(ChunkID)
```

<a id="sym-635380"></a>

## UGeometryCacheTrackStreamable::FindSampleIndexesFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 426 · function

```
void UGeometryCacheTrackStreamable::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InterpolationFactor)
```

AST · строки 426–478

```
429 Если (Samples.Num() == 0 || Samples.Num() == 1)
431   Записывает в OutFrameIndex значение 0
432   Записывает в OutNextFrameIndex значение 0
433   Записывает в InterpolationFactor значение 0.0f
434   Завершает вызов без значения
437 Записывает в OutFrameIndex значение FindSampleIndexFromTime(Time, bLooping)
439 Если (bLooping)
441   Записывает в OutNextFrameIndex значение (OutFrameIndex + 1) % Samples.Num()
443 Иначе
445   Записывает в OutNextFrameIndex значение FMath::Min(OutFrameIndex + 1, Samples.Num() - 1)
448 Объявляет — float FrameDuration = Samples[OutNextFrameIndex].SampleTime - Samples[OutFrameIndex].SampleTime;
449 Если ( FMath::IsNearlyZero(FrameDuration))
451   Записывает в InterpolationFactor значение 0.0f
453 Иначе
455   Объявляет — float CorrTime;
457   Если (bLooping)
459     Записывает в CorrTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
461   Иначе
463     Записывает в CorrTime значение FMath::Clamp(Time, 0.0f, Samples.Last().SampleTime)
466   Объявляет — float Delta = CorrTime - Samples[OutFrameIndex].SampleTime;
467   Записывает в InterpolationFactor значение Delta / FrameDuration
471 Если (bIsPlayingBackwards)
473   Объявляет — int32 Tmp = OutFrameIndex;
474   Записывает в OutFrameIndex значение OutNextFrameIndex
475   Записывает в OutNextFrameIndex значение Tmp
476   Записывает в InterpolationFactor значение 1.0f - InterpolationFactor
```

<a id="sym-635381"></a>

## UGeometryCacheTrackStreamable::FindSampleIndexFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 480 · function

```
const uint32 UGeometryCacheTrackStreamable::FindSampleIndexFromTime(const float Time,const bool bLooping) const
```

AST · строки 480–527

```
483 Если (Samples.Num() == 0 || Samples.Num() == 1)
485   Возвращает 0
489 Объявляет — float SampleTime = Time;
490 Если (bLooping)
492   Записывает в SampleTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
495 Обновляет SampleTime операцией += с StartSampleTime
498 Объявляет — int32 MinIndex = 0;
499 Объявляет — int32 MaxIndex = Samples.Num() - 1;
500 Если (SampleTime >= Samples[MaxIndex].SampleTime)
502   Возвращает MaxIndex
504 Иначе
504   Если (SampleTime <= Samples[MinIndex].SampleTime)
506     Возвращает MinIndex
509 Цикл с условием — while (MaxIndex > 0 && MaxIndex > MinIndex)
511   Объявляет — int32 Mid = (MinIndex + MaxIndex + 1) / 2;
512   Если (SampleTime < Samples[Mid].SampleTime)
514     Записывает в MaxIndex значение Mid - 1
516   Иначе
518     Записывает в MinIndex значение Mid
523 Вызывает check(Samples[MinIndex].SampleTime <= SampleTime)
524 Вызывает check(Samples[FMath::Min(MinIndex+1, Samples.Num()-1)].SampleTime >= SampleTime)
526 Возвращает MinIndex
```

<a id="sym-635382"></a>

## UGeometryCacheTrackStreamable::GetSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 529 · function

```
const FGeometryCacheTrackStreamableSampleInfo & UGeometryCacheTrackStreamable::GetSampleInfo(int32 SampleID) const
```

Границы Ctags · строки 529–533

```
531 Вызывает checkf(Samples.IsValidIndex(SampleID), TEXT("Invalid sample (frame) index."))
532 Возвращает Samples[SampleID]
```

<a id="sym-635383"></a>

## UGeometryCacheTrackStreamable::GetSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 535 · function

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackStreamable::GetSampleInfo(float Time,bool bLooping)
```

Границы Ctags · строки 535–538

```
537 Возвращает GetSampleInfo(FindSampleIndexFromTime(Time, bLooping))
```

<a id="sym-635384"></a>

## UGeometryCacheTrackStreamable::GetVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 540 · function

```
const FVisibilitySample & UGeometryCacheTrackStreamable::GetVisibilitySample(float Time,const bool bLooping) const
```

Границы Ctags · строки 540–557

```
542 Объявляет — float SampleTime = Time;
543 Если (bLooping)
545   Записывает в SampleTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
548 Перебор — for (const FVisibilitySample& Sample : VisibilitySamples)
550   Если (Sample.Range.Contains(SampleTime))
552     Возвращает Sample
555 Вызывает ensure(VisibilitySamples.Num())
556 Возвращает VisibilitySamples.Last()
```

<a id="sym-635385"></a>

## UGeometryCacheTrackStreamable::GetMeshDataAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 559 · function

```
bool UGeometryCacheTrackStreamable::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 559–568

```
561 Если (!Codec)
563   Возвращает false
566 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, false);
567 Возвращает GetMeshDataAtSampleIndex(SampleIndex, OutMeshData)
```

<a id="sym-635386"></a>

## UGeometryCacheTrackStreamable::GetMeshDataAtSampleIndex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 570 · function

```
bool UGeometryCacheTrackStreamable::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 570–590

```
572 Если (!Codec || !Samples.IsValidIndex(SampleIndex))
574   Возвращает false
578 Объявляет — FStreamingGeometryCacheData Data(this);
579 Вызывает Data.AddNeededChunk(SampleIndex)
580 Вызывает Data.UpdateStreamingStatus()
581 Вызывает Data.BlockTillAllRequestsFinished()
583 Объявляет — uint32 BufferSize = 0;
584 Объявляет — const uint8 *Buffer = Data.MapChunk(SampleIndex, &BufferSize);
585 Объявляет — bool bResult = Codec->DecodeBuffer(Buffer, BufferSize, OutMeshData);
587 Вызывает Data.UnmapChunk(SampleIndex)
589 Возвращает bResult
```

<a id="sym-635387"></a>

## UGeometryCacheTrackStreamable::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 592 · function

```
uint64 UGeometryCacheTrackStreamable::GetHash() const
```

AST · строки 592–595

```
594 Возвращает Hash
```

<a id="sym-635388"></a>

## UGeometryCacheTrackStreamable::InitializeRenderResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 601 · function

```
void UGeometryCacheTrackStreamable::InitializeRenderResources()
```

AST · строки 601–608

```
603 Вызывает check(IsInGameThread())
604 Вызывает check(!RenderResource.IsInitialized())
605 Вызывает check(Codec != nullptr)
606 Вызывает RenderResource.InitGame(this)
607 Вызывает BeginInitResource(&RenderResource)
```

<a id="sym-635389"></a>

## FGeometryCacheTrackStreamableRenderResource::FGeometryCacheTrackStreamableRenderResource

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 610 · function

```
FGeometryCacheTrackStreamableRenderResource::FGeometryCacheTrackStreamableRenderResource()
```

AST · строки 610–614

```
612 Записывает в Codec значение nullptr
613 Записывает в Track значение nullptr
```

<a id="sym-635390"></a>

## FGeometryCacheTrackStreamableRenderResource::InitGame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 616 · function

```
void FGeometryCacheTrackStreamableRenderResource::InitGame(UGeometryCacheTrackStreamable * SetTrack)
```

AST · строки 616–622

```
618 Вызывает check(IsInGameThread())
619 Вызывает check(!IsInitialized())
620 Записывает в Codec значение SetTrack->Codec->CreateRenderState()
621 Записывает в Track значение SetTrack
```

<a id="sym-635391"></a>

## FGeometryCacheTrackStreamableRenderResource::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 624 · function

```
void FGeometryCacheTrackStreamableRenderResource::InitRHI(FRHICommandListBase & RHICmdList)
```

Передаёт управление Codec->InitRHI с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает Codec->InitRHI(RHICmdList)
```

<a id="sym-635392"></a>

## FGeometryCacheTrackStreamableRenderResource::ReleaseRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 629 · function

```
void FGeometryCacheTrackStreamableRenderResource::ReleaseRHI()
```

AST · строки 629–633

```
631 Операция — delete Codec
632 Записывает в Track значение nullptr
```

<a id="sym-635393"></a>

## FGeometryCacheTrackStreamableRenderResource::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 635 · function

```
bool FGeometryCacheTrackStreamableRenderResource::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 635–652

```
637 Объявляет — int32 InMeshIndex = InOutMeshSampleIndex;
638 Объявляет — int32 SampleIndexToDecode = Track->FindSampleIndexFromTime(Time, bLooping);
639 Если (SampleIndexToDecode == InOutMeshSampleIndex)
641   Возвращает false
644 Если (Codec)
646   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateMeshData)
647   Объявляет — FGeometryCacheCodecDecodeArguments Args(*this, Track->Chunks, SampleIndexToDecode, OutMeshData);
648   Вызывает Codec->DecodeSingleFrame(Args)
649   Записывает в InOutMeshSampleIndex значение SampleIndexToDecode
651 Возвращает InMeshIndex != InOutMeshSampleIndex
```

<a id="sym-635394"></a>

## FGeometryCacheTrackStreamableRenderResource::DecodeMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 654 · function

```
bool FGeometryCacheTrackStreamableRenderResource::DecodeMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 654–663

```
656 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateMeshData)
657 Если (!Codec)
659   Возвращает false
661 Объявляет — FGeometryCacheCodecDecodeArguments Args(*this, Track->Chunks, SampleIndex, OutMeshData);
662 Возвращает Codec->DecodeSingleFrame(Args)
```

<a id="sym-635395"></a>

## FGeometryCacheTrackStreamableRenderResource::IsTopologyCompatible

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 665 · function

```
bool FGeometryCacheTrackStreamableRenderResource::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

Возвращает результат Codec->IsTopologyCompatible с аргументами SampleIndexA, SampleIndexB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает Codec->IsTopologyCompatible(SampleIndexA, SampleIndexB)
```

<a id="sym-635396"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 670 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCacheTrackStreamableSampleInfo & Info)
```

Границы Ctags · строки 670–677

```
672 Операция — Ar << Info.SampleTime
673 Операция — Ar << Info.BoundingBox
674 Операция — Ar << Info.NumVertices
675 Операция — Ar << Info.NumIndices
676 Возвращает Ar
```

<a id="sym-635397"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackStreamable.cpp, строка 679 · function

```
FArchive & operator <<(FArchive & Ar,FVisibilitySample & Sample)
```

Границы Ctags · строки 679–685

```
681 Операция — Ar << Sample.Range
682 Операция — Ar << Sample.bVisibilityState
684 Возвращает Ar
```

<a id="sym-635398"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::UDEPRECATED_GeometryCacheTrack_TransformAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformAnimation.cpp, строка 8 · function

```
UDEPRECATED_GeometryCacheTrack_TransformAnimation::UDEPRECATED_GeometryCacheTrack_TransformAnimation(const FObjectInitializer & ObjectInitializer)
```

Границы Ctags · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-635399"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformAnimation.cpp, строка 12 · function

```
void UDEPRECATED_GeometryCacheTrack_TransformAnimation::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 12–17

```
14 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
16 Вызывает MeshData.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-635400"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformAnimation.cpp, строка 19 · function

```
const bool UDEPRECATED_GeometryCacheTrack_TransformAnimation::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

AST · строки 19–30

```
22 Если (InOutMeshSampleIndex == -1)
24   Записывает в OutMeshData значение &MeshData
25   Записывает в InOutMeshSampleIndex значение 0
26   Возвращает true
29 Возвращает false
```

<a id="sym-635401"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::SetMesh

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformAnimation.cpp, строка 32 · function

```
void UDEPRECATED_GeometryCacheTrack_TransformAnimation::SetMesh(const FGeometryCacheMeshData & NewMeshData)
```

AST · строки 32–36

```
34 Записывает в MeshData значение NewMeshData
35 Записывает в NumMaterials значение NewMeshData.BatchesInfo.Num()
```

<a id="sym-635402"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformGroupAnimation.cpp, строка 8 · function

```
UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation(const FObjectInitializer & ObjectInitializer)
```

Границы Ctags · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-635403"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformGroupAnimation.cpp, строка 12 · function

```
void UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 12–17

```
14 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
16 Вызывает MeshData.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-635404"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformGroupAnimation.cpp, строка 19 · function

```
const bool UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

AST · строки 19–30

```
22 Если (InOutMeshSampleIndex == -1)
24   Записывает в OutMeshData значение &MeshData
25   Записывает в InOutMeshSampleIndex значение 0
26   Возвращает true
29 Возвращает false
```

<a id="sym-635405"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::SetMesh

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/GeometryCacheTrackTransformGroupAnimation.cpp, строка 32 · function

```
void UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::SetMesh(const FGeometryCacheMeshData & NewMeshData)
```

AST · строки 32–36

```
34 Записывает в MeshData значение NewMeshData
35 Записывает в NumMaterials значение NewMeshData.BatchesInfo.Num()
```

<a id="sym-635406"></a>

## FHuffmanBitStreamWriter::FHuffmanBitStreamWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 20 · function

```
FHuffmanBitStreamWriter::FHuffmanBitStreamWriter()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Clear()
```

<a id="sym-635407"></a>

## FHuffmanBitStreamWriter::Clear

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 28 · function

```
void FHuffmanBitStreamWriter::Clear()
```

AST · строки 28–35

```
30 Вызывает Bytes.Empty()
31 Записывает в bFlushed значение false
32 Записывает в BitBuffer значение 0
33 Записывает в BitBufferBits значение 0
34 Записывает в NumBits значение 0
```

<a id="sym-635408"></a>

## FHuffmanBitStreamWriter::Write

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 40 · function

```
void FHuffmanBitStreamWriter::Write(uint32 Bits,uint32 InNumBits)
```

AST · строки 40–55

```
42 Вызывает checkf(bFlushed == false, TEXT("You cannot write to a stream that has already been closed"))
43 Вызывает check(Bits < (1u << InNumBits))
45 Обновляет BitBuffer операцией |= с (uint64)Bits << BitBufferBits
46 Обновляет BitBufferBits операцией += с InNumBits
47 Обновляет NumBits операцией += с InNumBits
49 Цикл с условием — while(BitBufferBits >= 8)
51   Вызывает Bytes.Add((uint8)BitBuffer)
52   Обновляет BitBuffer операцией >>= с 8
53   Обновляет BitBufferBits операцией -= с 8
```

<a id="sym-635409"></a>

## FHuffmanBitStreamWriter::Align

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 60 · function

```
void FHuffmanBitStreamWriter::Align()
```

AST · строки 60–68

```
63 Если (BitBufferBits)
65   Вызывает Write(0, 8 - BitBufferBits)
67 Вызывает check(BitBufferBits == 0)
```

<a id="sym-635410"></a>

## FHuffmanBitStreamWriter::Close

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 75 · function

```
void FHuffmanBitStreamWriter::Close()
```

AST · строки 75–80

```
77 Вызывает Align()
79 Записывает в bFlushed значение true
```

<a id="sym-635411"></a>

## FHuffmanBitStreamWriter::GetBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 87 · function

```
const TArray<uint8> & FHuffmanBitStreamWriter::GetBytes()
```

Границы Ctags · строки 87–91

```
89 Вызывает checkf(bFlushed == true, TEXT("You can only get bytes on an stream that has been closed"))
90 Возвращает Bytes
```

<a id="sym-635412"></a>

## FHuffmanBitStreamWriter::GetNumBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 96 · function

```
uint32 FHuffmanBitStreamWriter::GetNumBytes() const
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Bytes.Num()
```

<a id="sym-635413"></a>

## FHuffmanBitStreamWriter::GetNumBits

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 104 · function

```
uint32 FHuffmanBitStreamWriter::GetNumBits() const
```

AST · строки 104–107

```
106 Возвращает NumBits
```

<a id="sym-635414"></a>

## FBitstreamWriterByteCounter::FBitstreamWriterByteCounter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 123 · function

```
FBitstreamWriterByteCounter::FBitstreamWriterByteCounter(const FHuffmanBitStreamWriter * SetWriter)
```

AST · строки 123–127

```
123 Инициализирует — : StartNumBits(0), StartNumBytes(0), Writer(SetWriter)
125 Записывает в StartNumBits значение Writer->GetNumBits()
126 Записывает в StartNumBytes значение Writer->GetNumBytes()
```

<a id="sym-635415"></a>

## FBitstreamWriterByteCounter::Read

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 132 · function

```
uint32 FBitstreamWriterByteCounter::Read()
```

AST · строки 132–136

```
134 Объявляет — const bool bHasExtraBits = Writer->GetNumBits() != StartNumBits;
135 Возвращает Writer->GetNumBytes() - StartNumBytes + (bHasExtraBits ? 1 : 0)
```

<a id="sym-635416"></a>

## FHuffmanBitStreamReader::FHuffmanBitStreamReader

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 151 · function

```
FHuffmanBitStreamReader::FHuffmanBitStreamReader(const uint8 * InBytes,uint32 InNumBytes)
```

AST · строки 151–156

```
153 Записывает в Bytes значение InBytes
154 Записывает в NumBytes значение InNumBytes
155 Вызывает Reset()
```

<a id="sym-635417"></a>

## FHuffmanBitStreamReader::Reset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 161 · function

```
void FHuffmanBitStreamReader::Reset()
```

AST · строки 161–166

```
163 Записывает в BitBuffer значение 0
164 Записывает в BitBufferBits значение 0
165 Записывает в BytePos значение 0
```

<a id="sym-635418"></a>

## FHuffmanBitStreamReader::Refill

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 172 · function

```
void FHuffmanBitStreamReader::Refill()
```

AST · строки 172–191

```
174 Объявляет — const uint8* BytesData = Bytes;
175 Ветка препроцессора — #if HUFFMAN_USE_UNALIGNED_READ
177   Вызывает checkSlow(BytePos + 7 < NumBytes)
178   Обновляет BitBuffer операцией |= с *(const uint64*)(BytesData + BytePos) << BitBufferBits
179   Обновляет BytePos операцией += с (63 - BitBufferBits) >> 3
180   Обновляет BitBufferBits операцией |= с 56
181   Ветка препроцессора — #else
183     Цикл с условием — while (BitBufferBits <= 56)
185       Вызывает checkSlow(BytePos < NumBytes)
186       Объявляет — uint8 Byte = BytesData[BytePos++];
187       Обновляет BitBuffer операцией |= с uint64(Byte) << BitBufferBits
188       Обновляет BitBufferBits операцией += с 8
```

<a id="sym-635419"></a>

## FHuffmanBitStreamReader::Read

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 196 · function

```
uint32 FHuffmanBitStreamReader::Read()
```

Возвращает результат Read с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Read(1)
```

<a id="sym-635420"></a>

## FHuffmanBitStreamReader::Read

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 204 · function

```
uint32 FHuffmanBitStreamReader::Read(uint32 NumBits)
```

AST · строки 204–211

```
206 Вызывает Refill()
207 Объявляет — uint32 Value = BitBuffer & ((1ull << NumBits) - 1ull);
208 Обновляет BitBuffer операцией >>= с NumBits
209 Обновляет BitBufferBits операцией -= с NumBits
210 Возвращает Value
```

<a id="sym-635421"></a>

## FHuffmanBitStreamReader::ReadNoRefill

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 216 · function

```
uint32 FHuffmanBitStreamReader::ReadNoRefill(uint32 NumBits)
```

AST · строки 216–222

```
218 Объявляет — uint32 Value = BitBuffer & ((1ull << NumBits) - 1ull);
219 Обновляет BitBuffer операцией >>= с NumBits
220 Обновляет BitBufferBits операцией -= с NumBits
221 Возвращает Value
```

<a id="sym-635422"></a>

## FHuffmanBitStreamReader::SkipNoRefill

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 227 · function

```
void FHuffmanBitStreamReader::SkipNoRefill(uint32 NumBits)
```

AST · строки 227–231

```
229 Обновляет BitBuffer операцией >>= с NumBits
230 Обновляет BitBufferBits операцией -= с NumBits
```

<a id="sym-635423"></a>

## FHuffmanBitStreamReader::Peek

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 236 · function

```
int32 FHuffmanBitStreamReader::Peek(uint32 NumBits)
```

AST · строки 236–240

```
238 Вызывает Refill()
239 Возвращает BitBuffer & ((1ull << NumBits) - 1ull)
```

<a id="sym-635424"></a>

## FHuffmanBitStreamReader::PeekNoRefill

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 245 · function

```
int32 FHuffmanBitStreamReader::PeekNoRefill(uint32 NumBits)
```

AST · строки 245–248

```
247 Возвращает BitBuffer & ((1ull << NumBits) - 1ull)
```

<a id="sym-635425"></a>

## FHuffmanBitStreamReader::GetNumBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanBitStream.h, строка 253 · function

```
int32 FHuffmanBitStreamReader::GetNumBytes()
```

AST · строки 253–256

```
255 Возвращает static_cast<int32>(NumBytes)
```

<a id="sym-635426"></a>

## ReverseBits

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 18 · function

```
uint32 ReverseBits(uint32 Value,uint32 NumBits)
```

AST · строки 18–26

```
20 Записывает в Value значение ((Value & 0x55555555u) << 1u) | ((Value & 0xAAAAAAAAu) >> 1u)
21 Записывает в Value значение ((Value & 0x33333333u) << 2u) | ((Value & 0xCCCCCCCCu) >> 2u)
22 Записывает в Value значение ((Value & 0x0F0F0F0Fu) << 4u) | ((Value & 0xF0F0F0F0u) >> 4u)
23 Записывает в Value значение ((Value & 0x00FF00FFu) << 8u) | ((Value & 0xFF00FF00u) >> 8u)
24 Записывает в Value значение (Value << 16u) | (Value >> 16u)
25 Возвращает Value >> (32u - NumBits)
```

<a id="sym-635427"></a>

## GenerateLengthLimitedHuffmanLengths

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 32 · function

```
void GenerateLengthLimitedHuffmanLengths(uint8 * OutLengths,uint32 * Frequencies,int32 NumSymbols,int32 MaxCodeLength)
```

AST · строки 32–144

```
34 Вызывает check(NumSymbols <= (1 << MaxCodeLength))
35 Вызывает check(NumSymbols <= HUFFMAN_MAX_CODES)
36 Вызывает check(MaxCodeLength <= HUFFMAN_MAX_CODE_LENGTH)
38 Вызывает FMemory::Memzero(OutLengths, NumSymbols)
40 Операция — struct SortEntry { uint32 Freq; int32 Symbol; }
47 Объявляет — TArray<SortEntry> SortedSymbols;
48 Вызывает SortedSymbols.Reserve(NumSymbols)
50 Объявляет — int32 NonZeroIndex = 0;
51 Цикл — for (int32 Symbol = 0; Symbol < NumSymbols; Symbol++)
53   Объявляет — uint32 Freq = Frequencies[Symbol];
54   Если (Freq > 0)
56     Записывает в NonZeroIndex значение Symbol
57     Вызывает SortedSymbols.Emplace(SortEntry{ Freq, Symbol })
62 Вызывает SortedSymbols.Sort([](const SortEntry& A, const SortEntry& B) { return A.Freq < B.Freq; })
65 Объявляет — int32 NumUsedSymbols = SortedSymbols.Num();
66 Если (NumUsedSymbols == 1)
68   Записывает в OutLengths[NonZeroIndex] значение 1
69   Завершает вызов без значения
72 Операция — struct Node { int32 Symbol; uint32 Freq; Node* Children[2]; // Traverse tree and every time a leaf node is visited the associated symbol code length is incremented by 1. static void GenerateLengthLimitedHuffmanLengthsInner(Node* Node, uint8* OutCodeLengths) { if (Node->Symbol == INT32_MIN) { GenerateLengthLimitedHuffmanLengthsInner(Node->Children[0], OutCodeLengths); GenerateLengthLimitedHuffmanLengthsInner(Node->Children[1], OutCodeLengths); } else { OutCodeLengths[Node->Symbol]++; } } }
94 Объявляет — TArray<Node> Nodes;
95 Вызывает Nodes.InsertZeroed(0, NumUsedSymbols * MaxCodeLength * 2)
97 Объявляет — int32 CurrentNodeIndex = 0;
98 Объявляет — int32 PrevNodeStartIndex = 0;
99 Объявляет — int32 NumPrevNodes = 0;
100 Цикл — for (int32 CodeLength = 1; CodeLength <= MaxCodeLength; CodeLength++)
102   Объявляет — int32 NumCurrentNodes = NumUsedSymbols;
103   Объявляет — int32 PrevNodeIndex = PrevNodeStartIndex;
104   Записывает в PrevNodeStartIndex значение CurrentNodeIndex
106   Объявляет — int32 NumWrittenNodes = 0;
107   Цикл с условием — while (NumPrevNodes >= 2 || NumCurrentNodes > 0)
110     Если (NumCurrentNodes > 0 && (NumPrevNodes < 2 || SortedSymbols[NumUsedSymbols - NumCurrentNodes].Freq <= Nodes[PrevNodeIndex + 0].Freq + Nodes[PrevNodeIndex + 1].Freq))
113       Объявляет — const SortEntry& Entry = SortedSymbols[NumUsedSymbols - NumCurrentNodes];
114       Объявляет — Node& Node = Nodes[CurrentNodeIndex++];
115       Записывает в Node.Freq значение Entry.Freq
116       Записывает в Node.Symbol значение Entry.Symbol
117       Записывает в Node.Children[0] значение nullptr
118       Записывает в Node.Children[1] значение nullptr
119       Операция — NumCurrentNodes--
121     Иначе
124       Объявляет — Node& Node = Nodes[CurrentNodeIndex++];
125       Записывает в Node.Freq значение Nodes[PrevNodeIndex + 0].Freq + Nodes[PrevNodeIndex + 1].Freq
126       Записывает в Node.Symbol значение INT32_MIN
127       Записывает в Node.Children[0] значение &Nodes[PrevNodeIndex + 0]
128       Записывает в Node.Children[1] значение &Nodes[PrevNodeIndex + 1]
129       Обновляет NumPrevNodes операцией -= с 2
130       Обновляет PrevNodeIndex операцией += с 2
132     Операция — NumWrittenNodes++
134   Записывает в NumPrevNodes значение NumWrittenNodes
138 Вызывает check(CurrentNodeIndex <= NumUsedSymbols * MaxCodeLength * 2)
139 Объявляет — int32 NumActive = 2 * NumUsedSymbols - 2;
140 Цикл — for (int32 i = 0; i < NumActive; i++)
142   Вызывает Node::GenerateLengthLimitedHuffmanLengthsInner(&Nodes[PrevNodeStartIndex + i], OutLengths)
```

<a id="sym-635428"></a>

## GenerateLengthLimitedHuffmanLengths::__anonfdc828cf0102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 62 · function

```
GenerateLengthLimitedHuffmanLengths::__anonfdc828cf0102(const SortEntry& A, const SortEntry& B)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает A.Freq < B.Freq
```

<a id="sym-635429"></a>

## GenerateLengthLimitedHuffmanLengths::Node::GenerateLengthLimitedHuffmanLengthsInner

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 79 · function

```
void GenerateLengthLimitedHuffmanLengths::Node::GenerateLengthLimitedHuffmanLengthsInner(Node * Node,uint8 * OutCodeLengths)
```

AST · строки 79–90

```
81 Если (Node->Symbol == INT32_MIN)
83   Вызывает GenerateLengthLimitedHuffmanLengthsInner(Node->Children[0], OutCodeLengths)
84   Вызывает GenerateLengthLimitedHuffmanLengthsInner(Node->Children[1], OutCodeLengths)
86 Иначе
88   Операция — OutCodeLengths[Node->Symbol]++
```

<a id="sym-635430"></a>

## GenerateHuffmanCodes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 151 · function

```
void GenerateHuffmanCodes(uint16 * OutCodes,const uint8 * CodeLengths,int32 NumSymbols,int32 MaxCodeLength)
```

AST · строки 151–178

```
153 Объявляет — int32 SymbolLengthHistogram[HUFFMAN_MAX_CODE_LENGTH + 1] = {};
154 Объявляет — int16 SymbolLists[(HUFFMAN_MAX_CODE_LENGTH + 1) * HUFFMAN_MAX_CODES] = {};
157 Цикл — for (int32 Symbol = 0; Symbol < NumSymbols; Symbol++)
159   Объявляет — int32 CodeLength = CodeLengths[Symbol];
160   Вызывает check(CodeLength <= HUFFMAN_MAX_CODE_LENGTH)
161   Записывает в SymbolLists[CodeLength * HUFFMAN_MAX_CODES + SymbolLengthHistogram[CodeLength]++] значение static_cast<int16>(Symbol)
165 Объявляет — int32 NextCodeWord = 0;
166 Цикл — for (int32 CodeLength = 1; CodeLength <= MaxCodeLength; CodeLength++)
169   Объявляет — int32 NumSymbolsOfLength = SymbolLengthHistogram[CodeLength];
170   Цикл — for (int32 i = 0; i < NumSymbolsOfLength; i++)
172     Объявляет — int32 Symbol = SymbolLists[CodeLength * HUFFMAN_MAX_CODES + i];
173     Вызывает check(CodeLengths[Symbol] == CodeLength)
174     Записывает в OutCodes[Symbol] значение static_cast<uint16>(ReverseBits(NextCodeWord++, CodeLength))
176   Обновляет NextCodeWord операцией <<= с 1
```

<a id="sym-635431"></a>

## FHuffmanEncodeTable::Initialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 184 · function

```
void FHuffmanEncodeTable::Initialize(int32 InNumSymbols)
```

AST · строки 184–193

```
186 Записывает в NumSymbols значение InNumSymbols
187 Вызывает SymbolFrequencies.Init(0, NumSymbols)
188 Вызывает CodewordSymbols.Init(0, NumSymbols)
190 Вызывает CodeWords.Init(FCodeWord(), NumSymbols)
191 Вызывает ResetFrequencies()
192 Записывает в bIsPrepass значение true
```

<a id="sym-635432"></a>

## FHuffmanEncodeTable::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 198 · function

```
void FHuffmanEncodeTable::Serialize(FHuffmanBitStreamWriter & Stream)
```

AST · строки 198–207

```
200 Вызывает Stream.Write(NumSymbols, HUFFMAN_SYMBOL_COUNT_BITS)
203 Цикл — for (int32 Symbol = 0; Symbol < NumSymbols; Symbol++)
205   Вызывает Stream.Write(CodeWords[Symbol].Length, HUFFMAN_MAX_CODE_LENGTH_BITS)
```

<a id="sym-635433"></a>

## FHuffmanEncodeTable::SetPrepass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 213 · function

```
void FHuffmanEncodeTable::SetPrepass(bool bInIsPrepass)
```

AST · строки 213–241

```
216 Если (bIsPrepass == false && bInIsPrepass == true)
218   Вызывает SymbolFrequencies.Init(0, NumSymbols)
219   Вызывает ResetFrequencies()
222 Если (bIsPrepass == true && bInIsPrepass == false)
224   Объявляет — uint8 SymbolLengths[HUFFMAN_MAX_CODES];
225   Объявляет — uint16 SymbolCodes[HUFFMAN_MAX_CODES];
226   Вызывает GenerateLengthLimitedHuffmanLengths(SymbolLengths, SymbolFrequencies.GetData(), NumSymbols, HUFFMAN_MAX_CODE_LENGTH)
227   Вызывает GenerateHuffmanCodes(SymbolCodes, SymbolLengths, NumSymbols, HUFFMAN_MAX_CODE_LENGTH)
229   Вызывает CodeWords.Empty()
230   Вызывает CodeWords.SetNumUninitialized(NumSymbols)
231   Цикл — for (int32 i = 0; i < NumSymbols; i++)
233     Записывает в CodeWords[i].Bits значение SymbolCodes[i]
234     Записывает в CodeWords[i].Length значение SymbolLengths[i]
238   Вызывает SymbolFrequencies.Empty(0)
240 Записывает в bIsPrepass значение bInIsPrepass
```

<a id="sym-635434"></a>

## FHuffmanEncodeTable::ResetFrequencies

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 246 · function

```
void FHuffmanEncodeTable::ResetFrequencies()
```

AST · строки 246–252

```
248 Цикл — for (int32 i = 0; i < SymbolFrequencies.Num(); i++)
250   Записывает в SymbolFrequencies[i] значение 0
```

<a id="sym-635435"></a>

## FHuffmanEncodeTable::Encode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 254 · function

```
void FHuffmanEncodeTable::Encode(FHuffmanBitStreamWriter & Stream,int32 Symbol)
```

AST · строки 254–273

```
257 Вызывает check(Symbol >= 0)
258 Вызывает check(Symbol < NumSymbols)
260 Если (bIsPrepass)
262   Операция — SymbolFrequencies[Symbol]++
264 Иначе
266   Объявляет — FCodeWord& CodeWord = CodeWords[Symbol];
267   Вызывает check(CodeWord.Length > 0)
271   Вызывает Stream.Write(CodeWord.Bits, CodeWord.Length)
```

<a id="sym-635436"></a>

## FHuffmanDecodeTable::Initialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.cpp, строка 279 · function

```
void FHuffmanDecodeTable::Initialize(FHuffmanBitStreamReader & Stream)
```

AST · строки 279–318

```
281 Объявляет — int32 NumSymbols = Stream.Read(HUFFMAN_SYMBOL_COUNT_BITS);
282 Вызывает check(NumSymbols <= HUFFMAN_MAX_CODES)
284 Объявляет — uint8 SymbolLengths[HUFFMAN_MAX_CODES];
287 Цикл — for (int32 Symbol = 0; Symbol < NumSymbols; Symbol++)
289   Записывает в SymbolLengths[Symbol] значение static_cast<uint8>(Stream.Read(HUFFMAN_MAX_CODE_LENGTH_BITS))
293 Объявляет — uint16 SymbolCodes[HUFFMAN_MAX_CODES];
294 Вызывает GenerateHuffmanCodes(SymbolCodes, SymbolLengths, NumSymbols, HUFFMAN_MAX_CODE_LENGTH)
297 Объявляет — uint32 MaxCode = 1u << HUFFMAN_MAX_CODE_LENGTH;
298 Цикл — for(int32 Symbol = 0; Symbol < NumSymbols; Symbol++)
300   Объявляет — uint32 Length = SymbolLengths[Symbol];
301   Если (Length > 0)
303     Объявляет — uint32 Code = SymbolCodes[Symbol];
304     Объявляет — uint32 Step = 1u << Length;
306     Объявляет — FTableEntry Entry;
307     Записывает в Entry.Symbol значение static_cast<int8>(Symbol)
308     Записывает в Entry.Length значение static_cast<int8>(Length)
311     Тело цикла — do
313       Записывает в TableEntries[Code] значение Entry
314       Обновляет Code операцией += с Step
311     Условие продолжения — (Code < MaxCode)
```

<a id="sym-635437"></a>

## FHuffmanEncodeTable::Initialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 48 · prototype

```
void FHuffmanEncodeTable::Initialize(int32 NumSymbols)
```

[Разбор связанной реализации](symbols-0636.md#sym-635431)

Комментарий исходника

```
Initialize a Huffman table for encoding values in the range [0..NumSymbols[
The table will initially be in prepass mode.
```

<a id="sym-635438"></a>

## FHuffmanEncodeTable::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 53 · prototype

```
void FHuffmanEncodeTable::Serialize(FHuffmanBitStreamWriter & Stream)
```

[Разбор связанной реализации](symbols-0636.md#sym-635432)

Комментарий исходника

```
Serialize the Huffman table to the bitstream, deserialize using FHuffmanDecodeTable::Initialize
```

<a id="sym-635439"></a>

## FHuffmanEncodeTable::SetPrepass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 59 · prototype

```
void FHuffmanEncodeTable::SetPrepass(bool bInIsPrepass)
```

[Разбор связанной реализации](symbols-0636.md#sym-635433)

Комментарий исходника

```
Toggle between prepass mode and encoding mode.
Note: Toggling will update internal data structures and may have take more time than setting a simple variable.
```

<a id="sym-635440"></a>

## FHuffmanEncodeTable::IsPrepass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 64 · function

```
bool FHuffmanEncodeTable::IsPrepass()
```

AST · строки 64–67

```
66 Возвращает bIsPrepass
```

<a id="sym-635441"></a>

## FHuffmanEncodeTable::Encode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 72 · prototype

```
void FHuffmanEncodeTable::Encode(FHuffmanBitStreamWriter & Stream,int32 Symbol)
```

[Разбор связанной реализации](symbols-0636.md#sym-635435)

Комментарий исходника

```
Encode a symbol to the bitstream. If the table is in prepass mode no actual bits will be emitted to the stream.
```

<a id="sym-635442"></a>

## FHuffmanEncodeTable::ResetFrequencies

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 88 · prototype

```
void FHuffmanEncodeTable::ResetFrequencies()
```

[Разбор связанной реализации](symbols-0636.md#sym-635434)

<a id="sym-635443"></a>

## FHuffmanDecodeTable::Initialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 98 · prototype

```
void FHuffmanDecodeTable::Initialize(FHuffmanBitStreamReader & Stream)
```

[Разбор связанной реализации](symbols-0636.md#sym-635436)

Комментарий исходника

```
Initialize a Huffman decode table based on the serialized table.
```

<a id="sym-635444"></a>

## FHuffmanDecodeTable::Decode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 103 · function

```
int32 FHuffmanDecodeTable::Decode(FHuffmanBitStreamReader & Stream)
```

AST · строки 103–111

```
105 Вызывает Stream.Refill()
106 Объявляет — const int32 Bits = Stream.PeekNoRefill(HUFFMAN_MAX_CODE_LENGTH);
108 Объявляет — const int32 Length = TableEntries[Bits].Length;
109 Вызывает Stream.SkipNoRefill(Length)
110 Возвращает TableEntries[Bits].Symbol
```

<a id="sym-635445"></a>

## FHuffmanDecodeTable::DecodeNoRefill

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/HuffmanTable.h, строка 116 · function

```
int32 FHuffmanDecodeTable::DecodeNoRefill(FHuffmanBitStreamReader & Stream)
```

AST · строки 116–122

```
118 Объявляет — const int32 Bits = Stream.PeekNoRefill(HUFFMAN_MAX_CODE_LENGTH);
119 Объявляет — const int32 Length = TableEntries[Bits].Length;
120 Вызывает Stream.SkipNoRefill(Length)
121 Возвращает TableEntries[Bits].Symbol
```

<a id="sym-635446"></a>

## FNiagaraGeometryCacheReference::FNiagaraGeometryCacheReference

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 32 · function

```
FNiagaraGeometryCacheReference::FNiagaraGeometryCacheReference()
```

AST · строки 32–36

```
33 Инициализирует — : GeometryCache(nullptr) , GeometryCacheUserParamBinding(FNiagaraTypeDefinition(UObject::StaticClass()))
35 Пустое тело функции.
```

<a id="sym-635447"></a>

## FNiagaraGeometryCacheReference::ResolveMaterial

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 38 · function

```
UMaterialInterface * FNiagaraGeometryCacheReference::ResolveMaterial(UGeometryCache * ResolvedCache,int32 MaterialIndex) const
```

AST · строки 38–55

```
40 Объявляет — UMaterialInterface* Material = OverrideMaterials.IsValidIndex(MaterialIndex) ? OverrideMaterials[MaterialIndex] : nullptr;
41 Если (Material == nullptr && GeometryCache->Materials.IsValidIndex(MaterialIndex))
43   Записывает в Material значение GeometryCache->Materials[MaterialIndex]
46 Перебор — for (const FNiagaraGeometryCacheMICOverride& MICOverride : MICOverrideMaterials)
48   Если (MICOverride.OriginalMaterial == Material)
50     Возвращает MICOverride.ReplacementMaterial
54 Возвращает Material
```

<a id="sym-635448"></a>

## UNiagaraGeometryCacheRendererProperties::UNiagaraGeometryCacheRendererProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 57 · function

```
UNiagaraGeometryCacheRendererProperties::UNiagaraGeometryCacheRendererProperties()
```

AST · строки 57–75

```
59 Записывает в AttributeBindings значение { &PositionBinding, &RotationBinding, &ScaleBinding, &ElapsedTimeBinding, &EnabledBinding, &RendererVisibilityTagBinding, &ArrayIndexBinding, }
70 Если (GeometryCaches.Num() == 0)
72   Вызывает GeometryCaches.AddDefaulted()
74 Вызывает GeometryCaches.Shrink()
```

<a id="sym-635449"></a>

## UNiagaraGeometryCacheRendererProperties::PostLoad

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 77 · function

```
void UNiagaraGeometryCacheRendererProperties::PostLoad()
```

AST · строки 77–104

```
79 Вызывает Super::PostLoad()
80 Вызывает PostLoadBindings(ENiagaraRendererSourceDataMode::Particles)
81 Вызывает MaterialParameters.ConditionalPostLoad()
82 Перебор — for (const FNiagaraGeometryCacheReference& GeoCache : GeometryCaches)
84   Перебор — for (UMaterialInterface* Material : GeoCache.OverrideMaterials)
86     Если (Material)
88       Вызывает Material->ConditionalPostLoad()
91   Перебор — for (const FNiagaraGeometryCacheMICOverride& MICOverride : GeoCache.MICOverrideMaterials)
93     Если (MICOverride.OriginalMaterial)
95       Вызывает MICOverride.OriginalMaterial->ConditionalPostLoad()
98     Если (MICOverride.ReplacementMaterial)
100       Вызывает MICOverride.ReplacementMaterial->ConditionalPostLoad()
```

<a id="sym-635450"></a>

## CreateDefaultBinding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 107 · function

```
FNiagaraVariableAttributeBinding CreateDefaultBinding(FNiagaraVariable DefaultValue,const T & DefaultValueData)
```

AST · строки 107–113

```
109 Вызывает DefaultValue.SetValue(DefaultValueData)
110 Объявляет — FNiagaraVariableAttributeBinding Binding;
111 Вызывает Binding.Setup(DefaultValue, DefaultValue)
112 Возвращает Binding
```

<a id="sym-635451"></a>

## UNiagaraGeometryCacheRendererProperties::InitBindings

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 115 · function

```
void UNiagaraGeometryCacheRendererProperties::InitBindings()
```

AST · строки 115–127

```
117 Если (!PositionBinding.IsValid())
119   Записывает в PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
120   Записывает в ScaleBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SCALE)
121   Записывает в RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
122   Записывает в ArrayIndexBinding значение CreateDefaultBinding(Particles_ArrayIndex, 0)
123   Записывает в RotationBinding значение CreateDefaultBinding(Particles_GeoCacheRotation, FVector3f(0, 0, 0))
124   Записывает в ElapsedTimeBinding значение CreateDefaultBinding(Particles_Age, 0.0f)
125   Записывает в EnabledBinding значение CreateDefaultBinding(Particles_GeoCacheIsEnabled, false)
```

<a id="sym-635452"></a>

## UNiagaraGeometryCacheRendererProperties::InitDefaultAttributes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 129 · function

```
void UNiagaraGeometryCacheRendererProperties::InitDefaultAttributes()
```

AST · строки 129–147

```
131 Если (!Particles_GeoCacheRotation.IsValid())
133   Записывает в Particles_GeoCacheRotation значение FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Particles.GeoCacheRotation"))
135 Если (!Particles_Age.IsValid())
137   Записывает в Particles_Age значение FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Particles.Age"))
139 Если (!Particles_GeoCacheIsEnabled.IsValid())
141   Записывает в Particles_GeoCacheIsEnabled значение FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Particles.GeoCacheIsEnabled"))
143 Если (!Particles_ArrayIndex.IsValid())
145   Записывает в Particles_ArrayIndex значение FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Particles.GeoCacheArrayIndex"))
```

<a id="sym-635453"></a>

## UNiagaraGeometryCacheRendererProperties::PostInitProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 149 · function

```
void UNiagaraGeometryCacheRendererProperties::PostInitProperties()
```

AST · строки 149–194

```
151 Вызывает Super::PostInitProperties()
153 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
156   Если (FModuleManager::Get().IsModuleLoaded("Niagara") == false)
158     Вызывает GeometryCacheRendererPropertiesToDeferredInit.Add(this)
160   Иначе
162     Вызывает InitDefaultAttributes()
164     Если (!PositionBinding.IsValid())
166       Записывает в PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
168     Если (!ScaleBinding.IsValid())
170       Записывает в ScaleBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SCALE)
172     Если (!RendererVisibilityTagBinding.IsValid())
174       Записывает в RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
176     Если (!RotationBinding.IsValid())
178       Записывает в RotationBinding значение CreateDefaultBinding(Particles_GeoCacheRotation, FVector3f(0, 0, 0))
180     Если (!ElapsedTimeBinding.IsValid())
182       Записывает в ElapsedTimeBinding значение CreateDefaultBinding(Particles_Age, 0.0f)
184     Если (!EnabledBinding.IsValid())
186       Записывает в EnabledBinding значение CreateDefaultBinding(Particles_GeoCacheIsEnabled, false)
188     Если (!ArrayIndexBinding.IsValid())
190       Записывает в ArrayIndexBinding значение CreateDefaultBinding(Particles_ArrayIndex, 0)
```

<a id="sym-635454"></a>

## UNiagaraGeometryCacheRendererProperties::PostEditChangeProperty

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 197 · function

```
void UNiagaraGeometryCacheRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 197–216

```
199 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
201 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
202 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
204 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraGeometryCacheRendererProperties, SourceMode))
206   Вызывает UpdateSourceModeDerivates(SourceMode, true)
211 Если ((MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraGeometryCacheRendererProperties, GeometryCaches)) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraGeometryCacheRendererProperties, MaterialParameters)))
214   Вызывает UpdateMICs()
```

<a id="sym-635455"></a>

## UNiagaraGeometryCacheRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 219 · function

```
void UNiagaraGeometryCacheRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

AST · строки 219–268

```
221 Вызывает InitDefaultAttributes()
223 Объявляет — UNiagaraGeometryCacheRendererProperties* CDO = CastChecked<UNiagaraGeometryCacheRendererProperties>(StaticClass()->GetDefaultObject());
224 Вызывает CDO->InitRendererBaseBindings()
225 Записывает в CDO->PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
226 Записывает в CDO->ScaleBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SCALE)
227 Записывает в CDO->RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
228 Записывает в CDO->RotationBinding значение CreateDefaultBinding(Particles_GeoCacheRotation, FVector3f(0, 0, 0))
229 Записывает в CDO->ElapsedTimeBinding значение CreateDefaultBinding(Particles_Age, 0.0f)
230 Записывает в CDO->EnabledBinding значение CreateDefaultBinding(Particles_GeoCacheIsEnabled, false)
231 Записывает в CDO->ArrayIndexBinding значение CreateDefaultBinding(Particles_ArrayIndex, 0)
233 Перебор — for (TWeakObjectPtr<UNiagaraGeometryCacheRendererProperties>& WeakGeometryCacheRendererProperties : GeometryCacheRendererPropertiesToDeferredInit)
235   Если (UNiagaraGeometryCacheRendererProperties* RedererProperties = WeakGeometryCacheRendererProperties.Get())
237     Вызывает RedererProperties->InitRendererBaseBindings()
238     Если (!RedererProperties->PositionBinding.IsValid())
240       Записывает в RedererProperties->PositionBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_POSITION)
242     Если (!RedererProperties->ScaleBinding.IsValid())
244       Записывает в RedererProperties->ScaleBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_SCALE)
246     Если (!RedererProperties->RendererVisibilityTagBinding.IsValid())
248       Записывает в RedererProperties->RendererVisibilityTagBinding значение FNiagaraConstants::GetAttributeDefaultBinding(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
250     Если (!RedererProperties->RotationBinding.IsValid())
252       Записывает в RedererProperties->RotationBinding значение CreateDefaultBinding(Particles_GeoCacheRotation, FVector3f(0, 0, 0))
254     Если (!RedererProperties->ElapsedTimeBinding.IsValid())
256       Записывает в RedererProperties->ElapsedTimeBinding значение CreateDefaultBinding(Particles_Age, 0.0f)
258     Если (!RedererProperties->EnabledBinding.IsValid())
260       Записывает в RedererProperties->EnabledBinding значение CreateDefaultBinding(Particles_GeoCacheIsEnabled, false)
262     Если (!RedererProperties->ArrayIndexBinding.IsValid())
264       Записывает в RedererProperties->ArrayIndexBinding значение CreateDefaultBinding(Particles_ArrayIndex, 0)
```

<a id="sym-635456"></a>

## UNiagaraGeometryCacheRendererProperties::CreateEmitterRenderer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 270 · function

```
FNiagaraRenderer * UNiagaraGeometryCacheRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 270–275

```
272 Объявляет — FNiagaraRenderer* NewRenderer = new FNiagaraRendererGeometryCache(FeatureLevel, this, Emitter);
273 Вызывает NewRenderer->Initialize(this, Emitter, InController)
274 Возвращает NewRenderer
```

<a id="sym-635457"></a>

## UNiagaraGeometryCacheRendererProperties::GetUsedMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 277 · function

```
void UNiagaraGeometryCacheRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * EmitterInstance,TArray<UMaterialInterface * > & MaterialInterfaces) const
```

AST · строки 277–296

```
279 Перебор — for (const FNiagaraGeometryCacheReference& Entry : GeometryCaches)
281   Объявляет — UGeometryCache* GeometryCache = ResolveGeometryCache(Entry, EmitterInstance);
282   Если (GeometryCache == nullptr)
284     Переходит к следующей итерации — continue;
287   Объявляет — const int32 MaxIndex = FMath::Max(GeometryCache->Materials.Num(), Entry.OverrideMaterials.Num());
288   Цикл — for (int i=0; i < MaxIndex; ++i)
290     Если (UMaterialInterface* Material = Entry.ResolveMaterial(GeometryCache, i))
292       Вызывает MaterialInterfaces.AddUnique(Material)
```

<a id="sym-635458"></a>

## UNiagaraGeometryCacheRendererProperties::GetUsedMeshes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 298 · function

```
void UNiagaraGeometryCacheRendererProperties::GetUsedMeshes(const FNiagaraEmitterInstance * InEmitter,TArray<UObject * > & OutMeshes) const
```

AST · строки 298–307

```
300 Перебор — for (const FNiagaraGeometryCacheReference& Cache : GeometryCaches)
302   Если (UGeometryCache* GeometryCache = ResolveGeometryCache(Cache, InEmitter))
304     Вызывает OutMeshes.AddUnique(GeometryCache)
```

<a id="sym-635459"></a>

## UNiagaraGeometryCacheRendererProperties::UpdateSourceModeDerivates

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 309 · function

```
void UNiagaraGeometryCacheRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit)
```

AST · строки 309–320

```
311 Вызывает Super::UpdateSourceModeDerivates(InSourceMode, bFromPropertyEdit)
313 Если (UNiagaraEmitterBase* SrcEmitter = GetTypedOuter<UNiagaraEmitterBase>())
315   Перебор — for (FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
317     Вызывает MaterialParamBinding.CacheValues(SrcEmitter)
```

<a id="sym-635460"></a>

## UNiagaraGeometryCacheRendererProperties::PopulateRequiredBindings

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 322 · function

```
bool UNiagaraGeometryCacheRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

AST · строки 322–352

```
324 Объявляет — bool bAnyAdded = Super::PopulateRequiredBindings(InParameterStore);
326 Перебор — for (const FNiagaraVariableAttributeBinding* Binding : AttributeBindings)
328   Если (Binding && Binding->CanBindToHostParameterMap())
330     Вызывает InParameterStore.AddParameter(Binding->GetParamMapBindableVariable(), false)
331     Записывает в bAnyAdded значение true
335 Перебор — for (const FNiagaraGeometryCacheReference& Entry : GeometryCaches)
337   Объявляет — FNiagaraVariable Variable = Entry.GeometryCacheUserParamBinding.Parameter;
338   Если (Variable.IsValid())
340     Вызывает InParameterStore.AddParameter(Variable, false)
341     Записывает в bAnyAdded значение true
345 Перебор — for (const FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
347   Вызывает InParameterStore.AddParameter(MaterialParamBinding.GetParamMapBindableVariable(), false)
348   Записывает в bAnyAdded значение true
351 Возвращает bAnyAdded
```

<a id="sym-635461"></a>

## UNiagaraGeometryCacheRendererProperties::CacheFromCompiledData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 354 · function

```
void UNiagaraGeometryCacheRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

AST · строки 354–369

```
356 Вызывает Super::CacheFromCompiledData(CompiledData)
358 Вызывает UpdateSourceModeDerivates(SourceMode)
359 Вызывает UpdateMICs()
361 Вызывает InitParticleDataSetAccessor(PositionAccessor, CompiledData, PositionBinding)
362 Вызывает InitParticleDataSetAccessor(RotationAccessor, CompiledData, RotationBinding)
363 Вызывает InitParticleDataSetAccessor(ScaleAccessor, CompiledData, ScaleBinding)
364 Вызывает InitParticleDataSetAccessor(ElapsedTimeAccessor, CompiledData, ElapsedTimeBinding)
365 Вызывает InitParticleDataSetAccessor(EnabledAccessor, CompiledData, EnabledBinding)
366 Вызывает InitParticleDataSetAccessor(ArrayIndexAccessor, CompiledData, ArrayIndexBinding)
367 Вызывает InitParticleDataSetAccessor(VisTagAccessor, CompiledData, RendererVisibilityTagBinding)
368 Вызывает UniqueIDAccessor.Init(CompiledData, FName("UniqueID"))
```

<a id="sym-635462"></a>

## UNiagaraGeometryCacheRendererProperties::GetStackIcon

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 372 · function

```
const FSlateBrush * UNiagaraGeometryCacheRendererProperties::GetStackIcon() const
```

AST · строки 372–375

```
374 Возвращает FSlateIconFinder::FindIconBrushForClass(GetClass())
```

<a id="sym-635463"></a>

## UNiagaraGeometryCacheRendererProperties::GetRendererWidgets

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 377 · function

```
void UNiagaraGeometryCacheRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

AST · строки 377–390

```
379 Объявляет — TArray<UObject*> Assets;
380 Перебор — for(const FNiagaraGeometryCacheReference& Entry : GeometryCaches)
382   Объявляет — UGeometryCache* GeometryCache = Entry.GeometryCache;
383   Если (GeometryCache)
385     Вызывает Assets.Add(GeometryCache)
389 Вызывает CreateRendererWidgetsForAssets(Assets, InThumbnailPool, OutWidgets)
```

<a id="sym-635464"></a>

## UNiagaraGeometryCacheRendererProperties::GetRendererTooltipWidgets

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 392 · function

```
void UNiagaraGeometryCacheRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> AssetThumbnailPool) const
```

AST · строки 392–428

```
394 Объявляет — TSharedRef<SWidget> DefaultGeoCacheTooltip = SNew(STextBlock) .Text(LOCTEXT("GeoCacheRenderer", "Geometry Cache Renderer"));
397 Объявляет — TArray<TSharedPtr<SWidget>> RendererWidgets;
398 Если (GeometryCaches.Num() > 0)
400   Вызывает GetRendererWidgets(InEmitter, RendererWidgets, AssetThumbnailPool)
403 Цикл — for(int32 Index = 0; Index < GeometryCaches.Num(); Index++)
405   Объявляет — const FNiagaraGeometryCacheReference& Entry = GeometryCaches[Index];
407   Объявляет — TSharedPtr<SWidget> TooltipWidget = DefaultGeoCacheTooltip;
409   Если (Entry.GeometryCache)
411     Записывает в TooltipWidget значение RendererWidgets[Index]
415   Если (Entry.GeometryCacheUserParamBinding.Parameter.IsValid())
417     Записывает в TooltipWidget значение SNew(STextBlock) .Text(FText::Format(LOCTEXT("GeoCacheBoundTooltip", "Geometry cache slot is bound to user parameter {0}"), FText::FromName(Entry.GeometryCacheUserParamBinding.Parameter.GetName())))
421   Вызывает OutWidgets.Add(TooltipWidget)
424 Если (GeometryCaches.Num() == 0)
426   Вызывает OutWidgets.Add(DefaultGeoCacheTooltip)
```

<a id="sym-635465"></a>

## UNiagaraGeometryCacheRendererProperties::GetOptionalAttributes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 430 · function

```
const TArray<FNiagaraVariable> & UNiagaraGeometryCacheRendererProperties::GetOptionalAttributes()
```

Границы Ctags · строки 430–444

```
432 Объявляет — static TArray<FNiagaraVariable> Attrs;
433 Если (Attrs.Num() == 0)
435   Вызывает Attrs.Add(SYS_PARAM_PARTICLES_POSITION)
436   Вызывает Attrs.Add(SYS_PARAM_PARTICLES_SCALE)
437   Вызывает Attrs.Add(SYS_PARAM_PARTICLES_VISIBILITY_TAG)
438   Вызывает Attrs.Add(Particles_GeoCacheRotation)
439   Вызывает Attrs.Add(Particles_Age)
440   Вызывает Attrs.Add(Particles_GeoCacheIsEnabled)
441   Вызывает Attrs.Add(Particles_ArrayIndex)
443 Возвращает Attrs
```

<a id="sym-635466"></a>

## UNiagaraGeometryCacheRendererProperties::GetRendererFeedback

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 446 · function

```
void UNiagaraGeometryCacheRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

AST · строки 446–456

```
448 Вызывает OutInfo.Add(FText::FromString(TEXT("The geometry cache renderer is still an experimental feature.")))
450 Если (MaterialParameters.HasAnyBindings())
452   Объявляет — TArray<UMaterialInterface*> Materials;
453   Вызывает GetUsedMaterials(nullptr, Materials)
454   Вызывает MaterialParameters.GetFeedback(Materials, OutWarnings)
```

<a id="sym-635467"></a>

## UNiagaraGeometryCacheRendererProperties::GetBoundAttributes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 458 · function

```
TArray<FNiagaraVariable> UNiagaraGeometryCacheRendererProperties::GetBoundAttributes() const
```

AST · строки 458–477

```
460 Объявляет — TArray<FNiagaraVariable> BoundAttributes = Super::GetBoundAttributes();
461 Вызывает BoundAttributes.Reserve(BoundAttributes.Num() + MaterialParameters.AttributeBindings.Num())
463 Перебор — for (const FNiagaraMaterialAttributeBinding& MaterialParamBinding : MaterialParameters.AttributeBindings)
465   Вызывает BoundAttributes.AddUnique(MaterialParamBinding.GetParamMapBindableVariable())
468 Перебор — for (const FNiagaraGeometryCacheReference& GeometryCache : GeometryCaches)
470   Если (GeometryCache.GeometryCacheUserParamBinding.Parameter.IsValid())
472     Вызывает BoundAttributes.AddUnique(GeometryCache.GeometryCacheUserParamBinding.Parameter)
476 Возвращает BoundAttributes
```

<a id="sym-635468"></a>

## UNiagaraGeometryCacheRendererProperties::RenameVariable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 479 · function

```
void UNiagaraGeometryCacheRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

AST · строки 479–485

```
481 Вызывает Super::RenameVariable(OldVariable, NewVariable, InEmitter)
482 Ветка препроцессора — #if WITH_EDITORONLY_DATA
483   Вызывает MaterialParameters.RenameVariable(OldVariable, NewVariable, InEmitter, GetCurrentSourceMode())
```

<a id="sym-635469"></a>

## UNiagaraGeometryCacheRendererProperties::RemoveVariable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 487 · function

```
void UNiagaraGeometryCacheRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

AST · строки 487–493

```
489 Вызывает Super::RemoveVariable(OldVariable, InEmitter)
490 Ветка препроцессора — #if WITH_EDITORONLY_DATA
491   Вызывает MaterialParameters.RemoveVariable(OldVariable, InEmitter, GetCurrentSourceMode())
```

<a id="sym-635470"></a>

## UNiagaraGeometryCacheRendererProperties::UpdateMICs

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 496 · function

```
void UNiagaraGeometryCacheRendererProperties::UpdateMICs()
```

AST · строки 496–552

```
498 Ветка препроцессора — #if WITH_EDITORONLY_DATA
500   Объявляет — TArray<TObjectPtr<UMaterialInstanceConstant>> MICMaterials;
501   Перебор — for (FNiagaraGeometryCacheReference& GeoCache : GeometryCaches)
503     Перебор — for (const FNiagaraGeometryCacheMICOverride& MICOverride : GeoCache.MICOverrideMaterials)
505       Вызывает MICMaterials.AddUnique(MICOverride.ReplacementMaterial)
507     Вызывает GeoCache.MICOverrideMaterials.Reset()
511   Объявляет — TArray<UMaterialInterface*> Materials;
512   Вызывает GetUsedMaterials(nullptr, Materials)
514   Вызывает UpdateMaterialParametersMIC(MaterialParameters, Materials, MICMaterials)
517   Если (MICMaterials.Num() > 0)
519     Перебор — for (FNiagaraGeometryCacheReference& GeoCache : GeometryCaches)
521       Объявляет — UGeometryCache* GeometryCache = ResolveGeometryCache(GeoCache, nullptr);
522       Если (GeometryCache == nullptr)
524         Переходит к следующей итерации — continue;
527       Объявляет — const int32 MaxIndex = FMath::Max(GeometryCache->Materials.Num(), GeoCache.OverrideMaterials.Num());
528       Цикл — for (int i=0; i < MaxIndex; ++i)
530         Объявляет — UMaterialInterface* OriginalMaterial = GeoCache.OverrideMaterials.IsValidIndex(i) ? GeoCache.OverrideMaterials[i] : nullptr;
531         Если (OriginalMaterial == nullptr && GeometryCache->Materials.IsValidIndex(i))
533           Записывает в OriginalMaterial значение GeometryCache->Materials[i]
535         Если (OriginalMaterial == nullptr)
537           Переходит к следующей итерации — continue;
540         Объявляет — const int32 MICIndex = Materials.IndexOfByKey(OriginalMaterial);
541         Объявляет — UMaterialInstanceConstant* MIC = MICMaterials.IsValidIndex(MICIndex) ? MICMaterials[MICIndex] : nullptr;
542         Если (MIC)
544           Объявляет — FNiagaraGeometryCacheMICOverride& MICOverride = GeoCache.MICOverrideMaterials.AddDefaulted_GetRef();
545           Записывает в MICOverride.OriginalMaterial значение OriginalMaterial
546           Записывает в MICOverride.ReplacementMaterial значение MIC
```

<a id="sym-635471"></a>

## UNiagaraGeometryCacheRendererProperties::ResolveGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraGeometryCacheRendererProperties.cpp, строка 554 · function

```
UGeometryCache * UNiagaraGeometryCacheRendererProperties::ResolveGeometryCache(const FNiagaraGeometryCacheReference & Entry,const FNiagaraEmitterInstance * Emitter)
```

AST · строки 554–574

```
556 Объявляет — UGeometryCache* FoundCache = nullptr;
558 Объявляет — FNiagaraVariable Variable = Entry.GeometryCacheUserParamBinding.Parameter;
559 Если (Variable.IsValid() && Emitter)
561   Объявляет — UGeometryCache* GeometryCache = Cast<UGeometryCache>(Emitter->GetRendererBoundVariables().GetUObject(Variable));
562   Если (GeometryCache)
564     Записывает в FoundCache значение GeometryCache
568 Если (!FoundCache)
570   Записывает в FoundCache значение Entry.GeometryCache
573 Возвращает FoundCache
```

<a id="sym-635472"></a>

## FNiagaraRendererGeometryCache::FNiagaraRendererGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 28 · function

```
FNiagaraRendererGeometryCache::FNiagaraRendererGeometryCache(ERHIFeatureLevel::Type FeatureLevel,const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter)
```

AST · строки 28–33

```
29 Инициализирует — : FNiagaraRenderer(FeatureLevel, InProps, Emitter)
31 Объявляет — const UNiagaraGeometryCacheRendererProperties* Properties = CastChecked<const UNiagaraGeometryCacheRendererProperties>(InProps);
32 Вызывает ComponentPool.Reserve(Properties->ComponentCountLimit)
```

<a id="sym-635473"></a>

## FNiagaraRendererGeometryCache::~FNiagaraRendererGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 35 · function

```
FNiagaraRendererGeometryCache::~FNiagaraRendererGeometryCache()
```

AST · строки 35–39

```
38 Вызывает check(ComponentPool.Num() == 0)
```

<a id="sym-635474"></a>

## FNiagaraRendererGeometryCache::Initialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 41 · function

```
void FNiagaraRendererGeometryCache::Initialize(const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

AST · строки 41–78

```
43 Вызывает FNiagaraRenderer::Initialize(InProps, Emitter, InController)
45 Объявляет — const UNiagaraGeometryCacheRendererProperties* Properties = CastChecked<UNiagaraGeometryCacheRendererProperties>(InProps);
48 Вызывает MaterialRemapTable.SetNum(Properties->GeometryCaches.Num())
50 Цикл — for (int32 iCache=0; iCache < Properties->GeometryCaches.Num(); ++iCache)
52   Объявляет — const FNiagaraGeometryCacheReference& GeoCacheRef = Properties->GeometryCaches[iCache];
53   Объявляет — UGeometryCache* GeoCache = UNiagaraGeometryCacheRendererProperties::ResolveGeometryCache(GeoCacheRef, Emitter);
54   Если (GeoCache == nullptr)
56     Переходит к следующей итерации — continue;
58   Вызывает MaterialRemapTable[iCache].SetNum(GeoCache->Materials.Num())
60   Цикл — for ( int32 iMaterial=0; iMaterial < GeoCache->Materials.Num(); ++iMaterial)
62     Объявляет — UMaterialInterface* Material = GeoCacheRef.ResolveMaterial(GeoCache, iMaterial);
64     Записывает в MaterialRemapTable[iCache][iMaterial] значение BaseMaterials_GT.IndexOfByPredicate( [Material](UMaterialInterface* UsedMaterial) { if (UsedMaterial == Material) { return true; } UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(UsedMaterial); return MID ? MID->Parent == Material : false; } )
```

<a id="sym-635475"></a>

## FNiagaraRendererGeometryCache::Initialize::__anonc1c93cac0102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 67 · function

```
FNiagaraRendererGeometryCache::Initialize::__anonc1c93cac0102(UMaterialInterface* UsedMaterial)
```

Лямбда AST · строки 67–74

```
66 Захват лямбды — [Material]
68 Если (UsedMaterial == Material)
70   Возвращает true
72 Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(UsedMaterial);
73 Возвращает MID ? MID->Parent == Material : false
```

<a id="sym-635476"></a>

## FNiagaraRendererGeometryCache::DestroyRenderState_Concurrent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 80 · function

```
void FNiagaraRendererGeometryCache::DestroyRenderState_Concurrent()
```

AST · строки 80–103

```
83 Вызывает AsyncTask( ENamedThreads::GameThread, [Pool_GT = MoveTemp(ComponentPool), Owner_GT = MoveTemp(SpawnedOwner)]() { for (const FComponentPoolEntry& PoolEntry : Pool_GT) { if (PoolEntry.Component.IsValid()) { IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(PoolEntry.Component.Get()); PoolEntry.Component->DestroyComponent(); } } if (AActor* OwnerActor = Owner_GT.Get()) { OwnerActor->Destroy(); } } )
102 Вызывает SpawnedOwner.Reset()
```

<a id="sym-635477"></a>

## FNiagaraRendererGeometryCache::DestroyRenderState_Concurrent::__anonc1c93cac0202

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 86 · function

```
FNiagaraRendererGeometryCache::DestroyRenderState_Concurrent::__anonc1c93cac0202()
```

Лямбда AST · строки 86–100

```
85 Захват лямбды — [Pool_GT = MoveTemp(ComponentPool), Owner_GT = MoveTemp(SpawnedOwner)]
87 Перебор — for (const FComponentPoolEntry& PoolEntry : Pool_GT)
89   Если (PoolEntry.Component.IsValid())
91     Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(PoolEntry.Component.Get())
92     Вызывает PoolEntry.Component->DestroyComponent()
96 Если (AActor* OwnerActor = Owner_GT.Get())
98   Вызывает OwnerActor->Destroy()
```

<a id="sym-635478"></a>

## GetGeometryCacheIndex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 105 · function

```
int32 GetGeometryCacheIndex(TOptional<int32> DefaultCacheIndex,bool bCreateRandomIfUnassigned,const FNiagaraEmitterInstance * Emitter,const UNiagaraGeometryCacheRendererProperties * Properties,int32 ParticleIndex,int32 ParticleID)
```

AST · строки 105–123

```
107 Если (bCreateRandomIfUnassigned == false && !DefaultCacheIndex.IsSet())
109   Возвращает INDEX_NONE
111 Объявляет — int32 CacheIndex = DefaultCacheIndex.Get(INDEX_NONE);
112 Если (CacheIndex == INDEX_NONE && Emitter->IsDeterministic())
114   Объявляет — int32 Seed = Properties->bAssignComponentsOnParticleID ? ParticleID : ParticleIndex;
115   Объявляет — FRandomStream RandomStream = FRandomStream(Seed * 907633515U);
116   Записывает в CacheIndex значение RandomStream.RandRange(0, Properties->GeometryCaches.Num())
118 Иначе
118   Если (CacheIndex == INDEX_NONE)
120     Записывает в CacheIndex значение FMath::RandRange(0, Properties->GeometryCaches.Num() - 1)
122 Возвращает CacheIndex % Properties->GeometryCaches.Num()
```

<a id="sym-635479"></a>

## FNiagaraRendererGeometryCache::CreateOrGetPooledComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 125 · function

```
UGeometryCacheComponent * FNiagaraRendererGeometryCache::CreateOrGetPooledComponent(const UNiagaraGeometryCacheRendererProperties * Properties,USceneComponent * AttachComponent,const FNiagaraEmitterInstance * Emitter,TOptional<int32> DefaultCacheIndex,uint32 ParticleIndex,int32 ParticleID,int32 & InOutPoolIndex)
```

AST · строки 125–217

```
135 Объявляет — UGeometryCacheComponent* GeometryComponent = ComponentPool.IsValidIndex(InOutPoolIndex) ? ComponentPool[InOutPoolIndex].Component.Get() : nullptr;
136 Объявляет — const bool bCreateNewComponent = !GeometryComponent || GeometryComponent->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed);
138 Объявляет — const int32 CacheIndex = GetGeometryCacheIndex(DefaultCacheIndex, bCreateNewComponent, Emitter, Properties, ParticleIndex, ParticleID);
139 Если (Properties->GeometryCaches.IsValidIndex(CacheIndex))
141   Объявляет — const FNiagaraGeometryCacheReference& Entry = Properties->GeometryCaches[CacheIndex];
142   Объявляет — UGeometryCache* Cache = UNiagaraGeometryCacheRendererProperties::ResolveGeometryCache(Entry, Emitter);
143   Если (!Cache)
145     Возвращает nullptr
148   Если (bCreateNewComponent)
151     Объявляет — AActor* OwnerActor = SpawnedOwner.Get();
152     Если (OwnerActor == nullptr)
154       Записывает в OwnerActor значение AttachComponent->GetOwner()
155       Если (OwnerActor == nullptr)
158         Записывает в OwnerActor значение AttachComponent->GetWorld()->SpawnActor<AActor>()
159         Вызывает OwnerActor->SetFlags(RF_Transient)
160         Записывает в SpawnedOwner значение OwnerActor
165     Записывает в GeometryComponent значение NewObject<UGeometryCacheComponent>(OwnerActor)
166     Вызывает IGeometryCacheStreamingManager::Get().AddStreamingComponent(GeometryComponent)
167     Вызывает GeometryComponent->SetFlags(RF_Transient)
168     Вызывает GeometryComponent->SetupAttachment(AttachComponent)
169     Вызывает GeometryComponent->RegisterComponent()
170     Вызывает GeometryComponent->AddTickPrerequisiteComponent(AttachComponent)
171     Вызывает GeometryComponent->SetLooping(Properties->bIsLooping)
172     Вызывает GeometryComponent->SetManualTick(true)
173     Вызывает GeometryComponent->SetCanEverAffectNavigation(Properties->bAffectsNavigation)
174     Вызывает GeometryComponent->SetCollisionEnabled(Properties->EnableCollision)
176     Если (Emitter->IsLocalSpace())
178       Вызывает GeometryComponent->SetAbsolute(false, false, false)
180     Иначе
182       Вызывает GeometryComponent->SetAbsolute(true, true, true)
185     Если (InOutPoolIndex >= 0)
188       Записывает в ComponentPool[InOutPoolIndex].Component значение GeometryComponent
189       Записывает в ComponentPool[InOutPoolIndex].LastElapsedTime значение 0
191     Иначе
194       Записывает в InOutPoolIndex значение ComponentPool.Num()
195       Записывает в ComponentPool.AddDefaulted_GetRef().Component значение GeometryComponent
196       Записывает в ComponentPool[InOutPoolIndex].LastElapsedTime значение 0
200   Вызывает GeometryComponent->SetGeometryCache(Cache)
204   Цикл — for (int32 i=0; i < MaterialRemapTable[CacheIndex].Num(); ++i)
206     Объявляет — const int32 iMaterial = MaterialRemapTable[CacheIndex][i];
207     Объявляет — UMaterialInterface* Material = BaseMaterials_GT.IsValidIndex(iMaterial) ? BaseMaterials_GT[iMaterial] : nullptr;
208     Вызывает GeometryComponent->SetMaterial(i, Material)
211 Иначе
211   Если (bCreateNewComponent)
213     Возвращает nullptr
216 Возвращает GeometryComponent
```

<a id="sym-635480"></a>

## FNiagaraRendererGeometryCache::PostSystemTick_GameThread

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 221 · function

```
void FNiagaraRendererGeometryCache::PostSystemTick_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

AST · строки 221–538

```
223 Объявляет — FNiagaraSystemInstance* SystemInstance = Emitter->GetParentSystemInstance();
226 Объявляет — const UNiagaraGeometryCacheRendererProperties* Properties = CastChecked<const UNiagaraGeometryCacheRendererProperties>(InProperties);
227 Если (!SystemInstance || !Properties || Properties->GeometryCaches.Num() == 0 || SimTarget == ENiagaraSimTarget::GPUComputeSim)
229   Завершает вызов без значения
232 Ветка препроцессора — #if WITH_EDITORONLY_DATA
233   Если (Emitter->IsDisabledFromIsolation())
235     Вызывает ResetComponentPool(true)
236     Завершает вызов без значения
240 Объявляет — USceneComponent* AttachComponent = SystemInstance->GetAttachComponent();
241 Если (!AttachComponent)
244   Завершает вызов без значения
247 Если (Properties->MaterialParameters.HasAnyBindings())
249   Вызывает ProcessMaterialParameterBindings(Properties->MaterialParameters, Emitter, MakeArrayView(BaseMaterials_GT))
252 Объявляет — const FNiagaraParameterStore& ParameterStore = Emitter->GetRendererBoundVariables();
253 Объявляет — const FNiagaraBool DefaultEnabled = ParameterStore.GetParameterValueOrDefault(Properties->EnabledBinding.GetParamMapBindableVariable(), FNiagaraBool(true));
254 Объявляет — const int32 DefaultVisTag = ParameterStore.GetParameterValueOrDefault(Properties->RendererVisibilityTagBinding.GetParamMapBindableVariable(), Properties->RendererVisibility);
255 Объявляет — const TOptional<int32> DefaultArrayIndex = ParameterStore.GetParameterOptionalValue<int32>(Properties->ArrayIndexBinding.GetParamMapBindableVariable());
256 Объявляет — const int32 DefaultUniqueID = INDEX_NONE;
257 Объявляет — const FNiagaraPosition DefaultPosition = ParameterStore.GetParameterValueOrDefault(Properties->PositionBinding.GetParamMapBindableVariable(), FNiagaraPosition(ForceInit));
258 Объявляет — const FVector3f DefaultRotation = ParameterStore.GetParameterValueOrDefault(Properties->RotationBinding.GetParamMapBindableVariable(), FVector3f::ZeroVector);
259 Объявляет — const FVector3f DefaultScale = ParameterStore.GetParameterValueOrDefault(Properties->ScaleBinding.GetParamMapBindableVariable(), FVector3f::OneVector);
260 Объявляет — const float DefaultElapsedTime = ParameterStore.GetParameterValueOrDefault(Properties->ElapsedTimeBinding.GetParamMapBindableVariable(), 0.0f);
261 Объявляет — const float CurrentTime = static_cast<float>(AttachComponent->GetWorld()->GetRealTimeSeconds());
263 Объявляет — const FNiagaraLWCConverter LwcConverter = SystemInstance->GetLWCConverter(Emitter->IsLocalSpace());
264 Объявляет — const bool bIsRendererEnabled = IsRendererEnabled(InProperties, Emitter);
266 Если (Properties->SourceMode == ENiagaraRendererSourceDataMode::Particles)
268   Объявляет — const FNiagaraDataSet& Data = Emitter->GetParticleData();
269   Объявляет — const FNiagaraDataBuffer& ParticleData = Data.GetCurrentDataChecked();
270   Объявляет — FNiagaraDataSetReaderInt32<FNiagaraBool> EnabledReader = Properties->EnabledAccessor.GetReader(Data);
271   Объявляет — FNiagaraDataSetReaderInt32<int32> VisTagReader = Properties->VisTagAccessor.GetReader(Data);
272   Объявляет — FNiagaraDataSetReaderInt32<int32> ArrayIndexReader = Properties->ArrayIndexAccessor.GetReader(Data);
273   Объявляет — FNiagaraDataSetReaderInt32<int32> UniqueIDReader = Properties->UniqueIDAccessor.GetReader(Data);
275   Объявляет — const auto IsParticleEnabled = [&EnabledReader, &DefaultEnabled, &VisTagReader, &DefaultVisTag, Properties](int32 ParticleIndex) { return EnabledReader.GetSafe(ParticleIndex, DefaultEnabled) && (VisTagReader.GetSafe(ParticleIndex, DefaultVisTag) == Properties->RendererVisibility); };
281   Объявляет — TMap<int32, int32> ParticlesWithComponents;
282   Объявляет — TArray<int32> FreeList;
283   Если (Properties->bAssignComponentsOnParticleID && ComponentPool.Num() > 0)
285     Вызывает FreeList.Reserve(ComponentPool.Num())
288     Объявляет — TMap<int32, int32> UsedSlots;
289     Вызывает UsedSlots.Reserve(ComponentPool.Num())
290     Цикл — for (int32 EntryIndex = 0; EntryIndex < ComponentPool.Num(); ++EntryIndex)
292       Объявляет — FComponentPoolEntry& Entry = ComponentPool[EntryIndex];
293       Если (Entry.LastAssignedToParticleID >= 0)
295         Вызывает UsedSlots.Emplace(Entry.LastAssignedToParticleID, EntryIndex)
297       Иначе
299         Вызывает FreeList.Add(EntryIndex)
304     Вызывает ParticlesWithComponents.Reserve(UsedSlots.Num())
305     Цикл — for (uint32 ParticleIndex = 0; ParticleIndex < ParticleData.GetNumInstances(); ParticleIndex++)
307       Объявляет — int32 ParticleID = UniqueIDReader.GetSafe(ParticleIndex, DefaultUniqueID);
308       Объявляет — int32 PoolIndex;
309       Если (UsedSlots.RemoveAndCopyValue(ParticleID, PoolIndex))
311         Если (bIsRendererEnabled && IsParticleEnabled(ParticleIndex))
313           Вызывает ParticlesWithComponents.Emplace(ParticleID, PoolIndex)
315         Иначе
318           Объявляет — USceneComponent* Component = ComponentPool[PoolIndex].Component.Get();
319           Если (Component && Component->IsActive())
321             Вызывает Component->Deactivate()
322             Вызывает Component->SetVisibility(false, true)
324           Вызывает FreeList.Add(PoolIndex)
325           Записывает в ComponentPool[PoolIndex].LastAssignedToParticleID значение -1
331     Перебор — for (TPair<int32, int32> UsedSlot : UsedSlots)
334       Объявляет — USceneComponent* Component = ComponentPool[UsedSlot.Value].Component.Get();
335       Если (Component && Component->IsActive())
337         Вызывает Component->Deactivate()
338         Вызывает Component->SetVisibility(false, true)
340       Вызывает FreeList.Add(UsedSlot.Value)
341       Записывает в ComponentPool[UsedSlot.Value].LastAssignedToParticleID значение -1
345   Объявляет — const int32 MaxComponents = Properties->ComponentCountLimit;
346   Объявляет — int32 ComponentCount = 0;
348   Цикл — for (uint32 ParticleIndex = 0; ParticleIndex < ParticleData.GetNumInstances(); ParticleIndex++)
350     Если (!bIsRendererEnabled || !IsParticleEnabled(ParticleIndex))
353       Переходит к следующей итерации — continue;
356     Объявляет — int32 ParticleID = -1;
357     Объявляет — int32 PoolIndex = -1;
358     Если (Properties->bAssignComponentsOnParticleID)
361       Записывает в ParticleID значение UniqueIDReader.GetSafe(ParticleIndex, DefaultUniqueID)
362       Вызывает ParticlesWithComponents.RemoveAndCopyValue(ParticleID, PoolIndex)
365     Если (PoolIndex == -1 && ComponentCount + ParticlesWithComponents.Num() >= MaxComponents)
368       Переходит к следующей итерации — continue;
372     Если (PoolIndex == -1)
375       Если (!Properties->bAssignComponentsOnParticleID)
378         Записывает в PoolIndex значение ComponentCount < ComponentPool.Num() ? ComponentCount : -1
380       Иначе
380         Если (FreeList.Num())
382           Записывает в PoolIndex значение FreeList.Pop(EAllowShrinking::No)
386     Объявляет — TOptional<int32> DefaultCacheIndex = DefaultArrayIndex;
387     Если (ArrayIndexReader.IsValid())
389       Записывает в DefaultCacheIndex значение ArrayIndexReader.GetSafe(ParticleIndex, INDEX_NONE)
392     Объявляет — UGeometryCacheComponent* GeometryComponent = CreateOrGetPooledComponent(Properties, AttachComponent, Emitter, DefaultCacheIndex, ParticleIndex, ParticleID, PoolIndex);
393     Если (GeometryComponent == nullptr)
395       Переходит к следующей итерации — continue;
398     Объявляет — const auto PositionAccessor = Properties->PositionAccessor.GetReader(Data);
399     Объявляет — const auto RotationAccessor = Properties->RotationAccessor.GetReader(Data);
400     Объявляет — const auto ScaleAccessor = Properties->ScaleAccessor.GetReader(Data);
401     Объявляет — const auto ElapsedTimeAccessor = Properties->ElapsedTimeAccessor.GetReader(Data);
403     Объявляет — FVector Position = LwcConverter.ConvertSimulationPositionToWorld(PositionAccessor.GetSafe(ParticleIndex, DefaultPosition));
404     Объявляет — FVector Scale = (FVector)ScaleAccessor.GetSafe(ParticleIndex, DefaultScale);
405     Объявляет — FVector RotationVector = (FVector)RotationAccessor.GetSafe(ParticleIndex, DefaultRotation);
406     Объявляет — FTransform Transform(FRotator(RotationVector.X, RotationVector.Y, RotationVector.Z), Position, Scale);
407     Вызывает GeometryComponent->SetRelativeTransform(Transform)
410     Если (!GeometryComponent->IsActive())
412       Вызывает GeometryComponent->ResetSceneVelocity()
413       Вызывает GeometryComponent->SetVisibility(true, true)
414       Вызывает GeometryComponent->Activate(false)
417     Объявляет — float ElapsedTime = ElapsedTimeAccessor.GetSafe(ParticleIndex, DefaultElapsedTime);
419     Объявляет — float Duration = GeometryComponent->GetDuration();
420     Если (Properties->bIsLooping && ElapsedTime < 0)
422       Обновляет ElapsedTime операцией -= с FMath::CeilToFloat(ElapsedTime / Duration) * Duration
424     Иначе
424       Если (Properties->bIsLooping && ElapsedTime > Duration)
426         Обновляет ElapsedTime операцией -= с FMath::Floor(ElapsedTime / Duration) * Duration
429     Объявляет — FComponentPoolEntry& PoolEntry = ComponentPool[PoolIndex];
430     Вызывает GeometryComponent->TickAtThisTime(ElapsedTime, true, ElapsedTime < PoolEntry.LastElapsedTime, Properties->bIsLooping)
432     Записывает в PoolEntry.LastElapsedTime значение ElapsedTime
433     Записывает в PoolEntry.LastAssignedToParticleID значение ParticleID
434     Записывает в PoolEntry.LastActiveTime значение CurrentTime
436     Операция — ++ComponentCount
437     Если (ComponentCount >= MaxComponents)
440       Выходит из ближайшего цикла или switch — break;
445   Если (ComponentCount < ComponentPool.Num())
447     Цикл — for (int32 PoolIndex = 0; PoolIndex < ComponentPool.Num(); ++PoolIndex)
449       Объявляет — FComponentPoolEntry& PoolEntry = ComponentPool[PoolIndex];
450       Если (Properties->bAssignComponentsOnParticleID)
452         Если (PoolEntry.LastAssignedToParticleID >= 0)
455           Переходит к следующей итерации — continue;
458       Иначе
458         Если (PoolIndex < ComponentCount)
460           Переходит к следующей итерации — continue;
463       Объявляет — USceneComponent* Component = PoolEntry.Component.Get();
464       Если (!Component || (CurrentTime - PoolEntry.LastActiveTime) >= GNiagaraGeometryComponentRenderPoolInactiveTimeLimit)
466         Если (Component)
468           Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(PoolEntry.Component.Get())
469           Вызывает Component->DestroyComponent()
473         Вызывает ComponentPool.RemoveAtSwap(PoolIndex, EAllowShrinking::No)
474         Операция — --PoolIndex
475         Переходит к следующей итерации — continue;
477       Иначе
477         Если (Component->IsActive())
479           Вызывает Component->Deactivate()
480           Вызывает Component->SetVisibility(false, true)
486 Иначе
486   Если (bIsRendererEnabled && DefaultVisTag == Properties->RendererVisibility)
488     Объявляет — int32 PoolIndex = ComponentPool.Num() > 0 ? 0 : -1;
489     Объявляет — int32 UsedComponentCount = 0;
490     Если ( UGeometryCacheComponent* GeometryComponent = CreateOrGetPooledComponent(Properties, AttachComponent, Emitter, DefaultArrayIndex, 0, 0, PoolIndex))
492       Объявляет — const FVector Position = LwcConverter.ConvertSimulationPositionToWorld(DefaultPosition);
493       Объявляет — const FVector Scale = FVector(DefaultScale);
494       Объявляет — const FVector RotationVector = FVector(DefaultRotation);
495       Объявляет — const FTransform Transform(FRotator(RotationVector.X, RotationVector.Y, RotationVector.Z), Position, Scale);
496       Вызывает GeometryComponent->SetRelativeTransform(Transform)
499       Если (!GeometryComponent->IsActive())
501         Вызывает GeometryComponent->ResetSceneVelocity()
502         Вызывает GeometryComponent->SetVisibility(true, true)
503         Вызывает GeometryComponent->Activate(false)
506       Объявляет — const float Duration = GeometryComponent->GetDuration();
507       Объявляет — float ElapsedTime = DefaultElapsedTime;
508       Если (Properties->bIsLooping && ElapsedTime < 0)
510         Обновляет ElapsedTime операцией -= с FMath::CeilToFloat(ElapsedTime / Duration) * Duration
512       Иначе
512         Если (Properties->bIsLooping && ElapsedTime > Duration)
514           Обновляет ElapsedTime операцией -= с FMath::Floor(ElapsedTime / Duration) * Duration
517       Объявляет — FComponentPoolEntry& PoolEntry = ComponentPool[PoolIndex];
518       Вызывает GeometryComponent->TickAtThisTime(ElapsedTime, true, ElapsedTime < PoolEntry.LastElapsedTime, Properties->bIsLooping)
520       Записывает в PoolEntry.LastElapsedTime значение ElapsedTime
521       Записывает в PoolEntry.LastAssignedToParticleID значение INDEX_NONE
522       Записывает в PoolEntry.LastActiveTime значение CurrentTime
524       Операция — ++UsedComponentCount
528     Цикл с условием — while ( ComponentPool.Num() > UsedComponentCount )
530       Объявляет — FComponentPoolEntry& PoolEntry = ComponentPool.Last();
531       Если ( USceneComponent* Component = PoolEntry.Component.Get() )
533         Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(PoolEntry.Component.Get())
534         Вызывает Component->DestroyComponent()
```

<a id="sym-635481"></a>

## FNiagaraRendererGeometryCache::PostSystemTick_GameThread::__anonc1c93cac0302

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 277 · function

```
FNiagaraRendererGeometryCache::PostSystemTick_GameThread::__anonc1c93cac0302(int32 ParticleIndex)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [&EnabledReader, &DefaultEnabled, &VisTagReader, &DefaultVisTag, Properties]
278 Возвращает EnabledReader.GetSafe(ParticleIndex, DefaultEnabled) && (VisTagReader.GetSafe(ParticleIndex, DefaultVisTag) == Properties->RendererVisibility)
```

<a id="sym-635482"></a>

## FNiagaraRendererGeometryCache::OnSystemComplete_GameThread

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 540 · function

```
void FNiagaraRendererGeometryCache::OnSystemComplete_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

Передаёт управление ResetComponentPool с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает ResetComponentPool(true)
```

<a id="sym-635483"></a>

## FNiagaraRendererGeometryCache::ResetComponentPool

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NiagaraRendererGeometryCache.cpp, строка 545 · function

```
void FNiagaraRendererGeometryCache::ResetComponentPool(bool bResetOwner)
```

AST · строки 545–565

```
547 Перебор — for (FComponentPoolEntry& PoolEntry : ComponentPool)
549   Если (PoolEntry.Component.IsValid())
551     Вызывает IGeometryCacheStreamingManager::Get().RemoveStreamingComponent(PoolEntry.Component.Get())
552     Вызывает PoolEntry.Component->DestroyComponent()
555 Вызывает ComponentPool.SetNum(0, EAllowShrinking::No)
557 Если (bResetOwner)
559   Если (AActor* OwnerActor = SpawnedOwner.Get())
561     Вызывает SpawnedOwner.Reset()
562     Вызывает OwnerActor->Destroy()
```

<a id="sym-635484"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogGeoCaStreamingNormalCompression)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-635485"></a>

## FNormalCoderSmith::FNormalCoderSmith

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 7 · function

```
FNormalCoderSmith::FNormalCoderSmith()
```

AST · строки 7–18

```
10 Записывает в NPhiValue значение 120
11 Объявляет — float MaximumErrorDegrees = 1.1f;
13 Объявляет — float MaximumError = MaximumErrorDegrees * PI / 180.0f;
14 Вызывает GenerateNThetaTable(NPhiValue, MaximumError, NThetaTable)
16 Вызывает MoveFrameEncoded.SetIdentity()
17 Вызывает MoveFrameDecoded.SetIdentity()
```

<a id="sym-635486"></a>

## FNormalCoderSmith::GenerateNThetaTable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 20 · function

```
void FNormalCoderSmith::GenerateNThetaTable(int32 NPhi,float MaxError,TArray<int32> & NTheta)
```

AST · строки 20–36

```
23 Вызывает NThetaTable.SetNumUninitialized(NPhiValue)
25 Объявляет — int32 TotalPoints = 0;
26 Цикл — for (int32 IndexJ = 0; IndexJ < NPhi; ++IndexJ) // Loop over every bin for Phi
28   Записывает в NTheta[IndexJ] значение CalcNTheta(IndexJ, MaxError)
29   Обновляет TotalPoints операцией += с NTheta[IndexJ]
34 Объявляет — bool bEveryEntryIsOne = (TotalPoints == NPhi);
35 Вызывает check(!bEveryEntryIsOne)
```

<a id="sym-635487"></a>

## FNormalCoderSmith::GetTotalBinCount

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 38 · function

```
int32 FNormalCoderSmith::GetTotalBinCount() const
```

AST · строки 38–48

```
42 Объявляет — int32 TotalPoints = 0;
43 Цикл — for (int32 IndexJ = 0; IndexJ < NPhiValue; ++IndexJ)
45   Обновляет TotalPoints операцией += с NThetaTable[IndexJ]
47 Возвращает TotalPoints
```

<a id="sym-635488"></a>

## FNormalCoderSmith::CalcNTheta

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 50 · function

```
int32 FNormalCoderSmith::CalcNTheta(int32 JIndex,float MaxError)
```

AST · строки 50–70

```
53 Объявляет — float Phi = static_cast<float>(JIndex) * PI / static_cast<float>(NPhiValue - 1);
54 Объявляет — float Numerator = FMath::Cos(MaxError) - FMath::Cos(Phi) * FMath::Cos(Phi + PI / static_cast<float>(2 * (NPhiValue - 1)));
55 Объявляет — float Denominator = FMath::Sin(Phi) * FMath::Sin(Phi + PI / static_cast<float>(2 * (NPhiValue - 1)));
57 Если (Denominator == 0.0f)
59   Возвращает 1
62 Объявляет — float Acos = FMath::Acos(Numerator / Denominator);
63 Если (Acos != Acos)
65   Возвращает 1
68 Объявляет — int32 NTheta = FMath::CeilToInt(PI / Acos);
69 Возвращает NTheta
```

<a id="sym-635489"></a>

## FNormalCoderSmith::Encode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 72 · function

```
FNormalCoderSmith::FEncodedNormal FNormalCoderSmith::Encode(const FVector & Value)
```

AST · строки 72–96

```
74 Объявляет — FVector Moved = MoveFrameEncode(Value);
75 Объявляет — FSphericalCoordinates Spherical = VectorToSpherical(Moved);
77 Объявляет — int32 JIndex = 0;
78 Объявляет — int32 KIndex = 0;
81 Записывает в JIndex значение FMath::RoundToInt(Spherical.Phi * static_cast<float>(NPhiValue - 1) / PI)
82 Объявляет — int32 NTheta = GetNtheta(JIndex);
83 Записывает в KIndex значение PositiveModulo(FMath::RoundToInt(Spherical.Theta * static_cast<float>(NTheta) / (2 * PI)), NTheta)
86 Объявляет — FSphericalCoordinates DecodedDelta;
87 Записывает в DecodedDelta.Phi значение static_cast<float>(JIndex) * PI / static_cast<float>(NPhiValue - 1)
88 Записывает в DecodedDelta.Theta значение static_cast<float>(KIndex) * 2 * PI / static_cast<float>(NTheta)
91 Объявляет — FVector DecodedDeltaVector = SphericalToVector(DecodedDelta);
92 Объявляет — FVector DecodedVector = UnmoveFrame(DecodedDeltaVector, MoveFrameEncoded);
95 Возвращает FEncodedNormal(JIndex, KIndex)
```

<a id="sym-635490"></a>

## FNormalCoderSmith::Decode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 98 · function

```
FVector FNormalCoderSmith::Decode(const FEncodedNormal & Value)
```

AST · строки 98–111

```
101 Объявляет — FSphericalCoordinates DecodedDelta;
102 Записывает в DecodedDelta.Phi значение static_cast<float>(Value.JIndex) * PI / static_cast<float>(NPhiValue - 1)
103 Объявляет — int32 NTheta = GetNtheta(Value.JIndex);
104 Записывает в DecodedDelta.Theta значение static_cast<float>(Value.KIndex) * 2 * PI / static_cast<float>(NTheta)
107 Объявляет — FVector DecodedDeltaVector = SphericalToVector(DecodedDelta);
108 Объявляет — FVector DecodedVector = UnmoveFrame(DecodedDeltaVector, MoveFrameDecoded);
110 Возвращает DecodedVector
```

<a id="sym-635491"></a>

## FNormalCoderSmith::VectorToSpherical

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 114 · function

```
FNormalCoderSmith::FSphericalCoordinates FNormalCoderSmith::VectorToSpherical(const FVector & Vector)
```

AST · строки 114–120

```
116 Объявляет — FVector NormalizedVector = Vector;
117 Вызывает NormalizedVector.Normalize()
118 Объявляет — FVector2D UESpherical = NormalizedVector.UnitCartesianToSpherical();
119 Возвращает FNormalCoderSmith::FSphericalCoordinates(static_cast<float>(UESpherical.X), static_cast<float>(UESpherical.Y))
```

<a id="sym-635492"></a>

## FNormalCoderSmith::SphericalToVector

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 123 · function

```
FVector FNormalCoderSmith::SphericalToVector(const FNormalCoderSmith::FSphericalCoordinates & Spherical)
```

AST · строки 123–127

```
125 Объявляет — FVector2D UESpherical(Spherical.Phi, Spherical.Theta);
126 Возвращает UESpherical.SphericalToUnitCartesian()
```

<a id="sym-635493"></a>

## FNormalCoderSmith::MoveFrameEncode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 129 · function

```
FVector FNormalCoderSmith::MoveFrameEncode(const FVector & Value)
```

AST · строки 129–132

```
131 Возвращает MoveFrameEncoded.GetTransposed().TransformVector(Value)
```

<a id="sym-635494"></a>

## FNormalCoderSmith::GetMatrixColumn

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 134 · function

```
FVector FNormalCoderSmith::GetMatrixColumn(FMatrix & Matrix,int32 Column)
```

Возвращает результат FVector с аргументами Matrix.M[Column][0], Matrix.M[Column][1], Matrix.M[Column][2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–138

```
137 Возвращает FVector(Matrix.M[Column][0], Matrix.M[Column][1], Matrix.M[Column][2])
```

<a id="sym-635495"></a>

## FNormalCoderSmith::SetMatrixColumn

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 140 · function

```
void FNormalCoderSmith::SetMatrixColumn(FMatrix & Matrix,int32 Column,const FVector & Value)
```

AST · строки 140–146

```
143 Записывает в Matrix.M[Column][0] значение Value.X
144 Записывает в Matrix.M[Column][1] значение Value.Y
145 Записывает в Matrix.M[Column][2] значение Value.Z
```

<a id="sym-635496"></a>

## FNormalCoderSmith::UnmoveFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 148 · function

```
FVector FNormalCoderSmith::UnmoveFrame(const FVector & Moved,FMatrix & TransformMatrix)
```

AST · строки 148–167

```
151 Объявляет — FVector Result = TransformMatrix.TransformVector(Moved);
153 Объявляет — FVector Column1;
154 Объявляет — FVector Column2;
155 Объявляет — FVector Column3;
159 Вызывает UpdateRotationMatrix(Result, Column1, Column2, Column3)
162 Вызывает SetMatrixColumn(TransformMatrix, 0, Column1)
163 Вызывает SetMatrixColumn(TransformMatrix, 1, Column2)
164 Вызывает SetMatrixColumn(TransformMatrix, 2, Column3)
166 Возвращает Result
```

<a id="sym-635497"></a>

## FNormalCoderSmith::UpdateRotationMatrix

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 169 · function

```
void FNormalCoderSmith::UpdateRotationMatrix(const FVector & UnmovedVector,FVector & ColumnX,FVector & ColumnY,FVector & ColumnZ)
```

AST · строки 169–192

```
174 Если (UnmovedVector == FVector(0.0f, 0.0f, 1.0f))
176   Записывает в ColumnX значение FVector(1.0f, 0.0f, 0.0f)
177   Записывает в ColumnY значение FVector(0.0f, 1.0f, 0.0f)
178   Записывает в ColumnZ значение FVector(0.0f, 0.0f, 1.0f)
179   Завершает вызов без значения
184 Объявляет — float SizeTerm = static_cast<float>(1.0f / (UnmovedVector.Y * UnmovedVector.Y + UnmovedVector.X * UnmovedVector.X));
185 Объявляет — float X = static_cast<float>(UnmovedVector.Y * UnmovedVector.Y * SizeTerm * (1.0f - UnmovedVector.Z) + UnmovedVector.Z);
186 Объявляет — float Y = static_cast<float>((UnmovedVector.Y * -UnmovedVector.X) * SizeTerm * (1.0f - UnmovedVector.Z));
187 Объявляет — float Z = static_cast<float>(-UnmovedVector.X);
189 Записывает в ColumnZ значение UnmovedVector
190 Записывает в ColumnX значение FVector(X, Y, Z)
191 Записывает в ColumnY значение FVector::CrossProduct(ColumnZ, ColumnX)
```

<a id="sym-635498"></a>

## FNormalCoderSmithTest::Denormalize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 194 · function

```
int32 FNormalCoderSmithTest::Denormalize(float Value)
```

AST · строки 194–198

```
197 Возвращает static_cast<int32>((Value + 1) * 0.5f * 255.0f)
```

<a id="sym-635499"></a>

## FNormalCoderSmithTest::Denormalize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 200 · function

```
FIntVector FNormalCoderSmithTest::Denormalize(const FVector & Value)
```

AST · строки 200–204

```
203 Возвращает FIntVector(Denormalize(static_cast<float>(Value.X)), Denormalize(static_cast<float>(Value.Y)), Denormalize(static_cast<float>(Value.Z)))
```

<a id="sym-635500"></a>

## FNormalCoderSmithTest::Test

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.cpp, строка 206 · function

```
void FNormalCoderSmithTest::Test()
```

AST · строки 206–258

```
209 Объявляет — FNormalCoderSmith Coder;
210 Объявляет — FIntVector MaximumDifference(0, 0, 0);
211 Объявляет — FVector MaximumDifferenceSpherical(0, 0, 0);
213 Объявляет — const float Step = 0.01f;
215 Цикл — for (float Theta = 0.0f; Theta < 2 * PI; Theta += Step)
217   Цикл — for (float Phi = 0.0f; Phi < PI / 2; Phi += Step)
219     Объявляет — FVector Input = FNormalCoderSmith::SphericalToVector(FNormalCoderSmith::FSphericalCoordinates(Phi, Theta));
222     Объявляет — FNormalCoderSmith::FEncodedNormal Encoded = Coder.Encode(Input);
223     Объявляет — FVector Decoded = Coder.Decode(Encoded);
226     Объявляет — FVector Difference = Decoded - Input;
227     Объявляет — FIntVector ByteDifference = Denormalize(Decoded) - Denormalize(Input);
230     Записывает в MaximumDifference.X значение FMath::Max(MaximumDifference.X, FMath::Abs(ByteDifference.X))
231     Записывает в MaximumDifference.Y значение FMath::Max(MaximumDifference.Y, FMath::Abs(ByteDifference.Y))
232     Записывает в MaximumDifference.Z значение FMath::Max(MaximumDifference.Z, FMath::Abs(ByteDifference.Z))
235     Объявляет — FNormalCoderSmith::FSphericalCoordinates InputSpherical = FNormalCoderSmith::VectorToSpherical(Input);
236     Объявляет — FNormalCoderSmith::FSphericalCoordinates DecodedSpherical = FNormalCoderSmith::VectorToSpherical(Decoded);
237     Объявляет — FVector SphericalDifference = FVector(InputSpherical.Theta - DecodedSpherical.Theta, InputSpherical.Phi - DecodedSpherical.Phi, 0);
240     Записывает в MaximumDifferenceSpherical.X значение FMath::Max(MaximumDifferenceSpherical.X, FMath::Abs(SphericalDifference.X))
241     Записывает в MaximumDifferenceSpherical.Y значение FMath::Max(MaximumDifferenceSpherical.Y, FMath::Abs(SphericalDifference.Y))
243     Вызывает UE_LOGF(LogGeoCaStreamingNormalCompression, Log, "Input: (%i, %i, %i), Encoded: (%i, %i), Decoded: (%i, %i, %i), Difference: (%i, %i, %i)\n", Denormalize(static_cast<float>(Input.X)), Denormalize(static_cast<float>(Input.Y)), Denormalize(static_cast<float>(Input.Z)), Encoded.JIndex, Encoded.KIndex, Denormalize(static_cast<float>(Decoded.X)), Denormalize(static_cast<float>(Decoded.Y)), Denormalize(static_cast<float>(Decoded.Z)), ByteDifference.X, ByteDifference.Y, ByteDifference.Z)
256 Вызывает UE_LOGF(LogGeoCaStreamingNormalCompression, Log, "Maximum difference: (%i, %i, %i)\n", MaximumDifference.X, MaximumDifference.Y, MaximumDifference.Z)
257 Вызывает UE_LOGF(LogGeoCaStreamingNormalCompression, Log, "Maximum difference spherical (theta, phi): (%.2f, %.2f)\n", MaximumDifferenceSpherical.X, MaximumDifferenceSpherical.Y)
```

<a id="sym-635501"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 5 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeoCaStreamingNormalCompression,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-635502"></a>

## FNormalCoderSmith::FEncodedNormal::FEncodedNormal

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 37 · function

```
FNormalCoderSmith::FEncodedNormal::FEncodedNormal(int32 SetJIndex,int32 SetKIndex)
```

AST · строки 37–39

```
37 Инициализирует — : JIndex(SetJIndex), KIndex(SetKIndex)
38 Пустое тело функции.
```

<a id="sym-635503"></a>

## FNormalCoderSmith::FSphericalCoordinates::FSphericalCoordinates

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 48 · function

```
FNormalCoderSmith::FSphericalCoordinates::FSphericalCoordinates()
```

AST · строки 48–50

```
48 Инициализирует — : Phi(0.0f), Theta(0.0f)
49 Пустое тело функции.
```

<a id="sym-635504"></a>

## FNormalCoderSmith::FSphericalCoordinates::FSphericalCoordinates

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 52 · function

```
FNormalCoderSmith::FSphericalCoordinates::FSphericalCoordinates(float SetPhi,float SetTheta)
```

AST · строки 52–54

```
52 Инициализирует — : Phi(SetPhi), Theta(SetTheta)
53 Пустое тело функции.
```

<a id="sym-635505"></a>

## FNormalCoderSmith::FNormalCoderSmith

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 57 · prototype

```
FNormalCoderSmith::FNormalCoderSmith()
```

[Разбор связанной реализации](symbols-0636.md#sym-635485)

<a id="sym-635506"></a>

## FNormalCoderSmith::Encode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 60 · prototype

```
FEncodedNormal FNormalCoderSmith::Encode(const FVector & Value)
```

[Разбор связанной реализации](symbols-0636.md#sym-635489)

Комментарий исходника

```
Encode a vector
```

<a id="sym-635507"></a>

## FNormalCoderSmith::Decode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 63 · prototype

```
FVector FNormalCoderSmith::Decode(const FEncodedNormal & Value)
```

[Разбор связанной реализации](symbols-0636.md#sym-635490)

Комментарий исходника

```
Decode a vector
```

<a id="sym-635508"></a>

## FNormalCoderSmith::VectorToSpherical

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 66 · prototype

```
FSphericalCoordinates FNormalCoderSmith::VectorToSpherical(const FVector & Vector)
```

[Разбор связанной реализации](symbols-0636.md#sym-635491)

Комментарий исходника

```
Convert from Cartesian vectors to spherical coordinates
```

<a id="sym-635509"></a>

## FNormalCoderSmith::SphericalToVector

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 68 · prototype

```
FVector FNormalCoderSmith::SphericalToVector(const FSphericalCoordinates & Spherical)
```

Комментарий исходника

```
Convert from spherical coordinates to Cartesian vectors
```

<a id="sym-635510"></a>

## FNormalCoderSmith::GenerateNThetaTable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 72 · prototype

```
void FNormalCoderSmith::GenerateNThetaTable(int32 NPhi,float MaxError,TArray<int32> & NTheta)
```

[Разбор связанной реализации](symbols-0636.md#sym-635486)

Комментарий исходника

```
Generate our table of NThetas. The lower the MaxError, the higher the values in the NTheta table, i.e., the number of bins
```

<a id="sym-635511"></a>

## FNormalCoderSmith::CalcNTheta

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 74 · prototype

```
int32 FNormalCoderSmith::CalcNTheta(int32 JIndex,float MaxError)
```

[Разбор связанной реализации](symbols-0636.md#sym-635488)

Комментарий исходника

```
Calculates a NTheta (number of azimuth bins) for a specific polar index
```

<a id="sym-635512"></a>

## FNormalCoderSmith::GetTotalBinCount

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 76 · prototype

```
int32 FNormalCoderSmith::GetTotalBinCount() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635487)

Комментарий исходника

```
The total amount of bins the sphere is split into, i.e., number of possible (J,K) combinations
```

<a id="sym-635513"></a>

## FNormalCoderSmith::GetNtheta

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 79 · function

```
int32 FNormalCoderSmith::GetNtheta(int32 IndexJ)
```

Возвращает результат индексирования NThetaTable значением IndexJ. Проверка допустимости индекса внутри оператора [] зависит от типа NThetaTable.

AST · строки 79–82

```
81 Возвращает NThetaTable[IndexJ]
```

<a id="sym-635514"></a>

## FNormalCoderSmith::MoveFrameEncode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 85 · prototype

```
FVector FNormalCoderSmith::MoveFrameEncode(const FVector & Value)
```

[Разбор связанной реализации](symbols-0636.md#sym-635493)

Комментарий исходника

```
Transforms a vector from its absolute position to its relative position to the previously-seen vector
```

<a id="sym-635515"></a>

## FNormalCoderSmith::UnmoveFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 87 · prototype

```
FVector FNormalCoderSmith::UnmoveFrame(const FVector & Moved,FMatrix & TransformMatrix)
```

[Разбор связанной реализации](symbols-0636.md#sym-635496)

Комментарий исходника

```
Transforms a relative vector back to its absolute position
```

<a id="sym-635516"></a>

## FNormalCoderSmith::UpdateRotationMatrix

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 89 · prototype

```
void FNormalCoderSmith::UpdateRotationMatrix(const FVector & UnmovedVector,FVector & ColumnX,FVector & ColumnY,FVector & ColumnZ)
```

[Разбор связанной реализации](symbols-0636.md#sym-635497)

Комментарий исходника

```
Update our absolute-relative transformation matrix
```

<a id="sym-635517"></a>

## FNormalCoderSmith::PositiveModulo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 92 · function

```
int32 FNormalCoderSmith::PositiveModulo(int32 i,int32 n)
```

AST · строки 92–95

```
94 Возвращает (i % n + n) % n
```

<a id="sym-635518"></a>

## FNormalCoderSmith::GetMatrixColumn

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 98 · prototype

```
FVector FNormalCoderSmith::GetMatrixColumn(FMatrix & Matrix,int32 Column)
```

[Разбор связанной реализации](symbols-0636.md#sym-635494)

Комментарий исходника

```
Helpers to get our column vectors in our matrix. These can probably be replaced by UnrealEngine-specific operations.
```

<a id="sym-635519"></a>

## FNormalCoderSmith::SetMatrixColumn

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 99 · prototype

```
void FNormalCoderSmith::SetMatrixColumn(FMatrix & Matrix,int32 Column,const FVector & Value)
```

[Разбор связанной реализации](symbols-0636.md#sym-635495)

<a id="sym-635520"></a>

## FNormalCoderSmithTest::Test

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 106 · prototype

```
void FNormalCoderSmithTest::Test()
```

[Разбор связанной реализации](symbols-0636.md#sym-635500)

<a id="sym-635521"></a>

## FNormalCoderSmithTest::Denormalize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 109 · prototype

```
int32 FNormalCoderSmithTest::Denormalize(float Value)
```

[Разбор связанной реализации](symbols-0636.md#sym-635498)

<a id="sym-635522"></a>

## FNormalCoderSmithTest::Denormalize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/NormalCompression.h, строка 110 · prototype

```
FIntVector FNormalCoderSmithTest::Denormalize(const FVector & Value)
```

[Разбор связанной реализации](symbols-0636.md#sym-635499)

<a id="sym-635523"></a>

## FRingBuffer::FRingBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 14 · function

```
FRingBuffer::FRingBuffer(uint32 Capacity)
```

AST · строки 14–17

```
14 Инициализирует — : Top(0), Count(0)
16 Вызывает Buffer.AddDefaulted(Capacity)
```

<a id="sym-635524"></a>

## FRingBuffer::FRingBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 19 · function

```
FRingBuffer::FRingBuffer(uint32 Capacity,const T & DefaultValue)
```

AST · строки 19–22

```
19 Инициализирует — : Top(0), Count(0)
21 Вызывает Buffer.Init(DefaultValue, Capacity)
```

<a id="sym-635525"></a>

## FRingBuffer::Push

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 27 · function

```
void FRingBuffer::Push(const T & value)
```

AST · строки 27–32

```
29 Записывает в Count значение (Count + 1) % Capacity()
30 Записывает в Top значение (Top + Capacity() - 1) % Capacity()
31 Записывает в Buffer[Top] значение value
```

<a id="sym-635526"></a>

## FRingBuffer::Peek

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 37 · function

```
const T & FRingBuffer::Peek(uint32 Index) const
```

Границы Ctags · строки 37–44

```
39 Если (Index >= Capacity())
41   Записывает в Index значение Capacity() - 1
43 Возвращает Buffer[(Top + Index) % Capacity()]
```

<a id="sym-635527"></a>

## FRingBuffer::operator []

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 49 · function

```
const T & FRingBuffer::operator [](uint32 index) const
```

Возвращает результат Peek с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает Peek(index)
```

<a id="sym-635528"></a>

## FRingBuffer::Capacity

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 57 · function

```
uint32 FRingBuffer::Capacity() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Buffer.Num()
```

<a id="sym-635529"></a>

## FRingBuffer::Num

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/RingBuffer.h, строка 65 · function

```
uint32 FRingBuffer::Num() const
```

AST · строки 65–68

```
67 Возвращает Count
```

<a id="sym-635530"></a>

## FStreamingGeometryCacheData::FStreamingGeometryCacheData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 24 · function

```
FStreamingGeometryCacheData::FStreamingGeometryCacheData(UGeometryCacheTrackStreamable * InTrack)
```

AST · строки 24–27

```
25 Инициализирует — : Track(InTrack)
26 Пустое тело функции.
```

<a id="sym-635531"></a>

## FStreamingGeometryCacheData::~FStreamingGeometryCacheData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 29 · function

```
FStreamingGeometryCacheData::~FStreamingGeometryCacheData()
```

AST · строки 29–46

```
31 Вызывает check(IsInGameThread())
34 Вызывает FlushRenderingCommands()
37 Вызывает BlockTillAllRequestsFinished()
38 Вызывает check(ChunksRequested.Num() == 0)
41 Цикл — for (auto Iter = Chunks.CreateIterator(); Iter; ++Iter)
43   Вызывает RemoveResidentChunk(Iter.Value())
45 Вызывает Chunks.Empty()
```

<a id="sym-635532"></a>

## FStreamingGeometryCacheData::ResetNeededChunks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 48 · function

```
void FStreamingGeometryCacheData::ResetNeededChunks()
```

Передаёт управление ChunksNeeded.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ChunksNeeded.Empty()
```

<a id="sym-635533"></a>

## FStreamingGeometryCacheData::AddNeededChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 53 · function

```
void FStreamingGeometryCacheData::AddNeededChunk(uint32 ChunkIndex)
```

Передаёт управление ChunksNeeded.AddUnique с аргументами ChunkIndex. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ChunksNeeded.AddUnique(ChunkIndex)
```

<a id="sym-635534"></a>

## FStreamingGeometryCacheData::AddResidentChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 58 · function

```
FResidentChunk & FStreamingGeometryCacheData::AddResidentChunk(int32 ChunkId,const FStreamedGeometryCacheChunk & ChunkInfo)
```

Границы Ctags · строки 58–66

```
60 Объявляет — FResidentChunk& result = Chunks.Add(ChunkId);
61 Записывает в result.Refcount значение 0
62 Записывает в result.Memory значение nullptr
63 Записывает в result.DataSize значение ChunkInfo.DataSize
64 Записывает в result.IORequest значение nullptr
65 Возвращает result
```

<a id="sym-635535"></a>

## FStreamingGeometryCacheData::RemoveResidentChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 68 · function

```
void FStreamingGeometryCacheData::RemoveResidentChunk(FResidentChunk & LoadedChunk)
```

AST · строки 68–84

```
70 Вызывает checkf(LoadedChunk.Refcount == 0, TEXT("Tried to remove a chunk wich was still mapped. Make sure there is an unmap for every map."))
71 Вызывает checkf(LoadedChunk.IORequest == nullptr, TEXT("RemoveResidentChunk was called on a chunk which hasn't been processed by ProcessCompletedChunks yet."))
74 Если (LoadedChunk.Memory != NULL)
76   Вызывает DEC_MEMORY_STAT_BY(STAT_ChunkDataResident, LoadedChunk.DataSize)
77   Вызывает FMemory::Free(LoadedChunk.Memory)
80 Записывает в LoadedChunk.Memory значение nullptr
81 Записывает в LoadedChunk.IORequest значение nullptr
82 Записывает в LoadedChunk.DataSize значение 0
83 Записывает в LoadedChunk.Refcount значение 0
```

<a id="sym-635536"></a>

## FStreamingGeometryCacheData::OnAsyncReadComplete

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 89 · function

```
void FStreamingGeometryCacheData::OnAsyncReadComplete(int32 LoadedChunkIndex,IBulkDataIORequest * ReadRequest)
```

AST · строки 89–106

```
105 Вызывает CompletedChunks.Enqueue(FCompletedChunk(LoadedChunkIndex, ReadRequest))
```

<a id="sym-635537"></a>

## FStreamingGeometryCacheData::PrefetchData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 112 · function

```
void FStreamingGeometryCacheData::PrefetchData(UGeometryCacheComponent * Component)
```

AST с фрагментами · строки 112–177

```
114 Вызывает SCOPE_CYCLE_COUNTER(STAT_PrefetchData)
116 Объявляет — FScopeLock Lock(&CriticalSection);
117 Вызывает check(IsInGameThread())
119 Объявляет — float RequestStartTime = Component->GetAnimationTime();
122 Объявляет — float RequestEndTime = RequestStartTime + Component->GetPlaybackDirection() * CVarPrefetchSeconds.GetValueOnGameThread();
123 Если (RequestStartTime > RequestEndTime)
125   Объявляет — float tmp = RequestEndTime;
126   Записывает в RequestEndTime значение RequestStartTime
127   Записывает в RequestStartTime значение tmp
130 Объявляет — TArray<int32> NewChunksNeeded;
131 Вызывает Track->GetChunksForTimeRange(RequestStartTime, RequestEndTime, Component->IsLooping(), NewChunksNeeded)
133 Перебор — for (int32 ChunkId : NewChunksNeeded)
135   Вызывает ChunksNeeded.AddUnique(ChunkId)
138 Перебор — for (int32 ChunkId : NewChunksNeeded)
142   Вызывает ProcessCompletedChunks()
145   Если (ChunksAvailable.Contains(ChunkId))
147     Переходит к следующей итерации — continue;
151   Если (ChunksEvicted.Contains(ChunkId))
153     Вызывает ChunksEvicted.Remove(ChunkId)
154     Вызывает ChunksAvailable.Add(ChunkId)
155     Переходит к следующей итерации — continue;
160   Если (ChunksRequested.Contains(ChunkId))
162     Вызывает ChunksRequested.Remove(ChunkId)
167   Объявляет — FStreamedGeometryCacheChunk& Chunk = Track->GetChunk(ChunkId);
168   Вызывает check(Chunk.BulkData.GetBulkDataSize() > 0)
169   Вызывает check(Chunk.BulkData.GetBulkDataSize() == Chunk.DataSize)
170   Объявляет — FResidentChunk &ResidentChunk = AddResidentChunk(ChunkId, Chunk);
171   Записывает в ResidentChunk.Memory значение static_cast<uint8*>(FMemory::Malloc(Chunk.DataSize))
172   Вызывает INC_MEMORY_STAT_BY(STAT_ChunkDataResident, Chunk.DataSize)
173   Вызывает INC_MEMORY_STAT_BY(STAT_ChunkDataStreamed, Chunk.DataSize)
174   Вызывает Chunk.BulkData.GetCopy((void**)&ResidentChunk.Memory,true)
175   Вызывает ChunksAvailable.Add(ChunkId)
```

<a id="sym-635538"></a>

## FStreamingGeometryCacheData::UpdateStreamingStatus

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 179 · function

```
void FStreamingGeometryCacheData::UpdateStreamingStatus()
```

AST · строки 179–288

```
181 Объявляет — FScopeLock Lock(&CriticalSection);
184 Перебор — for (int32 NeededIndex : ChunksNeeded)
186   Если (!ChunksAvailable.Contains(NeededIndex))
189     Если (ChunksEvicted.Contains(NeededIndex))
191       Вызывает ChunksEvicted.Remove(NeededIndex)
192       Вызывает ChunksAvailable.Add(NeededIndex)
193       Переходит к следующей итерации — continue;
197     Если (!ChunksRequested.Contains(NeededIndex))
199       Объявляет — FStreamedGeometryCacheChunk& Chunk = Track->GetChunk(NeededIndex);
202       Если (Chunk.BulkData.IsBulkDataLoaded())
204         Объявляет — FResidentChunk &ResidentChunk = AddResidentChunk(NeededIndex, Chunk);
205         Вызывает check(Chunk.BulkData.GetBulkDataSize() == Chunk.DataSize)
206         Записывает в ResidentChunk.Memory значение FMemory::Malloc(Chunk.DataSize)
207         Вызывает INC_MEMORY_STAT_BY(STAT_ChunkDataResident, Chunk.DataSize)
208         Объявляет — const void *P = Chunk.BulkData.LockReadOnly();
209         Вызывает FMemory::Memcpy(ResidentChunk.Memory, P, Chunk.DataSize)
210         Вызывает Chunk.BulkData.Unlock()
211         Вызывает ChunksAvailable.Add(NeededIndex)
212         Переходит к следующей итерации — continue;
215       Вызывает checkf(Chunk.BulkData.CanLoadFromDisk(), TEXT("Bulk data is not loaded and cannot be loaded from disk!"))
216       Вызывает check(!Chunk.BulkData.IsStoredCompressedOnDisk())
218       Объявляет — FResidentChunk &ResidentChunk = AddResidentChunk(NeededIndex, Chunk);
221       Объявляет — EAsyncIOPriorityAndFlags AsyncIOPriority = AIOP_BelowNormal;
224       Вызывает check(Chunk.BulkData.GetBulkDataSize() == ResidentChunk.DataSize)
226       Объявляет — FBulkDataIORequestCallBack AsyncFileCallBack = [this, NeededIndex](bool bWasCancelled, IBulkDataIORequest* Req) { this->OnAsyncReadComplete(NeededIndex, Req); };
231       Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("GeometryCache")
232       Записывает в ResidentChunk.IORequest значение Chunk.BulkData.CreateStreamingRequest(AsyncIOPriority, &AsyncFileCallBack, nullptr)
233       Если (!ResidentChunk.IORequest)
235         Вызывает UE_LOGF(LogGeoCaStreaming, Error, "Geometry cache streaming read request failed.")
236         Завершает вызов без значения
240       Вызывает ChunksRequested.Add(NeededIndex)
241       Вызывает INC_DWORD_STAT(STAT_OutstandingRequests)
249 Вызывает ProcessCompletedChunks()
252 Цикл — for (int32 ChunkId = ChunksAvailable.Num() - 1; ChunkId >= 0; ChunkId--)
254   Если (!ChunksNeeded.Contains(ChunksAvailable[ChunkId]))
256     Вызывает ChunksEvicted.AddUnique(ChunksAvailable[ChunkId])
257     Вызывает ChunksAvailable.RemoveAt(ChunkId)
263 Цикл — for (int32 ChunkId = ChunksEvicted.Num() - 1; ChunkId >= 0; ChunkId--)
265   Объявляет — FResidentChunk &ResidentChunk = Chunks[ChunksEvicted[ChunkId]];
266   Если (ResidentChunk.Refcount == 0)
268     Вызывает RemoveResidentChunk(ResidentChunk)
269     Вызывает ChunksEvicted.RemoveAt(ChunkId)
274 Объявляет — TSet<IBulkDataIORequest*> ReadyForDeletion;
275 Перебор — for (IBulkDataIORequest* ReadRequest : DelayedDeleteReadRequests)
277   Если (ReadRequest->PollCompletion())
279     Вызывает ReadyForDeletion.Add(ReadRequest)
283 Перебор — for (IBulkDataIORequest* ReadRequest : ReadyForDeletion)
285   Вызывает DelayedDeleteReadRequests.Remove(ReadRequest)
286   Операция — delete ReadRequest
```

<a id="sym-635539"></a>

## FStreamingGeometryCacheData::UpdateStreamingStatus::__anonce9bb2660102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 227 · function

```
FStreamingGeometryCacheData::UpdateStreamingStatus::__anonce9bb2660102(bool bWasCancelled, IBulkDataIORequest* Req)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this, NeededIndex]
228 Вызывает this->OnAsyncReadComplete(NeededIndex, Req)
```

<a id="sym-635540"></a>

## FStreamingGeometryCacheData::BlockTillAllRequestsFinished

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 290 · function

```
bool FStreamingGeometryCacheData::BlockTillAllRequestsFinished(float TimeLimit)
```

AST · строки 290–325

```
292 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FGeoCaStreaming_BlockTillAllRequestsFinished)
293 Объявляет — FScopeLock Lock(&CriticalSection);
295 Если (TimeLimit == 0.0f)
297   Цикл — for (auto Iter = Chunks.CreateIterator(); Iter; ++Iter)
299     Если (Iter.Value().IORequest)
301       Вызывает Iter.Value().IORequest->WaitCompletion()
302       Вызывает ProcessCompletedChunks()
306 Иначе
308   Объявляет — double EndTime = FPlatformTime::Seconds() + TimeLimit;
309   Цикл — for (auto Iter = Chunks.CreateIterator(); Iter; ++Iter)
311     Если (Iter.Value().IORequest)
313       Объявляет — float ThisTimeLimit = static_cast<float>(EndTime - FPlatformTime::Seconds());
314       Если (ThisTimeLimit < .001f || // one ms is the granularity of the platform event system !Iter.Value().IORequest->WaitCompletion(ThisTimeLimit))
317         Возвращает false
319       Вызывает ProcessCompletedChunks()
324 Возвращает true
```

<a id="sym-635541"></a>

## FStreamingGeometryCacheData::ProcessCompletedChunks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 327 · function

```
void FStreamingGeometryCacheData::ProcessCompletedChunks()
```

AST · строки 327–387

```
330 Если (!IsInGameThread() && !IsInRenderingThread())
332   Завершает вызов без значения
335 Объявляет — FCompletedChunk CompletedChunk;
336 Цикл с условием — while (CompletedChunks.Dequeue(CompletedChunk))
338   Объявляет — FResidentChunk* Chunk = Chunks.Find(CompletedChunk.LoadedChunkIndex);
339   Если (!Chunk)
341     Вызывает UE_LOGF(LogGeoCaStreaming, Error, "Got a stray async read request")
342     Завершает вызов без значения
348   Если (Chunk->IORequest != nullptr)
351     Объявляет — uint8* Mem = CompletedChunk.ReadRequest->GetReadResults();
352     Если (Mem)
354       Записывает в Chunk->Memory значение Mem
355       Вызывает ChunksAvailable.Add(CompletedChunk.LoadedChunkIndex)
356       Вызывает ChunksRequested.Remove(CompletedChunk.LoadedChunkIndex)
357       Вызывает DEC_DWORD_STAT(STAT_OutstandingRequests)
358       Вызывает INC_MEMORY_STAT_BY(STAT_ChunkDataResident, Chunk->DataSize)
359       Вызывает INC_MEMORY_STAT_BY(STAT_ChunkDataStreamed, Chunk->DataSize)
360       Вызывает IGeometryCacheStreamingManager::Get().IoBandwidth.Add(Chunk->DataSize)
362     Иначе
364       Вызывает UE_LOGF(LogGeoCaStreaming, Error, "Async loading request failed!")
365       Вызывает ChunksRequested.Remove(CompletedChunk.LoadedChunkIndex)
370     Записывает в Chunk->IORequest значение nullptr
374   Если (CompletedChunk.ReadRequest->PollCompletion())
376     Операция — delete CompletedChunk.ReadRequest
378   Иначе
384     Вызывает DelayedDeleteReadRequests.Add(CompletedChunk.ReadRequest)
```

<a id="sym-635542"></a>

## FStreamingGeometryCacheData::MapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 389 · function

```
const uint8 * FStreamingGeometryCacheData::MapChunk(uint32 ChunkIndex,uint32 * OutChunkSize)
```

AST · строки 389–426

```
391 Объявляет — FScopeLock Lock(&CriticalSection);
394 Вызывает ProcessCompletedChunks()
396 Если (!ChunksAvailable.Contains(ChunkIndex))
398   Если (!ChunksRequested.Contains(ChunkIndex))
400     Если (ChunksEvicted.Contains(ChunkIndex))
402       Вызывает UE_LOGF(LogGeoCaStreaming, Log, "Tried to map an evicted chunk: %i.", ChunkIndex)
404     Иначе
406       Вызывает UE_LOGF(LogGeoCaStreaming, Log, "Tried to map an unavailabe non-requested chunk: %i.", ChunkIndex)
409   Иначе
411     Вызывает UE_LOGF(LogGeoCaStreaming, Log, "Tried to map a chunk (%i) that is still being streamed in.", ChunkIndex)
413   Возвращает nullptr
415 Иначе
417   Объявляет — FResidentChunk *ResidentChunk = Chunks.Find(ChunkIndex);
418   Вызывает check(ResidentChunk)
419   Если (OutChunkSize)
421     Записывает в *OutChunkSize значение ResidentChunk->DataSize
423   Операция — ResidentChunk->Refcount++
424   Возвращает (uint8*)ResidentChunk->Memory
```

<a id="sym-635543"></a>

## FStreamingGeometryCacheData::UnmapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 428 · function

```
void FStreamingGeometryCacheData::UnmapChunk(uint32 ChunkIndex)
```

AST · строки 428–444

```
430 Объявляет — FScopeLock Lock(&CriticalSection);
432 Объявляет — FResidentChunk* ResidentChunk = Chunks.Find(ChunkIndex);
434 Если (ResidentChunk != nullptr )
436   Вызывает checkf(ResidentChunk->Refcount > 0, TEXT("Map/Unmap out of balance. Make sure you unmap once fore every map."))
437   Вызывает checkf(ChunksAvailable.Contains(ChunkIndex) || ChunksEvicted.Contains(ChunkIndex), TEXT("Tried to unmap a chunk in an invalid state."))
438   Операция — ResidentChunk->Refcount--
440 Иначе
442   Вызывает UE_LOGF(LogGeoCaStreaming, Log, "Tried to unmap an unknown chunk.")
```

<a id="sym-635544"></a>

## FStreamingGeometryCacheData::IsStreamingInProgress

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.cpp, строка 446 · function

```
bool FStreamingGeometryCacheData::IsStreamingInProgress()
```

AST · строки 446–450

```
448 Объявляет — FScopeLock Lock(&CriticalSection);
449 Возвращает ChunksRequested.Num() > 0
```

<a id="sym-635545"></a>

## FCompletedChunk::FCompletedChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 34 · function

```
FCompletedChunk::FCompletedChunk()
```

AST · строки 34–34

```
34 Инициализирует — : ReadRequest(nullptr), LoadedChunkIndex(0)
34 Пустое тело функции.
```

<a id="sym-635546"></a>

## FCompletedChunk::FCompletedChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 35 · function

```
FCompletedChunk::FCompletedChunk(int32 SetLoadedChunkIndex,IBulkDataIORequest * SetReadRequest)
```

AST · строки 35–35

```
35 Инициализирует — : ReadRequest(SetReadRequest), LoadedChunkIndex(SetLoadedChunkIndex)
35 Пустое тело функции.
```

<a id="sym-635547"></a>

## FStreamingGeometryCacheData::FStreamingGeometryCacheData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 46 · prototype

```
FStreamingGeometryCacheData::FStreamingGeometryCacheData(UGeometryCacheTrackStreamable * Track)
```

[Разбор связанной реализации](symbols-0636.md#sym-635530)

<a id="sym-635548"></a>

## FStreamingGeometryCacheData::~FStreamingGeometryCacheData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 47 · prototype

```
FStreamingGeometryCacheData::~FStreamingGeometryCacheData()
```

[Разбор связанной реализации](symbols-0636.md#sym-635531)

<a id="sym-635549"></a>

## FStreamingGeometryCacheData::UpdateStreamingStatus

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 49 · prototype

```
void FStreamingGeometryCacheData::UpdateStreamingStatus()
```

[Разбор связанной реализации](symbols-0636.md#sym-635538)

<a id="sym-635550"></a>

## FStreamingGeometryCacheData::MapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 51 · prototype

```
const uint8 * FStreamingGeometryCacheData::MapChunk(uint32 ChunkIndex,uint32 * OutChunkSize=nullptr)
```

[Разбор связанной реализации](symbols-0636.md#sym-635542)

<a id="sym-635551"></a>

## FStreamingGeometryCacheData::UnmapChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 52 · prototype

```
void FStreamingGeometryCacheData::UnmapChunk(uint32 ChunkIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635543)

<a id="sym-635552"></a>

## FStreamingGeometryCacheData::IsStreamingInProgress

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 54 · prototype

```
bool FStreamingGeometryCacheData::IsStreamingInProgress()
```

[Разбор связанной реализации](symbols-0636.md#sym-635544)

<a id="sym-635553"></a>

## FStreamingGeometryCacheData::BlockTillAllRequestsFinished

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 55 · prototype

```
bool FStreamingGeometryCacheData::BlockTillAllRequestsFinished(float TimeLimit=0.0f)
```

[Разбор связанной реализации](symbols-0636.md#sym-635540)

<a id="sym-635554"></a>

## FStreamingGeometryCacheData::PrefetchData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 56 · prototype

```
void FStreamingGeometryCacheData::PrefetchData(UGeometryCacheComponent * Component)
```

[Разбор связанной реализации](symbols-0636.md#sym-635537)

<a id="sym-635555"></a>

## FStreamingGeometryCacheData::ResetNeededChunks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 58 · prototype

```
void FStreamingGeometryCacheData::ResetNeededChunks()
```

[Разбор связанной реализации](symbols-0636.md#sym-635532)

<a id="sym-635556"></a>

## FStreamingGeometryCacheData::AddNeededChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 59 · prototype

```
void FStreamingGeometryCacheData::AddNeededChunk(uint32 ChunkIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635533)

<a id="sym-635557"></a>

## FStreamingGeometryCacheData::AddResidentChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 63 · prototype

```
FResidentChunk & FStreamingGeometryCacheData::AddResidentChunk(int32 ChunkId,const FStreamedGeometryCacheChunk & ChunkInfo)
```

[Разбор связанной реализации](symbols-0636.md#sym-635534)

<a id="sym-635558"></a>

## FStreamingGeometryCacheData::RemoveResidentChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 64 · prototype

```
void FStreamingGeometryCacheData::RemoveResidentChunk(FResidentChunk & LoadedChunk)
```

[Разбор связанной реализации](symbols-0636.md#sym-635535)

<a id="sym-635559"></a>

## FStreamingGeometryCacheData::OnAsyncReadComplete

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 65 · prototype

```
void FStreamingGeometryCacheData::OnAsyncReadComplete(int32 LoadedChunkIndex,IBulkDataIORequest * ReadRequest)
```

[Разбор связанной реализации](symbols-0636.md#sym-635536)

<a id="sym-635560"></a>

## FStreamingGeometryCacheData::ProcessCompletedChunks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/StreamingGeometryCacheData.h, строка 66 · prototype

```
void FStreamingGeometryCacheData::ProcessCompletedChunks()
```

[Разбор связанной реализации](symbols-0636.md#sym-635541)

<a id="sym-635561"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 50 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter(UGeometryCache & OutCache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635180)

Комментарий исходника

```
Construct a new FGeometryCacheConstantTopologyWriter object. This will remove all existing tracks from the cache.
@param OutCache
```

<a id="sym-635562"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 51 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter(UGeometryCache & OutCache,const FConfig & Config)
```

[Разбор связанной реализации](symbols-0636.md#sym-635181)

<a id="sym-635563"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::~FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 52 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::~FGeometryCacheConstantTopologyWriter()
```

[Разбор связанной реализации](symbols-0636.md#sym-635182)

<a id="sym-635564"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 54 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FGeometryCacheConstantTopologyWriter(const FGeometryCacheConstantTopologyWriter &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-635565"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::operator =

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 55 · prototype

```
FGeometryCacheConstantTopologyWriter & UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::operator =(const FGeometryCacheConstantTopologyWriter &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-635566"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::FTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 72 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::FTrackWriter(FGeometryCacheConstantTopologyWriter & InOwner,FName TrackName=FName ())
```

[Разбор связанной реализации](symbols-0636.md#sym-635188)

<a id="sym-635567"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::~FTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 73 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::~FTrackWriter()
```

[Разбор связанной реализации](symbols-0636.md#sym-635189)

<a id="sym-635568"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::FTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 75 · prototype

```
UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::FTrackWriter(const FTrackWriter &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-635569"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::operator =

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 76 · prototype

```
FTrackWriter & UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::operator =(const FTrackWriter &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-635570"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 94 · prototype

```
bool UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose(TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

[Разбор связанной реализации](symbols-0636.md#sym-635190)

Комментарий исходника

```
Move the position data to the cache track and close the TrackWriter. 
Once closed, the track will be added to the geometry cache and the TrackWriter cannot be used anymore.
@param PositionsToMoveFrom Array of positions to move from. 
The size of the array equals to the number of frames. 
The size of each array element equals to the number of vertices. 
The number of vertices must be the same for all frames.
@return true if successfully write data and close the track writer.
```

<a id="sym-635571"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 102 · prototype

```
bool UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose(TArrayView<FFrameData> FramesToMoveFrom)
```

[Разбор связанной реализации](symbols-0636.md#sym-635191)

Комментарий исходника

```
Move the frame data to the cache track and close the TrackWriter.
Similar to WriteAndClose(TArrayView<TArray<FVector3f>> PositionsToMoveFrom), but also supports normals and tangents.
Normals and tangents are optional. If they are not provided, the track will compute them.
Normals and tangents must have the same size as positions.
```

<a id="sym-635572"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 109 · prototype

```
bool UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter::WriteAndClose(TArrayView<FFrameData> FramesToMoveFrom,const TArray<FVisibilitySample> & VisibilitySamples)
```

Комментарий исходника

```
Move the frame data to the cache track and close the TrackWriter.
Similar to WriteAndClose(TArrayView<FFrameData> FramesToMoveFrom), but also supports visibility samples.
Each visibility sample defines the visibility of the track starting from the specified frame to the next visibility sample
```

<a id="sym-635573"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 116 · prototype

```
FTrackWriter & UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddTrackWriter(FName TrackName=FName ())
```

[Разбор связанной реализации](symbols-0636.md#sym-635183)

<a id="sym-635574"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetTrackWriter

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 117 · prototype

```
FTrackWriter & UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetTrackWriter(int32 Index)
```

[Разбор связанной реализации](symbols-0636.md#sym-635184)

<a id="sym-635575"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumTracks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 118 · prototype

```
int32 UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumTracks() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635185)

<a id="sym-635576"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 119 · prototype

```
void UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::AddMaterials(const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

[Разбор связанной реализации](symbols-0636.md#sym-635186)

<a id="sym-635577"></a>

## UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 120 · prototype

```
int32 UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635187)

<a id="sym-635578"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 139 · prototype

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset(FGeometryCacheConstantTopologyWriter & Writer,const USkinnedAsset & Asset)
```

[Разбор связанной реализации](symbols-0636.md#sym-635193)

Комментарий исходника

```
@brief This will create a track writer and fill in the track writer's data (indices, UVs, materials .etc) from the skinned asset.
This only creates one track for the skinned asset. If you want to create multiple tracks based on imported mesh info, checkout AddTrackWriterFromSkinnedAsset() in ChaosClothGenerator.cpp. 
Usage:
	FGeometryCacheConstantTopologyWriter Writer(MyCache);
	int32 Index = AddTrackWriterFromSkinnedAsset(Writer, Asset);
	if (Index != INDEX_NONE)
	{
		Writer.GetTrackWriter(Index).WriteAndClose(PositionsToMoveFrom);
	}
```

<a id="sym-635579"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAssetAndMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 145 · prototype

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAssetAndMaterials(FGeometryCacheConstantTopologyWriter & Writer,const USkinnedAsset & Asset,int32 LODIndex,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

[Разбор связанной реализации](symbols-0636.md#sym-635194)

Комментарий исходника

```
@brief This will create a track writer and fill in the track writer's data (indices, UVs, .etc) from the skinned asset, with the option to specify a set of materials 
which typically come from a specific skeletal mesh component using this skinned asset.
```

<a id="sym-635580"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromStaticMesh

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 160 · prototype

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromStaticMesh(FGeometryCacheConstantTopologyWriter & Writer,const UStaticMesh & Asset)
```

[Разбор связанной реализации](symbols-0636.md#sym-635196)

Комментарий исходника

```
@brief This will create a track writer and fill in the track writer's data (indices, UVs, materials .etc) from the static mesh.
This only creates one track for the static mesh. If you want to create multiple tracks based on imported mesh info, checkout AddTrackWriterFromSkinnedAsset() in ChaosClothGenerator.cpp.
Usage:
@code
	FGeometryCacheConstantTopologyWriter Writer(MyCache);
	int32 Index = AddTrackWriterFromStaticMesh(Writer, Asset);
	if (Index != INDEX_NONE)
	{
		Writer.GetTrackWriter(Index).WriteAndClose(PositionsToMoveFrom);
	}
@endcode
```

<a id="sym-635581"></a>

## UE::GeometryCacheHelpers::AddTrackWriterFromStaticMeshAndMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 165 · prototype

```
int32 UE::GeometryCacheHelpers::AddTrackWriterFromStaticMeshAndMaterials(FGeometryCacheConstantTopologyWriter & Writer,const UStaticMesh & StaticMesh,int32 LODIndex,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

[Разбор связанной реализации](symbols-0636.md#sym-635197)

Комментарий исходника

```
@brief This will create a track writer and fill in the track writer's data (indices, UVs, .etc) from the static mesh, with the option to specify a set of materials
```

<a id="sym-635582"></a>

## UE::GeometryCacheHelpers::AddTrackWritersFromTemplateCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheConstantTopologyWriter.h, строка 176 · prototype

```
int32 UE::GeometryCacheHelpers::AddTrackWritersFromTemplateCache(FGeometryCacheConstantTopologyWriter & Writer,const UGeometryCache & TemplateCache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635195)

Комментарий исходника

```
@brief This will create multiple track writers and fill in the track writer's data (indices, UVs, materials .etc) from the template geometry cache. 
The number of track writers created equals to the number of tracks in the template geometry cache. 
@return The number of track writers created.
```

<a id="sym-635583"></a>

## GeometyCacheHelpers::WrapAnimationTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheHelpers.h, строка 12 · function

```
float GeometyCacheHelpers::WrapAnimationTime(float Time,float Duration)
```

AST · строки 12–15

```
14 Возвращает Time - Duration * FMath::FloorToFloat(Time / Duration)
```

<a id="sym-635584"></a>

## UE::GeometryCache::Utils::GetGeometryCacheMeshDataFromMeshDescription

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheHelpers.h, строка 36 · prototype

```
void UE::GeometryCache::Utils::GetGeometryCacheMeshDataFromMeshDescription(FGeometryCacheMeshData & OutMeshData,FMeshDescription & MeshDescription,const FMeshDataConversionArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635198)

<a id="sym-635585"></a>

## FGeometryCacheModule::FGeometryCacheModule

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheModule.h, строка 16 · function

```
FGeometryCacheModule::FGeometryCacheModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-635586"></a>

## FGeometryCacheModule::StartupModule

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheModule.h, строка 18 · prototype

```
void FGeometryCacheModule::StartupModule()
```

[Разбор связанной реализации](symbols-0636.md#sym-635202)

<a id="sym-635587"></a>

## FGeometryCacheModule::ShutdownModule

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheModule.h, строка 19 · prototype

```
void FGeometryCacheModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0636.md#sym-635203)

<a id="sym-635588"></a>

## FGeometryCacheModule::Get

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheModule.h, строка 27 · function

```
FGeometryCacheModule & FGeometryCacheModule::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked< FGeometryCacheModule >("GeometryCache")
```

<a id="sym-635589"></a>

## FGeometryCacheModule::IsAvailable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheModule.h, строка 37 · function

```
bool FGeometryCacheModule::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded( "GeometryCache" )
```

<a id="sym-635590"></a>

## FGeomCacheVertexBuffer::Init

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 27 · function

```
void FGeomCacheVertexBuffer::Init(int32 InSizeInBytes)
```

AST · строки 27–31

```
29 Вызывает check(this->IsInitialized() == false)
30 Записывает в SizeInBytes значение InSizeInBytes
```

<a id="sym-635591"></a>

## FGeomCacheVertexBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 34 · prototype

```
UE_API void FGeomCacheVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0636.md#sym-635268)

Комментарий исходника

```
Create on rhi thread. Uninitialized with NumVertices space.
```

<a id="sym-635592"></a>

## FGeomCacheVertexBuffer::ReleaseRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 36 · prototype

```
UE_API void FGeomCacheVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0636.md#sym-635269)

<a id="sym-635593"></a>

## FGeomCacheVertexBuffer::Update

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 41 · function

```
void FGeomCacheVertexBuffer::Update(FRHICommandListBase & RHICmdList,const TArray<DataType> & Vertices)
```

AST · строки 41–45

```
43 Объявляет — int32 InSize = Vertices.Num() * sizeof(DataType);
44 Вызывает UpdateRaw(RHICmdList, Vertices.GetData(), InSize, 1, 1)
```

<a id="sym-635594"></a>

## FGeomCacheVertexBuffer::UpdatePositionsOnly

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 47 · function

```
void FGeomCacheVertexBuffer::UpdatePositionsOnly(FRHICommandListBase & RHICmdList,const TArray<FDynamicMeshVertex> & Vertices)
```

AST · строки 47–52

```
49 Объявляет — const uint32 PositionOffset = STRUCT_OFFSET(FDynamicMeshVertex, Position);
50 Объявляет — const uint32 PositionSize = sizeof(((FDynamicMeshVertex*)nullptr)->Position);
51 Вызывает UpdateRaw(RHICmdList, Vertices.GetData() + PositionOffset, Vertices.Num(), PositionSize, sizeof(FDynamicMeshVertex))
```

<a id="sym-635595"></a>

## FGeomCacheVertexBuffer::UpdateExceptPositions

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 54 · function

```
void FGeomCacheVertexBuffer::UpdateExceptPositions(FRHICommandListBase & RHICmdList,const TArray<FDynamicMeshVertex> & Vertices)
```

AST · строки 54–63

```
56 Объявляет — const uint32 PositionSize = sizeof(((FDynamicMeshVertex*)nullptr)->Position);
57 Объявляет — const uint32 PositionOffset = STRUCT_OFFSET(FDynamicMeshVertex, Position);
59 Операция — static_assert(PositionOffset == 0, "Expecting position to be the first struct member");
60 Операция — static_assert(PositionSize == STRUCT_OFFSET(FDynamicMeshVertex, TextureCoordinate), "Expecting the texture coordinate to immediately follow the Position");
62 Вызывает UpdateRaw(RHICmdList, (int8*)Vertices.GetData() + PositionSize, Vertices.Num(), sizeof(FDynamicMeshVertex) - PositionSize, sizeof(FDynamicMeshVertex))
```

<a id="sym-635596"></a>

## FGeomCacheVertexBuffer::UpdateRaw

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 68 · prototype

```
UE_API void FGeomCacheVertexBuffer::UpdateRaw(FRHICommandListBase & RHICmdList,const void * Data,int32 NumItems,int32 ItemSizeBytes,int32 ItemStrideBytes)
```

[Разбор связанной реализации](symbols-0636.md#sym-635272)

Комментарий исходника

```
Update the raw contents of the buffer, possibly reallocate if needed.
```

<a id="sym-635597"></a>

## FGeomCacheVertexBuffer::UpdateSize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 73 · prototype

```
UE_API void FGeomCacheVertexBuffer::UpdateSize(FRHICommandListBase & RHICmdList,int32 NewSizeInBytes)
```

[Разбор связанной реализации](symbols-0636.md#sym-635273)

Комментарий исходника

```
Resize the buffer but don't initialize it with any data.
```

<a id="sym-635598"></a>

## FGeomCacheVertexBuffer::UpdateSizeTyped

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 78 · function

```
void FGeomCacheVertexBuffer::UpdateSizeTyped(FRHICommandListBase & RHICmdList,int32 NewSizeInElements)
```

AST · строки 78–81

```
80 Вызывает UpdateSize(RHICmdList, sizeof(DataType) * NewSizeInElements)
```

<a id="sym-635599"></a>

## FGeomCacheVertexBuffer::GetSizeInBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 86 · function

```
unsigned FGeomCacheVertexBuffer::GetSizeInBytes()
```

AST · строки 86–86

```
86 Возвращает SizeInBytes
```

<a id="sym-635600"></a>

## FGeomCacheVertexBuffer::GetFriendlyName

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 88 · function

```
FString FGeomCacheVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FGeomCacheVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает TEXT("FGeomCacheVertexBuffer")
```

<a id="sym-635601"></a>

## FGeomCacheVertexBuffer::GetBufferSRV

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 90 · function

```
FRHIShaderResourceView * FGeomCacheVertexBuffer::GetBufferSRV() const
```

AST · строки 90–90

```
90 Возвращает BufferSRV
```

<a id="sym-635602"></a>

## FGeomCacheTangentBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 100 · prototype

```
UE_API void FGeomCacheTangentBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0636.md#sym-635270)

<a id="sym-635603"></a>

## FGeomCacheColorBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 106 · prototype

```
UE_API void FGeomCacheColorBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0636.md#sym-635271)

<a id="sym-635604"></a>

## FGeomCacheIndexBuffer::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 117 · prototype

```
UE_API void FGeomCacheIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0636.md#sym-635263)

Комментарий исходника

```
Create on rhi thread. Uninitialized with NumIndices space.
```

<a id="sym-635605"></a>

## FGeomCacheIndexBuffer::ReleaseRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 119 · prototype

```
UE_API void FGeomCacheIndexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0636.md#sym-635264)

<a id="sym-635606"></a>

## FGeomCacheIndexBuffer::Update

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 124 · prototype

```
UE_API void FGeomCacheIndexBuffer::Update(FRHICommandListBase & RHICmdList,const TArray<uint32> & Indices)
```

[Разбор связанной реализации](symbols-0636.md#sym-635265)

Комментарий исходника

```
Update the data and possibly reallocate if needed.
```

<a id="sym-635607"></a>

## FGeomCacheIndexBuffer::UpdateSizeOnly

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 125 · prototype

```
UE_API void FGeomCacheIndexBuffer::UpdateSizeOnly(FRHICommandListBase & RHICmdList,int32 NewNumIndices)
```

[Разбор связанной реализации](symbols-0636.md#sym-635266)

<a id="sym-635608"></a>

## FGeomCacheIndexBuffer::SizeInBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 127 · function

```
unsigned FGeomCacheIndexBuffer::SizeInBytes()
```

AST · строки 127–127

```
127 Возвращает NumAllocatedIndices * sizeof(uint32)
```

<a id="sym-635609"></a>

## FGeomCacheIndexBuffer::GetBufferSRV

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 129 · function

```
FRHIShaderResourceView * FGeomCacheIndexBuffer::GetBufferSRV() const
```

AST · строки 129–129

```
129 Возвращает BufferSRV
```

<a id="sym-635610"></a>

## FGeomCacheVertexFactory::FGeomCacheVertexFactory

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 139 · prototype

```
UE_API FGeomCacheVertexFactory::FGeomCacheVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-0636.md#sym-635258)

<a id="sym-635611"></a>

## FGeomCacheVertexFactory::Init

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 142 · prototype

```
UE_API void FGeomCacheVertexFactory::Init(FRHICommandListBase & RHICmdList,const FVertexBuffer * PositionBuffer,const FVertexBuffer * MotionBlurDataBuffer,const FVertexBuffer * TangentXBuffer,const FVertexBuffer * TangentZBuffer,const FVertexBuffer * TextureCoordinateBuffer,const FVertexBuffer * ColorBuffer)
```

[Разбор связанной реализации](symbols-0636.md#sym-635261)

<a id="sym-635612"></a>

## FGeomCacheVertexFactory::InitDummyComponentVF

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 144 · prototype

```
UE_API void FGeomCacheVertexFactory::InitDummyComponentVF(FGeometryCacheVertexVertexFactory::FDataType & OutData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635259)

<a id="sym-635613"></a>

## FGeomCacheVertexFactory::InitComponentVF

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 145 · prototype

```
UE_API void FGeomCacheVertexFactory::InitComponentVF(const FVertexBuffer * PositionBuffer,const FVertexBuffer * MotionBlurDataBuffer,const FVertexBuffer * TangentXBuffer,const FVertexBuffer * TangentZBuffer,const FVertexBuffer * TextureCoordinateBuffer,const FVertexBuffer * ColorBuffer,FGeometryCacheVertexVertexFactory::FDataType & OutData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635260)

<a id="sym-635614"></a>

## FGeomCacheTrackProxyFixLayout::~FGeomCacheTrackProxyFixLayout

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 152 · prototype

```
FGeomCacheTrackProxyFixLayout::~FGeomCacheTrackProxyFixLayout()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635615"></a>

## FGeomCacheTrackProxy::FGeomCacheTrackProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 166 · function

```
FGeomCacheTrackProxy::FGeomCacheTrackProxy(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 166–168

```
167 Инициализирует — : VertexFactory(InFeatureLevel/*, "FGeomCacheTrackProxy"*/)
168 Пустое тело функции.
```

<a id="sym-635616"></a>

## FGeomCacheTrackProxy::~FGeomCacheTrackProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 170 · prototype

```
FGeomCacheTrackProxy::~FGeomCacheTrackProxy()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635617"></a>

## FGeomCacheTrackProxy::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 181 · prototype

```
UE_API bool FGeomCacheTrackProxy::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635253)

Комментарий исходника

```
Update the SampleIndex and MeshData for a given time

@param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation is being played in a loop
@param InOutMeshSampleIndex - Hold the MeshSampleIndex and will be updated if changed according to the Elapsed Time
@param OutMeshData - Will hold the new MeshData if the SampleIndex changed
@return true if the SampleIndex and MeshData were updated
```

<a id="sym-635618"></a>

## FGeomCacheTrackProxy::GetMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 190 · prototype

```
UE_API bool FGeomCacheTrackProxy::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635254)

Комментарий исходника

```
Get the MeshData for a given SampleIndex

@param SampleIndex - The sample index at which to retrieve the MeshData
@param OutMeshData - Will hold the MeshData if it could be retrieved
@return true if the MeshData was retrieved successfully
```

<a id="sym-635619"></a>

## FGeomCacheTrackProxy::IsTopologyCompatible

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 199 · prototype

```
UE_API bool FGeomCacheTrackProxy::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

[Разбор связанной реализации](symbols-0636.md#sym-635255)

Комментарий исходника

```
Check if the topology of two given SampleIndexes are compatible (ie. same topology)

@param SampleIndexA - The first sample index to compare the topology
@param SampleIndexB - The second sample index to compare the topology
@return true if the topology is the same
```

<a id="sym-635620"></a>

## FGeomCacheTrackProxy::GetVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 208 · prototype

```
UE_API const FVisibilitySample & FGeomCacheTrackProxy::GetVisibilitySample(float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635256)

Комментарий исходника

```
Get the VisibilitySample for a given time

@param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation is being played in a loop
@return the VisibilitySample that corresponds to the given time
```

<a id="sym-635621"></a>

## FGeomCacheTrackProxy::FindSampleIndexesFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 225 · prototype

```
UE_API void FGeomCacheTrackProxy::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InInterpolationFactor)
```

[Разбор связанной реализации](symbols-0636.md#sym-635257)

Комментарий исходника

```
Find the two frames closest to the given time
InterpolationFactor gives the position of the requested time slot between the two returned frames.
0.0 => We are very close to OutFrameIndex
1.0 => We are very close to OutNextFrameIndex
If bIsPlayingBackwards it will return exactly the same indexes but in the reversed order. The
InterpolationFactor will also be updated accordingly

@param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation is being played in a loop
@param bIsPlayingBackwards - Whether the animation is playing backwards or forwards
@param OutFrameIndex - The closest frame index that corresponds to the given time
@param OutNextFrameIndex - The frame index that follows OutFrameIndex
@param InterpolationFactor - The interpolation value between the two frame times
```

<a id="sym-635622"></a>

## FGeomCacheTrackProxy::InitRenderResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 233 · prototype

```
UE_API void FGeomCacheTrackProxy::InitRenderResources(FRHICommandListBase & RHICmdList,int32 NumVertices,int32 NumIndices)
```

[Разбор связанной реализации](symbols-0636.md#sym-635252)

Комментарий исходника

```
Initialize the render resources. Must be called before the render resources are used.

@param NumVertices - The initial number of vertices to initialize the buffers with. Must be greater than 0
@param NumIndices - The initial number of indices to initialize the buffers with. Must be greater than 0
```

<a id="sym-635623"></a>

## FGeometryCacheSceneProxy::GetTypeHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 290 · prototype

```
UE_API SIZE_T FGeometryCacheSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635233)

<a id="sym-635624"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 292 · prototype

```
UE_API FGeometryCacheSceneProxy::FGeometryCacheSceneProxy(class UGeometryCacheComponent * Component)
```

[Разбор связанной реализации](symbols-0636.md#sym-635225)

<a id="sym-635625"></a>

## FGeometryCacheSceneProxy::FGeometryCacheSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 293 · prototype

```
UE_API FGeometryCacheSceneProxy::FGeometryCacheSceneProxy(class UGeometryCacheComponent * Component,TFunction<FGeomCacheTrackProxy * ()> TrackProxyCreator)
```

[Разбор связанной реализации](symbols-0636.md#sym-635226)

<a id="sym-635626"></a>

## FGeometryCacheSceneProxy::~FGeometryCacheSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 295 · prototype

```
UE_API FGeometryCacheSceneProxy::~FGeometryCacheSceneProxy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635230)

<a id="sym-635627"></a>

## FGeometryCacheSceneProxy::CreateHitProxies

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 299 · prototype

```
UE_API HHitProxy * FGeometryCacheSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-0636.md#sym-635235)

<a id="sym-635628"></a>

## FGeometryCacheSceneProxy::GetDynamicMeshElements

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 301 · prototype

```
UE_API void FGeometryCacheSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635236)

<a id="sym-635629"></a>

## FGeometryCacheSceneProxy::GetViewRelevance

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 302 · prototype

```
UE_API FPrimitiveViewRelevance FGeometryCacheSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635239)

<a id="sym-635630"></a>

## FGeometryCacheSceneProxy::CanBeOccluded

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 304 · prototype

```
UE_API bool FGeometryCacheSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635240)

<a id="sym-635631"></a>

## FGeometryCacheSceneProxy::IsUsingDistanceCullFade

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 305 · prototype

```
UE_API bool FGeometryCacheSceneProxy::IsUsingDistanceCullFade() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635241)

<a id="sym-635632"></a>

## FGeometryCacheSceneProxy::GetMemoryFootprint

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 306 · prototype

```
UE_API uint32 FGeometryCacheSceneProxy::GetMemoryFootprint(void) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635242)

<a id="sym-635633"></a>

## FGeometryCacheSceneProxy::GetAllocatedSize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 307 · prototype

```
UE_API uint32 FGeometryCacheSceneProxy::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635243)

<a id="sym-635634"></a>

## FGeometryCacheSceneProxy::UpdateAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 310 · prototype

```
UE_API void FGeometryCacheSceneProxy::UpdateAnimation(FRHICommandListBase & RHICmdList,float NewTime,bool bLooping,bool bIsPlayingBackwards,float PlaybackSpeed,float MotionVectorScale,bool bInterpolateFrames=true)
```

[Разбор связанной реализации](symbols-0636.md#sym-635244)

<a id="sym-635635"></a>

## FGeometryCacheSceneProxy::UpdateAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 321 · prototype

```
UE_API void FGeometryCacheSceneProxy::UpdateAnimation(FRHICommandListBase & RHICmdList,const FAnimationUpdateParameters & UpdatedValues)
```

[Разбор связанной реализации](symbols-0636.md#sym-635245)

<a id="sym-635636"></a>

## FGeometryCacheSceneProxy::UpdateSectionWorldMatrix

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 324 · prototype

```
UE_API void FGeometryCacheSceneProxy::UpdateSectionWorldMatrix(const int32 SectionIndex,const FMatrix & WorldMatrix)
```

[Разбор связанной реализации](symbols-0636.md#sym-635250)

Комментарий исходника

```
Update world matrix for specific section
```

<a id="sym-635637"></a>

## FGeometryCacheSceneProxy::UpdateSectionVertexBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 326 · prototype

```
UE_API void FGeometryCacheSceneProxy::UpdateSectionVertexBuffer(const int32 SectionIndex,FGeometryCacheMeshData * MeshData)
```

Комментарий исходника

```
Update vertex buffer for specific section
```

<a id="sym-635638"></a>

## FGeometryCacheSceneProxy::UpdateSectionIndexBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 328 · prototype

```
UE_API void FGeometryCacheSceneProxy::UpdateSectionIndexBuffer(const int32 SectionIndex,const TArray<uint32> & Indices)
```

Комментарий исходника

```
Update index buffer for specific section
```

<a id="sym-635639"></a>

## FGeometryCacheSceneProxy::ClearSections

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 331 · prototype

```
UE_API void FGeometryCacheSceneProxy::ClearSections()
```

[Разбор связанной реализации](symbols-0636.md#sym-635251)

Комментарий исходника

```
Clears the Sections array
```

<a id="sym-635640"></a>

## FGeometryCacheSceneProxy::GetDynamicRayTracingInstances

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 334 · prototype

```
UE_API void FGeometryCacheSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-0636.md#sym-635238)

<a id="sym-635641"></a>

## FGeometryCacheSceneProxy::IsRayTracingRelevant

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 335 · function

```
bool FGeometryCacheSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 335–335

```
335 Возвращает true
```

<a id="sym-635642"></a>

## FGeometryCacheSceneProxy::HasRayTracingRepresentation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 336 · function

```
bool FGeometryCacheSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 336–336

```
336 Возвращает true
```

<a id="sym-635643"></a>

## FGeometryCacheSceneProxy::GetTracks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 339 · function

```
const TArray<FGeomCacheTrackProxy * > & FGeometryCacheSceneProxy::GetTracks() const
```

Границы Ctags · строки 339–339

```
339 Возвращает Tracks
```

<a id="sym-635644"></a>

## FGeometryCacheSceneProxy::FrameUpdate

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 342 · prototype

```
UE_API void FGeometryCacheSceneProxy::FrameUpdate(FRHICommandListBase & RHICmdList) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635246)

<a id="sym-635645"></a>

## FGeometryCacheSceneProxy::InitRayTracing

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 345 · prototype

```
UE_API void FGeometryCacheSceneProxy::InitRayTracing(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0636.md#sym-635249)

<a id="sym-635646"></a>

## FGeometryCacheSceneProxy::CreateMeshBatch

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 348 · prototype

```
UE_API void FGeometryCacheSceneProxy::CreateMeshBatch(FRHICommandListBase & RHICmdList,const FGeomCacheTrackProxy * TrackProxy,const struct FGeometryCacheMeshBatchInfo & BatchInfo,class FGeometryCacheVertexFactoryUserDataWrapper & UserDataWrapper,FDynamicPrimitiveUniformBuffer & DynamicPrimitiveUniformBuffer,FMeshBatch & Mesh) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635234)

<a id="sym-635647"></a>

## FGeometryCacheSceneProxy::FScratchMemory::Prepare

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 374 · function

```
void FGeometryCacheSceneProxy::FScratchMemory::Prepare(int32 NumVertices,bool bHasMotionVectors)
```

AST · строки 374–402

```
377 Вызывает InterpolatedPositions.Reset()
378 Вызывает InterpolatedTangentX.Reset()
379 Вызывает InterpolatedTangentZ.Reset()
380 Вызывает InterpolatedUVs.Reset()
381 Вызывает InterpolatedColors.Reset()
382 Вызывает InterpolatedMotionVectors.Reset()
385 Вызывает InterpolatedPositions.Reserve(NumVertices)
386 Вызывает InterpolatedTangentX.Reserve(NumVertices)
387 Вызывает InterpolatedTangentZ.Reserve(NumVertices)
388 Вызывает InterpolatedUVs.Reserve(NumVertices)
389 Вызывает InterpolatedColors.Reserve(NumVertices)
391 Вызывает InterpolatedPositions.AddUninitialized(NumVertices)
392 Вызывает InterpolatedTangentX.AddUninitialized(NumVertices)
393 Вызывает InterpolatedTangentZ.AddUninitialized(NumVertices)
394 Вызывает InterpolatedUVs.AddUninitialized(NumVertices)
395 Вызывает InterpolatedColors.AddUninitialized(NumVertices)
397 Если (bHasMotionVectors)
399   Вызывает InterpolatedMotionVectors.Reserve(NumVertices)
400   Вызывает InterpolatedMotionVectors.AddUninitialized(NumVertices)
```

<a id="sym-635648"></a>

## FGeometryCacheSceneProxy::FScratchMemory::Empty

Plugins/Runtime/GeometryCache/Source/GeometryCache/Public/GeometryCacheSceneProxy.h, строка 404 · function

```
void FGeometryCacheSceneProxy::FScratchMemory::Empty()
```

AST · строки 404–413

```
407 Вызывает InterpolatedPositions.Empty()
408 Вызывает InterpolatedTangentX.Empty()
409 Вызывает InterpolatedTangentZ.Empty()
410 Вызывает InterpolatedUVs.Empty()
411 Вызывает InterpolatedColors.Empty()
412 Вызывает InterpolatedMotionVectors.Empty()
```

<a id="sym-635649"></a>

## UActorFactoryGeometryCache::CanCreateActorFrom

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/ActorFactoryGeometryCache.h, строка 18 · prototype

```
bool UActorFactoryGeometryCache::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0636.md#sym-635667)

Комментарий исходника

```
Begin UActorFactory Interface
```

<a id="sym-635650"></a>

## UActorFactoryGeometryCache::PostSpawnActor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/ActorFactoryGeometryCache.h, строка 19 · prototype

```
void UActorFactoryGeometryCache::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0636.md#sym-635668)

<a id="sym-635651"></a>

## UAssetDefinition_GeometryCache::GetAssetDisplayName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/AssetDefinition_GeometryCache.h, строка 17 · prototype

```
FText UAssetDefinition_GeometryCache::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635669)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-635652"></a>

## UAssetDefinition_GeometryCache::GetAssetColor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/AssetDefinition_GeometryCache.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_GeometryCache::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635670)

<a id="sym-635653"></a>

## UAssetDefinition_GeometryCache::GetAssetClass

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/AssetDefinition_GeometryCache.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_GeometryCache::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635671)

<a id="sym-635654"></a>

## UAssetDefinition_GeometryCache::CanImport

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/AssetDefinition_GeometryCache.h, строка 20 · prototype

```
bool UAssetDefinition_GeometryCache::CanImport() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635672)

<a id="sym-635655"></a>

## UAssetDefinition_GeometryCache::GetAssetCategories

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/AssetDefinition_GeometryCache.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GeometryCache::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635673)

<a id="sym-635656"></a>

## UAssetDefinition_GeometryCache::OpenAssets

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/AssetDefinition_GeometryCache.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_GeometryCache::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635674)

<a id="sym-635657"></a>

## FGeometryCacheAssetBroker::GetSupportedAssetClass

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheAssetBroker.h, строка 12 · prototype

```
UClass * FGeometryCacheAssetBroker::GetSupportedAssetClass()
```

[Разбор связанной реализации](symbols-0636.md#sym-635675)

Комментарий исходника

```
Begin IComponentAssetBroker Implementation
```

<a id="sym-635658"></a>

## FGeometryCacheAssetBroker::AssignAssetToComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheAssetBroker.h, строка 13 · prototype

```
bool FGeometryCacheAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

[Разбор связанной реализации](symbols-0636.md#sym-635676)

<a id="sym-635659"></a>

## FGeometryCacheAssetBroker::GetAssetFromComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheAssetBroker.h, строка 14 · prototype

```
UObject * FGeometryCacheAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635677)

<a id="sym-635660"></a>

## UGeometryCacheThumbnailRenderer::Draw

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheThumbnailRenderer.h, строка 25 · prototype

```
void UGeometryCacheThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0636.md#sym-635716)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-635661"></a>

## UGeometryCacheThumbnailRenderer::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheThumbnailRenderer.h, строка 29 · prototype

```
void UGeometryCacheThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635717)

Комментарий исходника

```
Begin UObject implementation
```

<a id="sym-635662"></a>

## UGeometryCacheThumbnailRenderer::GetThumbnailRenderFrequency

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheThumbnailRenderer.h, строка 34 · prototype

```
EThumbnailRenderFrequency UGeometryCacheThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635718)

<a id="sym-635663"></a>

## FGeometryCacheThumbnailScene::FGeometryCacheThumbnailScene

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheThumbnailScene.h, строка 14 · prototype

```
FGeometryCacheThumbnailScene::FGeometryCacheThumbnailScene()
```

[Разбор связанной реализации](symbols-0636.md#sym-635719)

Комментарий исходника

```
Constructor
```

<a id="sym-635664"></a>

## FGeometryCacheThumbnailScene::SetGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheThumbnailScene.h, строка 17 · prototype

```
void FGeometryCacheThumbnailScene::SetGeometryCache(UGeometryCache * GeometryCache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635720)

Комментарий исходника

```
Sets the static mesh to use in the next CreateView()
```

<a id="sym-635665"></a>

## FGeometryCacheThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Classes/GeometryCacheThumbnailScene.h, строка 21 · prototype

```
void FGeometryCacheThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635721)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-635666"></a>

## UActorFactoryGeometryCache::UActorFactoryGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/ActorFactoryGeometryCache.cpp, строка 11 · function

```
UActorFactoryGeometryCache::UActorFactoryGeometryCache(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DisplayName значение FText::FromString( "Geometry Cache" )
15 Записывает в NewActorClass значение AGeometryCacheActor::StaticClass()
16 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-635667"></a>

## UActorFactoryGeometryCache::CanCreateActorFrom

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/ActorFactoryGeometryCache.cpp, строка 19 · function

```
bool UActorFactoryGeometryCache::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 19–28

```
21 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UGeometryCache::StaticClass()))
23   Записывает в OutErrorMsg значение FText::FromString("A valid GeometryCache must be specified.")
24   Возвращает false
27 Возвращает true
```

<a id="sym-635668"></a>

## UActorFactoryGeometryCache::PostSpawnActor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/ActorFactoryGeometryCache.cpp, строка 30 · function

```
void UActorFactoryGeometryCache::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 30–48

```
32 Вызывает Super::PostSpawnActor(Asset, NewActor)
34 Объявляет — UGeometryCache* GeometryCache = CastChecked<UGeometryCache>(Asset);
37 Объявляет — AGeometryCacheActor* GeometryCacheActor = CastChecked<AGeometryCacheActor>(NewActor);
38 Объявляет — UGeometryCacheComponent* GeometryCacheComponent = GeometryCacheActor->GetGeometryCacheComponent();
39 Вызывает check(GeometryCacheComponent)
41 Вызывает GeometryCacheComponent->UnregisterComponent()
44 Записывает в GeometryCacheComponent->GeometryCache значение GeometryCache
47 Вызывает GeometryCacheComponent->RegisterComponent()
```

<a id="sym-635669"></a>

## UAssetDefinition_GeometryCache::GetAssetDisplayName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/AssetDefinition_GeometryCache.cpp, строка 13 · function

```
FText UAssetDefinition_GeometryCache::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_GeometryCache", "GeometryCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AssetTypeActions_GeometryCache", "GeometryCache")
```

<a id="sym-635670"></a>

## UAssetDefinition_GeometryCache::GetAssetColor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/AssetDefinition_GeometryCache.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_GeometryCache::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 255, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FColor(0, 255, 255)
```

<a id="sym-635671"></a>

## UAssetDefinition_GeometryCache::GetAssetClass

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/AssetDefinition_GeometryCache.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_GeometryCache::GetAssetClass() const
```

Возвращает результат UGeometryCache::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UGeometryCache::StaticClass()
```

<a id="sym-635672"></a>

## UAssetDefinition_GeometryCache::CanImport

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/AssetDefinition_GeometryCache.cpp, строка 28 · function

```
bool UAssetDefinition_GeometryCache::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-635673"></a>

## UAssetDefinition_GeometryCache::GetAssetCategories

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/AssetDefinition_GeometryCache.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GeometryCache::GetAssetCategories() const
```

AST · строки 33–37

```
35 Объявляет — static const auto Categories = {EAssetCategoryPaths::Animation};
36 Возвращает Categories
```

<a id="sym-635674"></a>

## UAssetDefinition_GeometryCache::OpenAssets

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/AssetDefinition_GeometryCache.cpp, строка 39 · function

```
EAssetCommandResult UAssetDefinition_GeometryCache::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 39–50

```
41 Перебор — for (UGeometryCache* GeometryCacheAsset : OpenArgs.LoadObjects<UGeometryCache>())
43   Если (GeometryCacheAsset != nullptr)
45     Объявляет — TSharedRef<FGeometryCacheAssetEditorToolkit> NewCustomAssetEditor(new FGeometryCacheAssetEditorToolkit());
46     Вызывает NewCustomAssetEditor->InitCustomAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, GeometryCacheAsset)
49 Возвращает EAssetCommandResult::Handled
```

<a id="sym-635675"></a>

## FGeometryCacheAssetBroker::GetSupportedAssetClass

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetBroker.cpp, строка 7 · function

```
UClass * FGeometryCacheAssetBroker::GetSupportedAssetClass()
```

Возвращает результат UGeometryCache::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает UGeometryCache::StaticClass()
```

<a id="sym-635676"></a>

## FGeometryCacheAssetBroker::AssignAssetToComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetBroker.cpp, строка 12 · function

```
bool FGeometryCacheAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 12–27

```
14 Если (UGeometryCacheComponent* GeometryCacheComponent = Cast<UGeometryCacheComponent>(InComponent))
16   Объявляет — UGeometryCache* GeomCache = Cast<UGeometryCache>(InAsset);
18   Если ((GeomCache != nullptr) || (InAsset == nullptr))
20     Вызывает GeometryCacheComponent->SetGeometryCache(GeomCache)
22     Возвращает true
26 Возвращает false
```

<a id="sym-635677"></a>

## FGeometryCacheAssetBroker::GetAssetFromComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetBroker.cpp, строка 29 · function

```
UObject * FGeometryCacheAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 29–36

```
31 Если (UGeometryCacheComponent* GeometryCacheComponent = Cast<UGeometryCacheComponent>(InComponent))
33   Возвращает GeometryCacheComponent->GetGeometryCache()
35 Возвращает nullptr
```

<a id="sym-635678"></a>

## FGeometryCacheAssetEditorToolkit::RegisterTabSpawners

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 30 · function

```
void FGeometryCacheAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 30–57

```
32 Объявляет — using namespace UE::GeometryCacheAssetEditorToolkit::Private;
34 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenuGeometryCacheEditor", "Geometry Cache Asset Editor"))
36 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
38 Вызывает InTabManager->RegisterTabSpawner(TabId_Viewport, FOnSpawnTab::CreateSP(this, &FGeometryCacheAssetEditorToolkit::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Render"))
43 Вызывает InTabManager->RegisterTabSpawner(TabId_AssetProperties, FOnSpawnTab::CreateSP(this, &FGeometryCacheAssetEditorToolkit::SpawnTab_AssetProperties)) .SetDisplayName(LOCTEXT("AssetPropertiesTab", "Properties")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
48 Вызывает InTabManager->RegisterTabSpawner(TabId_AnimationProperties, FOnSpawnTab::CreateSP(this, &FGeometryCacheAssetEditorToolkit::SpawnTab_AnimationProperties)) .SetDisplayName(LOCTEXT("AnimationPropertiesTab", "Timeline")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CurveBase"))
53 Вызывает InTabManager->RegisterTabSpawner(TabId_PreviewSceneProperties, FOnSpawnTab::CreateSP(this, &FGeometryCacheAssetEditorToolkit::SpawnTab_PreviewSceneProperties)) .SetDisplayName(LOCTEXT("PreviewScenePropertiesTab", "Preview Settings")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-635679"></a>

## FGeometryCacheAssetEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 59 · function

```
void FGeometryCacheAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 59–69

```
61 Объявляет — using namespace UE::GeometryCacheAssetEditorToolkit::Private;
63 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
65 Вызывает InTabManager->UnregisterTabSpawner(TabId_Viewport)
66 Вызывает InTabManager->UnregisterTabSpawner(TabId_AssetProperties)
67 Вызывает InTabManager->UnregisterTabSpawner(TabId_AnimationProperties)
68 Вызывает InTabManager->UnregisterTabSpawner(TabId_PreviewSceneProperties)
```

<a id="sym-635680"></a>

## FGeometryCacheAssetEditorToolkit::InitCustomAssetEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 71 · function

```
void FGeometryCacheAssetEditorToolkit::InitCustomAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UGeometryCache * InCustomAsset)
```

AST · строки 71–141

```
73 Объявляет — using namespace UE::GeometryCacheAssetEditorToolkit::Private;
75 Записывает в GeometryCacheAsset значение InCustomAsset
77 Записывает в ViewportTab значение SNew(SGeometryCacheEditorViewport)
79 Вызывает InitPreviewComponents()
81 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
82 Объявляет — FDetailsViewArgs DetailsViewArgs;
83 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
85 Записывает в DetailView_AssetProperties значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
87 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_GeometryCacheEditor_Layout") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->SetHideTabWell(true) ->AddTab(TabId_Viewport, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(TabId_AnimationProperties, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(TabId_AssetProperties, ETabState::OpenedTab) ->AddTab(TabId_PreviewSceneProperties, ETabState::OpenedTab) ) ) );
125 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
126 Объявляет — const bool bCreateDefaultToolbar = true;
128 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, GeometryCacheEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, (UObject*)InCustomAsset)
137 Если (DetailView_AssetProperties.IsValid())
139   Вызывает DetailView_AssetProperties->SetObject(Cast<UObject>(GeometryCacheAsset))
```

<a id="sym-635681"></a>

## FGeometryCacheAssetEditorToolkit::FGeometryCacheAssetEditorToolkit

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 143 · function

```
FGeometryCacheAssetEditorToolkit::FGeometryCacheAssetEditorToolkit()
```

AST · строки 143–146

```
144 Инициализирует — : GeometryCacheAsset(nullptr)
145 Пустое тело функции.
```

<a id="sym-635682"></a>

## FGeometryCacheAssetEditorToolkit::GetToolkitFName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 148 · function

```
FName FGeometryCacheAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 148–151

```
150 Возвращает UE::GeometryCacheAssetEditorToolkit::Private::ToolkitFName
```

<a id="sym-635683"></a>

## FGeometryCacheAssetEditorToolkit::GetBaseToolkitName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 153 · function

```
FText FGeometryCacheAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Geometry Cache Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает LOCTEXT("AppLabel", "Geometry Cache Asset Editor")
```

<a id="sym-635684"></a>

## FGeometryCacheAssetEditorToolkit::GetToolkitName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 158 · function

```
FText FGeometryCacheAssetEditorToolkit::GetToolkitName() const
```

AST · строки 158–161

```
160 Возвращает FText::FromString(GeometryCacheAsset->GetName())
```

<a id="sym-635685"></a>

## FGeometryCacheAssetEditorToolkit::GetToolkitToolTipText

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 163 · function

```
FText FGeometryCacheAssetEditorToolkit::GetToolkitToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ToolTip", "Geometry Cache Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает LOCTEXT("ToolTip", "Geometry Cache Asset Editor")
```

<a id="sym-635686"></a>

## FGeometryCacheAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 168 · function

```
FString FGeometryCacheAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 168–171

```
170 Возвращает LOCTEXT("WorldCentricTabPrefix", "GeometryCache ").ToString()
```

<a id="sym-635687"></a>

## FGeometryCacheAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 173 · function

```
FLinearColor FGeometryCacheAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FColor с аргументами 0, 255, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FColor(0, 255, 255)
```

<a id="sym-635688"></a>

## FGeometryCacheAssetEditorToolkit::OnClose

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 178 · function

```
void FGeometryCacheAssetEditorToolkit::OnClose()
```

AST · строки 178–182

```
180 Вызывает ViewportTab.Reset()
181 Вызывает DetailView_AssetProperties.Reset()
```

<a id="sym-635689"></a>

## FGeometryCacheAssetEditorToolkit::InitPreviewComponents

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 184 · function

```
void FGeometryCacheAssetEditorToolkit::InitPreviewComponents()
```

AST · строки 184–201

```
186 Если (GeometryCacheAsset == nullptr)
188   Завершает вызов без значения
191 Если (PreviewGeometryCacheComponent == nullptr)
193   Записывает в PreviewGeometryCacheComponent значение NewObject<UGeometryCacheComponent>(GetTransientPackage(), NAME_None, RF_Transient)
194   Записывает в PreviewGeometryCacheComponent->CastShadow значение 1
195   Записывает в PreviewGeometryCacheComponent->bCastDynamicShadow значение 1
196   Вызывает PreviewGeometryCacheComponent->SetGeometryCache(GeometryCacheAsset.Get())
197   Вызывает PreviewGeometryCacheComponent->Activate(true)
200 Записывает в BindingAsset значение MakeShareable(new FGeometryCacheTimelineBindingAsset(PreviewGeometryCacheComponent))
```

<a id="sym-635690"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_Viewport

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 203 · function

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 203–216

```
205 Вызывает check(Args.GetTabId() == UE::GeometryCacheAssetEditorToolkit::Private::TabId_Viewport)
206 Вызывает check(PreviewGeometryCacheComponent != nullptr)
208 Вызывает ViewportTab->SetGeometryCacheComponent(PreviewGeometryCacheComponent.Get())
210 Возвращает SNew(SDockTab) .Label(LOCTEXT("ViewportTab", "Viewport")) .TabColorScale(GetTabColorScale()) [ ViewportTab.ToSharedRef() ]
```

<a id="sym-635691"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_AssetProperties

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 218 · function

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_AssetProperties(const FSpawnTabArgs & Args)
```

AST · строки 218–228

```
220 Вызывает check(Args.GetTabId() == UE::GeometryCacheAssetEditorToolkit::Private::TabId_AssetProperties)
222 Возвращает SNew(SDockTab) .Label(LOCTEXT("AssetPropertiesTab", "Properties")) .TabColorScale(GetTabColorScale()) [ DetailView_AssetProperties.ToSharedRef() ]
```

<a id="sym-635692"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_AnimationProperties

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 230 · function

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_AnimationProperties(const FSpawnTabArgs & Args)
```

AST · строки 230–240

```
232 Вызывает check(Args.GetTabId() == UE::GeometryCacheAssetEditorToolkit::Private::TabId_AnimationProperties)
234 Возвращает SNew(SDockTab) .Label(LOCTEXT("AnimationPropertiesTab", "Timeline")) .TabColorScale(GetTabColorScale()) [ SNew(SGeometryCacheTimeline, BindingAsset.ToSharedRef()) ]
```

<a id="sym-635693"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_PreviewSceneProperties

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.cpp, строка 242 · function

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_PreviewSceneProperties(const FSpawnTabArgs & Args)
```

AST · строки 242–266

```
244 Вызывает check(Args.GetTabId() == UE::GeometryCacheAssetEditorToolkit::Private::TabId_PreviewSceneProperties)
246 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>(TEXT("AdvancedPreviewScene"));
248 Объявляет — TSharedRef<SWidget> PreviewSceneSettingsWidget = SNullWidget::NullWidget;
249 Объявляет — TSharedPtr<class FAdvancedPreviewScene> PreviewScene = ViewportTab->GetAdvancedPreviewScene();
250 Если (PreviewScene.IsValid())
252   Записывает в PreviewSceneSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef())
255 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ SNew(SBox) [ PreviewSceneSettingsWidget ] ];
265 Возвращает SpawnedTab
```

<a id="sym-635694"></a>

## FGeometryCacheAssetEditorToolkit::RegisterTabSpawners

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 19 · prototype

```
void FGeometryCacheAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0636.md#sym-635678)

<a id="sym-635695"></a>

## FGeometryCacheAssetEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 20 · prototype

```
void FGeometryCacheAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0636.md#sym-635679)

<a id="sym-635696"></a>

## FGeometryCacheAssetEditorToolkit::InitCustomAssetEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 29 · prototype

```
void FGeometryCacheAssetEditorToolkit::InitCustomAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UGeometryCache * InCustomAsset)
```

[Разбор связанной реализации](symbols-0636.md#sym-635680)

Комментарий исходника

```
Edits the specified asset object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InCustomAsset			The Custom Asset to Edit
```

<a id="sym-635697"></a>

## FGeometryCacheAssetEditorToolkit::FGeometryCacheAssetEditorToolkit

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 31 · prototype

```
FGeometryCacheAssetEditorToolkit::FGeometryCacheAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0636.md#sym-635681)

<a id="sym-635698"></a>

## FGeometryCacheAssetEditorToolkit::~FGeometryCacheAssetEditorToolkit

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 32 · prototype

```
FGeometryCacheAssetEditorToolkit::~FGeometryCacheAssetEditorToolkit()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635699"></a>

## FGeometryCacheAssetEditorToolkit::GetToolkitFName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 35 · prototype

```
FName FGeometryCacheAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635682)

Комментарий исходника

```
Begin IToolkit interface
```

<a id="sym-635700"></a>

## FGeometryCacheAssetEditorToolkit::GetBaseToolkitName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 36 · prototype

```
FText FGeometryCacheAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635683)

<a id="sym-635701"></a>

## FGeometryCacheAssetEditorToolkit::GetToolkitName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 37 · prototype

```
FText FGeometryCacheAssetEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635684)

<a id="sym-635702"></a>

## FGeometryCacheAssetEditorToolkit::GetToolkitToolTipText

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 38 · prototype

```
FText FGeometryCacheAssetEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635685)

<a id="sym-635703"></a>

## FGeometryCacheAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 39 · prototype

```
FString FGeometryCacheAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635686)

<a id="sym-635704"></a>

## FGeometryCacheAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 40 · prototype

```
FLinearColor FGeometryCacheAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635687)

<a id="sym-635705"></a>

## FGeometryCacheAssetEditorToolkit::IsPrimaryEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 41 · function

```
bool FGeometryCacheAssetEditorToolkit::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-635706"></a>

## FGeometryCacheAssetEditorToolkit::OnClose

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 42 · prototype

```
void FGeometryCacheAssetEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0636.md#sym-635688)

<a id="sym-635707"></a>

## FGeometryCacheAssetEditorToolkit::InitPreviewComponents

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 46 · prototype

```
void FGeometryCacheAssetEditorToolkit::InitPreviewComponents()
```

[Разбор связанной реализации](symbols-0636.md#sym-635689)

<a id="sym-635708"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_Viewport

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 49 · prototype

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635690)

<a id="sym-635709"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_AssetProperties

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 50 · prototype

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_AssetProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635691)

<a id="sym-635710"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_AnimationProperties

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 51 · prototype

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_AnimationProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635692)

<a id="sym-635711"></a>

## FGeometryCacheAssetEditorToolkit::SpawnTab_PreviewSceneProperties

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheAssetEditorToolkit.h, строка 52 · prototype

```
TSharedRef<SDockTab> FGeometryCacheAssetEditorToolkit::SpawnTab_PreviewSceneProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635693)

<a id="sym-635712"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheEdModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FGeometryCacheEdModule,GeometryCacheEd)
```

Границы Ctags · строки 14–40

```
18 Вызывает LLM_SCOPE_BYTAG(GeometryCache)
20 Записывает в AssetBroker значение new FGeometryCacheAssetBroker()
21 Вызывает FComponentAssetBrokerage::RegisterBroker(MakeShareable(AssetBroker), UGeometryCacheComponent::StaticClass(), true, true)
23 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UGeometryCache::StaticClass(), UGeometryCacheThumbnailRenderer::StaticClass())
25 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FNiagaraEditorModule::Get();
26 Вызывает NiagaraEditorModule.RegisterRendererCreationInfo(FNiagaraRendererCreationInfo( UNiagaraGeometryCacheRendererProperties::StaticClass()->GetDisplayNameText(), FText::FromString(UNiagaraGeometryCacheRendererProperties::StaticClass()->GetDescription()), UNiagaraGeometryCacheRendererProperties::StaticClass()->GetClassPathName(), FNiagaraRendererCreationInfo::FRendererFactory::CreateLambda([](UObject* OuterEmitter) { UNiagaraGeometryCacheRendererProperties* NewRenderer = NewObject<UNiagaraGeometryCacheRendererProperties>(OuterEmitter, NAME_None, RF_Transactional); if(ensure(NewRenderer->GeometryCaches.Num() == 1)) { FSoftObjectPath DefaultGeometryCache(TEXT("GeometryCache'/Niagara/DefaultAssets/GeometryCache/DefaultGeometryCacheAsset.DefaultGeometryCacheAsset'")); NewRenderer->GeometryCaches[0].GeometryCache = Cast<UGeometryCache>(DefaultGeometryCache.TryLoad()); } return NewRenderer; })))
```

<a id="sym-635713"></a>

## IMPLEMENT_MODULE::__anon8ec747fa0102

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheEdModule.cpp, строка 31 · function

```
IMPLEMENT_MODULE::__anon8ec747fa0102(UObject* OuterEmitter)
```

Лямбда AST · строки 31–39

```
30 Захват лямбды — []
32 Объявляет — UNiagaraGeometryCacheRendererProperties* NewRenderer = NewObject<UNiagaraGeometryCacheRendererProperties>(OuterEmitter, NAME_None, RF_Transactional);
33 Если (ensure(NewRenderer->GeometryCaches.Num() == 1))
35   Объявляет — FSoftObjectPath DefaultGeometryCache(TEXT("GeometryCache'/Niagara/DefaultAssets/GeometryCache/DefaultGeometryCacheAsset.DefaultGeometryCacheAsset'"));
36   Записывает в NewRenderer->GeometryCaches[0].GeometryCache значение Cast<UGeometryCache>(DefaultGeometryCache.TryLoad())
38 Возвращает NewRenderer
```

<a id="sym-635714"></a>

## FGeometryCacheEdModule::ShutdownModule

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheEdModule.cpp, строка 42 · function

```
void FGeometryCacheEdModule::ShutdownModule()
```

AST · строки 42–49

```
44 Если (UObjectInitialized())
46   Вызывает FComponentAssetBrokerage::UnregisterBroker(MakeShareable(AssetBroker))
47   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UGeometryCache::StaticClass())
```

<a id="sym-635715"></a>

## UGeometryCacheThumbnailRenderer::UGeometryCacheThumbnailRenderer

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailRenderer.cpp, строка 11 · function

```
UGeometryCacheThumbnailRenderer::UGeometryCacheThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-635716"></a>

## UGeometryCacheThumbnailRenderer::Draw

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailRenderer.cpp, строка 17 · function

```
void UGeometryCacheThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 17–41

```
19 Объявляет — UGeometryCache* GeometryCache = Cast<UGeometryCache>(Object);
20 Если (IsValid(GeometryCache))
22   Если (ThumbnailScene == nullptr)
24     Записывает в ThumbnailScene значение new FGeometryCacheThumbnailScene()
27   Вызывает ThumbnailScene->SetGeometryCache(GeometryCache)
28   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
30   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
34   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
35   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
36   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
38   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
39   Вызывает ThumbnailScene->SetGeometryCache(nullptr)
```

<a id="sym-635717"></a>

## UGeometryCacheThumbnailRenderer::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailRenderer.cpp, строка 43 · function

```
void UGeometryCacheThumbnailRenderer::BeginDestroy()
```

AST · строки 43–52

```
45 Если (ThumbnailScene != nullptr)
47   Операция — delete ThumbnailScene
48   Записывает в ThumbnailScene значение nullptr
51 Вызывает Super::BeginDestroy()
```

<a id="sym-635718"></a>

## UGeometryCacheThumbnailRenderer::GetThumbnailRenderFrequency

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailRenderer.cpp, строка 54 · function

```
EThumbnailRenderFrequency UGeometryCacheThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 54–57

```
56 Возвращает EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-635719"></a>

## FGeometryCacheThumbnailScene::FGeometryCacheThumbnailScene

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailScene.cpp, строка 9 · function

```
FGeometryCacheThumbnailScene::FGeometryCacheThumbnailScene()
```

AST · строки 9–23

```
11 Записывает в bForceAllUsedMipsResident значение false
15 Объявляет — FActorSpawnParameters SpawnInfo;
16 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
17 Записывает в SpawnInfo.bNoFail значение true
18 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
19 Записывает в PreviewActor значение GetWorld()->SpawnActor<AGeometryCacheActor>(SpawnInfo)
21 Вызывает PreviewActor->GetGeometryCacheComponent()->SetMobility(EComponentMobility::Movable)
22 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-635720"></a>

## FGeometryCacheThumbnailScene::SetGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailScene.cpp, строка 25 · function

```
void FGeometryCacheThumbnailScene::SetGeometryCache(UGeometryCache * GeometryCache)
```

AST · строки 25–41

```
27 Вызывает PreviewActor->GetGeometryCacheComponent()->SetGeometryCache(GeometryCache)
29 Если (GeometryCache)
31   Объявляет — FTransform MeshTransform = FTransform::Identity;
33   Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
34   Вызывает PreviewActor->GetGeometryCacheComponent()->UpdateBounds()
37   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetGeometryCacheComponent()->Bounds);
38   Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetGeometryCacheComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
39   Вызывает PreviewActor->GetGeometryCacheComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-635721"></a>

## FGeometryCacheThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheThumbnailScene.cpp, строка 43 · function

```
void FGeometryCacheThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 43–72

```
45 Вызывает check(PreviewActor)
46 Вызывает check(PreviewActor->GetGeometryCacheComponent())
47 Вызывает check(PreviewActor->GetGeometryCacheComponent()->GeometryCache)
49 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
51 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetGeometryCacheComponent()->Bounds.SphereRadius * 1.15);
52 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetGeometryCacheComponent()->Bounds);
53 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
55 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetGeometryCacheComponent()->GeometryCache->ThumbnailInfo);
56 Если (ThumbnailInfo)
58   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
60     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
63 Иначе
65   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
68 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
69 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
70 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
71 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-635722"></a>

## FGeometryCacheTimeSlideController::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 24 · function

```
FGeometryCacheTimeSlideController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 24–30

```
26 Объявляет — const double ViewInputRange = InViewInput.Size<double>();
28 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
29 Записывает в PixelsPerInput значение ViewInputRange > 0 ? static_cast<float>(InWidgetSize.X / ViewInputRange) : 0
```

<a id="sym-635723"></a>

## FGeometryCacheTimeSlideController::FScrubRangeToScreen::LocalXToInput

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 33 · function

```
double FGeometryCacheTimeSlideController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 33–36

```
35 Возвращает PixelsPerInput > 0 ? (ScreenX / PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-635724"></a>

## FGeometryCacheTimeSlideController::FScrubRangeToScreen::InputToLocalX

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 39 · function

```
float FGeometryCacheTimeSlideController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 39–42

```
41 Возвращает static_cast<float>((Input - ViewStart) * PixelsPerInput)
```

<a id="sym-635725"></a>

## FGeometryCacheTimeSlideController::FGeometryCacheTimeSlideController

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 68 · function

```
FGeometryCacheTimeSlideController::FGeometryCacheTimeSlideController(const FTimeSliderArgs & InArgs,TWeakPtr<SGeometryCacheTimeline> GeometryCacheTimeline)
```

AST · строки 68–76

```
69 Инициализирует — : TimeSliderArgs(InArgs) , WeakTimeline(GeometryCacheTimeline)
72 Записывает в ScrubFillBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubFill"))
73 Записывает в ScrubHandleUpBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleUp"))
74 Записывает в ScrubHandleDownBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleDown"))
75 Записывает в EditableTimeBrush значение FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-635726"></a>

## FGeometryCacheTimeSlideController::~FGeometryCacheTimeSlideController

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 78 · function

```
FGeometryCacheTimeSlideController::~FGeometryCacheTimeSlideController()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-635727"></a>

## FGeometryCacheTimeSlideController::OnPaintTimeSlider

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 82 · function

```
int32 FGeometryCacheTimeSlideController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 82–181

```
84 Объявляет — const bool bEnabled = bParentEnabled;
85 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
87 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
88 Объявляет — const float LocalViewRangeMin = static_cast<float>(LocalViewRange.GetLowerBoundValue());
89 Объявляет — const float LocalViewRangeMax = static_cast<float>(LocalViewRange.GetUpperBoundValue());
90 Объявляет — const float LocalSequenceLength = LocalViewRangeMax - LocalViewRangeMin;
91 Объявляет — const TRange<FFrameNumber> LocalPlaybackRange = TimeSliderArgs.PlaybackRange.Get();
93 Если (LocalSequenceLength > 0)
95   Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
98   Объявляет — constexpr float MajorTickHeight = 9.0f;
100   Объявляет — FDrawTickArgs Args;
102   Записывает в Args.AllottedGeometry значение AllottedGeometry
103   Записывает в Args.bMirrorLabels значение bMirrorLabels
104   Записывает в Args.bOnlyDrawMajorTicks значение false
105   Записывает в Args.TickColor значение FLinearColor::White
106   Записывает в Args.CullingRect значение MyCullingRect
107   Записывает в Args.DrawEffects значение DrawEffects
108   Записывает в Args.StartLayer значение LayerId
109   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs(static_cast<float>(AllottedGeometry.Size.Y) - MajorTickHeight)
110   Записывает в Args.MajorTickHeight значение MajorTickHeight
113   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, Args)
116   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.f );
122   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
124   Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
125   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
128   Объявляет — const float HandleStart = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal()) - 7.0f;
129   Объявляет — const float HandleEnd = HandleStart + 13.0f;
131   Объявляет — const int32 ArrowLayer = LayerId + 2;
132   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(HandleEnd - HandleStart, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(HandleStart, 0.f)));
133   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
135   Записывает в ScrubColor.A значение ScrubColor.A * 0.75f
136   Обновляет ScrubColor.B операцией *= с 0.1f
137   Обновляет ScrubColor.G операцией *= с 0.2f
140   Объявляет — const FSlateBrush* Brush = (bMirrorLabels ? ScrubHandleUpBrush : ScrubHandleDownBrush);
142   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor )
153   Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString(TimeSliderArgs.ScrubPosition.Get().GetFrame().Value);
154   Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
156   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
157   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
160   Объявляет — constexpr float TextOffsetPx = 2.f;
161   Объявляет — const bool bDrawLeft = (static_cast<float>(AllottedGeometry.Size.X) - HandleEnd) < (TextSize.X + 14.f) - TextOffsetPx;
162   Объявляет — const float TextPosition = bDrawLeft ? HandleStart - static_cast<float>(TextSize.X) - TextOffsetPx : HandleEnd + TextOffsetPx;
164   Объявляет — FVector2D TextOffset(TextPosition, Args.bMirrorLabels ? TextSize.Y - 6.f : Args.AllottedGeometry.Size.Y - (Args.MajorTickHeight + TextSize.Y));
166   Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer + 1, Args.AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, Args.DrawEffects, Args.TickColor )
177   Возвращает ArrowLayer
180 Возвращает LayerId
```

<a id="sym-635728"></a>

## FGeometryCacheTimeSlideController::OnPaintViewArea

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 183 · function

```
int32 FGeometryCacheTimeSlideController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 183–245

```
185 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
187 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
188 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
190 Если (Args.PlaybackRangeArgs.IsSet())
192   Объявляет — FPaintPlaybackRangeArgs PaintArgs = Args.PlaybackRangeArgs.GetValue();
193   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
194   Записывает в PaintArgs.SolidFillOpacity значение 0.2f
195   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
198 Если (Args.bDisplayTickLines)
200   Объявляет — static FLinearColor TickColor(0.1f, 0.1f, 0.1f, 0.3f);
203   Объявляет — FDrawTickArgs DrawTickArgs;
205   Записывает в DrawTickArgs.AllottedGeometry значение AllottedGeometry
206   Записывает в DrawTickArgs.bMirrorLabels значение false
207   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
208   Записывает в DrawTickArgs.TickColor значение TickColor
209   Записывает в DrawTickArgs.CullingRect значение MyCullingRect
210   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
212   Записывает в DrawTickArgs.StartLayer значение LayerId - 1
214   Записывает в DrawTickArgs.TickOffset значение 0.0f
215   Записывает в DrawTickArgs.MajorTickHeight значение static_cast<float>(AllottedGeometry.Size.Y)
218   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, DrawTickArgs)
221 Если (Args.bDisplayScrubPosition)
224   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal());
226   Объявляет — TArray<FVector2D> LinePoints;
228   Вызывает LinePoints.AddUninitialized(2)
229   Записывает в LinePoints[0] значение FVector2D(0.0f, 0.0f)
230   Записывает в LinePoints[1] значение FVector2D(0.0f, FMath::FloorToFloat(AllottedGeometry.Size.Y))
233   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f))), LinePoints, DrawEffects, FLinearColor(1.f, 1.f, 1.f, .5f), false )
244 Возвращает LayerId
```

<a id="sym-635729"></a>

## FGeometryCacheTimeSlideController::OnMouseButtonDown

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 247 · function

```
FReply FGeometryCacheTimeSlideController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 247–253

```
249 Записывает в DistanceDragged значение 0
250 Записывает в MouseDownPosition[0] значение MouseDownPosition[1] = MouseEvent.GetScreenSpacePosition()
251 Записывает в MouseDownGeometry значение MyGeometry
252 Возвращает FReply::Unhandled()
```

<a id="sym-635730"></a>

## FGeometryCacheTimeSlideController::OnMouseButtonUp

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 255 · function

```
FReply FGeometryCacheTimeSlideController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 255–338

```
257 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && WidgetOwner.HasMouseCapture();
258 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && WidgetOwner.HasMouseCapture() && TimeSliderArgs.AllowZoom;
260 Объявляет — FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
261 Объявляет — FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
263 Если (bHandleRightMouseButton)
265   Если (!bPanning && DistanceDragged == 0.0f)
267     Возвращает WeakTimeline.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture()
270   Записывает в bPanning значение false
271   Записывает в DistanceDragged значение 0.f
273   Возвращает FReply::Handled().ReleaseMouseCapture()
275 Иначе
275   Если (bHandleLeftMouseButton)
277     Если (MouseDragType == DRAG_PLAYBACK_START)
279       Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
281     Иначе
281       Если (MouseDragType == DRAG_PLAYBACK_END)
283         Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
285       Иначе
285         Если (MouseDragType == DRAG_SELECTION_START)
287           Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
289         Иначе
289           Если (MouseDragType == DRAG_SELECTION_END)
291             Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
293           Иначе
293             Если (MouseDragType == DRAG_SETTING_RANGE)
296               Объявляет — FFrameTime MouseDownStart = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen);
298               Объявляет — const bool bCanZoomIn = MouseTime > MouseDownStart;
299               Объявляет — const bool bCanZoomOut = ViewRangeStack.Num() > 0;
300               Если (bCanZoomIn || bCanZoomOut)
302                 Объявляет — TRange<double> ViewRange = TimeSliderArgs.ViewRange.Get();
303                 Если (!bCanZoomIn)
305                   Записывает в ViewRange значение ViewRangeStack.Pop()
308                 Если (bCanZoomIn)
311                   Вызывает ViewRangeStack.Add(ViewRange)
313                   Записывает в ViewRange значение TRange<double>(MouseDownStart.FrameNumber / GetTickResolution(), MouseTime.FrameNumber / GetTickResolution())
316                 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(ViewRange, EViewRangeInterpolation::Immediate)
317                 Если (!TimeSliderArgs.ViewRange.IsBound())
320                   Вызывает TimeSliderArgs.ViewRange.Set(ViewRange)
324             Иначе
326               Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
328               Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/false)
331     Записывает в MouseDragType значение DRAG_NONE
332     Записывает в DistanceDragged значение 0.f
334     Возвращает FReply::Handled().ReleaseMouseCapture()
337 Возвращает FReply::Unhandled()
```

<a id="sym-635731"></a>

## FGeometryCacheTimeSlideController::OnMouseButtonDoubleClick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 340 · function

```
FReply FGeometryCacheTimeSlideController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает FReply::Unhandled()
```

<a id="sym-635732"></a>

## FGeometryCacheTimeSlideController::OnMouseMove

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 345 · function

```
FReply FGeometryCacheTimeSlideController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 345–480

```
347 Объявляет — const bool bHandleLeftMouseButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
348 Объявляет — const bool bHandleRightMouseButton = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
350 Если (bHandleRightMouseButton)
352   Если (!bPanning)
354     Обновляет DistanceDragged операцией += с static_cast<float>(FMath::Abs(MouseEvent.GetCursorDelta().X))
355     Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
357       Записывает в bPanning значение true
360   Иначе
362     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
363     Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
364     Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
366     Объявляет — const FScrubRangeToScreen ScaleInfo(LocalViewRange, MyGeometry.Size);
367     Объявляет — const FVector2D ScreenDelta = MouseEvent.GetCursorDelta();
368     Объявляет — FVector2D InputDelta;
369     Записывает в InputDelta.X значение ScreenDelta.X / ScaleInfo.PixelsPerInput
371     Объявляет — double NewViewOutputMin = LocalViewRangeMin - InputDelta.X;
372     Объявляет — double NewViewOutputMax = LocalViewRangeMax - InputDelta.X;
374     Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
375     Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Immediate)
378 Иначе
378   Если (bHandleLeftMouseButton)
380     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
381     Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, MyGeometry.Size);
382     Обновляет DistanceDragged операцией += с static_cast<float>(FMath::Abs(MouseEvent.GetCursorDelta().X))
384     Если (MouseDragType == DRAG_NONE)
386       Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
388         Объявляет — const FFrameTime MouseDownFree = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen, false);
390         Объявляет — const FFrameRate FrameResolution = GetTickResolution();
391         Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
392         Объявляет — const float MouseDownPixel = RangeToScreen.InputToLocalX(MouseDownFree / FrameResolution);
393         Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(MouseDownPixel);
395         Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
396         Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
399         Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, MouseDownPixel))
402           Записывает в MouseDragType значение DRAG_SELECTION_END
403           Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
405         Иначе
405           Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, MouseDownPixel))
408             Записывает в MouseDragType значение DRAG_SELECTION_START
409             Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
411           Иначе
411             Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, MouseDownPixel))
414               Записывает в MouseDragType значение DRAG_PLAYBACK_END
415               Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
417             Иначе
417               Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, MouseDownPixel))
420                 Записывает в MouseDragType значение DRAG_PLAYBACK_START
421                 Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
423               Иначе
423                 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Control))
425                   Записывает в MouseDragType значение DRAG_SETTING_RANGE
427                 Иначе
429                   Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
430                   Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
434     Иначе
436       Объявляет — FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
439       Если (MouseDragType == DRAG_PLAYBACK_START)
441         Вызывает SetPlaybackRangeStart(MouseTime.FrameNumber)
444       Иначе
444         Если (MouseDragType == DRAG_PLAYBACK_END)
446           Вызывает SetPlaybackRangeEnd(MouseTime.FrameNumber - 1)
448         Иначе
448           Если (MouseDragType == DRAG_SELECTION_START)
450             Вызывает SetSelectionRangeStart(MouseTime.FrameNumber)
453           Иначе
453             Если (MouseDragType == DRAG_SELECTION_END)
455               Вызывает SetSelectionRangeEnd(MouseTime.FrameNumber)
457             Иначе
457               Если (MouseDragType == DRAG_SCRUBBING_TIME)
460                 Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/true)
462               Иначе
462                 Если (MouseDragType == DRAG_SETTING_RANGE)
464                   Записывает в MouseDownPosition[1] значение MouseEvent.GetScreenSpacePosition()
466                 Иначе
466                   Если (MouseDragType == DRAG_TIME)
468                     Возвращает FReply::Unhandled()
473 Если (DistanceDragged != 0.f && (bHandleLeftMouseButton || bHandleRightMouseButton))
475   Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
478 Возвращает FReply::Handled()
```

<a id="sym-635733"></a>

## FGeometryCacheTimeSlideController::OnMouseWheel

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 482 · function

```
FReply FGeometryCacheTimeSlideController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 482–503

```
484 Объявляет — TOptional<TRange<float>> NewTargetRange;
486 Если (TimeSliderArgs.AllowZoom && MouseEvent.IsControlDown())
488   Объявляет — const float MouseFractionX = static_cast<float>(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X);
490   Объявляет — const float ZoomDelta = -0.2f * MouseEvent.GetWheelDelta();
491   Если (ZoomByDelta(ZoomDelta, MouseFractionX))
493     Возвращает FReply::Handled()
496 Иначе
496   Если (MouseEvent.IsShiftDown())
498     Вызывает PanByDelta(-MouseEvent.GetWheelDelta())
499     Возвращает FReply::Handled()
502 Возвращает FReply::Unhandled()
```

<a id="sym-635734"></a>

## FGeometryCacheTimeSlideController::OnCursorQuery

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 505 · function

```
FCursorReply FGeometryCacheTimeSlideController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 505–536

```
507 Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
509 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
510 Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
511 Объявляет — const float HitTestPixel = static_cast<float>(MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition()).X);
512 Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(HitTestPixel);
514 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
515 Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
517 Если (MouseDragType == DRAG_SCRUBBING_TIME)
519   Возвращает FCursorReply::Unhandled()
523 Если ((MouseDragType == DRAG_PLAYBACK_END) || (MouseDragType == DRAG_PLAYBACK_START) || (MouseDragType == DRAG_SELECTION_START) || (MouseDragType == DRAG_SELECTION_END) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, HitTestPixel)) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, HitTestPixel)))
532   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
535 Возвращает FCursorReply::Unhandled()
```

<a id="sym-635735"></a>

## FGeometryCacheTimeSlideController::SetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 538 · function

```
void FGeometryCacheTimeSlideController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 538–565

```
541 Объявляет — double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
542 Объявляет — TRange<double> ExistingViewRange = TimeSliderArgs.ViewRange.Get();
544 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
546   Если (NewRangeMin > NewRangeMax - MinVisibleTimeRange)
548     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
551 Иначе
551   Если (NewRangeMax < NewRangeMin + MinVisibleTimeRange)
553     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
557 Объявляет — const TRange<double> NewRange = TRange<double>(NewRangeMin, NewRangeMax);
558 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(NewRange, Interpolation)
560 Если (!TimeSliderArgs.ViewRange.IsBound())
563   Вызывает TimeSliderArgs.ViewRange.Set(NewRange)
```

<a id="sym-635736"></a>

## FGeometryCacheTimeSlideController::SetClampRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 567 · function

```
void FGeometryCacheTimeSlideController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 567–578

```
569 Объявляет — const TRange<double> NewRange(NewRangeMin, NewRangeMax);
571 Вызывает TimeSliderArgs.OnClampRangeChanged.ExecuteIfBound(NewRange)
573 Если (!TimeSliderArgs.ClampRange.IsBound())
576   Вызывает TimeSliderArgs.ClampRange.Set(NewRange)
```

<a id="sym-635737"></a>

## FGeometryCacheTimeSlideController::SetPlayRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 580 · function

```
void FGeometryCacheTimeSlideController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 580–593

```
582 Вызывает check(RangeDuration >= 0)
584 Объявляет — const TRange<FFrameNumber> NewRange(RangeStart, RangeStart + RangeDuration);
586 Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
588 Если (!TimeSliderArgs.PlaybackRange.IsBound())
591   Вызывает TimeSliderArgs.PlaybackRange.Set(NewRange)
```

<a id="sym-635738"></a>

## FGeometryCacheTimeSlideController::ClampViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 595 · function

```
void FGeometryCacheTimeSlideController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

AST · строки 595–616

```
597 Объявляет — bool bNeedsClampSet = false;
598 Объявляет — double NewClampRangeMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
599 Если (NewRangeMin < TimeSliderArgs.ClampRange.Get().GetLowerBoundValue())
601   Записывает в NewClampRangeMin значение NewRangeMin
602   Записывает в bNeedsClampSet значение true
605 Объявляет — double NewClampRangeMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
606 Если (NewRangeMax > TimeSliderArgs.ClampRange.Get().GetUpperBoundValue())
608   Записывает в NewClampRangeMax значение NewRangeMax
609   Записывает в bNeedsClampSet значение true
612 Если (bNeedsClampSet)
614   Вызывает SetClampRange(NewClampRangeMin, NewClampRangeMax)
```

<a id="sym-635739"></a>

## FGeometryCacheTimeSlideController::ZoomByDelta

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 618 · function

```
bool FGeometryCacheTimeSlideController::ZoomByDelta(float InDelta,float MousePositionFraction)
```

AST · строки 618–637

```
620 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
621 Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
622 Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
623 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
624 Объявляет — const double OutputChange = OutputViewSize * InDelta;
626 Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MousePositionFraction);
627 Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.f - MousePositionFraction));
629 Если (NewViewOutputMin < NewViewOutputMax)
631   Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
632   Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
633   Возвращает true
636 Возвращает false
```

<a id="sym-635740"></a>

## FGeometryCacheTimeSlideController::PanByDelta

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 639 · function

```
void FGeometryCacheTimeSlideController::PanByDelta(float InDelta)
```

AST · строки 639–654

```
641 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
643 Объявляет — const double CurrentMin = LocalViewRange.GetLowerBoundValue();
644 Объявляет — const double CurrentMax = LocalViewRange.GetUpperBoundValue();
647 Обновляет InDelta операцией *= с ScrubConstants::ScrollPanFraction * static_cast<float>(CurrentMax - CurrentMin)
649 Объявляет — double NewViewOutputMin = CurrentMin + InDelta;
650 Объявляет — double NewViewOutputMax = CurrentMax + InDelta;
652 Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
653 Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
```

<a id="sym-635741"></a>

## FGeometryCacheTimeSlideController::GetFrameTimeFromMouse

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 656 · function

```
FFrameTime FGeometryCacheTimeSlideController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

AST · строки 656–660

```
658 Объявляет — FScrubRangeToScreen ScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), Geometry.Size);
659 Возвращает ComputeFrameTimeFromMouse(Geometry, ScreenSpacePosition, ScrubRangeToScreen)
```

<a id="sym-635742"></a>

## FGeometryCacheTimeSlideController::CommitScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 662 · function

```
void FGeometryCacheTimeSlideController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

AST · строки 662–671

```
665 Если (!TimeSliderArgs.ScrubPosition.IsBound())
667   Вызывает TimeSliderArgs.ScrubPosition.Set(NewValue)
670 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(NewValue, bIsScrubbing, /*bEvaluate*/ true)
```

<a id="sym-635743"></a>

## FGeometryCacheTimeSlideController::DrawTicks

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 673 · function

```
void FGeometryCacheTimeSlideController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 673–766

```
675 Объявляет — TSharedPtr<SGeometryCacheTimeline> Timeline = WeakTimeline.Pin();
676 Если (!Timeline.IsValid())
678   Завершает вызов без значения
681 Если (!FMath::IsFinite(ViewRange.GetLowerBoundValue()) || !FMath::IsFinite(ViewRange.GetUpperBoundValue()))
683   Завершает вызов без значения
686 Объявляет — FFrameRate FrameResolution = GetTickResolution();
687 Объявляет — FPaintGeometry PaintGeometry = InArgs.AllottedGeometry.ToPaintGeometry();
688 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
690 Объявляет — double MajorGridStep = 0.0;
691 Объявляет — int32 MinorDivisions = 0;
692 Если (!Timeline->GetGridMetrics(static_cast<float>(InArgs.AllottedGeometry.Size.X), MajorGridStep, MinorDivisions))
694   Завершает вызов без значения
697 Если (InArgs.bOnlyDrawMajorTicks)
699   Записывает в MinorDivisions значение 0
702 Объявляет — TArray<FVector2D> LinePoints;
703 Вызывает LinePoints.SetNumUninitialized(2)
705 Объявляет — const bool bAntiAliasLines = false;
707 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
708 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
710 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
712   Объявляет — float MajorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine);
714   Записывает в LinePoints[0] значение FVector2D(MajorLinePx, InArgs.TickOffset)
715   Записывает в LinePoints[1] значение FVector2D(MajorLinePx, InArgs.TickOffset + InArgs.MajorTickHeight)
718   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
728   Если (!InArgs.bOnlyDrawMajorTicks)
730     Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString((CurrentMajorLine * FrameResolution).RoundToFrame().Value);
733     Объявляет — FVector2D TextOffset(MajorLinePx + 5.f, InArgs.bMirrorLabels ? 3.f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - (InArgs.MajorTickHeight + 3.f)));
734     Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer + 1, InArgs.AllottedGeometry.ToPaintGeometry(InArgs.AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor * 0.65f )
745   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
748     Объявляет — const float MinorTickHeight = ((MinorDivisions % 2 == 0) && (Step % (MinorDivisions / 2)) == 0) ? 6.0f : 2.0f;
749     Объявляет — const float MinorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine + Step * MajorGridStep / MinorDivisions);
751     Записывает в LinePoints[0] значение FVector2D(MinorLinePx, InArgs.bMirrorLabels ? 0.0f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - MinorTickHeight))
752     Записывает в LinePoints[1] значение FVector2D(MinorLinePx, LinePoints[0].Y + MinorTickHeight)
755     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
```

<a id="sym-635744"></a>

## FGeometryCacheTimeSlideController::DrawSelectionRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 768 · function

```
int32 FGeometryCacheTimeSlideController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 768–810

```
770 Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / GetTickResolution();
772 Если (!SelectionRange.IsEmpty() && SelectionRange.HasLowerBound() && SelectionRange.HasUpperBound())
774   Объявляет — const float SelectionRangeL = RangeToScreen.InputToLocalX(SelectionRange.GetLowerBoundValue()) - 1;
775   Объявляет — const float SelectionRangeR = RangeToScreen.InputToLocalX(SelectionRange.GetUpperBoundValue()) + 1;
776   Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
778   Если (Args.SolidFillOpacity > 0.f)
780     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(SelectionRangeR - SelectionRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeL, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor.CopyWithNewOpacity(Args.SolidFillOpacity) )
790   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, DrawColor )
799   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, DrawColor )
809 Возвращает LayerId + 1
```

<a id="sym-635745"></a>

## FGeometryCacheTimeSlideController::DrawPlaybackRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 812 · function

```
int32 FGeometryCacheTimeSlideController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 812–864

```
814 Если (!TimeSliderArgs.PlaybackRange.IsSet())
816   Возвращает LayerId
819 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
821 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
822 Объявляет — FFrameRate TickResolution = GetTickResolution();
823 Объявляет — const float PlaybackRangeL = RangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
824 Объявляет — const float PlaybackRangeR = RangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1;
826 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, FColor(32, 128, 32, OpacityBlend) // 120, 75, 50 (HSV) )
835 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, FColor(128, 32, 32, OpacityBlend) // 0, 75, 50 (HSV) )
845 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(PlaybackRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(0.f, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.f) )
854 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X - PlaybackRangeR, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeR, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.f) )
863 Возвращает LayerId + 1
```

<a id="sym-635746"></a>

## FGeometryCacheTimeSlideController::HitTestRangeStart

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 866 · function

```
bool FGeometryCacheTimeSlideController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 866–879

```
868 Если (Range.HasLowerBound())
870   Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
871   Объявляет — const float RangeStartPixel = RangeToScreen.InputToLocalX(Range.GetLowerBoundValue());
874   Возвращает HitPixel >= RangeStartPixel - MouseTolerance - DragToleranceSlateUnits && HitPixel <= RangeStartPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits
878 Возвращает false
```

<a id="sym-635747"></a>

## FGeometryCacheTimeSlideController::HitTestRangeEnd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 881 · function

```
bool FGeometryCacheTimeSlideController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 881–894

```
883 Если (Range.HasUpperBound())
885   Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
886   Объявляет — const float RangeEndPixel = RangeToScreen.InputToLocalX(Range.GetUpperBoundValue());
889   Возвращает HitPixel >= RangeEndPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits && HitPixel <= RangeEndPixel + MouseTolerance + DragToleranceSlateUnits
893 Возвращает false
```

<a id="sym-635748"></a>

## FGeometryCacheTimeSlideController::SetPlaybackRangeStart

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 896 · function

```
void FGeometryCacheTimeSlideController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

AST · строки 896–904

```
898 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
900 Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange))
902   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, PlaybackRange.GetUpperBound()))
```

<a id="sym-635749"></a>

## FGeometryCacheTimeSlideController::SetPlaybackRangeEnd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 906 · function

```
void FGeometryCacheTimeSlideController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

AST · строки 906–914

```
908 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
910 Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
912   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(PlaybackRange.GetLowerBound(), NewEnd))
```

<a id="sym-635750"></a>

## FGeometryCacheTimeSlideController::SetSelectionRangeStart

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 916 · function

```
void FGeometryCacheTimeSlideController::SetSelectionRangeStart(FFrameNumber NewStart)
```

AST · строки 916–928

```
918 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
920 Если (SelectionRange.IsEmpty())
922   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, NewStart + 1))
924 Иначе
924   Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(SelectionRange))
926     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, SelectionRange.GetUpperBound()))
```

<a id="sym-635751"></a>

## FGeometryCacheTimeSlideController::SetSelectionRangeEnd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 930 · function

```
void FGeometryCacheTimeSlideController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

AST · строки 930–942

```
932 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
934 Если (SelectionRange.IsEmpty())
936   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewEnd - 1, NewEnd))
938 Иначе
938   Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
940     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(SelectionRange.GetLowerBound(), NewEnd))
```

<a id="sym-635752"></a>

## FGeometryCacheTimeSlideController::ComputeFrameTimeFromMouse

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 944 · function

```
FFrameTime FGeometryCacheTimeSlideController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping) const
```

AST · строки 944–950

```
946 Объявляет — const FVector2D CursorPos = Geometry.AbsoluteToLocal(ScreenSpacePosition);
947 Объявляет — const double MouseValue = RangeToScreen.LocalXToInput(static_cast<float>(CursorPos.X));
949 Возвращает MouseValue * GetTickResolution()
```

<a id="sym-635753"></a>

## FGeometryCacheTimeSlideController::GetHitTestScrubberPixelRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 952 · function

```
FGeometryCacheTimeSlideController::FScrubPixelRange FGeometryCacheTimeSlideController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 952–956

```
954 Объявляет — constexpr float DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
955 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen, DragToleranceSlateUnits + MouseTolerance)
```

<a id="sym-635754"></a>

## FGeometryCacheTimeSlideController::GetScrubberPixelRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 958 · function

```
FGeometryCacheTimeSlideController::FScrubPixelRange FGeometryCacheTimeSlideController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 958–961

```
960 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen)
```

<a id="sym-635755"></a>

## FGeometryCacheTimeSlideController::GetScrubberPixelRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.cpp, строка 963 · function

```
FGeometryCacheTimeSlideController::FScrubPixelRange FGeometryCacheTimeSlideController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels) const
```

AST · строки 963–995

```
965 Объявляет — const FFrameNumber Frame = ScrubTime.FloorToFrame();
967 Объявляет — float StartPixel = RangeToScreen.InputToLocalX(Frame / Resolution);
968 Объявляет — float EndPixel = RangeToScreen.InputToLocalX((Frame + 1) / Resolution);
971 Объявляет — const float RoundedStartPixel = static_cast<float>(FMath::RoundToInt(StartPixel));
972 Обновляет EndPixel операцией -= с (StartPixel - RoundedStartPixel)
974 Записывает в StartPixel значение RoundedStartPixel
975 Записывает в EndPixel значение FMath::Max(EndPixel, StartPixel + 1)
978 Объявляет — FScrubPixelRange Range;
980 Объявляет — float MinScrubSize = 14.f;
981 Записывает в Range.bClamped значение EndPixel - StartPixel < MinScrubSize
982 Записывает в Range.Range значение TRange<float>(StartPixel, EndPixel)
983 Если (Range.bClamped)
985   Записывает в Range.HandleRange значение TRange<float>( (StartPixel + EndPixel - MinScrubSize) * .5f, (StartPixel + EndPixel + MinScrubSize) * .5f)
989 Иначе
991   Записывает в Range.HandleRange значение Range.Range
994 Возвращает Range
```

<a id="sym-635756"></a>

## FGeometryCacheTimeSlideController::FGeometryCacheTimeSlideController

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 21 · prototype

```
FGeometryCacheTimeSlideController::FGeometryCacheTimeSlideController(const FTimeSliderArgs & InArgs,TWeakPtr<SGeometryCacheTimeline> GeometryCacheTimeline)
```

[Разбор связанной реализации](symbols-0636.md#sym-635725)

<a id="sym-635757"></a>

## FGeometryCacheTimeSlideController::~FGeometryCacheTimeSlideController

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 22 · prototype

```
FGeometryCacheTimeSlideController::~FGeometryCacheTimeSlideController()
```

[Разбор связанной реализации](symbols-0636.md#sym-635726)

<a id="sym-635758"></a>

## FGeometryCacheTimeSlideController::OnPaintTimeSlider

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 25 · prototype

```
int32 FGeometryCacheTimeSlideController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635727)

Комментарий исходника

```
ITimeSliderController Interface
```

<a id="sym-635759"></a>

## FGeometryCacheTimeSlideController::OnPaintViewArea

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 26 · prototype

```
int32 FGeometryCacheTimeSlideController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635728)

<a id="sym-635760"></a>

## FGeometryCacheTimeSlideController::OnMouseButtonDown

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 27 · prototype

```
FReply FGeometryCacheTimeSlideController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635729)

<a id="sym-635761"></a>

## FGeometryCacheTimeSlideController::OnMouseButtonUp

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 28 · prototype

```
FReply FGeometryCacheTimeSlideController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635730)

<a id="sym-635762"></a>

## FGeometryCacheTimeSlideController::OnMouseButtonDoubleClick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 29 · prototype

```
FReply FGeometryCacheTimeSlideController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635731)

<a id="sym-635763"></a>

## FGeometryCacheTimeSlideController::OnMouseMove

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 30 · prototype

```
FReply FGeometryCacheTimeSlideController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635732)

<a id="sym-635764"></a>

## FGeometryCacheTimeSlideController::OnMouseWheel

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 31 · prototype

```
FReply FGeometryCacheTimeSlideController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635733)

<a id="sym-635765"></a>

## FGeometryCacheTimeSlideController::OnCursorQuery

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 32 · prototype

```
FCursorReply FGeometryCacheTimeSlideController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635734)

<a id="sym-635766"></a>

## FGeometryCacheTimeSlideController::SetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 33 · prototype

```
void FGeometryCacheTimeSlideController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-0636.md#sym-635735)

<a id="sym-635767"></a>

## FGeometryCacheTimeSlideController::SetClampRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 34 · prototype

```
void FGeometryCacheTimeSlideController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

[Разбор связанной реализации](symbols-0636.md#sym-635736)

<a id="sym-635768"></a>

## FGeometryCacheTimeSlideController::SetPlayRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 35 · prototype

```
void FGeometryCacheTimeSlideController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

[Разбор связанной реализации](symbols-0636.md#sym-635737)

<a id="sym-635769"></a>

## FGeometryCacheTimeSlideController::GetDisplayRate

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 36 · function

```
FFrameRate FGeometryCacheTimeSlideController::GetDisplayRate() const
```

Возвращает результат TimeSliderArgs.DisplayRate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TimeSliderArgs.DisplayRate.Get()
```

<a id="sym-635770"></a>

## FGeometryCacheTimeSlideController::GetTickResolution

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 37 · function

```
FFrameRate FGeometryCacheTimeSlideController::GetTickResolution() const
```

Возвращает результат TimeSliderArgs.TickResolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TimeSliderArgs.TickResolution.Get()
```

<a id="sym-635771"></a>

## FGeometryCacheTimeSlideController::GetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 38 · function

```
FAnimatedRange FGeometryCacheTimeSlideController::GetViewRange() const
```

Возвращает результат TimeSliderArgs.ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TimeSliderArgs.ViewRange.Get()
```

<a id="sym-635772"></a>

## FGeometryCacheTimeSlideController::GetClampRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 39 · function

```
FAnimatedRange FGeometryCacheTimeSlideController::GetClampRange() const
```

Возвращает результат TimeSliderArgs.ClampRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TimeSliderArgs.ClampRange.Get()
```

<a id="sym-635773"></a>

## FGeometryCacheTimeSlideController::GetPlayRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 40 · function

```
TRange<FFrameNumber> FGeometryCacheTimeSlideController::GetPlayRange() const
```

AST · строки 40–40

```
40 Возвращает TimeSliderArgs.PlaybackRange.Get(TRange<FFrameNumber>())
```

<a id="sym-635774"></a>

## FGeometryCacheTimeSlideController::GetScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 41 · function

```
FFrameTime FGeometryCacheTimeSlideController::GetScrubPosition() const
```

Возвращает результат TimeSliderArgs.ScrubPosition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TimeSliderArgs.ScrubPosition.Get()
```

<a id="sym-635775"></a>

## FGeometryCacheTimeSlideController::SetScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 42 · function

```
void FGeometryCacheTimeSlideController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

Передаёт управление TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound с аргументами InTime, false, bEvaluate. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(InTime, false, bEvaluate)
```

<a id="sym-635776"></a>

## FGeometryCacheTimeSlideController::ClampViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 51 · prototype

```
void FGeometryCacheTimeSlideController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

[Разбор связанной реализации](symbols-0636.md#sym-635738)

Комментарий исходника

```
Clamp the given range to the clamp range

@param NewRangeMin		The new lower bound of the range
@param NewRangeMax		The new upper bound of the range
```

<a id="sym-635777"></a>

## FGeometryCacheTimeSlideController::ZoomByDelta

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 59 · prototype

```
bool FGeometryCacheTimeSlideController::ZoomByDelta(float InDelta,float MousePositionFraction=0.5f)
```

[Разбор связанной реализации](symbols-0636.md#sym-635739)

Комментарий исходника

```
Zoom the range by a given delta.

@param InDelta					The total amount to zoom by (+ve = zoom out, -ve = zoom in)
@param MousePositionFraction		Bias to apply to lower/upper extents of the range. (0 = lower, 0.5 = equal, 1 = upper)
```

<a id="sym-635778"></a>

## FGeometryCacheTimeSlideController::PanByDelta

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 66 · prototype

```
void FGeometryCacheTimeSlideController::PanByDelta(float InDelta)
```

[Разбор связанной реализации](symbols-0636.md#sym-635740)

Комментарий исходника

```
Pan the range by a given delta

@param InDelta		The total amount to pan by (+ve = pan forwards in time, -ve = pan backwards in time)
```

<a id="sym-635779"></a>

## FGeometryCacheTimeSlideController::GetFrameTimeFromMouse

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 69 · prototype

```
FFrameTime FGeometryCacheTimeSlideController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635741)

Комментарий исходника

```
Determine frame time from a mouse position
```

<a id="sym-635780"></a>

## FGeometryCacheTimeSlideController::CommitScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 78 · prototype

```
void FGeometryCacheTimeSlideController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0636.md#sym-635742)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position

@param NewValue				Value resulting from the user's interaction
@param bIsScrubbing			True if done via scrubbing, false if just releasing scrubbing
```

<a id="sym-635781"></a>

## FGeometryCacheTimeSlideController::DrawTicks

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 88 · prototype

```
void FGeometryCacheTimeSlideController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635743)

Комментарий исходника

```
Draw time tick marks

@param OutDrawElements	List to add draw elements to
@param ViewRange			The currently visible time range in seconds
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-635782"></a>

## FGeometryCacheTimeSlideController::DrawSelectionRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 95 · prototype

```
int32 FGeometryCacheTimeSlideController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635744)

Комментарий исходника

```
Draw the selection range.

@return The new layer ID.
```

<a id="sym-635783"></a>

## FGeometryCacheTimeSlideController::DrawPlaybackRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 102 · prototype

```
int32 FGeometryCacheTimeSlideController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635745)

Комментарий исходника

```
Draw the playback range.

@return the new layer ID
```

<a id="sym-635784"></a>

## FGeometryCacheTimeSlideController::HitTestRangeStart

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 107 · prototype

```
bool FGeometryCacheTimeSlideController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635746)

Комментарий исходника

```
Hit test the lower bound of a range
```

<a id="sym-635785"></a>

## FGeometryCacheTimeSlideController::HitTestRangeEnd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 112 · prototype

```
bool FGeometryCacheTimeSlideController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635747)

Комментарий исходника

```
Hit test the upper bound of a range
```

<a id="sym-635786"></a>

## FGeometryCacheTimeSlideController::SetPlaybackRangeStart

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 114 · prototype

```
void FGeometryCacheTimeSlideController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-0636.md#sym-635748)

<a id="sym-635787"></a>

## FGeometryCacheTimeSlideController::SetPlaybackRangeEnd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 115 · prototype

```
void FGeometryCacheTimeSlideController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-0636.md#sym-635749)

<a id="sym-635788"></a>

## FGeometryCacheTimeSlideController::SetSelectionRangeStart

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 117 · prototype

```
void FGeometryCacheTimeSlideController::SetSelectionRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-0636.md#sym-635750)

<a id="sym-635789"></a>

## FGeometryCacheTimeSlideController::SetSelectionRangeEnd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 118 · prototype

```
void FGeometryCacheTimeSlideController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-0636.md#sym-635751)

<a id="sym-635790"></a>

## FGeometryCacheTimeSlideController::ComputeFrameTimeFromMouse

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 120 · prototype

```
FFrameTime FGeometryCacheTimeSlideController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping=true) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635752)

<a id="sym-635791"></a>

## FGeometryCacheTimeSlideController::GetHitTestScrubberPixelRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 130 · prototype

```
FScrubPixelRange FGeometryCacheTimeSlideController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635753)

<a id="sym-635792"></a>

## FGeometryCacheTimeSlideController::GetScrubberPixelRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 132 · prototype

```
FScrubPixelRange FGeometryCacheTimeSlideController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635754)

<a id="sym-635793"></a>

## FGeometryCacheTimeSlideController::GetScrubberPixelRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimeSliderController.h, строка 133 · prototype

```
FScrubPixelRange FGeometryCacheTimeSlideController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels=0.f) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635755)

<a id="sym-635794"></a>

## FGeometryCacheTimelineBindingAsset::FGeometryCacheTimelineBindingAsset

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 11 · function

```
FGeometryCacheTimelineBindingAsset::FGeometryCacheTimelineBindingAsset(TWeakObjectPtr<UGeometryCacheComponent> InPreviewComponent)
```

AST · строки 11–19

```
12 Инициализирует — :PreviewComponent(InPreviewComponent)
14 Если (InPreviewComponent.IsValid())
16   Записывает в PlaybackRange значение FAnimatedRange(0.0, (double)InPreviewComponent->GetDuration())
17   Вызывает SetViewRange(PlaybackRange)
```

<a id="sym-635795"></a>

## FGeometryCacheTimelineBindingAsset::GetFrameRate

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 21 · function

```
FFrameRate FGeometryCacheTimelineBindingAsset::GetFrameRate() const
```

AST · строки 21–24

```
23 Возвращает FFrameRate(FMath::RoundToInt32((float)PreviewComponent.Pin()->GetNumberOfFrames() / PreviewComponent.Pin()->GetDuration()), 1)
```

<a id="sym-635796"></a>

## FGeometryCacheTimelineBindingAsset::GetTickResolution

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 26 · function

```
int32 FGeometryCacheTimelineBindingAsset::GetTickResolution() const
```

Возвращает результат int32 с аргументами 1000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает int32(1000)
```

<a id="sym-635797"></a>

## FGeometryCacheTimelineBindingAsset::GetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 31 · function

```
FAnimatedRange FGeometryCacheTimelineBindingAsset::GetViewRange() const
```

AST · строки 31–34

```
33 Возвращает ViewRange
```

<a id="sym-635798"></a>

## FGeometryCacheTimelineBindingAsset::SetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 36 · function

```
void FGeometryCacheTimelineBindingAsset::SetViewRange(TRange<double> InRange)
```

AST · строки 36–48

```
38 Записывает в ViewRange значение InRange
40 Если (WorkingRange.HasLowerBound() && WorkingRange.HasUpperBound())
42   Записывает в WorkingRange значение TRange<double>::Hull(WorkingRange, ViewRange)
44 Иначе
46   Записывает в WorkingRange значение ViewRange
```

<a id="sym-635799"></a>

## FGeometryCacheTimelineBindingAsset::GetWorkingRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 50 · function

```
FAnimatedRange FGeometryCacheTimelineBindingAsset::GetWorkingRange() const
```

AST · строки 50–53

```
52 Возвращает WorkingRange
```

<a id="sym-635800"></a>

## FGeometryCacheTimelineBindingAsset::GetPlaybackRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 55 · function

```
TRange<FFrameNumber> FGeometryCacheTimelineBindingAsset::GetPlaybackRange() const
```

AST · строки 55–59

```
57 Объявляет — const int32 Resolution = GetTickResolution();
58 Возвращает TRange<FFrameNumber>(FFrameNumber(FMath::RoundToInt32(PlaybackRange.GetLowerBoundValue() * (double)Resolution)), FFrameNumber(FMath::RoundToInt32(PlaybackRange.GetUpperBoundValue() * (double)Resolution)))
```

<a id="sym-635801"></a>

## FGeometryCacheTimelineBindingAsset::GetScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 61 · function

```
FFrameNumber FGeometryCacheTimelineBindingAsset::GetScrubPosition() const
```

AST · строки 61–91

```
63 Если (PreviewComponent.IsValid())
65   Объявляет — float SampleTime = 0.0f;
66   Если (PreviewComponent->IsPlaying() && PreviewComponent->IsLooping())
68     Записывает в SampleTime значение GeometyCacheHelpers::WrapAnimationTime(PreviewComponent->GetElapsedTime(), PreviewComponent->GetDuration())
70   Иначе
72     Записывает в SampleTime значение PreviewComponent->GetElapsedTime()
73     Если (PreviewComponent->GetDuration() > UE_SMALL_NUMBER)
75       Цикл с условием — while (SampleTime > PreviewComponent->GetDuration())
77         Обновляет SampleTime операцией -= с PreviewComponent->GetDuration()
79       Цикл с условием — while (SampleTime < 0)
81         Обновляет SampleTime операцией += с PreviewComponent->GetDuration()
84     Записывает в SampleTime значение FMath::Clamp(SampleTime, 0.0f, PreviewComponent->GetDuration())
87   Возвращает FFrameNumber(FMath::RoundToInt32(SampleTime * (double)GetTickResolution()))
90 Возвращает FFrameNumber(0)
```

<a id="sym-635802"></a>

## FGeometryCacheTimelineBindingAsset::GetScrubTime

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 93 · function

```
float FGeometryCacheTimelineBindingAsset::GetScrubTime() const
```

AST · строки 93–101

```
95 Если (PreviewComponent.IsValid())
97   Возвращает GeometyCacheHelpers::WrapAnimationTime(PreviewComponent->GetElapsedTime(), PreviewComponent->GetDuration())
100 Возвращает 0.0f
```

<a id="sym-635803"></a>

## FGeometryCacheTimelineBindingAsset::SetScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 103 · function

```
void FGeometryCacheTimelineBindingAsset::SetScrubPosition(FFrameTime NewScrubPosition) const
```

AST · строки 103–114

```
105 Если (PreviewComponent.IsValid())
107   Если (PreviewComponent->IsPlaying())
109     Вызывает PreviewComponent->Stop()
112   Вызывает PreviewComponent->SetCurrentTime(static_cast<float>(NewScrubPosition.AsDecimal() / static_cast<double>(GetTickResolution())))
```

<a id="sym-635804"></a>

## FGeometryCacheTimelineBindingAsset::HandleViewRangeChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 116 · function

```
void FGeometryCacheTimelineBindingAsset::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

Передаёт управление SetViewRange с аргументами InRange. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает SetViewRange(InRange)
```

<a id="sym-635805"></a>

## FGeometryCacheTimelineBindingAsset::HandleWorkingRangeChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.cpp, строка 121 · function

```
void FGeometryCacheTimelineBindingAsset::HandleWorkingRangeChanged(TRange<double> InRange)
```

Выполняет присваивание WorkingRange из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в WorkingRange значение InRange
```

<a id="sym-635806"></a>

## FGeometryCacheTimelineBindingAsset::FGeometryCacheTimelineBindingAsset

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 17 · prototype

```
FGeometryCacheTimelineBindingAsset::FGeometryCacheTimelineBindingAsset(TWeakObjectPtr<UGeometryCacheComponent> InPreviewComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635794)

<a id="sym-635807"></a>

## FGeometryCacheTimelineBindingAsset::GetPreviewComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 19 · function

```
TWeakObjectPtr<UGeometryCacheComponent> FGeometryCacheTimelineBindingAsset::GetPreviewComponent() const
```

AST · строки 19–19

```
19 Возвращает PreviewComponent
```

<a id="sym-635808"></a>

## FGeometryCacheTimelineBindingAsset::GetFrameRate

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 22 · prototype

```
FFrameRate FGeometryCacheTimelineBindingAsset::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635795)

Комментарий исходника

```
Get the framerate specified by the anim sequence
```

<a id="sym-635809"></a>

## FGeometryCacheTimelineBindingAsset::GetTickResolution

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 25 · prototype

```
int32 FGeometryCacheTimelineBindingAsset::GetTickResolution() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635796)

Комментарий исходника

```
Get the tick resolution we are displaying at
```

<a id="sym-635810"></a>

## FGeometryCacheTimelineBindingAsset::GetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 28 · prototype

```
FAnimatedRange FGeometryCacheTimelineBindingAsset::GetViewRange() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635797)

Комментарий исходника

```
Get the current view range
```

<a id="sym-635811"></a>

## FGeometryCacheTimelineBindingAsset::SetViewRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 31 · prototype

```
void FGeometryCacheTimelineBindingAsset::SetViewRange(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0636.md#sym-635798)

Комментарий исходника

```
Set the current view range
```

<a id="sym-635812"></a>

## FGeometryCacheTimelineBindingAsset::GetWorkingRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 34 · prototype

```
FAnimatedRange FGeometryCacheTimelineBindingAsset::GetWorkingRange() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635799)

Комментарий исходника

```
Get the working range of the model's data
```

<a id="sym-635813"></a>

## FGeometryCacheTimelineBindingAsset::GetPlaybackRange

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 37 · prototype

```
TRange<FFrameNumber> FGeometryCacheTimelineBindingAsset::GetPlaybackRange() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635800)

Комментарий исходника

```
Get the playback range of the model's data
```

<a id="sym-635814"></a>

## FGeometryCacheTimelineBindingAsset::GetScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 40 · prototype

```
FFrameNumber FGeometryCacheTimelineBindingAsset::GetScrubPosition() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635801)

Комментарий исходника

```
Get the current scrub position
```

<a id="sym-635815"></a>

## FGeometryCacheTimelineBindingAsset::GetScrubTime

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 43 · prototype

```
float FGeometryCacheTimelineBindingAsset::GetScrubTime() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635802)

Комментарий исходника

```
Get the current scrub time
```

<a id="sym-635816"></a>

## FGeometryCacheTimelineBindingAsset::SetScrubPosition

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 46 · prototype

```
void FGeometryCacheTimelineBindingAsset::SetScrubPosition(FFrameTime NewScrubPostion) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635803)

Комментарий исходника

```
Set the current scrub position
```

<a id="sym-635817"></a>

## FGeometryCacheTimelineBindingAsset::HandleViewRangeChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 49 · prototype

```
void FGeometryCacheTimelineBindingAsset::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

[Разбор связанной реализации](symbols-0636.md#sym-635804)

Комментарий исходника

```
Handle the view range being changed
```

<a id="sym-635818"></a>

## FGeometryCacheTimelineBindingAsset::HandleWorkingRangeChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/GeometryCacheTimelineBindingAsset.h, строка 52 · prototype

```
void FGeometryCacheTimelineBindingAsset::HandleWorkingRangeChanged(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0636.md#sym-635805)

Комментарий исходника

```
Handle the working range being changed
```

<a id="sym-635819"></a>

## FGeometryCacheEditorViewportClient::FGeometryCacheEditorViewportClient

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 34 · prototype

```
FGeometryCacheEditorViewportClient::FGeometryCacheEditorViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SGeometryCacheEditorViewport> & InGeometryCacheEditorViewport)
```

[Разбор связанной реализации](symbols-0636.md#sym-635827)

<a id="sym-635820"></a>

## FGeometryCacheEditorViewportClient::GetBackgroundColor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 37 · prototype

```
FLinearColor FGeometryCacheEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635829)

<a id="sym-635821"></a>

## FGeometryCacheEditorViewportClient::Tick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 38 · prototype

```
void FGeometryCacheEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0636.md#sym-635831)

<a id="sym-635822"></a>

## FGeometryCacheEditorViewportClient::Draw

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 39 · prototype

```
void FGeometryCacheEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0636.md#sym-635832)

<a id="sym-635823"></a>

## FGeometryCacheEditorViewportClient::ShouldOrbitCamera

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 40 · function

```
bool FGeometryCacheEditorViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-635824"></a>

## FGeometryCacheEditorViewportClient::CalcSceneView

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 42 · prototype

```
FSceneView * FGeometryCacheEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0636.md#sym-635830)

<a id="sym-635825"></a>

## FGeometryCacheEditorViewportClient::CanSetWidgetMode

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 44 · function

```
bool FGeometryCacheEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-635826"></a>

## FGeometryCacheEditorViewportClient::CanCycleWidgetMode

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 45 · function

```
bool FGeometryCacheEditorViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-635827"></a>

## FGeometryCacheEditorViewportClient::FGeometryCacheEditorViewportClient

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 51 · function

```
FGeometryCacheEditorViewportClient::FGeometryCacheEditorViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SGeometryCacheEditorViewport> & InGeometryCacheEditorViewport)
```

AST · строки 51–85

```
52 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InGeometryCacheEditorViewport))
54 Записывает в GeometryCacheEditorViewportPtr значение InGeometryCacheEditorViewport
57 Записывает в DrawHelper.bDrawPivot значение false
58 Записывает в DrawHelper.bDrawWorldBox значение false
59 Записывает в DrawHelper.bDrawKillZ значение false
60 Записывает в DrawHelper.bDrawGrid значение false
61 Записывает в DrawHelper.GridColorAxis значение FColor(80, 80, 80)
62 Записывает в DrawHelper.GridColorMajor значение FColor(72, 72, 72)
63 Записывает в DrawHelper.GridColorMinor значение FColor(64, 64, 64)
64 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
65 Вызывает ShowWidget(false)
67 Вызывает SetViewMode(VMI_Lit)
70 Вызывает EngineShowFlags.SetSnap(0)
71 Вызывает EngineShowFlags.SetTemporalAA(true)
72 Вызывает EngineShowFlags.SetShaderPrint(true)
74 Вызывает OverrideNearClipPlane(0.001f)
77 Вызывает SetIsSimulateInEditorViewport(true)
79 Объявляет — UEditorPerProjectUserSettings* PerProjectSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
80 Объявляет — UAssetViewerSettings* DefaultSettings = UAssetViewerSettings::Get();
81 Записывает в PerProjectSettings->AssetViewerProfileIndex значение DefaultSettings->Profiles.IsValidIndex(PerProjectSettings->AssetViewerProfileIndex) ? PerProjectSettings->AssetViewerProfileIndex : 0
83 Объявляет — FAdvancedPreviewScene* PreviewSceneCasted = static_cast<FAdvancedPreviewScene*>(PreviewScene);
84 Вызывает PreviewSceneCasted->SetProfileIndex(PerProjectSettings->AssetViewerProfileIndex)
```

<a id="sym-635828"></a>

## FGeometryCacheEditorViewportClient::~FGeometryCacheEditorViewportClient

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 87 · function

```
FGeometryCacheEditorViewportClient::~FGeometryCacheEditorViewportClient()
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-635829"></a>

## FGeometryCacheEditorViewportClient::GetBackgroundColor

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 91 · function

```
FLinearColor FGeometryCacheEditorViewportClient::GetBackgroundColor() const
```

AST · строки 91–95

```
93 Объявляет — FLinearColor BackgroundColor = FLinearColor::Black;
94 Возвращает BackgroundColor
```

<a id="sym-635830"></a>

## FGeometryCacheEditorViewportClient::CalcSceneView

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 97 · function

```
FSceneView * FGeometryCacheEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST · строки 97–104

```
99 Объявляет — FSceneView* SceneView = FEditorViewportClient::CalcSceneView(ViewFamily);
100 Объявляет — FFinalPostProcessSettings::FCubemapEntry& CubemapEntry = *new(SceneView->FinalPostProcessSettings.ContributingCubemaps) FFinalPostProcessSettings::FCubemapEntry;
101 Записывает в CubemapEntry.AmbientCubemap значение GUnrealEd->GetThumbnailManager()->AmbientCubemap
102 Записывает в CubemapEntry.AmbientCubemapTintMulScaleValue значение FLinearColor::White
103 Возвращает SceneView
```

<a id="sym-635831"></a>

## FGeometryCacheEditorViewportClient::Tick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 106 · function

```
void FGeometryCacheEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 106–112

```
108 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
111 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-635832"></a>

## FGeometryCacheEditorViewportClient::Draw

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 114 · function

```
void FGeometryCacheEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

Передаёт управление FEditorViewportClient::Draw с аргументами InViewport, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-635833"></a>

## SGeometryCacheEditorViewport::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 121 · function

```
void SGeometryCacheEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 121–132

```
123 Записывает в PreviewGeometryCacheComponent значение nullptr
125 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
127 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
129 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(AdvancedPreviewScene, Client)
131 Вызывает AdvancedPreviewScene->SetFloorVisibility(false, /* bDirect */ true)
```

<a id="sym-635834"></a>

## SGeometryCacheEditorViewport::AddReferencedObjects

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 134 · function

```
void SGeometryCacheEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 134–140

```
136 Если (PreviewGeometryCacheComponent != nullptr)
138   Вызывает Collector.AddReferencedObject(PreviewGeometryCacheComponent)
```

<a id="sym-635835"></a>

## SGeometryCacheEditorViewport::Tick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 142 · function

```
void SGeometryCacheEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SEditorViewport::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает SEditorViewport::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-635836"></a>

## SGeometryCacheEditorViewport::GetViewportWidget

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 147 · function

```
TSharedRef<class SEditorViewport> SGeometryCacheEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает SharedThis(this)
```

<a id="sym-635837"></a>

## SGeometryCacheEditorViewport::GetExtenders

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 152 · function

```
TSharedPtr<FExtender> SGeometryCacheEditorViewport::GetExtenders() const
```

AST · строки 152–156

```
154 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
155 Возвращает Result
```

<a id="sym-635838"></a>

## SGeometryCacheEditorViewport::OnFloatingButtonClicked

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 158 · function

```
void SGeometryCacheEditorViewport::OnFloatingButtonClicked()
```

AST · строки 158–160

```
159 Пустое тело функции.
```

<a id="sym-635839"></a>

## SGeometryCacheEditorViewport::SetGeometryCacheComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 162 · function

```
void SGeometryCacheEditorViewport::SetGeometryCacheComponent(UGeometryCacheComponent * InGeometryCacheComponent)
```

AST · строки 162–183

```
164 Если (PreviewGeometryCacheComponent != nullptr)
166   Вызывает AdvancedPreviewScene->RemoveComponent(PreviewGeometryCacheComponent)
169 Записывает в PreviewGeometryCacheComponent значение InGeometryCacheComponent
171 Если (PreviewGeometryCacheComponent != nullptr)
173   Вызывает AdvancedPreviewScene->AddComponent(PreviewGeometryCacheComponent, PreviewGeometryCacheComponent->GetRelativeTransform())
176 Если (PreviewGeometryCacheComponent != nullptr && SystemViewportClient)
178   Вызывает SystemViewportClient->FocusViewportOnBox(PreviewGeometryCacheComponent->Bounds.GetBox())
181 Вызывает SceneViewport->Invalidate()
```

<a id="sym-635840"></a>

## SGeometryCacheEditorViewport::MakeEditorViewportClient

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 185 · function

```
TSharedRef<FEditorViewportClient> SGeometryCacheEditorViewport::MakeEditorViewportClient()
```

AST · строки 185–198

```
187 Записывает в SystemViewportClient значение MakeShareable(new FGeometryCacheEditorViewportClient(*AdvancedPreviewScene.Get(), SharedThis(this)))
189 Вызывает SystemViewportClient->SetViewLocation(FVector::ZeroVector)
190 Вызывает SystemViewportClient->SetViewRotation(FRotator::ZeroRotator)
191 Вызывает SystemViewportClient->SetViewLocationForOrbiting(FVector::ZeroVector)
192 Записывает в SystemViewportClient->bSetListenerPosition значение false
194 Вызывает SystemViewportClient->SetRealtime(true)
195 Вызывает SystemViewportClient->VisibilityDelegate.BindSP(this, &SGeometryCacheEditorViewport::IsVisible)
197 Возвращает SystemViewportClient.ToSharedRef()
```

<a id="sym-635841"></a>

## SGeometryCacheEditorViewport::BuildViewportToolbar

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 200 · function

```
TSharedPtr<SWidget> SGeometryCacheEditorViewport::BuildViewportToolbar()
```

AST · строки 200–266

```
202 Объявляет — const FName ViewportToolbarName = "GeometryCacheEditor.ViewportToolbar";
205 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
207   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
211   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
215   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
220   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
221   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
224   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowLensControls()))
227   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
230   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
235   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
237   Объявляет — const FName SubmenuName = UToolMenus::JoinMenuPaths(ViewportToolbarName, "PerformanceAndScalability");
238   Объявляет — UToolMenu* Submenu = UToolMenus::Get()->ExtendMenu(SubmenuName);
239   Объявляет — FToolMenuSection& Section = Submenu->FindOrAddSection("PerformanceAndScalability");
242   Вызывает Section.AddEntry(UE::UnrealEd::CreateScalabilitySubmenu())
247 Объявляет — FToolMenuContext ViewportToolbarContext;
249 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
253 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
254 Записывает в ContextObject->Viewport значение SharedThis(this)
255 Вызывает ViewportToolbarContext.AddObject(ContextObject)
260 Объявляет — const TSharedRef<SWidget> NewViewportToolbar = SNew(SBox) [ UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext) ];
265 Возвращает NewViewportToolbar
```

<a id="sym-635842"></a>

## SGeometryCacheEditorViewport::OnGetViewportContentVisibility

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 268 · function

```
EVisibility SGeometryCacheEditorViewport::OnGetViewportContentVisibility() const
```

AST · строки 268–276

```
270 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
271 Если (BaseVisibility != EVisibility::Visible)
273   Возвращает BaseVisibility
275 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-635843"></a>

## SGeometryCacheEditorViewport::BindCommands

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 278 · function

```
void SGeometryCacheEditorViewport::BindCommands()
```

Передаёт управление SEditorViewport::BindCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает SEditorViewport::BindCommands()
```

<a id="sym-635844"></a>

## SGeometryCacheEditorViewport::OnFocusViewportToSelection

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 283 · function

```
void SGeometryCacheEditorViewport::OnFocusViewportToSelection()
```

AST · строки 283–289

```
285 Если (PreviewGeometryCacheComponent)
287   Вызывает SystemViewportClient->FocusViewportOnBox(PreviewGeometryCacheComponent->Bounds.GetBox())
```

<a id="sym-635845"></a>

## SGeometryCacheEditorViewport::PopulateViewportOverlays

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 291 · function

```
void SGeometryCacheEditorViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

AST · строки 291–306

```
293 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
295 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(FMargin(4.0f, 3.0f, 0.0f, 0.0f)) [ SNew(SRichTextBlock) .Visibility(EVisibility::SelfHitTestInvisible) .DecoratorStyleSet(&FAppStyle::Get()) .Text(this, &SGeometryCacheEditorViewport::BuildStatsText) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimViewport.MessageText")) ]
```

<a id="sym-635846"></a>

## SGeometryCacheEditorViewport::IsVisible

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 308 · function

```
bool SGeometryCacheEditorViewport::IsVisible() const
```

AST · строки 308–311

```
310 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground()) && SEditorViewport::IsVisible()
```

<a id="sym-635847"></a>

## SGeometryCacheEditorViewport::BuildStatsText

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.cpp, строка 313 · function

```
FText SGeometryCacheEditorViewport::BuildStatsText() const
```

AST · строки 313–346

```
315 Если (!PreviewGeometryCacheComponent)
317   Возвращает FText::FromString("No component to preview")
320 Объявляет — const FText CompName = FText::FromString(PreviewGeometryCacheComponent->GetName());
321 Объявляет — const int32 Tracks = PreviewGeometryCacheComponent->GetNumberOfTracks();
322 Объявляет — const int32 Frames = PreviewGeometryCacheComponent->GetNumberOfFrames();
323 Объявляет — const float Duration = PreviewGeometryCacheComponent->GetDuration();
324 Объявляет — const FText DurationText = FText::FromString(FString::Printf(TEXT("%.2f s"), Duration));
325 Объявляет — const int32 FPS = FMath::FloorToInt((float)Frames / Duration);
326 Объявляет — int32 NumTriangles = 0;
328 Если (UGeometryCache* GeometryCache = PreviewGeometryCacheComponent->GetGeometryCache())
330   Объявляет — constexpr float Time = 0.0f;
331   Объявляет — TArray<FGeometryCacheMeshData> MeshData;
332   Вызывает GeometryCache->GetMeshDataAtTime(Time, MeshData)
333   Если (MeshData.Num() > 0)
335     Записывает в NumTriangles значение MeshData[0].Positions.Num() / 3
339 Возвращает FText::FormatNamed(LOCTEXT("StatsText", "Previewing {CompName}\nTracks: {Tracks}\nFrames: {Frames}\nDuration:{Duration}\nFPS: {FPS} fps\nTriangles: {NumTriangles}"), TEXT("CompName"), CompName, TEXT("Tracks"), Tracks, TEXT("Frames"), Frames, TEXT("Duration"), DurationText, TEXT("FPS"), FPS, TEXT("NumTriangles"), NumTriangles)
```

<a id="sym-635848"></a>

## SGeometryCacheEditorViewport::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 24 · prototype

```
void SGeometryCacheEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0636.md#sym-635833)

<a id="sym-635849"></a>

## SGeometryCacheEditorViewport::AddReferencedObjects

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 26 · prototype

```
void SGeometryCacheEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0636.md#sym-635834)

<a id="sym-635850"></a>

## SGeometryCacheEditorViewport::GetReferencerName

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 27 · function

```
FString SGeometryCacheEditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SGeometryCacheEditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("SGeometryCacheEditorViewport")
```

<a id="sym-635851"></a>

## SGeometryCacheEditorViewport::Tick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 32 · prototype

```
void SGeometryCacheEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0636.md#sym-635835)

<a id="sym-635852"></a>

## SGeometryCacheEditorViewport::GetViewportWidget

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 35 · prototype

```
TSharedRef<SEditorViewport> SGeometryCacheEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0636.md#sym-635836)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-635853"></a>

## SGeometryCacheEditorViewport::GetExtenders

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 36 · prototype

```
TSharedPtr<FExtender> SGeometryCacheEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635837)

<a id="sym-635854"></a>

## SGeometryCacheEditorViewport::OnFloatingButtonClicked

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 37 · prototype

```
void SGeometryCacheEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0636.md#sym-635838)

<a id="sym-635855"></a>

## SGeometryCacheEditorViewport::SetGeometryCacheComponent

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 41 · prototype

```
void SGeometryCacheEditorViewport::SetGeometryCacheComponent(UGeometryCacheComponent * InGeometryCacheComponent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635839)

Комментарий исходника

```
Set the component to preview
```

<a id="sym-635856"></a>

## SGeometryCacheEditorViewport::GetAdvancedPreviewScene

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 43 · function

```
TSharedPtr<FAdvancedPreviewScene> SGeometryCacheEditorViewport::GetAdvancedPreviewScene()
```

AST · строки 43–43

```
43 Возвращает AdvancedPreviewScene
```

<a id="sym-635857"></a>

## SGeometryCacheEditorViewport::MakeEditorViewportClient

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 47 · prototype

```
TSharedRef<FEditorViewportClient> SGeometryCacheEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0636.md#sym-635840)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-635858"></a>

## SGeometryCacheEditorViewport::BuildViewportToolbar

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 48 · prototype

```
TSharedPtr<SWidget> SGeometryCacheEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0636.md#sym-635841)

<a id="sym-635859"></a>

## SGeometryCacheEditorViewport::OnGetViewportContentVisibility

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 49 · prototype

```
EVisibility SGeometryCacheEditorViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635842)

<a id="sym-635860"></a>

## SGeometryCacheEditorViewport::BindCommands

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 50 · prototype

```
void SGeometryCacheEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0636.md#sym-635843)

<a id="sym-635861"></a>

## SGeometryCacheEditorViewport::OnFocusViewportToSelection

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 51 · prototype

```
void SGeometryCacheEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0636.md#sym-635844)

<a id="sym-635862"></a>

## SGeometryCacheEditorViewport::PopulateViewportOverlays

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 52 · prototype

```
void SGeometryCacheEditorViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0636.md#sym-635845)

<a id="sym-635863"></a>

## SGeometryCacheEditorViewport::IsVisible

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 55 · prototype

```
bool SGeometryCacheEditorViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635846)

<a id="sym-635864"></a>

## SGeometryCacheEditorViewport::BuildStatsText

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheEditorViewport.h, строка 57 · prototype

```
FText SGeometryCacheEditorViewport::BuildStatsText() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635847)

<a id="sym-635865"></a>

## SGeometryCacheTimeline::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 29 · function

```
void SGeometryCacheTimeline::Construct(const FArguments & InArgs,const TSharedRef<FGeometryCacheTimelineBindingAsset> & InBindingAsset)
```

AST · строки 29–238

```
31 Объявляет — TWeakPtr<FGeometryCacheTimelineBindingAsset> WeakBindingAsset = InBindingAsset;
32 Записывает в BindingAsset значение InBindingAsset
34 Объявляет — const EFrameNumberDisplayFormats DisplayFormat = EFrameNumberDisplayFormats::Frames;
35 Объявляет — const TAttribute<FFrameRate> TickResolution = MakeAttributeLambda([WeakBindingAsset]() { return FFrameRate(WeakBindingAsset.Pin()->GetTickResolution(), 1); });
40 Записывает в ViewRange значение MakeAttributeLambda([WeakBindingAsset]() { return WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetViewRange() : FAnimatedRange(0.0, 0.0); })
42 Объявляет — const TAttribute<FFrameRate> DisplayRate = MakeAttributeLambda([WeakBindingAsset]() { return WeakBindingAsset.Pin()->GetFrameRate(); });
47 Записывает в ColumnFillCoefficients[0] значение 0.3f
48 Записывает в ColumnFillCoefficients[1] значение 0.7f
50 Объявляет — TAttribute<float> FillCoefficient_0, FillCoefficient_1;
52 Вызывает FillCoefficient_0.Bind(TAttribute<float>::FGetter::CreateSP(this, &SGeometryCacheTimeline::GetColumnFillCoefficient, 0))
53 Вызывает FillCoefficient_1.Bind(TAttribute<float>::FGetter::CreateSP(this, &SGeometryCacheTimeline::GetColumnFillCoefficient, 1))
54 Операция — ;
56 Записывает в NumericTypeInterface значение MakeShareable(new FFrameNumberInterface(DisplayFormat, 0, TickResolution, DisplayRate))
58 Объявляет — FTimeSliderArgs TimeSliderArgs;
60 Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([WeakBindingAsset]() { return WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetScrubPosition() : FFrameTime(0); })
61 Записывает в TimeSliderArgs.ViewRange значение ViewRange
62 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([WeakBindingAsset]() { return WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0); })
63 Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([WeakBindingAsset]() { return WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetWorkingRange() : FAnimatedRange(0.0, 0.0); })
64 Записывает в TimeSliderArgs.DisplayRate значение DisplayRate
65 Записывает в TimeSliderArgs.TickResolution значение TickResolution
66 Записывает в TimeSliderArgs.OnViewRangeChanged значение FOnViewRangeChanged::CreateSP(&InBindingAsset.Get(), &FGeometryCacheTimelineBindingAsset::HandleViewRangeChanged)
67 Записывает в TimeSliderArgs.OnClampRangeChanged значение FOnTimeRangeChanged::CreateSP(&InBindingAsset.Get(), &FGeometryCacheTimelineBindingAsset::HandleWorkingRangeChanged)
68 Записывает в TimeSliderArgs.IsPlaybackRangeLocked значение true
69 Записывает в TimeSliderArgs.PlaybackStatus значение EMovieScenePlayerStatus::Stopped
70 Записывает в TimeSliderArgs.NumericTypeInterface значение NumericTypeInterface
71 Записывает в TimeSliderArgs.OnScrubPositionChanged значение FOnScrubPositionChanged::CreateSP(this, &SGeometryCacheTimeline::HandleScrubPositionChanged)
74 Записывает в TimeSliderController значение MakeShareable(new FGeometryCacheTimeSlideController(TimeSliderArgs, SharedThis(this)))
76 Объявляет — TSharedRef<FGeometryCacheTimeSlideController> TimeSliderControllerRef = TimeSliderController.ToSharedRef();
79 Объявляет — constexpr bool bMirrorLabels = false;
80 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>("SequencerWidgets");
81 Записывает в TimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderControllerRef, bMirrorLabels)
84 Объявляет — TSharedRef<ITimeSlider> BottomTimeRange = SequencerWidgets.CreateTimeRange( FTimeRangeArgs( EShowRange::ViewRange | EShowRange::WorkingRange | EShowRange::PlaybackRange, EShowRange::ViewRange | EShowRange::WorkingRange, TimeSliderControllerRef, EVisibility::Visible, NumericTypeInterface.ToSharedRef() ), SequencerWidgets.CreateTimeRangeSlider(TimeSliderControllerRef) );
95 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Thickness(FVector2D(5.0f, 5.0f));
98 Вызывает InitTrackNames()
100 Записывает в TracksListView значение SNew(SListView< TSharedPtr<FString> >) .ExternalScrollbar(ScrollBar) .ListItemsSource(&TrackNames) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SGeometryCacheTimeline::HandleTimelineListViewGenerateRow)
107 Объявляет — const int32 Column0 = 0, Column1 = 1;
108 Объявляет — const int32 Row0 = 0, Row1 = 1, Row2 = 2, Row3 = 3, Row4 = 4;
110 Объявляет — const float CommonPadding = 3.f;
111 Объявляет — const FMargin ResizeBarPadding(4.f, 0, 0, 0);
113 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SGridPanel) .FillRow(1, 1.0f) .FillColumn(0, FillCoefficient_0) .FillColumn(1, FillCoefficient_1) + SGridPanel::Slot(Column1, Row0, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(.50f, .50f, .50f, 1.0f)) .Padding(0.f) .Clipping(EWidgetClipping::ClipToBounds) [ TimeSlider.ToSharedRef() ] ] + SGridPanel::Slot(Column1, Row1, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SGeometryCacheTimelineOverlay, TimeSliderControllerRef) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(false) .DisplayTickLines(true) .Clipping(EWidgetClipping::ClipToBounds) .PaintPlaybackRangeArgs(FPaintPlaybackRangeArgs(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"), 6.f)) ] // Overlay that draws the scrub position + SGridPanel::Slot(Column1, Row1, SGridPanel::Layer(20)) .Padding(ResizeBarPadding) [ SNew(SGeometryCacheTimelineOverlay, TimeSliderControllerRef) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(true) .DisplayTickLines(false) .Clipping(EWidgetClipping::ClipToBounds) ] + SGridPanel::Slot(Column1, Row3, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .Clipping(EWidgetClipping::ClipToBounds) .Padding(0) [ BottomTimeRange ] ] + SGridPanel::Slot(Column0, Row3, SGridPanel::Layer(10)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SGeometryCacheTimelineTransportControls, InBindingAsset) ] + SGridPanel::Slot(Column0, Row1, SGridPanel::Layer(5)) .ColumnSpan(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBorder, TracksListView.ToSharedRef()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(FillCoefficient_0) [ SNew(SBox) [ TracksListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .FillWidth(FillCoefficient_1) [ SNew(SBox) .Padding(ResizeBarPadding) .Clipping(EWidgetClipping::ClipToBounds) ] ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ ScrollBar ] ] ] ] + SOverlay::Slot() [ // track area virtual splitter overlay SNew(SGeometryCacheTimelineSplitterOverlay) .Style(FAppStyle::Get(), "AnimTimeline.Outliner.Splitter") .Visibility(EVisibility::SelfHitTestInvisible) + SSplitter::Slot() .Value(FillCoefficient_0) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SGeometryCacheTimeline::OnColumnFillCoefficientChanged, 0)) [ SNew(SSpacer) ] + SSplitter::Slot() .Value(FillCoefficient_1) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SGeometryCacheTimeline::OnColumnFillCoefficientChanged, 1)) [ SNew(SSpacer) ] ] ]
```

<a id="sym-635866"></a>

## SGeometryCacheTimeline::Construct::__anon30bfb5db0102

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 36 · function

```
SGeometryCacheTimeline::Construct::__anon30bfb5db0102()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [WeakBindingAsset]
37 Возвращает FFrameRate(WeakBindingAsset.Pin()->GetTickResolution(), 1)
```

<a id="sym-635867"></a>

## SGeometryCacheTimeline::Construct::__anon30bfb5db0202

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 40 · function

```
SGeometryCacheTimeline::Construct::__anon30bfb5db0202()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [WeakBindingAsset]
40 Возвращает WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetViewRange() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-635868"></a>

## SGeometryCacheTimeline::Construct::__anon30bfb5db0302

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 43 · function

```
SGeometryCacheTimeline::Construct::__anon30bfb5db0302()
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [WeakBindingAsset]
44 Возвращает WeakBindingAsset.Pin()->GetFrameRate()
```

<a id="sym-635869"></a>

## SGeometryCacheTimeline::Construct::__anon30bfb5db0402

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 60 · function

```
SGeometryCacheTimeline::Construct::__anon30bfb5db0402()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [WeakBindingAsset]
60 Возвращает WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetScrubPosition() : FFrameTime(0)
```

<a id="sym-635870"></a>

## SGeometryCacheTimeline::Construct::__anon30bfb5db0502

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 62 · function

```
SGeometryCacheTimeline::Construct::__anon30bfb5db0502()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [WeakBindingAsset]
62 Возвращает WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-635871"></a>

## SGeometryCacheTimeline::Construct::__anon30bfb5db0602

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 63 · function

```
SGeometryCacheTimeline::Construct::__anon30bfb5db0602()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [WeakBindingAsset]
63 Возвращает WeakBindingAsset.IsValid() ? WeakBindingAsset.Pin()->GetWorkingRange() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-635872"></a>

## SGeometryCacheTimeline::HandleScrubPositionChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 240 · function

```
void SGeometryCacheTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate) const
```

AST · строки 240–253

```
242 Если (BindingAsset.IsValid())
244   Объявляет — TWeakObjectPtr<UGeometryCacheComponent> GeometryCacheComponent = BindingAsset.Pin()->GetPreviewComponent();
245   Если (GeometryCacheComponent.IsValid() && GeometryCacheComponent->IsPlaying())
247     Вызывает GeometryCacheComponent->Stop()
250   Вызывает BindingAsset.Pin()->SetScrubPosition(NewScrubPosition)
```

<a id="sym-635873"></a>

## SGeometryCacheTimeline::InitTrackNames

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 255 · function

```
void SGeometryCacheTimeline::InitTrackNames()
```

AST · строки 255–268

```
257 Вызывает TrackNames.Empty()
258 Если (BindingAsset.IsValid())
260   Объявляет — const TArray<FString> Names = BindingAsset.Pin()->GetPreviewComponent()->GetTrackNames();
261   Перебор — for (const FString& Name : Names)
263     Вызывает TrackNames.Add(MakeShareable(new FString(Name)))
```

<a id="sym-635874"></a>

## SGeometryCacheTimeline::OnColumnFillCoefficientChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 270 · function

```
void SGeometryCacheTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

AST · строки 270–273

```
272 Записывает в ColumnFillCoefficients[ColumnIndex] значение FillCoefficient
```

<a id="sym-635875"></a>

## SGeometryCacheTimeline::HandleTimelineListViewGenerateRow

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 275 · function

```
TSharedRef<ITableRow> SGeometryCacheTimeline::HandleTimelineListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 275–286

```
277 Возвращает SNew(STableRow<TSharedPtr<FString> >, OwnerTable) [ SNew(SBox) [ SNew(STextBlock) .Margin(FMargin{10,5}) .Text(FText::FromString(*Text)) ] ]
```

<a id="sym-635876"></a>

## ComputeGridSpacing

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 289 · function

```
bool ComputeGridSpacing(const FFrameRate & InFrameRate,float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx,float DesiredMajorTickPx)
```

AST · строки 289–370

```
292 Объявляет — const bool bResult = InFrameRate.ComputeGridSpacing(PixelsPerSecond, OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx);
293 Если (!bResult || OutMajorInterval == 1.0)
295   Если (PixelsPerSecond <= 0.f)
297     Возвращает false
300   Объявляет — const int32 RoundedFPS = static_cast<int32>(FMath::RoundToInt(InFrameRate.AsDecimal()));
302   Если (RoundedFPS > 0)
305     Объявляет — TArray<int32, TInlineAllocator<10>> CommonBases;
309     Объявляет — const int32 Denominators[] = { 2, 3, 5 };
311     Объявляет — int32 LowestBase = RoundedFPS;
312     Цикл — for (;;)
314       Вызывает CommonBases.Add(LowestBase)
316       Если (LowestBase % 2 == 0)
316         Записывает в LowestBase значение LowestBase / 2
317       Иначе
317         Если (LowestBase % 3 == 0)
317           Записывает в LowestBase значение LowestBase / 3
318         Иначе
318           Если (LowestBase % 5 == 0)
318             Записывает в LowestBase значение LowestBase / 5
319           Иначе
321             Объявляет — int32 LowestResult = LowestBase;
322             Перебор — for (int32 Denominator : Denominators)
324               Объявляет — int32 Result = LowestBase / Denominator;
325               Если (Result > 0 && Result < LowestResult)
327                 Записывает в LowestResult значение Result
331             Если (LowestResult < LowestBase)
333               Записывает в LowestBase значение LowestResult
335             Иначе
337               Выходит из ближайшего цикла или switch — break;
343     Вызывает Algo::Reverse(CommonBases)
345     Объявляет — const int32 Scale = static_cast<int32>(FMath::CeilToInt(DesiredMajorTickPx / PixelsPerSecond * InFrameRate.AsDecimal()));
346     Объявляет — const int32 BaseIndex = FMath::Min(Algo::LowerBound(CommonBases, Scale), CommonBases.Num() - 1);
347     Объявляет — const int32 Base = CommonBases[BaseIndex];
349     Объявляет — const int32 MajorIntervalFrames = FMath::CeilToInt((float)Scale / static_cast<float>(Base)) * Base;
350     Записывает в OutMajorInterval значение MajorIntervalFrames * InFrameRate.AsInterval()
353     Записывает в OutMinorDivisions значение 0
354     Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
356       Если (Base % CommonBases[DivIndex] == 0)
358         Объявляет — const int32 MinorDivisions = MajorIntervalFrames / CommonBases[DivIndex];
359         Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
361           Записывает в OutMinorDivisions значение MinorDivisions
362           Выходит из ближайшего цикла или switch — break;
369 Возвращает OutMajorInterval != 0
```

<a id="sym-635877"></a>

## SGeometryCacheTimeline::GetGridMetrics

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.cpp, строка 372 · function

```
bool SGeometryCacheTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

AST · строки 372–399

```
374 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
375 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
377 Объявляет — const FFrameRate DisplayRate = BindingAsset.Pin()->GetFrameRate();
378 Объявляет — const double BiggestTime = ViewRange.Get().GetUpperBoundValue();
379 Объявляет — const FString TickString = NumericTypeInterface->ToString((BiggestTime * DisplayRate).FrameNumber.Value);
380 Объявляет — const FVector2D MaxTextSize = FontMeasureService->Measure(TickString, SmallLayoutFont);
382 Объявляет — constexpr float MajorTickMultiplier = 2.f;
384 Объявляет — const float MinTickPx = static_cast<float>(MaxTextSize.X) + 5.f;
385 Объявляет — const float DesiredMajorTickPx = static_cast<float>(MaxTextSize.X) * MajorTickMultiplier;
387 Если (PhysicalWidth > 0 && DisplayRate.AsDecimal() > 0)
389   Возвращает ComputeGridSpacing( DisplayRate, static_cast<float>(PhysicalWidth / ViewRange.Get().Size<double>()), OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx)
398 Возвращает false
```

<a id="sym-635878"></a>

## SGeometryCacheTimeline::SLATE_BEGIN_ARGS

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 23 · function

```
SGeometryCacheTimeline::SLATE_BEGIN_ARGS(SGeometryCacheTimeline)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-635879"></a>

## SGeometryCacheTimeline::SLATE_END_ARGS

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 24 · prototype

```
SGeometryCacheTimeline::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-635880"></a>

## SGeometryCacheTimeline::GetNumericTypeInterface

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 29 · function

```
TSharedRef<INumericTypeInterface<double>> SGeometryCacheTimeline::GetNumericTypeInterface() const
```

Возвращает результат NumericTypeInterface.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NumericTypeInterface.ToSharedRef()
```

<a id="sym-635881"></a>

## SGeometryCacheTimeline::GetGridMetrics

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 32 · prototype

```
bool SGeometryCacheTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635877)

Комментарий исходника

```
Compute a major grid interval and number of minor divisions to display
```

<a id="sym-635882"></a>

## SGeometryCacheTimeline::HandleScrubPositionChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 35 · prototype

```
void SGeometryCacheTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635872)

<a id="sym-635883"></a>

## SGeometryCacheTimeline::InitTrackNames

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 37 · prototype

```
void SGeometryCacheTimeline::InitTrackNames()
```

[Разбор связанной реализации](symbols-0636.md#sym-635873)

<a id="sym-635884"></a>

## SGeometryCacheTimeline::GetColumnFillCoefficient

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 39 · function

```
float SGeometryCacheTimeline::GetColumnFillCoefficient(int32 ColumnIndex) const
```

Возвращает результат индексирования ColumnFillCoefficients значением ColumnIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ColumnFillCoefficients.

AST · строки 39–42

```
41 Возвращает ColumnFillCoefficients[ColumnIndex]
```

<a id="sym-635885"></a>

## SGeometryCacheTimeline::OnColumnFillCoefficientChanged

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 44 · prototype

```
void SGeometryCacheTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635874)

<a id="sym-635886"></a>

## SGeometryCacheTimeline::HandleTimelineListViewGenerateRow

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimeline.h, строка 46 · prototype

```
TSharedRef<ITableRow> SGeometryCacheTimeline::HandleTimelineListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0636.md#sym-635875)

<a id="sym-635887"></a>

## SGeometryCacheTimelineOverlay::OnPaint

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineOverlay.cpp, строка 13 · function

```
int32 SGeometryCacheTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 13–27

```
15 Объявляет — FPaintViewAreaArgs PaintArgs;
16 Записывает в PaintArgs.bDisplayTickLines значение bDisplayTickLines.Get()
17 Записывает в PaintArgs.bDisplayScrubPosition значение bDisplayScrubPosition.Get()
19 Если (PaintPlaybackRangeArgs.IsSet())
21   Записывает в PaintArgs.PlaybackRangeArgs значение PaintPlaybackRangeArgs.Get()
24 Вызывает TimeSliderController->OnPaintViewArea(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, ShouldBeEnabled(bParentEnabled), PaintArgs)
26 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-635888"></a>

## SGeometryCacheTimelineOverlay::SLATE_BEGIN_ARGS

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineOverlay.h, строка 22 · function

```
SGeometryCacheTimelineOverlay::SLATE_BEGIN_ARGS(SGeometryCacheTimelineOverlay)
```

AST · строки 22–25

```
23 Инициализирует — : _DisplayTickLines(true) , _DisplayScrubPosition(false)
25 Пустое тело функции.
```

<a id="sym-635889"></a>

## SGeometryCacheTimelineOverlay::SLATE_ATTRIBUTE

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineOverlay.h, строка 27 · function

```
SGeometryCacheTimelineOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 27–39

```
35 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
36 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
37 Записывает в PaintPlaybackRangeArgs значение InArgs._PaintPlaybackRangeArgs
38 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-635890"></a>

## SGeometryCacheTimelineOverlay::OnPaint

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineOverlay.h, строка 43 · prototype

```
int32 SGeometryCacheTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635887)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-635891"></a>

## SGeometryCacheTimelineSplitterOverlay::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 22 · function

```
void SGeometryCacheTimelineSplitterOverlay::Construct(const FArguments & InArgs)
```

AST · строки 22–42

```
24 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
26 Записывает в Splitter значение SArgumentNew(InArgs, SSplitter)
27 Вызывает Splitter->SetVisibility(EVisibility::HitTestInvisible)
28 Операция — AddSlot() [ Splitter.ToSharedRef() ]
33 Цикл — for (int32 Index = 0; Index < Splitter->GetChildren()->Num() - 1; ++Index)
35   Операция — AddSlot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SGeometryCacheTimelineSplitterOverlay::GetSplitterHandlePadding, Index))) [ SNew(SBox) .Visibility(EVisibility::Visible) ]
```

<a id="sym-635892"></a>

## SGeometryCacheTimelineSplitterOverlay::OnArrangeChildren

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 44 · function

```
void SGeometryCacheTimelineSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 44–77

```
46 Объявляет — FArrangedChildren SplitterChildren(ArrangedChildren.GetFilter());
47 Вызывает Splitter->ArrangeChildren(AllottedGeometry, SplitterChildren)
49 Вызывает SlotPadding.Reset()
51 Цикл — for (int32 Index = 0; Index < SplitterChildren.Num() - 1; ++Index)
53   Объявляет — const FGeometry& ThisGeometry = SplitterChildren[Index].Geometry;
54   Объявляет — const FGeometry& NextGeometry = SplitterChildren[Index + 1].Geometry;
56   Если (Splitter->GetOrientation() == EOrientation::Orient_Horizontal)
58     Вызывает SlotPadding.Add(FMargin( ThisGeometry.Position.X + static_cast<float>(ThisGeometry.GetLocalSize().X), 0, static_cast<float>(AllottedGeometry.Size.X) - NextGeometry.Position.X, 0) )
65   Иначе
67     Вызывает SlotPadding.Add(FMargin( 0, ThisGeometry.Position.Y + static_cast<float>(ThisGeometry.GetLocalSize().Y), 0, static_cast<float>(AllottedGeometry.Size.Y) - NextGeometry.Position.Y) )
76 Вызывает SOverlay::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-635893"></a>

## SGeometryCacheTimelineSplitterOverlay::GetSplitterHandlePadding

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 79 · function

```
FMargin SGeometryCacheTimelineSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

AST · строки 79–87

```
81 Если (SlotPadding.IsValidIndex(Index))
83   Возвращает SlotPadding[Index]
86 Возвращает 0.f
```

<a id="sym-635894"></a>

## SGeometryCacheTimelineSplitterOverlay::OnCursorQuery

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 89 · function

```
FCursorReply SGeometryCacheTimelineSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат Splitter->OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Splitter->OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-635895"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseButtonDown

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 94 · function

```
FReply SGeometryCacheTimelineSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 94–104

```
96 Объявляет — FReply Reply = Splitter->OnMouseButtonDown(MyGeometry, MouseEvent);
97 Если (Reply.GetMouseCaptor().IsValid())
100   Вызывает Reply.CaptureMouse( SharedThis(this) )
101   Вызывает SetVisibility(EVisibility::Visible)
103 Возвращает Reply
```

<a id="sym-635896"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseCaptureLost

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 106 · function

```
void SGeometryCacheTimelineSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 106–110

```
108 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
109 Вызывает SOverlay::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-635897"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseButtonUp

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 112 · function

```
FReply SGeometryCacheTimelineSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 112–120

```
114 Объявляет — FReply Reply = Splitter->OnMouseButtonUp(MyGeometry, MouseEvent);
115 Если (Reply.ShouldReleaseMouse())
117   Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
119 Возвращает Reply
```

<a id="sym-635898"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseMove

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 122 · function

```
FReply SGeometryCacheTimelineSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат Splitter->OnMouseMove с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Splitter->OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-635899"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseLeave

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.cpp, строка 127 · function

```
void SGeometryCacheTimelineSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Возвращает результат Splitter->OnMouseLeave с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Splitter->OnMouseLeave(MouseEvent)
```

<a id="sym-635900"></a>

## SGeometryCacheTimelineSplitterOverlay::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 25 · prototype

```
void SGeometryCacheTimelineSplitterOverlay::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0636.md#sym-635891)

<a id="sym-635901"></a>

## SGeometryCacheTimelineSplitterOverlay::OnArrangeChildren

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 28 · prototype

```
void SGeometryCacheTimelineSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635892)

Комментарий исходника

```
SwWidget interface
```

<a id="sym-635902"></a>

## SGeometryCacheTimelineSplitterOverlay::OnCursorQuery

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 29 · prototype

```
FCursorReply SGeometryCacheTimelineSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635894)

<a id="sym-635903"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseButtonDown

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 30 · prototype

```
FReply SGeometryCacheTimelineSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635895)

<a id="sym-635904"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseCaptureLost

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 31 · prototype

```
void SGeometryCacheTimelineSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635896)

<a id="sym-635905"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseButtonUp

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 32 · prototype

```
FReply SGeometryCacheTimelineSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635897)

<a id="sym-635906"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseMove

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 33 · prototype

```
FReply SGeometryCacheTimelineSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635898)

<a id="sym-635907"></a>

## SGeometryCacheTimelineSplitterOverlay::OnMouseLeave

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 34 · prototype

```
void SGeometryCacheTimelineSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635899)

<a id="sym-635908"></a>

## SGeometryCacheTimelineSplitterOverlay::GetSplitterHandlePadding

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineSplitterOverlay.h, строка 37 · prototype

```
FMargin SGeometryCacheTimelineSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635893)

<a id="sym-635909"></a>

## SGeometryCacheTimelineTransportControls::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 9 · function

```
void SGeometryCacheTimelineTransportControls::Construct(const FArguments & InArgs,const TSharedRef<FGeometryCacheTimelineBindingAsset> & InBindingAsset)
```

AST · строки 9–29

```
11 Записывает в WeakBindingAsset значение InBindingAsset
13 Объявляет — FGeometryCacheTimelineTransportControlArgs TransportControlArgs;
14 Записывает в TransportControlArgs.OnForwardPlay значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_Forward)
15 Записывает в TransportControlArgs.OnBackwardPlay значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_Backward)
16 Записывает в TransportControlArgs.OnForwardStep значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_Forward_Step)
17 Записывает в TransportControlArgs.OnBackwardStep значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_Backward_Step)
18 Записывает в TransportControlArgs.OnForwardEnd значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_Forward_End)
19 Записывает в TransportControlArgs.OnBackwardEnd значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_Backward_End)
20 Записывает в TransportControlArgs.OnToggleLooping значение FOnClicked::CreateSP(this, &SGeometryCacheTimelineTransportControls::OnClick_ToggleLoop)
21 Записывает в TransportControlArgs.OnGetLooping значение FOnGetLooping::CreateSP(this, &SGeometryCacheTimelineTransportControls::IsLoopStatusOn)
22 Записывает в TransportControlArgs.OnGetPlaybackMode значение FOnGetPlaybackMode::CreateSP(this, &SGeometryCacheTimelineTransportControls::GetPlaybackMode)
24 Операция — ChildSlot [ SNew(STimelineCustomTransportControl) .TransportArgs(TransportControlArgs) ]
```

<a id="sym-635910"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Forward_Step

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 31 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Forward_Step()
```

AST · строки 31–38

```
33 Если (WeakBindingAsset.IsValid())
35   Вызывает WeakBindingAsset.Pin()->GetPreviewComponent()->StepForward()
37 Возвращает FReply::Handled()
```

<a id="sym-635911"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Forward_End

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 40 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Forward_End()
```

AST · строки 40–47

```
42 Если (WeakBindingAsset.IsValid())
44   Вызывает WeakBindingAsset.Pin()->GetPreviewComponent()->ForwardEnd()
46 Возвращает FReply::Handled()
```

<a id="sym-635912"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Backward_Step

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 49 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Backward_Step()
```

AST · строки 49–56

```
51 Если (WeakBindingAsset.IsValid())
53   Вызывает WeakBindingAsset.Pin()->GetPreviewComponent()->StepBackward()
55 Возвращает FReply::Handled()
```

<a id="sym-635913"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Backward_End

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 58 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Backward_End()
```

AST · строки 58–65

```
60 Если (WeakBindingAsset.IsValid())
62   Вызывает WeakBindingAsset.Pin()->GetPreviewComponent()->BackwardEnd()
64 Возвращает FReply::Handled()
```

<a id="sym-635914"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Forward

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 67 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Forward()
```

AST · строки 67–94

```
69 Если (WeakBindingAsset.IsValid())
71   Объявляет — TWeakObjectPtr<UGeometryCacheComponent> GeometryCacheComponent = WeakBindingAsset.Pin()->GetPreviewComponent();
72   Объявляет — const bool bIsPlaying = GeometryCacheComponent->IsPlaying();
73   Объявляет — const bool bIsPlayingReversed = GeometryCacheComponent->IsPlayingReversed();
75   Если (bIsPlayingReversed && bIsPlaying)
77     Вызывает GeometryCacheComponent->Play()
79   Иначе
79     Если (bIsPlaying)
81       Вызывает GeometryCacheComponent->Stop()
83     Иначе
85       Если (GeometryCacheComponent->GetElapsedTime() >= GeometryCacheComponent->GetDuration())
87         Вызывает GeometryCacheComponent->SetCurrentTime(0.0f)
90       Вызывает GeometryCacheComponent->Play()
93 Возвращает FReply::Handled()
```

<a id="sym-635915"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Backward

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 96 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Backward()
```

AST · строки 96–124

```
98 Если (WeakBindingAsset.IsValid())
100   Объявляет — TWeakObjectPtr<UGeometryCacheComponent> GeometryCacheComponent = WeakBindingAsset.Pin()->GetPreviewComponent();
101   Объявляет — const bool bIsPlaying = GeometryCacheComponent->IsPlaying();
102   Объявляет — const bool bIsPlayingReversed = GeometryCacheComponent->IsPlayingReversed();
104   Если (!bIsPlayingReversed && bIsPlaying)
106     Вызывает GeometryCacheComponent->PlayReversed()
108   Иначе
108     Если (bIsPlaying)
110       Вызывает GeometryCacheComponent->Stop()
112     Иначе
114       Если (GeometryCacheComponent->GetElapsedTime() <= 0.0f)
116         Вызывает GeometryCacheComponent->SetCurrentTime(GeometryCacheComponent->GetDuration())
119       Вызывает GeometryCacheComponent->PlayReversed()
123 Возвращает FReply::Handled()
```

<a id="sym-635916"></a>

## SGeometryCacheTimelineTransportControls::OnClick_ToggleLoop

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 126 · function

```
FReply SGeometryCacheTimelineTransportControls::OnClick_ToggleLoop()
```

AST · строки 126–134

```
128 Если (WeakBindingAsset.IsValid())
130   Вызывает WeakBindingAsset.Pin()->GetPreviewComponent()->ToggleLooping()
133 Возвращает FReply::Handled()
```

<a id="sym-635917"></a>

## SGeometryCacheTimelineTransportControls::IsLoopStatusOn

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 136 · function

```
bool SGeometryCacheTimelineTransportControls::IsLoopStatusOn() const
```

AST · строки 136–143

```
138 Если (WeakBindingAsset.IsValid())
140   Возвращает WeakBindingAsset.Pin()->GetPreviewComponent()->IsLooping()
142 Возвращает false
```

<a id="sym-635918"></a>

## SGeometryCacheTimelineTransportControls::GetPlaybackMode

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.cpp, строка 145 · function

```
EPlaybackMode::Type SGeometryCacheTimelineTransportControls::GetPlaybackMode() const
```

AST · строки 145–165

```
147 Если (WeakBindingAsset.IsValid())
149   Объявляет — TWeakObjectPtr<UGeometryCacheComponent> GeometryCacheComponent = WeakBindingAsset.Pin()->GetPreviewComponent();
150   Если (GeometryCacheComponent.IsValid())
152     Если (GeometryCacheComponent->IsPlaying())
154       Если (GeometryCacheComponent->IsPlayingReversed())
156         Возвращает EPlaybackMode::PlayingReverse
159       Возвращает EPlaybackMode::PlayingForward
164 Возвращает EPlaybackMode::Stopped
```

<a id="sym-635919"></a>

## SGeometryCacheTimelineTransportControls::SLATE_BEGIN_ARGS

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 16 · function

```
SGeometryCacheTimelineTransportControls::SLATE_BEGIN_ARGS(SGeometryCacheTimelineTransportControls)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-635920"></a>

## SGeometryCacheTimelineTransportControls::SLATE_END_ARGS

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 18 · prototype

```
SGeometryCacheTimelineTransportControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-635921"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Forward_Step

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 24 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-0636.md#sym-635910)

<a id="sym-635922"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Forward_End

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 26 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-0636.md#sym-635911)

<a id="sym-635923"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Backward_Step

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 28 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-0636.md#sym-635912)

<a id="sym-635924"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Backward_End

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 30 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-0636.md#sym-635913)

<a id="sym-635925"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Forward

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 32 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Forward()
```

[Разбор связанной реализации](symbols-0636.md#sym-635914)

<a id="sym-635926"></a>

## SGeometryCacheTimelineTransportControls::OnClick_Backward

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 34 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_Backward()
```

[Разбор связанной реализации](symbols-0636.md#sym-635915)

<a id="sym-635927"></a>

## SGeometryCacheTimelineTransportControls::OnClick_ToggleLoop

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 36 · prototype

```
FReply SGeometryCacheTimelineTransportControls::OnClick_ToggleLoop()
```

[Разбор связанной реализации](symbols-0636.md#sym-635916)

<a id="sym-635928"></a>

## SGeometryCacheTimelineTransportControls::IsLoopStatusOn

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 38 · prototype

```
bool SGeometryCacheTimelineTransportControls::IsLoopStatusOn() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635917)

<a id="sym-635929"></a>

## SGeometryCacheTimelineTransportControls::GetPlaybackMode

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/SGeometryCacheTimelineTransportControls.h, строка 40 · prototype

```
EPlaybackMode::Type SGeometryCacheTimelineTransportControls::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635918)

<a id="sym-635930"></a>

## STimelineCustomTransportControl::MakeTransportControlWidget

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 34 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> STimelineCustomTransportControl::MakeTransportControlWidget(ETransportControlWidgetType WidgetType,bool bAreButtonsFocusable,const FOnMakeTransportWidget & MakeCustomWidgetDelegate)
```

AST · строки 34–134

```
36 Выбор ветви — switch (WidgetType)
38   Ветка ETransportControlWidgetType::BackwardEnd
39     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(TransportControlArgs.OnBackwardEnd) .Visibility(TransportControlArgs.OnBackwardEnd.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("ToFront", "To Front")) .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Backward_End")) ]
51   Ветка ETransportControlWidgetType::BackwardStep
52     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(TransportControlArgs.OnBackwardStep) .Visibility(TransportControlArgs.OnBackwardStep.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("ToPrevious", "To Previous")) .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Backward_Step")) ]
64   Ветка ETransportControlWidgetType::BackwardPlay
65     Возвращает SAssignNew(BackwardPlayButton, SButton) .OnClicked(TransportControlArgs.OnBackwardPlay) .Visibility(TransportControlArgs.OnBackwardPlay.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("Reverse", "Reverse")) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &STimelineCustomTransportControl::GetBackwardStatusIcon) ]
77   Ветка ETransportControlWidgetType::ForwardPlay
78     Возвращает SAssignNew(ForwardPlayButton, SButton) .OnClicked(TransportControlArgs.OnForwardPlay) .Visibility(TransportControlArgs.OnForwardPlay.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(this, &STimelineCustomTransportControl::GetForwardStatusTooltip) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &STimelineCustomTransportControl::GetForwardStatusIcon) ]
90   Ветка ETransportControlWidgetType::ForwardStep
91     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(TransportControlArgs.OnForwardStep) .Visibility(TransportControlArgs.OnForwardStep.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("ToNext", "To Next")) .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Forward_Step")) ]
103   Ветка ETransportControlWidgetType::ForwardEnd
104     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(TransportControlArgs.OnForwardEnd) .Visibility(TransportControlArgs.OnForwardEnd.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("ToEnd", "To End")) .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Forward_End")) ]
116   Ветка ETransportControlWidgetType::Loop
117     Возвращает SAssignNew(LoopButton, SButton) .OnClicked(TransportControlArgs.OnToggleLooping) .Visibility(TransportControlArgs.OnGetLooping.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(this, &STimelineCustomTransportControl::GetLoopStatusTooltip) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(bAreButtonsFocusable) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &STimelineCustomTransportControl::GetLoopStatusIcon) ]
129   Ветка default
131     Возвращает SNullWidget::NullWidget
```

<a id="sym-635931"></a>

## STimelineCustomTransportControl::Construct

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 136 · function

```
void STimelineCustomTransportControl::Construct(const FArguments & InArgs)
```

AST · строки 136–172

```
138 Записывает в TransportControlArgs значение InArgs._TransportArgs
140 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds);
143 Объявляет — TArray<ETransportControlWidgetType, TFixedAllocator<TransportControlConstants::NumTransportControlButtons>> ButtonWidgetTypes = { ETransportControlWidgetType::BackwardEnd, ETransportControlWidgetType::BackwardStep, ETransportControlWidgetType::BackwardPlay, ETransportControlWidgetType::ForwardPlay, ETransportControlWidgetType::ForwardStep, ETransportControlWidgetType::ForwardEnd, ETransportControlWidgetType::Loop, };
153 Перебор — for (ETransportControlWidgetType WidgetType : ButtonWidgetTypes)
155   Объявляет — TSharedPtr<SWidget> Widget = MakeTransportControlWidget(WidgetType, InArgs._TransportArgs.bAreButtonsFocusable);
156   Если (Widget.IsValid())
158     Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Widget.ToSharedRef() ]
168 Операция — ChildSlot [ HorizontalBox ]
```

<a id="sym-635932"></a>

## STimelineCustomTransportControl::IsTickable

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 174 · function

```
bool STimelineCustomTransportControl::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–177

```
176 Возвращает false
```

<a id="sym-635933"></a>

## STimelineCustomTransportControl::Tick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 179 · function

```
void STimelineCustomTransportControl::Tick(float DeltaTime)
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-635934"></a>

## STimelineCustomTransportControl::GetForwardStatusIcon

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 183 · function

```
const FSlateBrush * STimelineCustomTransportControl::GetForwardStatusIcon() const
```

AST · строки 183–197

```
185 Объявляет — EPlaybackMode::Type PlaybackMode = EPlaybackMode::Stopped;
186 Если (TransportControlArgs.OnGetPlaybackMode.IsBound())
188   Записывает в PlaybackMode значение TransportControlArgs.OnGetPlaybackMode.Execute()
191 Если (PlaybackMode == EPlaybackMode::PlayingForward)
193   Возвращает FAppStyle::Get().GetBrush("Animation.Pause")
196 Возвращает FAppStyle::Get().GetBrush("Animation.Forward")
```

<a id="sym-635935"></a>

## STimelineCustomTransportControl::GetForwardStatusTooltip

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 199 · function

```
FText STimelineCustomTransportControl::GetForwardStatusTooltip() const
```

AST · строки 199–208

```
201 Если (TransportControlArgs.OnGetPlaybackMode.IsBound() && TransportControlArgs.OnGetPlaybackMode.Execute() == EPlaybackMode::PlayingForward)
204   Возвращает LOCTEXT("Pause", "Pause")
207 Возвращает LOCTEXT("Play", "Play")
```

<a id="sym-635936"></a>

## STimelineCustomTransportControl::GetBackwardStatusIcon

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 210 · function

```
const FSlateBrush * STimelineCustomTransportControl::GetBackwardStatusIcon() const
```

AST · строки 210–219

```
212 Если (TransportControlArgs.OnGetPlaybackMode.IsBound() && TransportControlArgs.OnGetPlaybackMode.Execute() == EPlaybackMode::PlayingReverse)
215   Возвращает FAppStyle::Get().GetBrush("Animation.Pause")
218 Возвращает FAppStyle::Get().GetBrush("Animation.Backward")
```

<a id="sym-635937"></a>

## STimelineCustomTransportControl::GetLoopStatusIcon

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 221 · function

```
const FSlateBrush * STimelineCustomTransportControl::GetLoopStatusIcon() const
```

AST · строки 221–230

```
223 Если (TransportControlArgs.OnGetLooping.IsBound() && TransportControlArgs.OnGetLooping.Execute())
226   Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Enabled")
229 Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Disabled")
```

<a id="sym-635938"></a>

## STimelineCustomTransportControl::GetLoopStatusTooltip

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 232 · function

```
FText STimelineCustomTransportControl::GetLoopStatusTooltip() const
```

AST · строки 232–241

```
234 Если (TransportControlArgs.OnGetLooping.IsBound() && TransportControlArgs.OnGetLooping.Execute())
237   Возвращает LOCTEXT("Looping", "Looping")
240 Возвращает LOCTEXT("NoLooping", "No Looping")
```

<a id="sym-635939"></a>

## STimelineCustomTransportControl::TickPlayback

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 243 · function

```
EActiveTimerReturnType STimelineCustomTransportControl::TickPlayback(double InCurrentTime,float InDeltaTime)
```

AST · строки 243–247

```
245 Вызывает TransportControlArgs.OnTickPlayback.Execute(InCurrentTime, InDeltaTime)
246 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-635940"></a>

## STimelineCustomTransportControl::OnToggleLooping

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.cpp, строка 249 · function

```
FReply STimelineCustomTransportControl::OnToggleLooping()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FReply::Handled()
```

<a id="sym-635941"></a>

## FGeometryCacheTimelineTransportControlArgs::FGeometryCacheTimelineTransportControlArgs

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 25 · function

```
FGeometryCacheTimelineTransportControlArgs::FGeometryCacheTimelineTransportControlArgs()
```

AST · строки 25–37

```
26 Инициализирует — : OnForwardPlay() , OnBackwardPlay() , OnForwardStep() , OnBackwardStep() , OnForwardEnd() , OnBackwardEnd() , OnToggleLooping() , OnGetLooping() , OnGetPlaybackMode() , OnTickPlayback() , bAreButtonsFocusable(true)
37 Пустое тело функции.
```

<a id="sym-635942"></a>

## STimelineCustomTransportControl::SLATE_BEGIN_ARGS

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 55 · function

```
STimelineCustomTransportControl::SLATE_BEGIN_ARGS(STimelineCustomTransportControl)
```

AST · строки 55–57

```
56 Инициализирует — :_TransportArgs()
57 Пустое тело функции.
```

<a id="sym-635943"></a>

## STimelineCustomTransportControl::SLATE_ARGUMENT

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 58 · prototype

```
STimelineCustomTransportControl::SLATE_ARGUMENT(FGeometryCacheTimelineTransportControlArgs,TransportArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-635944"></a>

## STimelineCustomTransportControl::~STimelineCustomTransportControl

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 68 · prototype

```
STimelineCustomTransportControl::~STimelineCustomTransportControl()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635945"></a>

## STimelineCustomTransportControl::IsTickable

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 73 · prototype

```
bool STimelineCustomTransportControl::IsTickable() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635932)

Комментарий исходника

```
Begin FTickableObjectBase implementation
```

<a id="sym-635946"></a>

## STimelineCustomTransportControl::Tick

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 74 · prototype

```
void STimelineCustomTransportControl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0636.md#sym-635933)

<a id="sym-635947"></a>

## STimelineCustomTransportControl::GetStatId

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 75 · function

```
TStatId STimelineCustomTransportControl::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами STimelineCustomTransportControl, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(STimelineCustomTransportControl, STATGROUP_Tickables)
```

<a id="sym-635948"></a>

## STimelineCustomTransportControl::GetForwardStatusIcon

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 79 · prototype

```
const FSlateBrush * STimelineCustomTransportControl::GetForwardStatusIcon() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635934)

<a id="sym-635949"></a>

## STimelineCustomTransportControl::GetForwardStatusTooltip

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 80 · prototype

```
FText STimelineCustomTransportControl::GetForwardStatusTooltip() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635935)

<a id="sym-635950"></a>

## STimelineCustomTransportControl::GetBackwardStatusIcon

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 81 · prototype

```
const FSlateBrush * STimelineCustomTransportControl::GetBackwardStatusIcon() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635936)

<a id="sym-635951"></a>

## STimelineCustomTransportControl::GetLoopStatusIcon

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 82 · prototype

```
const FSlateBrush * STimelineCustomTransportControl::GetLoopStatusIcon() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635937)

<a id="sym-635952"></a>

## STimelineCustomTransportControl::GetLoopStatusTooltip

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 83 · prototype

```
FText STimelineCustomTransportControl::GetLoopStatusTooltip() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635938)

<a id="sym-635953"></a>

## STimelineCustomTransportControl::TickPlayback

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 86 · prototype

```
EActiveTimerReturnType STimelineCustomTransportControl::TickPlayback(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0636.md#sym-635939)

Комментарий исходника

```
Executes the OnTickPlayback delegate
```

<a id="sym-635954"></a>

## STimelineCustomTransportControl::OnToggleLooping

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 88 · prototype

```
FReply STimelineCustomTransportControl::OnToggleLooping()
```

[Разбор связанной реализации](symbols-0636.md#sym-635940)

<a id="sym-635955"></a>

## STimelineCustomTransportControl::MakeTransportControlWidget

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Private/Widgets/STimelineCustomTransportControl.h, строка 91 · prototype

```
TSharedPtr<SWidget> STimelineCustomTransportControl::MakeTransportControlWidget(ETransportControlWidgetType WidgetType,bool bAreButtonsFocusable,const FOnMakeTransportWidget & MakeCustomWidgetDelegate=FOnMakeTransportWidget ())
```

Комментарий исходника

```
Make default transport control widgets
```

<a id="sym-635956"></a>

## FGeometryCacheEdModule::FGeometryCacheEdModule

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Public/GeometryCacheEdModule.h, строка 13 · function

```
FGeometryCacheEdModule::FGeometryCacheEdModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-635957"></a>

## FGeometryCacheEdModule::StartupModule

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Public/GeometryCacheEdModule.h, строка 15 · prototype

```
void FGeometryCacheEdModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-635958"></a>

## FGeometryCacheEdModule::ShutdownModule

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Public/GeometryCacheEdModule.h, строка 16 · prototype

```
void FGeometryCacheEdModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0636.md#sym-635714)

<a id="sym-635959"></a>

## FGeometryCacheEdModule::Get

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Public/GeometryCacheEdModule.h, строка 24 · function

```
FGeometryCacheEdModule & FGeometryCacheEdModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< FGeometryCacheEdModule >("GeometryCacheEd")
```

<a id="sym-635960"></a>

## FGeometryCacheEdModule::IsAvailable

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/Public/GeometryCacheEdModule.h, строка 34 · function

```
bool FGeometryCacheEdModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "GeometryCacheEd" )
```

<a id="sym-635961"></a>

## AcquireGeometryCacheFromObjectGuid

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 28 · function

```
UGeometryCacheComponent * AcquireGeometryCacheFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 28–51

```
30 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
32 Если (AActor* Actor = Cast<AActor>(BoundObject))
34   Перебор — for (UActorComponent* Component : Actor->GetComponents())
36     Если (UGeometryCacheComponent* GeometryMeshComp = Cast<UGeometryCacheComponent>(Component))
38       Возвращает GeometryMeshComp
42 Иначе
42   Если (UGeometryCacheComponent* GeometryMeshComp = Cast<UGeometryCacheComponent>(BoundObject))
44     Если (GeometryMeshComp->GetGeometryCache())
46       Возвращает GeometryMeshComp
50 Возвращает nullptr
```

<a id="sym-635962"></a>

## FGeometryCacheSection::FGeometryCacheSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 54 · function

```
FGeometryCacheSection::FGeometryCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 54–59

```
55 Инициализирует — : Section(*CastChecked<UMovieSceneGeometryCacheSection>(&InSection)) , Sequencer(InSequencer) , InitialFirstLoopStartOffsetDuringResize(0) , InitialStartTimeDuringResize(0)
59 Пустое тело функции.
```

<a id="sym-635963"></a>

## FGeometryCacheSection::GetSectionObject

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 62 · function

```
UMovieSceneSection * FGeometryCacheSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 62–65

```
64 Возвращает &Section
```

<a id="sym-635964"></a>

## FGeometryCacheSection::GetSectionTitle

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 68 · function

```
FText FGeometryCacheSection::GetSectionTitle() const
```

AST · строки 68–76

```
70 Если (Section.Params.GeometryCacheAsset != nullptr)
72   Возвращает FText::FromString(Section.Params.GeometryCacheAsset->GetName())
75 Возвращает LOCTEXT("NoGeometryCacheSection", "No GeometryCache")
```

<a id="sym-635965"></a>

## FGeometryCacheSection::GetSectionHeight

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 79 · function

```
float FGeometryCacheSection::GetSectionHeight() const
```

AST · строки 79–82

```
81 Возвращает (float)GeometryCacheEditorConstants::AnimationTrackHeight
```

<a id="sym-635966"></a>

## FGeometryCacheSection::OnPaintSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 85 · function

```
int32 FGeometryCacheSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 85–187

```
87 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
89 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
91 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
93 Объявляет — static const FSlateBrush* GenericDivider = FAppStyle::GetBrush("Sequencer.GenericDivider");
95 Если (!Section.HasStartFrame() || !Section.HasEndFrame())
97   Возвращает LayerId
100 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
103 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(Section.Params.PlayRate) ? 1.0f : Section.Params.PlayRate;
104 Объявляет — const float Duration = Section.Params.GetSequenceLength();
105 Объявляет — const float SeqLength = static_cast<float>(Duration - TickResolution.AsSeconds(Section.Params.StartFrameOffset + Section.Params.EndFrameOffset) / AnimPlayRate);
106 Объявляет — const float FirstLoopSeqLength = static_cast<float>(SeqLength - TickResolution.AsSeconds(Section.Params.FirstLoopStartFrameOffset) / AnimPlayRate);
108 Если (!FMath::IsNearlyZero(SeqLength, KINDA_SMALL_NUMBER) && SeqLength > 0)
110   Объявляет — float MaxOffset = static_cast<float>(Section.GetRange().Size<FFrameTime>() / TickResolution);
111   Объявляет — float OffsetTime = FirstLoopSeqLength;
112   Объявляет — float StartTime = static_cast<float>(Section.GetInclusiveStartFrame() / TickResolution);
114   Цикл с условием — while (OffsetTime < MaxOffset)
116     Объявляет — float OffsetPixel = TimeToPixelConverter.SecondsToPixel(StartTime + OffsetTime) - TimeToPixelConverter.SecondsToPixel(StartTime);
118     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId, Painter.SectionGeometry.MakeChild( FVector2D(2.f, Painter.SectionGeometry.Size.Y - 2.f), FSlateLayoutTransform(FVector2D(OffsetPixel, 1.f)) ).ToPaintGeometry(), GenericDivider, DrawEffects )
129     Обновляет OffsetTime операцией += с SeqLength
133 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
134 Если (Painter.bIsSelected && SequencerPtr.IsValid())
136   Объявляет — FFrameTime CurrentTime = SequencerPtr->GetLocalTime().Time;
137   Если (Section.GetRange().Contains(CurrentTime.FrameNumber) && Section.Params.GeometryCacheAsset != nullptr)
139     Объявляет — const float Time = TimeToPixelConverter.FrameToPixel(CurrentTime);
141     Объявляет — UGeometryCache* GeometryCache = Section.Params.GeometryCacheAsset;
144     Объявляет — const float AnimTime = Section.MapTimeToAnimation(Duration, CurrentTime, TickResolution);
145     Объявляет — int32 FrameTime = GeometryCache->GetFrameAtTime(AnimTime);
146     Объявляет — FString FrameString = FString::FromInt(FrameTime);
148     Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
149     Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
150     Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
153     Объявляет — static const float TextOffsetPx = 10.f;
154     Объявляет — bool bDrawLeft = (Painter.SectionGeometry.Size.X - Time) < (TextSize.X + 22.f) - TextOffsetPx;
155     Объявляет — float TextPosition = bDrawLeft ? static_cast<float>(Time - TextSize.X - TextOffsetPx) : Time + TextOffsetPx;
157     Объявляет — const float MajorTickHeight = 9.0f;
158     Объявляет — FVector2D TextOffset(TextPosition, Painter.SectionGeometry.Size.Y - (MajorTickHeight + TextSize.Y));
160     Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
161     Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
164     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 5, Painter.SectionGeometry.ToPaintGeometry(TextSize + 2.0f * BoxPadding, FSlateLayoutTransform(TextOffset - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
173     Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 6, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, DrawEffects, DrawColor )
186 Возвращает LayerId
```

<a id="sym-635967"></a>

## FGeometryCacheSection::BeginResizeSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 189 · function

```
void FGeometryCacheSection::BeginResizeSection()
```

AST · строки 189–193

```
191 Записывает в InitialFirstLoopStartOffsetDuringResize значение Section.Params.FirstLoopStartFrameOffset
192 Записывает в InitialStartTimeDuringResize значение Section.HasStartFrame() ? Section.GetInclusiveStartFrame() : 0
```

<a id="sym-635968"></a>

## FGeometryCacheSection::ResizeSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 195 · function

```
void FGeometryCacheSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 195–223

```
198 Если (ResizeMode == SSRM_LeadingEdge)
200   Объявляет — FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
201   Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((ResizeTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
203   Обновляет StartOffset операцией += с InitialFirstLoopStartOffsetDuringResize
205   Если (StartOffset < 0)
208     Записывает в ResizeTime значение ResizeTime - StartOffset
210     Записывает в StartOffset значение FFrameNumber(0)
212   Иначе
215     Объявляет — const FFrameNumber SeqLength = FrameRate.AsFrameNumber(Section.Params.GetSequenceLength()) - Section.Params.StartFrameOffset - Section.Params.EndFrameOffset;
216     Записывает в StartOffset значение StartOffset % SeqLength
219   Записывает в Section.Params.FirstLoopStartFrameOffset значение StartOffset
222 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-635969"></a>

## FGeometryCacheSection::BeginSlipSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 225 · function

```
void FGeometryCacheSection::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает BeginResizeSection()
```

<a id="sym-635970"></a>

## FGeometryCacheSection::SlipSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 230 · function

```
void FGeometryCacheSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 230–254

```
232 Объявляет — FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
233 Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((SlipTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
235 Обновляет StartOffset операцией += с InitialFirstLoopStartOffsetDuringResize
237 Если (StartOffset < 0)
240   Записывает в SlipTime значение SlipTime - StartOffset
242   Записывает в StartOffset значение FFrameNumber(0)
244 Иначе
247   Объявляет — const FFrameNumber SeqLength = FrameRate.AsFrameNumber(Section.Params.GetSequenceLength()) - Section.Params.StartFrameOffset - Section.Params.EndFrameOffset;
248   Записывает в StartOffset значение StartOffset % SeqLength
251 Записывает в Section.Params.FirstLoopStartFrameOffset значение StartOffset
253 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-635971"></a>

## FGeometryCacheSection::BeginDilateSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 256 · function

```
void FGeometryCacheSection::BeginDilateSection()
```

Выполняет присваивание Section.PreviousPlayRate из Section.Params.PlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в Section.PreviousPlayRate значение Section.Params.PlayRate
```

<a id="sym-635972"></a>

## FGeometryCacheSection::DilateSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 260 · function

```
void FGeometryCacheSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 260–264

```
262 Записывает в Section.Params.PlayRate значение Section.PreviousPlayRate / DilationFactor
263 Вызывает Section.SetRange(NewRange)
```

<a id="sym-635973"></a>

## FGeometryCacheTrackEditor::FGeometryCacheTrackEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 266 · function

```
FGeometryCacheTrackEditor::FGeometryCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 266–268

```
267 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
268 Пустое тело функции.
```

<a id="sym-635974"></a>

## FGeometryCacheTrackEditor::CreateTrackEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 271 · function

```
TSharedRef<ISequencerTrackEditor> FGeometryCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 271–274

```
273 Возвращает MakeShareable(new FGeometryCacheTrackEditor(InSequencer))
```

<a id="sym-635975"></a>

## FGeometryCacheTrackEditor::SupportsSequence

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 277 · function

```
bool FGeometryCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 277–287

```
279 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneGeometryCacheTrack::StaticClass()) : ETrackSupport::Default;
281 Если (TrackSupported == ETrackSupport::NotSupported)
283   Возвращает false
286 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-635976"></a>

## FGeometryCacheTrackEditor::SupportsType

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 289 · function

```
bool FGeometryCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 289–292

```
291 Возвращает Type == UMovieSceneGeometryCacheTrack::StaticClass()
```

<a id="sym-635977"></a>

## FGeometryCacheTrackEditor::MakeSectionInterface

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 295 · function

```
TSharedRef<ISequencerSection> FGeometryCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 295–300

```
297 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
299 Возвращает MakeShareable(new FGeometryCacheSection(SectionObject, GetSequencer()))
```

<a id="sym-635978"></a>

## FGeometryCacheTrackEditor::GetDisplayName

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 302 · function

```
FText FGeometryCacheTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GeometryCacheTrackEditor_DisplayName", "Geometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает LOCTEXT("GeometryCacheTrackEditor_DisplayName", "Geometry")
```

<a id="sym-635979"></a>

## FGeometryCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 307 · function

```
void FGeometryCacheTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 307–327

```
309 Если (ObjectClass->IsChildOf(UGeometryCacheComponent::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass()))
311   Объявляет — UGeometryCacheComponent* GeomMeshComp = AcquireGeometryCacheFromObjectGuid(ObjectBindings[0], GetSequencer());
313   Если (GeomMeshComp)
315     Объявляет — UMovieSceneTrack* Track = nullptr;
317     Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddGeometryCache", "Geometry Cache"), NSLOCTEXT("Sequencer", "AddGeometryCacheTooltip", "Adds a Geometry Cache track."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FGeometryCacheTrackEditor::BuildGeometryCacheTrack, ObjectBindings, Track) ) )
```

<a id="sym-635980"></a>

## FGeometryCacheTrackEditor::BuildGeometryCacheTrack

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 329 · function

```
void FGeometryCacheTrackEditor::BuildGeometryCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

AST · строки 329–352

```
331 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
333 Если (SequencerPtr.IsValid())
335   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddGeometryCache_Transaction", "Add Geometry Cache"));
337   Перебор — for (FGuid ObjectBinding : ObjectBindings)
339     Если (ObjectBinding.IsValid())
341       Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
343       Объявляет — UGeometryCacheComponent* GeomMeshComp = AcquireGeometryCacheFromObjectGuid(ObjectBinding, GetSequencer());
345       Если (Object && GeomMeshComp)
347         Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FGeometryCacheTrackEditor::AddKeyInternal, Object, GeomMeshComp, Track))
```

<a id="sym-635981"></a>

## FGeometryCacheTrackEditor::AddKeyInternal

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 354 · function

```
FKeyPropertyResult FGeometryCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UGeometryCacheComponent * GeomCacheComp,UMovieSceneTrack * Track)
```

AST · строки 354–384

```
356 Объявляет — FKeyPropertyResult KeyPropertyResult;
358 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
359 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
360 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
361 Если (ObjectHandle.IsValid())
363   Если (!Track)
365     Записывает в Track значение AddTrack(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectHandle, UMovieSceneGeometryCacheTrack::StaticClass(), NAME_None)
366     Записывает в KeyPropertyResult.bTrackCreated значение true
369   Если (ensure(Track))
371     Вызывает Track->Modify()
373     Объявляет — UMovieSceneSection* NewSection = Cast<UMovieSceneGeometryCacheTrack>(Track)->AddNewAnimation(KeyTime, GeomCacheComp);
374     Записывает в KeyPropertyResult.bTrackModified значение true
375     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
377     Вызывает GetSequencer()->EmptySelection()
378     Вызывает GetSequencer()->SelectSection(NewSection)
379     Вызывает GetSequencer()->ThrobSectionSelection()
383 Возвращает KeyPropertyResult
```

<a id="sym-635982"></a>

## FGeometryCacheTrackEditor::BuildOutlinerEditWidget

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 387 · function

```
TSharedPtr<SWidget> FGeometryCacheTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 387–414

```
389 Объявляет — UGeometryCacheComponent* GeomMeshComp = AcquireGeometryCacheFromObjectGuid(ObjectBinding, GetSequencer());
391 Если (GeomMeshComp)
393   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
395   Объявляет — auto SubMenuCallback = [this, ObjectBinding, Track]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); TArray<FGuid> ObjectBindings; ObjectBindings.Add(ObjectBinding); BuildGeometryCacheTrack(ObjectBindings, Track); return MenuBuilder.MakeWidget(); };
407   Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("GeomCacheText", "Geometry Cache"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
409 Иначе
411   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-635983"></a>

## FGeometryCacheTrackEditor::BuildOutlinerEditWidget::__anoncc33c29c0102

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 396 · function

```
TSharedRef<SWidget> FGeometryCacheTrackEditor::BuildOutlinerEditWidget::__anoncc33c29c0102()
```

Лямбда AST · строки 396–405

```
395 Захват лямбды — [this, ObjectBinding, Track]
397 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
399 Объявляет — TArray<FGuid> ObjectBindings;
400 Вызывает ObjectBindings.Add(ObjectBinding)
402 Вызывает BuildGeometryCacheTrack(ObjectBindings, Track)
404 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-635984"></a>

## FGeometryCacheTrackEditor::GetIconBrush

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.cpp, строка 416 · function

```
const FSlateBrush * FGeometryCacheTrackEditor::GetIconBrush() const
```

AST · строки 416–419

```
418 Возвращает FSlateIconFinder::FindIconForClass(UGeometryCacheComponent::StaticClass()).GetIcon()
```

<a id="sym-635985"></a>

## FGeometryCacheTrackEditor::FGeometryCacheTrackEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 30 · prototype

```
UE_API FGeometryCacheTrackEditor::FGeometryCacheTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0636.md#sym-635973)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-635986"></a>

## FGeometryCacheTrackEditor::~FGeometryCacheTrackEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 33 · prototype

```
FGeometryCacheTrackEditor::~FGeometryCacheTrackEditor()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635987"></a>

## FGeometryCacheTrackEditor::CreateTrackEditor

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 41 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FGeometryCacheTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0636.md#sym-635974)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-635988"></a>

## FGeometryCacheTrackEditor::GetDisplayName

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 46 · prototype

```
UE_API FText FGeometryCacheTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635978)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-635989"></a>

## FGeometryCacheTrackEditor::BuildObjectBindingTrackMenu

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 47 · prototype

```
UE_API void FGeometryCacheTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0636.md#sym-635979)

<a id="sym-635990"></a>

## FGeometryCacheTrackEditor::MakeSectionInterface

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 48 · prototype

```
UE_API TSharedRef<ISequencerSection> FGeometryCacheTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0636.md#sym-635977)

<a id="sym-635991"></a>

## FGeometryCacheTrackEditor::SupportsSequence

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 49 · prototype

```
UE_API bool FGeometryCacheTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635975)

<a id="sym-635992"></a>

## FGeometryCacheTrackEditor::SupportsType

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 50 · prototype

```
UE_API bool FGeometryCacheTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635976)

<a id="sym-635993"></a>

## FGeometryCacheTrackEditor::BuildOutlinerEditWidget

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 51 · prototype

```
UE_API TSharedPtr<SWidget> FGeometryCacheTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0636.md#sym-635982)

<a id="sym-635994"></a>

## FGeometryCacheTrackEditor::GetIconBrush

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 52 · prototype

```
UE_API const FSlateBrush * FGeometryCacheTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635984)

<a id="sym-635995"></a>

## FGeometryCacheTrackEditor::BuildGeometryCacheTrack

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 56 · prototype

```
UE_API void FGeometryCacheTrackEditor::BuildGeometryCacheTrack(TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0636.md#sym-635980)

<a id="sym-635996"></a>

## FGeometryCacheTrackEditor::AddKeyInternal

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 59 · prototype

```
UE_API FKeyPropertyResult FGeometryCacheTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UGeometryCacheComponent * GeomCacheComp,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0636.md#sym-635981)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-635997"></a>

## FGeometryCacheSection::FGeometryCacheSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 71 · prototype

```
FGeometryCacheSection::FGeometryCacheSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0636.md#sym-635962)

Комментарий исходника

```
Constructor.
```

<a id="sym-635998"></a>

## FGeometryCacheSection::~FGeometryCacheSection

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 74 · prototype

```
FGeometryCacheSection::~FGeometryCacheSection()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-635999"></a>

## FGeometryCacheSection::GetSectionObject

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 80 · prototype

```
UMovieSceneSection * FGeometryCacheSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0636.md#sym-635963)

<a id="sym-636000"></a>

## FGeometryCacheSection::GetSectionTitle

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/Classes/GeometryCacheTrackEditor.h, строка 81 · prototype

```
FText FGeometryCacheSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635964)

