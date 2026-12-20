# Записи 78001–79000

[По модулям](README.md) · [Предыдущий том](symbols-0078.md) · [Следующий том](symbols-0080.md)

<a id="sym-78001"></a>

## FLiveLinkUnrealDeviceModule::StartupModule::__anon29f1c6a30102

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkUnrealDeviceModule.cpp, строка 19 · function

```
FLiveLinkUnrealDeviceModule::StartupModule::__anon29f1c6a30102()
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [this]
20 Записывает в UnrealDeviceAuxManager значение MakeUnique<FLiveLinkHubUnrealDeviceAuxManager>()
```

<a id="sym-78002"></a>

## FLiveLinkUnrealDeviceModule::PreUnloadCallback

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkUnrealDeviceModule.cpp, строка 25 · function

```
void FLiveLinkUnrealDeviceModule::PreUnloadCallback()
```

Передаёт управление UnrealDeviceAuxManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает UnrealDeviceAuxManager.Reset()
```

<a id="sym-78003"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkUnrealDeviceModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FLiveLinkUnrealDeviceModule,LiveLinkUnrealDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-78004"></a>

## FUnrealDeviceTest::RunTest

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Tests/LiveLinkUnrealDeviceTests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUnrealDeviceTest,"LiveLinkHub.UnrealDevice",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FUnrealDeviceTest::RunTest(const FString & Parameters)
```

AST · строки 11–16

```
13 Объявляет — ULiveLinkUnrealDevice* Device = NewObject<ULiveLinkUnrealDevice>();
15 Возвращает true
```

<a id="sym-78005"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosClothGenerator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-78006"></a>

## UE::Chaos::ClothGenerator::Private::ParseFrames

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 42 · function

```
TArray<int32> UE::Chaos::ClothGenerator::Private::ParseFrames(const FString & FramesString)
```

AST · строки 42–92

```
44 Объявляет — TArray<int32> Result;
45 Объявляет — static const FRegexPattern AllowedCharsPattern(TEXT("^[-,0-9\\s]+$"));
47 Если (!FRegexMatcher(AllowedCharsPattern, FramesString).FindNext())
49   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Input contains invalid characters.")
50   Возвращает Result
53 Объявляет — static const FRegexPattern SingleNumberPattern(TEXT("^\\s*(\\d+)\\s*$"));
54 Объявляет — static const FRegexPattern RangePattern(TEXT("^\\s*(\\d+)\\s*-\\s*(\\d+)\\s*$"));
56 Объявляет — TArray<FString> Segments;
57 Вызывает FramesString.ParseIntoArray(Segments, TEXT(","), true)
58 Перебор — for (const FString& Segment : Segments)
60   Объявляет — bool bSegmentValid = false;
62   Объявляет — FRegexMatcher SingleNumberMatcher(SingleNumberPattern, Segment);
63   Если (SingleNumberMatcher.FindNext())
65     Объявляет — const int32 SingleNumber = FCString::Atoi(*SingleNumberMatcher.GetCaptureGroup(1));
66     Вызывает Result.Add(SingleNumber)
67     Записывает в bSegmentValid значение true
69   Иначе
71     Объявляет — FRegexMatcher RangeMatcher(RangePattern, Segment);
72     Если (RangeMatcher.FindNext())
74       Объявляет — const int32 RangeStart = FCString::Atoi(*RangeMatcher.GetCaptureGroup(1));
75       Объявляет — const int32 RangeEnd = FCString::Atoi(*RangeMatcher.GetCaptureGroup(2));
77       Цикл — for (int32 i = RangeStart; i <= RangeEnd; ++i)
79         Вызывает Result.Add(i)
81       Записывает в bSegmentValid значение true
85   Если (!bSegmentValid)
87     Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Invalid format in segment: %ls", *Segment)
91 Возвращает Result
```

<a id="sym-78007"></a>

## UE::Chaos::ClothGenerator::Private::Range

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 94 · function

```
TArray<int32> UE::Chaos::ClothGenerator::Private::Range(int32 End)
```

AST · строки 94–103

```
96 Объявляет — TArray<int32> Result;
97 Вызывает Result.Reserve(End)
98 Цикл — for (int32 Index = 0; Index < End; ++Index)
100   Вызывает Result.Add(Index)
102 Возвращает Result
```

<a id="sym-78008"></a>

## UE::Chaos::ClothGenerator::Private::Range

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 105 · function

```
TArray<uint32> UE::Chaos::ClothGenerator::Private::Range(uint32 Start,uint32 End)
```

AST · строки 105–115

```
107 Объявляет — TArray<uint32> Result;
108 Объявляет — const uint32 Num = End - Start;
109 Вызывает Result.SetNumUninitialized(Num)
110 Цикл — for (uint32 Index = 0; Index < Num; ++Index)
112   Вызывает Result.Add(Index + Start)
114 Возвращает Result
```

<a id="sym-78009"></a>

## UE::Chaos::ClothGenerator::Private::GetNumVertices

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 117 · function

```
int32 UE::Chaos::ClothGenerator::Private::GetNumVertices(const FSkeletalMeshLODRenderData & LODData)
```

AST · строки 117–125

```
119 Объявляет — int32 NumVertices = 0;
120 Перебор — for(const FSkelMeshRenderSection& Section : LODData.RenderSections)
122   Обновляет NumVertices операцией += с Section.NumVertices
124 Возвращает NumVertices
```

<a id="sym-78010"></a>

## UE::Chaos::ClothGenerator::Private::GetNumVertices

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 127 · function

```
int32 UE::Chaos::ClothGenerator::Private::GetNumVertices(const USkeletalMesh & SkeletalMesh)
```

AST · строки 127–137

```
129 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh.GetResourceForRendering();
130 Объявляет — constexpr int32 LODIndex = 0;
131 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LODIndex))
133   Возвращает INDEX_NONE
135 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
136 Возвращает GetNumVertices(LODData)
```

<a id="sym-78011"></a>

## UE::Chaos::ClothGenerator::Private::ShrinkToValidFrames

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 139 · function

```
TArrayView<TArray<FVector3f>> UE::Chaos::ClothGenerator::Private::ShrinkToValidFrames(const TArrayView<TArray<FVector3f>> & Positions,int32 NumVertices)
```

AST · строки 139–151

```
141 Объявляет — int32 NumValidFrames = 0;
142 Перебор — for (const TArray<FVector3f>& Frame : Positions)
144   Если (Frame.Num() != NumVertices)
146     Выходит из ближайшего цикла или switch — break;
148   Операция — ++NumValidFrames
150 Возвращает TArrayView<TArray<FVector3f>>(Positions.GetData(), NumValidFrames)
```

<a id="sym-78012"></a>

## UE::Chaos::ClothGenerator::Private::GetUV0s

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 153 · function

```
TArray<FVector2f> UE::Chaos::ClothGenerator::Private::GetUV0s(const FSkeletalMeshLODRenderData & LODData)
```

AST · строки 153–164

```
155 Объявляет — TArray<FVector2f> UV0s;
156 Объявляет — const FStaticMeshVertexBuffer& StaticMeshVertexBuffer = LODData.StaticVertexBuffers.StaticMeshVertexBuffer;
157 Объявляет — const int32 NumVertices = StaticMeshVertexBuffer.GetNumVertices();
158 Вызывает UV0s.SetNumZeroed(NumVertices)
159 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
161   Записывает в UV0s[Index] значение StaticMeshVertexBuffer.GetVertexUV(Index, 0)
163 Возвращает UV0s
```

<a id="sym-78013"></a>

## UE::Chaos::ClothGenerator::Private::GetColors

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 166 · function

```
TArray<FColor> UE::Chaos::ClothGenerator::Private::GetColors(const FSkeletalMeshLODRenderData & LODData,int32 NumVertices)
```

AST · строки 166–186

```
168 Объявляет — TArray<FColor> Colors;
169 Вызывает Colors.SetNum(NumVertices)
170 Объявляет — const FColorVertexBuffer& ColorVertexBuffer = LODData.StaticVertexBuffers.ColorVertexBuffer;
171 Если (ColorVertexBuffer.GetNumVertices() == NumVertices)
173   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
175     Записывает в Colors[Index] значение ColorVertexBuffer.VertexColor(Index)
178 Иначе
180   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
182     Записывает в Colors[Index] значение FColor::White
185 Возвращает Colors
```

<a id="sym-78014"></a>

## UE::Chaos::ClothGenerator::Private::GetMaterialInterfaces

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 188 · function

```
TArray<TObjectPtr<UMaterialInterface>> UE::Chaos::ClothGenerator::Private::GetMaterialInterfaces(const USkinnedAsset & Asset)
```

AST · строки 188–198

```
190 Объявляет — const TArray<FSkeletalMaterial>& Materials = Asset.GetMaterials();
191 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Interfaces;
192 Вызывает Interfaces.SetNum(Materials.Num())
193 Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
195   Записывает в Interfaces[Index] значение Materials[Index].MaterialInterface
197 Возвращает Interfaces
```

<a id="sym-78015"></a>

## UE::Chaos::ClothGenerator::Private::GetImportPartIntervals

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 200 · function

```
TArray<TInterval<int32>> UE::Chaos::ClothGenerator::Private::GetImportPartIntervals(FSkeletalMeshConstAttributes MeshAttributes)
```

AST · строки 200–214

```
202 Объявляет — const int32 NumParts = MeshAttributes.GetNumSourceGeometryParts();
203 Объявляет — const FSkeletalMeshAttributes::FSourceGeometryPartVertexOffsetAndCountConstRef OffsetAndCounts = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
204 Объявляет — TArray<TInterval<int32>> Result;
205 Вызывает Result.SetNum(NumParts)
206 Цикл — for (int32 PartIndex = 0; PartIndex < NumParts; ++PartIndex)
208   Объявляет — TConstArrayView<int32> OffsetAndCount = OffsetAndCounts.Get(PartIndex);
209   Объявляет — const int32 Offset = OffsetAndCount[0];
210   Объявляет — const int32 Count = OffsetAndCount[1];
211   Записывает в Result[PartIndex] значение TInterval<int32>(Offset, Offset + Count - 1)
213 Возвращает Result
```

<a id="sym-78016"></a>

## UE::Chaos::ClothGenerator::Private::GetPartIndexFromVertexIndex

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 216 · function

```
int32 UE::Chaos::ClothGenerator::Private::GetPartIndexFromVertexIndex(int32 VertexIndex,const TArray<int32> & MeshToImportVertexMap,const TArray<TInterval<int32>> & ImportPartIntervals)
```

AST · строки 216–233

```
218 Если (!MeshToImportVertexMap.IsValidIndex(VertexIndex))
220   Возвращает INDEX_NONE
222 Объявляет — const int32 ImportIndex = MeshToImportVertexMap[VertexIndex];
223 Объявляет — const int32 NumParts = ImportPartIntervals.Num();
224 Цикл — for (int32 PartIndex = 0; PartIndex < NumParts; ++PartIndex)
226   Объявляет — const TInterval<int32>& Interval = ImportPartIntervals[PartIndex];
227   Если (Interval.Contains(ImportIndex))
229     Возвращает PartIndex
232 Возвращает INDEX_NONE
```

<a id="sym-78017"></a>

## UE::Chaos::ClothGenerator::Private::GetVertexToPart

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 235 · function

```
TArray<int32> UE::Chaos::ClothGenerator::Private::GetVertexToPart(const TArray<int32> & MeshToImportVertexMap,const TArray<TInterval<int32>> & ImportPartIntervals)
```

AST · строки 235–245

```
237 Объявляет — const int32 NumVertices = MeshToImportVertexMap.Num();
238 Объявляет — TArray<int32> VertexToPart;
239 Вызывает VertexToPart.SetNum(NumVertices)
240 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
242   Записывает в VertexToPart[VertexIndex] значение GetPartIndexFromVertexIndex(VertexIndex, MeshToImportVertexMap, ImportPartIntervals)
244 Возвращает VertexToPart
```

<a id="sym-78018"></a>

## UE::Chaos::ClothGenerator::Private::GetPartToIndices

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 247 · function

```
TArray<TArray<int32>> UE::Chaos::ClothGenerator::Private::GetPartToIndices(const TArray<int32> & PartIndices,const int32 NumParts)
```

AST · строки 247–257

```
249 Объявляет — TArray<TArray<int32>> PartToIndices;
250 Вызывает PartToIndices.SetNum(NumParts)
251 Цикл — for (int32 Index = 0; Index < PartIndices.Num(); ++Index)
253   Объявляет — const int32 PartIndex = PartIndices[Index];
254   Вызывает PartToIndices[PartIndex].Add(Index)
256 Возвращает PartToIndices
```

<a id="sym-78019"></a>

## UE::Chaos::ClothGenerator::Private::GetTriangleToPart

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 259 · function

```
TOptional<TArray<int32>> UE::Chaos::ClothGenerator::Private::GetTriangleToPart(const TArray<uint32> & Indices,const TArray<int32> & VertexToPart)
```

AST · строки 259–285

```
261 Вызывает check(Indices.Num() % 3 == 0)
262 Объявляет — const int32 NumTriangles = Indices.Num() / 3;
263 Объявляет — TOptional<TArray<int32>> None;
264 Объявляет — TArray<int32> TriangleToPart;
265 Вызывает TriangleToPart.SetNum(NumTriangles)
266 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
268   Объявляет — int32 PartIndex = INDEX_NONE;
269   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
271     Объявляет — const int32 VertexIndex = Indices[TriangleIndex * 3 + Corner];
272     Объявляет — const int32 CandidatePartIndex = VertexToPart[VertexIndex];
273     Если (PartIndex == INDEX_NONE)
275       Записывает в PartIndex значение CandidatePartIndex
277     Иначе
277       Если (PartIndex != CandidatePartIndex)
279         Возвращает None
282   Записывает в TriangleToPart[TriangleIndex] значение PartIndex
284 Возвращает TriangleToPart
```

<a id="sym-78020"></a>

## UE::Chaos::ClothGenerator::Private::GetIndicesFromTriangles

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 287 · function

```
TArray<int32> UE::Chaos::ClothGenerator::Private::GetIndicesFromTriangles(const TArray<int32> & Triangles)
```

AST · строки 287–299

```
289 Объявляет — TArray<int32> Indices;
290 Вызывает Indices.SetNum(Triangles.Num() * 3)
291 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < Triangles.Num(); ++TriangleIndex)
293   Объявляет — const int32 Triangle = Triangles[TriangleIndex];
294   Записывает в Indices[TriangleIndex * 3] значение Triangle * 3
295   Записывает в Indices[TriangleIndex * 3 + 1] значение Triangle * 3 + 1
296   Записывает в Indices[TriangleIndex * 3 + 2] значение Triangle * 3 + 2
298 Возвращает Indices
```

<a id="sym-78021"></a>

## UE::Chaos::ClothGenerator::Private::Gather

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 302 · function

```
TArray<T> UE::Chaos::ClothGenerator::Private::Gather(const TArray<T> & Array,const TArray<int32> & Indices)
```

AST · строки 302–311

```
304 Объявляет — TArray<T> Result;
305 Вызывает Result.SetNum(Indices.Num())
306 Цикл — for (int32 Index = 0; Index < Indices.Num(); ++Index)
308   Записывает в Result[Index] значение Array[Indices[Index]]
310 Возвращает Result
```

<a id="sym-78022"></a>

## UE::Chaos::ClothGenerator::Private::Map

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 314 · function

```
TArray<T2> UE::Chaos::ClothGenerator::Private::Map(const TArray<T1> & Array,const TArray<T2> & Mapper)
```

AST · строки 314–323

```
316 Объявляет — TArray<int32> Result;
317 Вызывает Result.SetNum(Array.Num())
318 Цикл — for (int32 Index = 0; Index < Array.Num(); ++Index)
320   Записывает в Result[Index] значение Mapper[Array[Index]]
322 Возвращает Result
```

<a id="sym-78023"></a>

## UE::Chaos::ClothGenerator::Private::InverseMap

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 325 · function

```
TArray<int32> UE::Chaos::ClothGenerator::Private::InverseMap(const TArray<int32> & Map,const int32 Num)
```

AST · строки 325–334

```
327 Объявляет — TArray<int32> InversedMap;
328 Вызывает InversedMap.SetNum(Num)
329 Цикл — for (int32 Index = 0; Index < Map.Num(); ++Index)
331   Записывает в InversedMap[Map[Index]] значение Index
333 Возвращает InversedMap
```

<a id="sym-78024"></a>

## UE::Chaos::ClothGenerator::Private::GetSectionToTriangleIndices

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 336 · function

```
TArray<TArray<int32>> UE::Chaos::ClothGenerator::Private::GetSectionToTriangleIndices(const FSkeletalMeshLODRenderData & LODData,const TArray<int32> & TriangleIndices)
```

AST · строки 336–358

```
338 Объявляет — const TArray<FSkelMeshRenderSection>& Sections = LODData.RenderSections;
339 Объявляет — const int32 NumSections = Sections.Num();
340 Объявляет — TArray<TArray<int32>> SectionToTriangleIndices;
341 Вызывает SectionToTriangleIndices.SetNumZeroed(NumSections)
342 Перебор — for (int32 TriangleIndex : TriangleIndices)
344   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
346     Объявляет — const FSkelMeshRenderSection& Section = Sections[SectionIndex];
347     Объявляет — const int32 Start = Section.BaseIndex;
348     Объявляет — const int32 End = Start + Section.NumTriangles - 1;
349     Если (Start <= TriangleIndex && TriangleIndex <= End)
351       Вызывает SectionToTriangleIndices[SectionIndex].Add(TriangleIndex)
352       Выходит из ближайшего цикла или switch — break;
357 Возвращает SectionToTriangleIndices
```

<a id="sym-78025"></a>

## UE::Chaos::ClothGenerator::Private::ConvertArray

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 361 · function

```
TArray<DstT> UE::Chaos::ClothGenerator::Private::ConvertArray(const TArray<SrcT> & SrcArray)
```

AST · строки 361–370

```
363 Объявляет — TArray<DstT> DstArray;
364 Вызывает DstArray.SetNumUninitialized(SrcArray.Num())
365 Цикл — for (int32 Index = 0; Index < SrcArray.Num(); ++Index)
367   Записывает в DstArray[Index] значение SrcArray[Index]
369 Возвращает DstArray
```

<a id="sym-78026"></a>

## UE::Chaos::ClothGenerator::Private::OffsetElements

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 372 · function

```
TArray<uint32> UE::Chaos::ClothGenerator::Private::OffsetElements(const TArray<uint32> & Array,int32 Offset)
```

AST · строки 372–382

```
374 Объявляет — TArray<uint32> OffsetArray;
375 Вызывает OffsetArray.SetNumUninitialized(Array.Num())
376 Цикл — for (int32 Index = 0; Index < Array.Num(); ++Index)
378   Вызывает check((int32)Array[Index] + Offset >= 0)
379   Записывает в OffsetArray[Index] значение Array[Index] + Offset
381 Возвращает OffsetArray
```

<a id="sym-78027"></a>

## UE::Chaos::ClothGenerator::Private::AddTrackWritersFromSkeletalMesh

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 384 · function

```
int32 UE::Chaos::ClothGenerator::Private::AddTrackWritersFromSkeletalMesh(UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter & Writer,const USkeletalMesh & SkeletalMesh)
```

AST · строки 384–481

```
386 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh.GetResourceForRendering();
387 Объявляет — constexpr int32 LODIndex = 0;
388 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(LODIndex))
390   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "SkeletalMesh has no render data. Failed to create track writers.")
391   Возвращает 0
393 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
395 Объявляет — const FMeshDescription* MeshDescription = SkeletalMesh.GetMeshDescription(LODIndex);
396 Если (!MeshDescription || MeshDescription->IsEmpty())
398   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "SkeletalMesh has no mesh description. Failed to create track writers.")
399   Возвращает 0
401 Объявляет — FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
402 Если (!MeshAttributes.HasSourceGeometryParts())
404   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "SkeletalMesh has no source geometry parts. Failed to create track writers.")
405   Возвращает 0
407 Объявляет — const int32 NumParts = MeshAttributes.GetNumSourceGeometryParts();
408 Если (NumParts <= 0)
410   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "SkeletalMesh has no source geometry parts. Failed to create track writers.")
411   Возвращает 0
414 Объявляет — const FSkeletalMeshModel* const ImportModel = SkeletalMesh.GetImportedModel();
415 Если (!ImportModel || !ImportModel->LODModels.IsValidIndex(LODIndex))
417   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "SkeletalMesh has no import model. Failed to create track writers.")
418   Возвращает 0
420 Объявляет — const TArray<int32>& MeshToImportVertexMap = ImportModel->LODModels[LODIndex].MeshToImportVertexMap;
421 Объявляет — const int32 NumVertices = GetNumVertices(LODData);
422 Объявляет — TArray<uint32> Indices;
423 Вызывает LODData.MultiSizeIndexContainer.GetIndexBuffer(Indices)
424 Вызывает check(Indices.Num() % 3 == 0)
426 Объявляет — const TArray<FVector2f> UVs = GetUV0s(LODData);
427 Вызывает check(UVs.Num() == NumVertices)
428 Объявляет — const TArray<FColor> Colors = GetColors(LODData, NumVertices);
429 Вызывает check(Colors.Num() == NumVertices)
431 Объявляет — const FSkeletalMeshAttributes::FSourceGeometryPartNameConstRef PartNames = MeshAttributes.GetSourceGeometryPartNames();
432 Объявляет — const TArray<TInterval<int32>> ImportPartIntervals = GetImportPartIntervals(MeshAttributes);
434 Объявляет — const TArray<int32> VertexToPart = GetVertexToPart(MeshToImportVertexMap, ImportPartIntervals);
435 Объявляет — const TArray<TArray<int32>> PartToVertices = GetPartToIndices(VertexToPart, NumParts);
436 Объявляет — const TOptional<TArray<int32>> OptionalTriangleToPart = GetTriangleToPart(Indices, VertexToPart);
437 Если (!OptionalTriangleToPart.IsSet())
439   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Assuming all vertices in the same triangle are in the same part but some triangles are not. Failed to create track writers.")
440   Возвращает 0
442 Объявляет — const TArray<int32>& TriangleToPart = OptionalTriangleToPart.GetValue();
443 Объявляет — const TArray<TArray<int32>> PartToTriangles = GetPartToIndices(TriangleToPart, NumParts);
444 Цикл — for (int32 PartIndex = 0; PartIndex < NumParts; ++PartIndex)
446   Объявляет — const FName TrackName = PartNames.Get(PartIndex);
447   Операция — using FTrackWriter = UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter;
448   Объявляет — FTrackWriter& TrackWriter = Writer.AddTrackWriter(TrackName);
449   Объявляет — const TArray<int32>& VertexIndices = PartToVertices[PartIndex];
450   Объявляет — const TArray<int32> InverseVertexMap = InverseMap(VertexIndices, NumVertices);
451   Объявляет — const TArray<int32>& TriangleIndices = PartToTriangles[PartIndex];
452   Объявляет — const int32 StartImportedVertex = ImportPartIntervals[PartIndex].Min;
453   Записывает в TrackWriter.UVs значение Gather(UVs, VertexIndices)
454   Записывает в TrackWriter.Colors значение Gather(Colors, VertexIndices)
455   Записывает в TrackWriter.ImportedVertexNumbers значение OffsetElements(ConvertArray<int32, uint32>(Gather(MeshToImportVertexMap, VertexIndices)), -StartImportedVertex)
456   Записывает в TrackWriter.SourceVertexIndices значение VertexIndices
458   Объявляет — const TArray<TArray<int32>> SectionToTriangleIndices = GetSectionToTriangleIndices(LODData, TriangleIndices);
459   Объявляет — TArray<uint32> PartIndices;
460   Вызывает PartIndices.Reserve(TriangleIndices.Num() * 3)
461   Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionToTriangleIndices.Num(); ++SectionIndex)
463     Объявляет — const TArray<int32>& SectionTriangleIndices = SectionToTriangleIndices[SectionIndex];
464     Если (SectionTriangleIndices.IsEmpty())
466       Переходит к следующей итерации — continue;
468     Объявляет — TArray<uint32> SectionIndices = ConvertArray<int32, uint32>(Map(Gather(Indices, GetIndicesFromTriangles(SectionTriangleIndices)), InverseVertexMap));
469     Вызывает check(SectionIndices.Num() % 3 == 0)
470     Объявляет — FGeometryCacheMeshBatchInfo BatchInfo;
471     Записывает в BatchInfo.StartIndex значение PartIndices.Num()
472     Записывает в BatchInfo.NumTriangles значение SectionIndices.Num() / 3
473     Записывает в BatchInfo.MaterialIndex значение LODData.RenderSections[SectionIndex].MaterialIndex
474     Вызывает TrackWriter.BatchesInfo.Add(BatchInfo)
475     Вызывает PartIndices.Append(MoveTemp(SectionIndices))
477   Записывает в TrackWriter.Indices значение PartIndices
479 Вызывает Writer.AddMaterials(GetMaterialInterfaces(SkeletalMesh))
480 Возвращает NumParts
```

<a id="sym-78028"></a>

## UE::Chaos::ClothGenerator::Private::Gather

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 483 · function

```
TArray<TArray<FVector3f>> UE::Chaos::ClothGenerator::Private::Gather(const TArrayView<TArray<FVector3f>> & Positions,const TArray<int32> & Indices)
```

AST · строки 483–498

```
485 Если (Indices.IsEmpty())
487   Возвращает TArray<TArray<FVector3f>>()
489 Объявляет — const int32 NumFrames = Positions.Num();
490 Объявляет — TArray<TArray<FVector3f>> Result;
491 Вызывает Result.SetNum(NumFrames)
492 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
494   Объявляет — const TArray<FVector3f>& FramePositions = Positions[Frame];
495   Записывает в Result[Frame] значение Gather(FramePositions, Indices)
497 Возвращает Result
```

<a id="sym-78029"></a>

## UE::Chaos::ClothGenerator::Private::SaveGeometryCache

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 500 · function

```
void UE::Chaos::ClothGenerator::Private::SaveGeometryCache(UGeometryCache & GeometryCache,const USkeletalMesh & SkeletalMesh,TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

AST · строки 500–528

```
502 Объявляет — constexpr int32 LODIndex = 0;
503 Объявляет — const int32 NumVertices = GetNumVertices(SkeletalMesh);
504 Записывает в PositionsToMoveFrom значение ShrinkToValidFrames(PositionsToMoveFrom, NumVertices)
505 Если (PositionsToMoveFrom.IsEmpty())
507   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "There is no valid data in PositionsToMoveFrom. No geometry cache is saved.")
508   Завершает вызов без значения
511 Объявляет — using UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter;
512 Объявляет — using UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset;
513 Операция — using FTrackWriter = FGeometryCacheConstantTopologyWriter::FTrackWriter;
514 Объявляет — FGeometryCacheConstantTopologyWriter Writer(GeometryCache);
516 Объявляет — const int32 NumTracks = AddTrackWritersFromSkeletalMesh(Writer, SkeletalMesh);
517 Если (NumTracks == 0)
519   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Failed to add track writers. No geometry cache is saved.")
520   Завершает вызов без значения
522 Цикл — for (int32 Index = 0; Index < NumTracks; ++Index)
524   Объявляет — FTrackWriter& TrackWriter = Writer.GetTrackWriter(Index);
525   Вызывает check(TrackWriter.SourceVertexIndices.IsSet())
526   Вызывает TrackWriter.WriteAndClose(Gather(PositionsToMoveFrom, TrackWriter.SourceVertexIndices.GetValue()))
```

<a id="sym-78030"></a>

## UE::Chaos::ClothGenerator::Private::FTimeScope::FTimeScope

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 533 · function

```
UE::Chaos::ClothGenerator::Private::FTimeScope::FTimeScope(FString InName)
```

AST · строки 533–537

```
534 Инициализирует — : Name(MoveTemp(InName)) , StartTime(FDateTime::UtcNow())
536 Пустое тело функции.
```

<a id="sym-78031"></a>

## UE::Chaos::ClothGenerator::Private::FTimeScope::~FTimeScope

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 538 · function

```
UE::Chaos::ClothGenerator::Private::FTimeScope::~FTimeScope()
```

AST · строки 538–542

```
540 Объявляет — const FTimespan Duration = FDateTime::UtcNow() - StartTime;
541 Вызывает UE_LOGF(LogChaosClothGenerator, Log, "%ls took %f secs", *Name, Duration.GetTotalSeconds())
```

<a id="sym-78032"></a>

## UE::Chaos::ClothGenerator::Private::SavePackage

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 548 · function

```
void UE::Chaos::ClothGenerator::Private::SavePackage(UObject & Object)
```

AST · строки 548–554

```
550 Объявляет — TArray<UPackage*> PackagesToSave = { Object.GetOutermost() };
551 Объявляет — constexpr bool bCheckDirty = false;
552 Объявляет — constexpr bool bPromptToSave = false;
553 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
```

<a id="sym-78033"></a>

## UE::Chaos::ClothGenerator::Private::AreAssetsConsistent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 556 · function

```
bool UE::Chaos::ClothGenerator::Private::AreAssetsConsistent(const USkinnedAsset & SkeletalMeshAsset,const UChaosClothAsset & ClothAsset)
```

AST · строки 556–613

```
558 Если (!SkeletalMeshAsset.IsA<USkeletalMesh>())
560   Вызывает UE_LOGF(LogChaosClothGenerator, Warning, "SkeletalMeshAsset is not a SkeletalMesh.")
561   Возвращает false
563 Объявляет — constexpr int32 LODIndex = 0;
564 Объявляет — const TOptional<TArray<int32>> None;
565 Объявляет — const FSkeletalMeshModel* const MLDModel = SkeletalMeshAsset.GetImportedModel();
566 Если (!MLDModel || !MLDModel->LODModels.IsValidIndex(LODIndex))
568   Возвращает false
570 Объявляет — const FSkeletalMeshLODModel& MLDLOD = MLDModel->LODModels[LODIndex];
571 Объявляет — const TArray<int32>& Map = MLDLOD.MeshToImportVertexMap;
572 Если (Map.IsEmpty())
574   Вызывает UE_LOGF(LogChaosClothGenerator, Warning, "MeshToImportVertexMap is empty. MLDeformer Asset should be an imported SkeletalMesh (e.g. from fbx).")
575   Возвращает false
577 Объявляет — const FSkeletalMeshModel* const ClothModel = ClothAsset.GetImportedModel();
578 Если (!ClothModel || !ClothModel->LODModels.IsValidIndex(LODIndex))
580   Вызывает UE_LOGF(LogChaosClothGenerator, Warning, "ClothAsset has no imported model.")
581   Возвращает false
583 Объявляет — const FSkeletalMeshLODModel& ClothLOD = ClothModel->LODModels[LODIndex];
585 Если (MLDLOD.NumVertices != ClothLOD.NumVertices || MLDLOD.Sections.Num() != ClothLOD.Sections.Num())
587   Вызывает UE_LOGF(LogChaosClothGenerator, Warning, "SkeletalMeshAsset and ClothAsset have different number of vertices or sections. Check if the assets have the same mesh.")
588   Возвращает false
591 Цикл — for (int32 SectionIndex = 0; SectionIndex < MLDLOD.Sections.Num(); ++SectionIndex)
593   Объявляет — const FSkelMeshSection& MLDSection = MLDLOD.Sections[SectionIndex];
594   Объявляет — const FSkelMeshSection& ClothSection = ClothLOD.Sections[SectionIndex];
595   Если (MLDSection.NumVertices != ClothSection.NumVertices)
597     Вызывает UE_LOGF(LogChaosClothGenerator, Warning, "SkeletalMeshAsset and ClothAsset have different number of vertices in section %d. Check if the assets have the same mesh.", SectionIndex)
598     Возвращает false
600   Цикл — for (int32 VertexIndex = 0; VertexIndex < MLDSection.NumVertices; ++VertexIndex)
602     Объявляет — const FVector3f& MLDPosition = MLDSection.SoftVertices[VertexIndex].Position;
603     Объявляет — const FVector3f& ClothPosition = ClothSection.SoftVertices[VertexIndex].Position;
604     Если (!MLDPosition.Equals(ClothPosition, UE_KINDA_SMALL_NUMBER))
606       Вызывает UE_LOGF(LogChaosClothGenerator, Warning, "SkeletalMeshAsset and ClothAsset have different vertex positions. Check if the assets have the same vertex order.")
607       Возвращает false
612 Возвращает true
```

<a id="sym-78034"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::Tick

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 616 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::Tick(float DeltaTime)
```

AST · строки 616–626

```
618 Если (PendingAction == EClothGeneratorActions::StartGenerate)
620   Вызывает StartGenerate()
622 Иначе
622   Если (PendingAction == EClothGeneratorActions::TickGenerate)
624     Вызывает TickGenerate()
```

<a id="sym-78035"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetStatId

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 628 · function

```
TStatId UE::Chaos::ClothGenerator::FChaosClothGenerator::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FChaosClothGenerator, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FChaosClothGenerator, STATGROUP_Tickables)
```

<a id="sym-78036"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::TTaskRunner::TTaskRunner

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 637 · function

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::TTaskRunner::TTaskRunner(TUniquePtr<TaskType> InTask)
```

AST · строки 637–640

```
638 Инициализирует — : Task(MoveTemp(InTask))
639 Пустое тело функции.
```

<a id="sym-78037"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::TTaskRunner::DoWork

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 642 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::TTaskRunner::DoWork()
```

AST · строки 642–648

```
644 Если (Task)
646   Вызывает Task->DoWork()
```

<a id="sym-78038"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::TTaskRunner::GetStatId

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 650 · function

```
TStatId UE::Chaos::ClothGenerator::FChaosClothGenerator::TTaskRunner::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TTaskRunner, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TTaskRunner, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-78039"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FSimResource::IsCancelled

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 670 · function

```
bool UE::Chaos::ClothGenerator::FChaosClothGenerator::FSimResource::IsCancelled() const
```

AST · строки 670–670

```
670 Возвращает !bCancelled || bCancelled->load()
```

<a id="sym-78040"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FSimResource::FinishFrame

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 671 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FSimResource::FinishFrame()
```

AST · строки 671–677

```
673 Если (NumSimulatedFrames)
675   Операция — ++(*NumSimulatedFrames)
```

<a id="sym-78041"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::AllocateSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 698 · prototype

```
bool UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::AllocateSimResources_GameThread(UChaosClothAsset & Asset,int32 Num)
```

[Разбор связанной реализации](symbols-0079.md#sym-78052)

<a id="sym-78042"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FreeSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 699 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FreeSimResources_GameThread()
```

[Разбор связанной реализации](symbols-0079.md#sym-78053)

<a id="sym-78043"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FlushRendering

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 700 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FlushRendering()
```

[Разбор связанной реализации](symbols-0079.md#sym-78054)

<a id="sym-78044"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::Cancel

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 701 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::Cancel()
```

[Разбор связанной реализации](symbols-0079.md#sym-78055)

<a id="sym-78045"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::FLaunchSimsTask

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 707 · function

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::FLaunchSimsTask(FTaskResource & InTaskResource,TStrongObjectPtr<UClothGeneratorProperties> InProperties)
```

AST · строки 707–711

```
708 Инициализирует — : TaskResource(InTaskResource) , SimResources(InTaskResource.SimResources) , Properties(InProperties)
711 Пустое тело функции.
```

<a id="sym-78046"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::DoWork

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 713 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::DoWork()
```

[Разбор связанной реализации](symbols-0079.md#sym-78056)

<a id="sym-78047"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::Simulate

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 724 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::Simulate(FSimResource & SimResource,int32 AnimFrame,int32 CacheFrame) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78058)

<a id="sym-78048"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::PrepareAnimationSequence

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 725 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::PrepareAnimationSequence()
```

[Разбор связанной реализации](symbols-0079.md#sym-78059)

<a id="sym-78049"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::RestoreAnimationSequence

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 726 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::RestoreAnimationSequence()
```

[Разбор связанной реализации](symbols-0079.md#sym-78060)

<a id="sym-78050"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetBoneTransforms

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 727 · prototype

```
TArray<FTransform> UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetBoneTransforms(UChaosClothComponent & InClothComponent,int32 Frame) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78061)

<a id="sym-78051"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetRenderPositions

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 728 · prototype

```
TArray<FVector3f> UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetRenderPositions(FSimResource & SimResource) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78062)

<a id="sym-78052"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::AllocateSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 736 · function

```
bool UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::AllocateSimResources_GameThread(UChaosClothAsset & Asset,int32 Num)
```

Границы Ctags · строки 736–775

```
738 Записывает в World значение UWorld::CreateWorld(EWorldType::None, false)
739 Вызывает SimResources.SetNum(Num)
740 Цикл — for(int32 Index = 0; Index < Num; ++Index)
742   Объявляет — UClothGeneratorComponent* const CopyComponent = NewObject<UClothGeneratorComponent>();
743   Вызывает CopyComponent->SetAsset(&Asset)
744   Вызывает CopyComponent->RegisterComponentWithWorld(World)
746   Объявляет — USkinnedMeshComponent* const PoseComponent = CopyComponent->LeaderPoseComponent.Get() ? CopyComponent->LeaderPoseComponent.Get() : CopyComponent;
747   Объявляет — constexpr int32 LODIndex = 0;
748   Вызывает PoseComponent->SetForcedLOD(LODIndex + 1)
749   Вызывает PoseComponent->UpdateLODStatus()
750   Вызывает PoseComponent->RefreshBoneTransforms(nullptr)
751   Записывает в CopyComponent->bRenderStatic значение false
752   Объявляет — constexpr bool bRecreateRenderStateImmediately = true;
753   Вызывает CopyComponent->SetCPUSkinningEnabled(true, bRecreateRenderStateImmediately)
754   Вызывает CopyComponent->ResumeSimulation()
756   Объявляет — FSimResource& SimResource = SimResources[Index];
757   Записывает в SimResource.ClothComponent значение TStrongObjectPtr<UClothGeneratorComponent>(CopyComponent)
758   Записывает в SimResource.Proxy значение CopyComponent->GetProxy().Pin()
759   Вызывает check(SimResource.Proxy != nullptr)
760   Записывает в SimResource.Pipe значение MakeUnique<UE::Tasks::FPipe>(*FString::Printf(TEXT("SimPipe:%d"), Index))
761   Записывает в SimResource.SkinEvent значение FPlatformProcess::GetSynchEventFromPool()
762   Вызывает SimResource.bNeedsSkin.store(false)
764   Записывает в SimResource.SimulatedPositions значение TArrayView<TArray<FVector3f>>(SimulatedPositions)
765   Записывает в SimResource.NumSimulatedFrames значение &NumSimulatedFrames
766   Записывает в SimResource.bCancelled значение &bCancelled
768   Если (SimResource.Proxy == nullptr || SimResource.Pipe == nullptr)
770     Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Failed to allocate simulation resources")
771     Возвращает false
774 Возвращает true
```

<a id="sym-78053"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FreeSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 777 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FreeSimResources_GameThread()
```

Границы Ctags · строки 777–792

```
779 Если (Executer.IsValid())
781   Вызывает Executer->EnsureCompletion()
783 Перебор — for (FSimResource& SimResource : SimResources)
785   Вызывает FPlatformProcess::ReturnSynchEventToPool(SimResource.SkinEvent)
786   Вызывает SimResource.Pipe.Reset()
787   Вызывает SimResource.ClothComponent->UnregisterComponent()
788   Вызывает SimResource.ClothComponent->DestroyComponent()
790 Вызывает SimResources.Empty()
791 Вызывает World->DestroyWorld(false)
```

<a id="sym-78054"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FlushRendering

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 794 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::FlushRendering()
```

Границы Ctags · строки 794–819

```
797 Объявляет — TArray<bool> NeedsSkin;
798 Вызывает NeedsSkin.SetNum(SimResources.Num())
799 Объявляет — bool bAnyNeedsSkin = false;
800 Цикл — for (int32 Index = 0; Index < SimResources.Num(); ++Index)
802   Объявляет — const bool bNeedsSkin = SimResources[Index].bNeedsSkin.load();
803   Обновляет bAnyNeedsSkin операцией |= с bNeedsSkin
804   Записывает в NeedsSkin[Index] значение bNeedsSkin
807 Если (bAnyNeedsSkin)
809   Вызывает FlushRenderingCommands()
810   Цикл — for (int32 Index = 0; Index < SimResources.Num(); ++Index)
812     Если (NeedsSkin[Index])
814       Вызывает SimResources[Index].bNeedsSkin.store(false)
815       Вызывает SimResources[Index].SkinEvent->Trigger()
```

<a id="sym-78055"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::Cancel

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 821 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FTaskResource::Cancel()
```

Передаёт управление bCancelled.store с аргументами true. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 821–824

```
823 Вызывает bCancelled.store(true)
```

<a id="sym-78056"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::DoWork

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 826 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::DoWork()
```

Границы Ctags · строки 826–859

```
828 Объявляет — const int32 NumFrames = TaskResource.FramesToSimulate.Num();
829 Вызывает PrepareAnimationSequence()
831 Объявляет — const int32 NumThreads = Properties->bDebug ? 1 : Properties->NumThreads;
833 Цикл — for (int32 Frame = 0; Frame < NumFrames; Frame++)
835   Если (!TaskResource.bCancelled.load())
837     Объявляет — const int32 ThreadIdx = Frame % NumThreads;
838     Объявляет — const int32 AnimFrame = TaskResource.FramesToSimulate[Frame];
840     Объявляет — FSimResource& SimResource = SimResources[ThreadIdx];
841     Вызывает SimResource.Pipe->Launch(*FString::Printf(TEXT("SimFrame:%d"), AnimFrame), [this, &SimResource, AnimFrame, Frame]() { FMemMark Mark(FMemStack::Get()); Simulate(SimResource, AnimFrame, Frame); })
847   Иначе
849     Выходит из ближайшего цикла или switch — break;
853 Перебор — for (FSimResource& SimResource : SimResources)
855   Вызывает SimResource.Pipe->WaitUntilEmpty()
858 Вызывает RestoreAnimationSequence()
```

<a id="sym-78057"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::DoWork::__anon17fa29670102

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 842 · function

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::DoWork::__anon17fa29670102()
```

Лямбда AST · строки 842–845

```
841 Захват лямбды — [this, &SimResource, AnimFrame, Frame]
843 Объявляет — FMemMark Mark(FMemStack::Get());
844 Вызывает Simulate(SimResource, AnimFrame, Frame)
```

<a id="sym-78058"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::Simulate

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 861 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::Simulate(FSimResource & SimResource,int32 AnimFrame,int32 CacheFrame) const
```

Границы Ctags · строки 861–909

```
863 Объявляет — UClothGeneratorComponent& TaskComponent = *SimResource.ClothComponent;
864 Объявляет — FProxy& DataGenerationProxy = *SimResource.Proxy;
866 Объявляет — const float TimeStep = Properties->TimeStep;
867 Объявляет — const int32 NumSteps = Properties->NumSteps;
868 Объявляет — const ESaveType SaveType = Properties->bDebug ? ESaveType::EveryStep : ESaveType::LastStep;
870 Объявляет — const TArray<FTransform> Transforms = GetBoneTransforms(TaskComponent, AnimFrame);
871 Вызывает TaskComponent.Pose(Transforms)
872 Вызывает TaskComponent.ForceNextUpdateTeleportAndReset()
873 Вызывает DataGenerationProxy.PreProcess_Internal(TimeStep)
874 Вызывает DataGenerationProxy.InitializeConfigs()
875 Объявляет — bool bCancelled = false;
876 Цикл — for (int32 Step = 0; Step < NumSteps; ++Step)
878   Если (SimResource.IsCancelled())
880     Записывает в bCancelled значение true
881     Выходит из ближайшего цикла или switch — break;
883   Иначе
885     Вызывает DataGenerationProxy.Tick()
888     Если (Step == 0 && NumSteps > 1)
890       Вызывает TaskComponent.ResetTeleportMode()
891       Вызывает DataGenerationProxy.PreProcess_Internal(TimeStep)
894     Если (SaveType == ESaveType::EveryStep)
896       Вызывает DataGenerationProxy.WriteSimulationData()
897       Записывает в SimResource.SimulatedPositions[Step] значение GetRenderPositions(SimResource)
902 Если (SaveType == ESaveType::LastStep && !bCancelled)
904   Вызывает DataGenerationProxy.WriteSimulationData()
905   Записывает в SimResource.SimulatedPositions[CacheFrame] значение GetRenderPositions(SimResource)
908 Вызывает SimResource.FinishFrame()
```

<a id="sym-78059"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::PrepareAnimationSequence

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 911 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::PrepareAnimationSequence()
```

Границы Ctags · строки 911–919

```
913 Объявляет — TObjectPtr<UAnimSequence> AnimationSequence = Properties->AnimationSequence;
914 Если (AnimationSequence)
916   Записывает в InterpolationTypeBackup значение AnimationSequence->Interpolation
917   Записывает в AnimationSequence->Interpolation значение EAnimInterpolationType::Step
```

<a id="sym-78060"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::RestoreAnimationSequence

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 921 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::RestoreAnimationSequence()
```

Границы Ctags · строки 921–928

```
923 Объявляет — TObjectPtr<UAnimSequence> AnimationSequence = Properties->AnimationSequence;
924 Если (AnimationSequence)
926   Записывает в AnimationSequence->Interpolation значение InterpolationTypeBackup
```

<a id="sym-78061"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetBoneTransforms

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 930 · function

```
TArray<FTransform> UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetBoneTransforms(UChaosClothComponent & InClothComponent,int32 Frame) const
```

Границы Ctags · строки 930–982

```
932 Объявляет — const UAnimSequence* AnimationSequence = Properties->AnimationSequence;
933 Объявляет — const double Time = FMath::Clamp(AnimationSequence->GetSamplingFrameRate().AsSeconds(Frame), 0., (double)AnimationSequence->GetPlayLength());
934 Объявляет — FAnimExtractContext ExtractionContext(Time);
936 Объявляет — UChaosClothAsset* const ClothAsset = Cast<UChaosClothAsset>(InClothComponent.GetAsset());
937 Объявляет — const FReferenceSkeleton* const ReferenceSkeleton = ClothAsset ? &ClothAsset->GetRefSkeleton() : nullptr;
938 Объявляет — USkeleton* const Skeleton = ClothAsset ? ClothAsset->GetSkeleton() : nullptr;
939 Объявляет — const int32 NumBones = ReferenceSkeleton ? ReferenceSkeleton->GetNum() : 0;
941 Если (!ReferenceSkeleton || !Skeleton || NumBones == 0)
943   Возвращает TArray<FTransform>()
946 Объявляет — TArray<uint16> BoneIndices;
947 Вызывает BoneIndices.SetNumUninitialized(NumBones)
948 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
950   Записывает в BoneIndices[Index] значение (uint16)Index
953 Объявляет — FBoneContainer BoneContainer;
954 Вызывает BoneContainer.SetUseRAWData(true)
955 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(), *Skeleton)
957 Объявляет — FCompactPose OutPose;
958 Вызывает OutPose.SetBoneContainer(&BoneContainer)
959 Объявляет — FBlendedCurve OutCurve;
960 Вызывает OutCurve.InitFrom(BoneContainer)
961 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
963 Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
964 Вызывает AnimationSequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
966 Объявляет — const FTransform RootTransform = AnimationSequence->ExtractRootTrackTransform(FAnimExtractContext(Time), nullptr);
968 Объявляет — TArray<FTransform> BoneTransforms;
969 Вызывает BoneTransforms.SetNumZeroed(NumBones)
970 Объявляет — const FSkeletonToMeshLinkup& LinkupTable = Skeleton->FindOrAddMeshLinkupData(ClothAsset);
971 Объявляет — const TArray<int32>& BoneMap = LinkupTable.SkeletonToMeshTable;
972 Вызывает check(BoneMap.Num() == NumBones)
973 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
975   Объявляет — const FCompactPoseBoneIndex CompactIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(Index));
976   Вызывает check(BoneTransforms.IsValidIndex(BoneMap[Index]))
977   Записывает в BoneTransforms[BoneMap[Index]] значение AnimationPoseData.GetPose()[CompactIndex]
979 Объявляет — TArray<FTransform> ComponentSpaceTransforms;
980 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(*ReferenceSkeleton, BoneTransforms, ComponentSpaceTransforms)
981 Возвращает ComponentSpaceTransforms
```

<a id="sym-78062"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetRenderPositions

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 984 · function

```
TArray<FVector3f> UE::Chaos::ClothGenerator::FChaosClothGenerator::FLaunchSimsTask::GetRenderPositions(FSimResource & SimResource) const
```

Границы Ctags · строки 984–1001

```
986 Вызывает check(SimResource.ClothComponent)
987 Объявляет — TArray<FVector3f> Positions;
988 Объявляет — TArray<FFinalSkinVertex> OutVertices;
990 Вызывает SimResource.ClothComponent->RecreateRenderState_Concurrent()
991 Вызывает SimResource.bNeedsSkin.store(true)
992 Вызывает SimResource.SkinEvent->Wait()
994 Вызывает SimResource.ClothComponent->GetCPUSkinnedCachedFinalVertices(OutVertices)
995 Вызывает Positions.SetNum(OutVertices.Num())
996 Цикл — for (int32 Index = 0; Index < OutVertices.Num(); ++Index)
998   Записывает в Positions[Index] значение OutVertices[Index].Position
1000 Возвращает Positions
```

<a id="sym-78063"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FChaosClothGenerator

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1003 · function

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::FChaosClothGenerator()
```

AST · строки 1003–1006

```
1005 Записывает в Properties значение TStrongObjectPtr<UClothGeneratorProperties>(NewObject<UClothGeneratorProperties>())
```

<a id="sym-78064"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::~FChaosClothGenerator

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1008 · function

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::~FChaosClothGenerator()
```

AST · строки 1008–1014

```
1010 Если (TaskResource != nullptr)
1012   Вызывает TaskResource->FreeSimResources_GameThread()
```

<a id="sym-78065"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::StartGenerate

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1016 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::StartGenerate()
```

AST · строки 1016–1096

```
1018 Вызывает check(PendingAction == EClothGeneratorActions::StartGenerate)
1019 Если (Properties->ClothAsset == nullptr)
1021   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "ClothAsset is null.")
1022   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1023   Завершает вызов без значения
1025 Если (Properties->SkeletalMeshAsset == nullptr)
1027   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "SkeletalMeshAsset is null.")
1028   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1029   Завершает вызов без значения
1031 Если (Properties->AnimationSequence == nullptr)
1033   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "AnimationSequence is null.")
1034   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1035   Завершает вызов без значения
1037 Объявляет — UGeometryCache* const Cache = GetCache();
1038 Если (Cache == nullptr)
1040   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Cannot find or create geometry cache.")
1041   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1042   Завершает вызов без значения
1044 Если (TaskResource != nullptr)
1046   Вызывает UE_LOGF(LogChaosClothGenerator, Error, "Previous generation is still running.")
1047   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1048   Завершает вызов без значения
1051 Объявляет — using UE::Chaos::ClothGenerator::Private::AreAssetsConsistent;
1052 Если (!AreAssetsConsistent(*Properties->SkeletalMeshAsset, *Properties->ClothAsset))
1054   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1055   Завершает вызов без значения
1057 Записывает в TaskResource значение MakeUnique<FTaskResource>()
1059 Объявляет — using Private::ParseFrames;
1060 Объявляет — using Private::Range;
1061 Записывает в TaskResource->FramesToSimulate значение Properties->bDebug ? TArray<int32>{ (int32)Properties->DebugFrame } : (Properties->FramesToSimulate.Len() > 0 ? ParseFrames(Properties->FramesToSimulate) : Range(Properties->AnimationSequence->GetNumberOfSampledKeys()))
1066 Объявляет — const int32 NumFrames = TaskResource->FramesToSimulate.Num();
1067 Если (NumFrames == 0)
1069   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1070   Завершает вызов без значения
1072 Вызывает TaskResource->SimulatedPositions.SetNum(Properties->bDebug ? Properties->NumSteps : NumFrames)
1074 Если (!TaskResource->AllocateSimResources_GameThread(*Properties->ClothAsset, Properties->NumThreads))
1076   Записывает в PendingAction значение EClothGeneratorActions::NoAction
1077   Завершает вызов без значения
1079 Записывает в TaskResource->Cache значение Cache
1081 Объявляет — TUniquePtr<FLaunchSimsTask> Task = MakeUnique<FLaunchSimsTask>(*TaskResource, Properties);
1082 Записывает в TaskResource->Executer значение MakeUnique<FExecuterType>(MoveTemp(Task))
1083 Вызывает TaskResource->Executer->StartBackgroundTask()
1085 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1086 Записывает в NotificationConfig.TitleText значение LOCTEXT("SimulateCloth", "Simulating Cloth")
1087 Записывает в NotificationConfig.ProgressText значение FText::FromString(TEXT("0%"))
1088 Записывает в NotificationConfig.bCanCancel значение true
1089 Записывает в NotificationConfig.bKeepOpenOnSuccess значение true
1090 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1091 Записывает в TaskResource->Notification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
1092 Записывает в TaskResource->StartTime значение FDateTime::UtcNow()
1093 Записывает в TaskResource->LastUpdateTime значение TaskResource->StartTime
1095 Записывает в PendingAction значение EClothGeneratorActions::TickGenerate
```

<a id="sym-78066"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::TickGenerate

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1098 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::TickGenerate()
```

AST · строки 1098–1135

```
1100 Вызывает check(PendingAction == EClothGeneratorActions::TickGenerate && TaskResource != nullptr)
1102 Объявляет — bool bFinished = false;
1103 Объявляет — const bool bCancelled = TaskResource->Notification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel;
1104 Если (TaskResource->Executer->IsDone())
1106   Записывает в bFinished значение true
1108 Иначе
1108   Если (bCancelled)
1110     Вызывает TaskResource->Cancel()
1111     Записывает в bFinished значение true
1114 Если (!bFinished)
1116   Вызывает TaskResource->FlushRendering()
1117   Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
1118   Объявляет — const double SinceLastUpdate = (CurrentTime - TaskResource->LastUpdateTime).GetTotalSeconds();
1119   Если (SinceLastUpdate < 0.2)
1121     Завершает вызов без значения
1124   Объявляет — const int32 NumSimulatedFrames = TaskResource->NumSimulatedFrames.load();
1125   Объявляет — const int32 NumTotalFrames = TaskResource->FramesToSimulate.Num();
1126   Объявляет — const FText ProgressMessage = FText::FromString(FString::Printf(TEXT("Finished %d/%d, %.1f%%"), NumSimulatedFrames, NumTotalFrames, 100.0 * NumSimulatedFrames / NumTotalFrames));
1127   Вызывает TaskResource->Notification->SetProgressText(ProgressMessage)
1128   Записывает в TaskResource->LastUpdateTime значение CurrentTime
1130 Иначе
1132   Вызывает FreeTaskResource(bCancelled)
1133   Записывает в PendingAction значение EClothGeneratorActions::NoAction
```

<a id="sym-78067"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetProperties

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1137 · function

```
UClothGeneratorProperties & UE::Chaos::ClothGenerator::FChaosClothGenerator::GetProperties() const
```

Границы Ctags · строки 1137–1140

```
1139 Возвращает *Properties
```

<a id="sym-78068"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::RequestAction

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1142 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::RequestAction(EClothGeneratorActions ActionType)
```

AST · строки 1142–1149

```
1144 Если (PendingAction != EClothGeneratorActions::NoAction)
1146   Завершает вызов без значения
1148 Записывает в PendingAction значение ActionType
```

<a id="sym-78069"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetCache

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1152 · function

```
UGeometryCache * UE::Chaos::ClothGenerator::FChaosClothGenerator::GetCache() const
```

Выбирает возвращаемое выражение по условию Properties->bDebug. При истинном условии вычисляется Properties->DebugCache, при ложном — Properties->SimulatedCache.

AST · строки 1152–1155

```
1154 Возвращает Properties->bDebug ? Properties->DebugCache : Properties->SimulatedCache
```

<a id="sym-78070"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FreeTaskResource

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.cpp, строка 1157 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FreeTaskResource(bool bCancelled)
```

AST · строки 1157–1185

```
1159 Вызывает TaskResource->Notification->SetProgressText(LOCTEXT("Finishing", "Finishing, please wait"))
1160 Вызывает TaskResource->FreeSimResources_GameThread()
1161 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
1162 Вызывает UE_LOGF(LogChaosClothGenerator, Log, "Training finished in %f seconds", (CurrentTime - TaskResource->StartTime).GetTotalSeconds())
1165 Объявляет — UE::Chaos::ClothGenerator::Private::FTimeScope TimeScope(TEXT("Saving"));
1167 Объявляет — using UE::Chaos::ClothGenerator::Private::SaveGeometryCache;
1168 Объявляет — using UE::Chaos::ClothGenerator::Private::SavePackage;
1169 Объявляет — const USkeletalMesh* const SkeletalMesh = Cast<const USkeletalMesh>(Properties->SkeletalMeshAsset);
1170 Вызывает check(SkeletalMesh)
1171 Вызывает SaveGeometryCache(*TaskResource->Cache, *SkeletalMesh, TaskResource->SimulatedPositions)
1172 Вызывает SavePackage(*TaskResource->Cache)
1174 Если (bCancelled)
1176   Вызывает TaskResource->Notification->SetProgressText(LOCTEXT("Cancelled", "Cancelled"))
1177   Вызывает TaskResource->Notification->SetComplete(false)
1179 Иначе
1181   Вызывает TaskResource->Notification->SetProgressText(LOCTEXT("Finished", "Finished"))
1182   Вызывает TaskResource->Notification->SetComplete(true)
1184 Вызывает TaskResource.Reset()
```

<a id="sym-78071"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosClothGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-78072"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FChaosClothGenerator

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 28 · prototype

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::FChaosClothGenerator()
```

[Разбор связанной реализации](symbols-0079.md#sym-78063)

<a id="sym-78073"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::~FChaosClothGenerator

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 29 · prototype

```
UE::Chaos::ClothGenerator::FChaosClothGenerator::~FChaosClothGenerator()
```

[Разбор связанной реализации](symbols-0079.md#sym-78064)

<a id="sym-78074"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::Tick

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 32 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0079.md#sym-78034)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-78075"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetStatId

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 33 · prototype

```
TStatId UE::Chaos::ClothGenerator::FChaosClothGenerator::GetStatId() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78035)

<a id="sym-78076"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetTickableTickType

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 34 · function

```
ETickableTickType UE::Chaos::ClothGenerator::FChaosClothGenerator::GetTickableTickType() const
```

AST · строки 34–34

```
34 Возвращает ETickableTickType::Always
```

<a id="sym-78077"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetProperties

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 37 · prototype

```
UClothGeneratorProperties & UE::Chaos::ClothGenerator::FChaosClothGenerator::GetProperties() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78067)

<a id="sym-78078"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::RequestAction

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 38 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::RequestAction(EClothGeneratorActions Action)
```

[Разбор связанной реализации](symbols-0079.md#sym-78068)

<a id="sym-78079"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::StartGenerate

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 50 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::StartGenerate()
```

[Разбор связанной реализации](symbols-0079.md#sym-78065)

<a id="sym-78080"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::TickGenerate

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 51 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::TickGenerate()
```

[Разбор связанной реализации](symbols-0079.md#sym-78066)

<a id="sym-78081"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::FreeTaskResource

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 52 · prototype

```
void UE::Chaos::ClothGenerator::FChaosClothGenerator::FreeTaskResource(bool bCancelled)
```

[Разбор связанной реализации](symbols-0079.md#sym-78070)

<a id="sym-78082"></a>

## UE::Chaos::ClothGenerator::FChaosClothGenerator::GetCache

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGenerator.h, строка 53 · prototype

```
UGeometryCache * UE::Chaos::ClothGenerator::FChaosClothGenerator::GetCache() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78069)

<a id="sym-78083"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorModule::StartupModule

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorModule.cpp, строка 13 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGeneratorModule::StartupModule()
```

AST · строки 13–18

```
15 Вызывает UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender(CreateToolsMenuExtender())
16 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Вызывает PropertyModule.RegisterCustomClassLayout("ClothGeneratorProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FClothGeneratorDetails::MakeInstance))
```

<a id="sym-78084"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorModule::ShutdownModule

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorModule.cpp, строка 20 · function

```
void UE::Chaos::ClothGenerator::FChaosClothGeneratorModule::ShutdownModule()
```

AST · строки 20–24

```
22 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Вызывает PropertyModule.UnregisterCustomClassLayout("ClothGeneratorProperties")
```

<a id="sym-78085"></a>

## UE::Chaos::ClothGenerator::Private::SpawnTab

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 21 · function

```
void UE::Chaos::ClothGenerator::Private::SpawnTab(UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

AST · строки 21–63

```
23 Объявляет — TSharedPtr<SDockTab> Tab = Toolkit.GetAssociatedTabManager()->TryInvokeTab(FName(FChaosClothGeneratorTabSummoner::TabID));
24 Если (!Tab.IsValid())
26   Завершает вызов без значения
29 Объявляет — TSharedRef<SWidget> TabContent = Tab->GetContent();
30 Если (TabContent == SNullWidget::NullWidget || TabContent->GetTypeAsString() != "SClothGeneratorWidget")
32   Завершает вызов без значения
34 Объявляет — TSharedRef<SClothGeneratorWidget> Widget = StaticCastSharedRef<SClothGeneratorWidget>(Tab->GetContent());
35 Если (Widget == SNullWidget::NullWidget)
37   Завершает вызов без значения
40 Объявляет — TWeakObjectPtr<UClothGeneratorProperties> Properties = Widget->GetProperties();
41 Если (!Properties.IsValid())
43   Завершает вызов без значения
46 Объявляет — using UE::MLDeformer::FMLDeformerEditorModel;
47 Если (FMLDeformerEditorModel* EditorModel = Toolkit.GetActiveModel())
49   Если (UMLDeformerModel* Model = EditorModel->GetModel())
51     Записывает в Properties->SkeletalMeshAsset значение Model->GetSkeletalMesh()
52     Записывает в Properties->AnimationSequence значение EditorModel->GetActiveTrainingInputAnimSequence()
53     Если (UMLDeformerGeomCacheModel* GeomCacheModel = Cast<UMLDeformerGeomCacheModel>(Model))
55       Объявляет — const UE::MLDeformer::FMLDeformerGeomCacheEditorModel* GeomCacheEditorModel = static_cast<const UE::MLDeformer::FMLDeformerGeomCacheEditorModel*>(EditorModel);
56       Если (UGeometryCache* GeomCache = GeomCacheEditorModel->GetActiveGeometryCache())
58         Записывает в Properties->SimulatedCache значение GeomCache
```

<a id="sym-78086"></a>

## UE::Chaos::ClothGenerator::CreateToolsMenuExtender

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 66 · function

```
TUniquePtr<FChaosClothGeneratorToolsMenuExtender> UE::Chaos::ClothGenerator::CreateToolsMenuExtender()
```

AST · строки 66–69

```
68 Возвращает MakeUnique<FChaosClothGeneratorToolsMenuExtender>()
```

<a id="sym-78087"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::FChaosClothGeneratorTabSummoner

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 73 · function

```
UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::FChaosClothGeneratorTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

AST · строки 73–80

```
74 Инициализирует — : FWorkflowTabFactory(TabID, InEditor)
76 Записывает в bIsSingleton значение true
77 Записывает в TabLabel значение LOCTEXT("ChaosClothGenerator", "Chaos Cloth Generator")
78 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenu_Desc", "Chaos Cloth Generator")
79 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenu_ToolTip", "Show the Chaos Cloth Generator tab.")
```

<a id="sym-78088"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 82 · function

```
TSharedRef<SWidget> UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат SNew с аргументами SClothGeneratorWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает SNew(SClothGeneratorWidget)
```

<a id="sym-78089"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 87 · function

```
TSharedPtr<SToolTip> UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 87–94

```
89 Возвращает IDocumentation::Get()->CreateToolTip( LOCTEXT("ChaosClothGeneratorWidgetTooltip", "Generate training data using chaos cloth solver."), NULL, TEXT("Shared/Editors/Persona"), TEXT("ChaosClothGenerator_Window"))
```

<a id="sym-78090"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 96 · function

```
FMenuEntryParams UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

AST · строки 96–112

```
98 Объявляет — FMenuEntryParams Params;
99 Записывает в Params.DirectActions значение FUIAction( FExecuteAction::CreateLambda([&Toolkit]() { Private::SpawnTab(Toolkit); }), FCanExecuteAction::CreateLambda([]() { return true; }) )
109 Записывает в Params.LabelOverride значение LOCTEXT("ChaosClothGenerator", "Chaos Cloth Generator")
110 Записывает в Params.ToolTipOverride значение LOCTEXT("ChaosClothGeneratorMenuTooltip", "Generate training data using chaos cloth solver")
111 Возвращает Params
```

<a id="sym-78091"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry::__anona5f8510c0102

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 101 · function

```
UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry::__anona5f8510c0102()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&Toolkit]
102 Вызывает Private::SpawnTab(Toolkit)
```

<a id="sym-78092"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry::__anona5f8510c0202

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 105 · function

```
UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry::__anona5f8510c0202()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — []
106 Возвращает true
```

<a id="sym-78093"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.cpp, строка 114 · function

```
TSharedPtr<FWorkflowTabFactory> UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

AST · строки 114–117

```
116 Возвращает MakeShared<FChaosClothGeneratorTabSummoner>(Toolkit)
```

<a id="sym-78094"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::FChaosClothGeneratorTabSummoner

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 17 · prototype

```
UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::FChaosClothGeneratorTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

[Разбор связанной реализации](symbols-0079.md#sym-78087)

<a id="sym-78095"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78088)

<a id="sym-78096"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 19 · prototype

```
TSharedPtr<SToolTip> UE::Chaos::ClothGenerator::FChaosClothGeneratorTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78089)

<a id="sym-78097"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::~FChaosClothGeneratorToolsMenuExtender

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 26 · prototype

```
UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::~FChaosClothGeneratorToolsMenuExtender()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78098"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 27 · prototype

```
FMenuEntryParams UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78090)

<a id="sym-78099"></a>

## UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 28 · prototype

```
TSharedPtr<FWorkflowTabFactory> UE::Chaos::ClothGenerator::FChaosClothGeneratorToolsMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78093)

<a id="sym-78100"></a>

## UE::Chaos::ClothGenerator::CreateToolsMenuExtender

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ChaosClothGeneratorToolsMenuExtender.h, строка 31 · prototype

```
TUniquePtr<FChaosClothGeneratorToolsMenuExtender> UE::Chaos::ClothGenerator::CreateToolsMenuExtender()
```

[Разбор связанной реализации](symbols-0079.md#sym-78086)

<a id="sym-78101"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorProxy::FClothGeneratorProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 9 · function

```
UE::Chaos::ClothGenerator::FClothGeneratorProxy::FClothGeneratorProxy(const UChaosClothComponent & InClothComponent)
```

AST · строки 9–12

```
10 Инициализирует — : FClothSimulationProxy(InClothComponent)
11 Пустое тело функции.
```

<a id="sym-78102"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorProxy::~FClothGeneratorProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 14 · prototype

```
UE::Chaos::ClothGenerator::FClothGeneratorProxy::~FClothGeneratorProxy()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78103"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorProxy::PostConstructor

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 16 · function

```
void UE::Chaos::ClothGenerator::FClothGeneratorProxy::PostConstructor()
```

AST · строки 16–20

```
18 Объявляет — constexpr bool bAsyncInitialization = false;
19 Вызывает PostConstructorInternal(bAsyncInitialization)
```

<a id="sym-78104"></a>

## UClothGeneratorComponent::UClothGeneratorComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 23 · function

```
UClothGeneratorComponent::UClothGeneratorComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-78105"></a>

## UClothGeneratorComponent::UClothGeneratorComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 28 · function

```
UClothGeneratorComponent::UClothGeneratorComponent(FVTableHelper & Helper)
```

AST · строки 28–31

```
29 Инициализирует — : Super(Helper)
30 Пустое тело функции.
```

<a id="sym-78106"></a>

## UClothGeneratorComponent::~UClothGeneratorComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 33 · prototype

```
UClothGeneratorComponent::~UClothGeneratorComponent()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78107"></a>

## UClothGeneratorComponent::CreateClothSimulationProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 35 · function

```
TSharedPtr<UE::Chaos::ClothAsset::FClothSimulationProxy> UClothGeneratorComponent::CreateClothSimulationProxy()
```

AST · строки 35–40

```
37 Объявляет — TSharedPtr<FProxy> ProxyShared = MakeShared<FProxy>(*this);
38 Записывает в Proxy значение ProxyShared
39 Возвращает ProxyShared
```

<a id="sym-78108"></a>

## UClothGeneratorComponent::TickComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 42 · function

```
void UClothGeneratorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

Передаёт управление UActorComponent::TickComponent с аргументами DeltaTime, TickType, ThisTickFunction. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает UActorComponent::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-78109"></a>

## UClothGeneratorComponent::GetProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 48 · function

```
TWeakPtr<UE::Chaos::ClothGenerator::FClothGeneratorProxy> UClothGeneratorComponent::GetProxy() const
```

AST · строки 48–51

```
50 Возвращает Proxy
```

<a id="sym-78110"></a>

## UClothGeneratorComponent::Pose

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.cpp, строка 53 · function

```
void UClothGeneratorComponent::Pose(const TArray<FTransform> & InComponentSpaceTransforms)
```

AST · строки 53–69

```
55 Если (!ensure(InComponentSpaceTransforms.Num() == GetComponentSpaceTransforms().Num()))
57   Завершает вызов без значения
59 Записывает в GetEditableComponentSpaceTransforms() значение InComponentSpaceTransforms
60 Записывает в bNeedToFlipSpaceBaseBuffers значение true
61 Вызывает FinalizeBoneTransform()
63 Вызывает UpdateBounds()
64 Если (IsInGameThread())
66   Вызывает MarkRenderTransformDirty()
67   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-78111"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorProxy::FClothGeneratorProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 16 · prototype

```
UE::Chaos::ClothGenerator::FClothGeneratorProxy::FClothGeneratorProxy(const UChaosClothComponent & InClothComponent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78101)

<a id="sym-78112"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorProxy::~FClothGeneratorProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 17 · prototype

```
UE::Chaos::ClothGenerator::FClothGeneratorProxy::~FClothGeneratorProxy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78102)

<a id="sym-78113"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorProxy::PostConstructor

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 19 · prototype

```
void UE::Chaos::ClothGenerator::FClothGeneratorProxy::PostConstructor()
```

[Разбор связанной реализации](symbols-0079.md#sym-78103)

<a id="sym-78114"></a>

## UClothGeneratorComponent::UClothGeneratorComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 36 · prototype

```
UClothGeneratorComponent::UClothGeneratorComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0079.md#sym-78104)

<a id="sym-78115"></a>

## UClothGeneratorComponent::UClothGeneratorComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 37 · prototype

```
UClothGeneratorComponent::UClothGeneratorComponent(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0079.md#sym-78105)

<a id="sym-78116"></a>

## UClothGeneratorComponent::~UClothGeneratorComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 38 · prototype

```
UClothGeneratorComponent::~UClothGeneratorComponent()
```

[Разбор связанной реализации](symbols-0079.md#sym-78106)

<a id="sym-78117"></a>

## UClothGeneratorComponent::GetProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 41 · prototype

```
TWeakPtr<FProxy> UClothGeneratorComponent::GetProxy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-78118"></a>

## UClothGeneratorComponent::Pose

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 44 · prototype

```
void UClothGeneratorComponent::Pose(const TArray<FTransform> & InComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-0079.md#sym-78110)

Комментарий исходника

```
Pose the cloth component using component space transforms.
```

<a id="sym-78119"></a>

## UClothGeneratorComponent::TickComponent

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 47 · prototype

```
void UClothGeneratorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0079.md#sym-78108)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-78120"></a>

## UClothGeneratorComponent::CreateClothSimulationProxy

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/ClothGeneratorComponent.h, строка 51 · prototype

```
TSharedPtr<UE::Chaos::ClothAsset::FClothSimulationProxy> UClothGeneratorComponent::CreateClothSimulationProxy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78107)

Комментарий исходника

```
Begin UChaosClothComponent Interface
```

<a id="sym-78121"></a>

## UE::Chaos::ClothGenerator::SClothGeneratorWidget::Construct

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 24 · function

```
void UE::Chaos::ClothGenerator::SClothGeneratorWidget::Construct(const FArguments & InArgs)
```

AST · строки 24–59

```
26 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Записывает в ChaosClothGenerator значение MakeShared<FChaosClothGenerator>()
29 Объявляет — FDetailsViewArgs Args;
30 Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
31 Вызывает DetailsView->SetObject(&ChaosClothGenerator->GetProperties())
33 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ DetailsView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(300) [ SNew(SButton) .Text(FText::FromString("Start Generating")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() -> FReply { ChaosClothGenerator->RequestAction(EClothGeneratorActions::StartGenerate); return FReply::Handled(); }) ] ] ]
```

<a id="sym-78122"></a>

## UE::Chaos::ClothGenerator::SClothGeneratorWidget::Construct::__anonfb8ae8500102

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 52 · function

```
FReply UE::Chaos::ClothGenerator::SClothGeneratorWidget::Construct::__anonfb8ae8500102()
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [this]
53 Вызывает ChaosClothGenerator->RequestAction(EClothGeneratorActions::StartGenerate)
54 Возвращает FReply::Handled()
```

<a id="sym-78123"></a>

## UE::Chaos::ClothGenerator::SClothGeneratorWidget::GetProperties

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 61 · function

```
TWeakObjectPtr<UClothGeneratorProperties> UE::Chaos::ClothGenerator::SClothGeneratorWidget::GetProperties() const
```

AST · строки 61–68

```
63 Если (ChaosClothGenerator.IsValid())
65   Возвращает &ChaosClothGenerator->GetProperties()
67 Возвращает nullptr
```

<a id="sym-78124"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorDetails::MakeInstance

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 70 · function

```
TSharedRef<IDetailCustomization> UE::Chaos::ClothGenerator::FClothGeneratorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FClothGeneratorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает MakeShareable(new FClothGeneratorDetails)
```

<a id="sym-78125"></a>

## UE::Chaos::ClothGenerator::Private::CreateOrLoad

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 78 · function

```
T * UE::Chaos::ClothGenerator::Private::CreateOrLoad(const FString & PackageName)
```

AST · строки 78–94

```
80 Объявляет — const FName AssetName(FPackageName::GetLongPackageAssetName(PackageName));
81 Если (UPackage* const Package = CreatePackage(*PackageName))
83   Вызывает LoadPackage(nullptr, *PackageName, LOAD_Quiet | LOAD_EditorOnly)
84   Объявляет — T* Asset = FindObject<T>(Package, *AssetName.ToString());
85   Если (!Asset)
87     Записывает в Asset значение NewObject<T>(Package, *AssetName.ToString(), RF_Public | RF_Standalone | RF_Transactional)
88     Вызывает Asset->MarkPackageDirty()
89     Вызывает FAssetRegistryModule::AssetCreated(Asset)
91   Возвращает Asset
93 Возвращает nullptr
```

<a id="sym-78126"></a>

## UE::Chaos::ClothGenerator::Private::NewGeometryCacheDialog

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 96 · function

```
TObjectPtr<UGeometryCache> UE::Chaos::ClothGenerator::Private::NewGeometryCacheDialog(const UObject * NamingAsset=nullptr)
```

AST · строки 96–125

```
98 Объявляет — FSaveAssetDialogConfig Config;
100 Если (NamingAsset)
102   Объявляет — const FString PackageName = NamingAsset->GetOutermost()->GetName();
103   Записывает в Config.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
104   Записывает в Config.DefaultAssetName значение FString::Printf(TEXT("GC_%s"), *NamingAsset->GetName())
106 Вызывает Config.AssetClassNames.Add(UGeometryCache::StaticClass()->GetClassPathName())
107 Записывает в Config.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
108 Записывает в Config.DialogTitleOverride значение LOCTEXT("ExportGeometryCacheDialogTitle", "Export Geometry Cache As")
111 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
113 Объявляет — FString NewPackageName;
114 Объявляет — FText OutError;
115 Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
117   Объявляет — const FString AssetPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(Config);
118   Если (AssetPath.IsEmpty())
120     Возвращает nullptr
122   Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(AssetPath)
124 Возвращает CreateOrLoad<UGeometryCache>(NewPackageName)
```

<a id="sym-78127"></a>

## UE::Chaos::ClothGenerator::Private::GetProperties

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 127 · function

```
TWeakObjectPtr<UClothGeneratorProperties> UE::Chaos::ClothGenerator::Private::GetProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 127–139

```
129 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
130 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
131 Если (ObjectsBeingCustomized.IsEmpty())
133   Возвращает nullptr
135 Иначе
137   Возвращает Cast<UClothGeneratorProperties>(ObjectsBeingCustomized[0])
```

<a id="sym-78128"></a>

## UE::Chaos::ClothGenerator::Private::AddGeometryCacheRowWithButton

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 141 · function

```
void UE::Chaos::ClothGenerator::Private::AddGeometryCacheRowWithButton(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder,const FName PropertyName)
```

AST · строки 141–176

```
143 Объявляет — TSharedPtr<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyName);
144 Вызывает DetailBuilder.HideProperty(Property)
145 Операция — CategoryBuilder.AddCustomRow(FText::FromName(PropertyName)) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ Property->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .MaxWidth(100) .VAlign(VAlign_Center) [ SNew(SButton) .Text(FText::FromString("New")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([Property, &DetailBuilder]() -> FReply { TWeakObjectPtr<UClothGeneratorProperties> Properties = Private::GetProperties(DetailBuilder); const UObject* const NamingAsset = Properties.IsValid() ? Properties->SkeletalMeshAsset.Get() : nullptr; UGeometryCache* const NewGeometryCache = Private::NewGeometryCacheDialog(NamingAsset); Property->SetValue(NewGeometryCache); return FReply::Handled(); }) ] ]
```

<a id="sym-78129"></a>

## UE::Chaos::ClothGenerator::Private::AddGeometryCacheRowWithButton::__anonfb8ae8500202

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 167 · function

```
FReply UE::Chaos::ClothGenerator::Private::AddGeometryCacheRowWithButton::__anonfb8ae8500202()
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — [Property, &DetailBuilder]
168 Объявляет — TWeakObjectPtr<UClothGeneratorProperties> Properties = Private::GetProperties(DetailBuilder);
169 Объявляет — const UObject* const NamingAsset = Properties.IsValid() ? Properties->SkeletalMeshAsset.Get() : nullptr;
170 Объявляет — UGeometryCache* const NewGeometryCache = Private::NewGeometryCacheDialog(NamingAsset);
171 Вызывает Property->SetValue(NewGeometryCache)
172 Возвращает FReply::Handled()
```

<a id="sym-78130"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorDetails::CustomizeDetails

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.cpp, строка 180 · function

```
void UE::Chaos::ClothGenerator::FClothGeneratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 180–190

```
182 Объявляет — IDetailCategoryBuilder& InputCategory = DetailBuilder.EditCategory("Input");
183 Объявляет — IDetailCategoryBuilder& OutputCategory = DetailBuilder.EditCategory("Output");
184 Вызывает Private::AddGeometryCacheRowWithButton(DetailBuilder, OutputCategory, GET_MEMBER_NAME_CHECKED(UClothGeneratorProperties, SimulatedCache))
186 Объявляет — IDetailCategoryBuilder& DebugCategory = DetailBuilder.EditCategory("Debug");
187 Вызывает DebugCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UClothGeneratorProperties, bDebug))
188 Вызывает DebugCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UClothGeneratorProperties, DebugFrame))
189 Вызывает Private::AddGeometryCacheRowWithButton(DetailBuilder, DebugCategory, GET_MEMBER_NAME_CHECKED(UClothGeneratorProperties, DebugCache))
```

<a id="sym-78131"></a>

## UE::Chaos::ClothGenerator::SClothGeneratorWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.h, строка 16 · function

```
UE::Chaos::ClothGenerator::SClothGeneratorWidget::SLATE_BEGIN_ARGS(SClothGeneratorWidget)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-78132"></a>

## UE::Chaos::ClothGenerator::SClothGeneratorWidget::Construct

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.h, строка 21 · prototype

```
void UE::Chaos::ClothGenerator::SClothGeneratorWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0079.md#sym-78121)

<a id="sym-78133"></a>

## UE::Chaos::ClothGenerator::SClothGeneratorWidget::GetProperties

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.h, строка 22 · prototype

```
TWeakObjectPtr<UClothGeneratorProperties> UE::Chaos::ClothGenerator::SClothGeneratorWidget::GetProperties() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78123)

<a id="sym-78134"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorDetails::MakeInstance

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.h, строка 32 · prototype

```
TSharedRef<IDetailCustomization> UE::Chaos::ClothGenerator::FClothGeneratorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0079.md#sym-78124)

<a id="sym-78135"></a>

## UE::Chaos::ClothGenerator::FClothGeneratorDetails::CustomizeDetails

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/Private/SClothGeneratorWidget.h, строка 33 · prototype

```
void UE::Chaos::ClothGenerator::FClothGeneratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0079.md#sym-78130)

<a id="sym-78136"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosFleshGenerator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-78137"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::FChaosFleshGenerator

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 18 · function

```
UE::Chaos::FleshGenerator::FChaosFleshGenerator::FChaosFleshGenerator()
```

AST · строки 18–21

```
20 Записывает в Properties значение TObjectPtr<UFleshGeneratorProperties>(NewObject<UFleshGeneratorProperties>())
```

<a id="sym-78138"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::~FChaosFleshGenerator

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 23 · function

```
UE::Chaos::FleshGenerator::FChaosFleshGenerator::~FChaosFleshGenerator()
```

AST · строки 23–29

```
25 Если (TaskResource != nullptr)
27   Вызывает TaskResource->FreeSimResources_GameThread()
```

<a id="sym-78139"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::Tick

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 31 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::Tick(float DeltaTime)
```

AST · строки 31–41

```
33 Если (PendingAction == EFleshGeneratorActions::StartGenerate)
35   Вызывает StartGenerate()
37 Иначе
37   Если (PendingAction == EFleshGeneratorActions::TickGenerate)
39     Вызывает TickGenerate()
```

<a id="sym-78140"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetStatId

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 43 · function

```
TStatId UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FChaosFleshGenerator, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FChaosFleshGenerator, STATGROUP_Tickables)
```

<a id="sym-78141"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::StartGenerate

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 48 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::StartGenerate()
```

AST · строки 48–147

```
50 Вызывает check(PendingAction == EFleshGeneratorActions::StartGenerate)
51 Если (Properties->FleshAsset == nullptr)
53   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "FleshAsset is null.")
54   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
55   Завершает вызов без значения
57 Если (Properties->SkeletalMeshAsset == nullptr)
59   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "SkeletalMeshAsset is null.")
60   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
61   Завершает вызов без значения
63 Если (Properties->SkeletalMeshAsset->GetSkeleton() == nullptr)
65   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "SkeletalMeshAssets skeleton is null.")
66   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
67   Завершает вызов без значения
69 Если (Properties->FleshAsset->SkeletalMesh != Properties->SkeletalMeshAsset)
71   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "Flesh assets skeletal mesh is not the same as the Generators")
72   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
73   Завершает вызов без значения
75 Если (Properties->AnimationSequence == nullptr)
77   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "AnimationSequence is null.")
78   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
79   Завершает вызов без значения
81 Объявляет — UGeometryCache* const Cache = GetCache();
82 Если (Cache == nullptr)
84   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "Cannot find or create geometry cache.")
85   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
86   Завершает вызов без значения
88 Если (TaskResource != nullptr)
90   Вызывает UE_LOGF(LogChaosFleshGenerator, Error, "Previous generation is still running.")
91   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
92   Завершает вызов без значения
95 Объявляет — using UE::Chaos::FleshGenerator::Private::GetMeshImportVertexMap;
96 Объявляет — TOptional<TArray<int32>> OptionalMap = GetMeshImportVertexMap(*Properties->SkeletalMeshAsset, *Properties->FleshAsset);
97 Если (!OptionalMap)
99   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
100   Завершает вызов без значения
102 Записывает в TaskResource значение TSharedPtr<FTaskResource>(new FTaskResource)
104 Объявляет — using Private::ParseFrames;
105 Объявляет — using Private::Range;
108 Записывает в TaskResource->FramesToSimulate значение Range(Properties->AnimationSequence->GetNumberOfSampledKeys())
109 Если (Properties->FramesToSimulate.Len() > 0)
111   Записывает в TaskResource->FramesToSimulate значение ParseFrames(Properties->FramesToSimulate)
115 Объявляет — const int32 NumFrames = TaskResource->FramesToSimulate.Num();
116 Если (NumFrames == 0)
118   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
119   Завершает вызов без значения
121 Вызывает TaskResource->SimulatedPositions.SetNum( NumFrames)
123 Если (!TaskResource->AllocateSimResources_GameThread(Properties, 1 /*NumThreads*/))
125   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
126   Завершает вызов без значения
128 Записывает в TaskResource->Cache значение Cache
130 Объявляет — TUniquePtr<FLaunchSimsTask> Task = MakeUnique<FLaunchSimsTask>(TaskResource, Properties);
131 Записывает в TaskResource->Executer значение MakeUnique<FTaskResource::FExecuterType>(MoveTemp(Task))
132 Вызывает TaskResource->Executer->StartBackgroundTask()
134 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
135 Записывает в NotificationConfig.TitleText значение LOCTEXT("SimulateFlesh", "Simulating Flesh")
136 Записывает в NotificationConfig.ProgressText значение FText::FromString(TEXT("0%"))
137 Записывает в NotificationConfig.bCanCancel значение true
138 Записывает в NotificationConfig.bKeepOpenOnSuccess значение true
139 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
140 Записывает в TaskResource->Notification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
141 Записывает в TaskResource->StartTime значение FDateTime::UtcNow()
142 Записывает в TaskResource->LastUpdateTime значение TaskResource->StartTime
144 Объявляет — const TArray<int32>& Map = OptionalMap.GetValue();
145 Записывает в TaskResource->ImportedVertexNumbers значение TArray<uint32>(reinterpret_cast<const uint32*>(Map.GetData()), Map.Num())
146 Записывает в PendingAction значение EFleshGeneratorActions::TickGenerate
```

<a id="sym-78142"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::TickGenerate

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 149 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::TickGenerate()
```

AST · строки 149–186

```
151 Вызывает check(PendingAction == EFleshGeneratorActions::TickGenerate && TaskResource != nullptr)
153 Объявляет — bool bFinished = false;
154 Объявляет — const bool bCancelled = TaskResource->Notification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel;
155 Если (TaskResource->Executer->IsDone())
157   Записывает в bFinished значение true
159 Иначе
159   Если (bCancelled)
161     Вызывает TaskResource->Cancel()
162     Записывает в bFinished значение true
165 Если (!bFinished)
167   Вызывает TaskResource->FlushRendering()
168   Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
169   Объявляет — const double SinceLastUpdate = (CurrentTime - TaskResource->LastUpdateTime).GetTotalSeconds();
170   Если (SinceLastUpdate < 0.2)
172     Завершает вызов без значения
175   Объявляет — const int32 NumSimulatedFrames = TaskResource->NumSimulatedFrames.load();
176   Объявляет — const int32 NumTotalFrames = TaskResource->FramesToSimulate.Num();
177   Объявляет — const FText ProgressMessage = FText::FromString(FString::Printf(TEXT("Finished %d/%d, %.1f%%"), NumSimulatedFrames, NumTotalFrames, 100.0 * NumSimulatedFrames / NumTotalFrames));
178   Вызывает TaskResource->Notification->SetProgressText(ProgressMessage)
179   Записывает в TaskResource->LastUpdateTime значение CurrentTime
181 Иначе
183   Вызывает FreeTaskResource(bCancelled)
184   Записывает в PendingAction значение EFleshGeneratorActions::NoAction
```

<a id="sym-78143"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetProperties

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 188 · function

```
UFleshGeneratorProperties & UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetProperties() const
```

Границы Ctags · строки 188–191

```
190 Возвращает *Properties
```

<a id="sym-78144"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::RequestAction

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 193 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::RequestAction(EFleshGeneratorActions ActionType)
```

AST · строки 193–200

```
195 Если (PendingAction != EFleshGeneratorActions::NoAction)
197   Завершает вызов без значения
199 Записывает в PendingAction значение ActionType
```

<a id="sym-78145"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetCache

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 203 · function

```
UGeometryCache * UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetCache() const
```

AST · строки 203–206

```
205 Возвращает Properties->SimulatedCache
```

<a id="sym-78146"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::FreeTaskResource

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.cpp, строка 208 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::FreeTaskResource(bool bCancelled)
```

AST · строки 208–231

```
210 Вызывает TaskResource->Notification->SetProgressText(LOCTEXT("Finishing", "Finishing, please wait"))
211 Вызывает TaskResource->FreeSimResources_GameThread()
212 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
213 Вызывает UE_LOGF(LogChaosFleshGenerator, Log, "Training finished in %f seconds", (CurrentTime - TaskResource->StartTime).GetTotalSeconds())
216 Объявляет — UE::Chaos::FleshGenerator::Private::FTimeScope TimeScope(TEXT("Saving"));
217 Вызывает UE::DataflowSimulationGeometryCache::SaveGeometryCache(*TaskResource->Cache, Properties->SolverTiming.FrameRate, *Properties->SkeletalMeshAsset, TaskResource->ImportedVertexNumbers, TaskResource->SimulatedPositions)
218 Вызывает UE::DataflowSimulationGeometryCache::SavePackage(*TaskResource->Cache)
220 Если (bCancelled)
222   Вызывает TaskResource->Notification->SetProgressText(LOCTEXT("Cancelled", "Cancelled"))
223   Вызывает TaskResource->Notification->SetComplete(false)
225 Иначе
227   Вызывает TaskResource->Notification->SetProgressText(LOCTEXT("Finished", "Finished"))
228   Вызывает TaskResource->Notification->SetComplete(true)
230 Вызывает TaskResource.Reset()
```

<a id="sym-78147"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosFleshGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-78148"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::FChaosFleshGenerator

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 29 · prototype

```
UE::Chaos::FleshGenerator::FChaosFleshGenerator::FChaosFleshGenerator()
```

[Разбор связанной реализации](symbols-0079.md#sym-78137)

<a id="sym-78149"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::~FChaosFleshGenerator

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 30 · prototype

```
UE::Chaos::FleshGenerator::FChaosFleshGenerator::~FChaosFleshGenerator()
```

[Разбор связанной реализации](symbols-0079.md#sym-78138)

<a id="sym-78150"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::Tick

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 33 · prototype

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0079.md#sym-78139)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-78151"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetStatId

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 34 · prototype

```
TStatId UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetStatId() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78140)

<a id="sym-78152"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetTickableTickType

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 35 · function

```
ETickableTickType UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetTickableTickType() const
```

AST · строки 35–35

```
35 Возвращает ETickableTickType::Always
```

<a id="sym-78153"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetProperties

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 38 · prototype

```
UFleshGeneratorProperties & UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetProperties() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78143)

<a id="sym-78154"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::RequestAction

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 39 · prototype

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::RequestAction(EFleshGeneratorActions Action)
```

[Разбор связанной реализации](symbols-0079.md#sym-78144)

<a id="sym-78155"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::StartGenerate

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 42 · prototype

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::StartGenerate()
```

[Разбор связанной реализации](symbols-0079.md#sym-78141)

<a id="sym-78156"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::TickGenerate

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 43 · prototype

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::TickGenerate()
```

[Разбор связанной реализации](symbols-0079.md#sym-78142)

<a id="sym-78157"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::FreeTaskResource

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 44 · prototype

```
void UE::Chaos::FleshGenerator::FChaosFleshGenerator::FreeTaskResource(bool bCancelled)
```

[Разбор связанной реализации](symbols-0079.md#sym-78146)

<a id="sym-78158"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetCache

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGenerator.h, строка 45 · prototype

```
UGeometryCache * UE::Chaos::FleshGenerator::FChaosFleshGenerator::GetCache() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78145)

<a id="sym-78159"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorModule::StartupModule

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorModule.cpp, строка 13 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGeneratorModule::StartupModule()
```

AST · строки 13–18

```
15 Вызывает UE::MLDeformer::FMLDeformerEditorToolkit::AddToolsMenuExtender(CreateToolsMenuExtender())
16 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Вызывает PropertyModule.RegisterCustomClassLayout("FleshGeneratorProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FFleshGeneratorDetails::MakeInstance))
```

<a id="sym-78160"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorModule::ShutdownModule

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorModule.cpp, строка 20 · function

```
void UE::Chaos::FleshGenerator::FChaosFleshGeneratorModule::ShutdownModule()
```

AST · строки 20–24

```
22 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Вызывает PropertyModule.UnregisterCustomClassLayout("FleshGeneratorProperties")
```

<a id="sym-78161"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosFleshGeneratorPrivate)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-78162"></a>

## UE::Chaos::FleshGenerator::Private::FTimeScope::FTimeScope

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.cpp, строка 29 · function

```
UE::Chaos::FleshGenerator::Private::FTimeScope::FTimeScope(FString InName)
```

AST · строки 29–33

```
30 Инициализирует — : Name(MoveTemp(InName)) , StartTime(FDateTime::UtcNow())
32 Пустое тело функции.
```

<a id="sym-78163"></a>

## UE::Chaos::FleshGenerator::Private::FTimeScope::~FTimeScope

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.cpp, строка 35 · function

```
UE::Chaos::FleshGenerator::Private::FTimeScope::~FTimeScope()
```

AST · строки 35–39

```
37 Объявляет — const FTimespan Duration = FDateTime::UtcNow() - StartTime;
38 Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Log, "%ls took %f secs", *Name, Duration.GetTotalSeconds())
```

<a id="sym-78164"></a>

## UE::Chaos::FleshGenerator::Private::ParseFrames

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.cpp, строка 41 · function

```
TArray<int32> UE::Chaos::FleshGenerator::Private::ParseFrames(const FString & FramesString)
```

AST · строки 41–91

```
43 Объявляет — TArray<int32> Result;
44 Объявляет — static const FRegexPattern AllowedCharsPattern(TEXT("^[-,0-9\\s]+$"));
46 Если (!FRegexMatcher(AllowedCharsPattern, FramesString).FindNext())
48   Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Error, "Input contains invalid characters.")
49   Возвращает Result
52 Объявляет — static const FRegexPattern SingleNumberPattern(TEXT("^\\s*(\\d+)\\s*$"));
53 Объявляет — static const FRegexPattern RangePattern(TEXT("^\\s*(\\d+)\\s*-\\s*(\\d+)\\s*$"));
55 Объявляет — TArray<FString> Segments;
56 Вызывает FramesString.ParseIntoArray(Segments, TEXT(","), true)
57 Перебор — for (const FString& Segment : Segments)
59   Объявляет — bool bSegmentValid = false;
61   Объявляет — FRegexMatcher SingleNumberMatcher(SingleNumberPattern, Segment);
62   Если (SingleNumberMatcher.FindNext())
64     Объявляет — const int32 SingleNumber = FCString::Atoi(*SingleNumberMatcher.GetCaptureGroup(1));
65     Вызывает Result.Add(SingleNumber)
66     Записывает в bSegmentValid значение true
68   Иначе
70     Объявляет — FRegexMatcher RangeMatcher(RangePattern, Segment);
71     Если (RangeMatcher.FindNext())
73       Объявляет — const int32 RangeStart = FCString::Atoi(*RangeMatcher.GetCaptureGroup(1));
74       Объявляет — const int32 RangeEnd = FCString::Atoi(*RangeMatcher.GetCaptureGroup(2));
76       Цикл — for (int32 i = RangeStart; i <= RangeEnd; ++i)
78         Вызывает Result.Add(i)
80       Записывает в bSegmentValid значение true
84   Если (!bSegmentValid)
86     Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Error, "Invalid format in segment: %ls", *Segment)
90 Возвращает Result
```

<a id="sym-78165"></a>

## UE::Chaos::FleshGenerator::Private::Range

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.cpp, строка 93 · function

```
TArray<int32> UE::Chaos::FleshGenerator::Private::Range(int32 End)
```

AST · строки 93–102

```
95 Объявляет — TArray<int32> Result;
96 Вызывает Result.Reserve(End)
97 Цикл — for (int32 Index = 0; Index < End; ++Index)
99   Вызывает Result.Add(Index)
101 Возвращает Result
```

<a id="sym-78166"></a>

## UE::Chaos::FleshGenerator::Private::GetMeshImportVertexMap

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.cpp, строка 104 · function

```
TOptional<TArray<int32>> UE::Chaos::FleshGenerator::Private::GetMeshImportVertexMap(const USkinnedAsset & SkinnedMeshAsset,const UFleshAsset & FleshAsset)
```

AST · строки 104–167

```
106 Объявляет — constexpr int32 LODIndex = 0;
107 Объявляет — const TOptional<TArray<int32>> None;
108 Объявляет — const FSkeletalMeshModel* const MLDModel = SkinnedMeshAsset.GetImportedModel();
109 Если (!MLDModel || !MLDModel->LODModels.IsValidIndex(LODIndex))
111   Возвращает None
113 Объявляет — const FSkeletalMeshLODModel& MLDLOD = MLDModel->LODModels[LODIndex];
114 Объявляет — const TArray<int32>& Map = MLDLOD.MeshToImportVertexMap;
115 Если (Map.IsEmpty())
117   Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Warning, "MeshToImportVertexMap is empty. MLDeformer Asset should be an imported SkeletalMesh (e.g. from fbx).")
118   Возвращает None
127 Объявляет — TArray<FVector3f> Positions;
129 Объявляет — const USkeletalMesh* SkeletalMeshAsset = Cast<USkeletalMesh>(&SkinnedMeshAsset);
130 Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = FleshAsset.GetFleshCollection();
131 Объявляет — const TManagedArray<FVector3f>* RestVertices = FleshAsset.FindPositions();
132 Если (SkeletalMeshAsset && FleshCollection && RestVertices)
134   Вызывает ChaosFlesh::BoundSurfacePositions(SkeletalMeshAsset, FleshCollection.Get(), RestVertices, RestVertices, Positions)
137   Объявляет — int32 NumSections = MLDLOD.Sections.Num();
138   Если (NumSections != 1)
140     Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Warning, "SkeletalMeshAsset should have only one section.")
141     Возвращает None
144   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
146     Объявляет — const FSkelMeshSection& MLDSection = MLDLOD.Sections[SectionIndex];
147     Если (MLDSection.NumVertices != Positions.Num())
149       Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Warning, "SkeletalMeshAsset and FleshAsset have different number of vertices in section %d. Check if the assets have the same mesh.", SectionIndex)
150       Возвращает None
153     Цикл — for (int32 VertexIndex = 0; VertexIndex < MLDSection.NumVertices; ++VertexIndex)
155       Объявляет — const FVector3f& MLDPosition = MLDSection.SoftVertices[VertexIndex].Position;
156       Объявляет — const FVector3f& FleshPosition = Positions[VertexIndex];
157       Если (!MLDPosition.Equals(FleshPosition, UE_KINDA_SMALL_NUMBER))
159         Вызывает UE_LOGF(LogChaosFleshGeneratorPrivate, Warning, "SkeletalMeshAsset and FleshAsset have different vertex positions. Check if the assets have the same vertex order.")
160         Возвращает None
166 Возвращает Map
```

<a id="sym-78167"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosFleshGeneratorPrivate,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-78168"></a>

## UE::Chaos::FleshGenerator::Private::FTimeScope::FTimeScope

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 28 · prototype

```
UE::Chaos::FleshGenerator::Private::FTimeScope::FTimeScope(FString InName)
```

[Разбор связанной реализации](symbols-0079.md#sym-78162)

<a id="sym-78169"></a>

## UE::Chaos::FleshGenerator::Private::FTimeScope::~FTimeScope

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 29 · prototype

```
UE::Chaos::FleshGenerator::Private::FTimeScope::~FTimeScope()
```

[Разбор связанной реализации](symbols-0079.md#sym-78163)

<a id="sym-78170"></a>

## UE::Chaos::FleshGenerator::Private::ParseFrames

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 32 · prototype

```
TArray<int32> UE::Chaos::FleshGenerator::Private::ParseFrames(const FString & FramesString)
```

[Разбор связанной реализации](symbols-0079.md#sym-78164)

<a id="sym-78171"></a>

## UE::Chaos::FleshGenerator::Private::Range

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 34 · prototype

```
TArray<int32> UE::Chaos::FleshGenerator::Private::Range(int32 End)
```

[Разбор связанной реализации](symbols-0079.md#sym-78165)

<a id="sym-78172"></a>

## UE::Chaos::FleshGenerator::Private::Range

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 36 · prototype

```
TArray<uint32> UE::Chaos::FleshGenerator::Private::Range(uint32 Start,uint32 End)
```

Реализация для этой записи пока не установлена.

<a id="sym-78173"></a>

## UE::Chaos::FleshGenerator::Private::GetMeshImportVertexMap

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorPrivate.h, строка 38 · prototype

```
TOptional<TArray<int32>> UE::Chaos::FleshGenerator::Private::GetMeshImportVertexMap(const USkinnedAsset & SkinnedMeshAsset,const UFleshAsset & FleshAsset)
```

[Разбор связанной реализации](symbols-0079.md#sym-78166)

<a id="sym-78174"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosFleshGeneratorSimulation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-78175"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::FLaunchSimsTask

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 22 · function

```
UE::Chaos::FleshGenerator::FLaunchSimsTask::FLaunchSimsTask(TSharedPtr<FTaskResource> InTaskResource,TObjectPtr<UFleshGeneratorProperties> InProperties)
```

AST · строки 22–26

```
23 Инициализирует — : TaskResource(InTaskResource) , SimResources(InTaskResource->SimResources) , Properties(InProperties)
26 Пустое тело функции.
```

<a id="sym-78176"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::DoWork

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 28 · function

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::DoWork()
```

AST · строки 28–52

```
30 Объявляет — const int32 NumFrames = TaskResource->FramesToSimulate.Num();
31 Вызывает PrepareAnimationSequence()
33 Объявляет — const int32 NumThreads = 1;
35 Цикл — for (int32 Frame = 0; Frame < NumFrames; Frame++)
37   Если (!TaskResource->bCancelled.load())
39     Объявляет — const int32 AnimFrame = TaskResource->FramesToSimulate[Frame];
41     Объявляет — const int32 ThreadIdx = 0;
42     Объявляет — FSimResource& SimResource = *SimResources[ThreadIdx].Get();
43     Вызывает Simulate(SimResource, AnimFrame, Frame)
45   Иначе
47     Выходит из ближайшего цикла или switch — break;
51 Вызывает RestoreAnimationSequence()
```

<a id="sym-78177"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::Simulate

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 54 · function

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::Simulate(FSimResource & SimResource,int32 AnimFrame,int32 CacheFrame) const
```

AST · строки 54–72

```
56 Объявляет — UFleshGeneratorComponent& FleshComponent = *SimResource.FleshComponent;
57 Объявляет — USkeletalGeneratorComponent& SkeletalComponent = *SimResource.SkeletalComponent;
58 Объявляет — UDeformableSolverComponent& SolverComponent = *SimResource.SolverComponent;
60 Объявляет — const float DeltaTime = SolverComponent.SolverTiming.TimeStepSize;
61 Объявляет — const ESaveType SaveType = ESaveType::LastStep;
63 Объявляет — const TArray<FTransform> Transforms = GetBoneTransforms( SkeletalComponent, AnimFrame);
64 Вызывает FleshComponent.Pose(SkeletalComponent, Transforms)
65 Вызывает SolverComponent.WriteToSimulation(DeltaTime, false)
66 Вызывает SolverComponent.Simulate(DeltaTime)
67 Вызывает SolverComponent.ReadFromSimulation(DeltaTime,false)
68 Записывает в SimResource.SimulatedPositions[CacheFrame] значение GetRenderPositions(SimResource)
70 Вызывает SimResource.FinishFrame()
```

<a id="sym-78178"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::PrepareAnimationSequence

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 74 · function

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::PrepareAnimationSequence()
```

AST · строки 74–82

```
76 Объявляет — TObjectPtr<UAnimSequence> AnimationSequence = Properties->AnimationSequence;
77 Если (AnimationSequence)
79   Записывает в InterpolationTypeBackup значение AnimationSequence->Interpolation
80   Записывает в AnimationSequence->Interpolation значение EAnimInterpolationType::Step
```

<a id="sym-78179"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::RestoreAnimationSequence

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 84 · function

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::RestoreAnimationSequence()
```

AST · строки 84–91

```
86 Объявляет — TObjectPtr<UAnimSequence> AnimationSequence = Properties->AnimationSequence;
87 Если (AnimationSequence)
89   Записывает в AnimationSequence->Interpolation значение InterpolationTypeBackup
```

<a id="sym-78180"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::GetBoneTransforms

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 93 · function

```
TArray<FTransform> UE::Chaos::FleshGenerator::FLaunchSimsTask::GetBoneTransforms(USkeletalMeshComponent & InSkeletalComponent,int32 Frame) const
```

AST · строки 93–142

```
95 Объявляет — TArray<FTransform> ComponentSpaceTransforms;
97 Объявляет — const UAnimSequence* AnimationSequence = Properties->AnimationSequence;
98 Объявляет — const double Time = FMath::Clamp(AnimationSequence->GetSamplingFrameRate().AsSeconds(Frame), 0., (double)AnimationSequence->GetPlayLength());
99 Объявляет — FAnimExtractContext ExtractionContext(Time);
101 Объявляет — USkeletalMesh* SkeletalMesh = InSkeletalComponent.GetSkeletalMeshAsset();
102 Объявляет — FReferenceSkeleton* ReferenceSkeleton = &SkeletalMesh->GetRefSkeleton();
103 Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
104 Объявляет — const int32 NumBones = ReferenceSkeleton ? ReferenceSkeleton->GetNum() : 0;
106 Объявляет — TArray<uint16> BoneIndices;
107 Вызывает BoneIndices.SetNumUninitialized(NumBones)
108 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
110   Записывает в BoneIndices[Index] значение (uint16)Index
113 Объявляет — FBoneContainer BoneContainer;
114 Вызывает BoneContainer.SetUseRAWData(true)
115 Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(), *Skeleton)
117 Объявляет — FCompactPose OutPose;
118 Вызывает OutPose.SetBoneContainer(&BoneContainer)
119 Объявляет — FBlendedCurve OutCurve;
120 Вызывает OutCurve.InitFrom(BoneContainer)
121 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
123 Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
124 Вызывает AnimationSequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
126 Вызывает ComponentSpaceTransforms.SetNumUninitialized(NumBones)
127 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
129   Объявляет — const FCompactPoseBoneIndex CompactIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(Index));
130   Объявляет — const int32 ParentIndex = ReferenceSkeleton->GetParentIndex(Index);
131   Если (ComponentSpaceTransforms.IsValidIndex(ParentIndex) && ParentIndex < Index)
133     Записывает в ComponentSpaceTransforms[Index] значение AnimationPoseData.GetPose()[CompactIndex] * ComponentSpaceTransforms[ParentIndex]
135   Иначе
137     Записывает в ComponentSpaceTransforms[Index] значение ReferenceSkeleton->GetRefBonePose()[Index]
140 Возвращает ComponentSpaceTransforms
```

<a id="sym-78181"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::GetRenderPositions

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.cpp, строка 144 · function

```
TArray<FVector3f> UE::Chaos::FleshGenerator::FLaunchSimsTask::GetRenderPositions(FSimResource & SimResource) const
```

AST · строки 144–166

```
146 Вызывает check(SimResource.FleshComponent)
147 Вызывает check(SimResource.SkeletalComponent)
149 Вызывает SimResource.SkeletalComponent->RecreateRenderState_Concurrent()
151 Объявляет — TArray<FVector3f> Positions;
152 Объявляет — const UFleshDynamicAsset* DynamicCollection = SimResource.FleshComponent->GetDynamicCollection();
153 Объявляет — const UFleshAsset* RestCollection = SimResource.FleshComponent->GetRestCollection();
154 Объявляет — const USkeletalMesh* SkeletalMesh = SimResource.SkeletalComponent->GetSkeletalMeshAsset();
155 Если (RestCollection && DynamicCollection && SkeletalMesh)
157   Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = RestCollection->GetFleshCollection();
158   Объявляет — const TManagedArray<FVector3f>* RestVertices = RestCollection->FindPositions();
159   Объявляет — const TManagedArray<FVector3f>* SimulatedVertices = DynamicCollection->FindPositions();
160   Если (FleshCollection && RestVertices && SimulatedVertices)
162     Вызывает ChaosFlesh::BoundSurfacePositions(SkeletalMesh, FleshCollection.Get(), RestVertices, SimulatedVertices, Positions)
165 Возвращает Positions
```

<a id="sym-78182"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosFleshGeneratorSimulation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-78183"></a>

## UE::Chaos::FleshGenerator::TTaskRunner::TTaskRunner

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 30 · function

```
UE::Chaos::FleshGenerator::TTaskRunner::TTaskRunner(TUniquePtr<TaskType> InTask)
```

AST · строки 30–33

```
31 Инициализирует — : Task(MoveTemp(InTask))
32 Пустое тело функции.
```

<a id="sym-78184"></a>

## UE::Chaos::FleshGenerator::TTaskRunner::DoWork

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 35 · function

```
void UE::Chaos::FleshGenerator::TTaskRunner::DoWork()
```

AST · строки 35–41

```
37 Если (Task)
39   Вызывает Task->DoWork()
```

<a id="sym-78185"></a>

## UE::Chaos::FleshGenerator::TTaskRunner::CanAbandon

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 43 · function

```
bool UE::Chaos::FleshGenerator::TTaskRunner::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-78186"></a>

## UE::Chaos::FleshGenerator::TTaskRunner::GetStatId

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 48 · function

```
TStatId UE::Chaos::FleshGenerator::TTaskRunner::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TTaskRunner, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TTaskRunner, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-78187"></a>

## UE::Chaos::FleshGenerator::FSimResource::IsCancelled

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 68 · function

```
bool UE::Chaos::FleshGenerator::FSimResource::IsCancelled() const
```

AST · строки 68–71

```
70 Возвращает !bCancelled || bCancelled->load()
```

<a id="sym-78188"></a>

## UE::Chaos::FleshGenerator::FSimResource::FinishFrame

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 72 · function

```
void UE::Chaos::FleshGenerator::FSimResource::FinishFrame()
```

AST · строки 72–78

```
74 Если (NumSimulatedFrames)
76   Операция — ++(*NumSimulatedFrames)
```

<a id="sym-78189"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::FLaunchSimsTask

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 84 · prototype

```
UE::Chaos::FleshGenerator::FLaunchSimsTask::FLaunchSimsTask(TSharedPtr<FTaskResource> InTaskResource,TObjectPtr<UFleshGeneratorProperties> InProperties)
```

[Разбор связанной реализации](symbols-0079.md#sym-78175)

<a id="sym-78190"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::DoWork

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 86 · prototype

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::DoWork()
```

[Разбор связанной реализации](symbols-0079.md#sym-78176)

<a id="sym-78191"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::Simulate

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 97 · prototype

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::Simulate(FSimResource & SimResource,int32 AnimFrame,int32 CacheFrame) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78177)

<a id="sym-78192"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::PrepareAnimationSequence

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 98 · prototype

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::PrepareAnimationSequence()
```

[Разбор связанной реализации](symbols-0079.md#sym-78178)

<a id="sym-78193"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::RestoreAnimationSequence

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 99 · prototype

```
void UE::Chaos::FleshGenerator::FLaunchSimsTask::RestoreAnimationSequence()
```

[Разбор связанной реализации](symbols-0079.md#sym-78179)

<a id="sym-78194"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::GetBoneTransforms

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 100 · prototype

```
TArray<FTransform> UE::Chaos::FleshGenerator::FLaunchSimsTask::GetBoneTransforms(USkeletalMeshComponent & InSkeletalComponent,int32 Frame) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78180)

<a id="sym-78195"></a>

## UE::Chaos::FleshGenerator::FLaunchSimsTask::GetRenderPositions

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorSimulation.h, строка 101 · prototype

```
TArray<FVector3f> UE::Chaos::FleshGenerator::FLaunchSimsTask::GetRenderPositions(FSimResource & SimResource) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78181)

<a id="sym-78196"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosFleshGeneratorThreading)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-78197"></a>

## UE::Chaos::FleshGenerator::FTaskResource::AllocateSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.cpp, строка 21 · function

```
bool UE::Chaos::FleshGenerator::FTaskResource::AllocateSimResources_GameThread(TObjectPtr<UFleshGeneratorProperties> Properties,int32 Num)
```

AST · строки 21–78

```
23 Объявляет — UFleshAsset& Asset = *Properties->FleshAsset;
24 Если (!ensure(Num == 1))
24   Возвращает false
26 Записывает в World значение UWorld::CreateWorld(EWorldType::Editor, false)
27 Вызывает SimResources.SetNum(Num)
28 Цикл — for(int32 Index = 0; Index < Num; ++Index)
30   Записывает в SimResources[Index] значение TSharedPtr<FSimResource>(new FSimResource())
31   Объявляет — AActor* Owner = World->SpawnActor<AActor>();
33   Объявляет — UFleshGeneratorComponent* FleshComponent = NewObject<UFleshGeneratorComponent>(Owner);
34   Вызывает FleshComponent->SetRestCollection(&Asset)
35   Вызывает FleshComponent->RegisterComponentWithWorld(World)
37   Объявляет — USkeletalGeneratorComponent* SkeletalMeshComponent = NewObject<USkeletalGeneratorComponent>(Owner);
38   Вызывает SkeletalMeshComponent->SetSkeletalMesh(Asset.SkeletalMesh)
39   Вызывает SkeletalMeshComponent->RegisterComponentWithWorld(World)
41   Объявляет — UDeformableSolverComponent* DeformableSolver = NewObject<UDeformableSolverComponent>(Owner);
42   Вызывает FleshComponent->EnableSimulation(DeformableSolver)
43   Вызывает DeformableSolver->RegisterComponentWithWorld(World)
45   Объявляет — float TimeStepSize = (Properties->SolverTiming.FrameRate > 0) ? 1.0 / Properties->SolverTiming.FrameRate : 0;
46   Записывает в DeformableSolver->SolverTiming.FixTimeStep значение true
47   Записывает в DeformableSolver->SolverTiming.TimeStepSize значение TimeStepSize
48   Записывает в DeformableSolver->SolverTiming.NumSubSteps значение FMath::Max(0, Properties->SolverTiming.NumSubSteps)
49   Записывает в DeformableSolver->SolverTiming.NumSolverIterations значение FMath::Max(0, Properties->SolverTiming.NumIterations)
50   Записывает в DeformableSolver->SolverEvolution значение Properties->SolverEvolution
51   Записывает в DeformableSolver->SolverCollisions значение Properties->SolverCollisions
52   Записывает в DeformableSolver->SolverConstraints значение Properties->SolverConstraints
53   Записывает в DeformableSolver->SolverForces значение Properties->SolverForces
54   Записывает в DeformableSolver->SolverDebugging значение Properties->SolverDebugging
55   Вызывает DeformableSolver->BuildSimulationProxy()
58   Объявляет — constexpr int32 LODIndex = 0;
59   Вызывает SkeletalMeshComponent->SetForcedLOD(LODIndex + 1)
60   Вызывает SkeletalMeshComponent->UpdateLODStatus()
61   Вызывает SkeletalMeshComponent->RefreshBoneTransforms(nullptr)
63   Записывает в SkeletalMeshComponent->bRenderStatic значение false
64   Объявляет — constexpr bool bRecreateRenderStateImmediately = true;
65   Вызывает SkeletalMeshComponent->SetCPUSkinningEnabled(true, bRecreateRenderStateImmediately)
67   Объявляет — FSimResource& SimResource = *SimResources[Index];
68   Записывает в SimResource.FleshComponent значение TObjectPtr<UFleshGeneratorComponent>(FleshComponent)
69   Записывает в SimResource.SkeletalComponent значение TObjectPtr<USkeletalGeneratorComponent>(SkeletalMeshComponent)
70   Записывает в SimResource.SolverComponent значение TObjectPtr<UDeformableSolverComponent>(DeformableSolver)
72   Записывает в SimResource.SimulatedPositions значение TArrayView<TArray<FVector3f>>(SimulatedPositions)
73   Записывает в SimResource.NumSimulatedFrames значение &NumSimulatedFrames
74   Записывает в SimResource.bCancelled значение &bCancelled
77 Возвращает true
```

<a id="sym-78198"></a>

## UE::Chaos::FleshGenerator::FTaskResource::FreeSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.cpp, строка 80 · function

```
void UE::Chaos::FleshGenerator::FTaskResource::FreeSimResources_GameThread()
```

AST · строки 80–93

```
82 Если (Executer.IsValid())
84   Вызывает Executer->EnsureCompletion()
86 Перебор — for (TSharedPtr<FSimResource>& SimResource : SimResources)
88   Вызывает SimResource->FleshComponent->UnregisterComponent()
89   Вызывает SimResource->FleshComponent->DestroyComponent()
91 Вызывает SimResources.Empty()
92 Вызывает World->DestroyWorld(false)
```

<a id="sym-78199"></a>

## UE::Chaos::FleshGenerator::FTaskResource::FlushRendering

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.cpp, строка 95 · function

```
void UE::Chaos::FleshGenerator::FTaskResource::FlushRendering()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-78200"></a>

## UE::Chaos::FleshGenerator::FTaskResource::Cancel

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.cpp, строка 99 · function

```
void UE::Chaos::FleshGenerator::FTaskResource::Cancel()
```

AST · строки 99–103

```
101 Вызывает bCancelled.store(true)
102 Вызывает Executer->TryAbandonTask()
```

<a id="sym-78201"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosFleshGeneratorThreading,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-78202"></a>

## UE::Chaos::FleshGenerator::FTaskResource::AllocateSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.h, строка 43 · prototype

```
bool UE::Chaos::FleshGenerator::FTaskResource::AllocateSimResources_GameThread(TObjectPtr<UFleshGeneratorProperties> Properties,int32 Num)
```

[Разбор связанной реализации](symbols-0079.md#sym-78197)

<a id="sym-78203"></a>

## UE::Chaos::FleshGenerator::FTaskResource::FreeSimResources_GameThread

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.h, строка 44 · prototype

```
void UE::Chaos::FleshGenerator::FTaskResource::FreeSimResources_GameThread()
```

[Разбор связанной реализации](symbols-0079.md#sym-78198)

<a id="sym-78204"></a>

## UE::Chaos::FleshGenerator::FTaskResource::FlushRendering

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.h, строка 45 · prototype

```
void UE::Chaos::FleshGenerator::FTaskResource::FlushRendering()
```

[Разбор связанной реализации](symbols-0079.md#sym-78199)

<a id="sym-78205"></a>

## UE::Chaos::FleshGenerator::FTaskResource::Cancel

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorThreading.h, строка 46 · prototype

```
void UE::Chaos::FleshGenerator::FTaskResource::Cancel()
```

[Разбор связанной реализации](symbols-0079.md#sym-78200)

<a id="sym-78206"></a>

## UE::Chaos::FleshGenerator::Private::SpawnTab

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 21 · function

```
void UE::Chaos::FleshGenerator::Private::SpawnTab(UE::MLDeformer::FMLDeformerEditorToolkit & Toolkit)
```

AST · строки 21–63

```
23 Объявляет — TSharedPtr<SDockTab> Tab = Toolkit.GetAssociatedTabManager()->TryInvokeTab(FName(FChaosFleshGeneratorTabSummoner::TabID));
24 Если (!Tab.IsValid())
26   Завершает вызов без значения
29 Объявляет — TSharedRef<SWidget> TabContent = Tab->GetContent();
30 Если (TabContent == SNullWidget::NullWidget || TabContent->GetTypeAsString() != "SFleshGeneratorWidget")
32   Завершает вызов без значения
34 Объявляет — TSharedRef<SFleshGeneratorWidget> Widget = StaticCastSharedRef<SFleshGeneratorWidget>(Tab->GetContent());
35 Если (Widget == SNullWidget::NullWidget)
37   Завершает вызов без значения
40 Объявляет — TWeakObjectPtr<UFleshGeneratorProperties> Properties = Widget->GetProperties();
41 Если (!Properties.IsValid())
43   Завершает вызов без значения
46 Объявляет — using UE::MLDeformer::FMLDeformerEditorModel;
47 Если (FMLDeformerEditorModel* EditorModel = Toolkit.GetActiveModel())
49   Если (UMLDeformerModel* Model = EditorModel->GetModel())
51     Записывает в Properties->SkeletalMeshAsset значение Model->GetSkeletalMesh()
52     Записывает в Properties->AnimationSequence значение EditorModel->GetActiveTrainingInputAnimSequence()
53     Если (UMLDeformerGeomCacheModel* GeomCacheModel = Cast<UMLDeformerGeomCacheModel>(Model))
55       Объявляет — const UE::MLDeformer::FMLDeformerGeomCacheEditorModel* GeomCacheEditorModel = static_cast<const UE::MLDeformer::FMLDeformerGeomCacheEditorModel*>(EditorModel);
56       Если (UGeometryCache* GeomCache = GeomCacheEditorModel->GetActiveGeometryCache())
58         Записывает в Properties->SimulatedCache значение GeomCache
```

<a id="sym-78207"></a>

## UE::Chaos::FleshGenerator::CreateToolsMenuExtender

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 66 · function

```
TUniquePtr<FChaosFleshGeneratorToolsMenuExtender> UE::Chaos::FleshGenerator::CreateToolsMenuExtender()
```

AST · строки 66–69

```
68 Возвращает MakeUnique<FChaosFleshGeneratorToolsMenuExtender>()
```

<a id="sym-78208"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::FChaosFleshGeneratorTabSummoner

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 73 · function

```
UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::FChaosFleshGeneratorTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

AST · строки 73–80

```
74 Инициализирует — : FWorkflowTabFactory(TabID, InEditor)
76 Записывает в bIsSingleton значение true
77 Записывает в TabLabel значение LOCTEXT("ChaosFleshGenerator", "Chaos Flesh Generator")
78 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenu_Desc", "Chaos Flesh Generator")
79 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenu_ToolTip", "Show the Chaos Flesh Generator tab.")
```

<a id="sym-78209"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 82 · function

```
TSharedRef<SWidget> UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат SNew с аргументами SFleshGeneratorWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает SNew(SFleshGeneratorWidget)
```

<a id="sym-78210"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 87 · function

```
TSharedPtr<SToolTip> UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 87–94

```
89 Возвращает IDocumentation::Get()->CreateToolTip( LOCTEXT("ChaosFleshGeneratorWidgetTooltip", "Generate training data using chaos cloth solver."), NULL, TEXT("Shared/Editors/Persona"), TEXT("ChaosFleshGenerator_Window"))
```

<a id="sym-78211"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 96 · function

```
FMenuEntryParams UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

AST · строки 96–112

```
98 Объявляет — FMenuEntryParams Params;
99 Записывает в Params.DirectActions значение FUIAction( FExecuteAction::CreateLambda([&Toolkit]() { Private::SpawnTab(Toolkit); }), FCanExecuteAction::CreateLambda([]() { return true; }) )
109 Записывает в Params.LabelOverride значение LOCTEXT("ChaosFleshGenerator", "Chaos Flesh Generator")
110 Записывает в Params.ToolTipOverride значение LOCTEXT("ChaosFleshGeneratorMenuTooltip", "Generate training data using chaos cloth solver")
111 Возвращает Params
```

<a id="sym-78212"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry::__anonea856c940102

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 101 · function

```
UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry::__anonea856c940102()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&Toolkit]
102 Вызывает Private::SpawnTab(Toolkit)
```

<a id="sym-78213"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry::__anonea856c940202

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 105 · function

```
UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry::__anonea856c940202()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — []
106 Возвращает true
```

<a id="sym-78214"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.cpp, строка 114 · function

```
TSharedPtr<FWorkflowTabFactory> UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

AST · строки 114–117

```
116 Возвращает MakeShared<FChaosFleshGeneratorTabSummoner>(Toolkit)
```

<a id="sym-78215"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::FChaosFleshGeneratorTabSummoner

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 17 · prototype

```
UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::FChaosFleshGeneratorTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & InEditor)
```

[Разбор связанной реализации](symbols-0079.md#sym-78208)

<a id="sym-78216"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabBody

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78209)

<a id="sym-78217"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabToolTipWidget

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 19 · prototype

```
TSharedPtr<SToolTip> UE::Chaos::FleshGenerator::FChaosFleshGeneratorTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78210)

<a id="sym-78218"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::~FChaosFleshGeneratorToolsMenuExtender

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 26 · prototype

```
UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::~FChaosFleshGeneratorToolsMenuExtender()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78219"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 27 · prototype

```
FMenuEntryParams UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetMenuEntry(FMLDeformerEditorToolkit & Toolkit) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78211)

<a id="sym-78220"></a>

## UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetTabSummoner

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 28 · prototype

```
TSharedPtr<FWorkflowTabFactory> UE::Chaos::FleshGenerator::FChaosFleshGeneratorToolsMenuExtender::GetTabSummoner(const TSharedRef<FMLDeformerEditorToolkit> & Toolkit) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78214)

<a id="sym-78221"></a>

## UE::Chaos::FleshGenerator::CreateToolsMenuExtender

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/ChaosFleshGeneratorToolsMenuExtender.h, строка 31 · prototype

```
TUniquePtr<FChaosFleshGeneratorToolsMenuExtender> UE::Chaos::FleshGenerator::CreateToolsMenuExtender()
```

[Разбор связанной реализации](symbols-0079.md#sym-78207)

<a id="sym-78222"></a>

## UFleshGeneratorComponent::UFleshGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 11 · function

```
UFleshGeneratorComponent::UFleshGeneratorComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-78223"></a>

## UFleshGeneratorComponent::~UFleshGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 16 · prototype

```
UFleshGeneratorComponent::~UFleshGeneratorComponent()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78224"></a>

## UFleshGeneratorComponent::TickComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 18 · function

```
void UFleshGeneratorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

Передаёт управление UActorComponent::TickComponent с аргументами DeltaTime, TickType, ThisTickFunction. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает UActorComponent::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-78225"></a>

## UFleshGeneratorComponent::Pose

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 23 · function

```
void UFleshGeneratorComponent::Pose(USkeletalGeneratorComponent & InSkeletalComponent,const TArray<FTransform> & InComponentSpaceTransforms)
```

AST · строки 23–39

```
25 Если (!ensure(InComponentSpaceTransforms.Num() == InSkeletalComponent.GetComponentSpaceTransforms().Num()))
27   Завершает вызов без значения
29 Записывает в InSkeletalComponent.GetEditableComponentSpaceTransforms() значение InComponentSpaceTransforms
30 Вызывает InSkeletalComponent.FlipSpaceBuffer()
31 Вызывает InSkeletalComponent.FinalizeBoneTransform()
33 Вызывает InSkeletalComponent.UpdateBounds()
34 Если (IsInGameThread())
36   Вызывает InSkeletalComponent.MarkRenderTransformDirty()
37   Вызывает InSkeletalComponent.MarkRenderDynamicDataDirty()
```

<a id="sym-78226"></a>

## USkeletalGeneratorComponent::USkeletalGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 45 · function

```
USkeletalGeneratorComponent::USkeletalGeneratorComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–48

```
46 Инициализирует — : Super(ObjectInitializer)
47 Пустое тело функции.
```

<a id="sym-78227"></a>

## USkeletalGeneratorComponent::~USkeletalGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 50 · prototype

```
USkeletalGeneratorComponent::~USkeletalGeneratorComponent()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78228"></a>

## USkeletalGeneratorComponent::FlipSpaceBuffer

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.cpp, строка 52 · function

```
void USkeletalGeneratorComponent::FlipSpaceBuffer()
```

Выполняет присваивание bNeedToFlipSpaceBaseBuffers из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–56

```
54 Записывает в bNeedToFlipSpaceBaseBuffers значение true
```

<a id="sym-78229"></a>

## UFleshGeneratorComponent::UFleshGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 24 · prototype

```
UFleshGeneratorComponent::UFleshGeneratorComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0079.md#sym-78222)

<a id="sym-78230"></a>

## UFleshGeneratorComponent::~UFleshGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 25 · prototype

```
UFleshGeneratorComponent::~UFleshGeneratorComponent()
```

[Разбор связанной реализации](symbols-0079.md#sym-78223)

<a id="sym-78231"></a>

## UFleshGeneratorComponent::Pose

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 28 · prototype

```
void UFleshGeneratorComponent::Pose(USkeletalGeneratorComponent & InSkeletalComponent,const TArray<FTransform> & InComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-0079.md#sym-78225)

Комментарий исходника

```
Pose the cloth component using component space transforms.
```

<a id="sym-78232"></a>

## UFleshGeneratorComponent::TickComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 31 · prototype

```
void UFleshGeneratorComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0079.md#sym-78224)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-78233"></a>

## USkeletalGeneratorComponent::USkeletalGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 44 · prototype

```
USkeletalGeneratorComponent::USkeletalGeneratorComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0079.md#sym-78226)

<a id="sym-78234"></a>

## USkeletalGeneratorComponent::~USkeletalGeneratorComponent

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 45 · prototype

```
USkeletalGeneratorComponent::~USkeletalGeneratorComponent()
```

[Разбор связанной реализации](symbols-0079.md#sym-78227)

<a id="sym-78235"></a>

## USkeletalGeneratorComponent::FlipSpaceBuffer

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorComponent.h, строка 46 · prototype

```
void USkeletalGeneratorComponent::FlipSpaceBuffer()
```

[Разбор связанной реализации](symbols-0079.md#sym-78228)

<a id="sym-78236"></a>

## FFleshGeneratorSolverTimingGroup::GENERATED_USTRUCT_BODY

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/FleshGeneratorProperties.h, строка 19 · prototype

```
FFleshGeneratorSolverTimingGroup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-78237"></a>

## UE::Chaos::FleshGenerator::SFleshGeneratorWidget::Construct

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 24 · function

```
void UE::Chaos::FleshGenerator::SFleshGeneratorWidget::Construct(const FArguments & InArgs)
```

AST · строки 24–59

```
26 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Записывает в ChaosFleshGenerator значение MakeShared<FChaosFleshGenerator>()
29 Объявляет — FDetailsViewArgs Args;
30 Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
31 Вызывает DetailsView->SetObject(&ChaosFleshGenerator->GetProperties())
33 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ DetailsView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(300) [ SNew(SButton) .Text(FText::FromString("Start Generating")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() -> FReply { ChaosFleshGenerator->RequestAction(EFleshGeneratorActions::StartGenerate); return FReply::Handled(); }) ] ] ]
```

<a id="sym-78238"></a>

## UE::Chaos::FleshGenerator::SFleshGeneratorWidget::Construct::__anon70b990d80102

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 52 · function

```
FReply UE::Chaos::FleshGenerator::SFleshGeneratorWidget::Construct::__anon70b990d80102()
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [this]
53 Вызывает ChaosFleshGenerator->RequestAction(EFleshGeneratorActions::StartGenerate)
54 Возвращает FReply::Handled()
```

<a id="sym-78239"></a>

## UE::Chaos::FleshGenerator::SFleshGeneratorWidget::GetProperties

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 61 · function

```
TWeakObjectPtr<UFleshGeneratorProperties> UE::Chaos::FleshGenerator::SFleshGeneratorWidget::GetProperties() const
```

AST · строки 61–68

```
63 Если (ChaosFleshGenerator.IsValid())
65   Возвращает &ChaosFleshGenerator->GetProperties()
67 Возвращает nullptr
```

<a id="sym-78240"></a>

## UE::Chaos::FleshGenerator::FFleshGeneratorDetails::MakeInstance

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 70 · function

```
TSharedRef<IDetailCustomization> UE::Chaos::FleshGenerator::FFleshGeneratorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFleshGeneratorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает MakeShareable(new FFleshGeneratorDetails)
```

<a id="sym-78241"></a>

## UE::Chaos::FleshGenerator::Private::CreateOrLoad

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 78 · function

```
T * UE::Chaos::FleshGenerator::Private::CreateOrLoad(const FString & PackageName)
```

AST · строки 78–94

```
80 Объявляет — const FName AssetName(FPackageName::GetLongPackageAssetName(PackageName));
81 Если (UPackage* const Package = CreatePackage(*PackageName))
83   Вызывает LoadPackage(nullptr, *PackageName, LOAD_Quiet | LOAD_EditorOnly)
84   Объявляет — T* Asset = FindObject<T>(Package, *AssetName.ToString());
85   Если (!Asset)
87     Записывает в Asset значение NewObject<T>(Package, *AssetName.ToString(), RF_Public | RF_Standalone | RF_Transactional)
88     Вызывает Asset->MarkPackageDirty()
89     Вызывает FAssetRegistryModule::AssetCreated(Asset)
91   Возвращает Asset
93 Возвращает nullptr
```

<a id="sym-78242"></a>

## UE::Chaos::FleshGenerator::Private::NewGeometryCacheDialog

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 96 · function

```
TObjectPtr<UGeometryCache> UE::Chaos::FleshGenerator::Private::NewGeometryCacheDialog(const UObject * NamingAsset=nullptr)
```

AST · строки 96–125

```
98 Объявляет — FSaveAssetDialogConfig Config;
100 Если (NamingAsset)
102   Объявляет — const FString PackageName = NamingAsset->GetOutermost()->GetName();
103   Записывает в Config.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
104   Записывает в Config.DefaultAssetName значение FString::Printf(TEXT("GC_%s"), *NamingAsset->GetName())
106 Вызывает Config.AssetClassNames.Add(UGeometryCache::StaticClass()->GetClassPathName())
107 Записывает в Config.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
108 Записывает в Config.DialogTitleOverride значение LOCTEXT("ExportGeometryCacheDialogTitle", "Export Geometry Cache As")
111 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
113 Объявляет — FString NewPackageName;
114 Объявляет — FText OutError;
115 Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
117   Объявляет — const FString AssetPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(Config);
118   Если (AssetPath.IsEmpty())
120     Возвращает nullptr
122   Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(AssetPath)
124 Возвращает CreateOrLoad<UGeometryCache>(NewPackageName)
```

<a id="sym-78243"></a>

## UE::Chaos::FleshGenerator::Private::GetProperties

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 127 · function

```
TWeakObjectPtr<UFleshGeneratorProperties> UE::Chaos::FleshGenerator::Private::GetProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 127–139

```
129 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
130 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
131 Если (ObjectsBeingCustomized.IsEmpty())
133   Возвращает nullptr
135 Иначе
137   Возвращает Cast<UFleshGeneratorProperties>(ObjectsBeingCustomized[0])
```

<a id="sym-78244"></a>

## UE::Chaos::FleshGenerator::Private::AddGeometryCacheRowWithButton

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 141 · function

```
void UE::Chaos::FleshGenerator::Private::AddGeometryCacheRowWithButton(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & CategoryBuilder,const FName PropertyName)
```

AST · строки 141–176

```
143 Объявляет — TSharedPtr<IPropertyHandle> Property = DetailBuilder.GetProperty(PropertyName);
144 Вызывает DetailBuilder.HideProperty(Property)
145 Операция — CategoryBuilder.AddCustomRow(FText::FromName(PropertyName)) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ Property->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .MaxWidth(100) .VAlign(VAlign_Center) [ SNew(SButton) .Text(FText::FromString("New")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([Property, &DetailBuilder]() -> FReply { TWeakObjectPtr<UFleshGeneratorProperties> Properties = Private::GetProperties(DetailBuilder); const UObject* const NamingAsset = Properties.IsValid() ? Properties->SkeletalMeshAsset.Get() : nullptr; UGeometryCache* const NewGeometryCache = Private::NewGeometryCacheDialog(NamingAsset); Property->SetValue(NewGeometryCache); return FReply::Handled(); }) ] ]
```

<a id="sym-78245"></a>

## UE::Chaos::FleshGenerator::Private::AddGeometryCacheRowWithButton::__anon70b990d80202

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 167 · function

```
FReply UE::Chaos::FleshGenerator::Private::AddGeometryCacheRowWithButton::__anon70b990d80202()
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — [Property, &DetailBuilder]
168 Объявляет — TWeakObjectPtr<UFleshGeneratorProperties> Properties = Private::GetProperties(DetailBuilder);
169 Объявляет — const UObject* const NamingAsset = Properties.IsValid() ? Properties->SkeletalMeshAsset.Get() : nullptr;
170 Объявляет — UGeometryCache* const NewGeometryCache = Private::NewGeometryCacheDialog(NamingAsset);
171 Вызывает Property->SetValue(NewGeometryCache)
172 Возвращает FReply::Handled()
```

<a id="sym-78246"></a>

## UE::Chaos::FleshGenerator::FFleshGeneratorDetails::CustomizeDetails

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.cpp, строка 180 · function

```
void UE::Chaos::FleshGenerator::FFleshGeneratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 180–185

```
182 Объявляет — IDetailCategoryBuilder& InputCategory = DetailBuilder.EditCategory("Input");
183 Объявляет — IDetailCategoryBuilder& OutputCategory = DetailBuilder.EditCategory("Output");
184 Вызывает Private::AddGeometryCacheRowWithButton(DetailBuilder, OutputCategory, GET_MEMBER_NAME_CHECKED(UFleshGeneratorProperties, SimulatedCache))
```

<a id="sym-78247"></a>

## UE::Chaos::FleshGenerator::SFleshGeneratorWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.h, строка 16 · function

```
UE::Chaos::FleshGenerator::SFleshGeneratorWidget::SLATE_BEGIN_ARGS(SFleshGeneratorWidget)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-78248"></a>

## UE::Chaos::FleshGenerator::SFleshGeneratorWidget::Construct

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.h, строка 21 · prototype

```
void UE::Chaos::FleshGenerator::SFleshGeneratorWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0079.md#sym-78237)

<a id="sym-78249"></a>

## UE::Chaos::FleshGenerator::SFleshGeneratorWidget::GetProperties

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.h, строка 22 · prototype

```
TWeakObjectPtr<UFleshGeneratorProperties> UE::Chaos::FleshGenerator::SFleshGeneratorWidget::GetProperties() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78239)

<a id="sym-78250"></a>

## UE::Chaos::FleshGenerator::FFleshGeneratorDetails::MakeInstance

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.h, строка 32 · prototype

```
TSharedRef<IDetailCustomization> UE::Chaos::FleshGenerator::FFleshGeneratorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0079.md#sym-78240)

<a id="sym-78251"></a>

## UE::Chaos::FleshGenerator::FFleshGeneratorDetails::CustomizeDetails

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.h, строка 33 · prototype

```
void UE::Chaos::FleshGenerator::FFleshGeneratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0079.md#sym-78246)

<a id="sym-78252"></a>

## UE::Chaos::FleshGenerator::FFleshGeneratorDetails::GetProperties

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/Private/SFleshGeneratorWidget.h, строка 35 · prototype

```
TWeakObjectPtr<UFleshGeneratorProperties> UE::Chaos::FleshGenerator::FFleshGeneratorDetails::GetProperties(IDetailLayoutBuilder & DetailBuilder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-78253"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 17 · function

```
FString UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "MLD Skeleton with Weighted Quats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("MLD Skeleton with Weighted Quats")
```

<a id="sym-78254"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 22 · function

```
TArray<FOptimusCDIPinDefinition> UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPinDefinitions() const
```

AST · строки 22–31

```
24 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
25 Вызывает Defs.Add({"NumBones", "ReadNumBones", Optimus::DomainName::Vertex, "ReadNumVertices"})
26 Вызывает Defs.Add({"BoneMatrix", "ReadBoneMatrix", {{Optimus::DomainName::Vertex, "ReadNumVertices"}, {Optimus::DomainName::Bone, "ReadNumBones"}}})
27 Вызывает Defs.Add({"BoneWeight", "ReadBoneWeight", {{Optimus::DomainName::Vertex, "ReadNumVertices"}, {Optimus::DomainName::Bone, "ReadNumBones"}}})
28 Вызывает Defs.Add({"WeightedBoneMatrix", "ReadWeightedBoneMatrix", Optimus::DomainName::Vertex, "ReadNumVertices" })
29 Вызывает Defs.Add({"WeightedBoneQuat", "ReadWeightedBoneQuat", Optimus::DomainName::Vertex, "ReadNumVertices" })
30 Возвращает Defs
```

<a id="sym-78255"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 33 · function

```
TSubclassOf<UActorComponent> UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-78256"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 38 · function

```
void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 38–70

```
40 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
44 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumBones")) .AddReturnType(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
49 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
55 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadBoneWeight")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint) .AddParam(EShaderFundamentalType::Uint)
61 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWeightedBoneMatrix")) .AddReturnType(EShaderFundamentalType::Float, 3, 4) .AddParam(EShaderFundamentalType::Uint)
66 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWeightedBoneQuat")) .AddReturnType(EShaderFundamentalType::Float, 4) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-78257"></a>

## SHADER_PARAMETER

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 73 · function

```
FSkeletonWithQuatsDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 73–86

```
85 Вызывает InOutBuilder.AddNestedStruct<FSkeletonWithQuatsDataInterfaceParameters>(UID)
```

<a id="sym-78258"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPermutations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 88 · function

```
void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 88–94

```
90 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_DEFORMER_BONES"), 2)
91 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"), 2)
92 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_INDEX_UINT16"), 2)
93 Вызывает OutPermutationVector.AddPermutation(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"), 2)
```

<a id="sym-78259"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 98 · function

```
TCHAR const * UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderVirtualPath() const
```

AST · строки 98–101

```
100 Возвращает TemplateFilePath
```

<a id="sym-78260"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 103 · function

```
void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 103–106

```
105 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-78261"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetHLSL

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 108 · function

```
void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 108–118

```
110 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
115 Объявляет — FString TemplateFile;
116 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
117 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-78262"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 120 · function

```
UComputeDataProvider * UDeformerGraphSkeletonWithWeightedQuatsDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 120–125

```
122 Объявляет — UDeformerGraphSkeletonWithWeightedQuatsDataProvider* Provider = NewObject<UDeformerGraphSkeletonWithWeightedQuatsDataProvider>();
123 Записывает в Provider->SkinnedMesh значение Cast<USkinnedMeshComponent>(InBinding)
124 Возвращает Provider
```

<a id="sym-78263"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 127 · function

```
FComputeDataProviderRenderProxy * UDeformerGraphSkeletonWithWeightedQuatsDataProvider::GetRenderProxy()
```

AST · строки 127–130

```
129 Возвращает new UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy(SkinnedMesh)
```

<a id="sym-78264"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 134 · function

```
UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

AST · строки 134–142

```
136 Если (SkinnedMeshComponent && SkinnedMeshComponent->IsRegistered())
138   Записывает в SceneInterface значение SkinnedMeshComponent->GetScene()
139   Записывает в ComponentId значение SkinnedMeshComponent->GetPrimitiveSceneId()
141 Записывает в BoneRevisionNumber значение SkinnedMeshComponent != nullptr ? SkinnedMeshComponent->GetBoneTransformRevisionNumber() : 0
```

<a id="sym-78265"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 144 · function

```
bool UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 144–161

```
146 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
148   Возвращает false
150 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
151 Если (!SkeletalMeshObject)
153   Возвращает false
155 Если (SkeletalMeshObject->GetSkeletalMeshRenderData().LODRenderData[SkeletalMeshObject->GetLOD()].RenderSections.Num() != InValidationData.NumInvocations)
157   Возвращает false
160 Возвращает true
```

<a id="sym-78266"></a>

## UE::MLDeformer::FSkeletonWithQuatsDataInterfacePermutationIds::FSkeletonWithQuatsDataInterfacePermutationIds

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 170 · function

```
UE::MLDeformer::FSkeletonWithQuatsDataInterfacePermutationIds::FSkeletonWithQuatsDataInterfacePermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 170–192

```
173 Объявляет — static FString Name(TEXT("ENABLE_DEFORMER_BONES"));
174 Объявляет — static uint32 Hash = GetTypeHash(Name);
175 Записывает в EnableDeformerBones значение PermutationVector.GetPermutationBits(Name, Hash, 1)
178 Объявляет — static FString Name(TEXT("GPUSKIN_UNLIMITED_BONE_INFLUENCE"));
179 Объявляет — static uint32 Hash = GetTypeHash(Name);
180 Записывает в UnlimitedBoneInfluence значение PermutationVector.GetPermutationBits(Name, Hash, 1)
183 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_INDEX_UINT16"));
184 Объявляет — static uint32 Hash = GetTypeHash(Name);
185 Записывает в BoneIndexUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
188 Объявляет — static FString Name(TEXT("GPUSKIN_BONE_WEIGHTS_UINT16"));
189 Объявляет — static uint32 Hash = GetTypeHash(Name);
190 Записывает в BoneWeightsUint16 значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-78267"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherPermutations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 195 · function

```
void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 195–224

```
197 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
198 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
199 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
200 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
202 Объявляет — FSkeletonWithQuatsDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
203 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
205   Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData->RenderSections[InvocationIndex];
207   Объявляет — const bool bPreviousFrame = false;
208   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
210   Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
211   Вызывает check(WeightBuffer != nullptr)
212   Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
213   Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
214   Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
215   Объявляет — const bool bValidBones = (BoneBufferSRV != nullptr) && (SkinWeightBufferSRV != nullptr) && (!bUnlimitedBoneInfluences || InputWeightLookupStreamSRV != nullptr);
216   Объявляет — const bool bUse16BitBoneIndex = WeightBuffer->Use16BitBoneIndex();
217   Объявляет — const bool bUse16BitBoneWeights = WeightBuffer->Use16BitBoneWeight();
219   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bValidBones ? PermutationIds.EnableDeformerBones : 0)
220   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUnlimitedBoneInfluences ? PermutationIds.UnlimitedBoneInfluence : 0)
221   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneIndex ? PermutationIds.BoneIndexUint16 : 0)
222   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (bUse16BitBoneWeights ? PermutationIds.BoneWeightsUint16 : 0)
```

<a id="sym-78268"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 226 · function

```
void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 226–274

```
228 Объявляет — TArray<FQuat4f> RefToLocalQuats;
229 Вызывает CacheRefToLocalQuats(RefToLocalQuats)
231 Если (RefToLocalQuats.IsEmpty())
233   Завершает вызов без значения
236 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
237 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
238 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
239 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
240 Объявляет — const int32 NumSections = LodRenderData->RenderSections.Num();
242 Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
243 Объявляет — const int32 NumUniqueSections = bUnifiedBoneMap ? 1 : NumSections;
245 Вызывает PerSectionRefToLocalQuatsSRVs.SetNum(NumUniqueSections)
246 Вызывает PerSectionRefToLocalQuats.SetNum(NumUniqueSections)
248 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumUniqueSections; SectionIndex++)
250   Объявляет — TArray<FQuat4f> &SectionRefToLocalQuats = PerSectionRefToLocalQuats[SectionIndex];
251   Объявляет — FRDGBufferSRVRef &SectionRefToLocalQuatsSRV = PerSectionRefToLocalQuatsSRVs[SectionIndex];
252   Объявляет — const FSkelMeshRenderSection& Section = LodRenderData->RenderSections[SectionIndex];
253   Объявляет — const uint32 LocalNumBones = Section.BoneMap.Num();
255   Вызывает SectionRefToLocalQuats.SetNum(LocalNumBones)
256   Цикл — for (uint32 BoneIndex = 0; BoneIndex < LocalNumBones; BoneIndex++)
258     Объявляет — const FBoneIndexType RefToLocalIndex = Section.BoneMap[BoneIndex];
259     Вызывает check(RefToLocalQuats.IsValidIndex(RefToLocalIndex))
260     Записывает в SectionRefToLocalQuats[BoneIndex] значение RefToLocalQuats[RefToLocalIndex]
263   Если (LocalNumBones <= 0)
265     Записывает в SectionRefToLocalQuatsSRV значение GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(GWhiteVertexBufferWithRDG->Buffer), PF_A32B32G32R32F)
267   Иначе
269     Объявляет — FRDGBufferRef SectionRefToLocalQuatsBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(FQuat4f), LocalNumBones), TEXT("SectionRefToLocalQuats"));
270     Записывает в SectionRefToLocalQuatsSRV значение GraphBuilder.CreateSRV(SectionRefToLocalQuatsBuffer, PF_A32B32G32R32F)
271     Вызывает GraphBuilder.QueueBufferUpload(SectionRefToLocalQuatsBuffer, SectionRefToLocalQuats.GetData(), LocalNumBones * sizeof(FQuat4f))
```

<a id="sym-78269"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 276 · function

```
void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 276–310

```
278 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
279 Объявляет — const int32 LodIndex = SkeletalMeshObject->GetLOD();
280 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
281 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[LodIndex];
282 Объявляет — const bool bUnifiedBoneMap = SkeletalMeshRenderData.HasUnifiedBoneMap();
284 Объявляет — FRHIShaderResourceView* NullSRVBinding = GWhiteVertexBufferWithSRV->ShaderResourceViewRHI.GetReference();
286 Объявляет — FSkinWeightVertexBuffer const* WeightBuffer = LodRenderData->GetSkinWeightVertexBuffer();
287 Вызывает check(WeightBuffer != nullptr)
288 Объявляет — FRHIShaderResourceView* SkinWeightBufferSRV = WeightBuffer->GetDataVertexBuffer()->GetSRV();
289 Объявляет — const bool bUnlimitedBoneInfluences = WeightBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence;
290 Объявляет — FRHIShaderResourceView* InputWeightLookupStreamSRV = bUnlimitedBoneInfluences ? WeightBuffer->GetLookupVertexBuffer()->GetSRV() : nullptr;
292 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
293 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
295   Объявляет — const int32 BoneBufferIndex = bUnifiedBoneMap ? 0 : InvocationIndex;
297   Объявляет — const bool bPreviousFrame = false;
298   Объявляет — FRHIShaderResourceView* BoneBufferSRV = FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(SkeletalMeshObject, LodIndex, InvocationIndex, bPreviousFrame);
300   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
301   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
302   Записывает в Parameters.NumBoneInfluences значение WeightBuffer->GetMaxBoneInfluences()
303   Записывает в Parameters.InputWeightStride значение WeightBuffer->GetConstantInfluencesVertexStride()
304   Записывает в Parameters.InputWeightIndexSize значение WeightBuffer->GetBoneIndexByteSize() | (WeightBuffer->GetBoneWeightByteSize() << 8)
305   Записывает в Parameters.BoneMatrices значение BoneBufferSRV != nullptr ? BoneBufferSRV : NullSRVBinding
306   Записывает в Parameters.BoneQuats значение PerSectionRefToLocalQuatsSRVs.IsValidIndex(BoneBufferIndex) ? PerSectionRefToLocalQuatsSRVs[BoneBufferIndex] : nullptr
307   Записывает в Parameters.InputWeightStream значение SkinWeightBufferSRV != nullptr ? SkinWeightBufferSRV : NullSRVBinding
308   Записывает в Parameters.InputWeightLookupStream значение InputWeightLookupStreamSRV != nullptr ? InputWeightLookupStreamSRV : NullSRVBinding
```

<a id="sym-78270"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::CacheRefToLocalQuats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.cpp, строка 312 · function

```
void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::CacheRefToLocalQuats(TArray<FQuat4f> & OutRefToLocalQuats) const
```

AST · строки 312–331

```
314 Вызывает OutRefToLocalQuats.Reset()
315 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
316 Если (!SkeletalMeshObject || !SkeletalMeshObject->HaveValidDynamicData())
318   Завершает вызов без значения
321 Объявляет — TConstArrayView<FMatrix44f> RefToLocalMatrices = SkeletalMeshObject->GetReferenceToLocalMatrices();
322 Объявляет — const int32 NumQuats = RefToLocalMatrices.Num();
323 Вызывает OutRefToLocalQuats.SetNumUninitialized(NumQuats)
327 Цикл — for (int32 QuatIdx = 0; QuatIdx < NumQuats; ++QuatIdx)
329   Записывает в OutRefToLocalQuats[QuatIdx] значение RefToLocalMatrices[QuatIdx].GetMatrixWithoutScale().ToQuat()
```

<a id="sym-78271"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 27 · prototype

```
UE_API FString UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78253)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-78272"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 28 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78254)

<a id="sym-78273"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 29 · prototype

```
UE_API TSubclassOf<UActorComponent> UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78255)

<a id="sym-78274"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetClassName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 33 · function

```
TCHAR const * UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "MLDeformer_SkeletonWithQuats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("MLDeformer_SkeletonWithQuats")
```

<a id="sym-78275"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 34 · prototype

```
UE_API void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78256)

<a id="sym-78276"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 35 · prototype

```
UE_API void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-78277"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPermutations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 36 · prototype

```
UE_API void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78258)

<a id="sym-78278"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 37 · prototype

```
UE_API TCHAR const * UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78259)

<a id="sym-78279"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 38 · prototype

```
UE_API void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78260)

<a id="sym-78280"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetHLSL

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 39 · prototype

```
UE_API void UDeformerGraphSkeletonWithWeightedQuatsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78261)

<a id="sym-78281"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 40 · prototype

```
UE_API UComputeDataProvider * UDeformerGraphSkeletonWithWeightedQuatsDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78262)

<a id="sym-78282"></a>

## UDeformerGraphSkeletonWithWeightedQuatsDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 59 · prototype

```
UE_API FComputeDataProviderRenderProxy * UDeformerGraphSkeletonWithWeightedQuatsDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78263)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-78283"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 69 · prototype

```
UE_API UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy(USkinnedMeshComponent * SkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78264)

<a id="sym-78284"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 72 · prototype

```
UE_API bool UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78265)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-78285"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherPermutations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 73 · prototype

```
UE_API void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78267)

<a id="sym-78286"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 74 · prototype

```
UE_API void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0079.md#sym-78269)

<a id="sym-78287"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 75 · prototype

```
UE_API void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0079.md#sym-78268)

<a id="sym-78288"></a>

## UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::CacheRefToLocalQuats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/DeformerGraphDataInterfaceSkeletonWithQuats.h, строка 80 · prototype

```
void UE::MLDeformer::FDeformerGraphSkeletonWithWeightedQuatsDataProviderProxy::CacheRefToLocalQuats(TArray<FQuat4f> & OutRefToLocalQuats) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78270)

<a id="sym-78289"></a>

## UMLDeformerAsset::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerAsset.cpp, строка 12 · function

```
void UMLDeformerAsset::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 12–18

```
14 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMLDeformerAsset::Serialize) Archive.UsingCustomVersion(UE::MLDeformer::FMLDeformerObjectVersion::GUID)
17 Вызывает Super::Serialize(Archive)
```

<a id="sym-78290"></a>

## UMLDeformerAsset::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerAsset.cpp, строка 20 · function

```
void UMLDeformerAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 20–27

```
22 Вызывает Super::GetAssetRegistryTags(Context)
23 Если (Model)
25   Вызывает Model->GetAssetRegistryTags(Context)
```

<a id="sym-78291"></a>

## UMLDeformerComponent::UMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 25 · function

```
UMLDeformerComponent::UMLDeformerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–32

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в bTickInEditor значение true
29 Записывает в bAutoActivate значение true
30 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
31 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-78292"></a>

## UMLDeformerComponent::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 34 · function

```
void UMLDeformerComponent::Init()
```

AST · строки 34–61

```
36 Вызывает UnbindDelegates()
39 Если (!DeformerAsset)
41   Вызывает ReleaseModelInstance()
42   Завершает вызов без значения
46 Объявляет — UMLDeformerModel* Model = DeformerAsset->GetModel();
47 Если (Model)
49   Вызывает ReleaseModelInstance()
50   Записывает в ModelInstance значение Model->CreateModelInstance(this)
51   Вызывает ModelInstance->SetModel(Model)
52   Вызывает ModelInstance->Init(SkelMeshComponent)
53   Вызывает ModelInstance->PostMLDeformerComponentInit()
54   Вызывает BindDelegates()
56 Иначе
58   Вызывает ReleaseModelInstance()
59   Вызывает UE_LOGF(LogMLDeformer, Warning, "ML Deformer component on '%ls' has a deformer asset that has no ML model setup.", *GetOuter()->GetName())
```

<a id="sym-78293"></a>

## UMLDeformerComponent::SetupComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 63 · function

```
void UMLDeformerComponent::SetupComponent(UMLDeformerAsset * InDeformerAsset,USkeletalMeshComponent * InSkelMeshComponent)
```

AST с фрагментами · строки 63–112

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMLDeformerComponent::SetupComponent)
67 Вызывает RenderCommandFence.BeginFence()
68 Вызывает RenderCommandFence.Wait()
71 Если (SkelMeshComponent)
73   Вызывает RemoveTickPrerequisiteComponent(SkelMeshComponent)
77 Если (InSkelMeshComponent)
79   Вызывает AddTickPrerequisiteComponent(InSkelMeshComponent)
82 Вызывает UnbindDelegates()
84 Записывает в DeformerAsset значение InDeformerAsset
85 Записывает в SkelMeshComponent значение InSkelMeshComponent
88 Вызывает Init()
91 Если (!bSuppressMeshDeformerLogWarnings && DeformerAsset && ModelInstance && ModelInstance->GetModel() && SkelMeshComponent)
93   Объявляет — const FString DefaultGraph = ModelInstance->GetModel()->GetDefaultDeformerGraphAssetPath();
94   Если (!DefaultGraph.IsEmpty() && !SkelMeshComponent->HasMeshDeformer())
96     Вызывает UE_LOG(LogMLDeformer, Warning, TEXT("ML Deformer Asset '%s' used with skel mesh component '%s' on actor '%s' uses model type '%s', which requires a deformer graph (default='%s'). " \ "No Mesh Deformer has been set on the mesh or skel mesh component, so linear skinning will be used."), *DeformerAsset->GetName(), *SkelMeshComponent->GetName(), *SkelMeshComponent->GetOuter()->GetName(), *ModelInstance->GetModel()->GetDisplayName(), *ModelInstance->GetModel()->GetDefaultDeformerGraphAssetPath() )
109 Ветка препроцессора — #if WITH_EDITOR
110   Вызывает TickPerfCounter.Reset()
```

<a id="sym-78294"></a>

## UMLDeformerComponent::BindDelegates

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 114 · function

```
void UMLDeformerComponent::BindDelegates()
```

AST · строки 114–129

```
116 Объявляет — UMLDeformerModel* Model = DeformerAsset ? DeformerAsset->GetModel() : nullptr;
117 Если (Model && !ReinitModelInstanceDelegateHandle.IsValid())
119   Записывает в ReinitModelInstanceDelegateHandle значение Model->GetReinitModelInstanceDelegate().AddLambda( [this]() { Init(); })
125 Иначе
127   Записывает в ReinitModelInstanceDelegateHandle значение FDelegateHandle()
```

<a id="sym-78295"></a>

## UMLDeformerComponent::BindDelegates::__anon91d472d00102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 121 · function

```
UMLDeformerComponent::BindDelegates::__anon91d472d00102()
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [this]
122 Вызывает Init()
```

<a id="sym-78296"></a>

## UMLDeformerComponent::UnbindDelegates

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 131 · function

```
void UMLDeformerComponent::UnbindDelegates()
```

AST · строки 131–139

```
133 Объявляет — UMLDeformerModel* Model = DeformerAsset ? DeformerAsset->GetModel() : nullptr;
134 Если (Model && ReinitModelInstanceDelegateHandle.IsValid())
136   Вызывает Model->GetReinitModelInstanceDelegate().Remove(ReinitModelInstanceDelegateHandle)
137   Записывает в ReinitModelInstanceDelegateHandle значение FDelegateHandle()
```

<a id="sym-78297"></a>

## UMLDeformerComponent::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 141 · function

```
void UMLDeformerComponent::BeginDestroy()
```

AST · строки 141–146

```
143 Вызывает UnbindDelegates()
144 Вызывает ReleaseModelInstance()
145 Вызывает Super::BeginDestroy()
```

<a id="sym-78298"></a>

## UMLDeformerComponent::ReleaseModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 148 · function

```
void UMLDeformerComponent::ReleaseModelInstance()
```

AST · строки 148–155

```
150 Если (ModelInstance && IsValid(ModelInstance))
152   Вызывает ModelInstance->ConditionalBeginDestroy()
153   Записывает в ModelInstance значение nullptr
```

<a id="sym-78299"></a>

## UMLDeformerComponent::FindSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 157 · function

```
USkeletalMeshComponent * UMLDeformerComponent::FindSkeletalMeshComponent(const UMLDeformerAsset * const Asset) const
```

AST · строки 157–190

```
159 Объявляет — USkeletalMeshComponent* ResultingComponent = nullptr;
160 Если (Asset)
163   Объявляет — const UMLDeformerModel* Model = Asset ? Asset->GetModel() : nullptr;
164   Если (Model && Model->GetInputInfo() && Model->GetInputInfo()->GetSkeletalMesh().IsValid())
166     Объявляет — const FSoftObjectPath& ModelSkeletalMesh = Model->GetInputInfo()->GetSkeletalMesh();
169     Объявляет — TArray<USkeletalMeshComponent*> Components;
170     Объявляет — const AActor* Actor = Cast<AActor>(GetOuter());
171     Если (Actor)
173       Вызывает Actor->GetComponents<USkeletalMeshComponent>(Components)
176       Перебор — for (USkeletalMeshComponent* Component : Components)
178         Объявляет — const USkeletalMesh* ComponentSkeletalMesh = Component->GetSkeletalMeshAsset();
179         Если (FSoftObjectPath(ComponentSkeletalMesh) == ModelSkeletalMesh)
181           Записывает в ResultingComponent значение Component
182           Выходит из ближайшего цикла или switch — break;
189 Возвращает ResultingComponent
```

<a id="sym-78300"></a>

## UMLDeformerComponent::UpdateSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 192 · function

```
void UMLDeformerComponent::UpdateSkeletalMeshComponent()
```

AST · строки 192–196

```
194 Объявляет — USkeletalMeshComponent* Component = FindSkeletalMeshComponent(DeformerAsset.Get());
195 Вызывает SetupComponent(DeformerAsset, Component)
```

<a id="sym-78301"></a>

## UMLDeformerComponent::Activate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 198 · function

```
void UMLDeformerComponent::Activate(bool bReset)
```

AST · строки 198–202

```
200 Вызывает UpdateSkeletalMeshComponent()
201 Вызывает Super::Activate(bReset)
```

<a id="sym-78302"></a>

## UMLDeformerComponent::Deactivate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 204 · function

```
void UMLDeformerComponent::Deactivate()
```

AST · строки 204–213

```
206 Ветка препроцессора — #if WITH_EDITOR
207   Вызывает TickPerfCounter.Reset()
210 Вызывает UnbindDelegates()
211 Вызывает ReleaseModelInstance()
212 Вызывает Super::Deactivate()
```

<a id="sym-78303"></a>

## UMLDeformerComponent::GetFinalMLDeformerWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 216 · function

```
float UMLDeformerComponent::GetFinalMLDeformerWeight() const
```

AST · строки 216–224

```
218 Объявляет — float FinalWeight = Weight;
219 Если (GMLDeformerOverrideWeight >= 0.0f)
221   Записывает в FinalWeight значение FMath::Min(GMLDeformerOverrideWeight, 1.0f)
223 Возвращает FinalWeight
```

<a id="sym-78304"></a>

## UMLDeformerComponent::TickComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 226 · function

```
void UMLDeformerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST с фрагментами · строки 226–260

```
228 Ветка препроцессора — #if WITH_EDITOR
229   Вызывает TickPerfCounter.BeginSample()
231 Вызывает SCOPE_CYCLE_COUNTER(STAT_MLDeformerInference)
232 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
233 Если (TickType != ELevelTick::LEVELTICK_PauseTick)
235   Если (ModelInstance && ModelInstance->GetModel() && SkelMeshComponent && SkelMeshComponent->GetPredictedLODLevel() < ModelInstance->GetModel()->GetMaxNumLODs())
240     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UMLDeformerComponent::TickComponent) const
242     Объявляет — float ApplyWeight = GetFinalMLDeformerWeight();
243     Вызывает ModelInstance->Tick(DeltaTime, ApplyWeight)
245     Ветка препроцессора — #if WITH_EDITOR
248       Объявляет — UMLDeformerModel* Model = ModelInstance->GetModel();
249       Если (Model->IsMemUsageInvalidated())
251         Вызывает Model->UpdateMemoryUsage()
257 Ветка препроцессора — #if WITH_EDITOR
258   Вызывает TickPerfCounter.EndSample()
```

<a id="sym-78305"></a>

## UMLDeformerComponent::SetWeightInternal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 262 · function

```
void UMLDeformerComponent::SetWeightInternal(const float NormalizedWeightValue)
```

AST · строки 262–265

```
264 Записывает в Weight значение FMath::Clamp<float>(NormalizedWeightValue, 0.0f, 1.0f)
```

<a id="sym-78306"></a>

## UMLDeformerComponent::SetDeformerAssetInternal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 267 · function

```
void UMLDeformerComponent::SetDeformerAssetInternal(UMLDeformerAsset * const InDeformerAsset)
```

AST · строки 267–271

```
269 Объявляет — USkeletalMeshComponent* SkelMeshComp = FindSkeletalMeshComponent(InDeformerAsset);
270 Вызывает SetupComponent(InDeformerAsset, SkelMeshComp)
```

<a id="sym-78307"></a>

## UMLDeformerComponent::PreEditChange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 274 · function

```
void UMLDeformerComponent::PreEditChange(FProperty * Property)
```

AST · строки 274–280

```
276 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMLDeformerComponent, DeformerAsset))
278   Вызывает UnbindDelegates()
```

<a id="sym-78308"></a>

## UMLDeformerComponent::PostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponent.cpp, строка 282 · function

```
void UMLDeformerComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 282–294

```
284 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
285 Если (Property == nullptr)
287   Завершает вызов без значения
290 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMLDeformerComponent, DeformerAsset))
292   Вызывает SetDeformerAsset(DeformerAsset)
```

<a id="sym-78309"></a>

## UMLDeformerComponentSource::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.cpp, строка 21 · function

```
FText UMLDeformerComponentSource::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MLDeformerComponent", "ML Deformer Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("MLDeformerComponent", "ML Deformer Component")
```

<a id="sym-78310"></a>

## UMLDeformerComponentSource::GetComponentClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.cpp, строка 27 · function

```
TSubclassOf<UActorComponent> UMLDeformerComponentSource::GetComponentClass() const
```

Возвращает результат UMLDeformerComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UMLDeformerComponent::StaticClass()
```

<a id="sym-78311"></a>

## UMLDeformerComponentSource::GetExecutionDomains

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.cpp, строка 33 · function

```
TArray<FName> UMLDeformerComponentSource::GetExecutionDomains() const
```

AST · строки 33–36

```
35 Возвращает {Domains::Vertex}
```

<a id="sym-78312"></a>

## UMLDeformerComponentSource::GetLodIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.cpp, строка 39 · function

```
int32 UMLDeformerComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

AST · строки 39–46

```
41 Объявляет — const UMLDeformerComponent* DeformerComponent = Cast<UMLDeformerComponent>(InComponent);
42 Объявляет — const UMLDeformerModelInstance* ModelInstance = DeformerComponent ? DeformerComponent->GetModelInstance() : nullptr;
43 Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = ModelInstance ? ModelInstance->GetSkeletalMeshComponent() : nullptr;
44 Объявляет — const FSkeletalMeshObject* SkeletalMeshObject = SkeletalMeshComponent ? SkeletalMeshComponent->MeshObject : nullptr;
45 Возвращает SkeletalMeshObject ? SkeletalMeshObject->GetLOD() : 0
```

<a id="sym-78313"></a>

## UMLDeformerComponentSource::GetDefaultNumInvocations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.cpp, строка 49 · function

```
uint32 UMLDeformerComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

AST · строки 49–70

```
54 Объявляет — const USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(InComponent);
55 Если (!SkinnedMeshComponent)
57   Возвращает 0
60 Объявляет — const FSkeletalMeshObject* SkeletalMeshObject = SkinnedMeshComponent->MeshObject;
61 Если (!SkeletalMeshObject)
63   Возвращает 0
66 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
67 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[InLod];
69 Возвращает LodRenderData->RenderSections.Num()
```

<a id="sym-78314"></a>

## UMLDeformerComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.cpp, строка 73 · function

```
bool UMLDeformerComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutElementCounts) const
```

AST · строки 73–111

```
80 Если (InDomainName != Domains::Vertex)
82   Возвращает false
85 Объявляет — const UMLDeformerComponent* DeformerComponent = Cast<UMLDeformerComponent>(InComponent);
86 Если (!DeformerComponent)
88   Возвращает false
91 Объявляет — const UMLDeformerModelInstance* ModelInstance = DeformerComponent->GetModelInstance();
92 Если (!ModelInstance)
94   Возвращает false
97 Объявляет — const FSkeletalMeshObject* SkeletalMeshObject = ModelInstance->GetSkeletalMeshComponent()->MeshObject;
98 Если (!SkeletalMeshObject)
100   Возвращает false
102 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
103 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[InLodIndex];
105 Вызывает OutElementCounts.Reset(LodRenderData->RenderSections.Num())
106 Перебор — for (FSkelMeshRenderSection const& RenderSection: LodRenderData->RenderSections)
108   Вызывает OutElementCounts.Add(RenderSection.NumVertices)
110 Возвращает true
```

<a id="sym-78315"></a>

## UMLDeformerComponentSource::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 22 · prototype

```
FText UMLDeformerComponentSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78309)

Комментарий исходника

```
UOptimusComponentSource implementations
```

<a id="sym-78316"></a>

## UMLDeformerComponentSource::GetBindingName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 23 · function

```
FName UMLDeformerComponentSource::GetBindingName() const
```

Возвращает результат FName с аргументами "MLDeformer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FName("MLDeformer")
```

<a id="sym-78317"></a>

## UMLDeformerComponentSource::GetComponentClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 24 · prototype

```
TSubclassOf<UActorComponent> UMLDeformerComponentSource::GetComponentClass() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78310)

<a id="sym-78318"></a>

## UMLDeformerComponentSource::GetExecutionDomains

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 25 · prototype

```
TArray<FName> UMLDeformerComponentSource::GetExecutionDomains() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78311)

<a id="sym-78319"></a>

## UMLDeformerComponentSource::GetLodIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 26 · prototype

```
int32 UMLDeformerComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78312)

<a id="sym-78320"></a>

## UMLDeformerComponentSource::GetDefaultNumInvocations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 27 · prototype

```
uint32 UMLDeformerComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78313)

<a id="sym-78321"></a>

## UMLDeformerComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerComponentSource.h, строка 28 · prototype

```
bool UMLDeformerComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutElementCounts) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78314)

<a id="sym-78322"></a>

## UE::MLDeformer::GetGeomCacheErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 21 · function

```
FText UE::MLDeformer::GetGeomCacheErrorText(USkeletalMesh * InSkeletalMesh,UGeometryCache * InGeomCache)
```

AST · строки 21–70

```
23 Объявляет — FText Result;
24 Если (InGeomCache)
26   Объявляет — FString ErrorString;
29   Объявляет — TArray<FGeometryCacheMeshData> MeshData;
30   Вызывает InGeomCache->GetMeshDataAtTime(0.0f, MeshData)
31   Если (MeshData.Num() == 0)
33     Записывает в ErrorString значение FText(LOCTEXT("TargetMeshNoMeshData", "No geometry data is present.")).ToString()
35   Иначе
37     Если (MeshData[0].ImportedVertexNumbers.Num() == 0)
39       Записывает в ErrorString значение FText(LOCTEXT("TargetMeshNoImportedVertexNumbers", "Please import Geometry Cache with option 'Store Imported Vertex Numbers' enabled!")).ToString()
44   Если (InGeomCache->Tracks.Num() == 1 && InGeomCache->Tracks[0]->GetName() == TEXT("Flattened_Track"))
46     Объявляет — int32 NumSkelMeshes = 0;
47     Если (InSkeletalMesh)
49       Если (const FMeshDescription* MeshDescription = InSkeletalMesh->GetMeshDescription(0))
51         Объявляет — const FSkeletalMeshConstAttributes Attributes(*MeshDescription);
52         Записывает в NumSkelMeshes значение Attributes.GetNumSourceGeometryParts()
56     Если (NumSkelMeshes > 1)
58       Если (!ErrorString.IsEmpty())
60         Обновляет ErrorString операцией += с TEXT("\n\n")
62       Обновляет ErrorString операцией += с FText(LOCTEXT("TargetMeshFlattened", "Please import Geometry Cache with option 'Flatten Tracks' disabled!")).ToString()
66   Записывает в Result значение FText::FromString(ErrorString)
69 Возвращает Result
```

<a id="sym-78323"></a>

## UE::MLDeformer::GetGeomCacheMeshMappingErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 72 · function

```
FText UE::MLDeformer::GetGeomCacheMeshMappingErrorText(USkeletalMesh * InSkelMesh,UGeometryCache * InGeomCache)
```

AST · строки 72–122

```
74 Объявляет — FText Result;
75 Если (InGeomCache && InSkelMesh)
78   Объявляет — TArray<FMLDeformerGeomCacheMeshMapping> MeshMappings;
79   Объявляет — TArray<FString> FailedNames;
80   Объявляет — TArray<FString> VertexMisMatchNames;
81   Объявляет — const bool bSuppressLogMessages = true;
82   Вызывает GenerateGeomCacheMeshMappings(InSkelMesh, InGeomCache, MeshMappings, FailedNames, VertexMisMatchNames, bSuppressLogMessages)
85   Объявляет — FString ErrorString;
86   Если (!FailedNames.IsEmpty())
88     Объявляет — const FText ErrorText = LOCTEXT("FailedMappingNames", "No SkelMesh meshes found for GeomCache tracks:\n\n");
89     Обновляет ErrorString операцией += с ErrorText.ToString()
90     Цикл — for (int32 Index = 0; Index < FailedNames.Num(); ++Index)
92       Обновляет ErrorString операцией += с "\t\t" + FailedNames[Index]
93       Если (Index < FailedNames.Num() - 1)
95         Обновляет ErrorString операцией += с TEXT("\n")
100   Если (VertexMisMatchNames.Num() > 0)
102     Если (!FailedNames.IsEmpty())
104       Обновляет ErrorString операцией += с "\n\n"
106     Объявляет — const FText ErrorText = LOCTEXT("FailedMappingVertexMisMatch", "Mismatching vertex counts for:\n\n");
107     Обновляет ErrorString операцией += с ErrorText.ToString()
108     Цикл — for (int32 Index = 0; Index < VertexMisMatchNames.Num(); ++Index)
110       Обновляет ErrorString операцией += с "\t\t" + VertexMisMatchNames[Index]
111       Если (Index < VertexMisMatchNames.Num() - 1)
113         Обновляет ErrorString операцией += с TEXT("\n")
118   Записывает в Result значение FText::FromString(ErrorString)
121 Возвращает Result
```

<a id="sym-78324"></a>

## UE::MLDeformer::IsPotentialMatch

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 126 · function

```
bool UE::MLDeformer::IsPotentialMatch(const FString & TrackName,const FString & MeshName)
```

AST · строки 126–129

```
128 Возвращает (TrackName.Find(MeshName) == 0)
```

<a id="sym-78325"></a>

## UE::MLDeformer::GenerateGeomCacheMeshMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 131 · function

```
void UE::MLDeformer::GenerateGeomCacheMeshMappings(USkeletalMesh * SkelMesh,UGeometryCache * GeomCache,TArray<FMLDeformerGeomCacheMeshMapping> & OutMeshMappings,TArray<FString> & OutFailedImportedMeshNames,TArray<FString> & OutVertexMisMatchNames,bool bSuppressLog)
```

AST · строки 131–292

```
133 Вызывает OutMeshMappings.Empty()
134 Вызывает OutFailedImportedMeshNames.Empty()
135 Вызывает OutVertexMisMatchNames.Empty()
136 Если (SkelMesh == nullptr || GeomCache == nullptr)
138   Завершает вызов без значения
141 Если (!SkelMesh->GetImportedModel()->LODModels.IsValidIndex(0))
143   Завершает вызов без значения
146 Объявляет — const FSkeletalMeshLODModel& LODModel = SkelMesh->GetImportedModel()->LODModels[0];
150 Объявляет — const FMeshDescription* MeshDescription = SkelMesh->GetMeshDescription(0);
151 Если (!MeshDescription || MeshDescription->IsEmpty())
153   Завершает вызов без значения
156 Объявляет — FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
157 Если (!MeshAttributes.HasSourceGeometryParts())
159   Завершает вызов без значения
163 Цикл — for (int32 TrackIndex = 0; TrackIndex < GeomCache->Tracks.Num(); ++TrackIndex)
165   Объявляет — UGeometryCacheTrack* Track = GeomCache->Tracks[TrackIndex];
166   Вызывает OutVertexMisMatchNames.Add(Track->GetName())
170 Объявляет — const float SampleTime = 0.0f;
172 Объявляет — const int32 NumSourceGeoParts = MeshAttributes.GetNumSourceGeometryParts();
173 Объявляет — const FSkeletalMeshAttributes::FSourceGeometryPartNameConstRef GeoPartNames = MeshAttributes.GetSourceGeometryPartNames();
174 Объявляет — const FSkeletalMeshAttributes::FSourceGeometryPartVertexOffsetAndCountConstRef GeoPartOffsetAndCounts = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
176 Объявляет — const bool bIsSoloMesh = (GeomCache->Tracks.Num() == 1 && NumSourceGeoParts == 1);
177 Цикл — for (int32 TrackIndex = 0; TrackIndex < GeomCache->Tracks.Num(); ++TrackIndex)
180   Объявляет — UGeometryCacheTrack* Track = GeomCache->Tracks[TrackIndex];
182   Объявляет — bool bFoundMatch = false;
183   Цикл — for (int32 GeoPartIndex = 0; GeoPartIndex < NumSourceGeoParts; ++GeoPartIndex)
185     Объявляет — const FSourceGeometryPartID GeoPartID(GeoPartIndex);
186     Объявляет — FString SkelMeshName = GeoPartNames[GeoPartID].ToString();
188     Если (Track && (IsPotentialMatch(Track->GetName(), SkelMeshName) || bIsSoloMesh))
192       Объявляет — FGeometryCacheMeshData GeomCacheMeshData;
193       Если (!Track->GetMeshDataAtTime(SampleTime, GeomCacheMeshData))
195         Переходит к следующей итерации — continue;
199       Если (GeomCacheMeshData.ImportedVertexNumbers.IsEmpty())
201         Переходит к следующей итерации — continue;
205       Объявляет — int32 NumGeomMeshVerts = 0;
206       Цикл — for (int32 GeomVertIndex = 0; GeomVertIndex < GeomCacheMeshData.ImportedVertexNumbers.Num(); ++GeomVertIndex)
208         Записывает в NumGeomMeshVerts значение FMath::Max(NumGeomMeshVerts, (int32)GeomCacheMeshData.ImportedVertexNumbers[GeomVertIndex])
210       Обновляет NumGeomMeshVerts операцией += с 1
213       Объявляет — TArrayView<const int32> GeoPartInfo = GeoPartOffsetAndCounts.Get(GeoPartIndex);
214       Объявляет — const int32 StartImportedVertex = GeoPartInfo[0];
215       Объявляет — const int32 NumSkelMeshVerts = GeoPartInfo[1];
216       Если (NumSkelMeshVerts != NumGeomMeshVerts)
218         Переходит к следующей итерации — continue;
222       Вызывает OutVertexMisMatchNames.Remove(Track->GetName())
225       Вызывает OutMeshMappings.AddDefaulted()
226       Объявляет — UE::MLDeformer::FMLDeformerGeomCacheMeshMapping& Mapping = OutMeshMappings.Last();
227       Записывает в Mapping.MeshIndex значение GeoPartIndex
228       Записывает в Mapping.TrackIndex значение TrackIndex
229       Вызывает Mapping.SkelMeshToTrackVertexMap.AddUninitialized(NumSkelMeshVerts)
230       Вызывает Mapping.ImportedVertexToRenderVertexMap.AddUninitialized(NumSkelMeshVerts)
233       Объявляет — const int32 BatchSize = 100;
234       Объявляет — const int32 NumBatches = (NumSkelMeshVerts / BatchSize) + 1;
235       Вызывает ParallelFor(NumBatches, [&](int32 BatchIndex) { const int32 StartVertex = BatchIndex * BatchSize; if (StartVertex >= NumSkelMeshVerts) { return; } const int32 NumVertsInBatch = (StartVertex + BatchSize) < NumSkelMeshVerts ? BatchSize : FMath::Max(NumSkelMeshVerts - StartVertex, 0); for (int32 VertexIndex = StartVertex; VertexIndex < StartVertex + NumVertsInBatch; ++VertexIndex) { // Find the first vertex with the same dcc vertex in the geom cache mesh. // When there are multiple vertices with the same vertex number here, they are duplicates with different normals or uvs etc. // However they all share the same vertex position, so we can just find the first hit, as we only need the position later on. const int32 GeomCacheVertexIndex = GeomCacheMeshData.ImportedVertexNumbers.Find(VertexIndex); Mapping.SkelMeshToTrackVertexMap[VertexIndex] = GeomCacheVertexIndex; // Map the source asset vertex number to a render vertex. This is the first duplicate of that vertex. const int32 RenderVertexIndex = LODModel.MeshToImportVertexMap.Find(StartImportedVertex + VertexIndex); Mapping.ImportedVertexToRenderVertexMap[VertexIndex] = RenderVertexIndex; } })
259       Цикл — for (int32 VertexIndex = 0; VertexIndex < NumSkelMeshVerts; ++VertexIndex)
261         Объявляет — const int32 RenderVertexIndex = Mapping.ImportedVertexToRenderVertexMap[VertexIndex];
263         Объявляет — int32 SectionIndex = INDEX_NONE;
264         Объявляет — int32 SectionVertexIndex = INDEX_NONE;
265         Вызывает LODModel.GetSectionFromVertexIndex(RenderVertexIndex, SectionIndex, SectionVertexIndex)
266         Если (SectionIndex != INDEX_NONE && SectionVertexIndex != INDEX_NONE)
268           Объявляет — const int32 MaterialIndex = LODModel.Sections[SectionIndex].MaterialIndex;
269           Вызывает Mapping.MaterialIndices.AddUnique(MaterialIndex)
274       Записывает в bFoundMatch значение true
275       Если (!bSuppressLog)
277         Вызывает UE_LOGF(LogMLDeformer, Verbose, "Mapped geom cache track '%ls' to SkelMesh submesh '%ls'", *Track->GetName(), *SkelMeshName)
279       Выходит из ближайшего цикла или switch — break;
283   Если (Track && !bFoundMatch)
285     Вызывает OutFailedImportedMeshNames.Add(Track->GetName())
286     Если (!bSuppressLog)
288       Вызывает UE_LOGF(LogMLDeformer, Warning, "Geometry cache '%ls' cannot be matched with a mesh inside the Skeletal Mesh.", *Track->GetName())
```

<a id="sym-78326"></a>

## UE::MLDeformer::GenerateGeomCacheMeshMappings::__anon0b000dac0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 236 · function

```
UE::MLDeformer::GenerateGeomCacheMeshMappings::__anon0b000dac0102(int32 BatchIndex)
```

Лямбда AST · строки 236–256

```
235 Захват лямбды — [&]
237 Объявляет — const int32 StartVertex = BatchIndex * BatchSize;
238 Если (StartVertex >= NumSkelMeshVerts)
240   Завершает вызов без значения
243 Объявляет — const int32 NumVertsInBatch = (StartVertex + BatchSize) < NumSkelMeshVerts ? BatchSize : FMath::Max(NumSkelMeshVerts - StartVertex, 0);
244 Цикл — for (int32 VertexIndex = StartVertex; VertexIndex < StartVertex + NumVertsInBatch; ++VertexIndex)
249   Объявляет — const int32 GeomCacheVertexIndex = GeomCacheMeshData.ImportedVertexNumbers.Find(VertexIndex);
250   Записывает в Mapping.SkelMeshToTrackVertexMap[VertexIndex] значение GeomCacheVertexIndex
253   Объявляет — const int32 RenderVertexIndex = LODModel.MeshToImportVertexMap.Find(StartImportedVertex + VertexIndex);
254   Записывает в Mapping.ImportedVertexToRenderVertexMap[VertexIndex] значение RenderVertexIndex
```

<a id="sym-78327"></a>

## UE::MLDeformer::SampleGeomCachePositionsAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 294 · function

```
void UE::MLDeformer::SampleGeomCachePositionsAtFrame(int32 InLODIndex,int32 FrameIndex,const TArray<UE::MLDeformer::FMLDeformerGeomCacheMeshMapping> & InMeshMappings,const USkeletalMesh * InSkelMesh,const UGeometryCache * InGeometryCache,const FTransform & InAlignmentTransform,TArray<FVector3f> & OutPositions)
```

AST · строки 294–353

```
303 Если (InGeometryCache == nullptr)
305   Завершает вызов без значения
308 Если (!ensure(InSkelMesh != nullptr))
310   Завершает вызов без значения
313 Объявляет — const FMeshDescription* MeshDescription = InSkelMesh->GetMeshDescription(InLODIndex);
314 Если (!ensure(MeshDescription))
316   Завершает вызов без значения
319 Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
320 Объявляет — const FSkeletalMeshAttributes::FSourceGeometryPartVertexOffsetAndCountConstRef GeoPartOffsetAndCounts = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts();
322 Объявляет — const uint32 NumVertices = MeshDescription->Vertices().Num();
323 Вызывает OutPositions.Reset(NumVertices)
324 Вызывает OutPositions.AddZeroed(NumVertices)
327 Цикл — for (int32 MeshMappingIndex = 0; MeshMappingIndex < InMeshMappings.Num(); ++MeshMappingIndex)
329   Объявляет — const UE::MLDeformer::FMLDeformerGeomCacheMeshMapping& MeshMapping = InMeshMappings[MeshMappingIndex];
330   Объявляет — TArrayView<const int32> GeoPartInfo = GeoPartOffsetAndCounts.Get(MeshMapping.MeshIndex);
331   Объявляет — const int32 StartImportedVertex = GeoPartInfo[0];
332   Объявляет — const int32 NumImportedVertices = GeoPartInfo[1];
334   Объявляет — UGeometryCacheTrack* Track = InGeometryCache->Tracks[MeshMapping.TrackIndex];
336   Объявляет — FGeometryCacheMeshData GeomCacheMeshData;
337   Если (!Track->GetMeshDataAtSampleIndex(FrameIndex, GeomCacheMeshData))
339     Переходит к следующей итерации — continue;
342   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumImportedVertices; ++VertexIndex)
344     Объявляет — const int32 SkinnedVertexIndex = StartImportedVertex + VertexIndex;
345     Объявляет — const int32 GeomCacheVertexIndex = MeshMapping.SkelMeshToTrackVertexMap[VertexIndex];
346     Если (GeomCacheVertexIndex != INDEX_NONE && GeomCacheMeshData.Positions.IsValidIndex(GeomCacheVertexIndex))
348       Объявляет — const FVector3f GeomCacheVertexPos = (FVector3f)InAlignmentTransform.TransformPosition((FVector)GeomCacheMeshData.Positions[GeomCacheVertexIndex]);
349       Записывает в OutPositions[SkinnedVertexIndex] значение GeomCacheVertexPos
```

<a id="sym-78328"></a>

## UE::MLDeformer::ExtractNumImportedGeomCacheVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 355 · function

```
int32 UE::MLDeformer::ExtractNumImportedGeomCacheVertices(UGeometryCache * GeometryCache)
```

AST · строки 355–385

```
357 Если (GeometryCache == nullptr)
359   Возвращает 0
362 Объявляет — int32 NumGeomCacheImportedVerts = 0;
365 Объявляет — TArray<FGeometryCacheMeshData> MeshDatas;
366 Вызывает GeometryCache->GetMeshDataAtTime(0.0f, MeshDatas)
367 Перебор — for (const FGeometryCacheMeshData& MeshData : MeshDatas)
369   Объявляет — const TArray<uint32>& ImportedVertexNumbers = MeshData.ImportedVertexNumbers;
370   Если (ImportedVertexNumbers.Num() > 0)
373     Объявляет — int32 MaxIndex = -1;
374     Цикл — for (int32 Index = 0; Index < ImportedVertexNumbers.Num(); ++Index)
376       Записывает в MaxIndex значение FMath::Max(static_cast<int32>(ImportedVertexNumbers[Index]), MaxIndex)
378     Вызывает check(MaxIndex > -1)
380     Обновляет NumGeomCacheImportedVerts операцией += с MaxIndex + 1
384 Возвращает NumGeomCacheImportedVerts
```

<a id="sym-78329"></a>

## UE::MLDeformer::GetGeomCacheAnimSequenceErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheHelpers.cpp, строка 387 · function

```
FText UE::MLDeformer::GetGeomCacheAnimSequenceErrorText(const UGeometryCache * InGeomCache,const UAnimSequence * InAnimSequence)
```

AST · строки 387–438

```
389 Объявляет — FText Result;
391 Если (InAnimSequence && InGeomCache)
393   Объявляет — const int32 NumGeomCacheFrames = InGeomCache->GetEndFrame() - InGeomCache->GetStartFrame() + 1;
394   Объявляет — const int32 NumAnimSeqFrames = InAnimSequence->GetNumberOfSampledKeys();
395   Объявляет — const float AnimSeqDuration = InAnimSequence->GetPlayLength();
396   Объявляет — const float GeomCacheDuration = InGeomCache->CalculateDuration();
398   Если (NumGeomCacheFrames != NumAnimSeqFrames)
400     Записывает в Result значение FText::Format( LOCTEXT("AnimSeqNumFramesMismatch", "Anim sequence has {0} frames, while the geometry cache has {1} frames."), FText::AsNumber(NumAnimSeqFrames), FText::AsNumber(NumGeomCacheFrames))
406   Если (FMath::Abs(AnimSeqDuration - GeomCacheDuration) > 0.001f)
408     Объявляет — FNumberFormattingOptions Options;
409     Вызывает Options.SetUseGrouping(false)
410     Вызывает Options.SetMaximumFractionalDigits(3)
412     Записывает в Result значение FText::Format( LOCTEXT("AnimSeqDurationMismatch", "{0}{1}Anim sequence duration ({2} secs) doesn't match the geometry cache's duration ({3} secs)."), Result, !Result.IsEmpty() ? FText::FromString("\n\n") : FText::GetEmpty(), FText::AsNumber(AnimSeqDuration, &Options), FText::AsNumber(GeomCacheDuration, &Options))
420   Объявляет — const double AnimSequenceFrameRate = InAnimSequence->GetSamplingFrameRate().AsDecimal();
421   Объявляет — const double GeomCacheFrameRate = static_cast<double>(NumGeomCacheFrames - 1) / GeomCacheDuration;
422   Если (FMath::Abs(GeomCacheFrameRate - AnimSequenceFrameRate) > KINDA_SMALL_NUMBER)
424     Объявляет — FNumberFormattingOptions Options;
425     Вызывает Options.SetUseGrouping(false)
426     Вызывает Options.SetMaximumFractionalDigits(2)
428     Записывает в Result значение FText::Format( LOCTEXT("FPSMismatch", "{0}{1}Anim sequence frame rate of {2} doesn't match the geometry cache's frame rate of {3}."), Result, !Result.IsEmpty() ? FText::FromString("\n\n") : FText::GetEmpty(), FText::AsNumber(AnimSequenceFrameRate, &Options), FText::AsNumber(GeomCacheFrameRate, &Options))
437 Возвращает Result
```

<a id="sym-78330"></a>

## UMLDeformerGeomCacheModel::PostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 19 · function

```
void UMLDeformerGeomCacheModel::PostLoad()
```

AST · строки 19–41

```
21 Вызывает Super::PostLoad()
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Если (!AnimSequence_DEPRECATED.IsNull() || !GeometryCache_DEPRECATED.IsNull())
28     Вызывает check(TrainingInputAnims.IsEmpty())
31     Вызывает TrainingInputAnims.AddDefaulted()
32     Объявляет — FMLDeformerGeomCacheTrainingInputAnim& AnimEntry = TrainingInputAnims.Last();
33     Вызывает AnimEntry.SetGeometryCache(GeometryCache_DEPRECATED)
34     Вызывает AnimEntry.SetAnimSequence(AnimSequence_DEPRECATED)
37     Записывает в GeometryCache_DEPRECATED значение nullptr
38     Записывает в AnimSequence_DEPRECATED значение nullptr
```

<a id="sym-78331"></a>

## UMLDeformerGeomCacheModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 43 · function

```
void UMLDeformerGeomCacheModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 43–63

```
45 Вызывает Super::GetAssetRegistryTags(Context)
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Объявляет — FString AnimInputString;
49   Перебор — for (const FMLDeformerGeomCacheTrainingInputAnim& Anim : TrainingInputAnims)
51     Обновляет AnimInputString операцией += с Anim.GetAnimSequenceSoftObjectPtr().ToSoftObjectPath().ToString()
52     Обновляет AnimInputString операцией += с TEXT("\n")
53     Обновляет AnimInputString операцией += с Anim.GetGeometryCacheSoftObjectPtr().ToSoftObjectPath().ToString()
54     Обновляет AnimInputString операцией += с TEXT("\n")
56   Если (AnimInputString.IsEmpty())
58     Записывает в AnimInputString значение TEXT("None")
60   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.TrainingAnims", AnimInputString, FAssetRegistryTag::TT_Alphabetical))
61   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NumTrainingAnims", FString::FromInt(TrainingInputAnims.Num()), FAssetRegistryTag::TT_Numerical))
```

<a id="sym-78332"></a>

## UMLDeformerGeomCacheModel::UpdateNumTargetMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 66 · function

```
void UMLDeformerGeomCacheModel::UpdateNumTargetMeshVertices()
```

AST · строки 66–80

```
68 Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
69 Перебор — for (FMLDeformerGeomCacheTrainingInputAnim& Anim : TrainingInputAnims)
71   Объявляет — UGeometryCache* GeomCache = Anim.GetGeometryCache();
72   Если (GeomCache && Anim.IsEnabled())
74     Вызывает SetNumTargetMeshVerts(UE::MLDeformer::ExtractNumImportedGeomCacheVertices(GeomCache))
75     Завершает вызов без значения
79 Вызывает SetNumTargetMeshVerts(0)
```

<a id="sym-78333"></a>

## UMLDeformerGeomCacheModel::GetGeomCacheVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 82 · function

```
UMLDeformerGeomCacheVizSettings * UMLDeformerGeomCacheModel::GetGeomCacheVizSettings() const
```

AST · строки 82–85

```
84 Возвращает Cast<UMLDeformerGeomCacheVizSettings>(GetVizSettings())
```

<a id="sym-78334"></a>

## UMLDeformerGeomCacheModel::HasTrainingGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 89 · function

```
bool UMLDeformerGeomCacheModel::HasTrainingGroundTruth() const
```

AST · строки 89–99

```
91 Перебор — for (const FMLDeformerGeomCacheTrainingInputAnim& Anim : TrainingInputAnims)
93   Если (Anim.GetGeometryCache())
95     Возвращает true
98 Возвращает false
```

<a id="sym-78335"></a>

## UMLDeformerGeomCacheModel::SampleGroundTruthPositionsAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 101 · function

```
void UMLDeformerGeomCacheModel::SampleGroundTruthPositionsAtFrame(int32 FrameIndex,TArray<FVector3f> & OutPositions)
```

AST · строки 101–128

```
103 Объявляет — const UMLDeformerGeomCacheVizSettings* GeomCacheVizSettings = GetGeomCacheVizSettings();
104 Вызывает check(GeomCacheVizSettings)
106 Объявляет — UGeometryCache* GeomCache = GeomCacheVizSettings->GetTestGroundTruth();
107 Если (GeomCache == nullptr)
109   Вызывает OutPositions.Reset()
110   Завершает вызов без значения
113 Если (MeshMappings.IsEmpty())
115   Объявляет — TArray<FString> FailedImportedMeshNames;
116   Объявляет — TArray<FString> VertexMisMatchNames;
117   Вызывает UE::MLDeformer::GenerateGeomCacheMeshMappings(GetSkeletalMesh(), GeomCache, MeshMappings, FailedImportedMeshNames, VertexMisMatchNames, /**bSuppressLog*/true)
120 Вызывает UE::MLDeformer::SampleGeomCachePositionsAtFrame( 0, FrameIndex, MeshMappings, GetSkeletalMesh(), GeomCache, GetAlignmentTransform(), OutPositions)
```

<a id="sym-78336"></a>

## UMLDeformerGeomCacheModel::SampleGroundTruthPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheModel.cpp, строка 130 · function

```
void UMLDeformerGeomCacheModel::SampleGroundTruthPositions(float SampleTime,TArray<FVector3f> & OutPositions)
```

Передаёт управление OutPositions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает OutPositions.Reset()
```

<a id="sym-78337"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetNumFramesToSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheTrainingInputAnim.cpp, строка 11 · function

```
int32 FMLDeformerGeomCacheTrainingInputAnim::GetNumFramesToSample() const
```

AST · строки 11–46

```
13 Объявляет — const UGeometryCache* GeomCache = GetGeometryCache();
14 Объявляет — const UAnimSequence* AnimSeq = GetAnimSequence();
15 Если (!IsEnabled() || !AnimSeq || !GeomCache)
17   Возвращает 0
20 Объявляет — const int32 NumAnimFrames = GeomCache->GetEndFrame() - GeomCache->GetStartFrame() + 1;
21 Объявляет — int32 NumFrames = 0;
22 Если (!GetUseCustomRange())
24   Записывает в NumFrames значение NumAnimFrames
26 Иначе
28   Объявляет — int32 SafeStartFrame = FMath::Min<int32>(GetStartFrame(), GetEndFrame());
29   Объявляет — int32 SafeEndFrame = FMath::Max<int32>(GetStartFrame(), GetEndFrame());
31   Если (SafeStartFrame >= GeomCache->GetEndFrame() - GeomCache->GetStartFrame())
33     Возвращает 0
36   Если (SafeEndFrame >= GeomCache->GetEndFrame() - GeomCache->GetStartFrame())
38     Записывает в SafeEndFrame значение GeomCache->GetEndFrame() - GeomCache->GetStartFrame()
41   Объявляет — const int32 NumManualFrames = SafeEndFrame - SafeStartFrame + 1;
42   Записывает в NumFrames значение FMath::Min<int32>(NumAnimFrames, NumManualFrames)
45 Возвращает NumFrames
```

<a id="sym-78338"></a>

## FMLDeformerGeomCacheTrainingInputAnim::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheTrainingInputAnim.cpp, строка 48 · function

```
bool FMLDeformerGeomCacheTrainingInputAnim::IsValid() const
```

AST · строки 48–51

```
50 Возвращает (FMLDeformerTrainingInputAnim::IsValid() && GetGeometryCache() != nullptr)
```

<a id="sym-78339"></a>

## FMLDeformerGeomCacheTrainingInputAnim::ExtractNumAnimFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGeomCacheTrainingInputAnim.cpp, строка 53 · function

```
int32 FMLDeformerGeomCacheTrainingInputAnim::ExtractNumAnimFrames() const
```

AST · строки 53–63

```
55 Объявляет — const UAnimSequence* Anim = GetAnimSequence();
56 Объявляет — const UGeometryCache* GeomCache = GetGeometryCache();
57 Если (!Anim || !GeomCache)
59   Возвращает 0
62 Возвращает GeomCache->GetEndFrame() - GeomCache->GetStartFrame() + 1
```

<a id="sym-78340"></a>

## UMLDeformerGraphDebugDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 25 · function

```
TArray<FOptimusCDIPinDefinition> UMLDeformerGraphDebugDataInterface::GetPinDefinitions() const
```

AST · строки 25–33

```
27 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
28 Вызывает Defs.Add({ "HeatMapMode", "ReadHeatMapMode" })
29 Вызывает Defs.Add({ "HeatMapMax", "ReadHeatMapMax" })
30 Вызывает Defs.Add({ "GroundTruthLerp", "ReadGroundTruthLerp" })
31 Вызывает Defs.Add({ "PositionGroundTruth", "ReadPositionGroundTruth", Optimus::DomainName::Vertex, "ReadNumVertices" })
32 Возвращает Defs
```

<a id="sym-78341"></a>

## UMLDeformerGraphDebugDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 35 · function

```
TSubclassOf<UActorComponent> UMLDeformerGraphDebugDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMLDeformerComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает UMLDeformerComponent::StaticClass()
```

<a id="sym-78342"></a>

## UMLDeformerGraphDebugDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 40 · function

```
void UMLDeformerGraphDebugDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 40–62

```
42 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
46 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadHeatMapMode")) .AddReturnType(EShaderFundamentalType::Int)
50 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadHeatMapMax")) .AddReturnType(EShaderFundamentalType::Float)
54 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadGroundTruthLerp")) .AddReturnType(EShaderFundamentalType::Float)
58 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPositionGroundTruth")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-78343"></a>

## SHADER_PARAMETER

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 65 · function

```
FMLDeformerGraphDebugDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Возвращает результат TEXT с аргументами "MLD Model Debug". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–77

```
76 Возвращает TEXT("MLD Model Debug")
```

<a id="sym-78344"></a>

## UMLDeformerGraphDebugDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 79 · function

```
void UMLDeformerGraphDebugDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 79–82

```
81 Вызывает InOutBuilder.AddNestedStruct<FMLDeformerGraphDebugDataInterfaceParameters>(UID)
```

<a id="sym-78345"></a>

## UMLDeformerGraphDebugDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 86 · function

```
TCHAR const * UMLDeformerGraphDebugDataInterface::GetShaderVirtualPath() const
```

AST · строки 86–89

```
88 Возвращает TemplateFilePath
```

<a id="sym-78346"></a>

## UMLDeformerGraphDebugDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 91 · function

```
void UMLDeformerGraphDebugDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 91–94

```
93 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-78347"></a>

## UMLDeformerGraphDebugDataInterface::GetHLSL

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 96 · function

```
void UMLDeformerGraphDebugDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 96–106

```
98 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
103 Объявляет — FString TemplateFile;
104 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
105 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-78348"></a>

## UMLDeformerGraphDebugDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 108 · function

```
UComputeDataProvider * UMLDeformerGraphDebugDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 108–125

```
110 Объявляет — UMLDeformerGraphDebugDataProvider* Provider = NewObject<UMLDeformerGraphDebugDataProvider>();
111 Записывает в Provider->DeformerComponent значение Cast<UMLDeformerComponent>(InBinding)
112 Если (Provider->DeformerComponent)
114   Записывает в Provider->DeformerAsset значение Provider->DeformerComponent->GetDeformerAsset()
117 Ветка препроцессора — #if WITH_EDITORONLY_DATA
118   Если (Provider->DeformerAsset != nullptr)
120     Вызывает Provider->Init()
124 Возвращает Provider
```

<a id="sym-78349"></a>

## UMLDeformerGraphDebugDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 127 · function

```
FComputeDataProviderRenderProxy * UMLDeformerGraphDebugDataProvider::GetRenderProxy()
```

AST · строки 127–146

```
129 Ветка препроцессора — #if WITH_EDITORONLY_DATA
130   Если (DeformerComponent && DeformerAsset && DeformerComponent->GetModelInstance() && DeformerComponent->GetModelInstance()->IsValidForDataProvider())
132     Объявляет — UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy* Proxy = new UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy(DeformerComponent, DeformerAsset, this);
133     Объявляет — UMLDeformerModel* Model = DeformerAsset->GetModel();
134     Если (Model->GetVizSettings()->GetHeatMapMode() == EMLDeformerHeatMapMode::GroundTruth)
136       Объявляет — const int32 GroundTruthFrame = DeformerComponent->GetModelInstance()->GetGroundTruthFrameIndex();
137       Вызывает Model->SampleGroundTruthPositionsAtFrame(GroundTruthFrame, Proxy->GetGroundTruthPositions())
139     Вызывает Proxy->HandleZeroGroundTruthPositions()
140     Возвращает Proxy
145 Возвращает new FComputeDataProviderRenderProxy()
```

<a id="sym-78350"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::FMLDeformerGraphDebugDataProviderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 151 · function

```
UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::FMLDeformerGraphDebugDataProviderProxy(UMLDeformerComponent * DeformerComponent,UMLDeformerAsset * DeformerAsset,UMLDeformerGraphDebugDataProvider * InProvider)
```

AST · строки 151–174

```
152 Инициализирует — : FComputeDataProviderRenderProxy()
154 Записывает в Provider значение InProvider
156 Если (DeformerComponent && DeformerAsset)
158   Объявляет — const UMLDeformerModel* Model = DeformerAsset->GetModel();
159   Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
160   Объявляет — const UMLDeformerModelInstance* ModelInstance = DeformerComponent->GetModelInstance();
162   Объявляет — USkinnedMeshComponent* SkinnedMeshComp = (ModelInstance) ? ModelInstance->GetSkeletalMeshComponent() : nullptr;
163   Если (SkinnedMeshComp && SkinnedMeshComp->IsRegistered())
165     Записывает в SceneInterface значение SkinnedMeshComp->GetScene()
166     Записывает в ComponentId значение SkinnedMeshComp->GetPrimitiveSceneId()
169   Записывает в VertexMapBufferSRV значение Model->GetVertexMapBuffer().ShaderResourceViewRHI
170   Записывает в HeatMapMode значение static_cast<int32>(VizSettings->GetHeatMapMode())
171   Записывает в HeatMapMax значение 1.0f / FMath::Max(VizSettings->GetHeatMapMax(), 0.00001f)
172   Записывает в GroundTruthLerp значение (ModelInstance && ModelInstance->GetSkeletalMeshComponent() && ModelInstance->GetSkeletalMeshComponent()->GetPredictedLODLevel() == 0) ? VizSettings->GetGroundTruthLerp() : 0.0f
```

<a id="sym-78351"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 176 · function

```
void UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions()
```

AST · строки 176–192

```
178 Если (GroundTruthPositions.Num() == 0)
182   Вызывает GroundTruthPositions.Add(FVector3f::ZeroVector)
185   Если (HeatMapMode == static_cast<int32>(EMLDeformerHeatMapMode::GroundTruth))
187     Записывает в HeatMapMode значение -1
188     Записывает в HeatMapMax значение 0.0f
189     Записывает в GroundTruthLerp значение 0.0f
```

<a id="sym-78352"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 194 · function

```
bool UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 194–215

```
196 Если (InValidationData.ParameterStructSize != sizeof(FMLDeformerGraphDebugDataInterfaceParameters))
198   Возвращает false
201 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
202 Если (!SkeletalMeshObject || VertexMapBufferSRV == nullptr)
204   Возвращает false
208 Объявляет — const FSkeletalMeshRenderData& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
209 Если (SkeletalMeshRenderData.GetPendingFirstLODIdx(0) != 0 && HeatMapMode == static_cast<int32>(EMLDeformerHeatMapMode::GroundTruth))
211   Возвращает false
214 Возвращает true
```

<a id="sym-78353"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 217 · function

```
void UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 217–222

```
219 Записывает в GroundTruthBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(float), 3 * GroundTruthPositions.Num()), TEXT("MLDeformer.GroundTruthPositions"))
220 Записывает в GroundTruthBufferSRV значение GraphBuilder.CreateSRV(GroundTruthBuffer)
221 Вызывает GraphBuilder.QueueBufferUpload(GroundTruthBuffer, GroundTruthPositions.GetData(), sizeof(FVector3f) * GroundTruthPositions.Num(), ERDGInitialDataFlags::None)
```

<a id="sym-78354"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerGraphDebugDataInterface.cpp, строка 224 · function

```
void UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 224–241

```
226 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
227 Объявляет — const FSkeletalMeshRenderData& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
228 Объявляет — const FSkeletalMeshLODRenderData* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(0);
229 Объявляет — const TStridedView<FMLDeformerGraphDebugDataInterfaceParameters> ParameterArray = MakeStridedParameterView<FMLDeformerGraphDebugDataInterfaceParameters>(InDispatchData);
230 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
232   Объявляет — FMLDeformerGraphDebugDataInterfaceParameters& Parameters = ParameterArray[InvocationIndex];
233   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
234   Записывает в Parameters.HeatMapMode значение HeatMapMode
235   Записывает в Parameters.HeatMapMax значение HeatMapMax
236   Записывает в Parameters.GroundTruthLerp значение GroundTruthLerp
237   Записывает в Parameters.GroundTruthBufferSize значение GroundTruthPositions.Num()
238   Записывает в Parameters.PositionGroundTruthBuffer значение GroundTruthBufferSRV
239   Записывает в Parameters.VertexMapBuffer значение VertexMapBufferSRV
```

<a id="sym-78355"></a>

## UMLDeformerInputInfo::Reset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 15 · function

```
void UMLDeformerInputInfo::Reset()
```

AST · строки 15–22

```
17 Вызывает BoneNames.Empty()
18 Вызывает CurveNames.Empty()
19 Записывает в NumBaseMeshVertices значение 0
20 Записывает в NumTargetMeshVertices значение 0
21 Записывает в SkeletalMesh значение nullptr
```

<a id="sym-78356"></a>

## UMLDeformerInputInfo::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 24 · function

```
void UMLDeformerInputInfo::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 24–32

```
26 Вызывает Super::GetAssetRegistryTags(Context)
27 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.Trained.SkeletalMesh", SkeletalMesh.IsValid() ? SkeletalMesh.ToString() : TEXT("None"), FAssetRegistryTag::TT_Alphabetical))
28 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.Trained.NumBaseMeshVertices", FString::FromInt(NumBaseMeshVertices), FAssetRegistryTag::TT_Numerical))
29 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.Trained.NumTargetMeshVertices", FString::FromInt(NumTargetMeshVertices), FAssetRegistryTag::TT_Numerical))
30 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.Trained.NumBones", FString::FromInt(GetNumBones()), FAssetRegistryTag::TT_Numerical))
31 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.Trained.NumCurves", FString::FromInt(GetNumCurves()), FAssetRegistryTag::TT_Numerical))
```

<a id="sym-78357"></a>

## UMLDeformerInputInfo::OnPostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 34 · function

```
void UMLDeformerInputInfo::OnPostLoad()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-78358"></a>

## UMLDeformerInputInfo::CopyMembersFrom

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 38 · function

```
void UMLDeformerInputInfo::CopyMembersFrom(UMLDeformerInputInfo * Other)
```

AST · строки 38–45

```
40 Записывает в BoneNames значение Other->BoneNames
41 Записывает в CurveNames значение Other->CurveNames
42 Записывает в NumBaseMeshVertices значение Other->NumBaseMeshVertices
43 Записывает в NumTargetMeshVertices значение Other->NumTargetMeshVertices
44 Записывает в SkeletalMesh значение Other->SkeletalMesh
```

<a id="sym-78359"></a>

## UMLDeformerInputInfo::IsEmpty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 47 · function

```
bool UMLDeformerInputInfo::IsEmpty() const
```

AST · строки 47–50

```
49 Возвращает (BoneNames.IsEmpty() && CurveNames.IsEmpty())
```

<a id="sym-78360"></a>

## UMLDeformerInputInfo::GetNumBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 52 · function

```
int32 UMLDeformerInputInfo::GetNumBones() const
```

Возвращает результат BoneNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает BoneNames.Num()
```

<a id="sym-78361"></a>

## UMLDeformerInputInfo::GetBoneName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 57 · function

```
FName UMLDeformerInputInfo::GetBoneName(int32 Index) const
```

Возвращает результат индексирования BoneNames значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа BoneNames.

AST · строки 57–60

```
59 Возвращает BoneNames[Index]
```

<a id="sym-78362"></a>

## UMLDeformerInputInfo::GetNumCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 62 · function

```
int32 UMLDeformerInputInfo::GetNumCurves() const
```

Возвращает результат CurveNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает CurveNames.Num()
```

<a id="sym-78363"></a>

## UMLDeformerInputInfo::GetBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 67 · function

```
TArray<FName> & UMLDeformerInputInfo::GetBoneNames()
```

Границы Ctags · строки 67–70

```
69 Возвращает BoneNames
```

<a id="sym-78364"></a>

## UMLDeformerInputInfo::GetBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 72 · function

```
const TArray<FName> & UMLDeformerInputInfo::GetBoneNames() const
```

Границы Ctags · строки 72–75

```
74 Возвращает BoneNames
```

<a id="sym-78365"></a>

## UMLDeformerInputInfo::GetCurveNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 77 · function

```
TArray<FName> & UMLDeformerInputInfo::GetCurveNames()
```

Границы Ctags · строки 77–80

```
79 Возвращает CurveNames
```

<a id="sym-78366"></a>

## UMLDeformerInputInfo::GetCurveNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 82 · function

```
const TArray<FName> & UMLDeformerInputInfo::GetCurveNames() const
```

Границы Ctags · строки 82–85

```
84 Возвращает CurveNames
```

<a id="sym-78367"></a>

## UMLDeformerInputInfo::GetCurveName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 87 · function

```
FName UMLDeformerInputInfo::GetCurveName(int32 Index) const
```

Возвращает результат индексирования CurveNames значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа CurveNames.

AST · строки 87–90

```
89 Возвращает CurveNames[Index]
```

<a id="sym-78368"></a>

## UMLDeformerInputInfo::GetNumBaseMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 92 · function

```
int32 UMLDeformerInputInfo::GetNumBaseMeshVertices() const
```

AST · строки 92–95

```
94 Возвращает NumBaseMeshVertices
```

<a id="sym-78369"></a>

## UMLDeformerInputInfo::SetNumBaseVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 97 · function

```
void UMLDeformerInputInfo::SetNumBaseVertices(int32 NumVerts)
```

Выполняет присваивание NumBaseMeshVertices из NumVerts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в NumBaseMeshVertices значение NumVerts
```

<a id="sym-78370"></a>

## UMLDeformerInputInfo::GetNumTargetMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 102 · function

```
int32 UMLDeformerInputInfo::GetNumTargetMeshVertices() const
```

AST · строки 102–105

```
104 Возвращает NumTargetMeshVertices
```

<a id="sym-78371"></a>

## UMLDeformerInputInfo::SetNumTargetVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 107 · function

```
void UMLDeformerInputInfo::SetNumTargetVertices(int32 NumVerts)
```

Выполняет присваивание NumTargetMeshVertices из NumVerts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в NumTargetMeshVertices значение NumVerts
```

<a id="sym-78372"></a>

## UMLDeformerInputInfo::IsCompatible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 112 · function

```
bool UMLDeformerInputInfo::IsCompatible(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

AST · строки 112–153

```
114 Объявляет — USkeletalMesh* ComponentSkeletalMesh = Cast<USkeletalMesh>(InSkeletalMeshComponent->GetSkinnedAsset());
115 Если (SkeletalMesh.IsNull())
117   Возвращает true
120 Если (ComponentSkeletalMesh == nullptr)
122   Возвращает false
125 Если ((SkeletalMesh.IsValid() && !SkeletalMesh.IsNull()) && FSoftObjectPath(ComponentSkeletalMesh) != SkeletalMesh)
127   Возвращает false
131 Объявляет — const FReferenceSkeleton& RefSkeleton = ComponentSkeletalMesh->GetRefSkeleton();
132 Перебор — for (const FName BoneName : BoneNames)
134   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
135   Если (BoneIndex == INDEX_NONE)
137     Возвращает false
142 Объявляет — TArray<FName> CurveList;
143 Вызывает BuildCurveList(ComponentSkeletalMesh, CurveList)
144 Перебор — for (const FName CurveName : CurveNames)
146   Если (!CurveList.Contains(CurveName))
148     Возвращает false
152 Возвращает true
```

<a id="sym-78373"></a>

## UMLDeformerInputInfo::IsCompatible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 155 · function

```
bool UMLDeformerInputInfo::IsCompatible(USkeletalMesh * InSkeletalMesh) const
```

AST · строки 155–173

```
157 Если (SkeletalMesh.IsNull())
159   Возвращает true
162 Если (InSkeletalMesh == nullptr)
164   Возвращает false
167 Если ((SkeletalMesh.IsValid() && !SkeletalMesh.IsNull()) && FSoftObjectPath(InSkeletalMesh) != SkeletalMesh)
169   Возвращает false
172 Возвращает true
```

<a id="sym-78374"></a>

## UMLDeformerInputInfo::BuildCurveList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 175 · function

```
void UMLDeformerInputInfo::BuildCurveList(USkeletalMesh * InSkeletalMesh,TArray<FName> & OutCurveNames)
```

AST · строки 175–200

```
177 Объявляет — TSet<FName> UniqueNames;
178 Если (InSkeletalMesh)
181   Объявляет — const USkeleton* Skeleton = InSkeletalMesh->GetSkeleton();
182   Если (Skeleton)
184     Объявляет — TArray<FName> SkeletonCurveNames;
185     Вызывает Skeleton->GetCurveMetaDataNames(SkeletonCurveNames)
186     Вызывает UniqueNames.Append(SkeletonCurveNames)
190   Объявляет — TArray<FName> MeshCurveNames;
191   Объявляет — const UAnimCurveMetaData* SkelMeshCurveData = InSkeletalMesh->GetAssetUserData<UAnimCurveMetaData>();
192   Если (SkelMeshCurveData)
194     Объявляет — TArray<FName> SkelMeshCurveNames;
195     Вызывает SkelMeshCurveData->GetCurveMetaDataNames(SkelMeshCurveNames)
196     Вызывает UniqueNames.Append(SkelMeshCurveNames)
199 Записывает в OutCurveNames значение UniqueNames.Array()
```

<a id="sym-78375"></a>

## UMLDeformerInputInfo::GenerateCompatibilityErrorString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 202 · function

```
FString UMLDeformerInputInfo::GenerateCompatibilityErrorString(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

AST · строки 202–253

```
204 Объявляет — USkeletalMesh* ComponentSkeletalMesh = Cast<USkeletalMesh>(InSkeletalMeshComponent->GetSkinnedAsset());
205 Если (ComponentSkeletalMesh == nullptr)
207   Возвращает FString()
211 Объявляет — const FReferenceSkeleton& RefSkeleton = ComponentSkeletalMesh->GetRefSkeleton();
212 Объявляет — FString ErrorString;
213 Перебор — for (const FName BoneName : BoneNames)
215   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
216   Если (BoneIndex == INDEX_NONE)
218     Обновляет ErrorString операцией += с FString::Format(TEXT("Required bone '{0}' is missing.\n"), {*BoneName.ToString()})
223 Объявляет — TArray<FName> CurveList;
224 Вызывает BuildCurveList(ComponentSkeletalMesh, CurveList)
225 Перебор — for (const FName CurveName : CurveNames)
227   Если (!CurveList.Contains(CurveName))
229     Обновляет ErrorString операцией += с FString::Format(TEXT("Required curve '{0}' is missing.\n"), { *CurveName.ToString() })
234 Ветка препроцессора — #if WITH_EDITORONLY_DATA
235   Если ((NumBaseMeshVertices > 0 && NumTargetMeshVertices > 0) && NumBaseMeshVertices != ComponentSkeletalMesh->GetNumImportedVertices())
238     Обновляет ErrorString операцией += с FString::Format(TEXT("The number of vertices that the network was trained on ({0} verts) doesn't match the skeletal mesh '{1}' ({2} verts)..\n"), { NumBaseMeshVertices, ComponentSkeletalMesh->GetName(), ComponentSkeletalMesh->GetNumImportedVertices(), } )
247 Если (SkeletalMesh.IsValid() && FSoftObjectPath(ComponentSkeletalMesh) != SkeletalMesh)
249   Обновляет ErrorString операцией += с FString::Format(TEXT("Model was trained on Skeletal Mesh '{0}', which is not the same as '{1}' it tries to apply on.\n"), {*SkeletalMesh.ToString(), *FSoftObjectPath(ComponentSkeletalMesh).ToString()})
252 Возвращает ErrorString
```

<a id="sym-78376"></a>

## UMLDeformerInputInfo::GenerateCompatibilityErrorString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 255 · function

```
FString UMLDeformerInputInfo::GenerateCompatibilityErrorString(USkeletalMesh * InSkeletalMesh) const
```

AST · строки 255–305

```
257 Если (InSkeletalMesh == nullptr)
259   Возвращает FString()
263 Объявляет — const FReferenceSkeleton& RefSkeleton = InSkeletalMesh->GetRefSkeleton();
264 Объявляет — FString ErrorString;
265 Перебор — for (const FName BoneName : BoneNames)
267   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
268   Если (BoneIndex == INDEX_NONE)
270     Обновляет ErrorString операцией += с FString::Format(TEXT("Required bone '{0}' is missing.\n"), {*BoneName.ToString()})
275 Объявляет — TArray<FName> CurveList;
276 Вызывает BuildCurveList(InSkeletalMesh, CurveList)
277 Перебор — for (const FName CurveName : CurveNames)
279   Если (!CurveList.Contains(CurveName))
281     Обновляет ErrorString операцией += с FString::Format(TEXT("Required curve '{0}' is missing.\n"), { *CurveName.ToString() })
286 Ветка препроцессора — #if WITH_EDITORONLY_DATA
287   Если ((NumBaseMeshVertices > 0 && NumTargetMeshVertices > 0) && NumBaseMeshVertices != InSkeletalMesh->GetNumImportedVertices())
290     Обновляет ErrorString операцией += с FString::Format(TEXT("The number of vertices that the network was trained on ({0} verts) doesn't match the skeletal mesh '{1}' ({2} verts)..\n"), { NumBaseMeshVertices, InSkeletalMesh->GetName(), InSkeletalMesh->GetNumImportedVertices(), } )
299 Если (SkeletalMesh.IsValid() && FSoftObjectPath(InSkeletalMesh) != SkeletalMesh)
301   Обновляет ErrorString операцией += с FString::Format(TEXT("Model was trained on Skeletal Mesh '{0}', which is not the same as '{1}' it tries to apply on.\n"), {*SkeletalMesh.ToString(), *FSoftObjectPath(InSkeletalMesh).ToString()})
304 Возвращает ErrorString
```

<a id="sym-78377"></a>

## UMLDeformerInputInfo::ExtractCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 307 · function

```
void UMLDeformerInputInfo::ExtractCurveValues(USkeletalMeshComponent * SkelMeshComponent,TArray<float> & OutValues,int32 NumFloatsPerCurve) const
```

AST · строки 307–320

```
309 Объявляет — const int32 NumCurves = CurveNames.Num();
310 Объявляет — const int32 NumCurveFloats = NumCurves * NumFloatsPerCurve;
311 Вызывает OutValues.Reset(NumCurveFloats)
312 Вызывает OutValues.AddZeroed(NumCurveFloats)
313 Цикл — for (int32 Index = 0; Index < NumCurves; ++Index)
315   Объявляет — const FName CurveName = CurveNames[Index];
316   Объявляет — float CurveValue;
317   Вызывает SkelMeshComponent->GetCurveValue(CurveName, 0.0f, CurveValue)
318   Записывает в OutValues[Index * NumFloatsPerCurve] значение CurveValue
```

<a id="sym-78378"></a>

## UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 322 · function

```
void UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats(TArrayView<FTransform> Transforms,float * OutputBuffer)
```

AST · строки 322–349

```
324 Цикл — for (int32 Index = 0; Index < Transforms.Num(); ++Index)
327   Объявляет — const FQuat Rotation = Transforms[Index].GetRotation();
328   Объявляет — const float X = Rotation.X;
329   Объявляет — const float Y = Rotation.Y;
330   Объявляет — const float Z = Rotation.Z;
331   Объявляет — const float W = Rotation.W;
332   Объявляет — const float x2 = X + X;
332   Объявляет — const float y2 = Y + Y;
332   Объявляет — const float z2 = Z + Z;
333   Объявляет — const float xx = X * x2;
333   Объявляет — const float xy = X * y2;
333   Объявляет — const float xz = X * z2;
334   Объявляет — const float yy = Y * y2;
334   Объявляет — const float yz = Y * z2;
334   Объявляет — const float zz = Z * z2;
335   Объявляет — const float wx = W * x2;
335   Объявляет — const float wy = W * y2;
335   Объявляет — const float wz = W * z2;
337   Объявляет — const int32 OutputOffset = Index * 6;
340   Записывает в OutputBuffer[OutputOffset + 0] значение 1.0f - (yy + zz)
341   Записывает в OutputBuffer[OutputOffset + 1] значение xy - wz
342   Записывает в OutputBuffer[OutputOffset + 2] значение xz + wy
345   Записывает в OutputBuffer[OutputOffset + 3] значение xy + wz
346   Записывает в OutputBuffer[OutputOffset + 4] значение 1.0f - (xx + zz)
347   Записывает в OutputBuffer[OutputOffset + 5] значение yz - wx
```

<a id="sym-78379"></a>

## UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 351 · function

```
void UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats(const FQuat & Rotation,float * SixFloatsOutputBuffer)
```

AST · строки 351–372

```
354 Объявляет — const float X = Rotation.X;
355 Объявляет — const float Y = Rotation.Y;
356 Объявляет — const float Z = Rotation.Z;
357 Объявляет — const float W = Rotation.W;
358 Объявляет — const float x2 = X + X;
358 Объявляет — const float y2 = Y + Y;
358 Объявляет — const float z2 = Z + Z;
359 Объявляет — const float xx = X * x2;
359 Объявляет — const float xy = X * y2;
359 Объявляет — const float xz = X * z2;
360 Объявляет — const float yy = Y * y2;
360 Объявляет — const float yz = Y * z2;
360 Объявляет — const float zz = Z * z2;
361 Объявляет — const float wx = W * x2;
361 Объявляет — const float wy = W * y2;
361 Объявляет — const float wz = W * z2;
364 Записывает в SixFloatsOutputBuffer[0] значение 1.0f - (yy + zz)
365 Записывает в SixFloatsOutputBuffer[1] значение xy - wz
366 Записывает в SixFloatsOutputBuffer[2] значение xz + wy
369 Записывает в SixFloatsOutputBuffer[3] значение xy + wz
370 Записывает в SixFloatsOutputBuffer[4] значение 1.0f - (xx + zz)
371 Записывает в SixFloatsOutputBuffer[5] значение yz - wx
```

<a id="sym-78380"></a>

## UMLDeformerInputInfo::ExtractBoneRotations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 374 · function

```
void UMLDeformerInputInfo::ExtractBoneRotations(USkeletalMeshComponent * SkelMeshComponent,TArray<float> & OutRotations) const
```

AST · строки 374–390

```
376 Объявляет — const TArray<FTransform>& BoneTransforms = SkelMeshComponent->GetBoneSpaceTransforms();
377 Объявляет — const int32 NumBones = GetNumBones();
378 Объявляет — const int32 NumFloats = NumBones * 6;
379 Вызывает OutRotations.Reset(NumFloats)
380 Вызывает OutRotations.AddUninitialized(NumFloats)
381 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
383   Объявляет — const FName BoneName = GetBoneName(Index);
384   Объявляет — const int32 SkelMeshBoneIndex = SkelMeshComponent->GetBoneIndex(BoneName);
385   Объявляет — const FQuat Rotation = (SkelMeshBoneIndex != INDEX_NONE) ? BoneTransforms[SkelMeshBoneIndex].GetRotation() : FQuat::Identity;
386   Вызывает RotationToTwoVectorsAsSixFloats( Rotation, OutRotations.GetData() + Index * 6)
```

<a id="sym-78381"></a>

## UMLDeformerInputInfo::CalcNumNeuralNetInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 392 · function

```
int32 UMLDeformerInputInfo::CalcNumNeuralNetInputs(int32 NumFloatsPerBone,int32 NumFloatsPerCurve) const
```

AST · строки 392–397

```
394 Возвращает BoneNames.Num() * NumFloatsPerBone + CurveNames.Num() * NumFloatsPerCurve
```

<a id="sym-78382"></a>

## UMLDeformerInputInfo::GetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 399 · function

```
const FSoftObjectPath & UMLDeformerInputInfo::GetSkeletalMesh() const
```

Границы Ctags · строки 399–402

```
401 Возвращает SkeletalMesh
```

<a id="sym-78383"></a>

## UMLDeformerInputInfo::SetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerInputInfo.cpp, строка 404 · function

```
void UMLDeformerInputInfo::SetSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

Выполняет присваивание SkeletalMesh из InSkeletalMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–407

```
406 Записывает в SkeletalMesh значение InSkeletalMesh
```

<a id="sym-78384"></a>

## UE::MLDeformer::FVertexMapBuffer::InitRHI

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 27 · function

```
void UE::MLDeformer::FVertexMapBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 27–57

```
29 Если (VertexMap.Num() > 0)
31   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint32>(TEXT("UMLDeformerModel::FVertexMapBuffer"), VertexMap.Num()) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .DetermineInitialState() .SetInitActionInitializer();
37   Объявляет — TRHIBufferInitializer<uint32> InitialData = RHICmdList.CreateBufferInitializer(CreateDesc);
39   Цикл — for (int32 Index = 0; Index < VertexMap.Num(); ++Index)
41     Записывает в InitialData[Index] значение static_cast<uint32>(VertexMap[Index])
43   Вызывает VertexMap.Empty()
45   Записывает в VertexBufferRHI значение InitialData.Finalize()
46   Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
52 Иначе
54   Записывает в VertexBufferRHI значение nullptr
55   Записывает в ShaderResourceViewRHI значение nullptr
```

<a id="sym-78385"></a>

## UMLDeformerModel::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 60 · function

```
FString UMLDeformerModel::GetDisplayName() const
```

AST · строки 60–63

```
62 Возвращает GetClass()->GetFName().ToString()
```

<a id="sym-78386"></a>

## UMLDeformerModel::CreateInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 65 · function

```
UMLDeformerInputInfo * UMLDeformerModel::CreateInputInfo()
```

AST · строки 65–68

```
67 Возвращает NewObject<UMLDeformerInputInfo>(this, NAME_None, RF_Transactional)
```

<a id="sym-78387"></a>

## UMLDeformerModel::CreateModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 70 · function

```
UMLDeformerModelInstance * UMLDeformerModel::CreateModelInstance(UMLDeformerComponent * Component)
```

AST · строки 70–73

```
72 Возвращает NewObject<UMLDeformerModelInstance>(Component)
```

<a id="sym-78388"></a>

## UMLDeformerModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 75 · function

```
void UMLDeformerModel::Init(UMLDeformerAsset * InDeformerAsset)
```

AST · строки 75–83

```
77 Вызывает check(InDeformerAsset)
78 Записывает в DeformerAsset значение InDeformerAsset
79 Если (InputInfo == nullptr)
81   Записывает в InputInfo значение CreateInputInfo()
```

<a id="sym-78389"></a>

## UMLDeformerModel::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 85 · function

```
void UMLDeformerModel::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 85–114

```
87 Объявляет — UMLDeformerVizSettings* VizSettingsBackup = nullptr;
88 Объявляет — bool bProcessedDataOnCook = false;
89 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT { if (bProcessedDataOnCook && GetRecoverStrippedDataAfterCook()) {
93 Ветка препроцессора — #if WITH_EDITORONLY_DATA
94   Записывает в VizSettings значение VizSettingsBackup
95   Записывает в VizSettingsBackup значение nullptr
```

<a id="sym-78390"></a>

## UMLDeformerModel::PreSave

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 116 · function

```
void UMLDeformerModel::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 116–123

```
118 Вызывает Super::PreSave(SaveContext)
120 Ветка препроцессора — #if WITH_EDITOR
121   Вызывает InitVertexMap()
```

<a id="sym-78391"></a>

## UMLDeformerModel::GetDeformerAsset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 125 · function

```
UMLDeformerAsset * UMLDeformerModel::GetDeformerAsset() const
```

Возвращает результат DeformerAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает DeformerAsset.Get()
```

<a id="sym-78392"></a>

## UMLDeformerModel::PostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 130 · function

```
void UMLDeformerModel::PostLoad()
```

AST с фрагментами · строки 130–163

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMLDeformerModel::PostLoad)
134 Вызывает Super::PostLoad()
136 Ветка препроцессора — #if WITH_EDITOR
137   Вызывает InitVertexMap()
138   Вызывает UpdateCachedNumVertices()
141 Вызывает InitGPUData()
143 Объявляет — UMLDeformerAsset* MLDeformerAsset = Cast<UMLDeformerAsset>(GetOuter());
144 Вызывает Init(MLDeformerAsset)
146 Если (InputInfo)
150   Если (InputInfo->GetSkeletalMesh() == nullptr)
152     Вызывает InputInfo->SetSkeletalMesh(SkeletalMesh)
155   Вызывает InputInfo->OnPostLoad()
158 Ветка препроцессора — #if WITH_EDITOR
159   Вызывает UpdateMemoryUsage()
162 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-78393"></a>

## UMLDeformerModel::GetSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 166 · function

```
USkeleton * UMLDeformerModel::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

AST · строки 166–171

```
168 Записывает в bInvalidSkeletonIsError значение false
169 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMesh();
170 Возвращает (SkelMesh != nullptr) ? SkelMesh->GetSkeleton() : nullptr
```

<a id="sym-78394"></a>

## UMLDeformerModel::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 173 · function

```
void UMLDeformerModel::BeginDestroy()
```

AST · строки 173–180

```
175 Вызывает PostEditPropertyDelegate.RemoveAll(this)
177 Вызывает BeginReleaseResource(&VertexMapBuffer)
178 Вызывает RenderResourceDestroyFence.BeginFence()
179 Вызывает Super::BeginDestroy()
```

<a id="sym-78395"></a>

## UMLDeformerModel::IsReadyForFinishDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 182 · function

```
bool UMLDeformerModel::IsReadyForFinishDestroy()
```

AST · строки 182–185

```
184 Возвращает Super::IsReadyForFinishDestroy() && RenderResourceDestroyFence.IsFenceComplete()
```

<a id="sym-78396"></a>

## UMLDeformerModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 187 · function

```
void UMLDeformerModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 187–208

```
189 Вызывает Super::GetAssetRegistryTags(Context)
191 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.ModelType", GetClass()->GetName(), FAssetRegistryTag::TT_Alphabetical))
192 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.IsTrained", IsTrained() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
193 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NumBaseMeshVerts", FString::FromInt(NumBaseMeshVerts), FAssetRegistryTag::TT_Numerical))
194 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NumTargetMeshVerts", FString::FromInt(NumTargetMeshVerts), FAssetRegistryTag::TT_Numerical))
195 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.SkeletalMesh", SkeletalMesh ? FAssetData(SkeletalMesh).ToSoftObjectPath().ToString() : TEXT("None"), FAssetRegistryTag::TT_Alphabetical))
196 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MaxNumLODs", FString::FromInt(GetMaxNumLODs()), FAssetRegistryTag::TT_Numerical))
198 Ветка препроцессора — #if WITH_EDITORONLY_DATA
199   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NumBones", FString::FromInt(BoneIncludeList.Num()), FAssetRegistryTag::TT_Numerical))
200   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.NumCurves", FString::FromInt(CurveIncludeList.Num()), FAssetRegistryTag::TT_Numerical))
201   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MaxTrainingFrames", FString::FromInt(MaxTrainingFrames), FAssetRegistryTag::TT_Numerical))
204 Если (InputInfo)
206   Вызывает InputInfo->GetAssetRegistryTags(Context)
```

<a id="sym-78397"></a>

## UMLDeformerModel::InitGPUData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 210 · function

```
void UMLDeformerModel::InitGPUData()
```

AST · строки 210–215

```
212 Вызывает BeginReleaseResource(&VertexMapBuffer)
213 Вызывает VertexMapBuffer.Init(VertexMap)
214 Вызывает BeginInitResource(&VertexMapBuffer)
```

<a id="sym-78398"></a>

## UMLDeformerModel::FloatArrayToVector3Array

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 217 · function

```
void UMLDeformerModel::FloatArrayToVector3Array(const TArray<float> & FloatArray,TArray<FVector3f> & OutVectorArray)
```

AST · строки 217–228

```
219 Вызывает check(FloatArray.Num() % 3 == 0)
220 Объявляет — const int32 NumVerts = FloatArray.Num() / 3;
221 Вызывает OutVectorArray.Reset()
222 Вызывает OutVectorArray.SetNumUninitialized(NumVerts)
223 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
225   Объявляет — const int32 FloatBufferOffset = VertexIndex * 3;
226   Записывает в OutVectorArray[VertexIndex] значение FVector3f(FloatArray[FloatBufferOffset + 0], FloatArray[FloatBufferOffset + 1], FloatArray[FloatBufferOffset + 2])
```

<a id="sym-78399"></a>

## UMLDeformerModel::IsCompatibleDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 230 · function

```
bool UMLDeformerModel::IsCompatibleDebugActor(const AActor * Actor,UMLDeformerComponent ** OutDebugComponent) const
```

AST · строки 230–286

```
233 Если (OutDebugComponent)
235   Записывает в *OutDebugComponent значение nullptr
238 Если (Actor == nullptr || !IsValid(Actor))
240   Возвращает false
244 Объявляет — USkeletalMesh* SkelMesh = nullptr;
245 Перебор — for (const UActorComponent* Component : Actor->GetComponents())
247   Объявляет — const USkeletalMeshComponent* SkelMeshComponent = Cast<USkeletalMeshComponent>(Component);
248   Если (!SkelMeshComponent)
250     Переходит к следующей итерации — continue;
253   Если (SkelMeshComponent->GetSkeletalMeshAsset() == SkeletalMesh)
255     Записывает в SkelMesh значение SkeletalMesh
256     Выходит из ближайшего цикла или switch — break;
261 Если (!SkelMesh)
263   Возвращает false
267 Перебор — for (UActorComponent* Component : Actor->GetComponents())
269   Объявляет — UMLDeformerComponent* MLDeformerComponent = Cast<UMLDeformerComponent>(Component);
270   Если (!MLDeformerComponent)
272     Переходит к следующей итерации — continue;
275   Если (MLDeformerComponent->GetDeformerAsset() == GetDeformerAsset())
277     Если (OutDebugComponent)
279       Записывает в *OutDebugComponent значение MLDeformerComponent
281     Возвращает true
285 Возвращает false
```

<a id="sym-78400"></a>

## UMLDeformerModel::SetRecoverStrippedDataAfterCook

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 289 · function

```
void UMLDeformerModel::SetRecoverStrippedDataAfterCook(bool bRecover)
```

AST · строки 289–294

```
291 Ветка препроцессора — #if WITH_EDITORONLY_DATA
292   Записывает в bRecoverStrippedDataAfterCook значение bRecover
```

<a id="sym-78401"></a>

## UMLDeformerModel::GetRecoverStrippedDataAfterCook

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 296 · function

```
bool UMLDeformerModel::GetRecoverStrippedDataAfterCook() const
```

AST · строки 296–303

```
298 Ветка препроцессора — #if WITH_EDITORONLY_DATA
299   Возвращает bRecoverStrippedDataAfterCook
300   Ветка препроцессора — #else
301     Возвращает true
```

<a id="sym-78402"></a>

## UMLDeformerModel::SetTrainingDevice

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 305 · function

```
void UMLDeformerModel::SetTrainingDevice(const FString & DeviceName)
```

AST · строки 305–315

```
307 Если (!TrainingDeviceList.Contains(DeviceName))
309   Вызывает UE_LOGF(LogMLDeformer, Warning, "Training device '%ls' not found, falling back to CPU.", *DeviceName)
310   Вызывает TrainingDevice.Empty()
311   Завершает вызов без значения
314 Записывает в TrainingDevice значение DeviceName
```

<a id="sym-78403"></a>

## UMLDeformerModel::GetVertexAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 318 · function

```
TArray<FName> UMLDeformerModel::GetVertexAttributeNames() const
```

AST · строки 318–346

```
320 Объявляет — const USkeletalMesh* SkelMesh = GetSkeletalMesh();
321 Если (!SkelMesh)
323   Возвращает {}
326 Объявляет — const int32 LODIndex = 0;
327 Если (!SkelMesh->HasMeshDescription(LODIndex))
329   Возвращает {}
332 Объявляет — const FMeshDescription* MeshDescription = SkelMesh->GetMeshDescription(LODIndex);
333 Объявляет — const TAttributesSet<FVertexID> AttributesSet = MeshDescription->VertexAttributes();
335 Объявляет — TArray<FName> AttributeNames;
336 Вызывает AttributesSet.ForEach([&AttributeNames, &AttributesSet](const FName AttributeName, const auto AttributesRef) { const bool bIsAutoGenerated = (AttributesRef.GetFlags() & EMeshAttributeFlags::AutoGenerated) != EMeshAttributeFlags::None; if (!bIsAutoGenerated && AttributesSet.HasAttributeOfType<float>(AttributeName)) { AttributeNames.Add(AttributeName); } })
345 Возвращает AttributeNames
```

<a id="sym-78404"></a>

## UMLDeformerModel::GetVertexAttributeNames::__anon69f5cc2e0102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 337 · function

```
UMLDeformerModel::GetVertexAttributeNames::__anon69f5cc2e0102(const FName AttributeName, const auto AttributesRef)
```

Лямбда AST · строки 337–343

```
336 Захват лямбды — [&AttributeNames, &AttributesSet]
338 Объявляет — const bool bIsAutoGenerated = (AttributesRef.GetFlags() & EMeshAttributeFlags::AutoGenerated) != EMeshAttributeFlags::None;
339 Если (!bIsAutoGenerated && AttributesSet.HasAttributeOfType<float>(AttributeName))
341   Вызывает AttributeNames.Add(AttributeName)
```

<a id="sym-78405"></a>

## UMLDeformerModel::UpdateNumTargetMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 348 · function

```
void UMLDeformerModel::UpdateNumTargetMeshVertices()
```

Выполняет присваивание NumTargetMeshVerts из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–351

```
350 Записывает в NumTargetMeshVerts значение 0
```

<a id="sym-78406"></a>

## UMLDeformerModel::UpdateNumBaseMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 353 · function

```
void UMLDeformerModel::UpdateNumBaseMeshVertices()
```

AST · строки 353–360

```
355 Объявляет — USkeletalMesh* SkelMesh = GetSkeletalMesh();
356 Если (SkelMesh)
358   Записывает в NumBaseMeshVerts значение UMLDeformerModel::ExtractNumImportedSkinnedVertices(SkelMesh)
```

<a id="sym-78407"></a>

## UMLDeformerModel::PostTransacted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 362 · function

```
void UMLDeformerModel::PostTransacted(const FTransactionObjectEvent & Event)
```

AST · строки 362–366

```
364 Вызывает Super::PostTransacted(Event)
365 Вызывает OnPostTransacted().Broadcast(Event)
```

<a id="sym-78408"></a>

## UMLDeformerModel::PreEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 368 · function

```
void UMLDeformerModel::PreEditUndo()
```

AST · строки 368–372

```
370 Вызывает Super::PreEditUndo()
371 Вызывает OnPreEditUndo().Broadcast()
```

<a id="sym-78409"></a>

## UMLDeformerModel::PostEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 374 · function

```
void UMLDeformerModel::PostEditUndo()
```

AST · строки 374–378

```
376 Вызывает Super::PostEditUndo()
377 Вызывает OnPostEditUndo().Broadcast()
```

<a id="sym-78410"></a>

## UMLDeformerModel::PostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 380 · function

```
void UMLDeformerModel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 380–391

```
382 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
384 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
385 Если (Property == nullptr)
387   Завершает вызов без значения
390 Вызывает OnPostEditChangeProperty().Broadcast(PropertyChangedEvent)
```

<a id="sym-78411"></a>

## UMLDeformerModel::UpdateCachedNumVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 393 · function

```
void UMLDeformerModel::UpdateCachedNumVertices()
```

AST · строки 393–397

```
395 Вызывает UpdateNumBaseMeshVertices()
396 Вызывает UpdateNumTargetMeshVertices()
```

<a id="sym-78412"></a>

## UMLDeformerModel::ExtractNumImportedSkinnedVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 399 · function

```
int32 UMLDeformerModel::ExtractNumImportedSkinnedVertices(const USkeletalMesh * SkeletalMesh)
```

AST · строки 399–402

```
401 Возвращает SkeletalMesh ? SkeletalMesh->GetNumImportedVertices() : 0
```

<a id="sym-78413"></a>

## UMLDeformerModel::InvalidateMemUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 404 · function

```
void UMLDeformerModel::InvalidateMemUsage()
```

Выполняет присваивание bInvalidateMemUsage из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–407

```
406 Записывает в bInvalidateMemUsage значение true
```

<a id="sym-78414"></a>

## UMLDeformerModel::GetCookedAssetSizeInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 409 · function

```
uint64 UMLDeformerModel::GetCookedAssetSizeInBytes() const
```

AST · строки 409–412

```
411 Возвращает CookedAssetSizeInBytes
```

<a id="sym-78415"></a>

## UMLDeformerModel::GetMainMemUsageInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 414 · function

```
uint64 UMLDeformerModel::GetMainMemUsageInBytes() const
```

AST · строки 414–417

```
416 Возвращает MemUsageInBytes
```

<a id="sym-78416"></a>

## UMLDeformerModel::GetGPUMemUsageInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 419 · function

```
uint64 UMLDeformerModel::GetGPUMemUsageInBytes() const
```

AST · строки 419–422

```
421 Возвращает GPUMemUsageInBytes
```

<a id="sym-78417"></a>

## UMLDeformerModel::IsMemUsageInvalidated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 424 · function

```
bool UMLDeformerModel::IsMemUsageInvalidated() const
```

AST · строки 424–427

```
426 Возвращает bInvalidateMemUsage
```

<a id="sym-78418"></a>

## UMLDeformerModel::GetEditorAssetSizeInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 429 · function

```
uint64 UMLDeformerModel::GetEditorAssetSizeInBytes() const
```

AST · строки 429–432

```
431 Возвращает EditorAssetSizeInBytes
```

<a id="sym-78419"></a>

## UMLDeformerModel::UpdateMemoryUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 434 · function

```
void UMLDeformerModel::UpdateMemoryUsage()
```

AST · строки 434–458

```
436 Записывает в bInvalidateMemUsage значение false
439 Записывает в MemUsageInBytes значение 0
440 Записывает в GPUMemUsageInBytes значение 0
441 Записывает в EditorAssetSizeInBytes значение 0
442 Записывает в CookedAssetSizeInBytes значение 0
445 Объявляет — UMLDeformerModel* Model = const_cast<UMLDeformerModel*>(this);
446 Обновляет EditorAssetSizeInBytes операцией += с static_cast<uint64>(Model->GetResourceSizeBytes(EResourceSizeMode::Type::EstimatedTotal))
450 Обновляет CookedAssetSizeInBytes операцией += с EditorAssetSizeInBytes
451 Обновляет MemUsageInBytes операцией += с EditorAssetSizeInBytes
454 Если (VertexMapBuffer.VertexBufferRHI.IsValid())
456   Обновляет GPUMemUsageInBytes операцией += с VertexMapBuffer.VertexBufferRHI->GetSize()
```

<a id="sym-78420"></a>

## UMLDeformerModel::InitVertexMap

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModel.cpp, строка 462 · function

```
void UMLDeformerModel::InitVertexMap()
```

AST · строки 462–474

```
464 Вызывает VertexMap.Empty()
465 Объявляет — const USkeletalMesh* SkelMesh = GetSkeletalMesh();
466 Если (SkelMesh)
468   Объявляет — const FSkeletalMeshModel* SkeletalMeshModel = SkelMesh->GetImportedModel();
469   Если (SkeletalMeshModel && SkeletalMeshModel->LODModels.IsValidIndex(0))
471     Записывает в VertexMap значение SkeletalMeshModel->LODModels[0].MeshToImportVertexMap
```

<a id="sym-78421"></a>

## DEFINE_STAT

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 20 · prototype

```
DEFINE_STAT(STAT_MLDeformerInference)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-78422"></a>

## __anonf0bb47630111::CalculateBoneSpaceTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 34 · function

```
void __anonf0bb47630111::CalculateBoneSpaceTransforms(const FReferenceSkeleton & RefSkel,const TArray<FTransform> & ComponentSpaceTransforms,TArray<FTransform> & OutBoneSpaceTransforms)
```

AST · строки 34–49

```
36 Цикл — for (int32 Index = 0; Index < RefSkel.GetNum(); ++Index)
38   Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(Index);
39   Если (ParentIndex != INDEX_NONE)
41     Записывает в OutBoneSpaceTransforms[Index] значение ComponentSpaceTransforms[Index].GetRelativeTransform(ComponentSpaceTransforms[ParentIndex])
42     Вызывает OutBoneSpaceTransforms[Index].NormalizeRotation()
44   Иначе
46     Записывает в OutBoneSpaceTransforms[Index] значение ComponentSpaceTransforms[Index]
```

<a id="sym-78423"></a>

## UMLDeformerModelInstance::DrawDebugInputPoses

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 53 · function

```
void UMLDeformerModelInstance::DrawDebugInputPoses()
```

AST · строки 53–164

```
56 Объявляет — USkeletalMeshComponent* FinalSkelMeshComponent = GetFinalSkeletalMeshComponent();
57 Объявляет — const UWorld* World = GetWorld();
58 Объявляет — const USkinnedMeshComponent* LeaderPoseComponent = FinalSkelMeshComponent->LeaderPoseComponent.Get();
59 Если (LeaderPoseComponent)
61   Объявляет — const FTransform& ComponentTransform = FinalSkelMeshComponent->GetComponentTransform();
62   Объявляет — const TArray<FTransform>& LeaderComponentSpaceTransforms = LeaderPoseComponent->GetComponentSpaceTransforms();
63   Если (!LeaderComponentSpaceTransforms.IsEmpty())
65     Объявляет — const USkinnedAsset* SkinnedAsset = LeaderPoseComponent->GetSkinnedAsset();
66     Объявляет — const FReferenceSkeleton& RefSkel = SkinnedAsset->GetRefSkeleton();
67     Объявляет — const int32 NumTrainingBones = AssetBonesToSkelMeshMappings.Num();
68     Цикл — for (int32 Index = 0; Index < NumTrainingBones; ++Index)
70       Объявляет — const int32 ComponentBoneIndex = AssetBonesToSkelMeshMappings[Index];
71       Если (LeaderComponentSpaceTransforms.IsValidIndex(ComponentBoneIndex))
73         Объявляет — const FTransform& ComponentSpaceBoneTransform = LeaderComponentSpaceTransforms[ComponentBoneIndex];
74         Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(ComponentBoneIndex);
75         Объявляет — const FTransform WorldTransform = ComponentSpaceBoneTransform * ComponentTransform;
76         Если (LeaderComponentSpaceTransforms.IsValidIndex(ParentIndex))
78           Объявляет — const FTransform WorldParentTransform = LeaderComponentSpaceTransforms[ParentIndex] * ComponentTransform;
79           Вызывает DrawDebugLine(World, WorldTransform.GetTranslation(), WorldParentTransform.GetTranslation(), FColor::Yellow, false, -1.0f, 255, 0.0f)
80           Вызывает DrawDebugPoint(World, WorldTransform.GetTranslation(), 4.0f, FColor::Yellow, false, -1.0f, 255)
81           Вызывает DrawDebugCoordinateSystem(World, WorldTransform.GetTranslation(), WorldTransform.GetRotation().Rotator(), 7.5f, false, -1.0f, 255, 0.5f)
83         Иначе
85           Вызывает DrawDebugPoint(World, WorldTransform.GetTranslation(), 4.0f, FColor::Yellow, false, -1.0f, 255)
86           Вызывает DrawDebugCoordinateSystem(World, WorldTransform.GetTranslation(), WorldTransform.GetRotation().Rotator(), 7.5f, false, -1.0f, 255, 0.5f)
92 Иначе
94   Если (FinalSkelMeshComponent == SkeletalMeshComponent)
96     Объявляет — const FTransform& ComponentTransform = FinalSkelMeshComponent->GetComponentTransform();
97     Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = FinalSkelMeshComponent->GetComponentSpaceTransforms();
98     Если (!ComponentSpaceTransforms.IsEmpty())
100       Объявляет — const USkinnedAsset* SkinnedAsset = FinalSkelMeshComponent->GetSkinnedAsset();
101       Объявляет — const FReferenceSkeleton& RefSkel = SkinnedAsset->GetRefSkeleton();
102       Объявляет — const int32 NumTrainingBones = AssetBonesToSkelMeshMappings.Num();
103       Цикл — for (int32 Index = 0; Index < NumTrainingBones; ++Index)
105         Объявляет — const int32 ComponentBoneIndex = AssetBonesToSkelMeshMappings[Index];
106         Если (ComponentSpaceTransforms.IsValidIndex(ComponentBoneIndex))
108           Объявляет — const FTransform& ComponentSpaceBoneTransform = ComponentSpaceTransforms[ComponentBoneIndex];
109           Объявляет — const FTransform WorldTransform = ComponentSpaceBoneTransform * ComponentTransform;
110           Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(ComponentBoneIndex);
111           Если (ComponentSpaceTransforms.IsValidIndex(ParentIndex))
113             Объявляет — const FTransform WorldParentTransform = ComponentSpaceTransforms[ParentIndex] * ComponentTransform;
114             Вызывает DrawDebugLine(World, WorldTransform.GetTranslation(), WorldParentTransform.GetTranslation(), FColor::Yellow, false, -1.0f, 255, 0.0f)
115             Вызывает DrawDebugPoint(World, WorldTransform.GetTranslation(), 4.0f, FColor::Yellow, false, -1.0f, 255)
116             Вызывает DrawDebugCoordinateSystem(World, WorldTransform.GetTranslation(), WorldTransform.GetRotation().Rotator(), 7.5f, false, -1.0f, 255, 0.5f)
118           Иначе
120             Вызывает DrawDebugPoint(World, WorldTransform.GetTranslation(), 4.0f, FColor::Yellow, false, -1.0f, 255)
121             Вызывает DrawDebugCoordinateSystem(World, WorldTransform.GetTranslation(), WorldTransform.GetRotation().Rotator(), 7.5f, false, -1.0f, 255, 1.0f)
127   Иначе
129     Объявляет — USkeletalMesh* SkelMeshAsset = FinalSkelMeshComponent->GetSkeletalMeshAsset();
130     Вызывает check(SkelMeshAsset)
132     Объявляет — const FTransform& ComponentTransform = SkeletalMeshComponent->GetComponentTransform();
134     Объявляет — const FReferenceSkeleton& RefSkel = SkelMeshAsset->GetRefSkeleton();
135     Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = FinalSkelMeshComponent->GetComponentSpaceTransforms();
136     Если (!ComponentSpaceTransforms.IsEmpty())
138       Объявляет — const int32 NumTrainingBones = AssetBonesToSkelMeshMappings.Num();
139       Цикл — for (int32 Index = 0; Index < NumTrainingBones; ++Index)
141         Объявляет — const int32 ComponentBoneIndex = AssetBonesToSkelMeshMappings[Index];
142         Если (ComponentSpaceTransforms.IsValidIndex(ComponentBoneIndex))
144           Объявляет — const FTransform& ComponentSpaceBoneTransform = ComponentSpaceTransforms[ComponentBoneIndex];
145           Объявляет — const FTransform WorldTransform = ComponentSpaceBoneTransform * ComponentTransform;
146           Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(ComponentBoneIndex);
147           Если (ComponentSpaceTransforms.IsValidIndex(ParentIndex))
149             Объявляет — const FTransform WorldParentTransform = ComponentSpaceTransforms[ParentIndex] * ComponentTransform;
150             Вызывает DrawDebugLine(World, WorldTransform.GetTranslation(), WorldParentTransform.GetTranslation(), FColor::Yellow, false, -1.0f, 255, 0.0f)
151             Вызывает DrawDebugPoint(World, WorldTransform.GetTranslation(), 4.0f, FColor::Yellow, false, -1.0f, 255)
152             Вызывает DrawDebugCoordinateSystem(World, WorldTransform.GetTranslation(), WorldTransform.GetRotation().Rotator(), 7.5f, false, -1.0f, 255, 0.5f)
154           Иначе
156             Вызывает DrawDebugPoint(World, WorldTransform.GetTranslation(), 4.0f, FColor::Yellow, false, -1.0f, 255)
157             Вызывает DrawDebugCoordinateSystem(World, WorldTransform.GetTranslation(), WorldTransform.GetRotation().Rotator(), 7.5f, false, -1.0f, 255, 1.0f)
```

<a id="sym-78424"></a>

## UMLDeformerModelInstance::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 166 · function

```
void UMLDeformerModelInstance::BeginDestroy()
```

AST · строки 166–170

```
168 Вызывает RenderCommandFence.BeginFence()
169 Вызывает Super::BeginDestroy()
```

<a id="sym-78425"></a>

## UMLDeformerModelInstance::IsReadyForFinishDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 172 · function

```
bool UMLDeformerModelInstance::IsReadyForFinishDestroy()
```

AST · строки 172–177

```
176 Возвращает Super::IsReadyForFinishDestroy() && RenderCommandFence.IsFenceComplete()
```

<a id="sym-78426"></a>

## UMLDeformerModelInstance::GetSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 179 · function

```
USkeletalMeshComponent * UMLDeformerModelInstance::GetSkeletalMeshComponent() const
```

Возвращает результат SkeletalMeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает SkeletalMeshComponent.Get()
```

<a id="sym-78427"></a>

## UMLDeformerModelInstance::GetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 184 · function

```
UMLDeformerModel * UMLDeformerModelInstance::GetModel() const
```

Возвращает результат Model.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Model.Get()
```

<a id="sym-78428"></a>

## UMLDeformerModelInstance::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 189 · function

```
void UMLDeformerModelInstance::SetModel(UMLDeformerModel * InModel)
```

Выполняет присваивание Model из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в Model значение InModel
```

<a id="sym-78429"></a>

## UMLDeformerModelInstance::GetMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 194 · function

```
UMLDeformerComponent * UMLDeformerModelInstance::GetMLDeformerComponent() const
```

AST · строки 194–197

```
196 Возвращает Cast<UMLDeformerComponent>(GetOuter())
```

<a id="sym-78430"></a>

## UMLDeformerModelInstance::SetHasPostInitialized

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 199 · function

```
void UMLDeformerModelInstance::SetHasPostInitialized(bool bHasInitialized)
```

Выполняет присваивание bHasPostInitialized из bHasInitialized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bHasPostInitialized значение bHasInitialized
```

<a id="sym-78431"></a>

## UMLDeformerModelInstance::HasPostInitialized

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 204 · function

```
bool UMLDeformerModelInstance::HasPostInitialized() const
```

AST · строки 204–207

```
206 Возвращает bHasPostInitialized
```

<a id="sym-78432"></a>

## UMLDeformerModelInstance::IsCompatible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 209 · function

```
bool UMLDeformerModelInstance::IsCompatible() const
```

AST · строки 209–212

```
211 Возвращает bIsCompatible
```

<a id="sym-78433"></a>

## UMLDeformerModelInstance::GetCompatibilityErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 214 · function

```
const FString & UMLDeformerModelInstance::GetCompatibilityErrorText() const
```

Границы Ctags · строки 214–217

```
216 Возвращает ErrorText
```

<a id="sym-78434"></a>

## UMLDeformerModelInstance::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 219 · function

```
void UMLDeformerModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

AST · строки 219–265

```
221 Записывает в SkeletalMeshComponent значение SkelMeshComponent
223 Если (SkelMeshComponent == nullptr)
225   Вызывает AssetBonesToSkelMeshMappings.Empty()
227   Объявляет — UMLDeformerAsset* Asset = GetModel()->GetDeformerAsset();
228   Если (Asset && Asset->GetModel()->GetInputInfo())
230     Объявляет — const FSoftObjectPath& SkelMeshPath = Asset->GetModel()->GetInputInfo()->GetSkeletalMesh();
231     Если (SkelMeshPath.IsValid())
233       Вызывает UE_LOGF(LogMLDeformer, Error, "ML Deformer '%ls' is trained on skeletal mesh '%ls', which cannot be found on actor!", *Asset->GetName(), *SkelMeshPath.ToString())
237   Вызывает UpdateCompatibilityStatus()
238   Завершает вызов без значения
241 Если (Model->DoesSupportBones())
243   Объявляет — USkeletalMesh* SkelMesh = SkelMeshComponent->GetSkeletalMeshAsset();
244   Если (SkelMesh)
247     Объявляет — const UMLDeformerInputInfo* InputInfo = Model->GetInputInfo();
248     Объявляет — const int32 NumAssetBones = InputInfo->GetNumBones();
249     Вызывает AssetBonesToSkelMeshMappings.Reset()
250     Вызывает AssetBonesToSkelMeshMappings.AddUninitialized(NumAssetBones)
251     Вызывает TrainingBoneTransforms.SetNumUninitialized(NumAssetBones)
254     Цикл — for (int32 Index = 0; Index < NumAssetBones; ++Index)
256       Объявляет — const FName BoneName = InputInfo->GetBoneName(Index);
257       Объявляет — const int32 SkelMeshBoneIndex = SkeletalMeshComponent->GetBaseComponent()->GetBoneIndex(BoneName);
258       Записывает в AssetBonesToSkelMeshMappings[Index] значение SkelMeshBoneIndex
264 Вызывает UpdateCompatibilityStatus()
```

<a id="sym-78435"></a>

## UMLDeformerModelInstance::UpdateCompatibilityStatus

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 267 · function

```
void UMLDeformerModelInstance::UpdateCompatibilityStatus()
```

AST · строки 267–270

```
269 Записывает в bIsCompatible значение SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset() && CheckCompatibility(SkeletalMeshComponent.Get(), true).IsEmpty()
```

<a id="sym-78436"></a>

## UMLDeformerModelInstance::CheckCompatibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 272 · function

```
FString UMLDeformerModelInstance::CheckCompatibility(USkeletalMeshComponent * InSkelMeshComponent,bool bLogIssues)
```

AST · строки 272–292

```
274 Записывает в ErrorText значение FString()
277 Объявляет — USkeletalMesh* SkelMesh = InSkelMeshComponent ? InSkelMeshComponent->GetSkeletalMeshAsset() : nullptr;
278 Объявляет — UMLDeformerInputInfo* InputInfo = Model->GetInputInfo();
279 Если (SkelMesh && !InputInfo->IsCompatible(InSkelMeshComponent) && Model->GetDeformerAsset() && Model->IsTrained())
281   Обновляет ErrorText операцией += с InputInfo->GenerateCompatibilityErrorString(InSkelMeshComponent)
282   Если (bLogIssues)
284     Вызывает UE_LOGF(LogMLDeformer, Error, "ML Deformer '%ls' isn't compatible with Skeletal Mesh '%ls'.\nReason(s):\n%ls\n", *Model->GetDeformerAsset()->GetName(), *SkelMesh->GetName(), *ErrorText)
291 Возвращает ErrorText
```

<a id="sym-78437"></a>

## UMLDeformerModelInstance::GetFinalSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 294 · function

```
USkeletalMeshComponent * UMLDeformerModelInstance::GetFinalSkeletalMeshComponent() const
```

AST · строки 294–319

```
296 Ветка препроцессора — #if WITH_EDITOR
297   Объявляет — const UMLDeformerComponent* MLDeformerComponent = GetMLDeformerComponent();
298   Вызывает check(MLDeformerComponent)
300   Объявляет — const AActor* DebugActor = MLDeformerComponent->GetDebugActor();
301   Если (DebugActor)
303     Объявляет — const USkeletalMesh* ModelSkelMesh = GetModel()->GetSkeletalMesh();
304     Если (ModelSkelMesh)
306       Перебор — for (UActorComponent* Component : DebugActor->GetComponents())
308         Объявляет — USkeletalMeshComponent* DebugActorSkelMeshComponent = Cast<USkeletalMeshComponent>(Component);
309         Если (DebugActorSkelMeshComponent && DebugActorSkelMeshComponent->GetSkeletalMeshAsset() == ModelSkelMesh)
311           Возвращает DebugActorSkelMeshComponent
318 Возвращает SkeletalMeshComponent.Get()
```

<a id="sym-78438"></a>

## UMLDeformerModelInstance::UpdateBoneTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 321 · function

```
void UMLDeformerModelInstance::UpdateBoneTransforms()
```

AST · строки 321–408

```
324 Объявляет — USkeletalMeshComponent* FinalSkelMeshComponent = GetFinalSkeletalMeshComponent();
325 Объявляет — const USkinnedMeshComponent* LeaderPoseComponent = FinalSkelMeshComponent->LeaderPoseComponent.Get();
326 Если (LeaderPoseComponent)
328   Объявляет — const TArray<FTransform>& LeaderTransforms = LeaderPoseComponent->GetComponentSpaceTransforms();
329   Если (!LeaderTransforms.IsEmpty())
331     Объявляет — const USkinnedAsset* SkinnedAsset = LeaderPoseComponent->GetSkinnedAsset();
332     Объявляет — const FReferenceSkeleton& RefSkel = SkinnedAsset->GetRefSkeleton();
333     Объявляет — const int32 NumTrainingBones = AssetBonesToSkelMeshMappings.Num();
334     Цикл — for (int32 Index = 0; Index < NumTrainingBones; ++Index)
336       Объявляет — const int32 ComponentBoneIndex = AssetBonesToSkelMeshMappings[Index];
337       Если (LeaderTransforms.IsValidIndex(ComponentBoneIndex))
339         Объявляет — const FTransform& ComponentSpaceTransform = LeaderTransforms[ComponentBoneIndex];
340         Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(ComponentBoneIndex);
341         Если (LeaderTransforms.IsValidIndex(ParentIndex))
343           Записывает в TrainingBoneTransforms[Index] значение ComponentSpaceTransform.GetRelativeTransform(LeaderTransforms[ParentIndex])
344           Вызывает TrainingBoneTransforms[Index].NormalizeRotation()
346         Иначе
348           Записывает в TrainingBoneTransforms[Index] значение ComponentSpaceTransform
354 Иначе
356   Если (FinalSkelMeshComponent == SkeletalMeshComponent)
358     Объявляет — const TArray<FTransform>& ComponentTransforms = FinalSkelMeshComponent->GetComponentSpaceTransforms();
359     Если (!ComponentTransforms.IsEmpty())
361       Объявляет — const USkinnedAsset* SkinnedAsset = FinalSkelMeshComponent->GetSkinnedAsset();
362       Объявляет — const FReferenceSkeleton& RefSkel = SkinnedAsset->GetRefSkeleton();
363       Объявляет — const int32 NumTrainingBones = AssetBonesToSkelMeshMappings.Num();
364       Цикл — for (int32 Index = 0; Index < NumTrainingBones; ++Index)
366         Объявляет — const int32 ComponentBoneIndex = AssetBonesToSkelMeshMappings[Index];
367         Если (ComponentTransforms.IsValidIndex(ComponentBoneIndex))
369           Объявляет — const FTransform& ComponentSpaceTransform = ComponentTransforms[ComponentBoneIndex];
370           Объявляет — const int32 ParentIndex = RefSkel.GetParentIndex(ComponentBoneIndex);
371           Если (ComponentTransforms.IsValidIndex(ParentIndex))
373             Записывает в TrainingBoneTransforms[Index] значение ComponentSpaceTransform.GetRelativeTransform(ComponentTransforms[ParentIndex])
374             Вызывает TrainingBoneTransforms[Index].NormalizeRotation()
376           Иначе
378             Записывает в TrainingBoneTransforms[Index] значение ComponentSpaceTransform
384   Иначе
386     Объявляет — USkeletalMesh* SkelMeshAsset = FinalSkelMeshComponent->GetSkeletalMeshAsset();
387     Вызывает check(SkelMeshAsset)
391     Вызывает DebugBoneSpaceTransforms.Reset()
392     Вызывает DebugBoneSpaceTransforms.SetNumUninitialized(FinalSkelMeshComponent->GetComponentSpaceTransforms().Num())
393     Объявляет — const FReferenceSkeleton& RefSkel = SkelMeshAsset->GetRefSkeleton();
394     Вызывает CalculateBoneSpaceTransforms(RefSkel, FinalSkelMeshComponent->GetComponentSpaceTransforms(), DebugBoneSpaceTransforms)
397     Объявляет — const int32 NumTrainingBones = AssetBonesToSkelMeshMappings.Num();
398     Цикл — for (int32 Index = 0; Index < NumTrainingBones; ++Index)
400       Объявляет — const int32 ComponentBoneIndex = AssetBonesToSkelMeshMappings[Index];
401       Если (DebugBoneSpaceTransforms.IsValidIndex(ComponentBoneIndex))
403         Записывает в TrainingBoneTransforms[Index] значение DebugBoneSpaceTransforms[ComponentBoneIndex]
```

<a id="sym-78439"></a>

## UMLDeformerModelInstance::SetBoneTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 410 · function

```
int64 UMLDeformerModelInstance::SetBoneTransforms(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

AST · строки 410–425

```
414 Вызывает UpdateBoneTransforms()
417 Объявляет — const int32 AssetNumBones = Model->GetInputInfo()->GetNumBones();
418 Вызывает checkfSlow((StartIndex + AssetNumBones * 6) <= OutputBufferSize, TEXT("Writing bones past the end of the input buffer."))
421 Вызывает UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats(TrainingBoneTransforms, OutputBuffer + StartIndex)
424 Возвращает StartIndex + AssetNumBones * 6
```

<a id="sym-78440"></a>

## UMLDeformerModelInstance::SetCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 427 · function

```
int64 UMLDeformerModelInstance::SetCurveValues(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

AST · строки 427–445

```
429 Объявляет — const UMLDeformerInputInfo* InputInfo = Model->GetInputInfo();
431 Объявляет — int64 Index = StartIndex;
432 Объявляет — const int32 AssetNumCurves = InputInfo->GetNumCurves();
433 Вызывает checkf((Index + AssetNumCurves) <= OutputBufferSize, TEXT("Writing curves past the end of the input buffer"))
436 Цикл — for (int32 CurveIndex = 0; CurveIndex < AssetNumCurves; ++CurveIndex)
438   Объявляет — const FName CurveName = InputInfo->GetCurveName(CurveIndex);
439   Объявляет — float CurveValue;
440   Вызывает SkeletalMeshComponent->GetCurveValue(CurveName, 0.0f, CurveValue)
441   Записывает в OutputBuffer[Index++] значение CurveValue
444 Возвращает Index
```

<a id="sym-78441"></a>

## UMLDeformerModelInstance::SetNeuralNetworkInputValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 447 · function

```
int64 UMLDeformerModelInstance::SetNeuralNetworkInputValues(float * InputData,int64 NumInputFloats)
```

AST · строки 447–462

```
450 Объявляет — int64 BufferOffset = 0;
451 Если (Model->DoesSupportBones())
453   Записывает в BufferOffset значение SetBoneTransforms(InputData, NumInputFloats, BufferOffset)
456 Если (Model->DoesSupportCurves())
458   Записывает в BufferOffset значение SetCurveValues(InputData, NumInputFloats, BufferOffset)
461 Возвращает BufferOffset
```

<a id="sym-78442"></a>

## UMLDeformerModelInstance::IsValidForDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 464 · function

```
bool UMLDeformerModelInstance::IsValidForDataProvider() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 464–467

```
466 Возвращает true
```

<a id="sym-78443"></a>

## UMLDeformerModelInstance::HasValidTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 469 · function

```
bool UMLDeformerModelInstance::HasValidTransforms() const
```

AST · строки 469–509

```
471 Если (!SkeletalMeshComponent)
473   Возвращает false
476 Объявляет — USkeletalMeshComponent* FinalSkeletalMeshComponent = GetFinalSkeletalMeshComponent();
477 Объявляет — const USkinnedMeshComponent* LeaderPoseComponent = FinalSkeletalMeshComponent->LeaderPoseComponent.Get();
478 Если (LeaderPoseComponent)
480   Если (LeaderPoseComponent->GetComponentSpaceTransforms().IsEmpty())
482     Возвращает false
485 Иначе
485   Если (FinalSkeletalMeshComponent->GetBoneSpaceTransformsView().IsEmpty())
487     Возвращает false
494 Объявляет — USkeletalMesh* SkelMesh = FinalSkeletalMeshComponent->GetSkeletalMeshAsset();
495 Объявляет — UMLDeformerInputInfo* InputInfo = Model->GetInputInfo();
496 Если (SkelMesh && InputInfo)
498   Если (FSoftObjectPath(SkelMesh) != InputInfo->GetSkeletalMesh())
500     Возвращает false
503 Иначе
503   Если (!SkelMesh && InputInfo && InputInfo->GetSkeletalMesh().IsValid())
505     Возвращает false
508 Возвращает true
```

<a id="sym-78444"></a>

## UMLDeformerModelInstance::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 511 · function

```
void UMLDeformerModelInstance::Tick(float DeltaTime,float ModelWeight)
```

AST · строки 511–542

```
515 Если (Model && !HasPostInitialized())
517   Вызывает PostMLDeformerComponentInit()
520 Объявляет — bool bExecuteCalled = false;
521 Если (ModelWeight > 0.0001f && IsCompatible() && HasValidTransforms() && SetupInputs())
526   Вызывает Execute(ModelWeight)
527   Объявляет — const bool bDrawDebugInputPoses = UE::MLDeformer::CVarMLDeformerDebugDrawInputPoses->GetBool();
528   Если (bDrawDebugInputPoses)
530     Вызывает DrawDebugInputPoses()
533   Записывает в bExecuteCalled значение true
535 Иначе
537   Вызывает HandleZeroModelWeight()
541 Вызывает PostTick(bExecuteCalled)
```

<a id="sym-78445"></a>

## UMLDeformerModelInstance::CopyDataFromCurrentDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 545 · function

```
void UMLDeformerModelInstance::CopyDataFromCurrentDebugActor()
```

AST · строки 545–568

```
547 Объявляет — UMLDeformerComponent* MLDeformerComponent = GetMLDeformerComponent();
548 Если (MLDeformerComponent)
551   Объявляет — const AActor* DebugActor = MLDeformerComponent->GetDebugActor();
552   Если (DebugActor == nullptr)
554     Завершает вызов без значения
558   Объявляет — UMLDeformerComponent* DebugMLDeformerComponent = nullptr;
559   Если (!Model->IsCompatibleDebugActor(DebugActor, &DebugMLDeformerComponent))
561     Завершает вызов без значения
563   Вызывает check(DebugMLDeformerComponent)
566   Вызывает CopyDataFromDebugActor(DebugActor, DebugMLDeformerComponent)
```

<a id="sym-78446"></a>

## UMLDeformerModelInstance::SetGroundTruthFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 570 · function

```
void UMLDeformerModelInstance::SetGroundTruthFrameIndex(int32 FrameIndex)
```

Выполняет присваивание GroundTruthFrameIndex из FrameIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 570–573

```
572 Записывает в GroundTruthFrameIndex значение FrameIndex
```

<a id="sym-78447"></a>

## UMLDeformerModelInstance::GetGroundTruthFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModelInstance.cpp, строка 575 · function

```
int32 UMLDeformerModelInstance::GetGroundTruthFrameIndex() const
```

AST · строки 575–578

```
577 Возвращает GroundTruthFrameIndex
```

<a id="sym-78448"></a>

## UE::MLDeformer::FMLDeformerModule::StartupModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModule.cpp, строка 18 · function

```
void UE::MLDeformer::FMLDeformerModule::StartupModule()
```

AST · строки 18–29

```
21 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("MLDeformerFramework"))->GetBaseDir(), TEXT("Shaders"));
22 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/MLDeformerFramework"), PluginShaderDir)
24 Записывает в CVarMLDeformerMaxLODLevels значение IConsoleManager::Get().RegisterConsoleVariable( TEXT("sg.MLDeformerMaxLODLevelsOnCook"), 8, TEXT("Limit the number of ML Deformer LOD levels that can be generated. Can be used to setup per device or platform limits. Minimum value is 1."), ECVF_Scalability)
```

<a id="sym-78449"></a>

## UE::MLDeformer::FMLDeformerModule::ShutdownModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerModule.cpp, строка 31 · function

```
void UE::MLDeformer::FMLDeformerModule::ShutdownModule()
```

AST · строки 31–35

```
33 Вызывает IConsoleManager::Get().UnregisterConsoleObject(CVarMLDeformerMaxLODLevels)
34 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-78450"></a>

## UMLDeformerMorphModel::UMLDeformerMorphModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 20 · function

```
UMLDeformerMorphModel::UMLDeformerMorphModel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-78451"></a>

## UMLDeformerMorphModel::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 25 · function

```
void UMLDeformerMorphModel::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 25–137

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMLDeformerMorphModel::Serialize)
29 Объявляет — bool bModifiedPropertiesForCook = false;
30 Объявляет — TArray<FVector3f> SavedMorphTargetDeltas;
31 Объявляет — auto ModifyPropertiesForCook = [this, &bModifiedPropertiesForCook, &SavedMorphTargetDeltas]() { bModifiedPropertiesForCook = true; SavedMorphTargetDeltas = MoveTemp(MorphTargetDeltas); MorphTargetDeltas.Empty(); };
38 Объявляет — auto RestorePropertiesForCook = [this, &bModifiedPropertiesForCook, &SavedMorphTargetDeltas]() { if (!bModifiedPropertiesForCook) { return; } MorphTargetDeltas = MoveTemp(SavedMorphTargetDeltas); };
47 Операция — ON_SCOPE_EXIT { if (GetRecoverStrippedDataAfterCook()) { RestorePropertiesForCook(); } }
55 Объявляет — int32 NumSaveLODs = 0;
56 Если (Archive.IsSaving())
59   Записывает в NumSaveLODs значение GetNumLODs()
60   Если (Archive.IsCooking())
62     Вызывает ModifyPropertiesForCook()
65     Объявляет — UE::MLDeformer::FMLDeformerModule& MLDeformerModule = FModuleManager::LoadModuleChecked<UE::MLDeformer::FMLDeformerModule>("MLDeformerFramework");
66     Объявляет — const int32 MaxLODLevels = FMath::Clamp(MLDeformerModule.GetMaxLODLevelsOnCookCVar().GetInt(), 1, 1000);
69     Записывает в NumSaveLODs значение FMath::Min3(NumSaveLODs, MaxLODLevels, GetMaxNumLODs())
71     Вызывает UE_LOGF(LogMLDeformer, Display, "Cooking MLD asset '%ls' with %d LOD levels", *GetFullName(), NumSaveLODs)
73   Иначе
76     Записывает в NumSaveLODs значение FMath::Min(NumSaveLODs, GetMaxNumLODs())
80 Вызывает Super::Serialize(Archive)
81 Вызывает Archive.UsingCustomVersion(UE::MLDeformer::FMLDeformerObjectVersion::GUID)
84 Объявляет — bool bHasMorphData = false;
85 Если (Archive.IsSaving())
88   Операция — Archive << NumSaveLODs
89   Цикл — for (int32 LOD = 0; LOD < NumSaveLODs; ++LOD)
91     Записывает в bHasMorphData значение GetMorphTargetSet(LOD).IsValid() ? GetMorphTargetSet(LOD)->MorphBuffers.IsMorphCPUDataValid() : false
92     Операция — Archive << bHasMorphData
95     Если (bHasMorphData)
97       Операция — Archive << GetMorphTargetSet(LOD)->MorphBuffers
102 Если (Archive.IsLoading())
105   Если (Archive.CustomVer(UE::MLDeformer::FMLDeformerObjectVersion::GUID) < UE::MLDeformer::FMLDeformerObjectVersion::LODSupportAdded)
107     Вызывает ClearMorphTargetSets()
108     Вызывает AddMorphSets(1)
109     Операция — Archive << bHasMorphData
112     Если (bHasMorphData)
114       Операция — Archive << GetMorphTargetSet(0)->MorphBuffers
117   Иначе
119     Объявляет — int32 NumLODs = 1;
120     Операция — Archive << NumLODs
122     Вызывает ClearMorphTargetSets()
123     Вызывает AddMorphSets(NumLODs)
125     Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
127       Операция — Archive << bHasMorphData
130       Если (bHasMorphData)
132         Операция — Archive << GetMorphTargetSet(LOD)->MorphBuffers
```

<a id="sym-78452"></a>

## UMLDeformerMorphModel::Serialize::__anon0b648f140102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 32 · function

```
UMLDeformerMorphModel::Serialize::__anon0b648f140102()
```

Лямбда AST · строки 32–36

```
31 Захват лямбды — [this, &bModifiedPropertiesForCook, &SavedMorphTargetDeltas]
33 Записывает в bModifiedPropertiesForCook значение true
34 Записывает в SavedMorphTargetDeltas значение MoveTemp(MorphTargetDeltas)
35 Вызывает MorphTargetDeltas.Empty()
```

<a id="sym-78453"></a>

## UMLDeformerMorphModel::Serialize::__anon0b648f140202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 39 · function

```
UMLDeformerMorphModel::Serialize::__anon0b648f140202()
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — [this, &bModifiedPropertiesForCook, &SavedMorphTargetDeltas]
40 Если (!bModifiedPropertiesForCook)
42   Завершает вызов без значения
44 Записывает в MorphTargetDeltas значение MoveTemp(SavedMorphTargetDeltas)
```

<a id="sym-78454"></a>

## UMLDeformerMorphModel::CreateInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 139 · function

```
UMLDeformerInputInfo * UMLDeformerMorphModel::CreateInputInfo()
```

AST · строки 139–142

```
141 Возвращает NewObject<UMLDeformerMorphModelInputInfo>(this, NAME_None, RF_Transactional)
```

<a id="sym-78455"></a>

## UMLDeformerMorphModel::PostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 144 · function

```
void UMLDeformerMorphModel::PostLoad()
```

AST · строки 144–165

```
146 Вызывает Super::PostLoad()
150 Объявляет — UMLDeformerInputInfo* CurrentInputInfo = GetInputInfo();
151 Если (CurrentInputInfo && !CurrentInputInfo->IsA<UMLDeformerMorphModelInputInfo>())
153   Объявляет — UMLDeformerMorphModelInputInfo* MorphInputInfo = Cast<UMLDeformerMorphModelInputInfo>(CreateInputInfo());
154   Вызывает MorphInputInfo->CopyMembersFrom(CurrentInputInfo)
155   Вызывает CurrentInputInfo->ConditionalBeginDestroy()
156   Вызывает check(MorphInputInfo)
157   Вызывает SetInputInfo(MorphInputInfo)
160 Вызывает UpdateStatistics()
162 Ветка препроцессора — #if WITH_EDITOR
163   Вызывает InvalidateMemUsage()
```

<a id="sym-78456"></a>

## UMLDeformerMorphModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 167 · function

```
void UMLDeformerMorphModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 167–180

```
169 Вызывает Super::GetAssetRegistryTags(Context)
171 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.ClampMorphWeights", bClampMorphWeights ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
172 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.InvertMaskChannel", bInvertMaskChannel? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
173 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.IncludeNormals", bIncludeNormals ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
174 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.NumMorphTargets", FString::FromInt(GetNumMorphTargets(0)), FAssetRegistryTag::TT_Numerical))
175 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.DeltaZeroThreshold", FString::Printf(TEXT("%f"), MorphDeltaZeroThreshold), FAssetRegistryTag::TT_Numerical))
176 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.CompressionLevel", FString::Printf(TEXT("%f"), MorphCompressionLevel), FAssetRegistryTag::TT_Numerical))
177 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.CompressedSize", FString::FromInt(CompressedMorphDataSizeInBytes), FAssetRegistryTag::TT_Numerical))
178 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.UncompressedSize", FString::FromInt(UncompressedMorphDataSizeInBytes), FAssetRegistryTag::TT_Numerical))
179 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.MorphModel.NumLODs", FString::FromInt(GetNumLODs()), FAssetRegistryTag::TT_Numerical))
```

<a id="sym-78457"></a>

## UMLDeformerMorphModel::GetNumMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 182 · function

```
int32 UMLDeformerMorphModel::GetNumMorphTargets(int32 LOD) const
```

AST · строки 182–189

```
184 Если (GetNumLODs() > LOD)
186   Возвращает GetMorphTargetSet(LOD).IsValid() ? GetMorphTargetSet(LOD)->MorphBuffers.GetNumMorphs() : 0
188 Возвращает 0
```

<a id="sym-78458"></a>

## UMLDeformerMorphModel::CanDynamicallyUpdateMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 191 · function

```
bool UMLDeformerMorphModel::CanDynamicallyUpdateMorphTargets() const
```

AST · строки 191–199

```
193 Если (GetNumBaseMeshVerts() > 0)
195   Возвращает (GetMorphTargetDeltas().Num() % GetNumBaseMeshVerts() == 0) || bHasOnlyEmptyMorphs
198 Возвращает false
```

<a id="sym-78459"></a>

## UMLDeformerMorphModel::CreateModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 201 · function

```
UMLDeformerModelInstance * UMLDeformerMorphModel::CreateModelInstance(UMLDeformerComponent * Component)
```

AST · строки 201–204

```
203 Возвращает NewObject<UMLDeformerMorphModelInstance>(Component)
```

<a id="sym-78460"></a>

## UMLDeformerMorphModel::SetMorphTargetDeltaFloats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 206 · function

```
void UMLDeformerMorphModel::SetMorphTargetDeltaFloats(const TArray<float> & Deltas)
```

AST · строки 206–209

```
208 Вызывает FloatArrayToVector3Array(Deltas, GetMorphTargetDeltas())
```

<a id="sym-78461"></a>

## UMLDeformerMorphModel::SetMorphTargetDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 211 · function

```
void UMLDeformerMorphModel::SetMorphTargetDeltas(const TArray<FVector3f> & Deltas)
```

Выполняет присваивание MorphTargetDeltas из Deltas. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в MorphTargetDeltas значение Deltas
```

<a id="sym-78462"></a>

## UMLDeformerMorphModel::ClearMorphTargetSets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 216 · function

```
void UMLDeformerMorphModel::ClearMorphTargetSets()
```

AST · строки 216–232

```
218 Объявляет — const int32 NumLODs = GetNumLODs();
219 Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
221   Если (GetMorphTargetSet(LOD).IsValid())
223     Объявляет — FMorphTargetVertexInfoBuffers& MorphBuffer = GetMorphTargetSet(LOD)->MorphBuffers;
224     Если (MorphBuffer.IsRHIInitialized() && MorphBuffer.IsInitialized())
226       Вызывает ReleaseResourceAndFlush(&MorphBuffer)
231 Вызывает MorphTargetSets.Empty()
```

<a id="sym-78463"></a>

## UMLDeformerMorphModel::AddMorphSets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 234 · function

```
void UMLDeformerMorphModel::AddMorphSets(int32 NumToAdd)
```

AST · строки 234–242

```
236 Цикл — for (int32 Index = 0; Index < NumToAdd; ++Index)
238   Объявляет — TSharedPtr<FExternalMorphSet> NewSet = MakeShared<FExternalMorphSet>();
239   Записывает в NewSet->Name значение GetClass()->GetFName()
240   Вызывает MorphTargetSets.Add(NewSet)
```

<a id="sym-78464"></a>

## UMLDeformerMorphModel::GetMorphTargetDeltaStartIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 244 · function

```
int32 UMLDeformerMorphModel::GetMorphTargetDeltaStartIndex(int32 MorphTargetIndex) const
```

AST · строки 244–252

```
246 Если (GetMorphTargetDeltas().Num() == 0)
248   Возвращает INDEX_NONE
251 Возвращает GetNumBaseMeshVerts() * MorphTargetIndex
```

<a id="sym-78465"></a>

## UMLDeformerMorphModel::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 254 · function

```
void UMLDeformerMorphModel::BeginDestroy()
```

AST · строки 254–265

```
256 Цикл — for (int32 LOD = 0; LOD < GetNumLODs(); ++LOD)
258   Если (GetMorphTargetSet(LOD).IsValid())
260     Вызывает BeginReleaseResource(&GetMorphTargetSet(LOD)->MorphBuffers)
263 Вызывает RenderCommandFence.BeginFence()
264 Вызывает Super::BeginDestroy()
```

<a id="sym-78466"></a>

## UMLDeformerMorphModel::IsReadyForFinishDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 267 · function

```
bool UMLDeformerMorphModel::IsReadyForFinishDestroy()
```

AST · строки 267–271

```
270 Возвращает Super::IsReadyForFinishDestroy() && RenderCommandFence.IsFenceComplete()
```

<a id="sym-78467"></a>

## UMLDeformerMorphModel::SetMorphTargetsErrorOrder

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 273 · function

```
void UMLDeformerMorphModel::SetMorphTargetsErrorOrder(const TArray<int32> & MorphTargetOrder,const TArray<float> & ErrorValues)
```

AST · строки 273–277

```
275 Записывает в MorphTargetErrorOrder значение MorphTargetOrder
276 Записывает в MorphTargetErrors значение ErrorValues
```

<a id="sym-78468"></a>

## UMLDeformerMorphModel::UpdateStatistics

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 279 · function

```
void UMLDeformerMorphModel::UpdateStatistics()
```

AST · строки 279–288

```
281 Записывает в CompressedMorphDataSizeInBytes значение 0
282 Объявляет — const int32 NumLODs = GetNumLODs();
283 Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
285   Обновляет CompressedMorphDataSizeInBytes операцией += с GetMorphTargetSet(LOD).IsValid() ? GetMorphTargetSet(LOD)->MorphBuffers.GetMorphDataSizeInBytes() : 0
287 Записывает в UncompressedMorphDataSizeInBytes значение GetMorphTargetDeltas().Num() * GetMorphTargetDeltas().GetTypeSize()
```

<a id="sym-78469"></a>

## UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 290 · function

```
void UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights(const TArray<FFloatInterval> & MinMaxValues)
```

Выполняет присваивание MorphTargetsMinMaxWeights из MinMaxValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в MorphTargetsMinMaxWeights значение MinMaxValues
```

<a id="sym-78470"></a>

## UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 295 · function

```
void UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights(const TArray<float> & MinValues,const TArray<float> & MaxValues)
```

AST · строки 295–307

```
297 Вызывает check(MinValues.Num() == MaxValues.Num())
298 Объявляет — const int32 NumWeights = MinValues.Num();
300 Вызывает MorphTargetsMinMaxWeights.Reset()
301 Вызывает MorphTargetsMinMaxWeights.AddUninitialized(NumWeights)
302 Цикл — for (int32 Index = 0; Index < MinValues.Num(); ++Index)
304   Записывает в MorphTargetsMinMaxWeights[Index].Min значение MinValues[Index]
305   Записывает в MorphTargetsMinMaxWeights[Index].Max значение MaxValues[Index]
```

<a id="sym-78471"></a>

## UMLDeformerMorphModel::ClampMorphTargetWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 309 · function

```
void UMLDeformerMorphModel::ClampMorphTargetWeights(TArrayView<float> WeightsArray)
```

AST · строки 309–321

```
311 Если (MorphTargetsMinMaxWeights.Num() != WeightsArray.Num())
313   Завершает вызов без значения
316 Цикл — for (int32 MorphIndex = 0; MorphIndex < WeightsArray.Num(); ++MorphIndex)
318   Объявляет — const FFloatInterval& MorphMinMax = MorphTargetsMinMaxWeights[MorphIndex];
319   Записывает в WeightsArray[MorphIndex] значение FMath::Clamp(WeightsArray[MorphIndex], MorphMinMax.Min, MorphMinMax.Max)
319   Операция — ;
```

<a id="sym-78472"></a>

## UMLDeformerMorphModel::GetMorphTargetErrorValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 323 · function

```
TArrayView<const float> UMLDeformerMorphModel::GetMorphTargetErrorValues() const
```

AST · строки 323–326

```
325 Возвращает MorphTargetErrors
```

<a id="sym-78473"></a>

## UMLDeformerMorphModel::GetMorphTargetErrorOrder

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 328 · function

```
TArrayView<const int32> UMLDeformerMorphModel::GetMorphTargetErrorOrder() const
```

AST · строки 328–331

```
330 Возвращает MorphTargetErrorOrder
```

<a id="sym-78474"></a>

## UMLDeformerMorphModel::GetMorphTargetError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 333 · function

```
float UMLDeformerMorphModel::GetMorphTargetError(int32 MorphIndex) const
```

Возвращает результат индексирования MorphTargetErrors значением MorphIndex. Проверка допустимости индекса внутри оператора [] зависит от типа MorphTargetErrors.

AST · строки 333–336

```
335 Возвращает MorphTargetErrors[MorphIndex]
```

<a id="sym-78475"></a>

## UMLDeformerMorphModel::SetMorphTargetError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 338 · function

```
void UMLDeformerMorphModel::SetMorphTargetError(int32 MorphIndex,float Error)
```

AST · строки 338–341

```
340 Записывает в MorphTargetErrors[MorphIndex] значение Error
```

<a id="sym-78476"></a>

## UMLDeformerMorphModel::GetGlobalMaskAttributeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 344 · function

```
FName UMLDeformerMorphModel::GetGlobalMaskAttributeName() const
```

AST · строки 344–347

```
346 Возвращает VertexAttributeName
```

<a id="sym-78477"></a>

## UMLDeformerMorphModel::UpdateMemoryUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 352 · function

```
void UMLDeformerMorphModel::UpdateMemoryUsage()
```

AST · строки 352–369

```
354 Вызывает Super::UpdateMemoryUsage()
358 Обновляет CookedAssetSizeInBytes операцией -= с UncompressedMorphDataSizeInBytes
359 Обновляет MemUsageInBytes операцией -= с UncompressedMorphDataSizeInBytes
364 Объявляет — const uint64 GPUMorphSize = GetCompressedMorphDataSizeInBytes();
365 Обновляет GPUMemUsageInBytes операцией += с GPUMorphSize
366 Обновляет CookedAssetSizeInBytes операцией += с GPUMorphSize
368 Обновляет EditorAssetSizeInBytes операцией += с CompressedMorphDataSizeInBytes
```

<a id="sym-78478"></a>

## UMLDeformerMorphModel::FinalizeMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 371 · function

```
void UMLDeformerMorphModel::FinalizeMorphTargets()
```

AST · строки 371–376

```
373 Вызывает GetMorphTargetDeltas().Empty()
374 Вызывает UpdateStatistics()
375 Вызывает UpdateMemoryUsage()
```

<a id="sym-78479"></a>

## UMLDeformerMorphModel::HasRawMorph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModel.cpp, строка 378 · function

```
bool UMLDeformerMorphModel::HasRawMorph() const
```

AST · строки 378–381

```
380 Возвращает !GetMorphTargetDeltas().IsEmpty()
```

<a id="sym-78480"></a>

## UMLDeformerMorphModelInputInfo::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInputInfo.cpp, строка 7 · function

```
void UMLDeformerMorphModelInputInfo::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 7–31

```
10 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11   Объявляет — TArray<float> InputItemMaskBufferBackup;
12   Объявляет — bool bProcessedDataOnCook = false;
13   Операция — ON_SCOPE_EXIT { UMLDeformerModel* Model = Cast<UMLDeformerModel>(GetOuter())
16   Если (bProcessedDataOnCook && Model && Model->GetRecoverStrippedDataAfterCook())
18     Записывает в InputItemMaskBuffer значение MoveTemp(InputItemMaskBufferBackup)
20   Фрагмент с неоднозначным синтаксисом — }
20   Операция — ;
22   Если (Archive.IsSaving() && Archive.IsCooking())
24     Записывает в InputItemMaskBufferBackup значение MoveTemp(InputItemMaskBuffer)
25     Вызывает InputItemMaskBuffer.Empty()
26     Записывает в bProcessedDataOnCook значение true
30 Вызывает Super::Serialize(Archive)
```

<a id="sym-78481"></a>

## UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInputInfo.cpp, строка 34 · function

```
TArray<float> & UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer()
```

Границы Ctags · строки 34–37

```
36 Возвращает InputItemMaskBuffer
```

<a id="sym-78482"></a>

## UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInputInfo.cpp, строка 39 · function

```
const TArray<float> & UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer() const
```

Границы Ctags · строки 39–42

```
41 Возвращает InputItemMaskBuffer
```

<a id="sym-78483"></a>

## UMLDeformerMorphModelInputInfo::GetMaskForItem

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInputInfo.cpp, строка 44 · function

```
const TArrayView<const float> UMLDeformerMorphModelInputInfo::GetMaskForItem(int32 MaskItemIndex) const
```

AST · строки 44–57

```
46 Объявляет — const UMLDeformerMorphModel* MorphModel = Cast<UMLDeformerMorphModel>(GetOuter());
47 Вызывает check(MorphModel)
49 Если (InputItemMaskBuffer.IsEmpty())
51   Возвращает TArrayView<const float>()
54 Объявляет — const int32 NumVerts = MorphModel->GetNumBaseMeshVerts();
55 Вызывает check(MaskItemIndex * NumVerts + NumVerts <= InputItemMaskBuffer.Num())
56 Возвращает TArrayView<const float>(&InputItemMaskBuffer[MaskItemIndex * NumVerts], NumVerts)
```

<a id="sym-78484"></a>

## UMLDeformerMorphModelInstance::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 13 · function

```
void UMLDeformerMorphModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

AST · строки 13–19

```
15 Вызывает Super::Init(SkelMeshComponent)
18 Записывает в ExternalMorphSetID значение NextFreeMorphSetID++
```

<a id="sym-78485"></a>

## UMLDeformerMorphModelInstance::IsValidForDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 21 · function

```
bool UMLDeformerMorphModelInstance::IsValidForDataProvider() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-78486"></a>

## UMLDeformerMorphModelInstance::PostTick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 26 · function

```
void UMLDeformerMorphModelInstance::PostTick(bool bExecuteCalled)
```

AST · строки 26–31

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Вызывает CopyDataFromCurrentDebugActor()
```

<a id="sym-78487"></a>

## UMLDeformerMorphModelInstance::GetExternalMorphSetID

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 33 · function

```
int32 UMLDeformerMorphModelInstance::GetExternalMorphSetID() const
```

AST · строки 33–36

```
35 Возвращает ExternalMorphSetID
```

<a id="sym-78488"></a>

## UMLDeformerMorphModelInstance::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 38 · function

```
void UMLDeformerMorphModelInstance::BeginDestroy()
```

AST · строки 38–56

```
41 Если (SkeletalMeshComponent)
43   Объявляет — const UMLDeformerMorphModel* MorphModel = Cast<UMLDeformerMorphModel>(Model);
44   Если (MorphModel)
46     Объявляет — const int32 NumLODs = SkeletalMeshComponent->GetNumLODs();
47     Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
49       Вызывает SkeletalMeshComponent->RemoveExternalMorphSet(LOD, ExternalMorphSetID)
51     Вызывает SkeletalMeshComponent->RefreshExternalMorphTargetWeights()
55 Вызывает Super::BeginDestroy()
```

<a id="sym-78489"></a>

## UMLDeformerMorphModelInstance::PostMLDeformerComponentInit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 58 · function

```
void UMLDeformerMorphModelInstance::PostMLDeformerComponentInit()
```

AST с фрагментами · строки 58–116

```
60 Если (HasPostInitialized())
62   Завершает вызов без значения
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMLDeformerMorphModelInstance::PostMLDeformerComponentInit)
67 Вызывает Super::PostMLDeformerComponentInit()
70 Объявляет — USkeletalMeshComponent* SkelMeshComponent = GetSkeletalMeshComponent();
71 Если (SkelMeshComponent && SkelMeshComponent->GetSkeletalMeshAsset())
74   Объявляет — UMLDeformerMorphModel* MorphModel = Cast<UMLDeformerMorphModel>(Model);
75   Вызывает check(MorphModel)
77   Вызывает check(IsInGameThread())
79   Объявляет — const int32 NumLODs = MorphModel->GetNumLODs();
80   Цикл — for (int32 LOD = 0; LOD < NumLODs; ++LOD)
82     Объявляет — TSharedPtr<FExternalMorphSet> MorphTargetSet = MorphModel->GetMorphTargetSet(LOD);
85     Вызывает SkelMeshComponent->AddExternalMorphSet(LOD, ExternalMorphSetID, MorphTargetSet)
88     Вызывает SkelMeshComponent->RefreshExternalMorphTargetWeights()
91     Ветка препроцессора — #if WITH_EDITOR
92       Вызывает MorphTargetSet->MorphBuffers.SetEmptyMorphCPUDataOnInitRHI(false)
93       Ветка препроцессора — #else
94         Вызывает MorphTargetSet->MorphBuffers.SetEmptyMorphCPUDataOnInitRHI(true)
100     Объявляет — FMorphTargetVertexInfoBuffers& MorphBuffers = MorphTargetSet->MorphBuffers;
101     Ветка препроцессора — #if WITH_EDITOR
102       Вызывает BeginReleaseResource(&MorphBuffers)
106     Если (MorphBuffers.IsMorphCPUDataValid() && MorphBuffers.GetNumMorphs() > 0)
110       Вызывает BeginInitResource(&MorphBuffers)
114   Вызывает SetHasPostInitialized(true)
```

<a id="sym-78490"></a>

## UMLDeformerMorphModelInstance::FindWeightData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 118 · function

```
FExternalMorphSetWeights * UMLDeformerMorphModelInstance::FindWeightData(int32 LOD) const
```

AST · строки 118–129

```
121 Если (!SkeletalMeshComponent || !SkeletalMeshComponent->IsValidExternalMorphSetLODIndex(LOD))
123   Возвращает nullptr
128 Возвращает SkeletalMeshComponent->GetExternalMorphWeights(LOD).MorphSets.Find(ExternalMorphSetID)
```

<a id="sym-78491"></a>

## UMLDeformerMorphModelInstance::HandleZeroModelWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerMorphModelInstance.cpp, строка 131 · function

```
void UMLDeformerMorphModelInstance::HandleZeroModelWeight()
```

AST · строки 131–144

```
133 Если (!SkeletalMeshComponent)
135   Завершает вызов без значения
138 Объявляет — const int32 LOD = SkeletalMeshComponent->GetPredictedLODLevel();
139 Объявляет — FExternalMorphSetWeights* WeightData = FindWeightData(LOD);
140 Если (WeightData)
142   Вызывает WeightData->ZeroWeights()
```

<a id="sym-78492"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::FMLDeformerPerfCounter

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 8 · function

```
UE::MLDeformer::FMLDeformerPerfCounter::FMLDeformerPerfCounter()
```

Передаёт управление SetHistorySize с аргументами 100. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает SetHistorySize(100)
```

<a id="sym-78493"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::SetHistorySize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 13 · function

```
void UE::MLDeformer::FMLDeformerPerfCounter::SetHistorySize(int32 NumHistoryItems)
```

AST · строки 13–18

```
15 Вызывает CycleHistory.Reset()
16 Вызывает CycleHistory.SetNumZeroed(NumHistoryItems)
17 Вызывает Reset()
```

<a id="sym-78494"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::BeginSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 20 · function

```
void UE::MLDeformer::FMLDeformerPerfCounter::BeginSample()
```

AST · строки 20–23

```
22 Записывает в StartTime значение FPlatformTime::Cycles()
```

<a id="sym-78495"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::EndSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 25 · function

```
void UE::MLDeformer::FMLDeformerPerfCounter::EndSample()
```

AST · строки 25–46

```
27 Записывает в Cycles значение FPlatformTime::Cycles() - StartTime
29 Если (NumSamples == 0 || (!CycleHistory.IsEmpty() && (NumSamples % CycleHistory.Num()) == 0))
31   Записывает в CyclesMin значение Cycles
32   Записывает в CyclesMax значение Cycles
34 Иначе
36   Записывает в CyclesMin значение FMath::Min<int32>(Cycles, CyclesMin)
37   Записывает в CyclesMax значение FMath::Max<int32>(Cycles, CyclesMax)
40 Если (!CycleHistory.IsEmpty())
42   Записывает в CycleHistory[NumSamples % CycleHistory.Num()] значение Cycles
45 Операция — NumSamples++
```

<a id="sym-78496"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCycles

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 48 · function

```
int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCycles() const
```

AST · строки 48–51

```
50 Возвращает Cycles
```

<a id="sym-78497"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMin

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 53 · function

```
int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMin() const
```

AST · строки 53–56

```
55 Возвращает CyclesMin
```

<a id="sym-78498"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMax

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 58 · function

```
int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMax() const
```

AST · строки 58–61

```
60 Возвращает CyclesMax
```

<a id="sym-78499"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesAverage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 63 · function

```
int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesAverage() const
```

AST · строки 63–77

```
65 Если (CycleHistory.IsEmpty() || NumSamples == 0)
67   Возвращает Cycles
70 Объявляет — int32 Sum = 0;
71 Объявляет — const int32 NumRecordedSamples = FMath::Min<int32>(NumSamples, CycleHistory.Num());
72 Цикл — for (int32 Index = 0; Index < NumRecordedSamples; ++Index)
74   Обновляет Sum операцией += с CycleHistory[Index]
76 Возвращает Sum / NumRecordedSamples
```

<a id="sym-78500"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetNumSamples

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 79 · function

```
int32 UE::MLDeformer::FMLDeformerPerfCounter::GetNumSamples() const
```

AST · строки 79–82

```
81 Возвращает NumSamples
```

<a id="sym-78501"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetHistorySize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 84 · function

```
int32 UE::MLDeformer::FMLDeformerPerfCounter::GetHistorySize() const
```

Возвращает результат CycleHistory.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает CycleHistory.Num()
```

<a id="sym-78502"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::Reset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerPerfCounter.cpp, строка 89 · function

```
void UE::MLDeformer::FMLDeformerPerfCounter::Reset()
```

AST · строки 89–94

```
91 Записывает в NumSamples значение 0
92 Записывает в CyclesMax значение 0
93 Записывает в CyclesMin значение 0
```

<a id="sym-78503"></a>

## UMLDeformerTrainingDataProcessorSettings::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerTrainingDataProcessorSettings.cpp, строка 14 · function

```
bool UMLDeformerTrainingDataProcessorSettings::IsValid(const USkeleton * Skeleton) const
```

AST · строки 14–63

```
16 Если (!Skeleton)
18   Возвращает false
22 Если (!bReduceFrames && !bRemixPoses)
24   Возвращает false
29 Объявляет — int32 NumValidAnims = 0;
30 Объявляет — int32 TotalNumFrames = 0;
31 Перебор — for (const FMLDeformerTrainingDataProcessorAnim& Anim : AnimList)
33   Если (Anim.bEnabled && Anim.AnimSequence.LoadSynchronous())
35     Объявляет — const USkeleton* AnimSkeleton = Anim.AnimSequence->GetSkeleton();
36     Если (AnimSkeleton == Skeleton)
38       Обновляет TotalNumFrames операцией += с Anim.AnimSequence->GetDataModel() ? Anim.AnimSequence->GetDataModel()->GetNumberOfFrames() : 0
39       Операция — NumValidAnims++
45 Если (NumValidAnims == 0)
47   Возвращает false
51 Если (TotalNumFrames == 0)
53   Возвращает false
57 Если (!OutputAnimSequence.LoadSynchronous())
59   Возвращает false
62 Возвращает true
```

<a id="sym-78504"></a>

## UMLDeformerTrainingDataProcessorSettings::FindSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerTrainingDataProcessorSettings.cpp, строка 65 · function

```
USkeleton * UMLDeformerTrainingDataProcessorSettings::FindSkeleton() const
```

AST · строки 65–73

```
67 Объявляет — UMLDeformerModel* Model = Cast<UMLDeformerModel>(GetOuter());
68 Если (Model)
70   Возвращает Model->GetSkeletalMesh() ? Model->GetSkeletalMesh()->GetSkeleton() : nullptr
72 Возвращает nullptr
```

<a id="sym-78505"></a>

## UMLDeformerTrainingDataProcessorSettings::GetNumInputAnimationFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Private/MLDeformerTrainingDataProcessorSettings.cpp, строка 75 · function

```
int32 UMLDeformerTrainingDataProcessorSettings::GetNumInputAnimationFrames() const
```

AST · строки 75–86

```
77 Объявляет — int32 NumFrames = 0;
78 Перебор — for (const FMLDeformerTrainingDataProcessorAnim& Anim : AnimList)
80   Если (Anim.bEnabled && Anim.AnimSequence.LoadSynchronous())
82     Обновляет NumFrames операцией += с Anim.AnimSequence->GetDataModel() ? Anim.AnimSequence->GetDataModel()->GetNumberOfFrames() : 0
85 Возвращает NumFrames
```

<a id="sym-78506"></a>

## UMLDeformerAsset::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerAsset.h, строка 26 · prototype

```
UE_API void UMLDeformerAsset::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0079.md#sym-78289)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78507"></a>

## UMLDeformerAsset::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerAsset.h, строка 27 · prototype

```
UE_API void UMLDeformerAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78290)

<a id="sym-78508"></a>

## UMLDeformerAsset::GetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerAsset.h, строка 34 · function

```
UMLDeformerModel * UMLDeformerAsset::GetModel() const
```

Возвращает результат Model.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Model.Get()
```

<a id="sym-78509"></a>

## UMLDeformerAsset::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerAsset.h, строка 40 · function

```
void UMLDeformerAsset::SetModel(UMLDeformerModel * InModel)
```

Выполняет присваивание Model из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в Model значение InModel
```

<a id="sym-78510"></a>

## UMLDeformerComponent::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 35 · prototype

```
UE_API void UMLDeformerComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78297)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78511"></a>

## UMLDeformerComponent::PreEditChange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 37 · prototype

```
UE_API void UMLDeformerComponent::PreEditChange(FProperty * Property)
```

[Разбор связанной реализации](symbols-0079.md#sym-78307)

<a id="sym-78512"></a>

## UMLDeformerComponent::PostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 38 · prototype

```
UE_API void UMLDeformerComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78308)

<a id="sym-78513"></a>

## UMLDeformerComponent::Activate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 43 · prototype

```
UE_API void UMLDeformerComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0079.md#sym-78301)

Комментарий исходника

```
UActorComponent overrides.
```

<a id="sym-78514"></a>

## UMLDeformerComponent::Deactivate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 44 · prototype

```
UE_API void UMLDeformerComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0079.md#sym-78302)

<a id="sym-78515"></a>

## UMLDeformerComponent::SetupComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 52 · prototype

```
UE_API void UMLDeformerComponent::SetupComponent(UMLDeformerAsset * InDeformerAsset,USkeletalMeshComponent * InSkelMeshComponent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78293)

Комментарий исходника

```
Setup the ML Deformer, by picking the deformer asset and skeletal mesh component. 
@param InDeformerAsset The ML Deformer asset to apply to the specified skeletal mesh component.	 
@param InSkelMeshComponent The skeletal mesh component to apply the specified deformer to.
```

<a id="sym-78516"></a>

## UMLDeformerComponent::GetWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 59 · function

```
float UMLDeformerComponent::GetWeight() const
```

AST · строки 59–59

```
59 Возвращает Weight
```

<a id="sym-78517"></a>

## UMLDeformerComponent::SetWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 70 · function

```
void UMLDeformerComponent::SetWeight(float NormalizedWeightValue)
```

Передаёт управление SetWeightInternal с аргументами NormalizedWeightValue. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает SetWeightInternal(NormalizedWeightValue)
```

<a id="sym-78518"></a>

## UMLDeformerComponent::SetQualityLevel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 82 · function

```
void UMLDeformerComponent::SetQualityLevel(int32 InQualityLevel)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-78519"></a>

## UMLDeformerComponent::GetQualityLevel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 94 · function

```
int32 UMLDeformerComponent::GetQualityLevel() const
```

AST · строки 94–94

```
94 Возвращает 0
```

<a id="sym-78520"></a>

## UMLDeformerComponent::GetDeformerAsset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 101 · function

```
UMLDeformerAsset * UMLDeformerComponent::GetDeformerAsset() const
```

AST · строки 101–101

```
101 Возвращает DeformerAsset
```

<a id="sym-78521"></a>

## UMLDeformerComponent::SetDeformerAsset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 109 · function

```
void UMLDeformerComponent::SetDeformerAsset(UMLDeformerAsset * InDeformerAsset)
```

Передаёт управление SetDeformerAssetInternal с аргументами InDeformerAsset. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает SetDeformerAssetInternal(InDeformerAsset)
```

<a id="sym-78522"></a>

## UMLDeformerComponent::FindSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 119 · prototype

```
UE_API USkeletalMeshComponent * UMLDeformerComponent::FindSkeletalMeshComponent(const UMLDeformerAsset * const Asset) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78299)

Комментарий исходника

```
Find the skeletal mesh component to apply the deformer on.
This will return the skeletal mesh component (on this actor) which uses the same skeletal mesh as the passed in ML Deformer asset was trained on.
If there is no such skeletal mesh component then it will return a nullptr.
@param Asset The ML Deformer asset to search a component for.
@return The skeletal mesh component that would be the best.
```

<a id="sym-78523"></a>

## UMLDeformerComponent::GetModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 127 · function

```
UMLDeformerModelInstance * UMLDeformerComponent::GetModelInstance() const
```

AST · строки 127–127

```
127 Возвращает ModelInstance
```

<a id="sym-78524"></a>

## UMLDeformerComponent::GetSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 135 · function

```
USkeletalMeshComponent * UMLDeformerComponent::GetSkeletalMeshComponent() const
```

Возвращает результат SkelMeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает SkelMeshComponent.Get()
```

<a id="sym-78525"></a>

## UMLDeformerComponent::UpdateSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 139 · prototype

```
UE_API void UMLDeformerComponent::UpdateSkeletalMeshComponent()
```

[Разбор связанной реализации](symbols-0079.md#sym-78300)

Комментарий исходника

```
Find the skeletal mesh component that this deformer should work on, and set it as our target component.
```

<a id="sym-78526"></a>

## UMLDeformerComponent::GetFinalMLDeformerWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 148 · prototype

```
UE_API float UMLDeformerComponent::GetFinalMLDeformerWeight() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78303)

Комментарий исходника

```
Get the final weight that is used when applying the ML Deformer.
Some console command might override the weight that was set to this component. This method will
return the real weight that will be applied, after console command modifications are applied as well.
So this is the actual final weight used on the ML Deformer.
@return The ML Deformer weight value that is used to deform the mesh, where 0 means it is not doing any deformations and 1 means it is fully active.
```

<a id="sym-78527"></a>

## UMLDeformerComponent::SetSuppressMeshDeformerLogWarnings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 155 · function

```
void UMLDeformerComponent::SetSuppressMeshDeformerLogWarnings(bool bSuppress)
```

Выполняет присваивание bSuppressMeshDeformerLogWarnings из bSuppress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–155

```
155 Записывает в bSuppressMeshDeformerLogWarnings значение bSuppress
```

<a id="sym-78528"></a>

## UMLDeformerComponent::GetTickPerfCounter

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 161 · function

```
const UE::MLDeformer::FMLDeformerPerfCounter & UMLDeformerComponent::GetTickPerfCounter() const
```

Границы Ctags · строки 161–161

```
161 Возвращает TickPerfCounter
```

<a id="sym-78529"></a>

## UMLDeformerComponent::GetDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 163 · function

```
TObjectPtr<AActor> UMLDeformerComponent::GetDebugActor() const
```

AST · строки 163–163

```
163 Возвращает DebugActor
```

<a id="sym-78530"></a>

## UMLDeformerComponent::SetDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 164 · function

```
void UMLDeformerComponent::SetDebugActor(TObjectPtr<AActor> Actor)
```

Выполняет присваивание DebugActor из Actor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в DebugActor значение Actor
```

<a id="sym-78531"></a>

## UMLDeformerComponent::GetDeformerAssetPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 168 · function

```
FName UMLDeformerComponent::GetDeformerAssetPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerComponent, DeformerAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerComponent, DeformerAsset)
```

<a id="sym-78532"></a>

## UMLDeformerComponent::GetWeightPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 169 · function

```
FName UMLDeformerComponent::GetWeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerComponent, Weight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerComponent, Weight)
```

<a id="sym-78533"></a>

## UMLDeformerComponent::TickComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 173 · prototype

```
UE_API void UMLDeformerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0079.md#sym-78304)

Комментарий исходника

```
AActorComponent overrides.
```

<a id="sym-78534"></a>

## UMLDeformerComponent::SetWeightInternal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 177 · prototype

```
UE_API void UMLDeformerComponent::SetWeightInternal(const float NormalizedWeightValue)
```

[Разбор связанной реализации](symbols-0079.md#sym-78305)

Комментарий исходника

```
Set the ML Deformer weight.
```

<a id="sym-78535"></a>

## UMLDeformerComponent::SetDeformerAssetInternal

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 180 · prototype

```
UE_API void UMLDeformerComponent::SetDeformerAssetInternal(UMLDeformerAsset * const InDeformerAsset)
```

[Разбор связанной реализации](symbols-0079.md#sym-78306)

Комментарий исходника

```
Set the ML Deformer asset.
```

<a id="sym-78536"></a>

## UMLDeformerComponent::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 188 · prototype

```
UE_API void UMLDeformerComponent::Init()
```

[Разбор связанной реализации](symbols-0079.md#sym-78292)

Комментарий исходника

```
Initialize the component. 
This releases any existing deformer instance that is active, and creates a new one.
It then also calls PostMLDeformerComponentInit.
This method is called automatically by SetupComponent.
```

<a id="sym-78537"></a>

## UMLDeformerComponent::BindDelegates

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 190 · prototype

```
UE_API void UMLDeformerComponent::BindDelegates()
```

[Разбор связанной реализации](symbols-0079.md#sym-78294)

<a id="sym-78538"></a>

## UMLDeformerComponent::UnbindDelegates

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 191 · prototype

```
UE_API void UMLDeformerComponent::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0079.md#sym-78296)

<a id="sym-78539"></a>

## UMLDeformerComponent::ReleaseModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerComponent.h, строка 192 · prototype

```
UE_API void UMLDeformerComponent::ReleaseModelInstance()
```

[Разбор связанной реализации](symbols-0079.md#sym-78298)

<a id="sym-78540"></a>

## FMLDeformerCurveReference::FMLDeformerCurveReference

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerCurveReference.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FMLDeformerCurveReference::FMLDeformerCurveReference(const FName & InCurveName=NAME_None)
```

AST · строки 17–20

```
18 Инициализирует — : CurveName(InCurveName)
19 Пустое тело функции.
```

<a id="sym-78541"></a>

## FMLDeformerCurveReference::operator ==

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerCurveReference.h, строка 22 · function

```
bool FMLDeformerCurveReference::operator ==(const FMLDeformerCurveReference & Other) const
```

AST · строки 22–25

```
24 Возвращает (CurveName == Other.CurveName)
```

<a id="sym-78542"></a>

## FMLDeformerCurveReference::operator !=

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerCurveReference.h, строка 27 · function

```
bool FMLDeformerCurveReference::operator !=(const FMLDeformerCurveReference & Other) const
```

AST · строки 27–30

```
29 Возвращает (CurveName != Other.CurveName)
```

<a id="sym-78543"></a>

## operator <<

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerCurveReference.h, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FMLDeformerCurveReference & C)
```

Границы Ctags · строки 32–36

```
34 Операция — Ar << C.CurveName
35 Возвращает Ar
```

<a id="sym-78544"></a>

## FMLDeformerCurveReference::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerCurveReference.h, строка 38 · function

```
bool FMLDeformerCurveReference::Serialize(FArchive & Ar)
```

AST · строки 38–42

```
40 Операция — Ar << *this
41 Возвращает true
```

<a id="sym-78545"></a>

## UE::MLDeformer::GetGeomCacheErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheHelpers.h, строка 37 · prototype

```
FText UE::MLDeformer::GetGeomCacheErrorText(USkeletalMesh * InSkeletalMesh,UGeometryCache * InGeomCache)
```

[Разбор связанной реализации](symbols-0079.md#sym-78322)

Комментарий исходника

```
Check whether the geometry cache has any issues when used in combination with a given skeletal mesh.
Please note that this does not check the actual geometry data for matching vertex counts.
What it does check is if the geometry cache has geometry at all, and whether it has imported vertex numbers 
and whether flattened tracks was enabled, while there are multiple meshes in the skeletal mesh.
@param InSkeletalMesh The skeletal mesh that is being used.
@param InGeomCache The geometry cache that is being used.
@return The error text in case there are errors, or an empty text object in case there were no errors.
```

<a id="sym-78546"></a>

## UE::MLDeformer::GetGeomCacheAnimSequenceErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheHelpers.h, строка 46 · prototype

```
FText UE::MLDeformer::GetGeomCacheAnimSequenceErrorText(const UGeometryCache * InGeomCache,const UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-0079.md#sym-78329)

Комментарий исходника

```
Check for any issues between a geometry cache and an anim sequence when used together.
This will check if the duration of both are the same or not.
@param InGeomCache The geometry cache object.
@param InAnimSequence The animation sequence object.
@return The error text in case there are errors, or an empty text object in case there were no errors.
```

<a id="sym-78547"></a>

## UE::MLDeformer::GetGeomCacheMeshMappingErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheHelpers.h, строка 56 · prototype

```
FText UE::MLDeformer::GetGeomCacheMeshMappingErrorText(USkeletalMesh * InSkelMesh,UGeometryCache * InGeomCache)
```

[Разбор связанной реализации](symbols-0079.md#sym-78323)

Комментарий исходника

```
Check for any mesh related issues between a skeletal mesh and geometry cache.
This will check if the Skeletal Mesh contains all meshes that are required for the geometry cache tracks.
It also checks for vertex count mismatches.
@param InSkelMesh The skeletal mesh object.
@param InGeomCache The geometry cache object.
@return The error text in case there are errors, or an empty text object in case there were no errors.
```

<a id="sym-78548"></a>

## UE::MLDeformer::ExtractNumImportedGeomCacheVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheHelpers.h, строка 65 · prototype

```
int32 UE::MLDeformer::ExtractNumImportedGeomCacheVertices(UGeometryCache * GeometryCache)
```

[Разбор связанной реализации](symbols-0079.md#sym-78328)

Комментарий исходника

```
Get the number of imported geometry cache vertices.
Imported vertices are the vertex count as you see in the DCC, so a cube would have 8.
This is different from the render vertex count.
@param GeometryCache The geometry cache to get the imported vertex count for.
@return The number of vertices as seen in the DCC, so for example 8 for a cube.
```

<a id="sym-78549"></a>

## UE::MLDeformer::GenerateGeomCacheMeshMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheHelpers.h, строка 79 · prototype

```
void UE::MLDeformer::GenerateGeomCacheMeshMappings(USkeletalMesh * SkelMesh,UGeometryCache * GeomCache,TArray<FMLDeformerGeomCacheMeshMapping> & OutMeshMappings,TArray<FString> & OutFailedImportedMeshNames,TArray<FString> & OutVertexMisMatchNames,bool bSuppressLog=false)
```

[Разбор связанной реализации](symbols-0079.md#sym-78325)

Комментарий исходника

```
Generate the mapping between geometry cache tracks and meshes inside a specific skeletal mesh.
This will check if the Skeletal Mesh contains all meshes that are required for the geometry cache tracks.
It also checks for vertex count mismatches.
This function is called by the GetGeomCacheMeshMappingErrorText function, in case you are just interested in the error checking part.
@param SkelMesh The skeletal mesh object.
@param GeomCache The geometry cache object.
@param OutMeshMapping The mapping that will be generated. This information maps each geometry cache map with a given compatible mesh inside a skeletal mesh.
@param OutFailedImportedMeshNames The array of geometry cache track names for which no mesh could be found inside the skeletal mesh object.
@param OutVertexMisMatchNames The array of geometry cache track names for which the vertex counts didn't match the related meshes inside the skeletal mesh.	 
@param bSuppressLog Set to true to suppress any log messages.
```

<a id="sym-78550"></a>

## UE::MLDeformer::SampleGeomCachePositionsAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheHelpers.h, строка 92 · prototype

```
void UE::MLDeformer::SampleGeomCachePositionsAtFrame(int32 InLODIndex,int32 FrameIndex,const TArray<FMLDeformerGeomCacheMeshMapping> & InMeshMappings,const USkeletalMesh * InSkelMesh,const UGeometryCache * InGeometryCache,const FTransform & InAlignmentTransform,TArray<FVector3f> & OutPositions)
```

Комментарий исходника

```
Sample the vertex position data of a geometry cache, at a given time stamp.
This basically allows you to sample ground truth or training target vertex positions.
@param InLODIndex The LOD level to sample for.
@param FrameIndex The frame number to sample.
@param InMeshMappings The geometry cache to skeletal mesh mappings, which can be generated using the GenerateGeomCacheMeshMappings method.
@param InSkelMesh The skeletal mesh object.
@param InGeometryCache The geometry cache object.
@param InAlignmentTransform This is the transformation that will be applied on the sampled positions, as post process. This can be used to rotate or scale the position data.
@param OutPositions The resulting positions, as sampled at the specified time. This array will be resized internally.
```

<a id="sym-78551"></a>

## UMLDeformerGeomCacheModel::PostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 33 · prototype

```
UE_API void UMLDeformerGeomCacheModel::PostLoad()
```

[Разбор связанной реализации](symbols-0079.md#sym-78330)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78552"></a>

## UMLDeformerGeomCacheModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 34 · prototype

```
UE_API void UMLDeformerGeomCacheModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78331)

<a id="sym-78553"></a>

## UMLDeformerGeomCacheModel::HasTrainingGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 39 · prototype

```
UE_API bool UMLDeformerGeomCacheModel::HasTrainingGroundTruth() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78334)

<a id="sym-78554"></a>

## UMLDeformerGeomCacheModel::SampleGroundTruthPositionsAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 40 · prototype

```
UE_API void UMLDeformerGeomCacheModel::SampleGroundTruthPositionsAtFrame(int32 FrameIndex,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0079.md#sym-78335)

<a id="sym-78555"></a>

## UMLDeformerGeomCacheModel::SampleGroundTruthPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 41 · prototype

```
UE_API void UMLDeformerGeomCacheModel::SampleGroundTruthPositions(float SampleTime,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0079.md#sym-78336)

<a id="sym-78556"></a>

## UMLDeformerGeomCacheModel::UpdateNumTargetMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 44 · prototype

```
UE_API void UMLDeformerGeomCacheModel::UpdateNumTargetMeshVertices()
```

[Разбор связанной реализации](symbols-0079.md#sym-78332)

<a id="sym-78557"></a>

## UMLDeformerGeomCacheModel::GetGeomCacheVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 51 · prototype

```
UE_API UMLDeformerGeomCacheVizSettings * UMLDeformerGeomCacheModel::GetGeomCacheVizSettings() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78333)

Комментарий исходника

```
Get the visualization settings, already cast to a UMLDeformerGeomCacheVizSettings type.
@return A pointer to the visualization settings.
```

<a id="sym-78558"></a>

## UMLDeformerGeomCacheModel::GetGeomCacheMeshMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 61 · function

```
TArray<UE::MLDeformer::FMLDeformerGeomCacheMeshMapping> & UMLDeformerGeomCacheModel::GetGeomCacheMeshMappings()
```

Границы Ctags · строки 61–61

```
61 Возвращает MeshMappings
```

<a id="sym-78559"></a>

## UMLDeformerGeomCacheModel::GetGeomCacheMeshMappings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 62 · function

```
const TArray<UE::MLDeformer::FMLDeformerGeomCacheMeshMapping> & UMLDeformerGeomCacheModel::GetGeomCacheMeshMappings() const
```

Границы Ctags · строки 62–62

```
62 Возвращает MeshMappings
```

<a id="sym-78560"></a>

## UMLDeformerGeomCacheModel::GetTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 64 · function

```
TArray<FMLDeformerGeomCacheTrainingInputAnim> & UMLDeformerGeomCacheModel::GetTrainingInputAnims()
```

Границы Ctags · строки 64–64

```
64 Возвращает TrainingInputAnims
```

<a id="sym-78561"></a>

## UMLDeformerGeomCacheModel::GetTrainingInputAnims

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 65 · function

```
const TArray<FMLDeformerGeomCacheTrainingInputAnim> & UMLDeformerGeomCacheModel::GetTrainingInputAnims() const
```

Границы Ctags · строки 65–65

```
65 Возвращает TrainingInputAnims
```

<a id="sym-78562"></a>

## UMLDeformerGeomCacheModel::GetTrainingInputAnimsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheModel.h, строка 67 · function

```
FName UMLDeformerGeomCacheModel::GetTrainingInputAnimsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerGeomCacheModel, TrainingInputAnims. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerGeomCacheModel, TrainingInputAnims)
```

<a id="sym-78563"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetNumFramesToSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 25 · prototype

```
UE_API int32 FMLDeformerGeomCacheTrainingInputAnim::GetNumFramesToSample() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78337)

Комментарий исходника

```
FMLDeformerTrainingInputAnim overrides
```

<a id="sym-78564"></a>

## FMLDeformerGeomCacheTrainingInputAnim::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 26 · prototype

```
UE_API bool FMLDeformerGeomCacheTrainingInputAnim::IsValid() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78338)

<a id="sym-78565"></a>

## FMLDeformerGeomCacheTrainingInputAnim::ExtractNumAnimFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 27 · prototype

```
UE_API int32 FMLDeformerGeomCacheTrainingInputAnim::ExtractNumAnimFrames() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78339)

<a id="sym-78566"></a>

## FMLDeformerGeomCacheTrainingInputAnim::SetGeometryCache

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 30 · function

```
void FMLDeformerGeomCacheTrainingInputAnim::SetGeometryCache(TSoftObjectPtr<UGeometryCache> GeomCache)
```

Выполняет присваивание GeometryCache из GeomCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в GeometryCache значение GeomCache
```

<a id="sym-78567"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCache

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 32 · function

```
const UGeometryCache * FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCache() const
```

Возвращает результат GeometryCache.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GeometryCache.LoadSynchronous()
```

<a id="sym-78568"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCache

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 33 · function

```
UGeometryCache * FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCache()
```

Возвращает результат GeometryCache.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает GeometryCache.LoadSynchronous()
```

<a id="sym-78569"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCacheSoftObjectPtr

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 34 · function

```
TSoftObjectPtr<UGeometryCache> & FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCacheSoftObjectPtr()
```

Границы Ctags · строки 34–34

```
34 Возвращает GeometryCache
```

<a id="sym-78570"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCacheSoftObjectPtr

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 35 · function

```
const TSoftObjectPtr<UGeometryCache> & FMLDeformerGeomCacheTrainingInputAnim::GetGeometryCacheSoftObjectPtr() const
```

Границы Ctags · строки 35–35

```
35 Возвращает GeometryCache
```

<a id="sym-78571"></a>

## FMLDeformerGeomCacheTrainingInputAnim::GetGeomCachePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheTrainingInputAnim.h, строка 36 · function

```
FName FMLDeformerGeomCacheTrainingInputAnim::GetGeomCachePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerGeomCacheTrainingInputAnim, GeometryCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerGeomCacheTrainingInputAnim, GeometryCache)
```

<a id="sym-78572"></a>

## UMLDeformerGeomCacheVizSettings::HasTestGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheVizSettings.h, строка 25 · function

```
bool UMLDeformerGeomCacheVizSettings::HasTestGroundTruth() const
```

AST · строки 25–25

```
25 Возвращает (GetTestGroundTruth() != nullptr)
```

<a id="sym-78573"></a>

## UMLDeformerGeomCacheVizSettings::GetTestGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheVizSettings.h, строка 32 · function

```
UGeometryCache * UMLDeformerGeomCacheVizSettings::GetTestGroundTruth() const
```

Возвращает результат GroundTruth.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GroundTruth.LoadSynchronous()
```

<a id="sym-78574"></a>

## UMLDeformerGeomCacheVizSettings::SetTestGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheVizSettings.h, строка 38 · function

```
void UMLDeformerGeomCacheVizSettings::SetTestGroundTruth(TSoftObjectPtr<UGeometryCache> InGroundTruth)
```

Выполняет присваивание GroundTruth из InGroundTruth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в GroundTruth значение InGroundTruth
```

<a id="sym-78575"></a>

## UMLDeformerGeomCacheVizSettings::GetTestGroundTruthPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGeomCacheVizSettings.h, строка 41 · function

```
FName UMLDeformerGeomCacheVizSettings::GetTestGroundTruthPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerGeomCacheVizSettings, GroundTruth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerGeomCacheVizSettings, GroundTruth)
```

<a id="sym-78576"></a>

## UMLDeformerGraphDebugDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 34 · prototype

```
UE_API FString UMLDeformerGraphDebugDataInterface::GetDisplayName() const
```

Комментарий исходника

```
UOptimusComputeDataInterface overrides.
```

<a id="sym-78577"></a>

## UMLDeformerGraphDebugDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 35 · prototype

```
UE_API TArray<FOptimusCDIPinDefinition> UMLDeformerGraphDebugDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78340)

<a id="sym-78578"></a>

## UMLDeformerGraphDebugDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 36 · prototype

```
UE_API TSubclassOf<UActorComponent> UMLDeformerGraphDebugDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78341)

<a id="sym-78579"></a>

## UMLDeformerGraphDebugDataInterface::GetClassName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 40 · function

```
TCHAR const * UMLDeformerGraphDebugDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "MLDeformerGraphDebugData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("MLDeformerGraphDebugData")
```

<a id="sym-78580"></a>

## UMLDeformerGraphDebugDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 41 · function

```
bool UMLDeformerGraphDebugDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-78581"></a>

## UMLDeformerGraphDebugDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 42 · prototype

```
UE_API void UMLDeformerGraphDebugDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78342)

<a id="sym-78582"></a>

## UMLDeformerGraphDebugDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 43 · prototype

```
UE_API void UMLDeformerGraphDebugDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & OutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78344)

<a id="sym-78583"></a>

## UMLDeformerGraphDebugDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 44 · prototype

```
UE_API TCHAR const * UMLDeformerGraphDebugDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78345)

<a id="sym-78584"></a>

## UMLDeformerGraphDebugDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 45 · prototype

```
UE_API void UMLDeformerGraphDebugDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78346)

<a id="sym-78585"></a>

## UMLDeformerGraphDebugDataInterface::GetHLSL

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 46 · prototype

```
UE_API void UMLDeformerGraphDebugDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78347)

<a id="sym-78586"></a>

## UMLDeformerGraphDebugDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 47 · prototype

```
UE_API UComputeDataProvider * UMLDeformerGraphDebugDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78348)

<a id="sym-78587"></a>

## UMLDeformerGraphDebugDataProvider::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 62 · function

```
void UMLDeformerGraphDebugDataProvider::Init()
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-78588"></a>

## UMLDeformerGraphDebugDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 65 · prototype

```
UE_API FComputeDataProviderRenderProxy * UMLDeformerGraphDebugDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78349)

Комментарий исходника

```
UComputeDataProvider overrides.
```

<a id="sym-78589"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::FMLDeformerGraphDebugDataProviderProxy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 84 · prototype

```
UE_API UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::FMLDeformerGraphDebugDataProviderProxy(UMLDeformerComponent * DeformerComponent,UMLDeformerAsset * DeformerAsset,UMLDeformerGraphDebugDataProvider * InProvider)
```

[Разбор связанной реализации](symbols-0079.md#sym-78350)

<a id="sym-78590"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 86 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions()
```

[Разбор связанной реализации](symbols-0079.md#sym-78351)

<a id="sym-78591"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 89 · prototype

```
UE_API bool UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78352)

Комментарий исходника

```
FComputeDataProviderRenderProxy overrides.
```

<a id="sym-78592"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 90 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0079.md#sym-78353)

<a id="sym-78593"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 91 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0079.md#sym-78354)

<a id="sym-78594"></a>

## UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::GetGroundTruthPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerGraphDebugDataInterface.h, строка 94 · function

```
TArray<FVector3f> & UE::MLDeformer::FMLDeformerGraphDebugDataProviderProxy::GetGroundTruthPositions()
```

Границы Ctags · строки 94–94

```
94 Возвращает GroundTruthPositions
```

<a id="sym-78595"></a>

## UMLDeformerInputInfo::~UMLDeformerInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 27 · prototype

```
UMLDeformerInputInfo::~UMLDeformerInputInfo()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78596"></a>

## UMLDeformerInputInfo::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 30 · prototype

```
UE_API void UMLDeformerInputInfo::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78356)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78597"></a>

## UMLDeformerInputInfo::OnPostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 36 · prototype

```
UE_API void UMLDeformerInputInfo::OnPostLoad()
```

[Разбор связанной реализации](symbols-0079.md#sym-78357)

Комментарий исходника

```
This method is executed post loading of the ML Deformer asset.
```

<a id="sym-78598"></a>

## UMLDeformerInputInfo::IsCompatible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 45 · prototype

```
UE_API bool UMLDeformerInputInfo::IsCompatible(USkeletalMesh * InSkeletalMesh) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78373)

Комментарий исходника

```
Check whether the current inputs are compatible with a given skeletal mesh.
For a more extensive check, please use IsCompatible that takes a USkeletalMeshComponent as parameter.
@param InSkeletalMesh The skeletal mesh to check compatibility with. This may not be a nullptr.
@return Returns true when we can safely apply the ML Deformer to a character using this skeletal mesh, otherwise false is returned.
@note Use GenerateCompatibilityErrorString to get the error report.
```

<a id="sym-78599"></a>

## UMLDeformerInputInfo::IsCompatible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 53 · prototype

```
UE_API bool UMLDeformerInputInfo::IsCompatible(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78372)

Комментарий исходника

```
Check whether the current inputs are compatible with a given skeletal mesh component.
@param InSkeletalMeshComponent The skeletal mesh to check compatibility with. This may not be a nullptr.
@return Returns true when we can safely apply the ML Deformer to a character using this skeletal mesh, otherwise false is returned.
@note Use GenerateCompatibilityErrorString to get the error report.
```

<a id="sym-78600"></a>

## UMLDeformerInputInfo::Reset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 59 · prototype

```
UE_API void UMLDeformerInputInfo::Reset()
```

[Разбор связанной реализации](symbols-0079.md#sym-78355)

Комментарий исходника

```
Clear all contents.
This can clear the list of all bone and curves that are part of this input info.
```

<a id="sym-78601"></a>

## UMLDeformerInputInfo::GenerateCompatibilityErrorString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 68 · prototype

```
UE_API FString UMLDeformerInputInfo::GenerateCompatibilityErrorString(USkeletalMesh * InSkeletalMesh) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78376)

Комментарий исходника

```
Get the compatibility error report.
@param InSkeletalMesh The skeletal mesh to check compatibility with.
@return Returns an empty string in case there are no compatibility issues, otherwise it contains a string that describes the issue(s).
        In case a nullptr is passed as SkeletalMesh parameter, an empty string is returned.
```

<a id="sym-78602"></a>

## UMLDeformerInputInfo::GenerateCompatibilityErrorString

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 76 · prototype

```
UE_API FString UMLDeformerInputInfo::GenerateCompatibilityErrorString(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78375)

Комментарий исходника

```
Get the compatibility error report.
@param InSkeletalMeshComponent The skeletal mesh component to check compatibility with.
@return Returns an empty string in case there are no compatibility issues, otherwise it contains a string that describes the issue(s).
        In case a nullptr is passed as SkeletalMeshComponent parameter, an empty string is returned.
```

<a id="sym-78603"></a>

## UMLDeformerInputInfo::IsEmpty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 83 · prototype

```
UE_API bool UMLDeformerInputInfo::IsEmpty() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78359)

Комментарий исходника

```
Check whether we have any training inputs or not.
This happens when there are no bones or curves to use as inputs.
@return Returns true when there are no bones or curves specified as inputs.
```

<a id="sym-78604"></a>

## UMLDeformerInputInfo::CalcNumNeuralNetInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 91 · prototype

```
UE_API int32 UMLDeformerInputInfo::CalcNumNeuralNetInputs(int32 NumFloatsPerBone,int32 NumFloatsPerCurve) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78381)

Комментарий исходника

```
Calculate how many inputs this input info generates for the neural network.
@param NumFloatsPerBone The number of floats used per bone.
@param NumFloatsPerCurve The number of floats per curve. This can be used when padding is used on curve values.
@return THe number of input float values to the neural network.
```

<a id="sym-78605"></a>

## UMLDeformerInputInfo::CopyMembersFrom

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 97 · prototype

```
UE_API void UMLDeformerInputInfo::CopyMembersFrom(UMLDeformerInputInfo * Other)
```

[Разбор связанной реализации](symbols-0079.md#sym-78358)

Комментарий исходника

```
Copy members from the other class.
@param Other The other class to copy over members from.
```

<a id="sym-78606"></a>

## UMLDeformerInputInfo::GetNumBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 103 · prototype

```
UE_API int32 UMLDeformerInputInfo::GetNumBones() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78360)

Комментарий исходника

```
Get the number of bones that we trained on.
@return The number of bones.
```

<a id="sym-78607"></a>

## UMLDeformerInputInfo::GetBoneName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 110 · prototype

```
UE_API FName UMLDeformerInputInfo::GetBoneName(int32 Index) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78361)

Комментарий исходника

```
Get the bone name as an FName, for a given bone we included during training.
@param Index The bone index, which is a number in range of [0..GetNumBones()-1].
@result The name of the bone.
```

<a id="sym-78608"></a>

## UMLDeformerInputInfo::GetNumCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 116 · prototype

```
UE_API int32 UMLDeformerInputInfo::GetNumCurves() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78362)

Комментарий исходника

```
Get the number of curves that we trained on.
@return The number of curves.
```

<a id="sym-78609"></a>

## UMLDeformerInputInfo::GetBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 122 · prototype

```
UE_API TArray<FName> & UMLDeformerInputInfo::GetBoneNames()
```

[Разбор связанной реализации](symbols-0079.md#sym-78363)

Комментарий исходника

```
Get the list of bone names that should be included as training inputs.
@return An array of FName objects, one for each bone.
```

<a id="sym-78610"></a>

## UMLDeformerInputInfo::GetBoneNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 123 · prototype

```
UE_API const TArray<FName> & UMLDeformerInputInfo::GetBoneNames() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78364)

<a id="sym-78611"></a>

## UMLDeformerInputInfo::GetCurveNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 129 · prototype

```
UE_API TArray<FName> & UMLDeformerInputInfo::GetCurveNames()
```

[Разбор связанной реализации](symbols-0079.md#sym-78365)

Комментарий исходника

```
Get the list of curve names that should be included as training inputs.
@return An array of FName objects, one for each curve.
```

<a id="sym-78612"></a>

## UMLDeformerInputInfo::GetCurveNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 130 · prototype

```
UE_API const TArray<FName> & UMLDeformerInputInfo::GetCurveNames() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78366)

<a id="sym-78613"></a>

## UMLDeformerInputInfo::GetCurveName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 137 · prototype

```
UE_API FName UMLDeformerInputInfo::GetCurveName(int32 Index) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78367)

Комментарий исходника

```
Get the curve name as an FName, for a given curve we included during training.
@param Index The curve index, which is a number in range of [0..GetNumCurves()-1].
@result The name of the curve.
```

<a id="sym-78614"></a>

## UMLDeformerInputInfo::ExtractCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 146 · prototype

```
UE_API void UMLDeformerInputInfo::ExtractCurveValues(USkeletalMeshComponent * SkelMeshComponent,TArray<float> & OutValues,int32 NumFloatsPerCurve) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78377)

Комментарий исходника

```
Extract the curve values for all curves we're interested in.
@param SkelMeshComponent The skeletal mesh component to sample from.
@param OutValues The array to write the values to. This array will be reset/resized by this method.
@param NumFloatsPerCurve The number of floats per curve. If larger than 1, the remaining floats (after the first one), will be set to 0.
       So if this is set to 4, you get an array like "0.75, 0, 0, 0", where 0.75 would represent the actual curve value.
```

<a id="sym-78615"></a>

## UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 152 · prototype

```
UE_API void UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats(TArrayView<FTransform> Transforms,float * OutputBuffer)
```

[Разбор связанной реализации](symbols-0079.md#sym-78378)

Комментарий исходника

```
Batch convert a set of transform rotation quaternions into two column vectors.
```

<a id="sym-78616"></a>

## UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 159 · prototype

```
UE_API void UMLDeformerInputInfo::RotationToTwoVectorsAsSixFloats(const FQuat & Rotation,float * SixFloatsOutputBuffer)
```

[Разбор связанной реализации](symbols-0079.md#sym-78379)

Комментарий исходника

```
Convert a rotation quaternion to two basis vectors, each represented as 3 floats, so 6 floats in total.
@param Rotation The rotation quaternion to convert into the six float values.
@param SixFloatsOutputBuffer The float buffer that we will write the 6 floats to. Make sure this buffer is at least 6 floats large.
```

<a id="sym-78617"></a>

## UMLDeformerInputInfo::ExtractBoneRotations

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 168 · prototype

```
UE_API void UMLDeformerInputInfo::ExtractBoneRotations(USkeletalMeshComponent * SkelMeshComponent,TArray<float> & OutRotations) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78380)

Комментарий исходника

```
Extract bone space rotations, as a float array.
The number of output rotations are NumBones * 6, where the array contains a set two columns of a 3x3 rotation matrix values.
components of the bone's bone space (local space) rotation quaternion.
@param SkelMeshComponent The skeletal mesh component to sample from.
@param OutRotations The output rotation values. This array will be resized internally.
```

<a id="sym-78618"></a>

## UMLDeformerInputInfo::GetNumBaseMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 174 · prototype

```
UE_API int32 UMLDeformerInputInfo::GetNumBaseMeshVertices() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78368)

Комментарий исходника

```
Get the number of imported vertices in the base mesh, which is the linear skinned skeletal mesh.
@return The number of imported vertices in the base mesh.
```

<a id="sym-78619"></a>

## UMLDeformerInputInfo::SetNumBaseVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 181 · prototype

```
UE_API void UMLDeformerInputInfo::SetNumBaseVertices(int32 NumVerts)
```

[Разбор связанной реализации](symbols-0079.md#sym-78369)

Комментарий исходника

```
Set the number of vertices of our base mesh, which is the linear skinned skeletal mesh.
The vertex count must be the same as in the DCC, so not the render mesh vertex count.
@param NumVerts The number of vertices of our base mesh.
```

<a id="sym-78620"></a>

## UMLDeformerInputInfo::GetNumTargetMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 188 · prototype

```
UE_API int32 UMLDeformerInputInfo::GetNumTargetMeshVertices() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78370)

Комментарий исходника

```
Get the number of imported vertices in the target mesh, which is our training target/ground truth mesh.
The number of vertices is the vertex count as in the DCC.
@return The number of imported vertices in the target mesh.
```

<a id="sym-78621"></a>

## UMLDeformerInputInfo::SetNumTargetVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 195 · prototype

```
UE_API void UMLDeformerInputInfo::SetNumTargetVertices(int32 NumVerts)
```

[Разбор связанной реализации](symbols-0079.md#sym-78371)

Комментарий исходника

```
Set the number of target mesh vertices. The target mesh is our training target/ground truth mesh.
The vertex count must be the same as in the DCC, so not the render mesh vertex count.
@param NumVerts The number of vertices in the target mesh.
```

<a id="sym-78622"></a>

## UMLDeformerInputInfo::GetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 201 · prototype

```
UE_API const FSoftObjectPath & UMLDeformerInputInfo::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78382)

Комментарий исходника

```
Get the path to the skeletal mesh that this deformer was trained on.
@return The path to the skeletal mesh we used during training.
```

<a id="sym-78623"></a>

## UMLDeformerInputInfo::SetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 207 · prototype

```
UE_API void UMLDeformerInputInfo::SetSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0079.md#sym-78383)

Комментарий исходника

```
Set skeletal mesh that we trained on.
@param InSkeletalMesh A pointer to the skeletal mesh.
```

<a id="sym-78624"></a>

## UMLDeformerInputInfo::BuildCurveList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerInputInfo.h, строка 215 · prototype

```
UE_API void UMLDeformerInputInfo::BuildCurveList(USkeletalMesh * InSkeletalMesh,TArray<FName> & OutCurveNames)
```

[Разбор связанной реализации](symbols-0079.md#sym-78374)

Комментарий исходника

```
Builds a list of available curves on the Skeletal Mesh provided, including its skeleton.
This internally adds a merged set of curves that are found on the skeleton and the skeletal mesh itself.
@param InSkeletalMesh The Skeletal Mesh to get the list of curves for.
@param OutCurveNames The list of curve names that have been found.
```

<a id="sym-78625"></a>

## UE::MLDeformer::FVertexMapBuffer::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 78 · function

```
void UE::MLDeformer::FVertexMapBuffer::Init(const TArray<int32> & InVertexMap)
```

Выполняет присваивание VertexMap из InVertexMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в VertexMap значение InVertexMap
```

<a id="sym-78626"></a>

## UE::MLDeformer::FVertexMapBuffer::InitRHI

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 85 · prototype

```
UE_API void UE::MLDeformer::FVertexMapBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0079.md#sym-78384)

Комментарий исходника

```
This does the actual render resource init, which means this creates and fills the buffer on the GPU.
After it successfully initializes, it will empty our VertexMap member array to not store the data in both GPU memory and main memory.
```

<a id="sym-78627"></a>

## UMLDeformerModel::~UMLDeformerModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 114 · prototype

```
FMLDeformerReinitModelInstancesDelegate UMLDeformerModel::~UMLDeformerModel()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78628"></a>

## UMLDeformerModel::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 121 · prototype

```
UE_API void UMLDeformerModel::Init(UMLDeformerAsset * InDeformerAsset)
```

[Разбор связанной реализации](symbols-0079.md#sym-78388)

Комментарий исходника

```
Initialize the ML Deformer model.
This will update the DeformerAsset and InputInfo properties. It internally calls CreateInputInfo if no InputInfo has been set yet.
@param InDeformerAsset The deformer asset that this model will be part of.
```

<a id="sym-78629"></a>

## UMLDeformerModel::InitGPUData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 127 · prototype

```
UE_API void UMLDeformerModel::InitGPUData()
```

[Разбор связанной реализации](symbols-0079.md#sym-78397)

Комментарий исходника

```
Initialize the data that should be stored on the GPU. 
This base class will store the VertexMap on the GPU by initializing the VertexMapBuffer member.
```

<a id="sym-78630"></a>

## UMLDeformerModel::CreateInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 133 · prototype

```
UE_API UMLDeformerInputInfo * UMLDeformerModel::CreateInputInfo()
```

[Разбор связанной реализации](symbols-0079.md#sym-78386)

Комментарий исходника

```
Create the input info for this model.
@return A pointer to the newly created input info.
```

<a id="sym-78631"></a>

## UMLDeformerModel::CreateModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 140 · prototype

```
UE_API UMLDeformerModelInstance * UMLDeformerModel::CreateModelInstance(UMLDeformerComponent * Component)
```

[Разбор связанной реализации](symbols-0079.md#sym-78387)

Комментарий исходника

```
Create a new instance of this model, to be used in combination with a specific component.
@param Component The ML Deformer component that will own this instance.
@return A pointer to the model instance.
```

<a id="sym-78632"></a>

## UMLDeformerModel::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 148 · prototype

```
UE_API FString UMLDeformerModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78385)

Комментарий исходника

```
Get the display name of this model.
This will also define with what name this model will appear inside the UI.
On default this will return the class name.
@return The name of the model.
```

<a id="sym-78633"></a>

## UMLDeformerModel::DoesSupportBones

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 155 · function

```
bool UMLDeformerModel::DoesSupportBones() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–155

```
155 Возвращает true
```

<a id="sym-78634"></a>

## UMLDeformerModel::DoesSupportCurves

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 162 · function

```
bool UMLDeformerModel::DoesSupportCurves() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–162

```
162 Возвращает true
```

<a id="sym-78635"></a>

## UMLDeformerModel::DoesSupportLOD

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 169 · function

```
bool UMLDeformerModel::DoesSupportLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-78636"></a>

## UMLDeformerModel::IsNeuralNetworkOnGPU

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 177 · function

```
bool UMLDeformerModel::IsNeuralNetworkOnGPU() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-78637"></a>

## UMLDeformerModel::GetDefaultDeformerGraphAssetPath

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 184 · function

```
FString UMLDeformerModel::GetDefaultDeformerGraphAssetPath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает FString()
```

<a id="sym-78638"></a>

## UMLDeformerModel::GetNumFloatsPerBone

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 190 · function

```
int32 UMLDeformerModel::GetNumFloatsPerBone() const
```

AST · строки 190–190

```
190 Возвращает 6
```

<a id="sym-78639"></a>

## UMLDeformerModel::GetNumFloatsPerCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 196 · function

```
int32 UMLDeformerModel::GetNumFloatsPerCurve() const
```

AST · строки 196–196

```
196 Возвращает 1
```

<a id="sym-78640"></a>

## UMLDeformerModel::IsTrained

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 199 · function

```
bool UMLDeformerModel::IsTrained() const
```

AST · строки 199–199

```
199 Вызывает ensureMsgf(false, TEXT("Please override the UMLDeformerModel::IsTrained() inside your model."))
199 Возвращает false
```

<a id="sym-78641"></a>

## UMLDeformerModel::GetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 206 · function

```
const USkeletalMesh * UMLDeformerModel::GetSkeletalMesh() const
```

Возвращает результат SkeletalMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает SkeletalMesh.Get()
```

<a id="sym-78642"></a>

## UMLDeformerModel::GetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 207 · function

```
USkeletalMesh * UMLDeformerModel::GetSkeletalMesh()
```

Возвращает результат SkeletalMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает SkeletalMesh.Get()
```

<a id="sym-78643"></a>

## UMLDeformerModel::SetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 213 · function

```
void UMLDeformerModel::SetSkeletalMesh(USkeletalMesh * SkelMesh)
```

Выполняет присваивание SkeletalMesh из SkelMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в SkeletalMesh значение SkelMesh
```

<a id="sym-78644"></a>

## UMLDeformerModel::IsCompatibleDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 224 · prototype

```
UE_API bool UMLDeformerModel::IsCompatibleDebugActor(const AActor * Actor,UMLDeformerComponent ** OutDebugComponent=nullptr) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78399)

Комментарий исходника

```
Check if a given actor would be a compatible debugging actor.
We check this by checking if it uses the same skeletal mesh and whether it uses the same ML Deformer asset.
Debugging allows us to copy over the morph weights and pose of a character. But for that to be possible we need to 
make sure the other actor uses the same skeletal mesh and ML Deformer asset. This method helps us check that easily.
@param Actor The actor to check compatibility with.
@param OutDebugComponent A pointer to the ML Deformer component that we would be debugging. Can be set to nullptr to get it ignored.
@return Returns true when the provided actor is compatible for debugging, otherwise false is returned.
```

<a id="sym-78645"></a>

## UMLDeformerModel::GetMaxNumLODs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 237 · function

```
const int32 UMLDeformerModel::GetMaxNumLODs() const
```

AST · строки 237–237

```
237 Возвращает MaxNumLODs
```

<a id="sym-78646"></a>

## UMLDeformerModel::HasTrainingGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 245 · function

```
bool UMLDeformerModel::HasTrainingGroundTruth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-78647"></a>

## UMLDeformerModel::SampleGroundTruthPositions

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 248 · function

```
void UMLDeformerModel::SampleGroundTruthPositions(float SampleTime,TArray<FVector3f> & OutPositions)
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-78648"></a>

## UMLDeformerModel::SampleGroundTruthPositionsAtFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 255 · function

```
void UMLDeformerModel::SampleGroundTruthPositionsAtFrame(int32 FrameIndex,TArray<FVector3f> & OutPositions)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-78649"></a>

## UMLDeformerModel::GetVertexAttributeNames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 261 · prototype

```
UE_API TArray<FName> UMLDeformerModel::GetVertexAttributeNames() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78403)

Комментарий исходника

```
Get the attribute names of all vertex attributes on the skeletal mesh. This only includes ones that aren't auto generated by the engine.
```

<a id="sym-78650"></a>

## UMLDeformerModel::UpdateCachedNumVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 266 · prototype

```
UE_API void UMLDeformerModel::UpdateCachedNumVertices()
```

[Разбор связанной реализации](symbols-0079.md#sym-78411)

Комментарий исходника

```
Update the cached number of vertices of both base and target meshes.
```

<a id="sym-78651"></a>

## UMLDeformerModel::UpdateNumBaseMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 273 · prototype

```
UE_API void UMLDeformerModel::UpdateNumBaseMeshVertices()
```

[Разбор связанной реализации](symbols-0079.md#sym-78406)

Комментарий исходника

```
Update the cached number of vertices in the base mesh. 
The number of vertices should be the number of DCC vertices, so not the number of render vertices.
This just updates the NumBaseMeshVerts property.
```

<a id="sym-78652"></a>

## UMLDeformerModel::UpdateNumTargetMeshVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 280 · prototype

```
UE_API void UMLDeformerModel::UpdateNumTargetMeshVertices()
```

[Разбор связанной реализации](symbols-0079.md#sym-78405)

Комментарий исходника

```
Update the cached number of target mesh vertices. Every model needs to implement this.
The number of vertices should be the number of DCC vertices, so not the number of render vertices.
This just updates the NumTargetMeshVerts property.
```

<a id="sym-78653"></a>

## UMLDeformerModel::ExtractNumImportedSkinnedVertices

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 287 · prototype

```
UE_API int32 UMLDeformerModel::ExtractNumImportedSkinnedVertices(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0079.md#sym-78412)

Комментарий исходника

```
Extract the number of imported (DCC) vertices from a skeletal mesh.
@param SkeletalMesh The skeletal mesh to get the number of imported vertices for.
@return The number of imported vertices, which is the vertex count as seen in the DCC.
```

<a id="sym-78654"></a>

## UMLDeformerModel::InvalidateMemUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 290 · prototype

```
UE_API void UMLDeformerModel::InvalidateMemUsage()
```

[Разбор связанной реализации](symbols-0079.md#sym-78413)

Комментарий исходника

```
Call this if you want it to recalculate the memory usage again after the tick has completed.
```

<a id="sym-78655"></a>

## UMLDeformerModel::IsMemUsageInvalidated

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 296 · prototype

```
UE_API bool UMLDeformerModel::IsMemUsageInvalidated() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78417)

Комментарий исходника

```
Check whether we invalidated the memory usage. If this returns true, we need to recompute it.
@return Returns true when we should make a call to UpdateMemoryUsage.
```

<a id="sym-78656"></a>

## UMLDeformerModel::GetEditorAssetSizeInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 302 · prototype

```
UE_API uint64 UMLDeformerModel::GetEditorAssetSizeInBytes() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78418)

Комментарий исходника

```
Get the estimated size of the asset on disk. This is the uncooked asset, which is larger than the cooked one.
@return The size in bytes.
```

<a id="sym-78657"></a>

## UMLDeformerModel::GetCookedAssetSizeInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 309 · prototype

```
UE_API uint64 UMLDeformerModel::GetCookedAssetSizeInBytes() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78414)

Комментарий исходника

```
Get the estimated size of this asset on disk, when cooked.
So this is the estimated size of the asset that will be packaged inside your project.
@return The size in bytes.
```

<a id="sym-78658"></a>

## UMLDeformerModel::GetMainMemUsageInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 315 · prototype

```
UE_API uint64 UMLDeformerModel::GetMainMemUsageInBytes() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78415)

Комментарий исходника

```
Get the estimated main memory usage for this model.
@return The number of bytes that this model uses.
```

<a id="sym-78659"></a>

## UMLDeformerModel::GetGPUMemUsageInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 321 · prototype

```
UE_API uint64 UMLDeformerModel::GetGPUMemUsageInBytes() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78416)

Комментарий исходника

```
Get the estimated GPU memory usage for this model.
@return The number of bytes that this model uses.
```

<a id="sym-78660"></a>

## UMLDeformerModel::UpdateMemoryUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 324 · prototype

```
UE_API void UMLDeformerModel::UpdateMemoryUsage()
```

[Разбор связанной реализации](symbols-0079.md#sym-78419)

Комментарий исходника

```
Force update the cached memory usage.
```

<a id="sym-78661"></a>

## UMLDeformerModel::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 328 · prototype

```
UE_API void UMLDeformerModel::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0079.md#sym-78389)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78662"></a>

## UMLDeformerModel::PreSave

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 329 · prototype

```
UE_API void UMLDeformerModel::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0079.md#sym-78390)

<a id="sym-78663"></a>

## UMLDeformerModel::PostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 330 · prototype

```
UE_API void UMLDeformerModel::PostLoad()
```

[Разбор связанной реализации](symbols-0079.md#sym-78392)

<a id="sym-78664"></a>

## UMLDeformerModel::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 331 · prototype

```
UE_API void UMLDeformerModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78394)

<a id="sym-78665"></a>

## UMLDeformerModel::IsReadyForFinishDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 332 · prototype

```
UE_API bool UMLDeformerModel::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78395)

<a id="sym-78666"></a>

## UMLDeformerModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 333 · prototype

```
UE_API void UMLDeformerModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78396)

<a id="sym-78667"></a>

## UMLDeformerModel::GetSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 337 · prototype

```
UE_API USkeleton * UMLDeformerModel::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0079.md#sym-78393)

Комментарий исходника

```
IBoneReferenceSkeletonProvider overrides.
```

<a id="sym-78668"></a>

## UMLDeformerModel::GetDeformerAsset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 344 · prototype

```
UE_API UMLDeformerAsset * UMLDeformerModel::GetDeformerAsset() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78391)

Комментарий исходника

```
Get the ML deformer asset that this model is part of.
@return A pointer to the ML deformer asset.
```

<a id="sym-78669"></a>

## UMLDeformerModel::GetInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 351 · function

```
UMLDeformerInputInfo * UMLDeformerModel::GetInputInfo() const
```

Возвращает результат InputInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает InputInfo.Get()
```

<a id="sym-78670"></a>

## UMLDeformerModel::GetNumBaseMeshVerts

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 358 · function

```
int32 UMLDeformerModel::GetNumBaseMeshVerts() const
```

AST · строки 358–358

```
358 Возвращает NumBaseMeshVerts
```

<a id="sym-78671"></a>

## UMLDeformerModel::GetNumTargetMeshVerts

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 365 · function

```
int32 UMLDeformerModel::GetNumTargetMeshVerts() const
```

AST · строки 365–365

```
365 Возвращает NumTargetMeshVerts
```

<a id="sym-78672"></a>

## UMLDeformerModel::GetVertexMap

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 373 · function

```
const TArray<int32> & UMLDeformerModel::GetVertexMap() const
```

Границы Ctags · строки 373–373

```
373 Возвращает VertexMap
```

<a id="sym-78673"></a>

## UMLDeformerModel::SetVertexMap

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 380 · function

```
void UMLDeformerModel::SetVertexMap(const TArray<int32> & Map)
```

Выполняет присваивание VertexMap из Map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–380

```
380 Записывает в VertexMap значение Map
```

<a id="sym-78674"></a>

## UMLDeformerModel::GetVertexMapBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 387 · function

```
const UE::MLDeformer::FVertexMapBuffer & UMLDeformerModel::GetVertexMapBuffer() const
```

Границы Ctags · строки 387–387

```
387 Возвращает VertexMapBuffer
```

<a id="sym-78675"></a>

## UMLDeformerModel::GetReinitModelInstanceDelegate

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 394 · function

```
FMLDeformerReinitModelInstancesDelegate & UMLDeformerModel::GetReinitModelInstanceDelegate()
```

Границы Ctags · строки 394–394

```
394 Возвращает ReinitModelInstanceDelegate
```

<a id="sym-78676"></a>

## UMLDeformerModel::SetRecoverStrippedDataAfterCook

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 401 · prototype

```
UE_API void UMLDeformerModel::SetRecoverStrippedDataAfterCook(bool bRecover)
```

[Разбор связанной реализации](symbols-0079.md#sym-78400)

Комментарий исходника

```
Specify whether we want to recover stripped data that is removed from this model when cooking. Examples of this data could be the raw uncompressed vertex deltas of all morph targets.
On default we strip the data, save the cooked asset, and then recover the stripped data again. But using this method you can disable that, by setting it to false.
Generally we only want to disable this during some automated tests.
```

<a id="sym-78677"></a>

## UMLDeformerModel::GetRecoverStrippedDataAfterCook

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 407 · prototype

```
UE_API bool UMLDeformerModel::GetRecoverStrippedDataAfterCook() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78401)

Комментарий исходника

```
Check whether we want to recover stripped data that is removed from this model when cooking. Examples of this data could be the raw uncompressed vertex deltas of all morph targets.
On default we strip the data, save the cooked asset, and then recover the stripped data again. But some automated cooking tests might want this disabled.
```

<a id="sym-78678"></a>

## UMLDeformerModel::GetTrainingDeviceList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 410 · function

```
const TArray<FString> & UMLDeformerModel::GetTrainingDeviceList() const
```

Границы Ctags · строки 410–410

```
410 Возвращает TrainingDeviceList
```

<a id="sym-78679"></a>

## UMLDeformerModel::GetTrainingDevice

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 413 · function

```
const FString & UMLDeformerModel::GetTrainingDevice() const
```

Границы Ctags · строки 413–413

```
413 Возвращает TrainingDevice
```

<a id="sym-78680"></a>

## UMLDeformerModel::SetTrainingDevice

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 416 · prototype

```
UE_API void UMLDeformerModel::SetTrainingDevice(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-0079.md#sym-78402)

<a id="sym-78681"></a>

## UMLDeformerModel::SetTrainingDeviceToCpu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 417 · function

```
void UMLDeformerModel::SetTrainingDeviceToCpu()
```

AST · строки 417–417

```
417 Записывает в TrainingDevice значение "Cpu"
```

<a id="sym-78682"></a>

## UMLDeformerModel::SetTrainingDeviceList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 418 · function

```
void UMLDeformerModel::SetTrainingDeviceList(const TArray<FString> & Devices)
```

Выполняет присваивание TrainingDeviceList из Devices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–418

```
418 Записывает в TrainingDeviceList значение Devices
```

<a id="sym-78683"></a>

## UMLDeformerModel::PostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 423 · prototype

```
UE_API void UMLDeformerModel::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78410)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78684"></a>

## UMLDeformerModel::PostTransacted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 424 · prototype

```
UE_API void UMLDeformerModel::PostTransacted(const FTransactionObjectEvent & Event)
```

[Разбор связанной реализации](symbols-0079.md#sym-78407)

<a id="sym-78685"></a>

## UMLDeformerModel::PreEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 425 · prototype

```
UE_API void UMLDeformerModel::PreEditUndo()
```

[Разбор связанной реализации](symbols-0079.md#sym-78408)

<a id="sym-78686"></a>

## UMLDeformerModel::PostEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 426 · prototype

```
UE_API void UMLDeformerModel::PostEditUndo()
```

[Разбор связанной реализации](symbols-0079.md#sym-78409)

<a id="sym-78687"></a>

## UMLDeformerModel::InitVertexMap

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 435 · prototype

```
UE_API void UMLDeformerModel::InitVertexMap()
```

[Разбор связанной реализации](symbols-0079.md#sym-78420)

Комментарий исходника

```
Initialize the vertex map.
This will grab the skeletal mesh imported model and copy over the imported mapping from there.
This will make sure the VertexMap member is initialized.
@see GetVertexMap
```

<a id="sym-78688"></a>

## UMLDeformerModel::OnPostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 441 · function

```
FMLDeformerModelOnPostEditProperty & UMLDeformerModel::OnPostEditChangeProperty()
```

Границы Ctags · строки 441–441

```
441 Возвращает PostEditPropertyDelegate
```

<a id="sym-78689"></a>

## UMLDeformerModel::OnPostTransacted

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 447 · function

```
FMLDeformerModelOnPostTransacted & UMLDeformerModel::OnPostTransacted()
```

Границы Ctags · строки 447–447

```
447 Возвращает PostTransactedDelegate
```

<a id="sym-78690"></a>

## UMLDeformerModel::OnPreEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 453 · function

```
FMLDeformerModelOnPreEditUndo & UMLDeformerModel::OnPreEditUndo()
```

Границы Ctags · строки 453–453

```
453 Возвращает PreEditUndoDelegate
```

<a id="sym-78691"></a>

## UMLDeformerModel::OnPostEditUndo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 459 · function

```
FMLDeformerModelOnPostEditUndo & UMLDeformerModel::OnPostEditUndo()
```

Границы Ctags · строки 459–459

```
459 Возвращает PostEditUndoDelegate
```

<a id="sym-78692"></a>

## UMLDeformerModel::GetVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 468 · function

```
UMLDeformerVizSettings * UMLDeformerModel::GetVizSettings() const
```

AST · строки 468–468

```
468 Возвращает VizSettings
```

<a id="sym-78693"></a>

## UMLDeformerModel::GetTrainingFrameLimit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 476 · function

```
int32 UMLDeformerModel::GetTrainingFrameLimit() const
```

AST · строки 476–476

```
476 Возвращает MaxTrainingFrames
```

<a id="sym-78694"></a>

## UMLDeformerModel::SetTrainingFrameLimit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 483 · function

```
void UMLDeformerModel::SetTrainingFrameLimit(int32 MaxNumFrames)
```

Выполняет присваивание MaxTrainingFrames из MaxNumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 483–483

```
483 Записывает в MaxTrainingFrames значение MaxNumFrames
```

<a id="sym-78695"></a>

## UMLDeformerModel::GetAlignmentTransform

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 493 · function

```
const FTransform & UMLDeformerModel::GetAlignmentTransform() const
```

Границы Ctags · строки 493–493

```
493 Возвращает AlignmentTransform
```

<a id="sym-78696"></a>

## UMLDeformerModel::SetAlignmentTransform

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 500 · function

```
void UMLDeformerModel::SetAlignmentTransform(const FTransform & Transform)
```

Выполняет присваивание AlignmentTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 500–500

```
500 Записывает в AlignmentTransform значение Transform
```

<a id="sym-78697"></a>

## UMLDeformerModel::GetBoneIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 512 · function

```
TArray<FBoneReference> & UMLDeformerModel::GetBoneIncludeList()
```

Границы Ctags · строки 512–512

```
512 Возвращает BoneIncludeList
```

<a id="sym-78698"></a>

## UMLDeformerModel::GetBoneIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 513 · function

```
const TArray<FBoneReference> & UMLDeformerModel::GetBoneIncludeList() const
```

Границы Ctags · строки 513–513

```
513 Возвращает BoneIncludeList
```

<a id="sym-78699"></a>

## UMLDeformerModel::SetBoneIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 520 · function

```
void UMLDeformerModel::SetBoneIncludeList(const TArray<FBoneReference> & List)
```

Выполняет присваивание BoneIncludeList из List. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 520–520

```
520 Записывает в BoneIncludeList значение List
```

<a id="sym-78700"></a>

## UMLDeformerModel::GetCurveIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 532 · function

```
TArray<FMLDeformerCurveReference> & UMLDeformerModel::GetCurveIncludeList()
```

Границы Ctags · строки 532–532

```
532 Возвращает CurveIncludeList
```

<a id="sym-78701"></a>

## UMLDeformerModel::GetCurveIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 533 · function

```
const TArray<FMLDeformerCurveReference> & UMLDeformerModel::GetCurveIncludeList() const
```

Границы Ctags · строки 533–533

```
533 Возвращает CurveIncludeList
```

<a id="sym-78702"></a>

## UMLDeformerModel::SetCurveIncludeList

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 540 · function

```
void UMLDeformerModel::SetCurveIncludeList(const TArray<FMLDeformerCurveReference> & List)
```

Выполняет присваивание CurveIncludeList из List. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 540–540

```
540 Записывает в CurveIncludeList значение List
```

<a id="sym-78703"></a>

## UMLDeformerModel::SetVizSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 547 · function

```
void UMLDeformerModel::SetVizSettings(UMLDeformerVizSettings * VizSettingsObject)
```

Выполняет присваивание VizSettings из VizSettingsObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–547

```
547 Записывает в VizSettings значение VizSettingsObject
```

<a id="sym-78704"></a>

## UMLDeformerModel::GetTrainingDataProcessorSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 554 · function

```
UMLDeformerTrainingDataProcessorSettings * UMLDeformerModel::GetTrainingDataProcessorSettings() const
```

AST · строки 554–554

```
554 Возвращает TrainingDataProcessorSettings
```

<a id="sym-78705"></a>

## UMLDeformerModel::SetTrainingDataProcessorSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 560 · function

```
void UMLDeformerModel::SetTrainingDataProcessorSettings(UMLDeformerTrainingDataProcessorSettings * Settings)
```

Выполняет присваивание TrainingDataProcessorSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–560

```
560 Записывает в TrainingDataProcessorSettings значение Settings
```

<a id="sym-78706"></a>

## UMLDeformerModel::GetSkeletalMeshPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 563 · function

```
FName UMLDeformerModel::GetSkeletalMeshPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, SkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–563

```
563 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, SkeletalMesh)
```

<a id="sym-78707"></a>

## UMLDeformerModel::GetAlignmentTransformPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 564 · function

```
FName UMLDeformerModel::GetAlignmentTransformPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, AlignmentTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, AlignmentTransform)
```

<a id="sym-78708"></a>

## UMLDeformerModel::GetBoneIncludeListPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 565 · function

```
FName UMLDeformerModel::GetBoneIncludeListPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, BoneIncludeList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, BoneIncludeList)
```

<a id="sym-78709"></a>

## UMLDeformerModel::GetCurveIncludeListPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 566 · function

```
FName UMLDeformerModel::GetCurveIncludeListPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, CurveIncludeList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–566

```
566 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, CurveIncludeList)
```

<a id="sym-78710"></a>

## UMLDeformerModel::GetMaxTrainingFramesPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 567 · function

```
FName UMLDeformerModel::GetMaxTrainingFramesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, MaxTrainingFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, MaxTrainingFrames)
```

<a id="sym-78711"></a>

## UMLDeformerModel::GetMaxNumLODsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 568 · function

```
FName UMLDeformerModel::GetMaxNumLODsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, MaxNumLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, MaxNumLODs)
```

<a id="sym-78712"></a>

## UMLDeformerModel::GetTrainingDevicePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 569 · function

```
FName UMLDeformerModel::GetTrainingDevicePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerModel, TrainingDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerModel, TrainingDevice)
```

<a id="sym-78713"></a>

## UMLDeformerModel::SetInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 578 · function

```
void UMLDeformerModel::SetInputInfo(UMLDeformerInputInfo * Input)
```

Выполняет присваивание InputInfo из Input. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–578

```
578 Записывает в InputInfo значение Input
```

<a id="sym-78714"></a>

## UMLDeformerModel::FloatArrayToVector3Array

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 588 · prototype

```
UE_API void UMLDeformerModel::FloatArrayToVector3Array(const TArray<float> & FloatArray,TArray<FVector3f> & OutVectorArray)
```

[Разбор связанной реализации](symbols-0079.md#sym-78398)

Комментарий исходника

```
Convert an array of floats to an array of Vector3's.
A requirement is that the number of items in the float array is a multiple of 3 (xyz).
The order of the float items must be like this: (x, y, z, x, y, z, x, y, z, ...).
The OutVectorArray will be automatically resized internally.
@param FloatArray The array of floats to build an array of Vector3's for.
@param OutVectorArray The array that will contain the vectors instead of floats.
```

<a id="sym-78715"></a>

## UMLDeformerModel::SetNumBaseMeshVerts

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 595 · function

```
void UMLDeformerModel::SetNumBaseMeshVerts(int32 NumVerts)
```

Выполняет присваивание NumBaseMeshVerts из NumVerts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–595

```
595 Записывает в NumBaseMeshVerts значение NumVerts
```

<a id="sym-78716"></a>

## UMLDeformerModel::SetNumTargetMeshVerts

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModel.h, строка 602 · function

```
void UMLDeformerModel::SetNumTargetMeshVerts(int32 NumVerts)
```

Выполняет присваивание NumTargetMeshVerts из NumVerts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 602–602

```
602 Записывает в NumTargetMeshVerts значение NumVerts
```

<a id="sym-78717"></a>

## UMLDeformerModelInstance::UMLDeformerModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 41 · prototype

```
UMLDeformerModelInstance::UMLDeformerModelInstance()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78718"></a>

## UMLDeformerModelInstance::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 44 · prototype

```
UE_API void UMLDeformerModelInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78424)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78719"></a>

## UMLDeformerModelInstance::IsReadyForFinishDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 45 · prototype

```
UE_API bool UMLDeformerModelInstance::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78425)

<a id="sym-78720"></a>

## UMLDeformerModelInstance::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 54 · prototype

```
UE_API void UMLDeformerModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78434)

Комментарий исходника

```
Initialize the model instance.
This internally builds the structures to quickly grab bone transforms.
If you override this method, you probably also want to call the Init of this base class inside your overloaded method.
@param SkelMeshComponent The skeletal mesh component that we will grab bone transforms and curve values from.
```

<a id="sym-78721"></a>

## UMLDeformerModelInstance::PostMLDeformerComponentInit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 61 · function

```
void UMLDeformerModelInstance::PostMLDeformerComponentInit()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-78722"></a>

## UMLDeformerModelInstance::Tick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 69 · prototype

```
UE_API void UMLDeformerModelInstance::Tick(float DeltaTime,float ModelWeight)
```

[Разбор связанной реализации](symbols-0079.md#sym-78444)

Комментарий исходника

```
Update the deformer instance.
If you use a neural network, this should provide inputs to the neural network.
@param DeltaTime The delta time since the last frame, in seconds.
@param ModelWeight The weight of the model, between 0 and 1, where 0 means it has no influence, and 1 means it is fully active.
```

<a id="sym-78723"></a>

## UMLDeformerModelInstance::PostTick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 77 · function

```
void UMLDeformerModelInstance::PostTick(bool bExecuteCalled)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-78724"></a>

## UMLDeformerModelInstance::CheckCompatibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 87 · prototype

```
UE_API FString UMLDeformerModelInstance::CheckCompatibility(USkeletalMeshComponent * InSkelMeshComponent,bool bLogIssues=false)
```

[Разбор связанной реализации](symbols-0079.md#sym-78436)

Комментарий исходника

```
Check whether the deformer is compatible with a given skeletal mesh component.
This internally also edits the value returned by GetCompatibilityErrorText().
@param InSkelMeshComponent The skeletal mesh component to check compatibility with.
@param bLogIssues Set to true to automatically log any compatibility errors.
@return Returns the error string. When the returned string is empty, there were no errors and thus
        the specified skeletal mesh component is compatible.
```

<a id="sym-78725"></a>

## UMLDeformerModelInstance::IsValidForDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 95 · prototype

```
UE_API bool UMLDeformerModelInstance::IsValidForDataProvider() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78442)

Комментарий исходника

```
Check if we are in a valid state for the deformer graph's data provider.
In the base class this will check whether the neural network is valid, if the vertex map buffer is valid
and whether the neural network instance handle is valid.
@return Returns true if the data provider in would be in a valid state, otherwise false is returned.
```

<a id="sym-78726"></a>

## UMLDeformerModelInstance::CopyDataFromCurrentDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 105 · prototype

```
UE_API void UMLDeformerModelInstance::CopyDataFromCurrentDebugActor()
```

[Разбор связанной реализации](symbols-0079.md#sym-78445)

Комментарий исходника

```
Copy over data from the debug actor, if any is used.
You can get the debug actor using UMLDeformerComponent::GetDebugActor().
This should make calls to the CopyDataFromDebugActor, which takes the actor pointer and ML Deformer component as parameters.
Compatibility checks between the debug actor and the current model instance should be done inside this method.
This could for example copy over morph target weights etc.
```

<a id="sym-78727"></a>

## UMLDeformerModelInstance::CopyDataFromDebugActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 113 · function

```
void UMLDeformerModelInstance::CopyDataFromDebugActor(const AActor * DebugActor,const UMLDeformerComponent * DebugMLDeformerComponent)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-78728"></a>

## UMLDeformerModelInstance::SetGroundTruthFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 119 · prototype

```
UE_API void UMLDeformerModelInstance::SetGroundTruthFrameIndex(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0079.md#sym-78446)

Комментарий исходника

```
Set the frame index that we use to sample the ground truth vertex positions when showing the heat map in ground truth mode.
@param FrameIndex The frame number in the geometry cache that we sample the ground truth positions from.
```

<a id="sym-78729"></a>

## UMLDeformerModelInstance::GetGroundTruthFrameIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 125 · prototype

```
UE_API int32 UMLDeformerModelInstance::GetGroundTruthFrameIndex() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78447)

Комментарий исходника

```
Get the frame index that we use to sample the ground truth vertex positions when showing the heat map in ground truth mode.
@return The frame number inside the geometry cache that we sample the ground truth positions from.
```

<a id="sym-78730"></a>

## UMLDeformerModelInstance::IsCompatible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 132 · prototype

```
UE_API bool UMLDeformerModelInstance::IsCompatible() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78432)

Комментарий исходника

```
Is the deformer asset used compatible with the skeletal mesh component used during the Init call?
@return True if compatible, false if not.
```

<a id="sym-78731"></a>

## UMLDeformerModelInstance::GetCompatibilityErrorText

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 138 · prototype

```
UE_API const FString & UMLDeformerModelInstance::GetCompatibilityErrorText() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78433)

Комментарий исходника

```
Get the compatibility error text. This will be a non-empty string in case IsCompatible() return false. 
@return Returns the string containing more information about the reasons for compatibility issues.
```

<a id="sym-78732"></a>

## UMLDeformerModelInstance::GetSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 144 · prototype

```
UE_API USkeletalMeshComponent * UMLDeformerModelInstance::GetSkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78426)

Комментарий исходника

```
Get the skeletal mesh component we're working with.
@return A pointer to the skeletal mesh component.
```

<a id="sym-78733"></a>

## UMLDeformerModelInstance::UpdateCompatibilityStatus

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 147 · prototype

```
UE_API void UMLDeformerModelInstance::UpdateCompatibilityStatus()
```

[Разбор связанной реализации](symbols-0079.md#sym-78435)

Комментарий исходника

```
Update the compatibility status, as returned by IsCompatible() and GetCompatibilityErrorText().
```

<a id="sym-78734"></a>

## UMLDeformerModelInstance::GetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 150 · prototype

```
UE_API UMLDeformerModel * UMLDeformerModelInstance::GetModel() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78427)

Комментарий исходника

```
Get the model that this is an instance of.
```

<a id="sym-78735"></a>

## UMLDeformerModelInstance::SetModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 153 · prototype

```
UE_API void UMLDeformerModelInstance::SetModel(UMLDeformerModel * InModel)
```

[Разбор связанной реализации](symbols-0079.md#sym-78428)

Комментарий исходника

```
Set the deformer model that this is an instance of.
```

<a id="sym-78736"></a>

## UMLDeformerModelInstance::SetHasPostInitialized

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 156 · prototype

```
UE_API void UMLDeformerModelInstance::SetHasPostInitialized(bool bHasInitialized)
```

[Разбор связанной реализации](symbols-0079.md#sym-78430)

Комментарий исходника

```
Set whether we had a successful call to UMLDeformerModel::PostMLDeformerComponentInit.
```

<a id="sym-78737"></a>

## UMLDeformerModelInstance::HasPostInitialized

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 159 · prototype

```
UE_API bool UMLDeformerModelInstance::HasPostInitialized() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78431)

Комментарий исходника

```
Check whether we already called UMLDeformerModel::PostMLDeformerComponentInit.
```

<a id="sym-78738"></a>

## UMLDeformerModelInstance::GetMLDeformerComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 165 · prototype

```
UE_API UMLDeformerComponent * UMLDeformerModelInstance::GetMLDeformerComponent() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78429)

Комментарий исходника

```
Get the ML Deformer component that this instance is part of.
@return A pointer to the ML Deformer component.
```

<a id="sym-78739"></a>

## UMLDeformerModelInstance::GetFinalSkeletalMeshComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 173 · prototype

```
UE_API USkeletalMeshComponent * UMLDeformerModelInstance::GetFinalSkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78437)

Комментарий исходника

```
Get the skeletal mesh component to get transforms from etc.
If we are debugging this will return the debugged skeletal mesh component, otherwise the skel mesh component
of our own actor is returned.
@return The skeletal mesh component to grab input data from.
```

<a id="sym-78740"></a>

## UMLDeformerModelInstance::DrawDebugInputPoses

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 180 · prototype

```
UE_API void UMLDeformerModelInstance::DrawDebugInputPoses()
```

[Разбор связанной реализации](symbols-0079.md#sym-78423)

Комментарий исходника

```
Draw the input poses that are currently input to this instance.
This is linked to the "MLDeformer.DebugDrawInputPoses" console command.
```

<a id="sym-78741"></a>

## UMLDeformerModelInstance::SetNeuralNetworkInputValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 191 · prototype

```
UE_API int64 UMLDeformerModelInstance::SetNeuralNetworkInputValues(float * InputData,int64 NumInputFloats)
```

[Разбор связанной реализации](symbols-0079.md#sym-78441)

Комментарий исходника

```
Update the neural network input values directly inside its input tensor.
This will copy over the bone transforms (and possibly morph and curve weights) into this flat array.
@param InputData The buffer of floats to write the input values to.
@param NumInputFloats The number of floats of the InputData buffer. Do not write more than this number of floats to the InputData buffer.
@return Returns the new buffer element index. For example if there were 2 bones and 3 curves, and each bone takes 6 inputs and each curve takes one 
input, then after calling this base class method, it will return 15 (2*6 + 3*1). You could call this base class method and then write data after that, starting
from the offset that is returned.
```

<a id="sym-78742"></a>

## UMLDeformerModelInstance::SetupInputs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 201 · function

```
bool UMLDeformerModelInstance::SetupInputs()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–201

```
201 Возвращает true
```

<a id="sym-78743"></a>

## UMLDeformerModelInstance::Execute

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 208 · function

```
void UMLDeformerModelInstance::Execute(float ModelWeight)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-78744"></a>

## UMLDeformerModelInstance::HandleZeroModelWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 216 · function

```
void UMLDeformerModelInstance::HandleZeroModelWeight()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-78745"></a>

## UMLDeformerModelInstance::SetBoneTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 225 · prototype

```
UE_API int64 UMLDeformerModelInstance::SetBoneTransforms(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

[Разбор связанной реализации](symbols-0079.md#sym-78439)

Комментарий исходника

```
Set the bone transformations inside a given output buffer, starting from a given StartIndex.
@param OutputBuffer The buffer we need to write the transformations to.
@param OutputBufferSize The number of floats inside the output buffer. Can be used to detect buffer overflows.
@param StartIndex The index where we want to start writing the transformations to.
@return The new start index into the output buffer, to be used when you write more data after this.
```

<a id="sym-78746"></a>

## UMLDeformerModelInstance::SetCurveValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 234 · prototype

```
UE_API int64 UMLDeformerModelInstance::SetCurveValues(float * OutputBuffer,int64 OutputBufferSize,int64 StartIndex)
```

[Разбор связанной реализации](symbols-0079.md#sym-78440)

Комментарий исходника

```
Set the animation curve values inside a given output buffer, starting from a given StartIndex.
@param OutputBuffer The buffer we need to write the weights to.
@param OutputBufferSize The number of floats inside the output buffer. Can be used to detect buffer overflows.
@param StartIndex The index where we want to start writing the weights to.
@return The new start index into the output buffer, to be used when you write more data after this.
```

<a id="sym-78747"></a>

## UMLDeformerModelInstance::UpdateBoneTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 239 · prototype

```
UE_API void UMLDeformerModelInstance::UpdateBoneTransforms()
```

[Разбор связанной реализации](symbols-0079.md#sym-78438)

Комментарий исходника

```
Updates the bone transforms array.
```

<a id="sym-78748"></a>

## UMLDeformerModelInstance::HasValidTransforms

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModelInstance.h, строка 246 · prototype

```
UE_API bool UMLDeformerModelInstance::HasValidTransforms() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78443)

Комментарий исходника

```
Check whether we have valid transforms in the skeletal mesh component.
When this returns false, we can't really execute the deformer.
@return Returns true if the skeletal mesh component, or its leader component has non-empty transform buffers.
```

<a id="sym-78749"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMLDeformer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
The log category for the ML Deformer framework.
```

<a id="sym-78750"></a>

## UE::MLDeformer::FMLDeformerModule::StartupModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModule.h, строка 24 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0079.md#sym-78448)

Комментарий исходника

```
IModuleInterface overrides.
```

<a id="sym-78751"></a>

## UE::MLDeformer::FMLDeformerModule::ShutdownModule

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModule.h, строка 25 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0079.md#sym-78449)

<a id="sym-78752"></a>

## UE::MLDeformer::FMLDeformerModule::GetMaxLODLevelsOnCookCVar

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerModule.h, строка 28 · function

```
const IConsoleVariable & UE::MLDeformer::FMLDeformerModule::GetMaxLODLevelsOnCookCVar() const
```

Границы Ctags · строки 28–28

```
28 Возвращает *CVarMLDeformerMaxLODLevels
```

<a id="sym-78753"></a>

## UMLDeformerMorphModel::UMLDeformerMorphModel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 28 · prototype

```
UE_API UMLDeformerMorphModel::UMLDeformerMorphModel(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0079.md#sym-78450)

<a id="sym-78754"></a>

## UMLDeformerMorphModel::IsNeuralNetworkOnGPU

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 31 · function

```
bool UMLDeformerMorphModel::IsNeuralNetworkOnGPU() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-78755"></a>

## UMLDeformerMorphModel::DoesSupportLOD

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 32 · function

```
bool UMLDeformerMorphModel::DoesSupportLOD() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-78756"></a>

## UMLDeformerMorphModel::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 33 · prototype

```
UE_API void UMLDeformerMorphModel::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0079.md#sym-78451)

<a id="sym-78757"></a>

## UMLDeformerMorphModel::CreateInputInfo

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 34 · prototype

```
UE_API UMLDeformerInputInfo * UMLDeformerMorphModel::CreateInputInfo()
```

[Разбор связанной реализации](symbols-0079.md#sym-78454)

<a id="sym-78758"></a>

## UMLDeformerMorphModel::CreateModelInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 35 · prototype

```
UE_API UMLDeformerModelInstance * UMLDeformerMorphModel::CreateModelInstance(UMLDeformerComponent * Component)
```

[Разбор связанной реализации](symbols-0079.md#sym-78459)

<a id="sym-78759"></a>

## UMLDeformerMorphModel::UpdateMemoryUsage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 37 · prototype

```
UE_API void UMLDeformerMorphModel::UpdateMemoryUsage()
```

[Разбор связанной реализации](symbols-0079.md#sym-78477)

<a id="sym-78760"></a>

## UMLDeformerMorphModel::FinalizeMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 38 · prototype

```
UE_API void UMLDeformerMorphModel::FinalizeMorphTargets()
```

[Разбор связанной реализации](symbols-0079.md#sym-78478)

<a id="sym-78761"></a>

## UMLDeformerMorphModel::HasRawMorph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 39 · prototype

```
UE_API bool UMLDeformerMorphModel::HasRawMorph() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78479)

<a id="sym-78762"></a>

## UMLDeformerMorphModel::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 44 · prototype

```
UE_API void UMLDeformerMorphModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78465)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78763"></a>

## UMLDeformerMorphModel::IsReadyForFinishDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 45 · prototype

```
UE_API bool UMLDeformerMorphModel::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78466)

<a id="sym-78764"></a>

## UMLDeformerMorphModel::PostLoad

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 46 · prototype

```
UE_API void UMLDeformerMorphModel::PostLoad()
```

[Разбор связанной реализации](symbols-0079.md#sym-78455)

<a id="sym-78765"></a>

## UMLDeformerMorphModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 47 · prototype

```
UE_API void UMLDeformerMorphModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78456)

<a id="sym-78766"></a>

## UMLDeformerMorphModel::GetNumMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 50 · prototype

```
UE_API int32 UMLDeformerMorphModel::GetNumMorphTargets(int32 LOD) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78457)

<a id="sym-78767"></a>

## UMLDeformerMorphModel::GetCompressedMorphDataSizeInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 51 · function

```
uint64 UMLDeformerMorphModel::GetCompressedMorphDataSizeInBytes() const
```

AST · строки 51–51

```
51 Возвращает CompressedMorphDataSizeInBytes
```

<a id="sym-78768"></a>

## UMLDeformerMorphModel::GetUncompressedMorphDataSizeInBytes

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 52 · function

```
uint64 UMLDeformerMorphModel::GetUncompressedMorphDataSizeInBytes() const
```

AST · строки 52–52

```
52 Возвращает UncompressedMorphDataSizeInBytes
```

<a id="sym-78769"></a>

## UMLDeformerMorphModel::GetMorphDeltaZeroThreshold

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 54 · function

```
float UMLDeformerMorphModel::GetMorphDeltaZeroThreshold() const
```

AST · строки 54–54

```
54 Возвращает MorphDeltaZeroThreshold
```

<a id="sym-78770"></a>

## UMLDeformerMorphModel::GetMorphCompressionLevel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 55 · function

```
float UMLDeformerMorphModel::GetMorphCompressionLevel() const
```

AST · строки 55–55

```
55 Возвращает MorphCompressionLevel
```

<a id="sym-78771"></a>

## UMLDeformerMorphModel::GetMaxMorphTargetErrorInUnits

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 56 · function

```
float UMLDeformerMorphModel::GetMaxMorphTargetErrorInUnits() const
```

AST · строки 56–56

```
56 Возвращает !MorphTargetErrorOrder.IsEmpty() ? MorphTargetErrors[MorphTargetErrorOrder[0]] : 0.0f
```

<a id="sym-78772"></a>

## UMLDeformerMorphModel::GetIncludeMorphTargetNormals

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 57 · function

```
bool UMLDeformerMorphModel::GetIncludeMorphTargetNormals() const
```

AST · строки 57–57

```
57 Возвращает bIncludeNormals
```

<a id="sym-78773"></a>

## UMLDeformerMorphModel::GetMaskChannel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 58 · function

```
EMLDeformerMaskChannel UMLDeformerMorphModel::GetMaskChannel() const
```

AST · строки 58–58

```
58 Возвращает MaskChannel
```

<a id="sym-78774"></a>

## UMLDeformerMorphModel::GetInvertMaskChannel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 59 · function

```
bool UMLDeformerMorphModel::GetInvertMaskChannel() const
```

AST · строки 59–59

```
59 Возвращает bInvertMaskChannel
```

<a id="sym-78775"></a>

## UMLDeformerMorphModel::GetHasOnlyEmptyMorphs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 60 · function

```
bool UMLDeformerMorphModel::GetHasOnlyEmptyMorphs() const
```

AST · строки 60–60

```
60 Возвращает bHasOnlyEmptyMorphs
```

<a id="sym-78776"></a>

## UMLDeformerMorphModel::CanDynamicallyUpdateMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 63 · prototype

```
UE_API bool UMLDeformerMorphModel::CanDynamicallyUpdateMorphTargets() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78458)

<a id="sym-78777"></a>

## UMLDeformerMorphModel::SetMorphDeltaZeroThreshold

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 65 · function

```
void UMLDeformerMorphModel::SetMorphDeltaZeroThreshold(float Threshold)
```

Выполняет присваивание MorphDeltaZeroThreshold из Threshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в MorphDeltaZeroThreshold значение Threshold
```

<a id="sym-78778"></a>

## UMLDeformerMorphModel::SetMorphCompressionLevel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 66 · function

```
void UMLDeformerMorphModel::SetMorphCompressionLevel(float Tolerance)
```

Выполняет присваивание MorphCompressionLevel из Tolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в MorphCompressionLevel значение Tolerance
```

<a id="sym-78779"></a>

## UMLDeformerMorphModel::SetIncludeMorphTargetNormals

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 67 · function

```
void UMLDeformerMorphModel::SetIncludeMorphTargetNormals(bool bInclude)
```

Выполняет присваивание bIncludeNormals из bInclude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в bIncludeNormals значение bInclude
```

<a id="sym-78780"></a>

## UMLDeformerMorphModel::SetMaskChannel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 68 · function

```
void UMLDeformerMorphModel::SetMaskChannel(EMLDeformerMaskChannel Channel)
```

Выполняет присваивание MaskChannel из Channel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в MaskChannel значение Channel
```

<a id="sym-78781"></a>

## UMLDeformerMorphModel::SetInvertMaskChannel

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 69 · function

```
void UMLDeformerMorphModel::SetInvertMaskChannel(bool bInvert)
```

Выполняет присваивание bInvertMaskChannel из bInvert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bInvertMaskChannel значение bInvert
```

<a id="sym-78782"></a>

## UMLDeformerMorphModel::SetClampMorphTargetsWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 70 · function

```
void UMLDeformerMorphModel::SetClampMorphTargetsWeights(bool bEnabled)
```

Выполняет присваивание bClampMorphWeights из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в bClampMorphWeights значение bEnabled
```

<a id="sym-78783"></a>

## UMLDeformerMorphModel::SetHasOnlyEmptyMorphs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 71 · function

```
void UMLDeformerMorphModel::SetHasOnlyEmptyMorphs(bool bOnlyEmpty)
```

Выполняет присваивание bHasOnlyEmptyMorphs из bOnlyEmpty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в bHasOnlyEmptyMorphs значение bOnlyEmpty
```

<a id="sym-78784"></a>

## UMLDeformerMorphModel::GetMorphDeltaZeroThresholdPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 75 · function

```
FName UMLDeformerMorphModel::GetMorphDeltaZeroThresholdPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, MorphDeltaZeroThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, MorphDeltaZeroThreshold)
```

<a id="sym-78785"></a>

## UMLDeformerMorphModel::GetMorphCompressionLevelPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 76 · function

```
FName UMLDeformerMorphModel::GetMorphCompressionLevelPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, MorphCompressionLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, MorphCompressionLevel)
```

<a id="sym-78786"></a>

## UMLDeformerMorphModel::GetIncludeMorphTargetNormalsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 77 · function

```
FName UMLDeformerMorphModel::GetIncludeMorphTargetNormalsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, bIncludeNormals. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, bIncludeNormals)
```

<a id="sym-78787"></a>

## UMLDeformerMorphModel::GetMaskChannelPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 78 · function

```
FName UMLDeformerMorphModel::GetMaskChannelPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, MaskChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, MaskChannel)
```

<a id="sym-78788"></a>

## UMLDeformerMorphModel::GetInvertMaskChannelPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 79 · function

```
FName UMLDeformerMorphModel::GetInvertMaskChannelPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, bInvertMaskChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, bInvertMaskChannel)
```

<a id="sym-78789"></a>

## UMLDeformerMorphModel::GetCompressedMorphDataSizeInBytesPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 80 · function

```
FName UMLDeformerMorphModel::GetCompressedMorphDataSizeInBytesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, CompressedMorphDataSizeInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, CompressedMorphDataSizeInBytes)
```

<a id="sym-78790"></a>

## UMLDeformerMorphModel::GetUncompressedMorphDataSizeInBytesPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 81 · function

```
FName UMLDeformerMorphModel::GetUncompressedMorphDataSizeInBytesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, UncompressedMorphDataSizeInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, UncompressedMorphDataSizeInBytes)
```

<a id="sym-78791"></a>

## UMLDeformerMorphModel::GetClampMorphTargetWeightsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 82 · function

```
FName UMLDeformerMorphModel::GetClampMorphTargetWeightsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, bClampMorphWeights. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, bClampMorphWeights)
```

<a id="sym-78792"></a>

## UMLDeformerMorphModel::GetGlobalMaskAttributePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 85 · function

```
FName UMLDeformerMorphModel::GetGlobalMaskAttributePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModel, VertexAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModel, VertexAttributeName)
```

<a id="sym-78793"></a>

## UMLDeformerMorphModel::UpdateStatistics

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 90 · prototype

```
UE_API void UMLDeformerMorphModel::UpdateStatistics()
```

[Разбор связанной реализации](symbols-0079.md#sym-78468)

Комментарий исходника

```
Update the statistics properties of this model.
```

<a id="sym-78794"></a>

## UMLDeformerMorphModel::SetMorphTargetDeltaFloats

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 102 · prototype

```
UE_API void UMLDeformerMorphModel::SetMorphTargetDeltaFloats(const TArray<float> & Deltas)
```

[Разбор связанной реализации](symbols-0079.md#sym-78460)

Комментарий исходника

```
Set the per vertex deltas, as a set of floats. Each vertex delta must have 3 floats.
These deltas are used to generate compressed morph targets internally. You typically call this method from inside
the python training script once your morph target deltas have been generated there.
Concatenate all deltas into one buffer, so like this [morphdeltas_target0, morphdeltas_target1, ..., morphdeltas_targetN].
The vertex ordering should be: [(x, y, z), (x, y, z), (x, y, z)].
This is the same as SetMorphTargetDeltas, except that this takes an array of floats instead of vectors.
@param Deltas The array of floats that contains the deltas. The number of items in the array must be equal to (NumMorphs * NumBaseMeshVerts * 3).
```

<a id="sym-78795"></a>

## UMLDeformerMorphModel::SetMorphTargetDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 113 · prototype

```
UE_API void UMLDeformerMorphModel::SetMorphTargetDeltas(const TArray<FVector3f> & Deltas)
```

[Разбор связанной реализации](symbols-0079.md#sym-78461)

Комментарий исходника

```
Set the morph target model deltas as an array of 3D vectors.
These deltas are used to generate compressed morph targets internally. You typically call this method from inside
the python training script once your morph target deltas have been generated there.
Concatenate all deltas into one buffer, so like this [morphdeltas_target0, morphdeltas_target1, ..., morphdeltas_targetN].
This is the same as SetMorphTargetDeltaFloats, except that it takes vectors instead of floats.
@param Deltas The array of 3D vectors that contains the vertex deltas. The number of items in the array must be equal to (NumMorphs * NumBaseMeshVerts).
```

<a id="sym-78796"></a>

## UMLDeformerMorphModel::SetMorphTargetsErrorOrder

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 122 · prototype

```
UE_API void UMLDeformerMorphModel::SetMorphTargetsErrorOrder(const TArray<int32> & MorphTargetOrder,const TArray<float> & ErrorValues)
```

[Разбор связанной реализации](symbols-0079.md#sym-78467)

Комментарий исходника

```
Set the order of importance during LOD, for the morph targets.
Basically this specifies the sorted order of the morph targets, based on the error they introduce when disabling them.
@param MorphTargetOrder The array of morph target indices, starting with the most important morph target, and ending with the least important morph target's index.
@param ErrorValues The error value for each morph target (not sorted), so index 0 contains the error value of the first morph target, which isn't necesarrily the one with highest error.
```

<a id="sym-78797"></a>

## UMLDeformerMorphModel::SetMorphTargetsMaxWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 136 · function

```
void UMLDeformerMorphModel::SetMorphTargetsMaxWeights(const TArray<float> & MaxWeights)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-78798"></a>

## UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 147 · prototype

```
UE_API void UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights(const TArray<float> & MinValues,const TArray<float> & MaxValues)
```

[Разбор связанной реализации](symbols-0079.md#sym-78470)

Комментарий исходника

```
Set the minimum and maximum values that the morph targets weights have seen during training.
We can clamp the network output weights within these ranges to try to make sure that the output doesn't go wild
when we give inputs that are far outside of the range we have seen during training.
The size of the array must equal the number of morph targets, or empty. In case it is empty, clamping will be ignored, even when enabled.
@param MinValues The minimum weigth values, one for each morph target.
@param MaxValues The maximum weight values, one for each morph target.
```

<a id="sym-78799"></a>

## UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 156 · prototype

```
UE_API void UMLDeformerMorphModel::SetMorphTargetsMinMaxWeights(const TArray<FFloatInterval> & MinMaxValues)
```

[Разбор связанной реализации](symbols-0079.md#sym-78469)

Комментарий исходника

```
Set the minimum and maximum values that the morph targets weights have seen during training.
We can clamp the network output weights within these ranges to try to make sure that the output doesn't go wild
when we give inputs that are far outside of the range we have seen during training.
The size of the array must equal the number of morph targets, or empty. In case it is empty, clamping will be ignored, even when enabled.
@param MinMaxValues The array of float intervals that contain the min and max values, one for each morph target.
```

<a id="sym-78800"></a>

## UMLDeformerMorphModel::GetMorphTargetsMinMaxWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 169 · function

```
const TArray<FFloatInterval> & UMLDeformerMorphModel::GetMorphTargetsMinMaxWeights() const
```

Границы Ctags · строки 169–169

```
169 Возвращает MorphTargetsMinMaxWeights
```

<a id="sym-78801"></a>

## UMLDeformerMorphModel::IsMorphWeightClampingEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 180 · function

```
bool UMLDeformerMorphModel::IsMorphWeightClampingEnabled() const
```

AST · строки 180–180

```
180 Возвращает bClampMorphWeights
```

<a id="sym-78802"></a>

## UMLDeformerMorphModel::ClampMorphTargetWeights

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 186 · prototype

```
UE_API void UMLDeformerMorphModel::ClampMorphTargetWeights(TArrayView<float> WeightsArray)
```

[Разбор связанной реализации](symbols-0079.md#sym-78471)

Комментарий исходника

```
Perform the actual weight clamping to the values as set inside the MorphTargetsMinMaxWeights member.
@param WeightsArray The array of input weights, that will be clamped. This method will modify the array values.
```

<a id="sym-78803"></a>

## UMLDeformerMorphModel::GetMorphTargetDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 193 · function

```
const TArray<FVector3f> & UMLDeformerMorphModel::GetMorphTargetDeltas() const
```

Границы Ctags · строки 193–193

```
193 Возвращает MorphTargetDeltas
```

<a id="sym-78804"></a>

## UMLDeformerMorphModel::GetMorphTargetDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 194 · function

```
TArray<FVector3f> & UMLDeformerMorphModel::GetMorphTargetDeltas()
```

Границы Ctags · строки 194–194

```
194 Возвращает MorphTargetDeltas
```

<a id="sym-78805"></a>

## UMLDeformerMorphModel::GetMorphTargetSet

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 199 · function

```
TSharedPtr<FExternalMorphSet> UMLDeformerMorphModel::GetMorphTargetSet(int32 LOD) const
```

AST · строки 199–199

```
199 Возвращает MorphTargetSets.IsValidIndex(LOD) ? MorphTargetSets[LOD] : TSharedPtr<FExternalMorphSet>()
```

<a id="sym-78806"></a>

## UMLDeformerMorphModel::GetNumLODs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 202 · function

```
int32 UMLDeformerMorphModel::GetNumLODs() const
```

Возвращает результат MorphTargetSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает MorphTargetSets.Num()
```

<a id="sym-78807"></a>

## UMLDeformerMorphModel::ClearMorphTargetSets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 203 · prototype

```
UE_API void UMLDeformerMorphModel::ClearMorphTargetSets()
```

[Разбор связанной реализации](symbols-0079.md#sym-78462)

<a id="sym-78808"></a>

## UMLDeformerMorphModel::AddMorphSets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 204 · prototype

```
UE_API void UMLDeformerMorphModel::AddMorphSets(int32 NumToAdd)
```

[Разбор связанной реализации](symbols-0079.md#sym-78463)

<a id="sym-78809"></a>

## UMLDeformerMorphModel::GetMorphTargetDeltaStartIndex

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 212 · prototype

```
UE_API int32 UMLDeformerMorphModel::GetMorphTargetDeltaStartIndex(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78464)

Комментарий исходника

```
Get the start index into the array of deltas (vectors3's), for a given morph target.
This does not perform a bounds check to see if MorphTargetIndex is in a valid range, so be aware.
@param MorphTargetIndex The morph target index.
@return The start index, or INDEX_NONE in case there are no deltas.
```

<a id="sym-78810"></a>

## UMLDeformerMorphModel::GetMorphTargetErrorValues

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 221 · prototype

```
UE_API TArrayView<const float> UMLDeformerMorphModel::GetMorphTargetErrorValues() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78472)

Комментарий исходника

```
Get the morph target error values.
This is an error value for each morph target, which indicates how much error you would introduce when disabling that specific morph target.
It can be used as some sort of LOD system, where we disable morph targets that are marked with an error below a specific threshold.
Keep in mind that the first morph target always contains the means, and is always active. So actually you have to +1 the index.
@return The array view of the error values.
```

<a id="sym-78811"></a>

## UMLDeformerMorphModel::GetMorphTargetErrorOrder

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 228 · prototype

```
UE_API TArrayView<const int32> UMLDeformerMorphModel::GetMorphTargetErrorOrder() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78473)

Комментарий исходника

```
Get the array of morph target indices, sorted by error value, from largest to smallest error.
So the first array value contains the index of the most important morph target and the last element contains the least important morph target.
@return An array view of the morph target indices.
```

<a id="sym-78812"></a>

## UMLDeformerMorphModel::GetMorphTargetError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 236 · prototype

```
UE_API float UMLDeformerMorphModel::GetMorphTargetError(int32 MorphIndex) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78474)

Комментарий исходника

```
Get the estimated error that disabling a specific morph target would introduce.
This error is represented in units, so in cm.
@param MorphIndex The morph target index to get the error for.
@return The estimated error value, in cm.
```

<a id="sym-78813"></a>

## UMLDeformerMorphModel::SetMorphTargetError

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 244 · prototype

```
UE_API void UMLDeformerMorphModel::SetMorphTargetError(int32 MorphIndex,float Error)
```

[Разбор связанной реализации](symbols-0079.md#sym-78475)

Комментарий исходника

```
Set the estimated error that disabling a specific morph target would introduce.
This error is represented in units, so in cm.
@param MorphIndex The morph target index to get the error for.
@param Error The estimated error value, in cm.
```

<a id="sym-78814"></a>

## UMLDeformerMorphModel::GetGlobalMaskAttributeName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModel.h, строка 248 · prototype

```
UE_API FName UMLDeformerMorphModel::GetGlobalMaskAttributeName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78476)

Комментарий исходника

```
Get the name of the attribute used for the global mask.
```

<a id="sym-78815"></a>

## UMLDeformerMorphModelInputInfo::Serialize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInputInfo.h, строка 19 · prototype

```
UE_API void UMLDeformerMorphModelInputInfo::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0079.md#sym-78480)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-78816"></a>

## UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInputInfo.h, строка 23 · prototype

```
UE_API TArray<float> & UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer()
```

[Разбор связанной реализации](symbols-0079.md#sym-78481)

<a id="sym-78817"></a>

## UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInputInfo.h, строка 24 · prototype

```
UE_API const TArray<float> & UMLDeformerMorphModelInputInfo::GetInputItemMaskBuffer() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78482)

<a id="sym-78818"></a>

## UMLDeformerMorphModelInputInfo::GetMaskForItem

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInputInfo.h, строка 25 · prototype

```
UE_API const TArrayView<const float> UMLDeformerMorphModelInputInfo::GetMaskForItem(int32 MaskItemIndex) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78483)

<a id="sym-78819"></a>

## UMLDeformerMorphModelInstance::Init

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 30 · prototype

```
UE_API void UMLDeformerMorphModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

[Разбор связанной реализации](symbols-0079.md#sym-78484)

Комментарий исходника

```
UMLDeformerModelInstance overrides.
```

<a id="sym-78820"></a>

## UMLDeformerMorphModelInstance::PostMLDeformerComponentInit

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 31 · prototype

```
UE_API void UMLDeformerMorphModelInstance::PostMLDeformerComponentInit()
```

[Разбор связанной реализации](symbols-0079.md#sym-78489)

<a id="sym-78821"></a>

## UMLDeformerMorphModelInstance::BeginDestroy

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 32 · prototype

```
UE_API void UMLDeformerMorphModelInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0079.md#sym-78488)

<a id="sym-78822"></a>

## UMLDeformerMorphModelInstance::HandleZeroModelWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 33 · prototype

```
UE_API void UMLDeformerMorphModelInstance::HandleZeroModelWeight()
```

[Разбор связанной реализации](symbols-0079.md#sym-78491)

<a id="sym-78823"></a>

## UMLDeformerMorphModelInstance::IsValidForDataProvider

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 34 · prototype

```
UE_API bool UMLDeformerMorphModelInstance::IsValidForDataProvider() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78485)

<a id="sym-78824"></a>

## UMLDeformerMorphModelInstance::PostTick

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 35 · prototype

```
UE_API void UMLDeformerMorphModelInstance::PostTick(bool bExecuteCalled)
```

[Разбор связанной реализации](symbols-0079.md#sym-78486)

<a id="sym-78825"></a>

## UMLDeformerMorphModelInstance::GetExternalMorphSetID

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 38 · prototype

```
UE_API int32 UMLDeformerMorphModelInstance::GetExternalMorphSetID() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78487)

<a id="sym-78826"></a>

## UMLDeformerMorphModelInstance::FindWeightData

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelInstance.h, строка 45 · prototype

```
UE_API FExternalMorphSetWeights * UMLDeformerMorphModelInstance::FindWeightData(int32 LOD) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78490)

Комментарий исходника

```
Find the external morph target weight data for this model instance.
@param LOD The LOD level to get the weight data for.
@return A pointer to the weight data, or a nullptr in case it cannot be found.
```

<a id="sym-78827"></a>

## FMLDeformerMorphModelQualityLevel::GENERATED_USTRUCT_BODY

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelQualityLevel.h, строка 16 · function

```
FMLDeformerMorphModelQualityLevel::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 16–19

```
19 Возвращает MaxActiveMorphs
```

<a id="sym-78828"></a>

## FMLDeformerMorphModelQualityLevel::SetMaxActiveMorphs

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelQualityLevel.h, строка 20 · function

```
void FMLDeformerMorphModelQualityLevel::SetMaxActiveMorphs(int32 NumMorphs)
```

Выполняет присваивание MaxActiveMorphs из NumMorphs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в MaxActiveMorphs значение NumMorphs
```

<a id="sym-78829"></a>

## UMLDeformerMorphModelVizSettings::SetMorphTargetNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelVizSettings.h, строка 19 · function

```
void UMLDeformerMorphModelVizSettings::SetMorphTargetNumber(int32 MorphIndexToPreview)
```

Выполняет присваивание MorphTargetNumber из MorphIndexToPreview. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–19

```
19 Записывает в MorphTargetNumber значение MorphIndexToPreview
```

<a id="sym-78830"></a>

## UMLDeformerMorphModelVizSettings::SetDrawMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelVizSettings.h, строка 20 · function

```
void UMLDeformerMorphModelVizSettings::SetDrawMorphTargets(bool bDraw)
```

Выполняет присваивание bDrawMorphTargets из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в bDrawMorphTargets значение bDraw
```

<a id="sym-78831"></a>

## UMLDeformerMorphModelVizSettings::GetMorphTargetNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelVizSettings.h, строка 22 · function

```
int32 UMLDeformerMorphModelVizSettings::GetMorphTargetNumber() const
```

AST · строки 22–22

```
22 Возвращает MorphTargetNumber
```

<a id="sym-78832"></a>

## UMLDeformerMorphModelVizSettings::GetDrawMorphTargets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelVizSettings.h, строка 23 · function

```
bool UMLDeformerMorphModelVizSettings::GetDrawMorphTargets() const
```

AST · строки 23–23

```
23 Возвращает bDrawMorphTargets
```

<a id="sym-78833"></a>

## UMLDeformerMorphModelVizSettings::GetMorphTargetNumberPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelVizSettings.h, строка 26 · function

```
FName UMLDeformerMorphModelVizSettings::GetMorphTargetNumberPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModelVizSettings, MorphTargetNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModelVizSettings, MorphTargetNumber)
```

<a id="sym-78834"></a>

## UMLDeformerMorphModelVizSettings::GetDrawMorphTargetsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerMorphModelVizSettings.h, строка 27 · function

```
FName UMLDeformerMorphModelVizSettings::GetDrawMorphTargetsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerMorphModelVizSettings, bDrawMorphTargets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerMorphModelVizSettings, bDrawMorphTargets)
```

<a id="sym-78835"></a>

## UE::MLDeformer::FMLDeformerObjectVersion::FMLDeformerObjectVersion

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerObjectVersion.h, строка 14 · prototype

```
UE::MLDeformer::FMLDeformerObjectVersion::FMLDeformerObjectVersion()
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-78836"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::FMLDeformerPerfCounter

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 16 · prototype

```
UE_API UE::MLDeformer::FMLDeformerPerfCounter::FMLDeformerPerfCounter()
```

[Разбор связанной реализации](symbols-0079.md#sym-78492)

<a id="sym-78837"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::SetHistorySize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 19 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPerfCounter::SetHistorySize(int32 NumHistoryItems)
```

[Разбор связанной реализации](symbols-0079.md#sym-78493)

Комментарий исходника

```
Main methods.
```

<a id="sym-78838"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::Reset

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 20 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPerfCounter::Reset()
```

[Разбор связанной реализации](symbols-0079.md#sym-78502)

<a id="sym-78839"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::BeginSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 21 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPerfCounter::BeginSample()
```

[Разбор связанной реализации](symbols-0079.md#sym-78494)

<a id="sym-78840"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::EndSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 22 · prototype

```
UE_API void UE::MLDeformer::FMLDeformerPerfCounter::EndSample()
```

[Разбор связанной реализации](symbols-0079.md#sym-78495)

<a id="sym-78841"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCycles

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 25 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCycles() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78496)

Комментарий исходника

```
Get statistics.
```

<a id="sym-78842"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMin

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 26 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMin() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78497)

<a id="sym-78843"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMax

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 27 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesMax() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78498)

<a id="sym-78844"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesAverage

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 28 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerPerfCounter::GetCyclesAverage() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78499)

<a id="sym-78845"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetNumSamples

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 29 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerPerfCounter::GetNumSamples() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78500)

<a id="sym-78846"></a>

## UE::MLDeformer::FMLDeformerPerfCounter::GetHistorySize

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerPerfCounter.h, строка 30 · prototype

```
UE_API int32 UE::MLDeformer::FMLDeformerPerfCounter::GetHistorySize() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78501)

<a id="sym-78847"></a>

## UMLDeformerTrainingDataProcessorSettings::UMLDeformerTrainingDataProcessorSettings

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingDataProcessorSettings.h, строка 77 · prototype

```
UMLDeformerTrainingDataProcessorSettings::UMLDeformerTrainingDataProcessorSettings()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78848"></a>

## UMLDeformerTrainingDataProcessorSettings::FindSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingDataProcessorSettings.h, строка 85 · prototype

```
UE_API USkeleton * UMLDeformerTrainingDataProcessorSettings::FindSkeleton() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78504)

Комментарий исходника

```
This returns a pointer to the skeleton used by the SkeletalMesh that is set in the UMLDeformerModel that this settings class is part of.
If there is no skeletal mesh set on the model, a nullptr will be returned.
@return A pointer to the skeleton we should be using, or nullptr if not found.
```

<a id="sym-78849"></a>

## UMLDeformerTrainingDataProcessorSettings::GetNumInputAnimationFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingDataProcessorSettings.h, строка 92 · prototype

```
UE_API int32 UMLDeformerTrainingDataProcessorSettings::GetNumInputAnimationFrames() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78505)

Комментарий исходника

```
Get the number of frames of all enabled input animations combined.
This will ignore disabled input animations. It will try to load the animation sequences and get their number of frames and sum them up.
@return The number of frames that would be sampled.
```

<a id="sym-78850"></a>

## UMLDeformerTrainingDataProcessorSettings::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingDataProcessorSettings.h, строка 100 · prototype

```
UE_API bool UMLDeformerTrainingDataProcessorSettings::IsValid(const USkeleton * Skeleton) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78503)

Комментарий исходника

```
Check whether these settings are valid when used with a given skeleton.
The skeleton we use is likely the skeleton used by the ML Deformer asset.
@param Skeleton The skeleton to check against. This makes sure the input animations must be the same as this provided skeleton.
@return Returns true if this configuration is valid, or false otherwise.
```

<a id="sym-78851"></a>

## FMLDeformerTrainingInputAnim::~FMLDeformerTrainingInputAnim

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 22 · prototype

```
FMLDeformerTrainingInputAnim::~FMLDeformerTrainingInputAnim()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78852"></a>

## FMLDeformerTrainingInputAnim::GetNumFramesToSample

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 29 · function

```
int32 FMLDeformerTrainingInputAnim::GetNumFramesToSample() const
```

AST · строки 29–29

```
29 Вызывает ensureMsgf(false, TEXT("Please overload the FMLDeformerTrainingInputAnim::GetNumFramesToSample() method."))
29 Возвращает 0
```

<a id="sym-78853"></a>

## FMLDeformerTrainingInputAnim::IsValid

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 32 · function

```
bool FMLDeformerTrainingInputAnim::IsValid() const
```

AST · строки 32–32

```
32 Возвращает GetAnimSequence() != nullptr
```

<a id="sym-78854"></a>

## FMLDeformerTrainingInputAnim::ExtractNumAnimFrames

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 35 · function

```
int32 FMLDeformerTrainingInputAnim::ExtractNumAnimFrames() const
```

AST · строки 35–35

```
35 Объявляет — const UAnimSequence* Anim = GetAnimSequence();
35 Возвращает Anim ? Anim->GetNumberOfSampledKeys() : 0
```

<a id="sym-78855"></a>

## FMLDeformerTrainingInputAnim::SetEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 37 · function

```
void FMLDeformerTrainingInputAnim::SetEnabled(bool bEnable)
```

Выполняет присваивание bEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bEnabled значение bEnable
```

<a id="sym-78856"></a>

## FMLDeformerTrainingInputAnim::SetAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 38 · function

```
void FMLDeformerTrainingInputAnim::SetAnimSequence(TSoftObjectPtr<UAnimSequence> Seq)
```

Выполняет присваивание AnimSequence из Seq. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в AnimSequence значение Seq
```

<a id="sym-78857"></a>

## FMLDeformerTrainingInputAnim::SetUseCustomRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 39 · function

```
void FMLDeformerTrainingInputAnim::SetUseCustomRange(bool bCustomRange)
```

Выполняет присваивание bUseCustomRange из bCustomRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bUseCustomRange значение bCustomRange
```

<a id="sym-78858"></a>

## FMLDeformerTrainingInputAnim::SetStartFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 40 · function

```
void FMLDeformerTrainingInputAnim::SetStartFrame(int32 FrameIndex)
```

Выполняет присваивание StartFrame из FrameIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в StartFrame значение FrameIndex
```

<a id="sym-78859"></a>

## FMLDeformerTrainingInputAnim::SetEndFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 41 · function

```
void FMLDeformerTrainingInputAnim::SetEndFrame(int32 FrameIndex)
```

Выполняет присваивание EndFrame из FrameIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в EndFrame значение FrameIndex
```

<a id="sym-78860"></a>

## FMLDeformerTrainingInputAnim::SetVertexMask

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 42 · function

```
void FMLDeformerTrainingInputAnim::SetVertexMask(FName MaskName)
```

Выполняет присваивание VertexMask из MaskName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в VertexMask значение MaskName
```

<a id="sym-78861"></a>

## FMLDeformerTrainingInputAnim::IsEnabled

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 44 · function

```
bool FMLDeformerTrainingInputAnim::IsEnabled() const
```

AST · строки 44–44

```
44 Возвращает bEnabled
```

<a id="sym-78862"></a>

## FMLDeformerTrainingInputAnim::GetUseCustomRange

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 45 · function

```
bool FMLDeformerTrainingInputAnim::GetUseCustomRange() const
```

AST · строки 45–45

```
45 Возвращает bUseCustomRange
```

<a id="sym-78863"></a>

## FMLDeformerTrainingInputAnim::GetStartFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 46 · function

```
int32 FMLDeformerTrainingInputAnim::GetStartFrame() const
```

AST · строки 46–46

```
46 Возвращает StartFrame
```

<a id="sym-78864"></a>

## FMLDeformerTrainingInputAnim::GetEndFrame

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 47 · function

```
int32 FMLDeformerTrainingInputAnim::GetEndFrame() const
```

AST · строки 47–47

```
47 Возвращает EndFrame
```

<a id="sym-78865"></a>

## FMLDeformerTrainingInputAnim::GetVertexMask

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 48 · function

```
FName FMLDeformerTrainingInputAnim::GetVertexMask() const
```

AST · строки 48–48

```
48 Возвращает VertexMask
```

<a id="sym-78866"></a>

## FMLDeformerTrainingInputAnim::GetAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 49 · function

```
const UAnimSequence * FMLDeformerTrainingInputAnim::GetAnimSequence() const
```

Возвращает результат AnimSequence.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает AnimSequence.LoadSynchronous()
```

<a id="sym-78867"></a>

## FMLDeformerTrainingInputAnim::GetAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 50 · function

```
UAnimSequence * FMLDeformerTrainingInputAnim::GetAnimSequence()
```

Возвращает результат AnimSequence.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает AnimSequence.LoadSynchronous()
```

<a id="sym-78868"></a>

## FMLDeformerTrainingInputAnim::GetAnimSequenceSoftObjectPtr

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 51 · function

```
const TSoftObjectPtr<UAnimSequence> & FMLDeformerTrainingInputAnim::GetAnimSequenceSoftObjectPtr() const
```

Границы Ctags · строки 51–51

```
51 Возвращает AnimSequence
```

<a id="sym-78869"></a>

## FMLDeformerTrainingInputAnim::GetAnimSequenceSoftObjectPtr

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 52 · function

```
TSoftObjectPtr<UAnimSequence> & FMLDeformerTrainingInputAnim::GetAnimSequenceSoftObjectPtr()
```

Границы Ctags · строки 52–52

```
52 Возвращает AnimSequence
```

<a id="sym-78870"></a>

## FMLDeformerTrainingInputAnim::GetAnimSequencePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 54 · function

```
FName FMLDeformerTrainingInputAnim::GetAnimSequencePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerTrainingInputAnim, AnimSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingInputAnim, AnimSequence)
```

<a id="sym-78871"></a>

## FMLDeformerTrainingInputAnim::GetEnabledPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 55 · function

```
FName FMLDeformerTrainingInputAnim::GetEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerTrainingInputAnim, bEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingInputAnim, bEnabled)
```

<a id="sym-78872"></a>

## FMLDeformerTrainingInputAnim::GetUseCustomRangePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 56 · function

```
FName FMLDeformerTrainingInputAnim::GetUseCustomRangePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerTrainingInputAnim, bUseCustomRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingInputAnim, bUseCustomRange)
```

<a id="sym-78873"></a>

## FMLDeformerTrainingInputAnim::GetStartFramePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 57 · function

```
FName FMLDeformerTrainingInputAnim::GetStartFramePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerTrainingInputAnim, StartFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingInputAnim, StartFrame)
```

<a id="sym-78874"></a>

## FMLDeformerTrainingInputAnim::GetEndFramePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 58 · function

```
FName FMLDeformerTrainingInputAnim::GetEndFramePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerTrainingInputAnim, EndFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingInputAnim, EndFrame)
```

<a id="sym-78875"></a>

## FMLDeformerTrainingInputAnim::GetVertexMaskPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerTrainingInputAnim.h, строка 59 · function

```
FName FMLDeformerTrainingInputAnim::GetVertexMaskPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FMLDeformerTrainingInputAnim, VertexMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает GET_MEMBER_NAME_CHECKED(FMLDeformerTrainingInputAnim, VertexMask)
```

<a id="sym-78876"></a>

## UMLDeformerVizSettings::IsEditorOnly

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 62 · function

```
bool UMLDeformerVizSettings::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-78877"></a>

## UMLDeformerVizSettings::PostEditChangeProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 64 · function

```
void UMLDeformerVizSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 64–64

```
64 Вызывает GetOuter()->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-78878"></a>

## UMLDeformerVizSettings::HasTestGroundTruth

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 69 · function

```
bool UMLDeformerVizSettings::HasTestGroundTruth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-78879"></a>

## UMLDeformerVizSettings::SetVisualizationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 71 · function

```
void UMLDeformerVizSettings::SetVisualizationMode(EMLDeformerVizMode Mode)
```

Выполняет присваивание VisualizationMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в VisualizationMode значение Mode
```

<a id="sym-78880"></a>

## UMLDeformerVizSettings::SetDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 72 · function

```
void UMLDeformerVizSettings::SetDeformerGraph(UMeshDeformer * InDeformerGraph)
```

Выполняет присваивание DeformerGraph из InDeformerGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в DeformerGraph значение InDeformerGraph
```

<a id="sym-78881"></a>

## UMLDeformerVizSettings::SetTrainingFrameNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 73 · function

```
void UMLDeformerVizSettings::SetTrainingFrameNumber(int32 FrameNumber)
```

Выполняет присваивание TrainingFrameNumber из FrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в TrainingFrameNumber значение FrameNumber
```

<a id="sym-78882"></a>

## UMLDeformerVizSettings::SetTestingFrameNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 74 · function

```
void UMLDeformerVizSettings::SetTestingFrameNumber(int32 FrameNumber)
```

Выполняет присваивание TestingFrameNumber из FrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в TestingFrameNumber значение FrameNumber
```

<a id="sym-78883"></a>

## UMLDeformerVizSettings::SetWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 75 · function

```
void UMLDeformerVizSettings::SetWeight(float InWeight)
```

Выполняет присваивание Weight из InWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в Weight значение InWeight
```

<a id="sym-78884"></a>

## UMLDeformerVizSettings::SetTestAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 76 · function

```
void UMLDeformerVizSettings::SetTestAnimSequence(UAnimSequence * InAnim)
```

Выполняет присваивание TestAnimSequence из InAnim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в TestAnimSequence значение InAnim
```

<a id="sym-78885"></a>

## UMLDeformerVizSettings::SetMeshSpacing

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 77 · function

```
void UMLDeformerVizSettings::SetMeshSpacing(float Spacing)
```

Выполняет присваивание MeshSpacing из Spacing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в MeshSpacing значение Spacing
```

<a id="sym-78886"></a>

## UMLDeformerVizSettings::SetLabelHeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 78 · function

```
void UMLDeformerVizSettings::SetLabelHeight(float Height)
```

Выполняет присваивание LabelHeight из Height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в LabelHeight значение Height
```

<a id="sym-78887"></a>

## UMLDeformerVizSettings::SetLabelScale

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 79 · function

```
void UMLDeformerVizSettings::SetLabelScale(float Scale)
```

Выполняет присваивание LabelScale из Scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в LabelScale значение Scale
```

<a id="sym-78888"></a>

## UMLDeformerVizSettings::SetDrawLabels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 80 · function

```
void UMLDeformerVizSettings::SetDrawLabels(bool bDraw)
```

Выполняет присваивание bDrawLabels из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в bDrawLabels значение bDraw
```

<a id="sym-78889"></a>

## UMLDeformerVizSettings::SetAnimPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 81 · function

```
void UMLDeformerVizSettings::SetAnimPlaySpeed(float SpeedFactor)
```

Выполняет присваивание AnimPlaySpeed из SpeedFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в AnimPlaySpeed значение SpeedFactor
```

<a id="sym-78890"></a>

## UMLDeformerVizSettings::SetDrawLinearSkinnedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 82 · function

```
void UMLDeformerVizSettings::SetDrawLinearSkinnedActor(bool bDraw)
```

Выполняет присваивание bDrawLinearSkinnedActor из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bDrawLinearSkinnedActor значение bDraw
```

<a id="sym-78891"></a>

## UMLDeformerVizSettings::SetDrawMLDeformedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 83 · function

```
void UMLDeformerVizSettings::SetDrawMLDeformedActor(bool bDraw)
```

Выполняет присваивание bDrawMLDeformedActor из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в bDrawMLDeformedActor значение bDraw
```

<a id="sym-78892"></a>

## UMLDeformerVizSettings::SetDrawGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 84 · function

```
void UMLDeformerVizSettings::SetDrawGroundTruthActor(bool bDraw)
```

Выполняет присваивание bDrawGroundTruthActor из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в bDrawGroundTruthActor значение bDraw
```

<a id="sym-78893"></a>

## UMLDeformerVizSettings::SetDrawMLCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 85 · function

```
void UMLDeformerVizSettings::SetDrawMLCompareActors(bool bDraw)
```

Выполняет присваивание bDrawMLCompareActors из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в bDrawMLCompareActors значение bDraw
```

<a id="sym-78894"></a>

## UMLDeformerVizSettings::SetDrawDebugActorBounds

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 86 · function

```
void UMLDeformerVizSettings::SetDrawDebugActorBounds(bool bDraw)
```

Выполняет присваивание bDrawDebugActorBounds из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bDrawDebugActorBounds значение bDraw
```

<a id="sym-78895"></a>

## UMLDeformerVizSettings::SetDrawVertexDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 87 · function

```
void UMLDeformerVizSettings::SetDrawVertexDeltas(bool bDraw)
```

Выполняет присваивание bDrawDeltas из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в bDrawDeltas значение bDraw
```

<a id="sym-78896"></a>

## UMLDeformerVizSettings::SetXRayDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 88 · function

```
void UMLDeformerVizSettings::SetXRayDeltas(bool bEnable)
```

Выполняет присваивание bXRayDeltas из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в bXRayDeltas значение bEnable
```

<a id="sym-78897"></a>

## UMLDeformerVizSettings::SetHeatMapMax

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 89 · function

```
void UMLDeformerVizSettings::SetHeatMapMax(float Value)
```

Выполняет присваивание HeatMapMax из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в HeatMapMax значение Value
```

<a id="sym-78898"></a>

## UMLDeformerVizSettings::SetGroundTruthLerp

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 90 · function

```
void UMLDeformerVizSettings::SetGroundTruthLerp(float Alpha)
```

Выполняет присваивание GroundTruthLerp из Alpha. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в GroundTruthLerp значение Alpha
```

<a id="sym-78899"></a>

## UMLDeformerVizSettings::SetShowHeatMap

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 91 · function

```
void UMLDeformerVizSettings::SetShowHeatMap(bool bShow)
```

Выполняет присваивание bShowHeatMap из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в bShowHeatMap значение bShow
```

<a id="sym-78900"></a>

## UMLDeformerVizSettings::SetHeatMapMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 92 · function

```
void UMLDeformerVizSettings::SetHeatMapMode(EMLDeformerHeatMapMode Mode)
```

Выполняет присваивание HeatMapMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в HeatMapMode значение Mode
```

<a id="sym-78901"></a>

## UMLDeformerVizSettings::SetDebugBoundsColor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 93 · function

```
void UMLDeformerVizSettings::SetDebugBoundsColor(const FColor & Color)
```

Выполняет присваивание DebugBoundsColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в DebugBoundsColor значение Color
```

<a id="sym-78902"></a>

## UMLDeformerVizSettings::SetCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 94 · function

```
void UMLDeformerVizSettings::SetCompareActors(const TArray<FMLDeformerCompareActor> & Actors)
```

Выполняет присваивание CompareActors из Actors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в CompareActors значение Actors
```

<a id="sym-78903"></a>

## UMLDeformerVizSettings::GetMeshSpacingOffsetVector

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 96 · function

```
FVector UMLDeformerVizSettings::GetMeshSpacingOffsetVector() const
```

Возвращает результат FVector с аргументами MeshSpacing, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FVector(MeshSpacing, 0.0f, 0.0f)
```

<a id="sym-78904"></a>

## UMLDeformerVizSettings::GetMeshSpacing

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 97 · function

```
float UMLDeformerVizSettings::GetMeshSpacing() const
```

AST · строки 97–97

```
97 Возвращает MeshSpacing
```

<a id="sym-78905"></a>

## UMLDeformerVizSettings::GetLabelHeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 98 · function

```
float UMLDeformerVizSettings::GetLabelHeight() const
```

AST · строки 98–98

```
98 Возвращает LabelHeight
```

<a id="sym-78906"></a>

## UMLDeformerVizSettings::GetDrawLabels

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 99 · function

```
bool UMLDeformerVizSettings::GetDrawLabels() const
```

AST · строки 99–99

```
99 Возвращает bDrawLabels
```

<a id="sym-78907"></a>

## UMLDeformerVizSettings::GetLabelScale

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 100 · function

```
float UMLDeformerVizSettings::GetLabelScale() const
```

AST · строки 100–100

```
100 Возвращает LabelScale
```

<a id="sym-78908"></a>

## UMLDeformerVizSettings::GetVisualizationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 101 · function

```
EMLDeformerVizMode UMLDeformerVizSettings::GetVisualizationMode() const
```

AST · строки 101–101

```
101 Возвращает VisualizationMode
```

<a id="sym-78909"></a>

## UMLDeformerVizSettings::GetTrainingFrameNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 102 · function

```
int32 UMLDeformerVizSettings::GetTrainingFrameNumber() const
```

AST · строки 102–102

```
102 Возвращает TrainingFrameNumber
```

<a id="sym-78910"></a>

## UMLDeformerVizSettings::GetTestingFrameNumber

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 103 · function

```
int32 UMLDeformerVizSettings::GetTestingFrameNumber() const
```

AST · строки 103–103

```
103 Возвращает TestingFrameNumber
```

<a id="sym-78911"></a>

## UMLDeformerVizSettings::GetAnimPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 104 · function

```
float UMLDeformerVizSettings::GetAnimPlaySpeed() const
```

AST · строки 104–104

```
104 Возвращает AnimPlaySpeed
```

<a id="sym-78912"></a>

## UMLDeformerVizSettings::GetTestAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 105 · function

```
const UAnimSequence * UMLDeformerVizSettings::GetTestAnimSequence() const
```

Возвращает результат TestAnimSequence.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает TestAnimSequence.LoadSynchronous()
```

<a id="sym-78913"></a>

## UMLDeformerVizSettings::GetTestAnimSequence

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 106 · function

```
UAnimSequence * UMLDeformerVizSettings::GetTestAnimSequence()
```

Возвращает результат TestAnimSequence.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает TestAnimSequence.LoadSynchronous()
```

<a id="sym-78914"></a>

## UMLDeformerVizSettings::GetDrawLinearSkinnedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 107 · function

```
bool UMLDeformerVizSettings::GetDrawLinearSkinnedActor() const
```

AST · строки 107–107

```
107 Возвращает bDrawLinearSkinnedActor
```

<a id="sym-78915"></a>

## UMLDeformerVizSettings::GetDrawMLDeformedActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 108 · function

```
bool UMLDeformerVizSettings::GetDrawMLDeformedActor() const
```

AST · строки 108–108

```
108 Возвращает bDrawMLDeformedActor
```

<a id="sym-78916"></a>

## UMLDeformerVizSettings::GetDrawGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 109 · function

```
bool UMLDeformerVizSettings::GetDrawGroundTruthActor() const
```

AST · строки 109–109

```
109 Возвращает bDrawGroundTruthActor
```

<a id="sym-78917"></a>

## UMLDeformerVizSettings::GetDrawMLCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 110 · function

```
bool UMLDeformerVizSettings::GetDrawMLCompareActors() const
```

AST · строки 110–110

```
110 Возвращает bDrawMLCompareActors
```

<a id="sym-78918"></a>

## UMLDeformerVizSettings::GetDrawDebugActorBounds

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 111 · function

```
bool UMLDeformerVizSettings::GetDrawDebugActorBounds() const
```

AST · строки 111–111

```
111 Возвращает bDrawDebugActorBounds
```

<a id="sym-78919"></a>

## UMLDeformerVizSettings::GetShowHeatMap

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 112 · function

```
bool UMLDeformerVizSettings::GetShowHeatMap() const
```

AST · строки 112–112

```
112 Возвращает bShowHeatMap
```

<a id="sym-78920"></a>

## UMLDeformerVizSettings::GetHeatMapMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 113 · function

```
EMLDeformerHeatMapMode UMLDeformerVizSettings::GetHeatMapMode() const
```

AST · строки 113–113

```
113 Возвращает HeatMapMode
```

<a id="sym-78921"></a>

## UMLDeformerVizSettings::GetHeatMapMax

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 114 · function

```
float UMLDeformerVizSettings::GetHeatMapMax() const
```

AST · строки 114–114

```
114 Возвращает HeatMapMax
```

<a id="sym-78922"></a>

## UMLDeformerVizSettings::GetGroundTruthLerp

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 115 · function

```
float UMLDeformerVizSettings::GetGroundTruthLerp() const
```

AST · строки 115–115

```
115 Возвращает HeatMapMode == EMLDeformerHeatMapMode::GroundTruth ? GroundTruthLerp : 0.0f
```

<a id="sym-78923"></a>

## UMLDeformerVizSettings::GetDeformerGraph

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 116 · function

```
UMeshDeformer * UMLDeformerVizSettings::GetDeformerGraph() const
```

Возвращает результат DeformerGraph.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает DeformerGraph.LoadSynchronous()
```

<a id="sym-78924"></a>

## UMLDeformerVizSettings::GetWeight

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 117 · function

```
float UMLDeformerVizSettings::GetWeight() const
```

AST · строки 117–117

```
117 Возвращает Weight
```

<a id="sym-78925"></a>

## UMLDeformerVizSettings::GetXRayDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 118 · function

```
bool UMLDeformerVizSettings::GetXRayDeltas() const
```

AST · строки 118–118

```
118 Возвращает bXRayDeltas
```

<a id="sym-78926"></a>

## UMLDeformerVizSettings::GetDrawVertexDeltas

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 119 · function

```
bool UMLDeformerVizSettings::GetDrawVertexDeltas() const
```

AST · строки 119–119

```
119 Возвращает bDrawDeltas
```

<a id="sym-78927"></a>

## UMLDeformerVizSettings::GetCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 120 · function

```
const TArray<FMLDeformerCompareActor> & UMLDeformerVizSettings::GetCompareActors() const
```

Границы Ctags · строки 120–120

```
120 Возвращает CompareActors
```

<a id="sym-78928"></a>

## UMLDeformerVizSettings::GetCompareActors

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 121 · function

```
TArray<FMLDeformerCompareActor> & UMLDeformerVizSettings::GetCompareActors()
```

Границы Ctags · строки 121–121

```
121 Возвращает CompareActors
```

<a id="sym-78929"></a>

## UMLDeformerVizSettings::GetDebugBoundsColor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 122 · function

```
FColor UMLDeformerVizSettings::GetDebugBoundsColor() const
```

AST · строки 122–122

```
122 Возвращает DebugBoundsColor
```

<a id="sym-78930"></a>

## UMLDeformerVizSettings::GetVisualizationModePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 125 · function

```
FName UMLDeformerVizSettings::GetVisualizationModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, VisualizationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, VisualizationMode)
```

<a id="sym-78931"></a>

## UMLDeformerVizSettings::GetMeshSpacingPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 126 · function

```
FName UMLDeformerVizSettings::GetMeshSpacingPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, MeshSpacing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, MeshSpacing)
```

<a id="sym-78932"></a>

## UMLDeformerVizSettings::GetDrawLabelsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 127 · function

```
FName UMLDeformerVizSettings::GetDrawLabelsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawLabels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawLabels)
```

<a id="sym-78933"></a>

## UMLDeformerVizSettings::GetLabelHeightPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 128 · function

```
FName UMLDeformerVizSettings::GetLabelHeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, LabelHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, LabelHeight)
```

<a id="sym-78934"></a>

## UMLDeformerVizSettings::GetLabelScalePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 129 · function

```
FName UMLDeformerVizSettings::GetLabelScalePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, LabelScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, LabelScale)
```

<a id="sym-78935"></a>

## UMLDeformerVizSettings::GetTrainingFrameNumberPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 130 · function

```
FName UMLDeformerVizSettings::GetTrainingFrameNumberPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, TrainingFrameNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, TrainingFrameNumber)
```

<a id="sym-78936"></a>

## UMLDeformerVizSettings::GetTestingFrameNumberPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 131 · function

```
FName UMLDeformerVizSettings::GetTestingFrameNumberPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, TestingFrameNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, TestingFrameNumber)
```

<a id="sym-78937"></a>

## UMLDeformerVizSettings::GetAnimPlaySpeedPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 132 · function

```
FName UMLDeformerVizSettings::GetAnimPlaySpeedPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, AnimPlaySpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, AnimPlaySpeed)
```

<a id="sym-78938"></a>

## UMLDeformerVizSettings::GetTestAnimSequencePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 133 · function

```
FName UMLDeformerVizSettings::GetTestAnimSequencePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, TestAnimSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, TestAnimSequence)
```

<a id="sym-78939"></a>

## UMLDeformerVizSettings::GetDrawLinearSkinnedActorPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 134 · function

```
FName UMLDeformerVizSettings::GetDrawLinearSkinnedActorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawLinearSkinnedActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawLinearSkinnedActor)
```

<a id="sym-78940"></a>

## UMLDeformerVizSettings::GetDrawMLDeformedActorPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 135 · function

```
FName UMLDeformerVizSettings::GetDrawMLDeformedActorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawMLDeformedActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawMLDeformedActor)
```

<a id="sym-78941"></a>

## UMLDeformerVizSettings::GetDrawGroundTruthActorPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 136 · function

```
FName UMLDeformerVizSettings::GetDrawGroundTruthActorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawGroundTruthActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawGroundTruthActor)
```

<a id="sym-78942"></a>

## UMLDeformerVizSettings::GetDrawMLCompareActorsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 137 · function

```
FName UMLDeformerVizSettings::GetDrawMLCompareActorsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawMLCompareActors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawMLCompareActors)
```

<a id="sym-78943"></a>

## UMLDeformerVizSettings::GetDrawDebugActorBoundsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 138 · function

```
FName UMLDeformerVizSettings::GetDrawDebugActorBoundsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawDebugActorBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawDebugActorBounds)
```

<a id="sym-78944"></a>

## UMLDeformerVizSettings::GetShowHeatMapPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 139 · function

```
FName UMLDeformerVizSettings::GetShowHeatMapPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bShowHeatMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bShowHeatMap)
```

<a id="sym-78945"></a>

## UMLDeformerVizSettings::GetHeatMapModePropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 140 · function

```
FName UMLDeformerVizSettings::GetHeatMapModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, HeatMapMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, HeatMapMode)
```

<a id="sym-78946"></a>

## UMLDeformerVizSettings::GetHeatMapMaxPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 141 · function

```
FName UMLDeformerVizSettings::GetHeatMapMaxPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, HeatMapMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, HeatMapMax)
```

<a id="sym-78947"></a>

## UMLDeformerVizSettings::GetGroundTruthLerpPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 142 · function

```
FName UMLDeformerVizSettings::GetGroundTruthLerpPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, GroundTruthLerp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, GroundTruthLerp)
```

<a id="sym-78948"></a>

## UMLDeformerVizSettings::GetDeformerGraphPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 143 · function

```
FName UMLDeformerVizSettings::GetDeformerGraphPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, DeformerGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, DeformerGraph)
```

<a id="sym-78949"></a>

## UMLDeformerVizSettings::GetWeightPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 144 · function

```
FName UMLDeformerVizSettings::GetWeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, Weight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, Weight)
```

<a id="sym-78950"></a>

## UMLDeformerVizSettings::GetXRayDeltasPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 145 · function

```
FName UMLDeformerVizSettings::GetXRayDeltasPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bXRayDeltas. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bXRayDeltas)
```

<a id="sym-78951"></a>

## UMLDeformerVizSettings::GetDrawVertexDeltasPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 146 · function

```
FName UMLDeformerVizSettings::GetDrawVertexDeltasPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, bDrawDeltas. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, bDrawDeltas)
```

<a id="sym-78952"></a>

## UMLDeformerVizSettings::GetCompareActorsPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 147 · function

```
FName UMLDeformerVizSettings::GetCompareActorsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, CompareActors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, CompareActors)
```

<a id="sym-78953"></a>

## UMLDeformerVizSettings::GetDebugBoundsColorPropertyName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/Public/MLDeformerVizSettings.h, строка 148 · function

```
FName UMLDeformerVizSettings::GetDebugBoundsColorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMLDeformerVizSettings, DebugBoundsColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает GET_MEMBER_NAME_CHECKED(UMLDeformerVizSettings, DebugBoundsColor)
```

<a id="sym-78954"></a>

## UE::MLDeformer::FMLDeformerApplicationMode::FMLDeformerApplicationMode

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerApplicationMode.cpp, строка 17 · function

```
UE::MLDeformer::FMLDeformerApplicationMode::FMLDeformerApplicationMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 17–114

```
20 Инициализирует — : FApplicationMode(MLDeformerEditorModes::Editor)
22 Записывает в EditorToolkit значение StaticCastSharedRef<FMLDeformerEditorToolkit>(InHostingApp)
23 Объявляет — TSharedRef<FMLDeformerEditorToolkit> MLDeformerEditor = StaticCastSharedRef<FMLDeformerEditorToolkit>(InHostingApp);
25 Объявляет — FPersonaViewportArgs ViewportArgs(InPreviewScene);
26 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
27 Записывает в ViewportArgs.bShowStats значение false
28 Записывает в ViewportArgs.bShowTimeline значение false
29 Записывает в ViewportArgs.bShowLODMenu значение true
30 Записывает в ViewportArgs.bShowPlaySpeedMenu значение false
31 Записывает в ViewportArgs.bShowPhysicsMenu значение false
32 Записывает в ViewportArgs.ContextName значение TEXT("MLDeformerEditor.Viewport")
33 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(MLDeformerEditor, &FMLDeformerEditorToolkit::HandleViewportCreated)
36 Объявляет — FPersonaAdvancedPreviewSceneTabSettings AdvancedPreviewSceneTabSettings;
37 Записывает в AdvancedPreviewSceneTabSettings.bHideAdditionalMeshesCategory значение true
38 Записывает в AdvancedPreviewSceneTabSettings.bHideAnimationCategory значение true
39 Записывает в AdvancedPreviewSceneTabSettings.bHideMeshCategory значение true
40 Записывает в AdvancedPreviewSceneTabSettings.bHidePhysicsCategory значение true
41 Записывает в AdvancedPreviewSceneTabSettings.bHideAnimationBlueprintCategory значение true
44 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
45 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaViewportTabFactory(InHostingApp, ViewportArgs))
46 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, InPreviewScene, AdvancedPreviewSceneTabSettings))
47 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaToolboxTabFactory(MLDeformerEditor))
48 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InHostingApp, FOnDetailsCreated::CreateSP(&MLDeformerEditor.Get(), &FMLDeformerEditorToolkit::HandleDetailsCreated)))
51 Вызывает TabFactories.RegisterFactory(MakeShared<FMLDeformerVizSettingsTabSummoner>(MLDeformerEditor))
52 Вызывает TabFactories.RegisterFactory(MakeShared<FMLDeformerTimelineTabSummoner>(MLDeformerEditor))
53 Перебор — for (const TUniquePtr<FToolsMenuExtender>& Extender : FMLDeformerEditorToolkit::GetToolsMenuExtenders())
55   Если (TSharedPtr<FWorkflowTabFactory> Factory = Extender->GetTabSummoner(MLDeformerEditor); Factory.IsValid())
57     Вызывает TabFactories.RegisterFactory(Factory.ToSharedRef())
62 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_MLDeformerEditor_Layout_v5.5.001") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.32f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FMLDeformerVizSettingsTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FPersonaTabs::ToolboxID, ETabState::OpenedTab) ->SetForegroundTab(FMLDeformerVizSettingsTabSummoner::TabID) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(1.0f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.03f) ->SetHideTabWell(true) ->AddTab(FMLDeformerTimelineTabSummoner::TabID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FPersonaTabs::DetailsID, ETabState::OpenedTab) ->SetForegroundTab(FPersonaTabs::DetailsID) ) ) )
110 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
111 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
112 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
113 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-78955"></a>

## UE::MLDeformer::FMLDeformerApplicationMode::RegisterTabFactories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerApplicationMode.cpp, строка 116 · function

```
void UE::MLDeformer::FMLDeformerApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 116–121

```
118 Объявляет — TSharedPtr<FMLDeformerEditorToolkit> Editor = EditorToolkit.Pin();
119 Вызывает Editor->RegisterTabSpawners(InTabManager.ToSharedRef())
120 Вызывает Editor->PushTabFactories(TabFactories)
```

<a id="sym-78956"></a>

## UAssetDefinition_MLDeformer::GetAssetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 15 · function

```
FText UAssetDefinition_MLDeformer::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_MLDeformer", "ML Deformer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("AssetTypeActions_MLDeformer", "ML Deformer")
```

<a id="sym-78957"></a>

## UAssetDefinition_MLDeformer::GetAssetColor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_MLDeformer::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(255, 255, 0)
```

<a id="sym-78958"></a>

## UAssetDefinition_MLDeformer::GetAssetClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MLDeformer::GetAssetClass() const
```

Возвращает результат UMLDeformerAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UMLDeformerAsset::StaticClass()
```

<a id="sym-78959"></a>

## UAssetDefinition_MLDeformer::GetAssetCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 30 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MLDeformer::GetAssetCategories() const
```

AST · строки 30–37

```
32 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("AssetDefinition_MLDeformerSubMenu", "Deformers")) };
36 Возвращает Categories
```

<a id="sym-78960"></a>

## UAssetDefinition_MLDeformer::OpenAssets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 39 · function

```
EAssetCommandResult UAssetDefinition_MLDeformer::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 39–60

```
41 Объявляет — using namespace UE::MLDeformer;
42 Вызывает FPythonScriptInitHelper::InitPythonAndPipInstall(FSimpleDelegate::CreateLambda([ OpenArgs = FAssetOpenArgs(OpenArgs), // Taking a copy of OpenArgs.Assets as it's a TArrayView and this callback outlives the view
		OpenAssetsData = TArray<FAssetData>(OpenArgs.Assets)]()
	{
		FAssetArgs WrappedArgs(OpenAssetsData);
		for (UMLDeformerAsset* Asset : WrappedArgs.LoadObjects<UMLDeformerAsset>())
		{
			TSharedRef<FMLDeformerEditorToolkit> NewEditor(new FMLDeformerEditorToolkit());
			NewEditor->InitAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset);
		}
	}),
	FSimpleDelegate::CreateLambda([]()
	{
		// TODO: Could alternatively open editor here and just log that python isn't available UE_LOGF(LogMLDeformer, Warning, "MLDeformer toolkit may not function properly without Python enabled"); }))
59 Возвращает EAssetCommandResult::Handled
```

<a id="sym-78961"></a>

## UAssetDefinition_MLDeformer::OpenAssets::__anona80bade00102

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 46 · function

```
UAssetDefinition_MLDeformer::OpenAssets::__anona80bade00102()
```

Лямбда AST · строки 46–53

```
42 Захват лямбды — [ OpenArgs = FAssetOpenArgs(OpenArgs), // Taking a copy of OpenArgs.Assets as it's a TArrayView and this callback outlives the view OpenAssetsData = TArray<FAssetData>(OpenArgs.Assets)]
47 Объявляет — FAssetArgs WrappedArgs(OpenAssetsData);
48 Перебор — for (UMLDeformerAsset* Asset : WrappedArgs.LoadObjects<UMLDeformerAsset>())
50   Объявляет — TSharedRef<FMLDeformerEditorToolkit> NewEditor(new FMLDeformerEditorToolkit());
51   Вызывает NewEditor->InitAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset)
```

<a id="sym-78962"></a>

## UAssetDefinition_MLDeformer::OpenAssets::__anona80bade00202

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.cpp, строка 55 · function

```
UAssetDefinition_MLDeformer::OpenAssets::__anona80bade00202()
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — []
57 Вызывает UE_LOGF(LogMLDeformer, Warning, "MLDeformer toolkit may not function properly without Python enabled")
```

<a id="sym-78963"></a>

## UAssetDefinition_MLDeformer::GetAssetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.h, строка 16 · prototype

```
FText UAssetDefinition_MLDeformer::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78956)

Комментарий исходника

```
UAssetDefinition overrides
```

<a id="sym-78964"></a>

## UAssetDefinition_MLDeformer::GetAssetColor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_MLDeformer::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78957)

<a id="sym-78965"></a>

## UAssetDefinition_MLDeformer::GetAssetClass

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MLDeformer::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78958)

<a id="sym-78966"></a>

## UAssetDefinition_MLDeformer::GetAssetCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MLDeformer::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0079.md#sym-78959)

<a id="sym-78967"></a>

## UAssetDefinition_MLDeformer::OpenAssets

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetDefinitions.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_MLDeformer::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0079.md#sym-78960)

<a id="sym-78968"></a>

## UMLDeformerFactory::UMLDeformerFactory

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 15 · function

```
UMLDeformerFactory::UMLDeformerFactory()
```

AST · строки 15–20

```
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в SupportedClass значение UMLDeformerAsset::StaticClass()
```

<a id="sym-78969"></a>

## UMLDeformerFactory::FactoryCreateNew

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 22 · function

```
UObject * UMLDeformerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–50

```
24 Объявляет — using namespace UE::MLDeformer;
26 Объявляет — UMLDeformerAsset* DeformerAsset = NewObject<UMLDeformerAsset>(InParent, Name, Flags | RF_Transactional);
27 Если (DeformerAsset)
29   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::GetModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
30   Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
33   Объявляет — TArray<UClass*> ModelTypes;
34   Вызывает ModelRegistry.GetRegisteredModels().GenerateKeyArray(ModelTypes)
35   Если (ModelTypes.IsEmpty())
37     Возвращает DeformerAsset
41   Объявляет — const int32 HighestPriorityIndex = ModelRegistry.GetHighestPriorityModelIndex();
42   Объявляет — TObjectPtr<UMLDeformerModel> Model = NewObject<UMLDeformerModel>(DeformerAsset, ModelTypes[HighestPriorityIndex], NAME_None, RF_Transactional);
43   Вызывает check(Model)
45   Вызывает Model->Init(DeformerAsset)
46   Вызывает DeformerAsset->SetModel(Model)
49 Возвращает DeformerAsset
```

<a id="sym-78970"></a>

## UMLDeformerFactory::ShouldShowInNewMenu

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 52 · function

```
bool UMLDeformerFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-78971"></a>

## UMLDeformerFactory::ConfigureProperties

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 57 · function

```
bool UMLDeformerFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-78972"></a>

## UMLDeformerFactory::GetDisplayName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 62 · function

```
FText UMLDeformerFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MLDeformerAsset_DisplayName", "ML Deformer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает LOCTEXT("MLDeformerAsset_DisplayName", "ML Deformer")
```

<a id="sym-78973"></a>

## UMLDeformerFactory::GetMenuCategories

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 67 · function

```
uint32 UMLDeformerFactory::GetMenuCategories() const
```

AST · строки 67–70

```
69 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-78974"></a>

## UMLDeformerFactory::GetToolTip

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 72 · function

```
FText UMLDeformerFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MLDeformerAsset_Tooltip", "Machine learning based mesh deformer asset.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("MLDeformerAsset_Tooltip", "Machine learning based mesh deformer asset.")
```

<a id="sym-78975"></a>

## UMLDeformerFactory::GetDefaultNewAssetName

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 77 · function

```
FString UMLDeformerFactory::GetDefaultNewAssetName() const
```

AST · строки 77–80

```
79 Возвращает FString(TEXT("MLD_NewDeformer"))
```

<a id="sym-78976"></a>

## UMLDeformerFactory::GetMenuCategorySubMenus

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerAssetFactory.cpp, строка 82 · function

```
const TArray<FText> & UMLDeformerFactory::GetMenuCategorySubMenus() const
```

Границы Ctags · строки 82–86

```
84 Объявляет — static TArray<FText> SubMenus { LOCTEXT("SubMenuDeformers", "Deformers") };
85 Возвращает SubMenus
```

<a id="sym-78977"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::MakeInstance

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MLDeformer::FMLDeformerCurveReferenceCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShareable(new FMLDeformerCurveReferenceCustomization())
```

<a id="sym-78978"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::CustomizeHeader

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 15 · function

```
void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 15–36

```
17 Вызывает SetPropertyHandle(StructPropertyHandle)
18 Вызывает SetSkeleton(StructPropertyHandle)
20 Если (CurveNameProperty->IsValidHandle())
22   Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) [ SNew(SCurveSelectionWidget) .OnCurveSelectionChanged(this, &FMLDeformerCurveReferenceCustomization::OnCurveSelectionChanged) .OnGetSelectedCurve(this, &FMLDeformerCurveReferenceCustomization::OnGetSelectedCurve) .OnGetSkeletalMesh(this, &FMLDeformerCurveReferenceCustomization::OnGetSkeletalMesh) ]
```

<a id="sym-78979"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetSkeleton

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 38 · function

```
void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetSkeleton(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 38–49

```
40 Объявляет — TArray<UObject*> Objects;
41 Вызывает StructPropertyHandle->GetOuterObjects(Objects)
42 Вызывает check(Objects.Num() == 1)
44 Объявляет — UMLDeformerModel* DeformerModel = Cast<UMLDeformerModel>(Objects[0]);
45 Вызывает check(DeformerModel)
47 Объявляет — bool bInvalidSkeletonIsError = false;
48 Записывает в SkeletalMesh значение DeformerModel->GetSkeletalMesh()
```

<a id="sym-78980"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::FindStructMemberProperty

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 51 · function

```
TSharedPtr<IPropertyHandle> UE::MLDeformer::FMLDeformerCurveReferenceCustomization::FindStructMemberProperty(TSharedRef<IPropertyHandle> PropertyHandle,const FName & PropertyName)
```

AST · строки 51–65

```
53 Объявляет — uint32 NumChildren = 0;
54 Вызывает PropertyHandle->GetNumChildren(NumChildren)
55 Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
57   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIdx);
58   Если (ChildHandle->GetProperty()->GetFName() == PropertyName)
60     Возвращает ChildHandle
64 Возвращает TSharedPtr<IPropertyHandle>()
```

<a id="sym-78981"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetPropertyHandle

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 67 · function

```
void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::SetPropertyHandle(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 67–71

```
69 Записывает в CurveNameProperty значение FindStructMemberProperty(StructPropertyHandle, GET_MEMBER_NAME_CHECKED(FMLDeformerCurveReference, CurveName))
70 Вызывает check(CurveNameProperty->IsValidHandle())
```

<a id="sym-78982"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnCurveSelectionChanged

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 73 · function

```
void UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnCurveSelectionChanged(const FString & Name)
```

Передаёт управление CurveNameProperty->SetValue с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает CurveNameProperty->SetValue(Name)
```

<a id="sym-78983"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSelectedCurve

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 78 · function

```
FString UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSelectedCurve() const
```

AST · строки 78–83

```
80 Объявляет — FString CurveName;
81 Вызывает CurveNameProperty->GetValue(CurveName)
82 Возвращает CurveName
```

<a id="sym-78984"></a>

## UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSkeletalMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerCurveReferenceCustomization.cpp, строка 85 · function

```
USkeletalMesh * UE::MLDeformer::FMLDeformerCurveReferenceCustomization::OnGetSkeletalMesh() const
```

AST · строки 85–88

```
87 Возвращает SkeletalMesh
```

<a id="sym-78985"></a>

## UE::MLDeformer::FMLDeformerEditorActor::FMLDeformerEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 11 · function

```
UE::MLDeformer::FMLDeformerEditorActor::FMLDeformerEditorActor(const FConstructSettings & Settings)
```

AST · строки 11–21

```
13 Вызывает checkf(Settings.TypeID != -1, TEXT("Expected a valid actor type ID, please set this to a valid ID."))
14 Вызывает check(Settings.Actor != nullptr)
16 Записывает в TypeID значение Settings.TypeID
17 Записывает в Actor значение Settings.Actor
18 Записывает в LabelComponent значение CreateLabelComponent(Settings.Actor, Settings.LabelColor, Settings.LabelText)
19 Записывает в bIsTrainingActor значение Settings.bIsTrainingActor
20 Записывает в ActorTypeInstanceIndex значение Settings.ActorTypeInstanceIndex
```

<a id="sym-78986"></a>

## UE::MLDeformer::FMLDeformerEditorActor::~FMLDeformerEditorActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 23 · function

```
UE::MLDeformer::FMLDeformerEditorActor::~FMLDeformerEditorActor()
```

AST · строки 23–29

```
25 Если (LabelComponent)
27   Вызывает LabelComponent->UnregisterComponent()
```

<a id="sym-78987"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetVisibility

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 31 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetVisibility(bool bIsVisible)
```

AST · строки 31–37

```
33 Если (SkeletalMeshComponent && bIsVisible != SkeletalMeshComponent->IsVisible())
35   Вызывает SkeletalMeshComponent->SetVisibility(bIsVisible, true)
```

<a id="sym-78988"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsVisible

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 39 · function

```
bool UE::MLDeformer::FMLDeformerEditorActor::IsVisible() const
```

AST · строки 39–47

```
41 Если (SkeletalMeshComponent)
43   Возвращает SkeletalMeshComponent->IsVisible()
46 Возвращает true
```

<a id="sym-78989"></a>

## UE::MLDeformer::FMLDeformerEditorActor::HasVisualMesh

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 49 · function

```
bool UE::MLDeformer::FMLDeformerEditorActor::HasVisualMesh() const
```

AST · строки 49–57

```
51 Если (SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset())
53   Возвращает true
56 Возвращает false
```

<a id="sym-78990"></a>

## UE::MLDeformer::FMLDeformerEditorActor::CreateLabelComponent

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 59 · function

```
UTextRenderComponent * UE::MLDeformer::FMLDeformerEditorActor::CreateLabelComponent(AActor * InActor,FLinearColor Color,const FText & Text) const
```

AST · строки 59–73

```
61 Объявляет — const float DefaultLabelScale = FMLDeformerEditorStyle::Get().GetFloat("MLDeformer.DefaultLabelScale");
62 Объявляет — UTextRenderComponent* TargetLabelComponent = NewObject<UTextRenderComponent>(InActor);
63 Вызывает TargetLabelComponent->SetMobility(EComponentMobility::Movable)
64 Вызывает TargetLabelComponent->SetHorizontalAlignment(EHTA_Center)
65 Вызывает TargetLabelComponent->SetVerticalAlignment(EVRTA_TextCenter)
66 Вызывает TargetLabelComponent->SetText(Text)
67 Вызывает TargetLabelComponent->SetRelativeScale3D(FVector(DefaultLabelScale))
68 Вызывает TargetLabelComponent->SetGenerateOverlapEvents(false)
69 Вызывает TargetLabelComponent->SetCanEverAffectNavigation(false)
70 Вызывает TargetLabelComponent->SetTextRenderColor(Color.ToFColor(true))
71 Вызывает TargetLabelComponent->RegisterComponent()
72 Возвращает TargetLabelComponent
```

<a id="sym-78991"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 75 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetPlayPosition(float TimeInSeconds,bool bAutoPause)
```

AST · строки 75–85

```
77 Если (SkeletalMeshComponent)
79   Вызывает SkeletalMeshComponent->SetPosition(TimeInSeconds)
80   Если (bAutoPause)
82     Записывает в SkeletalMeshComponent->bPauseAnims значение true
```

<a id="sym-78992"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetPlayPosition

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 87 · function

```
float UE::MLDeformer::FMLDeformerEditorActor::GetPlayPosition() const
```

AST · строки 87–95

```
89 Если (SkeletalMeshComponent)
91   Возвращает SkeletalMeshComponent->GetPosition()
94 Возвращает 0.0f
```

<a id="sym-78993"></a>

## UE::MLDeformer::FMLDeformerEditorActor::SetPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 97 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::SetPlaySpeed(float PlaySpeed)
```

AST · строки 97–103

```
99 Если (SkeletalMeshComponent)
101   Вызывает SkeletalMeshComponent->SetPlayRate(PlaySpeed)
```

<a id="sym-78994"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetPlaySpeed

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 105 · function

```
float UE::MLDeformer::FMLDeformerEditorActor::GetPlaySpeed()
```

AST · строки 105–112

```
107 Если (SkeletalMeshComponent)
109   Возвращает SkeletalMeshComponent->GetPlayRate()
111 Возвращает 0.0f
```

<a id="sym-78995"></a>

## UE::MLDeformer::FMLDeformerEditorActor::Pause

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 114 · function

```
void UE::MLDeformer::FMLDeformerEditorActor::Pause(bool bPaused)
```

AST · строки 114–121

```
116 Если (SkeletalMeshComponent)
118   Записывает в SkeletalMeshComponent->bPauseAnims значение bPaused
119   Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
```

<a id="sym-78996"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsPlaying

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 123 · function

```
bool UE::MLDeformer::FMLDeformerEditorActor::IsPlaying() const
```

AST · строки 123–131

```
125 Если (SkeletalMeshComponent)
127   Возвращает !SkeletalMeshComponent->bPauseAnims
130 Возвращает false
```

<a id="sym-78997"></a>

## UE::MLDeformer::FMLDeformerEditorActor::GetBoundingBox

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 133 · function

```
FBox UE::MLDeformer::FMLDeformerEditorActor::GetBoundingBox() const
```

AST · строки 133–143

```
135 Если (SkeletalMeshComponent)
137   Возвращает SkeletalMeshComponent->Bounds.GetBox()
140 Объявляет — FBox Box;
141 Вызывает Box.Init()
142 Возвращает Box
```

<a id="sym-78998"></a>

## UE::MLDeformer::FMLDeformerEditorActor::IsGroundTruthActor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorActor.cpp, строка 145 · function

```
bool UE::MLDeformer::FMLDeformerEditorActor::IsGroundTruthActor() const
```

AST · строки 145–148

```
147 Возвращает (TypeID == ActorID_Test_GroundTruth || TypeID == ActorID_Train_GroundTruth)
```

<a id="sym-78999"></a>

## UE::MLDeformer::FMLDeformerEditorMode::GetCameraTarget

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorMode.cpp, строка 16 · function

```
bool UE::MLDeformer::FMLDeformerEditorMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 16–49

```
18 Объявляет — FMLDeformerEditorModel* ActiveModel = DeformerEditorToolkit->GetActiveModel();
19 Если (ActiveModel == nullptr)
21   Возвращает false
25 Объявляет — FBox Box;
26 Вызывает Box.Init()
27 Объявляет — UMLDeformerVizSettings* VizSettings = ActiveModel->GetModel()->GetVizSettings();
28 Перебор — for (FMLDeformerEditorActor* EditorActor : ActiveModel->GetEditorActors())
30   Если (EditorActor)
32     Объявляет — bool bIncludeActor = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TrainingData) && EditorActor->IsTrainingActor() && EditorActor->IsVisible();
33     Обновляет bIncludeActor операцией |= с (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData) && EditorActor->IsTestActor() && EditorActor->IsVisible()
35     Если (bIncludeActor)
37       Обновляет Box операцией += с EditorActor->GetBoundingBox()
42 Если (Box.IsValid == 1)
44   Записывает в OutTarget значение FSphere(Box.GetCenter(), Box.GetExtent().X * 0.75f)
45   Возвращает true
48 Возвращает false
```

<a id="sym-79000"></a>

## UE::MLDeformer::FMLDeformerEditorMode::GetAnimPreviewScene

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/Private/MLDeformerEditorMode.cpp, строка 51 · function

```
IPersonaPreviewScene & UE::MLDeformer::FMLDeformerEditorMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 51–54

```
53 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

