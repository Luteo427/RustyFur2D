# Записи 573001–574000

[По модулям](README.md) · [Предыдущий том](symbols-0573.md) · [Следующий том](symbols-0575.md)

<a id="sym-573001"></a>

## PCGTestsCommon::CompareDataCollections

Plugins/PCG/Source/PCG/Private/Tests/PCGTestsCommon.cpp, строка 554 · function

```
bool PCGTestsCommon::CompareDataCollections(FAutomationTestBase * Test,const FPCGDataCollection & Expected,const FPCGDataCollection & Actual,FTaggedDataComparator InComparator)
```

AST · строки 554–589

```
556 Если (!Test->TestEqual(TEXT("Tagged data count"), Actual.TaggedData.Num(), Expected.TaggedData.Num()))
558   Возвращает false
561 Объявляет — bool bPassed = true;
563 Цикл — for (int32 i = 0; i < Expected.TaggedData.Num(); ++i)
565   Объявляет — const FPCGTaggedData& ExpectedEntry = Expected.TaggedData[i];
566   Объявляет — const FPCGTaggedData& ActualEntry = Actual.TaggedData[i];
568   Если (!Test->TestNotNull(*FString::Printf(TEXT("Data[%d] expected"), i), ExpectedEntry.Data.Get()))
570     Записывает в bPassed значение false
571     Переходит к следующей итерации — continue;
573   Если (!Test->TestNotNull(*FString::Printf(TEXT("Data[%d] actual"), i), ActualEntry.Data.Get()))
575     Записывает в bPassed значение false
576     Переходит к следующей итерации — continue;
579   Если (!Test->TestEqual(*FString::Printf(TEXT("Data[%d] type"), i), ActualEntry.Data->GetClass()->GetName(), ExpectedEntry.Data->GetClass()->GetName()))
581     Записывает в bPassed значение false
582     Переходит к следующей итерации — continue;
585   Обновляет bPassed операцией &= с InComparator(Test, i, ExpectedEntry, ActualEntry)
588 Возвращает bPassed
```

<a id="sym-573002"></a>

## PCGTestsCommon::ComparePointDataCollections

Plugins/PCG/Source/PCG/Private/Tests/PCGTestsCommon.cpp, строка 591 · function

```
bool PCGTestsCommon::ComparePointDataCollections(FAutomationTestBase * Test,const FPCGDataCollection & Expected,const FPCGDataCollection & Actual)
```

AST · строки 591–609

```
593 Возвращает CompareDataCollections(Test, Expected, Actual, [](FAutomationTestBase* Test, int32 Index, const FPCGTaggedData& ExpectedEntry, const FPCGTaggedData& ActualEntry) { const UPCGBasePointData* ExpectedPoints = Cast<UPCGBasePointData>(ExpectedEntry.Data); const UPCGBasePointData* ActualPoints = Cast<UPCGBasePointData>(ActualEntry.Data); if (!Test->TestNotNull(*FString::Printf(TEXT("Data[%d] expected is point data"), Index), ExpectedPoints)) { return false; } if (!Test->TestNotNull(*FString::Printf(TEXT("Data[%d] actual is point data"), Index), ActualPoints)) { return false; } return CompareBasePointData(Test, ExpectedPoints, ActualPoints); })
```

<a id="sym-573003"></a>

## PCGTestsCommon::ComparePointDataCollections::__anon4031cfdb0902

Plugins/PCG/Source/PCG/Private/Tests/PCGTestsCommon.cpp, строка 594 · function

```
PCGTestsCommon::ComparePointDataCollections::__anon4031cfdb0902(FAutomationTestBase* Test, int32 Index, const FPCGTaggedData& ExpectedEntry, const FPCGTaggedData& ActualEntry)
```

Лямбда AST · строки 594–608

```
593 Захват лямбды — []
595 Объявляет — const UPCGBasePointData* ExpectedPoints = Cast<UPCGBasePointData>(ExpectedEntry.Data);
596 Объявляет — const UPCGBasePointData* ActualPoints = Cast<UPCGBasePointData>(ActualEntry.Data);
598 Если (!Test->TestNotNull(*FString::Printf(TEXT("Data[%d] expected is point data"), Index), ExpectedPoints))
600   Возвращает false
602 Если (!Test->TestNotNull(*FString::Printf(TEXT("Data[%d] actual is point data"), Index), ActualPoints))
604   Возвращает false
607 Возвращает CompareBasePointData(Test, ExpectedPoints, ActualPoints)
```

<a id="sym-573004"></a>

## FPCGTestBaseClass::SmokeTestAnyValidInput

Plugins/PCG/Source/PCG/Private/Tests/PCGTestsCommon.cpp, строка 613 · function

```
bool FPCGTestBaseClass::SmokeTestAnyValidInput(UPCGSettings * InSettings,TFunction<bool (const FPCGDataCollection &,const FPCGDataCollection &)> ValidationFn)
```

AST · строки 613–700

```
615 Вызывает TestTrue("Valid settings", InSettings != nullptr)
617 Если (!InSettings)
619   Возвращает false
622 Объявляет — FPCGElementPtr Element = InSettings->GetElement();
624 Вызывает TestTrue("Valid element", Element != nullptr)
626 Если (!Element)
628   Возвращает false
631 Объявляет — TArray<FPCGPinProperties> InputProperties = InSettings->AllInputPinProperties();
633 Объявляет — TArray<TArray<FPCGDataCollection>> InputsPerProperties;
634 Объявляет — TArray<uint32> InputIndices;
636 Если (!InputProperties.IsEmpty())
638   Перебор — for (const FPCGPinProperties& InputProperty : InputProperties)
640     Вызывает InputsPerProperties.Add(PCGTestsCommon::GenerateAllowedData(InputProperty))
641     Вызывает InputIndices.Add(0)
644 Иначе
646   Объявляет — TArray<FPCGDataCollection>& EmptyCollection = InputsPerProperties.Emplace_GetRef();
647   Вызывает EmptyCollection.Emplace()
648   Вызывает InputIndices.Add(0)
651 Вызывает check(InputIndices.Num() == InputsPerProperties.Num())
653 Объявляет — bool bDone = false;
654 Цикл с условием — while (!bDone)
657   Объявляет — FPCGDataCollection InputData;
658   Записывает в InputData.TaggedData.Emplace_GetRef().Data значение InSettings
660   Цикл — for (int32 PinIndex = 0; PinIndex < InputIndices.Num(); ++PinIndex)
662     Вызывает InputData.TaggedData.Append(InputsPerProperties[PinIndex][InputIndices[PinIndex]].TaggedData)
665   Объявляет — TUniquePtr<FPCGContext> Context = PCGTestsCommon::InitializeTestContext(Element.Get(), InputData, nullptr, nullptr);
668   Цикл с условием — while (!Element->Execute(Context.Get()))
672   Если (ValidationFn)
674     Вызывает TestTrue("Validation", ValidationFn(Context->InputData, Context->OutputData))
678   Объявляет — int BumpIndex = 0;
679   Цикл с условием — while (BumpIndex < InputIndices.Num())
681     Если (InputIndices[BumpIndex] == InputsPerProperties[BumpIndex].Num() - 1)
683       Записывает в InputIndices[BumpIndex] значение 0
684       Операция — ++BumpIndex
686     Иначе
688       Операция — ++InputIndices[BumpIndex]
689       Выходит из ближайшего цикла или switch — break;
693   Если (BumpIndex == InputIndices.Num())
695     Записывает в bDone значение true
699 Возвращает true
```

<a id="sym-573005"></a>

## FPCGValueRangeTestBaseClass::TestRange

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 18 · function

```
bool FPCGValueRangeTestBaseClass::TestRange()
```

AST · строки 18–37

```
20 Объявляет — const int32 NumPoints = 100;
21 Объявляет — const int32 Seed = 42;
23 Объявляет — UPCGPointData* PointDataA = PCGTestsCommon::CreateRandomPointData<UPCGPointData>(NumPoints, Seed, /*bRandomDensity=*/true);
24 Объявляет — UPCGPointArrayData* PointDataB = PCGTestsCommon::CreateRandomPointData<UPCGPointArrayData>(NumPoints, Seed, /*bRandomDensity=*/true);
26 Объявляет — const typename TPCGPointNativeProperty<Property>::ConstValueRange RangeA = PointDataA->GetConstValueRange<Property>();
27 Объявляет — const typename TPCGPointNativeProperty<Property>::ConstValueRange RangeB = PointDataB->GetConstValueRange<Property>();
29 Вызывает UTEST_EQUAL("RangeA.Num() == RangeB.Num()", RangeA.Num(), RangeB.Num())
31 Цикл — for (int32 i = 0; i < RangeA.Num(); ++i)
33   Вызывает UTEST_EQUAL(PCG_FMT("RangeA[%d] == RangeB[%d]", i, i), RangeA[i], RangeB[i])
36 Возвращает true
```

<a id="sym-573006"></a>

## FPCGValueRangeTest_Base::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 50 · function

```
FPCGValueRangeTest_Base::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 50–113

```
52 Объявляет — TConstPCGValueRange<float> FloatRange;
55 Вызывает UTEST_EQUAL("FloatRange is empty", FloatRange.Num(), 0)
58 Вызывает UTEST_EQUAL("FloatRange Num() == ViewNum()", FloatRange.Num(), FloatRange.ViewNum())
61 Вызывает UTEST_FALSE("FloatRange is not single value", FloatRange.GetSingleValue().IsSet())
63 Объявляет — TArray<int> IntArray{ 1, 2, 3 };
64 Объявляет — TConstPCGValueRange<int> IntRange(MakeConstStridedView(IntArray));
67 Вызывает UTEST_EQUAL("IntRange num elements", IntRange.Num(), 3)
68 Вызывает UTEST_EQUAL("IntRange Num() == ViewNum()", IntRange.Num(), IntRange.ViewNum())
71 Вызывает UTEST_EQUAL("Test IntRange[0] value", IntRange[0], 1)
72 Вызывает UTEST_EQUAL("Test IntRange[1] value", IntRange[1], 2)
73 Вызывает UTEST_EQUAL("Test IntRange[2] value", IntRange[2], 3)
76 Вызывает UTEST_FALSE("IntRange is not single value", FloatRange.GetSingleValue().IsSet())
78 Объявляет — const UE::Math::TIntVector3<int> IntVectorA = { 1, 2, 3 };
79 Объявляет — const UE::Math::TIntVector3<int> IntVectorB = { 4, 5, 6 };
80 Объявляет — const UE::Math::TIntVector3<int> IntVectorC = { 7, 8, 9 };
81 Объявляет — const TArray<UE::Math::TIntVector3<int>> IntVectorArray{ IntVectorA, IntVectorB, IntVectorC };
82 Объявляет — const int NumElements = 20;
83 Объявляет — TConstPCGValueRange<UE::Math::TIntVector3<int>> IntVectorRange(MakeConstStridedView(IntVectorArray), NumElements);
86 Вызывает UTEST_EQUAL("IntVectorRange num elements", IntVectorRange.Num(), NumElements)
87 Вызывает UTEST_EQUAL("IntVectorRange num view elements", IntVectorRange.ViewNum(), IntVectorArray.Num())
90 Цикл — for (int32 i = 0; i < IntVectorRange.Num(); ++i)
92   Вызывает UTEST_EQUAL("Validate IntVectorRange Value against IntVectorArray", IntVectorRange[i], IntVectorArray[i % IntVectorArray.Num()])
96 Вызывает UTEST_EQUAL("Test IntVectorRange[0].X value", IntVectorRange[0].X, IntVectorA.X)
97 Вызывает UTEST_EQUAL("Test IntVectorRange[1].Y value", IntVectorRange[1].Y, IntVectorB.Y)
98 Вызывает UTEST_EQUAL("Test IntVectorRange[2].Z value", IntVectorRange[2].Z, IntVectorC.Z)
100 Объявляет — const TArray<UE::Math::TIntVector3<int>> IntVectorArraySingleValue{ IntVectorA };
101 Объявляет — TConstPCGValueRange<UE::Math::TIntVector3<int>> SingleIntVectorRange(MakeConstStridedView(IntVectorArraySingleValue), NumElements);
104 Вызывает UTEST_EQUAL("SingleIntVectorRange num elements", SingleIntVectorRange.Num(), NumElements)
105 Вызывает UTEST_GREATER("SingleIntVectorRange Num() > ViewNum()", SingleIntVectorRange.Num(), SingleIntVectorRange.ViewNum())
107 Вызывает UTEST_TRUE("SingleIntVectorRange is single value", SingleIntVectorRange.GetSingleValue().IsSet())
109 Вызывает UTEST_EQUAL("Test SingleIntVectorRange SingleValue()", SingleIntVectorRange.GetSingleValue().GetValue(), IntVectorA)
110 Вызывает UTEST_EQUAL("Test equality index 0 and index NumElements-1", SingleIntVectorRange[0], SingleIntVectorRange[NumElements - 1])
112 Возвращает true
```

<a id="sym-573007"></a>

## FPCGValueRangeTest_PointData_Transform::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 115 · function

```
bool FPCGValueRangeTest_PointData_Transform::RunTest(const FString & Parameters)
```

AST · строки 115–118

```
117 Возвращает TestRange<EPCGPointNativeProperties::Transform>()
```

<a id="sym-573008"></a>

## FPCGValueRangeTest_PointData_Steepness::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 120 · function

```
bool FPCGValueRangeTest_PointData_Steepness::RunTest(const FString & Parameters)
```

AST · строки 120–123

```
122 Возвращает TestRange<EPCGPointNativeProperties::Steepness>()
```

<a id="sym-573009"></a>

## FPCGValueRangeTest_PointData_BoundsMin::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 125 · function

```
bool FPCGValueRangeTest_PointData_BoundsMin::RunTest(const FString & Parameters)
```

AST · строки 125–128

```
127 Возвращает TestRange<EPCGPointNativeProperties::BoundsMin>()
```

<a id="sym-573010"></a>

## FPCGValueRangeTest_PointData_BoundsMax::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 130 · function

```
bool FPCGValueRangeTest_PointData_BoundsMax::RunTest(const FString & Parameters)
```

AST · строки 130–133

```
132 Возвращает TestRange<EPCGPointNativeProperties::BoundsMax>()
```

<a id="sym-573011"></a>

## FPCGValueRangeTest_PointData_Color::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 135 · function

```
bool FPCGValueRangeTest_PointData_Color::RunTest(const FString & Parameters)
```

AST · строки 135–138

```
137 Возвращает TestRange<EPCGPointNativeProperties::Color>()
```

<a id="sym-573012"></a>

## FPCGValueRangeTest_PointData_Seed::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 140 · function

```
bool FPCGValueRangeTest_PointData_Seed::RunTest(const FString & Parameters)
```

AST · строки 140–143

```
142 Возвращает TestRange<EPCGPointNativeProperties::Seed>()
```

<a id="sym-573013"></a>

## FPCGValueRangeTest_PointData_Density::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 145 · function

```
bool FPCGValueRangeTest_PointData_Density::RunTest(const FString & Parameters)
```

AST · строки 145–148

```
147 Возвращает TestRange<EPCGPointNativeProperties::Density>()
```

<a id="sym-573014"></a>

## FPCGValueRangeTest_PointData_MetadataEntry::RunTest

Plugins/PCG/Source/PCG/Private/Tests/PCGValueRangeTest.cpp, строка 150 · function

```
bool FPCGValueRangeTest_PointData_MetadataEntry::RunTest(const FString & Parameters)
```

AST · строки 150–153

```
152 Возвращает TestRange<EPCGPointNativeProperties::MetadataEntry>()
```

<a id="sym-573015"></a>

## PCGParsingTestPrivate::ParseAndRetrieveIndices

Plugins/PCG/Source/PCG/Private/Tests/Parsing/PCGParsingTest.cpp, строка 14 · function

```
PCGIndexing::FPCGIndexCollection PCGParsingTestPrivate::ParseAndRetrieveIndices(const FString & Expression,const int32 ArraySize)
```

AST · строки 14–19

```
16 Объявляет — PCGIndexing::FPCGIndexCollection IndexCollection(ArraySize);
17 Вызывает PCGParser::ParseIndexRanges(IndexCollection, Expression)
18 Возвращает IndexCollection
```

<a id="sym-573016"></a>

## FPCGParsingTest_Basic::RunTest

Plugins/PCG/Source/PCG/Private/Tests/Parsing/PCGParsingTest.cpp, строка 24 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGParsingTest_Basic,FPCGTestBaseClass,"Plugins.PCG.Parsing.Basic",PCGTestsCommon::TestFlags)bool FPCGParsingTest_Basic::RunTest(const FString & Parameters)
```

AST · строки 24–112

```
26 Объявляет — using PCGParsingTestConstants::ArraySize;
30 Объявляет — const PCGIndexing::FPCGIndexCollection Results = PCGParsingTestPrivate::ParseAndRetrieveIndices("4", ArraySize);
31 Вызывает UTEST_EQUAL("Singular non-range index has 1 index", Results.GetTotalIndexCount(), 1)
32 Вызывает UTEST_EQUAL("Singular non-range index has 1 range", Results.GetTotalRangeCount(), 1)
33 Вызывает UTEST_TRUE("Singular non-range index is correct", Results.ContainsIndex(4))
38 Объявляет — const PCGIndexing::FPCGIndexCollection Results = PCGParsingTestPrivate::ParseAndRetrieveIndices("-1", ArraySize);
39 Вызывает UTEST_EQUAL("Single final index has 1 index", Results.GetTotalIndexCount(), 1)
40 Вызывает UTEST_EQUAL("Single final index has 1 range", Results.GetTotalRangeCount(), 1)
41 Вызывает UTEST_TRUE("Single final index is correct", Results.ContainsIndex(ArraySize - 1))
46 Объявляет — const PCGIndexing::FPCGIndexCollection Results = PCGParsingTestPrivate::ParseAndRetrieveIndices("-4", ArraySize);
47 Вызывает UTEST_EQUAL("Negative non-range index has 1 index", Results.GetTotalIndexCount(), 1)
48 Вызывает UTEST_EQUAL("Negative non-range index has 1 range", Results.GetTotalRangeCount(), 1)
49 Вызывает UTEST_TRUE("Negative non-range index is correct", Results.ContainsIndex(ArraySize - 4))
54 Объявляет — const PCGIndexing::FPCGIndexCollection Results = PCGParsingTestPrivate::ParseAndRetrieveIndices("4,-4", ArraySize);
55 Вызывает UTEST_EQUAL("Multiple index has 2 index", Results.GetTotalIndexCount(), 2)
56 Вызывает UTEST_EQUAL("Multiple index has 2 ranges", Results.GetTotalRangeCount(), 2)
57 Вызывает UTEST_TRUE("Multiple index (first) is correct", Results.ContainsIndex(4) && Results.ContainsIndex(ArraySize - 4))
62 Объявляет — const PCGIndexing::FPCGIndexCollection Results = PCGParsingTestPrivate::ParseAndRetrieveIndices("2:2", ArraySize);
63 Вызывает UTEST_EQUAL("Repeated index has 1 index", Results.GetTotalIndexCount(), 1)
64 Вызывает UTEST_EQUAL("Repeated index has 1 range", Results.GetTotalRangeCount(), 1)
65 Вызывает UTEST_TRUE("Repeated index is correct", Results.ContainsIndex(2))
70 Объявляет — TArray<int32> TestArray;
71 Вызывает TestArray.SetNumUninitialized(ArraySize)
72 Цикл — for (int I = 0; I < ArraySize; ++I)
74   Записывает в TestArray[I] значение I
78 Объявляет — const PCGIndexing::FPCGIndexCollection ForwardsResults = PCGParsingTestPrivate::ParseAndRetrieveIndices("0,2:5,80:-10", ArraySize);
79 Объявляет — const PCGIndexing::FPCGIndexCollection BackwardsResults = PCGParsingTestPrivate::ParseAndRetrieveIndices("80:-10,2:5,0", ArraySize);
81 Вызывает UTEST_TRUE("Valid single index", ForwardsResults.ContainsIndex(0))
82 Вызывает UTEST_TRUE("Valid single index", BackwardsResults.ContainsIndex(0))
83 Вызывает UTEST_TRUE("Missing single index", !ForwardsResults.ContainsIndex(1))
84 Вызывает UTEST_TRUE("Missing single index", !BackwardsResults.ContainsIndex(1))
86 Цикл — for (int I = 2; I < 5; ++I)
88   Вызывает UTEST_TRUE("Valid range index", ForwardsResults.ContainsIndex(I))
89   Вызывает UTEST_TRUE("Valid range index", BackwardsResults.ContainsIndex(I))
92 Цикл — for (int I = 6; I < 80; ++I)
94   Вызывает UTEST_TRUE("Missing range index", !ForwardsResults.ContainsIndex(I))
95   Вызывает UTEST_TRUE("Missing range index", !BackwardsResults.ContainsIndex(I))
98 Цикл — for (int I = 80; I < ArraySize - 10; ++I)
100   Вызывает UTEST_TRUE("Valid range negative index", ForwardsResults.ContainsIndex(I))
101   Вызывает UTEST_TRUE("Valid range negative index", BackwardsResults.ContainsIndex(I))
104 Цикл — for (int I = ArraySize - 9; I < ArraySize; ++I)
106   Вызывает UTEST_TRUE("Missing range negative index", !ForwardsResults.ContainsIndex(I))
107   Вызывает UTEST_TRUE("Missing range negative index", !BackwardsResults.ContainsIndex(I))
111 Возвращает true
```

<a id="sym-573017"></a>

## FPCGParsingTest_Ranges::RunTest

Plugins/PCG/Source/PCG/Private/Tests/Parsing/PCGParsingTest.cpp, строка 116 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGParsingTest_Ranges,FPCGTestBaseClass,"Plugins.PCG.Parsing.Ranges",PCGTestsCommon::TestFlags)bool FPCGParsingTest_Ranges::RunTest(const FString & Parameters)
```

AST · строки 116–214

```
118 Объявляет — using PCGParsingTestConstants::ArraySize;
119 Объявляет — PCGIndexing::FPCGIndexCollection Results(ArraySize);
121 Объявляет — auto CheckSplitTestArray = [this, &Results](const int32 SplitIndex) { for (int I = 0; I < ArraySize; ++I) { if (I < SplitIndex != Results.ContainsIndex(I)) { return false; } } return true; };
137 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:1", ArraySize)
138 Вызывает UTEST_EQUAL("Sequential single index results in a single range", Results.GetTotalRangeCount(), 1)
139 Вызывает UTEST_EQUAL("Sequential single index results in a single index", Results.GetTotalIndexCount(), 1)
140 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(1))
142 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:10", ArraySize)
143 Вызывает UTEST_EQUAL("Single index range results in a single range", Results.GetTotalRangeCount(), 1)
144 Вызывает UTEST_EQUAL("Single index range results in correct number of indices", Results.GetTotalIndexCount(), 10)
145 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(10))
147 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(":10", ArraySize)
148 Вызывает UTEST_EQUAL("Inferred start index results in a single range", Results.GetTotalRangeCount(), 1)
149 Вызывает UTEST_EQUAL("Inferred start index results in correct number of indices", Results.GetTotalIndexCount(), 10)
150 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(10))
152 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(":", ArraySize)
153 Вызывает UTEST_EQUAL("Full range has single range", Results.GetTotalRangeCount(), 1)
154 Вызывает UTEST_EQUAL("Full range has all indices", Results.GetTotalIndexCount(), ArraySize)
155 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(ArraySize))
157 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:", ArraySize)
158 Вызывает UTEST_EQUAL("Inferred end index results in a single range", Results.GetTotalRangeCount(), 1)
159 Вызывает UTEST_EQUAL("Inferred end index results in correct number of indices", Results.GetTotalIndexCount(), ArraySize)
160 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(ArraySize))
162 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(":-4", ArraySize)
163 Вызывает UTEST_EQUAL("Inferred start index, negative end index results in a single range", Results.GetTotalRangeCount(), 1)
164 Вызывает UTEST_EQUAL("Inferred start index, negative end results in correct number of indices", Results.GetTotalIndexCount(), ArraySize - 4)
165 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(ArraySize - 4))
170 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:10,2:5", ArraySize)
171 Вызывает UTEST_EQUAL("Complete preceeding overlap collapsed into single index range", Results.GetTotalRangeCount(), 1)
172 Вызывает UTEST_EQUAL("Complete preceeding overlap collapsed into correct index count", Results.GetTotalIndexCount(), 10)
173 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(10))
175 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("2:5,0:10", ArraySize)
176 Вызывает UTEST_EQUAL("Complete subsequent overlap collapsed into single index range", Results.GetTotalRangeCount(), 1)
177 Вызывает UTEST_EQUAL("Complete subsequent overlap collapsed into correct index count", Results.GetTotalIndexCount(), 10)
178 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(10))
180 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0,1,2,3:50,0:512,80:250", ArraySize)
181 Вызывает UTEST_EQUAL("Multiple complete overlaps collapsed into single index range", Results.GetTotalRangeCount(), 1)
182 Вызывает UTEST_EQUAL("Multiple complete overlaps collapsed into correct index count", Results.GetTotalIndexCount(), 512)
183 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(ArraySize))
188 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:50,25:75", ArraySize)
189 Вызывает UTEST_EQUAL("Single partial overlap is collapsed with single range", Results.GetTotalRangeCount(), 1)
190 Вызывает UTEST_EQUAL("Single partial overlap is collapsed with correct index count", Results.GetTotalIndexCount(), 75)
191 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(75))
193 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:50,25:75,1:5,13:72,30:40,40:50", ArraySize)
194 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with single range", Results.GetTotalRangeCount(), 1)
195 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with correct index count", Results.GetTotalIndexCount(), 75)
196 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(75))
198 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:2,1:3,2:4,3:5,4:6,5:7", ArraySize)
199 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with single range", Results.GetTotalRangeCount(), 1)
200 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with correct index count", Results.GetTotalIndexCount(), 7)
201 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(7))
203 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:26,26:50", ArraySize)
204 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with one range", Results.GetTotalRangeCount(), 1)
205 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with correct index count", Results.GetTotalIndexCount(), 50)
206 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(50))
208 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0:20,10:31,31:51,41:62,62:82,72:93", ArraySize)
209 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with one range", Results.GetTotalRangeCount(), 1)
210 Вызывает UTEST_EQUAL("Multiple partial overlap is collapsed with correct index count", Results.GetTotalIndexCount(), 93)
211 Вызывает UTEST_TRUE("Included indices verified", CheckSplitTestArray(93))
213 Возвращает true
```

<a id="sym-573018"></a>

## FPCGParsingTest_Ranges::RunTest::__anone3e165f60102

Plugins/PCG/Source/PCG/Private/Tests/Parsing/PCGParsingTest.cpp, строка 122 · function

```
FPCGParsingTest_Ranges::RunTest::__anone3e165f60102(const int32 SplitIndex)
```

Лямбда AST · строки 122–132

```
121 Захват лямбды — [this, &Results]
123 Цикл — for (int I = 0; I < ArraySize; ++I)
125   Если (I < SplitIndex != Results.ContainsIndex(I))
127     Возвращает false
131 Возвращает true
```

<a id="sym-573019"></a>

## FPCGParsingTest_Robustness::RunTest

Plugins/PCG/Source/PCG/Private/Tests/Parsing/PCGParsingTest.cpp, строка 218 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGParsingTest_Robustness,FPCGTestBaseClass,"Plugins.PCG.Parsing.Robustness",PCGTestsCommon::TestFlags)bool FPCGParsingTest_Robustness::RunTest(const FString & Parameters)
```

AST · строки 218–311

```
220 Объявляет — using PCGParsingTestConstants::ArraySize;
221 Объявляет — PCGIndexing::FPCGIndexCollection Results(ArraySize);
225 Объявляет — PCGIndexing::FPCGIndexCollection Original(42);
226 Вызывает Original.AddRange(21, 41)
227 Объявляет — PCGIndexing::FPCGIndexCollection Copy(Original);
228 Вызывает UTEST_EQUAL("Copy construction", Original, Copy)
233 Объявляет — PCGIndexing::FPCGIndexCollection Original(42);
234 Вызывает Original.AddRange(21, 41)
235 Объявляет — PCGIndexing::FPCGIndexCollection Copy = Original;
236 Вызывает UTEST_EQUAL("Assignment operator", Original, Copy)
242 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("00000000000000000", ArraySize)
243 Вызывает UTEST_EQUAL("Repeated 0s results in 0 index only", Results.GetTotalIndexCount(), 1)
245 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("1:2", ArraySize)
246 Вызывает UTEST_EQUAL("Single index range created", Results.GetTotalIndexCount(), 1)
248 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("2,", ArraySize)
249 Вызывает UTEST_EQUAL("Empty value ignored, after", Results.GetTotalIndexCount(), 1)
251 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(",2", ArraySize)
252 Вызывает UTEST_EQUAL("Empty value ignored, before", Results.GetTotalIndexCount(), 1)
254 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(",,,,2,,,", ArraySize)
255 Вызывает UTEST_EQUAL("Empty value ignored, multiple", Results.GetTotalIndexCount(), 1)
257 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0,*", ArraySize)
258 Вызывает UTEST_EQUAL("Invalid character has no result", Results.GetTotalIndexCount(), 1)
263 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("", ArraySize)
264 Вызывает UTEST_EQUAL("Empty expression has no result", Results.GetTotalIndexCount(), 0)
266 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(",", ArraySize)
267 Вызывает UTEST_EQUAL("Element delimiter only has no result", Results.GetTotalIndexCount(), 0)
269 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("#", ArraySize)
270 Вызывает UTEST_EQUAL("Invalid character has no result", Results.GetTotalIndexCount(), 0)
272 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0(,5:6", ArraySize)
273 Вызывает UTEST_EQUAL("Invalid character has no result", Results.GetTotalIndexCount(), 0)
275 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("3:", ArraySize)
276 Вызывает UTEST_EQUAL("Range end index missing has no result", Results.GetTotalIndexCount(), ArraySize - 3)
278 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("0,1,2,5:2", ArraySize)
279 Вызывает UTEST_EQUAL("Inverted range is excluded in the results", Results.GetTotalIndexCount(), 3)
281 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("5:2", ArraySize)
282 Вызывает UTEST_EQUAL("Inverted range has no result", Results.GetTotalIndexCount(), 0)
284 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(FString::FromInt(ArraySize), ArraySize)
285 Вызывает UTEST_EQUAL("Selected array max size", Results.GetTotalIndexCount(), 0)
287 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(FString::FromInt(ArraySize + 1), ArraySize)
288 Вызывает UTEST_EQUAL("Index outside the bounds of the array", Results.GetTotalIndexCount(), 0)
290 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(FString::FromInt(-1 * (ArraySize + 1)), ArraySize)
291 Вызывает UTEST_EQUAL("Index outside the bounds of the array", Results.GetTotalIndexCount(), 0)
293 Ветка препроцессора — #if !PLATFORM_MAC && !PLATFORM_LINUX // @todo_pcg: Mac/Linux Atoi handles this kind of overflow slightly differently, returning -1, which is a valid index. Disabling temporarily until further investigation with the core team.
294   Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("65465465498475309485730495873409587654684986146162342348438", std::numeric_limits<int32>::max())
295   Вызывает UTEST_EQUAL("Large value converts to int32 max which is the max size of the array which fails with no result", Results.GetTotalIndexCount(), 0)
298 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices(":::::::::", ArraySize)
299 Вызывает UTEST_EQUAL("Range delimiter only has no result", Results.GetTotalIndexCount(), 0)
301 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("1:::::::::", ArraySize)
302 Вызывает UTEST_EQUAL("Multiple range delimiter with start index has no result", Results.GetTotalIndexCount(), 0)
304 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("::::::::::1", ArraySize)
305 Вызывает UTEST_EQUAL("Multiple range delimiter with end index has no result", Results.GetTotalIndexCount(), 0)
307 Записывает в Results значение PCGParsingTestPrivate::ParseAndRetrieveIndices("1::::::::::1", ArraySize)
308 Вызывает UTEST_EQUAL("Redundant delimiter between indices has no result", Results.GetTotalIndexCount(), 0)
310 Возвращает true
```

<a id="sym-573020"></a>

## PCGOctreeQueriesTest::CreatePointData

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 26 · function

```
UPCGBasePointData * PCGOctreeQueriesTest::CreatePointData()
```

AST · строки 26–42

```
28 Объявляет — UPCGBasePointData* InputPointData = PCGTestsCommon::CreateEmptyBasePointData();
29 Вызывает InputPointData->SetNumPoints(NumPoints)
30 Вызывает InputPointData->SetDensity(1.0f)
31 Вызывает InputPointData->SetSeed(42)
33 Объявляет — TPCGValueRange<FTransform> TransformRange = InputPointData->GetTransformValueRange();
35 Цикл — for (int32 i = 0; i < NumPoints; ++i)
37   Объявляет — FVector Location = FVector::OneVector * Distance * i;
38   Записывает в TransformRange[i] значение FTransform(Location)
41 Возвращает InputPointData
```

<a id="sym-573021"></a>

## FPCGOctreeQueriesTest_Sphere::RunTest

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 46 · function

```
bool FPCGOctreeQueriesTest_Sphere::RunTest(const FString & Parameters)
```

AST · строки 46–75

```
48 Объявляет — const UPCGBasePointData* InputPointData = PCGOctreeQueriesTest::CreatePointData();
49 Вызывает check(InputPointData)
51 Объявляет — TArray<int32> ExpectedIndexes = { 0, 1, 2 };
52 Объявляет — int32 CountFound = 0;
53 Вызывает UPCGOctreeQueries::ForEachPointInsideSphere(InputPointData, FVector::ZeroVector, 350.0, [&ExpectedIndexes, &CountFound](const UPCGBasePointData* PointData, int32 PointIndex, double) { if (ExpectedIndexes.Contains(PointIndex)) { ++CountFound; } })
61 Вызывает UTEST_EQUAL("We found the expected number of points", CountFound, ExpectedIndexes.Num())
63 Записывает в CountFound значение 0
64 Вызывает UPCGOctreeQueries::ForEachPointInsideSphere(InputPointData, FVector::ZeroVector, 350.0, [&ExpectedIndexes, &CountFound](const UPCGBasePointData* PointData, int32 PointIndex, double) { if (ExpectedIndexes.Contains(PointIndex)) { ++CountFound; } })
72 Вызывает UTEST_EQUAL("We found the expected number of points", CountFound, ExpectedIndexes.Num())
74 Возвращает true
```

<a id="sym-573022"></a>

## FPCGOctreeQueriesTest_Sphere::RunTest::__anonf04b4adf0102

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 54 · function

```
FPCGOctreeQueriesTest_Sphere::RunTest::__anonf04b4adf0102(const UPCGBasePointData* PointData, int32 PointIndex, double)
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [&ExpectedIndexes, &CountFound]
55 Если (ExpectedIndexes.Contains(PointIndex))
57   Операция — ++CountFound
```

<a id="sym-573023"></a>

## FPCGOctreeQueriesTest_Sphere::RunTest::__anonf04b4adf0202

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 65 · function

```
FPCGOctreeQueriesTest_Sphere::RunTest::__anonf04b4adf0202(const UPCGBasePointData* PointData, int32 PointIndex, double)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [&ExpectedIndexes, &CountFound]
66 Если (ExpectedIndexes.Contains(PointIndex))
68   Операция — ++CountFound
```

<a id="sym-573024"></a>

## FPCGOctreeQueriesTest_ClosestPoint::RunTest

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 77 · function

```
bool FPCGOctreeQueriesTest_ClosestPoint::RunTest(const FString & Parameters)
```

AST · строки 77–87

```
79 Объявляет — const UPCGBasePointData* InputPointData = PCGOctreeQueriesTest::CreatePointData();
80 Вызывает check(InputPointData)
82 Объявляет — const int32 PointIndex = UPCGOctreeQueries::GetClosestPointIndex(InputPointData, FVector::ZeroVector, /*bDiscardCenter=*/false, 350.0);
83 Вызывает UTEST_NOT_EQUAL("Closest point was found", PointIndex, (int32)INDEX_NONE)
85 Вызывает UTEST_EQUAL("Closest point is the right index", PointIndex, 0)
86 Возвращает true
```

<a id="sym-573025"></a>

## FPCGOctreeQueriesTest_ClosestPointDiscardCenter::RunTest

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 89 · function

```
bool FPCGOctreeQueriesTest_ClosestPointDiscardCenter::RunTest(const FString & Parameters)
```

AST · строки 89–99

```
91 Объявляет — const UPCGBasePointData* InputPointData = PCGOctreeQueriesTest::CreatePointData();
92 Вызывает check(InputPointData)
94 Объявляет — const int32 PointIndex = UPCGOctreeQueries::GetClosestPointIndex(InputPointData, FVector::ZeroVector, /*bDiscardCenter=*/true, 350.0);
95 Вызывает UTEST_NOT_EQUAL("Closest point was found", PointIndex, (int32)INDEX_NONE)
97 Вызывает UTEST_EQUAL("Closest point is the right index", PointIndex, 1)
98 Возвращает true
```

<a id="sym-573026"></a>

## FPCGOctreeQueriesTest_ClosestPointFromOtherPoint::RunTest

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 101 · function

```
bool FPCGOctreeQueriesTest_ClosestPointFromOtherPoint::RunTest(const FString & Parameters)
```

AST · строки 101–111

```
103 Объявляет — const UPCGBasePointData* InputPointData = PCGOctreeQueriesTest::CreatePointData();
104 Вызывает check(InputPointData)
106 Объявляет — const int32 PointIndex = UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex(InputPointData, 0, 350.0);
107 Вызывает UTEST_NOT_EQUAL("Closest point was found", PointIndex, (int32)INDEX_NONE)
109 Вызывает UTEST_EQUAL("Closest point is the right index", PointIndex, 1)
110 Возвращает true
```

<a id="sym-573027"></a>

## FPCGOctreeQueriesTest_FarthestPoint::RunTest

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 113 · function

```
bool FPCGOctreeQueriesTest_FarthestPoint::RunTest(const FString & Parameters)
```

AST · строки 113–123

```
115 Объявляет — const UPCGBasePointData* InputPointData = PCGOctreeQueriesTest::CreatePointData();
116 Вызывает check(InputPointData)
118 Объявляет — const int32 PointIndex = UPCGOctreeQueries::GetFarthestPointIndex(InputPointData, FVector::ZeroVector, 350.0);
119 Вызывает UTEST_NOT_EQUAL("Farthest point was found", PointIndex, (int32)INDEX_NONE)
121 Вызывает UTEST_EQUAL("Farthest point is the right index", PointIndex, 2)
122 Возвращает true
```

<a id="sym-573028"></a>

## FPCGOctreeQueriesTest_FarthestPointFromOtherPoint::RunTest

Plugins/PCG/Source/PCG/Private/Tests/SpatialAlgo/PCGOctreeQueriesTest.cpp, строка 125 · function

```
bool FPCGOctreeQueriesTest_FarthestPointFromOtherPoint::RunTest(const FString & Parameters)
```

AST · строки 125–135

```
127 Объявляет — const UPCGBasePointData* InputPointData = PCGOctreeQueriesTest::CreatePointData();
128 Вызывает check(InputPointData)
130 Объявляет — const int32 PointIndex = UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex(InputPointData, 0, 10000.0);
131 Вызывает UTEST_NOT_EQUAL("Farthest point was found", PointIndex, (int32)INDEX_NONE)
133 Вызывает UTEST_EQUAL("Farthest point is the right index", PointIndex, 9)
134 Возвращает true
```

<a id="sym-573029"></a>

## PCGCollapseSubgraphTests::ValidateNodeAndEdge

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 33 · function

```
bool PCGCollapseSubgraphTests::ValidateNodeAndEdge(FPCGTestBaseClass * InTestClass,UPCGGraph * InGraph,FName InLabel,FName OutLabel)
```

AST · строки 33–110

```
35 Вызывает check(InGraph)
37 Если (!InTestClass->TestTrue("Test is not illed formed", (InLabel != NAME_None) || (OutLabel != NAME_None)))
37   Возвращает false
39 Объявляет — UPCGNode* InNode = nullptr;
40 Объявляет — UPCGNode* OutNode = nullptr;
42 Если (std::is_same_v<InputClass, UPCGGraphInputOutputSettings>)
44   Записывает в InNode значение InGraph->GetInputNode()
46 Иначе
48   Объявляет — UPCGNode* const* NodePtr = InGraph->GetNodes().FindByPredicate([](const UPCGNode* Node) { return Node && Node->GetSettings() && Node->GetSettings()->IsA<InputClass>(); });
49   Записывает в InNode значение NodePtr ? *NodePtr : nullptr
52 Если (std::is_same_v<OutputClass, UPCGGraphInputOutputSettings>)
54   Записывает в OutNode значение InGraph->GetOutputNode()
56 Иначе
58   Объявляет — UPCGNode* const* NodePtr = InGraph->GetNodes().FindByPredicate([](const UPCGNode* Node) { return Node && Node->GetSettings() && Node->GetSettings()->IsA<OutputClass>(); });
59   Записывает в OutNode значение NodePtr ? *NodePtr : nullptr
62 Если (!InTestClass->TestNotNull(*FString::Printf(TEXT("Input Node of class %s is valid"), *InputClass::StaticClass()->GetName()), InNode))
62   Возвращает false
63 Если (!InTestClass->TestNotNull(*FString::Printf(TEXT("Output Node of class %s is valid"), *OutputClass::StaticClass()->GetName()), OutNode))
63   Возвращает false
65 Вызывает check(InNode && OutNode)
67 Объявляет — UPCGPin* InPin = InNode->GetOutputPin(InLabel);
68 Объявляет — UPCGPin* OutPin = OutNode->GetInputPin(OutLabel);
70 Если (!InTestClass->TestTrue( *FString::Printf(TEXT("InLabel (%s) exists on node %s"), *InLabel.ToString(), *InNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString()), (InLabel == NAME_None) || InPin))
74   Возвращает false
76 Если (!InTestClass->TestTrue( *FString::Printf(TEXT("OutLabel (%s) exists on node %s"), *OutLabel.ToString(), *OutNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString()), (OutLabel == NAME_None) || OutPin))
80   Возвращает false
83 Вызывает check(InPin || OutPin)
85 Объявляет — const TArray<TObjectPtr<UPCGEdge>>& Edges = InPin ? InPin->Edges : OutPin->Edges;
87 Объявляет — auto Predicate = [InPin, OutPin](const TObjectPtr<UPCGEdge>& InEdge) { if (InPin && OutPin) { return (InEdge->InputPin == InPin) && (InEdge->OutputPin == OutPin); } else if (OutPin) { return (InEdge->OutputPin == OutPin) && InEdge->InputPin && InEdge->InputPin->Node && InEdge->InputPin->Node->GetSettings() && InEdge->InputPin->Node->GetSettings()->IsA<InputClass>(); } else { return (InEdge->InputPin == InPin) && InEdge->OutputPin && InEdge->OutputPin->Node && InEdge->OutputPin->Node->GetSettings() && InEdge->OutputPin->Node->GetSettings()->IsA<OutputClass>(); } };
103 Возвращает InTestClass->TestTrue( *FString::Printf(TEXT("Edge between %s(%s) and %s(%s) exists"), *InNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString(), *InLabel.ToString(), *OutNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString(), *OutLabel.ToString()), Edges.ContainsByPredicate(Predicate))
```

<a id="sym-573030"></a>

## PCGCollapseSubgraphTests::ValidateNodeAndEdge::__anona1fb436c0102

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 48 · function

```
PCGCollapseSubgraphTests::ValidateNodeAndEdge::__anona1fb436c0102(const UPCGNode* Node)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает Node && Node->GetSettings() && Node->GetSettings()->IsA<InputClass>()
```

<a id="sym-573031"></a>

## PCGCollapseSubgraphTests::ValidateNodeAndEdge::__anona1fb436c0202

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 58 · function

```
PCGCollapseSubgraphTests::ValidateNodeAndEdge::__anona1fb436c0202(const UPCGNode* Node)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает Node && Node->GetSettings() && Node->GetSettings()->IsA<OutputClass>()
```

<a id="sym-573032"></a>

## PCGCollapseSubgraphTests::ValidateNodeAndEdge::__anona1fb436c0302

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 88 · function

```
PCGCollapseSubgraphTests::ValidateNodeAndEdge::__anona1fb436c0302(const TObjectPtr<UPCGEdge>& InEdge)
```

Лямбда AST · строки 88–101

```
87 Захват лямбды — [InPin, OutPin]
89 Если (InPin && OutPin)
91   Возвращает (InEdge->InputPin == InPin) && (InEdge->OutputPin == OutPin)
93 Иначе
93   Если (OutPin)
95     Возвращает (InEdge->OutputPin == OutPin) && InEdge->InputPin && InEdge->InputPin->Node && InEdge->InputPin->Node->GetSettings() && InEdge->InputPin->Node->GetSettings()->IsA<InputClass>()
97   Иначе
99     Возвращает (InEdge->InputPin == InPin) && InEdge->OutputPin && InEdge->OutputPin->Node && InEdge->OutputPin->Node->GetSettings() && InEdge->OutputPin->Node->GetSettings()->IsA<OutputClass>()
```

<a id="sym-573033"></a>

## PCGCollapseSubgraphTests::AddGetGraphParameterNode

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 112 · function

```
UPCGNode * PCGCollapseSubgraphTests::AddGetGraphParameterNode(UPCGGraph * InGraph,const FName InParamName)
```

AST · строки 112–129

```
114 Объявляет — const FPropertyBagPropertyDesc* Desc = InGraph->GetUserParametersStruct()->FindPropertyDescByName(InParamName);
115 Если (!Desc)
117   Возвращает nullptr
120 Объявляет — UPCGUserParameterGetSettings* Settings = nullptr;
121 Объявляет — UPCGNode* GetParameterNode = InGraph->AddNodeOfType<UPCGUserParameterGetSettings>(Settings);
123 Записывает в Settings->PropertyName значение InParamName
124 Записывает в Settings->PropertyGuid значение Desc->ID
126 Вызывает GetParameterNode->UpdateAfterSettingsChangeDuringCreation()
128 Возвращает GetParameterNode
```

<a id="sym-573034"></a>

## FPCGCollapseSubgraphSimple::RunTest

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 134 · function

```
bool FPCGCollapseSubgraphSimple::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 134–200

```
136 Объявляет — UPCGGraph* MainGraph = NewObject<UPCGGraph>();
137 Вызывает MainGraph->SetFlags(RF_Transient)
143 Объявляет — UPCGNode* InputNode = MainGraph->GetInputNode();
144 Объявляет — UPCGNode* OutputNode = MainGraph->GetOutputNode();
146 Вызывает UTEST_NOT_NULL("InputNode is valid", InputNode)
147 Вызывает UTEST_NOT_NULL("OutputNode is valid", OutputNode)
150 Объявляет — const FPCGPinProperties& InputLandscapePin = CastChecked<UPCGGraphInputOutputSettings>(InputNode->GetSettings())->AddPin(FPCGPinProperties(PCGInputOutputConstants::DefaultLandscapeLabel, EPCGDataType::Landscape));
151 Вызывает InputNode->UpdateAfterSettingsChangeDuringCreation()
153 Объявляет — UPCGSurfaceSamplerSettings* SurfaceSamplerSettings = nullptr;
154 Объявляет — UPCGAttributeNoiseSettings* AttributeNoiseSettings = nullptr;
155 Объявляет — UPCGNode* SurfaceSamplerNode = MainGraph->AddNodeOfType<UPCGSurfaceSamplerSettings>(SurfaceSamplerSettings);
156 Объявляет — UPCGNode* AttributeNoiseNode = MainGraph->AddNodeOfType<UPCGAttributeNoiseSettings>(AttributeNoiseSettings);
158 Вызывает UTEST_NOT_NULL("SurfaceSampler node is valid", SurfaceSamplerNode)
159 Вызывает UTEST_NOT_NULL("AttributeNoise node is valid", AttributeNoiseNode)
160 Вызывает UTEST_EQUAL("There are 2 nodes", MainGraph->GetNodes().Num(), 2)
162 Вызывает MainGraph->AddLabeledEdge(InputNode, InputLandscapePin.Label, SurfaceSamplerNode, TEXT("Surface"))
163 Вызывает MainGraph->AddLabeledEdge(SurfaceSamplerNode, PCGPinConstants::DefaultOutputLabel, AttributeNoiseNode, PCGPinConstants::DefaultInputLabel)
164 Вызывает MainGraph->AddLabeledEdge(AttributeNoiseNode, PCGPinConstants::DefaultOutputLabel, OutputNode, PCGPinConstants::DefaultOutputLabel)
166 Вызывает VALIDATE_EDGE(UPCGGraphInputOutputSettings, UPCGSurfaceSamplerSettings, MainGraph, InputLandscapePin.Label, TEXT("Surface"))
167 Вызывает VALIDATE_EDGE(UPCGSurfaceSamplerSettings, UPCGAttributeNoiseSettings, MainGraph, PCGPinConstants::DefaultOutputLabel, PCGPinConstants::DefaultInputLabel)
168 Вызывает VALIDATE_EDGE(UPCGAttributeNoiseSettings, UPCGGraphInputOutputSettings, MainGraph, PCGPinConstants::DefaultOutputLabel, PCGPinConstants::DefaultOutputLabel)
171 Объявляет — TArray<UPCGNode*> NodesToCollapse = { InputNode, OutputNode, SurfaceSamplerNode, AttributeNoiseNode };
172 Объявляет — UPCGGraph* Subgraph = FPCGSubgraphHelpers::CollapseIntoSubgraph(MainGraph, NodesToCollapse, {});
174 Вызывает UTEST_NOT_NULL("Subgraph collapse succeeded", Subgraph)
175 Вызывает UTEST_EQUAL("There is 1 node in the main graph", MainGraph->GetNodes().Num(), 1)
177 Объявляет — UPCGNode* SubgraphNode = MainGraph->GetNodes()[0];
178 Вызывает UTEST_NOT_NULL("SubgraphNode is valid", SubgraphNode)
180 Объявляет — UPCGSubgraphSettings* SubgraphSettings = Cast<UPCGSubgraphSettings>(SubgraphNode->GetSettings());
181 Вызывает UTEST_NOT_NULL("Node is a subgraph node", SubgraphSettings)
182 Вызывает UTEST_EQUAL("Subgraph graph is the right one", SubgraphSettings->SubgraphInstance->GetGraph(), Subgraph)
184 Объявляет — const FName InputPinSubgraphLabel = TEXT("Landscape");
187 Вызывает VALIDATE_EDGE(UPCGGraphInputOutputSettings, UPCGSubgraphSettings, MainGraph, InputLandscapePin.Label, InputPinSubgraphLabel)
190 Вызывает VALIDATE_EDGE(UPCGSubgraphSettings, UPCGGraphInputOutputSettings, MainGraph, NAME_None, PCGPinConstants::DefaultOutputLabel)
193 Вызывает UTEST_EQUAL("There is 2 nodes in the subgraph", Subgraph->GetNodes().Num(), 2)
195 Вызывает VALIDATE_EDGE(UPCGGraphInputOutputSettings, UPCGSurfaceSamplerSettings, Subgraph, InputPinSubgraphLabel, TEXT("Surface"))
196 Вызывает VALIDATE_EDGE(UPCGSurfaceSamplerSettings, UPCGAttributeNoiseSettings, Subgraph, PCGPinConstants::DefaultOutputLabel, PCGPinConstants::DefaultInputLabel)
197 Вызывает VALIDATE_EDGE(UPCGAttributeNoiseSettings, UPCGGraphInputOutputSettings, Subgraph, PCGPinConstants::DefaultOutputLabel, NAME_None)
199 Возвращает true
```

<a id="sym-573035"></a>

## FPCGCollapseSubgraphWithParams::RunTest

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 202 · function

```
bool FPCGCollapseSubgraphWithParams::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 202–257

```
204 Объявляет — UPCGGraph* MainGraph = NewObject<UPCGGraph>();
205 Вызывает MainGraph->SetFlags(RF_Transient)
207 Объявляет — const FName Param1Name = TEXT("FloatParam");
208 Объявляет — const FName Param2Name = TEXT("VectorParam");
209 Объявляет — const float Param1Value = 0.1f;
210 Объявляет — const FVector Param2Value = FVector(1.0, 2.0, 3.0);
212 Объявляет — TArray<FPropertyBagPropertyDesc> GraphParameters;
213 Вызывает GraphParameters.Emplace(Param1Name, EPropertyBagPropertyType::Float)
214 Вызывает GraphParameters.Emplace(Param2Name, EPropertyBagPropertyType::Struct, TBaseStructure<FVector>::Get())
216 Вызывает MainGraph->AddUserParameters(GraphParameters)
217 Вызывает UTEST_EQUAL("Graph has 2 parameters", MainGraph->GetUserParametersStruct()->GetNumPropertiesInBag(), 2)
220 Вызывает MainGraph->GetMutableUserParametersStruct_Unsafe()->SetValueFloat(Param1Name, Param1Value)
221 Вызывает MainGraph->GetMutableUserParametersStruct_Unsafe()->SetValueStruct(Param2Name, Param2Value)
223 Объявляет — UPCGSurfaceSamplerSettings* SurfaceSamplerSettings = nullptr;
224 Объявляет — UPCGNode* SurfaceSamplerNode = MainGraph->AddNodeOfType<UPCGSurfaceSamplerSettings>(SurfaceSamplerSettings);
226 Объявляет — UPCGNode* GetParameter1Node = PCGCollapseSubgraphTests::AddGetGraphParameterNode(MainGraph, Param1Name);
227 Объявляет — UPCGNode* GetParameter2Node = PCGCollapseSubgraphTests::AddGetGraphParameterNode(MainGraph, Param2Name);
229 Вызывает MainGraph->AddLabeledEdge(GetParameter1Node, Param1Name, SurfaceSamplerNode, TEXT("Looseness"))
230 Вызывает MainGraph->AddLabeledEdge(GetParameter2Node, Param2Name, SurfaceSamplerNode, TEXT("PointExtents"))
232 Объявляет — TArray<UPCGNode*> NodesToCollapse = { SurfaceSamplerNode, GetParameter1Node, GetParameter2Node };
234 Объявляет — UPCGGraph* Subgraph = FPCGSubgraphHelpers::CollapseIntoSubgraph(MainGraph, NodesToCollapse, {});
236 Вызывает UTEST_NOT_NULL("Subgraph collapse succeeded", Subgraph)
237 Вызывает UTEST_EQUAL("There are 3 node in the main graph", MainGraph->GetNodes().Num(), 3)
240 Вызывает UTEST_TRUE("GetParam1 node is still in the main graph", MainGraph->GetNodes().Contains(GetParameter1Node))
241 Вызывает UTEST_TRUE("GetParam2 node is still in the main graph", MainGraph->GetNodes().Contains(GetParameter2Node))
243 Вызывает UTEST_TRUE("Edge between param 1 and subgraph exists", GetParameter1Node->GetOutputPin(Param1Name)->Edges.ContainsByPredicate([GetParameter1Node](const UPCGEdge* Edge) { return Edge && Edge->InputPin && Edge->OutputPin && (Edge->InputPin->Node == GetParameter1Node) && Edge->OutputPin->Node && Edge->OutputPin->Node->GetSettings() && Edge->OutputPin->Node->GetSettings()->IsA<UPCGSubgraphSettings>(); }))
244 Вызывает UTEST_TRUE("Edge between param 2 and subgraph exists", GetParameter2Node->GetOutputPin(Param2Name)->Edges.ContainsByPredicate([GetParameter2Node](const UPCGEdge* Edge) { return Edge && Edge->InputPin && Edge->OutputPin && (Edge->InputPin->Node == GetParameter2Node) && Edge->OutputPin->Node && Edge->OutputPin->Node->GetSettings() && Edge->OutputPin->Node->GetSettings()->IsA<UPCGSubgraphSettings>(); }))
247 Вызывает UTEST_NOT_NULL("Subgraph has Param1 as parameter", Subgraph->GetUserParametersStruct()->FindPropertyDescByName(Param1Name))
248 Вызывает UTEST_NOT_NULL("Subgraph has Param2 as parameter", Subgraph->GetUserParametersStruct()->FindPropertyDescByName(Param2Name))
250 Вызывает UTEST_EQUAL("Param1 has the right value", Subgraph->GetUserParametersStruct()->GetValueFloat(Param1Name).GetValue(), Param1Value)
251 Вызывает UTEST_EQUAL("Param2 has the right value", *Subgraph->GetUserParametersStruct()->GetValueStruct<FVector>(Param2Name).GetValue(), Param2Value)
253 Вызывает VALIDATE_EDGE(UPCGUserParameterGetSettings, UPCGSurfaceSamplerSettings, Subgraph, NAME_None, TEXT("Looseness"))
254 Вызывает VALIDATE_EDGE(UPCGUserParameterGetSettings, UPCGSurfaceSamplerSettings, Subgraph, NAME_None, TEXT("PointExtents"))
256 Возвращает true
```

<a id="sym-573036"></a>

## FPCGCollapseSubgraphWithParams::RunTest::__anona1fb436c0402

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 243 · function

```
FPCGCollapseSubgraphWithParams::RunTest::__anona1fb436c0402(const UPCGEdge* Edge)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [GetParameter1Node]
243 Возвращает Edge && Edge->InputPin && Edge->OutputPin && (Edge->InputPin->Node == GetParameter1Node) && Edge->OutputPin->Node && Edge->OutputPin->Node->GetSettings() && Edge->OutputPin->Node->GetSettings()->IsA<UPCGSubgraphSettings>()
```

<a id="sym-573037"></a>

## FPCGCollapseSubgraphWithParams::RunTest::__anona1fb436c0502

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 244 · function

```
FPCGCollapseSubgraphWithParams::RunTest::__anona1fb436c0502(const UPCGEdge* Edge)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [GetParameter2Node]
244 Возвращает Edge && Edge->InputPin && Edge->OutputPin && (Edge->InputPin->Node == GetParameter2Node) && Edge->OutputPin->Node && Edge->OutputPin->Node->GetSettings() && Edge->OutputPin->Node->GetSettings()->IsA<UPCGSubgraphSettings>()
```

<a id="sym-573038"></a>

## FPCGCollapseSubgraphCombinationOfCollapses::RunTest

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 259 · function

```
bool FPCGCollapseSubgraphCombinationOfCollapses::RunTest(const FString & Parameters)
```

AST · строки 259–401

```
261 Объявляет — const FSoftObjectPath UnitTestGraphAssetPath(TEXT("/Script/PCG.PCGGraph'/PCG/UnitTest/UnitTestSubgraphCollapse.UnitTestSubgraphCollapse'"));
262 Объявляет — UPCGGraph* UnitTestGraph = TSoftObjectPtr<UPCGGraph>(UnitTestGraphAssetPath).LoadSynchronous();
263 Вызывает UTEST_NOT_NULL("UnitTest graph was successfully loaded", UnitTestGraph)
264 Вызывает check(UnitTestGraph)
267 Вызывает UTEST_EQUAL("Expected number of nodes", UnitTestGraph->GetNodes().Num(), 12)
269 Объявляет — PCGTestsCommon::FTestData TestData{};
272 Объявляет — auto ExecuteGraph = [&TestData](UPCGGraph* GraphToExecute, double FirstConstant, double SecondConstant) -> TArray<FTransform> { TSharedPtr<FPCGGraphExecutor> GraphExecutor = MakeShared<FPCGGraphExecutor>(); TArray<FTransform> OutputTransforms; bool bDone = false; TestData.TestPCGComponent->SetGraphLocal(GraphToExecute); TestData.TestPCGComponent->GetGraphInstance()->SetGraphParameter<double>(TEXT("FloatConstant"), FirstConstant); TestData.TestPCGComponent->GetGraphInstance()->SetGraphParameter<double>(TEXT("AnotherConstant"), SecondConstant); const FPCGTaskId TaskId = GraphExecutor->Schedule(TestData.TestPCGComponent); // TODO: Post-release GraphExecutor should be setting this on the Component TestData.SetCurrentGenerationTask(TaskId); const FPCGTaskId FinalTaskId = GraphExecutor->ScheduleGeneric([&OutputTransforms, &GraphExecutor, TaskId, &bDone]() -> bool { FPCGDataCollection OutputData{}; GraphExecutor->GetOutputData(TaskId, OutputData); if (OutputData.TaggedData.Num() == 1) { if (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(OutputData.TaggedData[0].Data)) { OutputTransforms = PointData->GetTransformsCopy(); } } bDone = true; return true; }, TestData.TestPCGComponent, { TaskId }); while(!bDone) { GraphExecutor->Execute(); } return OutputTransforms; };
312 Объявляет — auto CompareTransforms = [this](const TArray<FTransform>& TransformsA, const TArray<FTransform>& TransformsB, const FString& Name) -> bool { UTEST_EQUAL(*FString::Printf(TEXT("%s: Same number of points"), *Name), TransformsB.Num(), TransformsA.Num()); for (int i = 0; i < TransformsA.Num(); ++i) { UTEST_EQUAL(*FString::Printf(TEXT("%s: Same position"), *Name), TransformsB[i].GetLocation(), TransformsA[i].GetLocation()); } return true; };
323 Объявляет — constexpr double FirstConstantValue = 50.0;
324 Объявляет — constexpr double FirstConstantValue2 = 100.0;
325 Объявляет — constexpr double SecondConstantValue = 500.0;
326 Объявляет — constexpr double SecondConstantValue2 = 5000.0;
329 Объявляет — const TArray<FTransform> FirstRunPoints = ExecuteGraph(UnitTestGraph, FirstConstantValue, SecondConstantValue);
330 Объявляет — const TArray<FTransform> SecondRunPoints = ExecuteGraph(UnitTestGraph, FirstConstantValue2, SecondConstantValue);
331 Объявляет — const TArray<FTransform> ThirdRunPoints = ExecuteGraph(UnitTestGraph, FirstConstantValue, SecondConstantValue2);
334 Объявляет — bool bSuccess = true;
335 Объявляет — const int32 NodesNum = UnitTestGraph->GetNodes().Num();
336 Объявляет — constexpr int32 ExpectedNumberOfCycles = 315;
337 Объявляет — constexpr int32 ExpectedNumberOfSuccess = 180;
338 Объявляет — int32 NumberOfCycles = 0;
339 Объявляет — int32 NumberOfSuccess = 0;
340 Цикл — for (int i = 0; i < NodesNum && bSuccess; ++i)
342   Цикл — for (int j = i + 1; j < NodesNum && bSuccess; j++)
344     Цикл — for (int k = j + 1; k < NodesNum && bSuccess; ++k)
346       Цикл — for (int l = k + 1; l < NodesNum && bSuccess; ++l)
348         Объявляет — UPCGGraph* OriginalGraph = DuplicateObject(UnitTestGraph, GetTransientPackage(), TEXT("UnitTest_GraphDuplicate"));
349         Вызывает check(OriginalGraph)
350         Вызывает OriginalGraph->SetFlags(RF_Transient)
352         Объявляет — FString Name = FString::Printf(TEXT("[%d, %d, %d, %d]"), i, j, k, l);
353         Объявляет — FString AllNodes = FString::Printf(TEXT("[%s, %s, %s, %s]"), *OriginalGraph->GetNodes()[i]->GetName(), *OriginalGraph->GetNodes()[j]->GetName(), *OriginalGraph->GetNodes()[k]->GetName(), *OriginalGraph->GetNodes()[l]->GetName());
355         Объявляет — const TArray<UPCGNode*> NodesToCollapse = { OriginalGraph->GetNodes()[i], OriginalGraph->GetNodes()[j], OriginalGraph->GetNodes()[k], OriginalGraph->GetNodes()[l] };
356         Объявляет — FText OutFailReason;
357         Если (UPCGGraph* Subgraph = FPCGSubgraphHelpers::CollapseIntoSubgraphWithReason(OriginalGraph, NodesToCollapse, {}, OutFailReason))
359           Вызывает Subgraph->SetFlags(RF_Transient)
361           Объявляет — const TArray<FTransform> FirstRunCollapsedPoints = ExecuteGraph(OriginalGraph, FirstConstantValue, SecondConstantValue);
362           Объявляет — const TArray<FTransform> SecondRunCollapsedPoints = ExecuteGraph(OriginalGraph, FirstConstantValue2, SecondConstantValue);
363           Объявляет — const TArray<FTransform> ThirdRunCollapsedPoints = ExecuteGraph(OriginalGraph, FirstConstantValue, SecondConstantValue2);
365           Объявляет — bool bLocalSuccess = CompareTransforms(FirstRunPoints, FirstRunCollapsedPoints, Name + TEXT(" First run"));
366           Обновляет bLocalSuccess операцией &= с CompareTransforms(SecondRunPoints, SecondRunCollapsedPoints, Name + TEXT(" Second run"))
367           Обновляет bLocalSuccess операцией &= с CompareTransforms(ThirdRunPoints, ThirdRunCollapsedPoints, Name + TEXT(" Third run"))
369           Если (!bLocalSuccess)
371             Вызывает UE_LOGF(LogPCG, Log, "Combination %ls failed. Nodes: %ls", *Name, *AllNodes)
373           Иначе
375             Операция — NumberOfSuccess++
378           Обновляет bSuccess операцией &= с bLocalSuccess
380           Вызывает Subgraph->MarkAsGarbage()
382         Иначе
384           Вызывает UE_LOGF(LogPCG, Log, "Combination %ls has probably a cycle (Msg: %ls)", *Name, *OutFailReason.ToString())
385           Операция — NumberOfCycles++
388         Вызывает OriginalGraph->MarkAsGarbage()
394 Если (bSuccess)
396   Вызывает UTEST_EQUAL("Number of success expected", NumberOfSuccess, ExpectedNumberOfSuccess)
397   Вызывает UTEST_EQUAL("Number of cycles expected", NumberOfCycles, ExpectedNumberOfCycles)
400 Возвращает bSuccess
```

<a id="sym-573039"></a>

## FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0602

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 273 · function

```
TArray<FTransform> FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0602(UPCGGraph* GraphToExecute, double FirstConstant, double SecondConstant)
```

Лямбда AST · строки 273–310

```
272 Захват лямбды — [&TestData]
274 Объявляет — TSharedPtr<FPCGGraphExecutor> GraphExecutor = MakeShared<FPCGGraphExecutor>();
275 Объявляет — TArray<FTransform> OutputTransforms;
276 Объявляет — bool bDone = false;
278 Вызывает TestData.TestPCGComponent->SetGraphLocal(GraphToExecute)
279 Вызывает TestData.TestPCGComponent->GetGraphInstance()->SetGraphParameter<double>(TEXT("FloatConstant"), FirstConstant)
280 Вызывает TestData.TestPCGComponent->GetGraphInstance()->SetGraphParameter<double>(TEXT("AnotherConstant"), SecondConstant)
282 Объявляет — const FPCGTaskId TaskId = GraphExecutor->Schedule(TestData.TestPCGComponent);
285 Вызывает TestData.SetCurrentGenerationTask(TaskId)
287 Объявляет — const FPCGTaskId FinalTaskId = GraphExecutor->ScheduleGeneric([&OutputTransforms, &GraphExecutor, TaskId, &bDone]() -> bool { FPCGDataCollection OutputData{}; GraphExecutor->GetOutputData(TaskId, OutputData); if (OutputData.TaggedData.Num() == 1) { if (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(OutputData.TaggedData[0].Data)) { OutputTransforms = PointData->GetTransformsCopy(); } } bDone = true; return true; }, TestData.TestPCGComponent, { TaskId });
304 Цикл с условием — while(!bDone)
306   Вызывает GraphExecutor->Execute()
309 Возвращает OutputTransforms
```

<a id="sym-573040"></a>

## FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0602::__anona1fb436c0702

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 288 · function

```
bool FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0602::__anona1fb436c0702()
```

Лямбда AST · строки 288–302

```
287 Захват лямбды — [&OutputTransforms, &GraphExecutor, TaskId, &bDone]
289 Объявляет — FPCGDataCollection OutputData{};
290 Вызывает GraphExecutor->GetOutputData(TaskId, OutputData)
292 Если (OutputData.TaggedData.Num() == 1)
294   Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(OutputData.TaggedData[0].Data))
296     Записывает в OutputTransforms значение PointData->GetTransformsCopy()
300 Записывает в bDone значение true
301 Возвращает true
```

<a id="sym-573041"></a>

## FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0602::__anona1fb436c0802

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 302 · function

```
bool{},TestData.TestPCGComponent, FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0602::__anona1fb436c0802()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-573041)

<a id="sym-573042"></a>

## FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0902

Plugins/PCG/Source/PCG/Private/Tests/Subgraphs/PCGCollapseSubgraphTest.cpp, строка 313 · function

```
bool FPCGCollapseSubgraphCombinationOfCollapses::RunTest::__anona1fb436c0902(const TArray<FTransform>& TransformsA, const TArray<FTransform>& TransformsB, const FString& Name)
```

Лямбда AST · строки 313–321

```
312 Захват лямбды — [this]
314 Вызывает UTEST_EQUAL(*FString::Printf(TEXT("%s: Same number of points"), *Name), TransformsB.Num(), TransformsA.Num())
315 Цикл — for (int i = 0; i < TransformsA.Num(); ++i)
317   Вызывает UTEST_EQUAL(*FString::Printf(TEXT("%s: Same position"), *Name), TransformsB[i].GetLocation(), TransformsA[i].GetLocation())
320 Возвращает true
```

<a id="sym-573043"></a>

## PCGUtils::FExtraCapture::Update

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 17 · function

```
void PCGUtils::FExtraCapture::Update(const PCGUtils::FScopedCall & InScopedCall)
```

Границы Ctags с фрагментами · строки 17–126

```
19 Ветка препроцессора — #if !WITH_EDITOR
21   Если (!PCGProfilingLog::IsEnabled())
23     Завершает вызов без значения
27 Если (!InScopedCall.Context || !InScopedCall.Context->GetStack())
29   Завершает вызов без значения
32 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
33 Объявляет — const double ThisFrameTime = CurrentTime - InScopedCall.StartTime;
35 Объявляет — FCallTime& Timer = InScopedCall.Context->Timer;
37 Выбор ветви — switch (InScopedCall.Phase)
39   Ветка EPCGExecutionPhase::NotExecuted
40     Записывает в Timer значение FCallTime()
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EPCGExecutionPhase::PrepareData
43     Если (Timer.PrepareDataFrameCount == 0)
45       Записывает в Timer.PrepareDataStartTime значение InScopedCall.StartTime
48     Операция — Timer.PrepareDataFrameCount++
49     Обновляет Timer.PrepareDataTime операцией += с ThisFrameTime
50     Записывает в Timer.PrepareDataEndTime значение CurrentTime
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EPCGExecutionPhase::Execute
53     Если (Timer.ExecutionFrameCount == 0)
55       Записывает в Timer.ExecutionStartTime значение InScopedCall.StartTime
58     Обновляет Timer.ExecutionTime операцией += с ThisFrameTime
59     Операция — Timer.ExecutionFrameCount++
60     Записывает в Timer.ExecutionEndTime значение CurrentTime
62     Записывает в Timer.MaxExecutionFrameTime значение FMath::Max(Timer.MaxExecutionFrameTime, ThisFrameTime)
63     Записывает в Timer.MinExecutionFrameTime значение FMath::Min(Timer.MinExecutionFrameTime, ThisFrameTime)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EPCGExecutionPhase::PostExecute
66     Записывает в Timer.PostExecuteTime значение ThisFrameTime
68     Если (InScopedCall.Context->GetInputSettings<UPCGGraphInputOutputSettings>())
72     Иначе
74       Вызывает ensure(!Timer.OutputCPUMemorySize.IsSet() && !Timer.OutputGPUMemorySize.IsSet())
77       Объявляет — auto VisitAllData = [](const FPCGDataCollection& InCollection, TSet<const UPCGData*>& OutData) { for (const FPCGTaggedData& Data : InCollection.TaggedData) { if (Data.Data) { Data.Data->VisitDataNetwork([&OutData](const UPCGData* VisitedData) { OutData.Add(VisitedData); }); } } };
88       Объявляет — TSet<const UPCGData*> InputData;
89       Объявляет — TSet<const UPCGData*> OutputData;
90       Вызывает VisitAllData(InScopedCall.Context->InputData, InputData)
91       Вызывает VisitAllData(InScopedCall.Context->OutputData, OutputData)
93       Объявляет — TSet<const UPCGData*> NewData = OutputData.Difference(InputData);
95       Объявляет — uint64 CPUMemorySize = 0;
96       Объявляет — uint64 GPUMemorySize = 0;
98       Записывает в PCGGraphCacheHelpers::bIsGatheringCacheSize значение PCGGraphCacheHelpers::CVarEnableTLSGatherCacheSize.GetValueOnAnyThread()
99       Операция — ON_SCOPE_EXIT { PCGGraphCacheHelpers::bIsGatheringCacheSize = false; }
104       Перебор — for (const UPCGData* Data : NewData)
106         Объявляет — FResourceSizeEx ResSize = FResourceSizeEx(EResourceSizeMode::Exclusive);
107         Вызывает const_cast<UPCGData*>(Data)->GetResourceSizeEx(ResSize)
108         Обновляет CPUMemorySize операцией += с ResSize.GetDedicatedSystemMemoryBytes()
109         Обновляет GPUMemorySize операцией += с ResSize.GetDedicatedVideoMemoryBytes()
111       Записывает в Timer.OutputCPUMemorySize значение CPUMemorySize
112       Записывает в Timer.OutputGPUMemorySize значение GPUMemorySize
115     Выходит из ближайшего цикла или switch — break;
118 Ветка препроцессора — #if WITH_EDITOR
119   Объявляет — PCG::TScopeLock ScopedLock(Lock);
120   Если (!InScopedCall.CapturedMessages.IsEmpty())
122     Объявляет — TArray<FCapturedMessage>& InstanceMessages = CapturedMessages.FindOrAdd(InScopedCall.Context->Node);
123     Вызывает InstanceMessages.Append(std::move(InScopedCall.CapturedMessages))
```

<a id="sym-573044"></a>

## PCGUtils::FExtraCapture::Update::__anonb2f350f50102

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 78 · function

```
PCGUtils::FExtraCapture::Update::__anonb2f350f50102(const FPCGDataCollection& InCollection, TSet<const UPCGData*>& OutData)
```

Лямбда AST · строки 78–86

```
77 Захват лямбды — []
79 Перебор — for (const FPCGTaggedData& Data : InCollection.TaggedData)
81   Если (Data.Data)
83     Вызывает Data.Data->VisitDataNetwork([&OutData](const UPCGData* VisitedData) { OutData.Add(VisitedData); })
```

<a id="sym-573045"></a>

## PCGUtils::FExtraCapture::Update::__anonb2f350f50102::__anonb2f350f50202

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 83 · function

```
PCGUtils::FExtraCapture::Update::__anonb2f350f50102::__anonb2f350f50202(const UPCGData* VisitedData)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [&OutData]
83 Вызывает OutData.Add(VisitedData)
```

<a id="sym-573046"></a>

## PCGUtils::FExtraCapture::ResetCapturedMessages

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 130 · function

```
void PCGUtils::FExtraCapture::ResetCapturedMessages()
```

Передаёт управление CapturedMessages.Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 130–133

```
132 Вызывает CapturedMessages.Empty()
```

<a id="sym-573047"></a>

## PCGUtils::BuildTreeInfo

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 137 · function

```
void PCGUtils::BuildTreeInfo(FCallTreeInfo & Info,const TMap<const UPCGNode *,const UPCGGraph * > & SubgraphNodeToGraphMap)
```

AST · строки 137–179

```
139 Если (const UPCGGraph* const* Subgraph = SubgraphNodeToGraphMap.Find(Info.Node))
141   Вызывает check(*Subgraph)
143   Записывает в Info.Name значение FName::NameToDisplayString((*Subgraph)->GetName(), /*bIsBool=*/false)
146 Если (!Info.Children.IsEmpty())
148   Записывает в Info.NumberOfTasks значение 0
151 Перебор — for (FCallTreeInfo& Child : Info.Children)
153   Вызывает BuildTreeInfo(Child, SubgraphNodeToGraphMap)
155   Обновляет Info.CallTime.PrepareDataTime операцией += с Child.CallTime.PrepareDataTime
156   Обновляет Info.CallTime.ExecutionTime операцией += с Child.CallTime.ExecutionTime
157   Обновляет Info.CallTime.PostExecuteTime операцией += с Child.CallTime.PostExecuteTime
159   Записывает в Info.CallTime.PrepareDataStartTime значение FMath::Min(Info.CallTime.PrepareDataStartTime, Child.CallTime.PrepareDataStartTime)
160   Записывает в Info.CallTime.PrepareDataEndTime значение FMath::Max(Info.CallTime.PrepareDataEndTime, Child.CallTime.PrepareDataEndTime)
161   Записывает в Info.CallTime.ExecutionStartTime значение FMath::Min(Info.CallTime.ExecutionStartTime, Child.CallTime.ExecutionStartTime)
162   Записывает в Info.CallTime.ExecutionEndTime значение FMath::Max(Info.CallTime.ExecutionEndTime, Child.CallTime.ExecutionEndTime)
164   Записывает в Info.CallTime.MinExecutionFrameTime значение FMath::Min(Info.CallTime.MinExecutionFrameTime, Child.CallTime.MinExecutionFrameTime)
165   Записывает в Info.CallTime.MaxExecutionFrameTime значение FMath::Max(Info.CallTime.MaxExecutionFrameTime, Child.CallTime.MaxExecutionFrameTime)
167   Если (Child.CallTime.OutputCPUMemorySize.IsSet())
169     Записывает в Info.CallTime.OutputCPUMemorySize значение Info.CallTime.OutputCPUMemorySize.Get(0) + Child.CallTime.OutputCPUMemorySize.GetValue()
172   Если (Child.CallTime.OutputGPUMemorySize.IsSet())
174     Записывает в Info.CallTime.OutputGPUMemorySize значение Info.CallTime.OutputGPUMemorySize.Get(0) + Child.CallTime.OutputGPUMemorySize.GetValue()
177   Обновляет Info.NumberOfTasks операцией += с Child.NumberOfTasks
```

<a id="sym-573048"></a>

## PCGUtils::FExtraCapture::CalculateCallTreeInfo

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 182 · function

```
PCGUtils::FCallTreeInfo PCGUtils::FExtraCapture::CalculateCallTreeInfo(const IPCGGraphExecutionSource * ExecutionSource,const FPCGStack & RootStack) const
```

Границы Ctags · строки 182–296

```
184 Объявляет — FCallTreeInfo RootInfo;
187 Объявляет — TMap<TObjectKey<const UPCGNode>, TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>> NodeToStacksInWhichNodeExecuted = ExecutionSource->GetExecutionState().GetInspection().GetExecutedNodeStacks();
189 Объявляет — TArray<const UPCGNode*> NodePath;
190 Объявляет — TArray<int32> NodePathLoop;
191 Объявляет — TMap<const UPCGNode*, const UPCGGraph*> SubgraphToGraphMap;
193 Объявляет — auto GetNodePath = [&NodePath, &NodePathLoop, &RootStack](const FPCGStack& Stack) { NodePath.Reset(); NodePathLoop.Reset(); if (!Stack.BeginsWith(RootStack)) { return false; } const TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFrames(); for(int StackFrameIndex = RootStack.GetStackFrames().Num(); StackFrameIndex < StackFrames.Num(); ++StackFrameIndex) { const FPCGStackFrame& StackFrame = StackFrames[StackFrameIndex]; if (const UPCGNode* Node = StackFrame.GetObject_GameThread<UPCGNode>()) { NodePath.Add(Node); NodePathLoop.Add(-1); } else if (StackFrame.LoopIndex != INDEX_NONE) { NodePath.Add(nullptr); NodePathLoop.Add(StackFrame.LoopIndex); } } return true; };
223 Объявляет — auto GetCallInfo = [&NodePath, &NodePathLoop, &RootInfo]() { FCallTreeInfo* Current = &RootInfo; int NodeDepth = 0; while (NodeDepth < NodePath.Num()) { const UPCGNode* NodeToFind = NodePath[NodeDepth]; const int32 LoopToFind = NodePathLoop[NodeDepth]; ++NodeDepth; bool bFound = false; for (FCallTreeInfo& Child : Current->Children) { if((NodeToFind != nullptr && Child.Node == NodeToFind) || (LoopToFind != INDEX_NONE && Child.Node == nullptr && Child.LoopIndex == LoopToFind)) { bFound = true; Current = &Child; break; } } if (!bFound) { FCallTreeInfo& Child = Current->Children.Emplace_GetRef(); Child.Node = NodeToFind; Child.LoopIndex = LoopToFind; Current = &Child; } } return Current; };
258 Перебор — for (const auto& NodeToStacks : NodeToStacksInWhichNodeExecuted)
260   Объявляет — const UPCGNode* Node = NodeToStacks.Key.ResolveObjectPtr();
261   Объявляет — const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>& NodeExecutions = NodeToStacks.Value;
263   Перебор — for(const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& NodeExecution : NodeExecutions)
265     Объявляет — const FPCGStack& Stack = NodeExecution.Stack;
267     Если (!GetNodePath(Stack))
269       Переходит к следующей итерации — continue;
273     Объявляет — const UPCGNode* ParentNode = NodePath.IsEmpty() ? nullptr : ((NodePathLoop.Last() != INDEX_NONE && NodePath.Num() > 1) ? NodePath.Last(1) : NodePath.Last());
274     Если (const UPCGSubgraphNode* SubgraphNode = Cast<UPCGSubgraphNode>(ParentNode))
276       Объявляет — const UPCGGraph* CurrentGraph = Stack.GetGraphForCurrentFrame();
277       Если (CurrentGraph && !SubgraphToGraphMap.Contains(SubgraphNode))
279         Вызывает SubgraphToGraphMap.Add(SubgraphNode, CurrentGraph)
284     Вызывает NodePath.Add(Node)
285     Вызывает NodePathLoop.Add(INDEX_NONE)
287     Объявляет — FCallTreeInfo* Info = GetCallInfo();
289     Вызывает check(Info)
290     Записывает в Info->CallTime значение NodeExecution.Timer
294 Вызывает PCGUtils::BuildTreeInfo(RootInfo, SubgraphToGraphMap)
295 Возвращает RootInfo
```

<a id="sym-573049"></a>

## PCGUtils::FExtraCapture::CalculateCallTreeInfo::__anonb2f350f50302

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 194 · function

```
PCGUtils::FExtraCapture::CalculateCallTreeInfo::__anonb2f350f50302(const FPCGStack& Stack)
```

Лямбда AST · строки 194–221

```
193 Захват лямбды — [&NodePath, &NodePathLoop, &RootStack]
195 Вызывает NodePath.Reset()
196 Вызывает NodePathLoop.Reset()
198 Если (!Stack.BeginsWith(RootStack))
200   Возвращает false
203 Объявляет — const TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFrames();
204 Цикл — for(int StackFrameIndex = RootStack.GetStackFrames().Num(); StackFrameIndex < StackFrames.Num(); ++StackFrameIndex)
206   Объявляет — const FPCGStackFrame& StackFrame = StackFrames[StackFrameIndex];
208   Если (const UPCGNode* Node = StackFrame.GetObject_GameThread<UPCGNode>())
210     Вызывает NodePath.Add(Node)
211     Вызывает NodePathLoop.Add(-1)
213   Иначе
213     Если (StackFrame.LoopIndex != INDEX_NONE)
215       Вызывает NodePath.Add(nullptr)
216       Вызывает NodePathLoop.Add(StackFrame.LoopIndex)
220 Возвращает true
```

<a id="sym-573050"></a>

## PCGUtils::FExtraCapture::CalculateCallTreeInfo::__anonb2f350f50402

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 224 · function

```
PCGUtils::FExtraCapture::CalculateCallTreeInfo::__anonb2f350f50402()
```

Лямбда AST · строки 224–256

```
223 Захват лямбды — [&NodePath, &NodePathLoop, &RootInfo]
225 Объявляет — FCallTreeInfo* Current = &RootInfo;
227 Объявляет — int NodeDepth = 0;
228 Цикл с условием — while (NodeDepth < NodePath.Num())
230   Объявляет — const UPCGNode* NodeToFind = NodePath[NodeDepth];
231   Объявляет — const int32 LoopToFind = NodePathLoop[NodeDepth];
232   Операция — ++NodeDepth
234   Объявляет — bool bFound = false;
235   Перебор — for (FCallTreeInfo& Child : Current->Children)
237     Если ((NodeToFind != nullptr && Child.Node == NodeToFind) || (LoopToFind != INDEX_NONE && Child.Node == nullptr && Child.LoopIndex == LoopToFind))
240       Записывает в bFound значение true
241       Записывает в Current значение &Child
242       Выходит из ближайшего цикла или switch — break;
246   Если (!bFound)
248     Объявляет — FCallTreeInfo& Child = Current->Children.Emplace_GetRef();
249     Записывает в Child.Node значение NodeToFind
250     Записывает в Child.LoopIndex значение LoopToFind
251     Записывает в Current значение &Child
255 Возвращает Current
```

<a id="sym-573051"></a>

## PCGUtils::FScopedCall::FScopedCall

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 300 · function

```
PCGUtils::FScopedCall::FScopedCall(const IPCGElement * InOwner,FPCGContext * InContext,FScopedCallOutputDevice & InOutputDevice)
```

Границы Ctags · строки 300–311

```
306 Записывает в StartTime значение FPlatformTime::Seconds()
307 Ветка препроцессора — #if WITH_EDITOR
308   Вызывает check(!OutputDevice.ScopedCall)
309   Записывает в OutputDevice.ScopedCall значение this
```

<a id="sym-573052"></a>

## PCGUtils::FScopedCall::~FScopedCall

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 313 · function

```
PCGUtils::FScopedCall::~FScopedCall()
```

Границы Ctags · строки 313–323

```
315 Если (Context && Context->ExecutionSource.IsValid())
317   Вызывает Context->ExecutionSource->GetExecutionState().GetExtraCapture().Update(*this)
320 Ветка препроцессора — #if WITH_EDITOR
321   Записывает в OutputDevice.ScopedCall значение nullptr
```

<a id="sym-573053"></a>

## PCGUtils::FScopedCallOutputDevice::FScopedCallOutputDevice

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 327 · function

```
PCGUtils::FScopedCallOutputDevice::FScopedCallOutputDevice()
```

Передаёт управление GLog->AddOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 327–331

```
330 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-573054"></a>

## PCGUtils::FScopedCallOutputDevice::~FScopedCallOutputDevice

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 333 · function

```
PCGUtils::FScopedCallOutputDevice::~FScopedCallOutputDevice()
```

Передаёт управление GLog->RemoveOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 333–336

```
335 Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-573055"></a>

## PCGUtils::FScopedCallOutputDevice::Serialize

Plugins/PCG/Source/PCG/Private/Utils/PCGExtraCapture.cpp, строка 338 · function

```
void PCGUtils::FScopedCallOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Границы Ctags · строки 338–356

```
343 Если (Verbosity > ELogVerbosity::Warning || FPlatformTLS::GetCurrentThreadId() != ThreadID)
346   Завершает вызов без значения
350 Объявляет — static volatile int32 MessageCounter = 0;
352 Если (ScopedCall)
354   Вызывает ScopedCall->CapturedMessages.Add(PCGUtils::FCapturedMessage{ MessageCounter++, Category, V, Verbosity })
```

<a id="sym-573056"></a>

## PCGGeneratedResourcesLogging::LogEnabled

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 27 · function

```
bool PCGGeneratedResourcesLogging::LogEnabled()
```

AST · строки 27–34

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Возвращает CVarGenResourcesLoggingEnable.GetValueOnAnyThread()
31   Ветка препроцессора — #else
32     Возвращает false
```

<a id="sym-573057"></a>

## PCGGeneratedResourcesLogging::GetExecutionSourceString

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 37 · function

```
FString PCGGeneratedResourcesLogging::GetExecutionSourceString(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 37–40

```
39 Возвращает InExecutionSource ? InExecutionSource->GetExecutionState().GetDebugName() : TEXT("MISSINGEXECUTIONSOURCE")
```

<a id="sym-573058"></a>

## PCGGeneratedResourcesLogging::GetExecutionSourceGraphString

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 42 · function

```
FString PCGGeneratedResourcesLogging::GetExecutionSourceGraphString(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 42–45

```
44 Возвращает InExecutionSource && InExecutionSource->GetExecutionState().GetGraph() ? *InExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH")
```

<a id="sym-573059"></a>

## PCGGeneratedResourcesLogging::LogResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 49 · function

```
void PCGGeneratedResourcesLogging::LogResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * InResource)
```

AST · строки 49–116

```
51 Если (const UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(InResource))
53   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls]         Managed actors (%d):", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), ManagedActors->GetConstGeneratedActors().Num())
58   Объявляет — const int32 MaxPrint = CVarGenResourcesLoggingMaxPrintCount.GetValueOnAnyThread();
59   Объявляет — int32 Count = 0;
60   Перебор — for (const TSoftObjectPtr<AActor>& Actor : ManagedActors->GetConstGeneratedActors())
62     Если (Count++ >= MaxPrint)
64       Выходит из ближайшего цикла или switch — break;
67     Если (Actor.Get())
69       Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls]                 |- '%ls' (%d/%d)", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), *Actor->GetFName().ToString(), Count, ManagedActors->GetConstGeneratedActors().Num())
76     Иначе
78       Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls]                 |- NULL (%d/%d)", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), Count, ManagedActors->GetConstGeneratedActors().Num())
85 Иначе
85   Если (const UPCGManagedComponent* ManagedComponent = Cast<UPCGManagedComponent>(InResource))
87     Если (ManagedComponent->GeneratedComponent)
89       Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls]         Managed component: '%ls'", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), *ManagedComponent->GeneratedComponent->GetReadableName())
94     Иначе
96       Вызывает UE_LOGF(LogPCG, Warning, "[PCGMANAGEDRESOURCES] [%ls/%ls]         NULL managed component or no owner", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
101   Иначе
103     Если (InResource)
105       Вызывает UE_LOGF(LogPCG, Warning, "[PCGMANAGEDRESOURCES] [%ls/%ls]         Unidentified managed resource", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
109     Иначе
111       Вызывает UE_LOGF(LogPCG, Warning, "[PCGMANAGEDRESOURCES] [%ls/%ls]         NULL unidentified resource", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
```

<a id="sym-573060"></a>

## PCGGeneratedResourcesLogging::LogResources

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 118 · function

```
void PCGGeneratedResourcesLogging::LogResources(const IPCGGraphExecutionSource * InComponent,const TArray<UPCGManagedResource * > & Resources)
```

AST · строки 118–124

```
120 Перебор — for (UPCGManagedResource* Resource : Resources)
122   Вызывает LogResource(InComponent, Resource)
```

<a id="sym-573061"></a>

## PCGGeneratedResourcesLogging::LogAddToManagedResources

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 127 · function

```
void PCGGeneratedResourcesLogging::LogAddToManagedResources(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * InResource)
```

AST · строки 127–141

```
129 Ветка препроцессора — #if WITH_EDITOR
130   Если (!LogEnabled())
132     Завершает вызов без значения
135   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] AddToManagedResources:", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
139   Вызывает LogResource(InExecutionSource, InResource)
```

<a id="sym-573062"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocal

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 143 · function

```
void PCGGeneratedResourcesLogging::LogCleanupLocal(const IPCGGraphExecutionSource * InExecutionSource,bool bReleaseManagedResources)
```

AST · строки 143–157

```
145 Ветка препроцессора — #if WITH_EDITOR
146   Если (!LogEnabled())
148     Завершает вызов без значения
151   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES]")
152   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupLocal, bReleaseManagedResources: %d", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), bReleaseManagedResources)
```

<a id="sym-573063"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocalImmediate

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 159 · function

```
void PCGGeneratedResourcesLogging::LogCleanupLocalImmediate(const IPCGGraphExecutionSource * InExecutionSource,bool bHardRelease,const TArray<UPCGManagedResource * > & GeneratedResources)
```

AST · строки 159–176

```
161 Ветка препроцессора — #if WITH_EDITOR
162   Если (!LogEnabled())
164     Завершает вызов без значения
167   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES]")
168   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupLocalImmediate BEGIN, bHardRelease: %d, GeneratedResources.Num() = %d", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), bHardRelease, GeneratedResources.Num())
174   Вызывает LogResources(InExecutionSource, GeneratedResources)
```

<a id="sym-573064"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocalImmediateResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 178 · function

```
void PCGGeneratedResourcesLogging::LogCleanupLocalImmediateResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * Resource)
```

AST · строки 178–192

```
180 Ветка препроцессора — #if WITH_EDITOR
181   Если (!LogEnabled())
183     Завершает вызов без значения
186   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupLocalImmediate:", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
190   Вызывает LogResource(InExecutionSource, Resource)
```

<a id="sym-573065"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocalImmediateFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 194 · function

```
void PCGGeneratedResourcesLogging::LogCleanupLocalImmediateFinished(const IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & GeneratedResources)
```

AST · строки 194–209

```
196 Ветка препроцессора — #if WITH_EDITOR
197   Если (!LogEnabled())
199     Завершает вызов без значения
202   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupLocalImmediate FINISHED, Final GeneratedResources (%d):", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), GeneratedResources.Num())
207   Вызывает LogResources(InExecutionSource, GeneratedResources)
```

<a id="sym-573066"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTask

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 211 · function

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTask(const IPCGGraphExecutionSource * InExecutionSource,bool bReleaseManagedResources)
```

AST · строки 211–224

```
213 Ветка препроцессора — #if WITH_EDITOR
214   Если (!LogEnabled())
216     Завершает вызов без значения
219   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CreateCleanupTask, bReleaseManagedResources: %d", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), bReleaseManagedResources)
```

<a id="sym-573067"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTaskResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 226 · function

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTaskResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * Resource)
```

AST · строки 226–240

```
228 Ветка препроцессора — #if WITH_EDITOR
229   Если (!LogEnabled())
231     Завершает вызов без значения
234   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CreateCleanupTask::CleanupTask:", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
238   Вызывает LogResource(InExecutionSource, Resource)
```

<a id="sym-573068"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 242 · function

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished(const IPCGGraphExecutionSource * InExecutionSource,const TArray<TObjectPtr<UPCGManagedResource>> * InGeneratedResources)
```

AST · строки 242–255

```
244 Ветка препроцессора — #if WITH_EDITOR
245   Если (!LogEnabled())
247     Завершает вызов без значения
250   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CreateCleanupTask::CleanupTask FINISHED, GeneratedResources.Num() = %d", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), InGeneratedResources ? InGeneratedResources->Num() : -1)
```

<a id="sym-573069"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 257 · function

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished(const TArray<UPCGManagedResource * > * InGeneratedResources)
```

AST · строки 257–268

```
259 Ветка препроцессора — #if WITH_EDITOR
260   Если (!LogEnabled())
262     Завершает вызов без значения
265   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] CreateCleanupTask::CleanupTask FINISHED, GeneratedResources.Num() = %d", InGeneratedResources ? InGeneratedResources->Num() : -1)
```

<a id="sym-573070"></a>

## PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResources

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 270 · function

```
void PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResources(const IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & GeneratedResources)
```

AST · строки 270–283

```
272 Ветка препроцессора — #if WITH_EDITOR
273   Если (!LogEnabled())
275     Завершает вызов без значения
278   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupUnusedManagedResources BEGIN, GeneratedResources.Num() = %d", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource), GeneratedResources.Num())
```

<a id="sym-573071"></a>

## PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 285 · function

```
void PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * InResource)
```

AST · строки 285–299

```
287 Ветка препроцессора — #if WITH_EDITOR
288   Если (!LogEnabled())
290     Завершает вызов без значения
293   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupUnusedManagedResources:", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
297   Вызывает LogResource(InExecutionSource, InResource)
```

<a id="sym-573072"></a>

## PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 301 · function

```
void PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesFinished(const IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & GeneratedResources)
```

AST · строки 301–315

```
303 Ветка препроцессора — #if WITH_EDITOR
304   Если (!LogEnabled())
306     Завершает вызов без значения
309   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] CleanupUnusedManagedResources, FINISHED:", *GetExecutionSourceString(InExecutionSource), *GetExecutionSourceGraphString(InExecutionSource))
313   Вызывает LogResources(InExecutionSource, GeneratedResources)
```

<a id="sym-573073"></a>

## PCGGeneratedResourcesLogging::LogManagedResourceSoftRelease

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 317 · function

```
void PCGGeneratedResourcesLogging::LogManagedResourceSoftRelease(UPCGManagedResource * InResource)
```

AST · строки 317–333

```
319 Ветка препроцессора — #if WITH_EDITOR
320   Если (!LogEnabled())
322     Завершает вызов без значения
325   Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InResource ? InResource->GetImplementingOuter<IPCGGraphExecutionSource>() : nullptr;
327   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] UPCGManagedResource::Release, SOFT release:", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource))
331   Вызывает LogResource(ExecutionSource, InResource)
```

<a id="sym-573074"></a>

## PCGGeneratedResourcesLogging::LogManagedResourceHardRelease

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 335 · function

```
void PCGGeneratedResourcesLogging::LogManagedResourceHardRelease(UPCGManagedResource * InResource)
```

AST · строки 335–351

```
337 Ветка препроцессора — #if WITH_EDITOR
338   Если (!LogEnabled())
340     Завершает вызов без значения
343   Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InResource ? InResource->GetImplementingOuter<IPCGGraphExecutionSource>() : nullptr;
345   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] UPCGManagedResource::Release, HARD release:", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource))
349   Вызывает LogResource(ExecutionSource, InResource)
```

<a id="sym-573075"></a>

## PCGGeneratedResourcesLogging::LogManagedActorsRelease

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 353 · function

```
void PCGGeneratedResourcesLogging::LogManagedActorsRelease(const UPCGManagedResource * InResource,const TArray<TSoftObjectPtr<AActor>> & ActorsToDelete,bool bHardRelease,bool bOnlyMarkedForCleanup)
```

AST · строки 353–400

```
355 Ветка препроцессора — #if WITH_EDITOR
356   Если (!LogEnabled())
358     Завершает вызов без значения
361   Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InResource ? InResource->GetImplementingOuter<IPCGGraphExecutionSource>() : nullptr;
362   Объявляет — const bool bMarkedTransientOnLoad = InResource && InResource->IsMarkedTransientOnLoad();
364   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] UPCGManagedActors::Release, %ls release, bMarkedTransientOnLoad: %d, bOnlyMarkedForCleanup: %d, actor count %d scheduled for delete", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource), bHardRelease ? TEXT("HARD") : TEXT("SOFT"), bMarkedTransientOnLoad, bOnlyMarkedForCleanup, ActorsToDelete.Num())
372   Объявляет — const uint32 MaxPrint = 3;
373   Объявляет — uint32 Count = 0;
374   Перебор — for (const TSoftObjectPtr<AActor>& ActorToDelete : ActorsToDelete)
376     Если (Count++ >= MaxPrint)
378       Выходит из ближайшего цикла или switch — break;
381     Если (ActorToDelete)
383       Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls]                 |- '%ls' (%d/%d)", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource), *ActorToDelete->GetFName().ToString(), Count, ActorsToDelete.Num())
390     Иначе
392       Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls]                 |- NULL (%d/%d)", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource), Count, ActorsToDelete.Num())
```

<a id="sym-573076"></a>

## PCGGeneratedResourcesLogging::LogManagedComponentHidden

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 402 · function

```
void PCGGeneratedResourcesLogging::LogManagedComponentHidden(UPCGManagedResource * InResource)
```

AST · строки 402–418

```
404 Ветка препроцессора — #if WITH_EDITOR
405   Если (!LogEnabled())
407     Завершает вызов без значения
410   Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InResource ? InResource->GetImplementingOuter<IPCGGraphExecutionSource>() : nullptr;
412   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] UPCGManagedComponent::Release, hidden, component:", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource))
416   Вызывает LogResource(ExecutionSource, InResource)
```

<a id="sym-573077"></a>

## PCGGeneratedResourcesLogging::LogManagedComponentDeleteNull

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.cpp, строка 420 · function

```
void PCGGeneratedResourcesLogging::LogManagedComponentDeleteNull(UPCGManagedResource * InResource)
```

AST · строки 420–434

```
422 Ветка препроцессора — #if WITH_EDITOR
423   Если (!LogEnabled())
425     Завершает вызов без значения
428   Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InResource ? InResource->GetImplementingOuter<IPCGGraphExecutionSource>() : nullptr;
430   Вызывает UE_LOGF(LogPCG, Log, "[PCGMANAGEDRESOURCES] [%ls/%ls] UPCGManagedComponent::Release, delete null component", *GetExecutionSourceString(ExecutionSource), *GetExecutionSourceGraphString(ExecutionSource))
```

<a id="sym-573078"></a>

## PCGGeneratedResourcesLogging::LogAddToManagedResources

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 16 · prototype

```
void PCGGeneratedResourcesLogging::LogAddToManagedResources(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573061)

<a id="sym-573079"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocal

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 18 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupLocal(const IPCGGraphExecutionSource * InExecutionSource,bool bRemoveComponents)
```

[Разбор связанной реализации](symbols-0574.md#sym-573062)

<a id="sym-573080"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocalImmediate

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 20 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupLocalImmediate(const IPCGGraphExecutionSource * InExecutionSource,bool bHardRelease,const TArray<UPCGManagedResource * > & GeneratedResources)
```

[Разбор связанной реализации](symbols-0574.md#sym-573063)

<a id="sym-573081"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocalImmediateResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 21 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupLocalImmediateResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573064)

<a id="sym-573082"></a>

## PCGGeneratedResourcesLogging::LogCleanupLocalImmediateFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 22 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupLocalImmediateFinished(const IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & GeneratedResources)
```

[Разбор связанной реализации](symbols-0574.md#sym-573065)

<a id="sym-573083"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTask

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 24 · prototype

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTask(const IPCGGraphExecutionSource * InExecutionSource,bool bRemoveComponents)
```

[Разбор связанной реализации](symbols-0574.md#sym-573066)

<a id="sym-573084"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTaskResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 25 · prototype

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTaskResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573067)

<a id="sym-573085"></a>

## PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 26 · prototype

```
void PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished(const IPCGGraphExecutionSource * InExecutionSource,const TArray<TObjectPtr<UPCGManagedResource>> * InGeneratedResources)
```

[Разбор связанной реализации](symbols-0574.md#sym-573068)

<a id="sym-573086"></a>

## PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResources

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 28 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResources(const IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & GeneratedResources)
```

[Разбор связанной реализации](symbols-0574.md#sym-573070)

<a id="sym-573087"></a>

## PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesResource

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 29 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesResource(const IPCGGraphExecutionSource * InExecutionSource,UPCGManagedResource * Resource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573071)

<a id="sym-573088"></a>

## PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 30 · prototype

```
void PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesFinished(const IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & GeneratedResources)
```

[Разбор связанной реализации](symbols-0574.md#sym-573072)

<a id="sym-573089"></a>

## PCGGeneratedResourcesLogging::LogManagedActorsRelease

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 32 · prototype

```
void PCGGeneratedResourcesLogging::LogManagedActorsRelease(const UPCGManagedResource * InResource,const TArray<TSoftObjectPtr<AActor>> & ActorsToDelete,bool bHardRelease,bool bOnlyMarkedForCleanup)
```

[Разбор связанной реализации](symbols-0574.md#sym-573075)

<a id="sym-573090"></a>

## PCGGeneratedResourcesLogging::LogManagedResourceSoftRelease

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 34 · prototype

```
void PCGGeneratedResourcesLogging::LogManagedResourceSoftRelease(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573073)

<a id="sym-573091"></a>

## PCGGeneratedResourcesLogging::LogManagedResourceHardRelease

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 35 · prototype

```
void PCGGeneratedResourcesLogging::LogManagedResourceHardRelease(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573074)

<a id="sym-573092"></a>

## PCGGeneratedResourcesLogging::LogManagedComponentHidden

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 36 · prototype

```
void PCGGeneratedResourcesLogging::LogManagedComponentHidden(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573076)

<a id="sym-573093"></a>

## PCGGeneratedResourcesLogging::LogManagedComponentDeleteNull

Plugins/PCG/Source/PCG/Private/Utils/PCGGeneratedResourcesLogging.h, строка 37 · prototype

```
void PCGGeneratedResourcesLogging::LogManagedComponentDeleteNull(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573077)

<a id="sym-573094"></a>

## PCGGraphExecutionLogging::LogEnabled

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 29 · function

```
bool PCGGraphExecutionLogging::LogEnabled()
```

AST · строки 29–36

```
31 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
32   Возвращает CVarGraphExecutionLoggingEnable.GetValueOnAnyThread()
33   Ветка препроцессора — #else
34     Возвращает false
```

<a id="sym-573095"></a>

## PCGGraphExecutionLogging::CullingLogEnabled

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 38 · function

```
bool PCGGraphExecutionLogging::CullingLogEnabled()
```

AST · строки 38–45

```
40 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
41   Возвращает CVarGraphExecutionCullingLoggingEnable.GetValueOnAnyThread()
42   Ветка препроцессора — #else
43     Возвращает false
```

<a id="sym-573096"></a>

## PCGGraphExecutionLogging::LogGraphTask

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 47 · function

```
void PCGGraphExecutionLogging::LogGraphTask(FPCGTaskId TaskId,const FPCGGraphTask & Task,const TSet<FPCGTaskId> * SuccessorIds)
```

AST с фрагментами · строки 47–104

```
49 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
50   Если (!LogEnabled())
52     Завершает вызов без значения
55   Объявляет — auto GenerateInputsString = [](const TArray<FPCGGraphTaskInput>& Inputs) { FString InputString; bool bFirstInput = true; for (const FPCGGraphTaskInput& Input : Inputs) { if (!bFirstInput) { InputString += TEXT(","); } bFirstInput = false; InputString += FString::Printf( TEXT("%" UINT64_FMT "->'%s'"), Input.TaskId, Input.DownstreamPin.IsSet() ? *Input.DownstreamPin.GetValue().Label.ToString() : TEXT("NoPin")); } return InputString; };
77   Объявляет — FString SuccessorsString;
78   Если (SuccessorIds)
80     Объявляет — bool bFirstSuccessor = true;
81     Перебор — for (const FPCGTaskId& SuccessorId : *SuccessorIds)
83       Обновляет SuccessorsString операцией += с bFirstSuccessor ? FString::Printf(TEXT("%" UINT64_FMT), SuccessorId) : FString::Printf(TEXT(",%" UINT64_FMT), SuccessorId)
84       Записывает в bFirstSuccessor значение false
88   Фрагмент с неоднозначным синтаксисом — const FString PinDependencyString =
89   Ветка препроцессора — #if WITH_EDITOR
90     Вызывает Task.PinDependency.ToString()
91     Ветка препроцессора — #else
92       Вызывает TEXT("MISSINGPINDEPS")
95   Вызывает UE_LOGF(LogPCG, Log, "\t\tID: %llu\tParent: %llu\tNode: %ls\tInputs: %ls\tPinDeps: %ls\tSuccessors: %ls", TaskId, Task.ParentId != InvalidPCGTaskId ? Task.ParentId : 0, Task.Node ? (*Task.Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString()) : TEXT("NULL"), *GenerateInputsString(Task.Inputs), *PinDependencyString, *SuccessorsString )
```

<a id="sym-573097"></a>

## PCGGraphExecutionLogging::LogGraphTask::__anon8c4908aa0102

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 56 · function

```
PCGGraphExecutionLogging::LogGraphTask::__anon8c4908aa0102(const TArray<FPCGGraphTaskInput>& Inputs)
```

Лямбда AST с фрагментами · строки 56–75

```
55 Захват лямбды — []
57 Объявляет — FString InputString;
58 Объявляет — bool bFirstInput = true;
60 Перебор — for (const FPCGGraphTaskInput& Input : Inputs)
62   Если (!bFirstInput)
64     Обновляет InputString операцией += с TEXT(",")
66   Записывает в bFirstInput значение false
68   Обновляет InputString операцией += с FString::Printf( TEXT("%" UINT64_FMT "->'%s'"), Input.TaskId, Input.DownstreamPin.IsSet() ? *Input.DownstreamPin.GetValue().Label.ToString() : TEXT("NoPin"))
74 Возвращает InputString
```

<a id="sym-573098"></a>

## PCGGraphExecutionLogging::LogGraphTasks

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 106 · function

```
void PCGGraphExecutionLogging::LogGraphTasks(const TMap<FPCGTaskId,FPCGGraphTask> & Tasks,const TMap<FPCGTaskId,TSet<FPCGTaskId>> * TaskSuccessors)
```

AST · строки 106–119

```
108 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
109   Если (!LogEnabled())
111     Завершает вызов без значения
114   Перебор — for (const TPair<FPCGTaskId, FPCGGraphTask>& TaskIdAndTask : Tasks)
116     Вызывает PCGGraphExecutionLogging::LogGraphTask(TaskIdAndTask.Key, TaskIdAndTask.Value, TaskSuccessors ? TaskSuccessors->Find(TaskIdAndTask.Value.NodeId) : nullptr)
```

<a id="sym-573099"></a>

## PCGGraphExecutionLogging::LogGraphTasks

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 121 · function

```
void PCGGraphExecutionLogging::LogGraphTasks(const TArray<FPCGGraphTask> & Tasks)
```

AST · строки 121–134

```
123 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
124   Если (!LogEnabled())
126     Завершает вызов без значения
129   Перебор — for (const FPCGGraphTask& Task : Tasks)
131     Вызывает LogGraphTask(Task.NodeId, Task)
```

<a id="sym-573100"></a>

## PCGGraphExecutionLogging::LogGraphSchedule

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 136 · function

```
void PCGGraphExecutionLogging::LogGraphSchedule(const IPCGGraphExecutionSource * InExecutionSource,const UPCGGraph * InScheduledGraph)
```

AST · строки 136–149

```
138 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
139   Если (!LogEnabled() && !IsRunningCommandlet())
141     Завершает вызов без значения
144   Вызывает UE_LOGF(LogPCG, Display, "[%ls/%ls] --- SCHEDULE GRAPH %ls ---", *PCGLog::GetExecutionSourceName(InExecutionSource), (InExecutionSource && InExecutionSource->GetExecutionState().GetGraph()) ? *InExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"), InScheduledGraph ? *InScheduledGraph->GetName() : TEXT("MISSINGGRAPH)"))
```

<a id="sym-573101"></a>

## PCGGraphExecutionLogging::LogGraphScheduleDependency

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 151 · function

```
void PCGGraphExecutionLogging::LogGraphScheduleDependency(const IPCGGraphExecutionSource * InExecutionSource,const FPCGStack * InFromStack)
```

AST · строки 151–170

```
153 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
154   Если (!LogEnabled() && !IsRunningCommandlet())
156     Завершает вызов без значения
159   Объявляет — FString FromStackString;
160   Если (InFromStack)
162     Вызывает InFromStack->CreateStackFramePath(FromStackString)
165   Вызывает UE_LOGF(LogPCG, Display, "[%ls/%ls] --- SCHEDULE GRAPH FOR DEPENDENCY, from stack: %ls", *PCGLog::GetExecutionSourceName(InExecutionSource), (InExecutionSource && InExecutionSource->GetExecutionState().GetGraph()) ? *InExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"), *FromStackString)
```

<a id="sym-573102"></a>

## PCGGraphExecutionLogging::LogGraphScheduleDependencyFailed

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 172 · function

```
void PCGGraphExecutionLogging::LogGraphScheduleDependencyFailed(const IPCGGraphExecutionSource * InExecutionSource,const FPCGStack * InFromStack)
```

AST · строки 172–191

```
174 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
175   Если (!LogEnabled() && !IsRunningCommandlet())
177     Завершает вызов без значения
180   Объявляет — FString FromStackString;
181   Если (InFromStack)
183     Вызывает InFromStack->CreateStackFramePath(FromStackString)
186   Вызывает UE_LOGF(LogPCG, Warning, "[%ls/%ls] Failed to schedule dependency, from stack: %ls", *PCGLog::GetExecutionSourceName(InExecutionSource), (InExecutionSource && InExecutionSource->GetExecutionState().GetGraph()) ? *InExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"), *FromStackString)
```

<a id="sym-573103"></a>

## PCGGraphExecutionLogging::LogGraphPostSchedule

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 193 · function

```
void PCGGraphExecutionLogging::LogGraphPostSchedule(const TMap<FPCGTaskId,FPCGGraphTask> & Tasks,const TMap<FPCGTaskId,TSet<FPCGTaskId>> & TaskSuccessors)
```

AST · строки 193–205

```
195 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
196   Если (!CullingLogEnabled())
198     Завершает вызов без значения
201   Вызывает UE_LOGF(LogPCG, Log, "POST SCHEDULE:")
203   Вызывает LogGraphTasks(Tasks, &TaskSuccessors)
```

<a id="sym-573104"></a>

## PCGGraphExecutionLogging::LogPostProcessGraph

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 207 · function

```
void PCGGraphExecutionLogging::LogPostProcessGraph(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 207–219

```
209 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
210   Если (!LogEnabled() && !IsRunningCommandlet())
212     Завершает вызов без значения
215   Вызывает UE_LOGF(LogPCG, Display, "[%ls/%ls] IPCGGraphExecutionSource::PostProcessGraph", *PCGLog::GetExecutionSourceName(InExecutionSource), (InExecutionSource && InExecutionSource->GetExecutionState().GetGraph()) ? *InExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"))
```

<a id="sym-573105"></a>

## PCGGraphExecutionLogging::LogExecutionSourceCancellation

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 221 · function

```
void PCGGraphExecutionLogging::LogExecutionSourceCancellation(const TSet<IPCGGraphExecutionSource * > & CancelledExecutionSources)
```

AST · строки 221–236

```
223 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
224   Если (!LogEnabled() && !IsRunningCommandlet())
226     Завершает вызов без значения
229   Перебор — for (const IPCGGraphExecutionSource* ExecutionSource : CancelledExecutionSources)
231     Вызывает UE_LOGF(LogPCG, Display, "[%ls/%ls] ExecutionSource cancelled", *PCGLog::GetExecutionSourceName(ExecutionSource), (ExecutionSource && ExecutionSource->GetExecutionState().GetGraph()) ? *ExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"))
```

<a id="sym-573106"></a>

## PCGGraphExecutionLogging::LogChangeOriginIgnoredForComponent

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 238 · function

```
void PCGGraphExecutionLogging::LogChangeOriginIgnoredForComponent(const UObject * InObject,const IPCGGraphExecutionSource * InExecutionSource,EPCGIgnoreChangeOriginReason InReason)
```

AST · строки 238–252

```
240 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
241   Если (!LogEnabled())
243     Завершает вызов без значения
246   Вызывает UE_LOGF(LogPCG, Log, "[%ls/%ls] Change origin ignored: '%ls' (%ls)", *PCGLog::GetExecutionSourceName(InExecutionSource), (InExecutionSource && InExecutionSource->GetExecutionState().GetGraph()) ? *InExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"), InObject ? *InObject->GetName() : TEXT("MISSINGOBJECT"), *StaticEnum<EPCGIgnoreChangeOriginReason>()->GetValueAsString(InReason))
```

<a id="sym-573107"></a>

## PCGGraphExecutionLogging::LogGraphExecuteFrameFinished

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 254 · function

```
void PCGGraphExecutionLogging::LogGraphExecuteFrameFinished()
```

AST · строки 254–264

```
256 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
257   Если (!LogEnabled())
259     Завершает вызов без значения
262   Вызывает UE_LOGF(LogPCG, Log, "--- FINISH FPCGGRAPHEXECUTOR::EXECUTE ---")
```

<a id="sym-573108"></a>

## PCGGraphExecutionLogging::GetPinsToDeactivateString

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 267 · function

```
FString PCGGraphExecutionLogging::GetPinsToDeactivateString(const TArray<FPCGPinId> & PinIdsToDeactivate)
```

AST с фрагментами · строки 267–281

```
269 Объявляет — FString PinIdsToDeactivateString;
270 Объявляет — bool bFirst = true;
272 Перебор — for (const FPCGPinId& PinId : PinIdsToDeactivate)
274   Объявляет — const FPCGTaskId NodeId = PCGPinIdHelpers::GetNodeIdFromPinId(PinId);
275   Объявляет — const uint64 PinIndex = PCGPinIdHelpers::GetPinIndexFromPinId(PinId);
276   Обновляет PinIdsToDeactivateString операцией += с bFirst ? FString::Printf(TEXT("%" UINT64_FMT "_%" UINT64_FMT), NodeId, PinIndex) : FString::Printf(TEXT(",%" UINT64_FMT "_%" UINT64_FMT), NodeId, PinIndex)
277   Записывает в bFirst значение false
280 Возвращает PinIdsToDeactivateString
```

<a id="sym-573109"></a>

## PCGGraphExecutionLogging::LogTaskExecute

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 284 · function

```
void PCGGraphExecutionLogging::LogTaskExecute(const FPCGGraphTask & Task)
```

AST с фрагментами · строки 284–303

```
286 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
287   Если (!LogEnabled())
289     Завершает вызов без значения
292   Объявляет — IPCGGraphExecutionSource* ExecutionSource = Task.ExecutionSource.Get();
293   Если (!ExecutionSource)
295     Завершает вызов без значения
298   Вызывает UE_LOGF(LogPCG, Log, "         [%ls/%ls] %ls\t\tEXECUTE", *PCGLog::GetExecutionSourceName(ExecutionSource), ExecutionSource->GetExecutionState().GetGraph() ? *ExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"), *FString::Printf(TEXT("%" UINT64_FMT "'%s'"), Task.NodeId, Task.Node ? *Task.Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() : TEXT("")))
```

<a id="sym-573110"></a>

## PCGGraphExecutionLogging::LogTaskExecuteCachingDisabled

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 305 · function

```
void PCGGraphExecutionLogging::LogTaskExecuteCachingDisabled(const FPCGGraphTask & Task)
```

AST с фрагментами · строки 305–324

```
307 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
308   Если (!LogEnabled())
310     Завершает вызов без значения
313   Объявляет — IPCGGraphExecutionSource* ExecutionSource = Task.ExecutionSource.Get();
314   Если (!ExecutionSource)
316     Завершает вызов без значения
319   Вызывает UE_LOGF(LogPCG, Warning, "[%ls/%ls] %ls\t\tCACHING DISABLED", *PCGLog::GetExecutionSourceName(ExecutionSource), ExecutionSource->GetExecutionState().GetGraph() ? *ExecutionSource->GetExecutionState().GetGraph()->GetName() : TEXT("MISSINGGRAPH"), *FString::Printf(TEXT("%" UINT64_FMT "'%s'"), Task.NodeId, Task.Node ? *Task.Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() : TEXT("")))
```

<a id="sym-573111"></a>

## PCGGraphExecutionLogging::LogTaskCullingBegin

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 326 · function

```
void PCGGraphExecutionLogging::LogTaskCullingBegin(FPCGTaskId CompletedTaskId,uint64 InactiveOutputPinBitmask,const TArray<FPCGPinId> & PinIdsToDeactivate)
```

AST · строки 326–337

```
328 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
329   Если (!CullingLogEnabled())
331     Завершает вызов без значения
334   Вызывает UE_LOGF(LogPCG, Log, "BEGIN CullInactiveDownstreamNodes, CompletedTaskId: %llu, InactiveOutputPinBitmask: %llu, Deactivating pin IDs: %ls", CompletedTaskId, InactiveOutputPinBitmask, *GetPinsToDeactivateString(PinIdsToDeactivate))
```

<a id="sym-573112"></a>

## PCGGraphExecutionLogging::LogTaskCullingBeginLoop

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 339 · function

```
void PCGGraphExecutionLogging::LogTaskCullingBeginLoop(FPCGTaskId PinTaskId,uint64 PinIndex,const TArray<FPCGPinId> & PinIdsToDeactivate)
```

AST · строки 339–349

```
341 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
342   Если (!CullingLogEnabled())
344     Завершает вызов без значения
347   Вызывает UE_LOGF(LogPCG, Log, "LOOP: DEACTIVATE %llu_%llu, remaining IDs: %ls", PinTaskId, PinIndex, *GetPinsToDeactivateString(PinIdsToDeactivate))
```

<a id="sym-573113"></a>

## PCGGraphExecutionLogging::LogTaskCullingUpdatedPinDeps

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 351 · function

```
void PCGGraphExecutionLogging::LogTaskCullingUpdatedPinDeps(FPCGTaskId TaskId,const FPCGPinDependencyExpression & PinDependency,bool bDependencyExpressionBecameFalse)
```

AST с фрагментами · строки 351–373

```
353 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
354   Если (!CullingLogEnabled())
356     Завершает вызов без значения
359   Фрагмент с неоднозначным синтаксисом — const FString PinDependencyString =
360   Ветка препроцессора — #if WITH_EDITOR
361     Вызывает PinDependency.ToString()
362     Ветка препроцессора — #else
363       Вызывает TEXT("MISSINGPINDEPS")
366   Вызывает UE_LOGF(LogPCG, Log, "UPDATED PIN DEP EXPRESSION (task ID %llu): %ls", TaskId, *PinDependencyString)
368   Если (bDependencyExpressionBecameFalse)
370     Вызывает UE_LOGF(LogPCG, Log, "CULL task ID %llu", TaskId)
```

<a id="sym-573114"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteStore

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 375 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteStore(const FPCGContext * InContext,uint32 InGenerationGrid,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourcePath,int32 InDataItemCount)
```

AST · строки 375–392

```
377 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
378   Если (!LogEnabled())
380     Завершает вызов без значения
382   Вызывает check(InContext)
384   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] STORE. GenerationGridSize=%u, FromGridSize=%u, ToGridSize=%u, Path=%ls, DataItems=%d", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), InGenerationGrid, InFromGridSize, InToGridSize, *InResourcePath, InDataItemCount)
```

<a id="sym-573115"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieve

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 394 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieve(const FPCGContext * InContext,uint32 InGenerationGrid,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourcePath)
```

AST · строки 394–410

```
396 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
397   Если (!LogEnabled())
399     Завершает вызов без значения
401   Вызывает check(InContext)
403   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] RETRIEVE. GenerationGridSize=%u, FromGridSize=%u, ToGridSize=%u, Path=%ls", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), InGenerationGrid, InFromGridSize, InToGridSize, *InResourcePath)
```

<a id="sym-573116"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveSuccess

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 412 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveSuccess(const FPCGContext * InContext,const IPCGGraphExecutionSource * InExecutionSource,const FString & InResourcePath,int32 InDataItemCount)
```

AST · строки 412–426

```
414 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
415   Если (!LogEnabled())
417     Завершает вызов без значения
419   Вызывает check(InContext)
421   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] RETRIEVE: SUCCESS. Path=%ls, DataItems=%d", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), *InResourcePath, InDataItemCount)
```

<a id="sym-573117"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveScheduleGraph

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 428 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveScheduleGraph(const FPCGContext * InContext,const IPCGGraphExecutionSource * InScheduledSource,const FString & InResourcePath)
```

AST · строки 428–442

```
430 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
431   Если (!LogEnabled())
433     Завершает вызов без значения
435   Вызывает check(InContext)
437   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] RETRIEVE: SCHEDULE GRAPH. Source=%ls, Path=%ls", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), *PCGLog::GetExecutionSourceName(InScheduledSource, /*bUseLabel=*/true), *InResourcePath)
```

<a id="sym-573118"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWaitOnScheduledGraph

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 444 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWaitOnScheduledGraph(const FPCGContext * InContext,const IPCGGraphExecutionSource * InWaitOnSource,const FString & InResourcePath)
```

AST · строки 444–458

```
446 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
447   Если (!LogEnabled())
449     Завершает вызов без значения
451   Вызывает check(InContext)
453   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] RETRIEVE: WAIT FOR SCHEDULED GRAPH. Source=%ls, Path=%ls", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), *PCGLog::GetExecutionSourceName(InWaitOnSource, /*bUseLabel=*/true), *InResourcePath)
```

<a id="sym-573119"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWakeUp

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 460 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWakeUp(const FPCGContext * InContext,const IPCGGraphExecutionSource * InWokenBySource)
```

AST · строки 460–473

```
462 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
463   Если (!LogEnabled())
465     Завершает вызов без значения
467   Вызывает check(InContext)
469   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] RETRIEVE: WOKEN BY Source=%ls", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), *PCGLog::GetExecutionSourceName(InWokenBySource, /*bUseLabel=*/true))
```

<a id="sym-573120"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoLocalSource

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 475 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoLocalSource(const FPCGContext * InContext,const FString & InResourcePath)
```

AST · строки 475–488

```
477 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
478   Если (!LogEnabled())
480     Завершает вызов без значения
482   Вызывает check(InContext)
484   Вызывает UE_LOGF(LogPCG, Warning, "[GRIDLINKING] [%ls] RETRIEVE: FAILED: No overlapping local source found. This may be expected. Path=%ls", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), *InResourcePath)
```

<a id="sym-573121"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoData

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 490 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoData(const FPCGContext * InContext,const IPCGGraphExecutionSource * InExecutionSource,const FString & InResourcePath)
```

AST · строки 490–504

```
492 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
493   Если (!LogEnabled())
495     Завершает вызов без значения
497   Вызывает check(InContext)
499   Вызывает UE_LOGF(LogPCG, Warning, "[GRIDLINKING] [%ls] RETRIEVE: FAILED: No data found on source. Source=%ls, Path=%ls", *PCGLog::GetExecutionSourceName(InContext->ExecutionSource.Get(), /*bUseLabel=*/true), *PCGLog::GetExecutionSourceName(InExecutionSource, /*bUseLabel=*/true), *InResourcePath)
```

<a id="sym-573122"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskStoreNullDataOnCulled

Plugins/PCG/Source/PCG/Private/Utils/PCGGraphExecutionLogging.cpp, строка 506 · function

```
void PCGGraphExecutionLogging::LogGridLinkageTaskStoreNullDataOnCulled(const IPCGGraphExecutionSource * InExecutionSource,uint32 InGenerationGrid,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourcePath)
```

AST · строки 506–521

```
508 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
509   Если (!LogEnabled())
511     Завершает вызов без значения
514   Вызывает UE_LOGF(LogPCG, Log, "[GRIDLINKING] [%ls] STORE NULL ON CULLED. GenerationGridSize=%u, FromGridSize=%u, ToGridSize=%u, Path=%ls", *PCGLog::GetExecutionSourceName(InExecutionSource, /*bUseLabel=*/true), InGenerationGrid, InFromGridSize, InToGridSize, *InResourcePath)
```

<a id="sym-573123"></a>

## PCGLog::LogErrorOnGraph

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 11 · function

```
void PCGLog::LogErrorOnGraph(const FText & InMsg,const FPCGContext * InContext)
```

AST · строки 11–21

```
13 Если (const FPCGContext* Context = InContext ? InContext : FPCGContext::GetContextForThread())
15   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, InMsg)
17 Иначе
19   Вызывает UE_LOGF(LogPCG, Error, "[NOCONTEXT] %ls", *InMsg.ToString())
```

<a id="sym-573124"></a>

## PCGLog::LogWarningOnGraph

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 23 · function

```
void PCGLog::LogWarningOnGraph(const FText & InMsg,const FPCGContext * InContext)
```

AST · строки 23–33

```
25 Если (const FPCGContext* Context = InContext ? InContext : FPCGContext::GetContextForThread())
27   Вызывает PCGE_LOG_C(Warning, GraphAndLog, Context, InMsg)
29 Иначе
31   Вызывает UE_LOGF(LogPCG, Warning, "[NOCONTEXT] %ls", *InMsg.ToString())
```

<a id="sym-573125"></a>

## PCGLog::InputOutput::LogTypedDataNotFoundWarning

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 50 · function

```
void PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType DataType,const FName PinLabel,const FPCGContext * InContext)
```

AST · строки 50–55

```
52 Объявляет — const UEnum* PCGDataTypeEnum = StaticEnum<EPCGDataType>();
53 Объявляет — const FText TypeText = PCGDataTypeEnum ? PCGDataTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(DataType)) : LOCTEXT("UnknownDataType", "Unknown");
54 Вызывает LogWarningOnGraph(FText::Format(Format::TypedInputNotFound, TypeText, FText::FromName(PinLabel)), InContext)
```

<a id="sym-573126"></a>

## PCGLog::InputOutput::LogFirstInputOnlyWarning

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 57 · function

```
void PCGLog::InputOutput::LogFirstInputOnlyWarning(const FName PinLabel,const FPCGContext * InContext)
```

AST · строки 57–60

```
59 Вызывает LogWarningOnGraph(FText::Format(Format::FirstInputOnly, FText::FromName(PinLabel)), InContext)
```

<a id="sym-573127"></a>

## PCGLog::InputOutput::LogInvalidInputDataError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 63 · function

```
void PCGLog::InputOutput::LogInvalidInputDataError(const FPCGContext * InContext)
```

Передаёт управление LogErrorOnGraph с аргументами Format::InvalidInputData, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает LogErrorOnGraph(Format::InvalidInputData, InContext)
```

<a id="sym-573128"></a>

## PCGLog::InputOutput::LogInvalidCardinalityError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 68 · function

```
void PCGLog::InputOutput::LogInvalidCardinalityError(const FName SourcePinLabel,const FName TargetPinLabel,const FPCGContext * InContext)
```

AST · строки 68–71

```
70 Вызывает LogErrorOnGraph(FText::Format(Format::InvalidCardinality, FText::FromName(SourcePinLabel), FText::FromName(TargetPinLabel)), InContext)
```

<a id="sym-573129"></a>

## PCGLog::InputOutput::LogFileNotFound

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 73 · function

```
void PCGLog::InputOutput::LogFileNotFound(const FString & FilePath,const FPCGContext * InContext)
```

AST · строки 73–76

```
75 Вызывает LogErrorOnGraph(FText::Format(Format::FileNotFound, FText::FromString(FilePath)), InContext)
```

<a id="sym-573130"></a>

## PCGLog::InputOutput::LogInvalidFileType

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 78 · function

```
void PCGLog::InputOutput::LogInvalidFileType(const FString & FileType,const FString & ExpectedType,const FPCGContext * InContext)
```

AST · строки 78–81

```
80 Вызывает LogErrorOnGraph(FText::Format(Format::InvalidFileType, FText::FromString(FileType), FText::FromString(ExpectedType)), InContext)
```

<a id="sym-573131"></a>

## PCGLog::InputOutput::LogDirectoryNotFound

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 83 · function

```
void PCGLog::InputOutput::LogDirectoryNotFound(const FString & DirectoryPath,const FPCGContext * InContext)
```

AST · строки 83–86

```
85 Вызывает LogErrorOnGraph(FText::Format(Format::DirectoryNotFound, FText::FromString(DirectoryPath)), InContext)
```

<a id="sym-573132"></a>

## PCGLog::Metadata::LogFailToCreateAccessorError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 105 · function

```
void PCGLog::Metadata::LogFailToCreateAccessorError(const FPCGAttributePropertySelector & Selector,const FPCGContext * InContext)
```

AST · строки 105–108

```
107 Вызывает LogErrorOnGraph(FText::Format(Format::CreateAccessorFailure, Selector.GetDisplayText()), InContext)
```

<a id="sym-573133"></a>

## PCGLog::Metadata::LogInvalidMetadata

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 110 · function

```
void PCGLog::Metadata::LogInvalidMetadata(const FPCGContext * InContext)
```

Передаёт управление LogErrorOnGraph с аргументами Format::InvalidMetadata, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает LogErrorOnGraph(Format::InvalidMetadata, InContext)
```

<a id="sym-573134"></a>

## PCGLog::Metadata::LogFailToCreateAttributeError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 115 · function

```
void PCGLog::Metadata::LogFailToCreateAttributeError(const FPCGMetadataAttributeDesc & AttributeDesc,const FPCGContext * InContext)
```

AST · строки 115–118

```
117 Вызывает LogErrorOnGraph(FText::Format(Format::CreateAttributeFailure, FText::FromName(AttributeDesc.Name), AttributeDesc.GetTypeText()), InContext)
```

<a id="sym-573135"></a>

## PCGLog::Metadata::LogInvalidMetadataDomain

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 120 · function

```
void PCGLog::Metadata::LogInvalidMetadataDomain(const FPCGAttributePropertySelector & Selector,const FPCGContext * InContext)
```

AST · строки 120–123

```
122 Вызывает LogErrorOnGraph(FText::Format(Format::InvalidMetadataDomain, FText::FromName(Selector.GetDomainName())), InContext)
```

<a id="sym-573136"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 125 · function

```
void PCGLog::Metadata::LogFailToGetAttributeError(const FText & AttributeName,const FPCGContext * InContext)
```

AST · строки 125–128

```
127 Вызывает LogErrorOnGraph(FText::Format(Format::GetAttributeFailure, AttributeName), InContext)
```

<a id="sym-573137"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 130 · function

```
void PCGLog::Metadata::LogFailToGetAttributeError(FName AttributeName,const FPCGContext * InContext)
```

AST · строки 130–133

```
132 Вызывает LogFailToGetAttributeError(FText::FromName(AttributeName), InContext)
```

<a id="sym-573138"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 135 · function

```
void PCGLog::Metadata::LogFailToGetAttributeError(const FPCGAttributePropertySelector & Selector,const FPCGContext * InContext)
```

AST · строки 135–138

```
137 Вызывает LogErrorOnGraph(FText::Format(Format::GetAttributeFailure, Selector.GetDisplayText()), InContext)
```

<a id="sym-573139"></a>

## PCGLog::Metadata::LogIncomparableAttributesError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 140 · function

```
void PCGLog::Metadata::LogIncomparableAttributesError(const FPCGAttributePropertySelector & FirstSelector,const FPCGAttributePropertySelector & SecondSelector,const FPCGContext * InContext)
```

AST · строки 140–143

```
142 Вызывает LogErrorOnGraph(FText::Format(Format::IncomparableTypesFailure, FirstSelector.GetDisplayText(), SecondSelector.GetDisplayText()), InContext)
```

<a id="sym-573140"></a>

## PCGLog::Parsing::LogEmptyExpressionWarning

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 157 · function

```
void PCGLog::Parsing::LogEmptyExpressionWarning(const FPCGContext * InContext)
```

Передаёт управление LogWarningOnGraph с аргументами Format::EmptyExpression, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает LogWarningOnGraph(Format::EmptyExpression, InContext)
```

<a id="sym-573141"></a>

## PCGLog::Parsing::LogInvalidCharacterInParsedStringError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 163 · function

```
void PCGLog::Parsing::LogInvalidCharacterInParsedStringError(const FStringView & ParsedString,const FPCGContext * InContext)
```

AST · строки 163–166

```
165 Вызывает LogErrorOnGraph(FText::Format(Format::InvalidCharacter, FText::FromStringView(ParsedString)), InContext)
```

<a id="sym-573142"></a>

## PCGLog::Parsing::LogInvalidExpressionInParsedStringError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 168 · function

```
void PCGLog::Parsing::LogInvalidExpressionInParsedStringError(const FStringView & ParsedString,const FPCGContext * InContext)
```

AST · строки 168–171

```
170 Вызывает LogErrorOnGraph(FText::Format(Format::InvalidExpression, FText::FromStringView(ParsedString)), InContext)
```

<a id="sym-573143"></a>

## PCGLog::Component::LogComponentAttachmentFailedWarning

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 181 · function

```
void PCGLog::Component::LogComponentAttachmentFailedWarning(const FPCGContext * InContext)
```

Передаёт управление LogWarningOnGraph с аргументами Format::ComponentAttachmentFailed, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает LogWarningOnGraph(Format::ComponentAttachmentFailed, InContext)
```

<a id="sym-573144"></a>

## PCGLog::Settings::LogInvalidPreconfigurationWarning

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 196 · function

```
void PCGLog::Settings::LogInvalidPreconfigurationWarning(const int32 PreconfigurationIndex,const FText & NodeTitle)
```

AST · строки 196–199

```
198 Вызывает LogWarningOnGraph(FText::Format(Format::InvalidPreconfiguration, FText::AsNumber(PreconfigurationIndex), NodeTitle))
```

<a id="sym-573145"></a>

## PCGLog::Settings::LogInvalidConversionError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 202 · function

```
void PCGLog::Settings::LogInvalidConversionError(const int32 PreconfigurationIndex,const FText & NodeTitle,const FText & Reason)
```

AST · строки 202–205

```
204 Вызывает LogErrorOnGraph(FText::Format(Format::InvalidConversion, FText::AsNumber(PreconfigurationIndex), NodeTitle, Reason))
```

<a id="sym-573146"></a>

## PCGLog::Landscape::LogLandscapeCacheNotAvailableError

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 215 · function

```
void PCGLog::Landscape::LogLandscapeCacheNotAvailableError(const FPCGContext * InContext)
```

Передаёт управление LogErrorOnGraph с аргументами Format::LandscapeCacheNotAvailable, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает LogErrorOnGraph(Format::LandscapeCacheNotAvailable, InContext)
```

<a id="sym-573147"></a>

## PCGLog::Validation::LogInvalidRotationsReset

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 229 · function

```
void PCGLog::Validation::LogInvalidRotationsReset(const FPCGContext * InContext)
```

Передаёт управление LogErrorOnGraph с аргументами Format::InvalidRotationReset, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает LogErrorOnGraph(Format::InvalidRotationReset, InContext)
```

<a id="sym-573148"></a>

## PCGLog::Validation::LogInvalidRotationsSkipped

Plugins/PCG/Source/PCG/Private/Utils/PCGLogErrors.cpp, строка 234 · function

```
void PCGLog::Validation::LogInvalidRotationsSkipped(const FPCGContext * InContext)
```

Передаёт управление LogErrorOnGraph с аргументами Format::InvalidRotationSkip, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает LogErrorOnGraph(Format::InvalidRotationSkip, InContext)
```

<a id="sym-573149"></a>

## FPCGNodeVisualLogs::Log

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 24 · function

```
void FPCGNodeVisualLogs::Log(const FPCGStack & InPCGStack,ELogVerbosity::Type InVerbosity,const FText & InMessage)
```

AST · строки 24–80

```
26 Объявляет — bool bAdded = false;
29 Объявляет — PCG::TUniqueScopeLock WriteLock(LogsLock);
31 Объявляет — FPCGPerNodeVisualLogs& NodeLogs = StackToLogs.FindOrAdd(InPCGStack);
33 Объявляет — constexpr int32 MaxLogged = 1024;
34 Если (StackToLogs.Num() < MaxLogged)
36   Вызывает NodeLogs.Emplace(InMessage, InVerbosity)
38   Записывает в bAdded значение true
43 Если (bAdded && !InPCGStack.GetStackFrames().IsEmpty())
45   Объявляет — const bool bIsInGameThread = IsInGameThread();
47   Объявляет — TArray<TWeakObjectPtr<const UPCGNode>> NodeWeakPtrs;
49   Объявляет — FGCScopeGuard Guard;
50   Перебор — for (const FPCGStackFrame& Frame : InPCGStack.GetStackFrames())
52     Если (const UPCGNode* Node = Frame.GetObject_NoGuard<UPCGNode>())
54       Если (bIsInGameThread)
56         Вызывает Node->OnNodeChangedDelegate.Broadcast(const_cast<UPCGNode*>(Node), EPCGChangeType::Cosmetic)
58       Иначе
60         Вызывает NodeWeakPtrs.Add(Node)
66   Если (!NodeWeakPtrs.IsEmpty())
68     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [NodeWeakPtrs]() { for(const TWeakObjectPtr<const UPCGNode>& NodeWeakPtr : NodeWeakPtrs) { if (const UPCGNode* Node = NodeWeakPtr.Get()) { Node->OnNodeChangedDelegate.Broadcast(const_cast<UPCGNode*>(Node), EPCGChangeType::Cosmetic); } } })
```

<a id="sym-573150"></a>

## FPCGNodeVisualLogs::Log::__anonbd46feec0102

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 69 · function

```
FPCGNodeVisualLogs::Log::__anonbd46feec0102()
```

Лямбда AST · строки 69–77

```
68 Захват лямбды — [NodeWeakPtrs]
70 Перебор — for(const TWeakObjectPtr<const UPCGNode>& NodeWeakPtr : NodeWeakPtrs)
72   Если (const UPCGNode* Node = NodeWeakPtr.Get())
74     Вызывает Node->OnNodeChangedDelegate.Broadcast(const_cast<UPCGNode*>(Node), EPCGChangeType::Cosmetic)
```

<a id="sym-573151"></a>

## FPCGNodeVisualLogs::HasLogs

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 82 · function

```
bool FPCGNodeVisualLogs::HasLogs(const FPCGStack & InPCGStack) const
```

AST · строки 82–95

```
84 Объявляет — PCG::TSharedScopeLock ReadLock(LogsLock);
86 Перебор — for (const TPair<FPCGStack, FPCGPerNodeVisualLogs>& Entry : StackToLogs)
88   Если (Entry.Key.BeginsWith(InPCGStack) && !Entry.Value.IsEmpty())
90     Возвращает true
94 Возвращает false
```

<a id="sym-573152"></a>

## FPCGNodeVisualLogs::HasLogs

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 97 · function

```
bool FPCGNodeVisualLogs::HasLogs(const FPCGStack & InPCGStack,ELogVerbosity::Type & OutMinVerbosity) const
```

AST · строки 97–115

```
99 Записывает в OutMinVerbosity значение ELogVerbosity::All
101 Объявляет — PCG::TSharedScopeLock ReadLock(LogsLock);
103 Перебор — for (const TPair<FPCGStack, FPCGPerNodeVisualLogs>& Entry : StackToLogs)
105   Если (Entry.Key.BeginsWith(InPCGStack))
107     Перебор — for (const FPCGNodeLogEntry& Log : Entry.Value)
109       Записывает в OutMinVerbosity значение FMath::Min(OutMinVerbosity, Log.Verbosity)
114 Возвращает OutMinVerbosity != ELogVerbosity::All
```

<a id="sym-573153"></a>

## FPCGNodeVisualLogs::HasLogsOfVerbosity

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 117 · function

```
bool FPCGNodeVisualLogs::HasLogsOfVerbosity(const FPCGStack & InPCGStack,ELogVerbosity::Type InVerbosity) const
```

AST · строки 117–133

```
119 Объявляет — PCG::TSharedScopeLock ReadLock(LogsLock);
121 Перебор — for (const TPair<FPCGStack, FPCGPerNodeVisualLogs>& Entry : StackToLogs)
123   Если (Entry.Key.BeginsWith(InPCGStack))
125     Если (Algo::FindByPredicate(Entry.Value, [InVerbosity](const FPCGNodeLogEntry& Log) { return Log.Verbosity == InVerbosity; }))
127       Возвращает true
132 Возвращает false
```

<a id="sym-573154"></a>

## FPCGNodeVisualLogs::HasLogsOfVerbosity::__anonbd46feec0202

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 125 · function

```
FPCGNodeVisualLogs::HasLogsOfVerbosity::__anonbd46feec0202(const FPCGNodeLogEntry& Log)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [InVerbosity]
125 Возвращает Log.Verbosity == InVerbosity
```

<a id="sym-573155"></a>

## FPCGNodeVisualLogs::GetLogs

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 135 · function

```
FPCGPerNodeVisualLogs FPCGNodeVisualLogs::GetLogs(const FPCGStack & InPCGStack) const
```

AST · строки 135–146

```
137 Объявляет — FPCGPerNodeVisualLogs Logs;
139 Вызывает ForAllMatchingLogs(InPCGStack, [&Logs](const FPCGStack&, const FPCGPerNodeVisualLogs& InLogs) { Logs.Append(InLogs); return true; })
145 Возвращает Logs
```

<a id="sym-573156"></a>

## FPCGNodeVisualLogs::GetLogs::__anonbd46feec0302

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 140 · function

```
FPCGNodeVisualLogs::GetLogs::__anonbd46feec0302(const FPCGStack&, const FPCGPerNodeVisualLogs& InLogs)
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [&Logs]
141 Вызывает Logs.Append(InLogs)
142 Возвращает true
```

<a id="sym-573157"></a>

## FPCGNodeVisualLogs::ForAllMatchingLogs

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 148 · function

```
void FPCGNodeVisualLogs::ForAllMatchingLogs(const FPCGStack & InPCGStack,TFunctionRef<bool (const FPCGStack &,const FPCGPerNodeVisualLogs &)> InFunc) const
```

AST · строки 148–161

```
150 Объявляет — PCG::TSharedScopeLock ReadLock(LogsLock);
151 Перебор — for (const TPair<FPCGStack, FPCGPerNodeVisualLogs>& Entry : StackToLogs)
153   Если (Entry.Key.BeginsWith(InPCGStack))
155     Если (!InFunc(Entry.Key, Entry.Value))
157       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-573158"></a>

## FPCGNodeVisualLogs::GetLogsAndSources

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 163 · function

```
void FPCGNodeVisualLogs::GetLogsAndSources(const UPCGNode * InNode,FPCGPerNodeVisualLogs & OutLogs,TArray<const IPCGGraphExecutionSource * > & OutExecutionSources) const
```

AST · строки 163–182

```
165 Вызывает OutLogs.Reset()
166 Вызывает OutExecutionSources.Reset()
168 Объявляет — PCG::TSharedScopeLock ReadLock(LogsLock);
169 Перебор — for (const TPair<FPCGStack, FPCGPerNodeVisualLogs>& Entry : StackToLogs)
171   Объявляет — const FPCGStack& Stack = Entry.Key;
172   Если (Stack.HasObject(InNode))
174     Вызывает OutLogs.Append(Entry.Value)
175     Объявляет — const IPCGGraphExecutionSource* RootSource = Stack.GetRootSource();
176     Цикл — for (int LogIndex = 0; LogIndex < Entry.Value.Num(); ++LogIndex)
178       Вызывает OutExecutionSources.Add(RootSource)
```

<a id="sym-573159"></a>

## FPCGNodeVisualLogs::GetSummaryTextWithSources

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 184 · function

```
FText FPCGNodeVisualLogs::GetSummaryTextWithSources(const FPCGPerNodeVisualLogs & InLogs,const TArray<const IPCGGraphExecutionSource * > * InExecutionSources,ELogVerbosity::Type * OutMinimumVerbosity)
```

AST · строки 184–261

```
186 Вызывает check(!InExecutionSources || InLogs.Num() == InExecutionSources->Num())
188 Объявляет — FText Summary = FText::GetEmpty();
189 Объявляет — ELogVerbosity::Type MinVerbosity = ELogVerbosity::All;
191 Объявляет — const int32 NumLogs = FMath::Min(InLogs.Num(), PCGNodeVisualLogsConstants::MaxLogsInSummary);
193 Цикл — for (int32 LogIndex = 0; LogIndex < NumLogs; ++LogIndex)
195   Объявляет — const FPCGNodeLogEntry& LogEntry = InLogs[LogIndex];
197   Объявляет — const FText& MessageVerbosity = (LogEntry.Verbosity == ELogVerbosity::Warning ? PCGNodeVisualLogsConstants::Warning : PCGNodeVisualLogsConstants::Error);
198   Если (InExecutionSources)
200     Объявляет — const IPCGGraphExecutionSource* ExecutionSource = (*InExecutionSources)[LogIndex];
201     Объявляет — const UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource);
203     Объявляет — FText SourceName;
205     Если (Component && Component->GetOwner())
207       Записывает в SourceName значение FText::FromString(Component->GetOwner()->GetActorLabel())
209     Иначе
209       Если (ExecutionSource)
211         Записывает в SourceName значение FText::FromString(ExecutionSource->GetExecutionState().GetDebugName())
213       Иначе
215         Записывает в SourceName значение LOCTEXT("PCGLogMissingSource", "MissingSource")
218     Если (Summary.IsEmpty())
220       Записывает в Summary значение FText::Format(LOCTEXT("NodeTooltipLogWithActorEmpty", "[{0}] {1}: {2}"), SourceName, MessageVerbosity, LogEntry.Message)
222     Иначе
224       Записывает в Summary значение FText::Format(LOCTEXT("NodeTooltipLogWithActor", "{0}\n[{1}] {2}: {3}"), Summary, SourceName, MessageVerbosity, LogEntry.Message)
227   Иначе
229     Если (Summary.IsEmpty())
231       Записывает в Summary значение FText::Format(LOCTEXT("NodeTooltipLogEmpty", "{0}: {1}"), MessageVerbosity, LogEntry.Message)
233     Иначе
235       Записывает в Summary значение FText::Format(LOCTEXT("NodeTooltipLog", "{0}\n{1}: {2}"), Summary, MessageVerbosity, LogEntry.Message)
239   Записывает в MinVerbosity значение FMath::Min(MinVerbosity, LogEntry.Verbosity)
243 Цикл — for (int32 LogIndex = NumLogs; LogIndex < InLogs.Num(); ++LogIndex)
245   Объявляет — const FPCGNodeLogEntry& LogEntry = InLogs[LogIndex];
246   Записывает в MinVerbosity значение FMath::Min(MinVerbosity, LogEntry.Verbosity)
250 Если (InLogs.Num() > PCGNodeVisualLogsConstants::MaxLogsInSummary)
252   Записывает в Summary значение FText::Format(LOCTEXT("NodeTooltipEllipsis", "{0}\n..."), Summary)
255 Если (OutMinimumVerbosity)
257   Записывает в *OutMinimumVerbosity значение MinVerbosity
260 Возвращает Summary
```

<a id="sym-573160"></a>

## FPCGNodeVisualLogs::GetLogsSummaryText

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 264 · function

```
FText FPCGNodeVisualLogs::GetLogsSummaryText(const UPCGNode * InNode,ELogVerbosity::Type & OutMinimumVerbosity) const
```

AST · строки 264–271

```
266 Объявляет — FPCGPerNodeVisualLogs Logs;
267 Объявляет — TArray<const IPCGGraphExecutionSource*> ExecutionSources;
268 Вызывает GetLogsAndSources(InNode, Logs, ExecutionSources)
270 Возвращает GetSummaryTextWithSources(Logs, &ExecutionSources, &OutMinimumVerbosity)
```

<a id="sym-573161"></a>

## FPCGNodeVisualLogs::GetLogsSummaryText

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 273 · function

```
FText FPCGNodeVisualLogs::GetLogsSummaryText(const FPCGStack & InBaseStack,ELogVerbosity::Type * OutMinimumVerbosity) const
```

AST · строки 273–276

```
275 Возвращает GetSummaryTextWithSources(GetLogs(InBaseStack), nullptr, OutMinimumVerbosity)
```

<a id="sym-573162"></a>

## FPCGNodeVisualLogs::ClearLogs

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 278 · function

```
void FPCGNodeVisualLogs::ClearLogs(const FPCGStack & InPCGStack)
```

AST · строки 278–345

```
280 Объявляет — TSet<const UPCGNode*> TouchedNodes;
283 Объявляет — FGCScopeGuard Guard;
284 Объявляет — PCG::TUniqueScopeLock WriteLock(LogsLock);
286 Объявляет — TArray<FPCGStack> StacksToRemove;
287 Перебор — for (const TPair<FPCGStack, FPCGPerNodeVisualLogs>& Entry : StackToLogs)
290   Объявляет — const bool bSourceValid = Entry.Key.GetRootSource() && IsValid(Cast<UObject>(Entry.Key.GetRootSource()));
292   Если (!bSourceValid || Entry.Key.BeginsWith(InPCGStack))
294     Если (!bSourceValid)
296       Вызывает UE_LOGF(LogPCG, Verbose, "Cleared out logs for null source.")
299     Вызывает StacksToRemove.Add(Entry.Key)
301     Перебор — for (const FPCGStackFrame& Frame : Entry.Key.GetStackFrames())
303       Если (const UPCGNode* Node = Frame.GetObject_NoGuard<UPCGNode>())
305         Вызывает TouchedNodes.Add(Node)
311 Перебор — for (const FPCGStack& StackToRemove : StacksToRemove)
313   Вызывает StackToLogs.Remove(StackToRemove)
318 Если (IsInGameThread())
320   Перебор — for (const UPCGNode* Node : TouchedNodes)
322     Если (Node)
324       Вызывает Node->OnNodeChangedDelegate.Broadcast(const_cast<UPCGNode*>(Node), EPCGChangeType::Cosmetic)
328 Иначе
328   Если (!TouchedNodes.IsEmpty())
330     Объявляет — TArray<TWeakObjectPtr<const UPCGNode>> NodeWeakPtrs;
331     Вызывает NodeWeakPtrs.Reserve(TouchedNodes.Num())
332     Вызывает Algo::Transform(TouchedNodes, NodeWeakPtrs, [](const UPCGNode* Node) { return Node; })
334     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [NodeWeakPtrs]() { for (const TWeakObjectPtr<const UPCGNode>& NodeWeakPtr : NodeWeakPtrs) { if (const UPCGNode* Node = NodeWeakPtr.Get()) { Node->OnNodeChangedDelegate.Broadcast(const_cast<UPCGNode*>(Node), EPCGChangeType::Cosmetic); } } })
```

<a id="sym-573163"></a>

## FPCGNodeVisualLogs::ClearLogs::__anonbd46feec0402

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 332 · function

```
FPCGNodeVisualLogs::ClearLogs::__anonbd46feec0402(const UPCGNode* Node)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — []
332 Возвращает Node
```

<a id="sym-573164"></a>

## FPCGNodeVisualLogs::ClearLogs::__anonbd46feec0502

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 335 · function

```
FPCGNodeVisualLogs::ClearLogs::__anonbd46feec0502()
```

Лямбда AST · строки 335–343

```
334 Захват лямбды — [NodeWeakPtrs]
336 Перебор — for (const TWeakObjectPtr<const UPCGNode>& NodeWeakPtr : NodeWeakPtrs)
338   Если (const UPCGNode* Node = NodeWeakPtr.Get())
340     Вызывает Node->OnNodeChangedDelegate.Broadcast(const_cast<UPCGNode*>(Node), EPCGChangeType::Cosmetic)
```

<a id="sym-573165"></a>

## FPCGNodeVisualLogs::ClearLogs

Plugins/PCG/Source/PCG/Private/Utils/PCGNodeVisualLogs.cpp, строка 347 · function

```
void FPCGNodeVisualLogs::ClearLogs(const IPCGGraphExecutionSource * InSource)
```

AST · строки 347–355

```
349 Если (const UObject* SourceObject = Cast<UObject>(InSource))
351   Объявляет — FPCGStack Stack;
352   Вызывает Stack.PushFrame(SourceObject)
353   Вызывает ClearLogs(Stack)
```

<a id="sym-573166"></a>

## IPCGAsyncLoadingContext::~IPCGAsyncLoadingContext

Plugins/PCG/Source/PCG/Public/Async/PCGAsyncLoadingContext.h, строка 20 · prototype

```
UE_API IPCGAsyncLoadingContext::~IPCGAsyncLoadingContext()
```

[Разбор связанной реализации](symbols-0563.md#sym-562404)

<a id="sym-573167"></a>

## IPCGAsyncLoadingContext::RequestResourceLoad

Plugins/PCG/Source/PCG/Public/Async/PCGAsyncLoadingContext.h, строка 26 · prototype

```
UE_API bool IPCGAsyncLoadingContext::RequestResourceLoad(FPCGContext * ThisContext,TArray<FSoftObjectPath> && ObjectsToLoad,bool bAsynchronous=true)
```

[Разбор связанной реализации](symbols-0563.md#sym-562408)

Комментарий исходника

```
Request a load. If load was already requested, do nothing. LoadHandle will be set in the context, meaning that assets will stay alive while context is loaded.
Request can be synchronous or asynchronous. If loading is asynchronous, the current task is paused and will be woken up when the loading is done.
Returns true if the execution can continue (objects are loaded or invalid), or false if we need to wait for loading
```

<a id="sym-573168"></a>

## IPCGAsyncLoadingContext::CancelLoading

Plugins/PCG/Source/PCG/Public/Async/PCGAsyncLoadingContext.h, строка 28 · prototype

```
UE_API void IPCGAsyncLoadingContext::CancelLoading()
```

[Разбор связанной реализации](symbols-0563.md#sym-562405)

<a id="sym-573169"></a>

## IPCGAsyncLoadingContext::WasLoadRequested

Plugins/PCG/Source/PCG/Public/Async/PCGAsyncLoadingContext.h, строка 30 · function

```
bool IPCGAsyncLoadingContext::WasLoadRequested() const
```

AST · строки 30–30

```
30 Возвращает bLoadRequested
```

<a id="sym-573170"></a>

## IPCGAsyncLoadingContext::ResetLoadRequestIfDone

Plugins/PCG/Source/PCG/Public/Async/PCGAsyncLoadingContext.h, строка 37 · prototype

```
UE_API bool IPCGAsyncLoadingContext::ResetLoadRequestIfDone()
```

[Разбор связанной реализации](symbols-0563.md#sym-562406)

Комментарий исходника

```
If we need multiple loads (like ObjectA first load, and has a soft ObjectB that also needs to be loaded), we can use this function to reset the bLoadRequested flag.
Only works if the loading was requested and is done.
Returns true if a new loading can be requested.
```

<a id="sym-573171"></a>

## IPCGAsyncLoadingContext::ResolveAlreadyLoadedObjects

Plugins/PCG/Source/PCG/Public/Async/PCGAsyncLoadingContext.h, строка 41 · prototype

```
UE_API void IPCGAsyncLoadingContext::ResolveAlreadyLoadedObjects(TArray<FSoftObjectPath> & ObjectsToLoad)
```

[Разбор связанной реализации](symbols-0563.md#sym-562407)

Комментарий исходника

```
Resolve already loaded objects and store a reference on them and also remove null paths, will modify in place the array of objects that actually require loading.
```

<a id="sym-573172"></a>

## APCGBuilderVolume::APCGBuilderVolume

Plugins/PCG/Source/PCG/Public/Builder/PCGBuilderVolume.h, строка 14 · prototype

```
APCGBuilderVolume::APCGBuilderVolume()
```

[Разбор связанной реализации](symbols-0563.md#sym-562422)

<a id="sym-573173"></a>

## APCGBuilderVolume::IsEditorOnly

Plugins/PCG/Source/PCG/Public/Builder/PCGBuilderVolume.h, строка 16 · function

```
bool APCGBuilderVolume::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-573174"></a>

## APCGBuilderVolume::ActorTypeSupportsDataLayer

Plugins/PCG/Source/PCG/Public/Builder/PCGBuilderVolume.h, строка 19 · function

```
bool APCGBuilderVolume::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-573175"></a>

## APCGBuilderVolume::ActorTypeSupportsExternalDataLayer

Plugins/PCG/Source/PCG/Public/Builder/PCGBuilderVolume.h, строка 20 · function

```
bool APCGBuilderVolume::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-573176"></a>

## APCGBuilderVolume::CanChangeIsSpatiallyLoadedFlag

Plugins/PCG/Source/PCG/Public/Builder/PCGBuilderVolume.h, строка 21 · function

```
bool APCGBuilderVolume::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-573177"></a>

## FPCGChangeTracker::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 17 · prototype

```
void FPCGChangeTracker::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & InLocalSourceDynamicTrackingKeys)
```

[Разбор связанной реализации](symbols-0563.md#sym-562434)

<a id="sym-573178"></a>

## FPCGChangeTracker::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 18 · prototype

```
void FPCGChangeTracker::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & InLocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & InLocalSourceCurrentExecutionTrackingSettings)
```

[Разбор связанной реализации](symbols-0563.md#sym-562435)

<a id="sym-573179"></a>

## FPCGChangeTracker::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 19 · prototype

```
void FPCGChangeTracker::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

[Разбор связанной реализации](symbols-0563.md#sym-562430)

<a id="sym-573180"></a>

## FPCGChangeTracker::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 20 · prototype

```
void FPCGChangeTracker::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

[Разбор связанной реализации](symbols-0563.md#sym-562431)

<a id="sym-573181"></a>

## FPCGChangeTracker::UpdateDynamicTracking

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 21 · prototype

```
void FPCGChangeTracker::UpdateDynamicTracking(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0563.md#sym-562433)

<a id="sym-573182"></a>

## FPCGChangeTracker::ResetCurrentExecution

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 22 · prototype

```
void FPCGChangeTracker::ResetCurrentExecution()
```

[Разбор связанной реализации](symbols-0563.md#sym-562424)

<a id="sym-573183"></a>

## FPCGChangeTracker::GatherTrackingKeys

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 24 · prototype

```
TArray<FPCGSelectionKey> FPCGChangeTracker::GatherTrackingKeys() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562425)

<a id="sym-573184"></a>

## FPCGChangeTracker::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 25 · prototype

```
bool FPCGChangeTracker::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562426)

<a id="sym-573185"></a>

## FPCGChangeTracker::UpdateTrackingCache

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 26 · prototype

```
bool FPCGChangeTracker::UpdateTrackingCache(const UPCGGraph * InGraph,TArray<FPCGSelectionKey> * OptionalChangedKeys)
```

[Разбор связанной реализации](symbols-0563.md#sym-562427)

<a id="sym-573186"></a>

## FPCGChangeTracker::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 27 · prototype

```
void FPCGChangeTracker::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562428)

<a id="sym-573187"></a>

## FPCGChangeTracker::Serialize

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTracker.h, строка 28 · prototype

```
void FPCGChangeTracker::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0563.md#sym-562436)

<a id="sym-573188"></a>

## IPCGChangeTracker::IPCGChangeTracker

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 20 · function

```
IPCGChangeTracker::IPCGChangeTracker(FPCGTrackingManager * InOwner)
```

AST · строки 20–24

```
21 Инициализирует — : Owner(InOwner)
23 Вызывает check(Owner)
```

<a id="sym-573189"></a>

## IPCGChangeTracker::~IPCGChangeTracker

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 26 · prototype

```
IPCGChangeTracker::~IPCGChangeTracker()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573190"></a>

## IPCGChangeTracker::Tick

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 29 · function

```
void IPCGChangeTracker::Tick()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-573191"></a>

## IPCGChangeTracker::OnObjectPropertyChanged

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 32 · function

```
bool IPCGChangeTracker::OnObjectPropertyChanged(const UObject * InObject,FPropertyChangedEvent & InEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-573192"></a>

## IPCGChangeTracker::OnNotifyObjectChanged

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 35 · function

```
bool IPCGChangeTracker::OnNotifyObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-573193"></a>

## IPCGChangeTracker::ShouldSkipRefresh

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 38 · function

```
bool IPCGChangeTracker::ShouldSkipRefresh(const UObject * InChangedObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-573194"></a>

## IPCGChangeHandler::IPCGChangeHandler

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 48 · function

```
IPCGChangeHandler::IPCGChangeHandler(FPCGTrackingManager * InOwner)
```

AST · строки 48–52

```
49 Инициализирует — : Owner(InOwner)
51 Вызывает check(Owner)
```

<a id="sym-573195"></a>

## IPCGChangeHandler::~IPCGChangeHandler

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 67 · prototype

```
IPCGChangeHandler::~IPCGChangeHandler()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573196"></a>

## IPCGChangeHandler::BeginChangeHandling

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 69 · function

```
void IPCGChangeHandler::BeginChangeHandling(const TSharedRef<FPCGChangeHandlerChange> & InChange)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-573197"></a>

## IPCGChangeHandler::HandleChange

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 70 · function

```
void IPCGChangeHandler::HandleChange(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-573198"></a>

## IPCGChangeHandler::HandleBoundedChange

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 71 · function

```
void IPCGChangeHandler::HandleBoundedChange(IPCGGraphExecutionSource * InExecutionSource,const FBox & InExecutionSourceBounds,const FBox & InChangeBounds)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-573199"></a>

## IPCGChangeHandler::EndChangeHandling

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 72 · function

```
void IPCGChangeHandler::EndChangeHandling(bool bSkipRefresh)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-573200"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 78 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TUniquePtr<IPCGChangeTracker>,FPCGCreateTrackerInstance,FPCGTrackingManager *)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (TUniquePtr<IPCGChangeTracker>,FPCGCreateTrackerInstance,FPCGTrackingManager *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-573201"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 79 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TUniquePtr<IPCGChangeHandler>,FPCGCreateHandlerInstance,FPCGTrackingManager *)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (TUniquePtr<IPCGChangeHandler>,FPCGCreateHandlerInstance,FPCGTrackingManager *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-573202"></a>

## FPCGGetExecutionSourcesFromSelectionKeyParams::FPCGGetExecutionSourcesFromSelectionKeyParams

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 86 · prototype

```
FPCGGetExecutionSourcesFromSelectionKeyParams::FPCGGetExecutionSourcesFromSelectionKeyParams()
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-573203"></a>

## FPCGGetExecutionSourcesFromSelectionKeyParams::FPCGGetExecutionSourcesFromSelectionKeyParams

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 87 · function

```
FPCGGetExecutionSourcesFromSelectionKeyParams::FPCGGetExecutionSourcesFromSelectionKeyParams(const FPCGSelectionKey & InSelectionKey,EPCGActorFilter InActorFilter)
```

AST · строки 87–92

```
88 Инициализирует — : SelectionKey(InSelectionKey) , ActorFilter(InActorFilter)
90 Пустое тело функции.
```

<a id="sym-573204"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 98 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TArray<IPCGGraphExecutionSource * >,FPCGGetExecutionSourcesFromSelectionKey,const FPCGGetExecutionSourcesFromSelectionKeyParams &)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<IPCGGraphExecutionSource * >,FPCGGetExecutionSourcesFromSelectionKey,const FPCGGetExecutionSourcesFromSelectionKeyParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-573205"></a>

## FPCGChangeTrackingRegistry::CreateChangeTrackers

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 106 · prototype

```
TArray<TUniquePtr<IPCGChangeTracker>> FPCGChangeTrackingRegistry::CreateChangeTrackers(FPCGTrackingManager * InManager) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562439)

Комментарий исходника

```
Creates the tracker instances for the FPCGTrackingManager
```

<a id="sym-573206"></a>

## FPCGChangeTrackingRegistry::CreateChangeHandlers

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 107 · prototype

```
TArray<TUniquePtr<IPCGChangeHandler>> FPCGChangeTrackingRegistry::CreateChangeHandlers(FPCGTrackingManager * InManager) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562442)

<a id="sym-573207"></a>

## FPCGChangeTrackingRegistry::RegisterTrackerFactory

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 110 · prototype

```
void FPCGChangeTrackingRegistry::RegisterTrackerFactory(FName InName,FPCGCreateTrackerInstance InTrackerFactory)
```

[Разбор связанной реализации](symbols-0563.md#sym-562437)

Комментарий исходника

```
Register/unregister custom tracker factories (allows other modules to register new trackers)
```

<a id="sym-573208"></a>

## FPCGChangeTrackingRegistry::UnregisterTrackerFactory

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 111 · prototype

```
void FPCGChangeTrackingRegistry::UnregisterTrackerFactory(FName InName)
```

[Разбор связанной реализации](symbols-0563.md#sym-562438)

<a id="sym-573209"></a>

## FPCGChangeTrackingRegistry::RegisterHandlerFactory

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 114 · prototype

```
void FPCGChangeTrackingRegistry::RegisterHandlerFactory(FName InName,FPCGCreateHandlerInstance InHandlerFactory)
```

[Разбор связанной реализации](symbols-0563.md#sym-562440)

Комментарий исходника

```
Register/unregister custom handler factories (allows other modules to register new handlers)
```

<a id="sym-573210"></a>

## FPCGChangeTrackingRegistry::UnregisterHandlerFactory

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 115 · prototype

```
void FPCGChangeTrackingRegistry::UnregisterHandlerFactory(FName InName)
```

[Разбор связанной реализации](symbols-0563.md#sym-562441)

<a id="sym-573211"></a>

## FPCGChangeTrackingRegistry::GetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 118 · prototype

```
TArray<IPCGGraphExecutionSource * > FPCGChangeTrackingRegistry::GetExecutionSourcesFromSelectionKey(const FPCGGetExecutionSourcesFromSelectionKeyParams & InParams) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562443)

<a id="sym-573212"></a>

## FPCGChangeTrackingRegistry::RegisterGetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 121 · prototype

```
void FPCGChangeTrackingRegistry::RegisterGetExecutionSourcesFromSelectionKey(UClass * InSelectedObjectClass,FPCGGetExecutionSourcesFromSelectionKey InGetExecutionSourcesFromKey)
```

[Разбор связанной реализации](symbols-0563.md#sym-562444)

Комментарий исходника

```
Register/unregister execution source resolving
```

<a id="sym-573213"></a>

## FPCGChangeTrackingRegistry::UnregisterGetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Public/ChangeTracking/PCGChangeTrackingRegistry.h, строка 122 · prototype

```
void FPCGChangeTrackingRegistry::UnregisterGetExecutionSourcesFromSelectionKey(UClass * InSelectedObjectClass)
```

[Разбор связанной реализации](symbols-0563.md#sym-562445)

<a id="sym-573214"></a>

## FPCGProceduralISMComponentDescriptor::operator =

Plugins/PCG/Source/PCG/Public/Components/PCGProceduralISMComponentDescriptor.h, строка 19 · prototype

```
FPCGProceduralISMComponentDescriptor & FPCGProceduralISMComponentDescriptor::operator =(const FPCGSoftISMComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-0563.md#sym-562539)

<a id="sym-573215"></a>

## FPCGProceduralISMComponentDescriptor::operator ==

Plugins/PCG/Source/PCG/Public/Components/PCGProceduralISMComponentDescriptor.h, строка 21 · prototype

```
bool FPCGProceduralISMComponentDescriptor::operator ==(const FPCGProceduralISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562540)

<a id="sym-573216"></a>

## FPCGProceduralISMComponentDescriptor::operator !=

Plugins/PCG/Source/PCG/Public/Components/PCGProceduralISMComponentDescriptor.h, строка 22 · function

```
bool FPCGProceduralISMComponentDescriptor::operator !=(const FPCGProceduralISMComponentDescriptor & Other) const
```

AST · строки 22–22

```
22 Возвращает !(*this == Other)
```

<a id="sym-573217"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Components/PCGProceduralISMComponentDescriptor.h, строка 24 · function

```
uint32 GetTypeHash(const FPCGProceduralISMComponentDescriptor & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Key.GetTypeHash()
```

<a id="sym-573218"></a>

## FPCGDataTypeInfoProxyForGPU::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 24 · function

```
FPCGDataTypeInfoProxyForGPU::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::ProxyForGPU)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 24–27

```
27 Возвращает true
```

<a id="sym-573219"></a>

## UPCGProxyForGPUData::Initialize

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 38 · prototype

```
void UPCGProxyForGPUData::Initialize(TSharedPtr<FPCGProxyForGPUDataCollection> InDataCollection,int InDataIndexInCollection)
```

[Разбор связанной реализации](symbols-0563.md#sym-562646)

<a id="sym-573220"></a>

## UPCGProxyForGPUData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 41 · prototype

```
UPCGProxyForGPUData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoProxyForGPU)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573221"></a>

## UPCGProxyForGPUData::CanBeSerialized

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 44 · function

```
bool UPCGProxyForGPUData::CanBeSerialized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-573222"></a>

## UPCGProxyForGPUData::IsCacheable

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 45 · function

```
bool UPCGProxyForGPUData::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-573223"></a>

## UPCGProxyForGPUData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 46 · prototype

```
void UPCGProxyForGPUData::ReleaseTransientResources(const TCHAR * InReason=nullptr)
```

[Разбор связанной реализации](symbols-0563.md#sym-562648)

<a id="sym-573224"></a>

## UPCGProxyForGPUData::GetUnderlyingDataType

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 47 · prototype

```
EPCGDataType UPCGProxyForGPUData::GetUnderlyingDataType() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562649)

<a id="sym-573225"></a>

## UPCGProxyForGPUData::GetUnderlyingDataTypeId

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 48 · prototype

```
FPCGDataTypeBaseId UPCGProxyForGPUData::GetUnderlyingDataTypeId() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562650)

<a id="sym-573226"></a>

## UPCGProxyForGPUData::GetNumElements

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 51 · prototype

```
FIntVector4 UPCGProxyForGPUData::GetNumElements() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562651)

<a id="sym-573227"></a>

## UPCGProxyForGPUData::GetInputDataCollectionInfo

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 54 · prototype

```
TSharedPtr<const FPCGProxyForGPUDataCollection> UPCGProxyForGPUData::GetInputDataCollectionInfo() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562652)

Комментарий исходника

```
Returns the GPU info. Returns null if the buffer has been discarded.
```

<a id="sym-573228"></a>

## UPCGProxyForGPUData::GetDataIndexInCollection

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 56 · prototype

```
int UPCGProxyForGPUData::GetDataIndexInCollection() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562653)

<a id="sym-573229"></a>

## UPCGProxyForGPUData::GetCPUData

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 68 · prototype

```
FReadbackResult UPCGProxyForGPUData::GetCPUData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562656)

Комментарий исходника

```
Populates a CPU data object representing the GPU data, performing a readback from GPU->CPU if required.
```

<a id="sym-573230"></a>

## UPCGProxyForGPUData::GetElementCount

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 71 · prototype

```
FIntVector4 UPCGProxyForGPUData::GetElementCount() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562654)

Комментарий исходника

```
Returns the element count for this data. Does not trigger a GPU->CPU readback.
```

<a id="sym-573231"></a>

## UPCGProxyForGPUData::GetDescription

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 74 · prototype

```
bool UPCGProxyForGPUData::GetDescription(FPCGDataDesc & OutDescription) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562655)

Комментарий исходника

```
Returns a description of this data. Does not trigger a GPU->CPU readback.
```

<a id="sym-573232"></a>

## UPCGProxyForGPUData::GetGPUInfo

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 76 · prototype

```
TSharedPtr<const FPCGProxyForGPUDataCollection> UPCGProxyForGPUData::GetGPUInfo() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562657)

<a id="sym-573233"></a>

## UPCGProxyForGPUData::GetGPUInfoMutable

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 79 · prototype

```
TSharedPtr<FPCGProxyForGPUDataCollection> UPCGProxyForGPUData::GetGPUInfoMutable() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562658)

<a id="sym-573234"></a>

## FPCGProxyForGPUDataCollection::FPCGProxyForGPUDataCollection

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 92 · prototype

```
FPCGProxyForGPUDataCollection::FPCGProxyForGPUDataCollection(TRefCountPtr<FRDGPooledBuffer> InBuffer,uint32 InBufferSizeBytes,TSharedPtr<const FPCGDataCollectionDesc> InDescription,const TArray<FString> & InStringTable)
```

[Разбор связанной реализации](symbols-0563.md#sym-562659)

<a id="sym-573235"></a>

## FPCGProxyForGPUDataCollection::GetCPUData

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 95 · prototype

```
bool FPCGProxyForGPUDataCollection::GetCPUData(FPCGContext * InContext,int32 InDataIndex,FPCGTaggedData & OutData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562660)

Комментарий исходника

```
Populates a CPU data object representing the GPU data for the given index, performing a readback from GPU->CPU if required.
```

<a id="sym-573236"></a>

## FPCGProxyForGPUDataCollection::GetBuffer

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 97 · function

```
const TRefCountPtr<FRDGPooledBuffer> & FPCGProxyForGPUDataCollection::GetBuffer() const
```

Границы Ctags · строки 97–97

```
97 Возвращает Buffer
```

<a id="sym-573237"></a>

## FPCGProxyForGPUDataCollection::GetBufferSizeBytes

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 99 · function

```
uint32 FPCGProxyForGPUDataCollection::GetBufferSizeBytes() const
```

AST · строки 99–99

```
99 Возвращает BufferSizeBytes
```

<a id="sym-573238"></a>

## FPCGProxyForGPUDataCollection::GetDescription

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 101 · function

```
TSharedPtr<const FPCGDataCollectionDesc> FPCGProxyForGPUDataCollection::GetDescription() const
```

AST · строки 101–101

```
101 Возвращает Description
```

<a id="sym-573239"></a>

## FPCGProxyForGPUDataCollection::GetStringTable

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGProxyForGPUData.h, строка 103 · function

```
const TArray<FString> & FPCGProxyForGPUDataCollection::GetStringTable() const
```

Границы Ctags · строки 103–103

```
103 Возвращает StringTable
```

<a id="sym-573240"></a>

## UPCGRawBufferData::PCG_ASSIGN_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 26 · prototype

```
UPCGRawBufferData::PCG_ASSIGN_TYPE_INFO(FPCGDataTypeInfoRawBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1633)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573241"></a>

## UPCGRawBufferData::AddToCrc

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 28 · prototype

```
void UPCGRawBufferData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573242"></a>

## UPCGRawBufferData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 29 · prototype

```
void UPCGRawBufferData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0563.md#sym-562667)

<a id="sym-573243"></a>

## UPCGRawBufferData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 30 · prototype

```
void UPCGRawBufferData::ReleaseTransientResources(const TCHAR * InRease=nullptr)
```

[Разбор связанной реализации](symbols-0563.md#sym-562668)

<a id="sym-573244"></a>

## UPCGRawBufferData::SetData

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 33 · function

```
void UPCGRawBufferData::SetData(TArray<uint32> && InData)
```

AST · строки 33–33

```
33 Записывает в Data значение MoveTemp(InData)
```

<a id="sym-573245"></a>

## UPCGRawBufferData::GetNumUint32s

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 34 · function

```
int32 UPCGRawBufferData::GetNumUint32s() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Data.Num()
```

<a id="sym-573246"></a>

## UPCGRawBufferData::GetData

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 36 · function

```
TArray<uint32> & UPCGRawBufferData::GetData()
```

Границы Ctags · строки 36–36

```
36 Возвращает Data
```

<a id="sym-573247"></a>

## UPCGRawBufferData::GetConstData

Plugins/PCG/Source/PCG/Public/Compute/Data/PCGRawBufferData.h, строка 37 · function

```
const TArray<uint32> & UPCGRawBufferData::GetConstData() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Data
```

<a id="sym-573248"></a>

## UPCGComputeDataInterface::AddDownstreamInputPin

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 26 · prototype

```
void UPCGComputeDataInterface::AddDownstreamInputPin(FName InInputPinLabel,const FName * InOptionalInputPinLabelAlias=nullptr)
```

[Разбор связанной реализации](symbols-0563.md#sym-563000)

Комментарий исходника

```
Register a downstream pin (and optionally compute graph element pin alias).
```

<a id="sym-573249"></a>

## UPCGComputeDataInterface::SetOutputPin

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 29 · prototype

```
void UPCGComputeDataInterface::SetOutputPin(FName InOutputPinLabel,const FName * InOptionalOutputPinLabelAlias=nullptr)
```

[Разбор связанной реализации](symbols-0564.md#sym-563001)

Комментарий исходника

```
Set the output pin label and label alias that this data interface is associated with.
```

<a id="sym-573250"></a>

## UPCGComputeDataInterface::SetProducerSettings

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 31 · prototype

```
void UPCGComputeDataInterface::SetProducerSettings(const UPCGSettings * InProducerSettings)
```

[Разбор связанной реализации](symbols-0564.md#sym-563002)

<a id="sym-573251"></a>

## UPCGComputeDataInterface::GetProducerSettings

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 32 · prototype

```
const UPCGSettings * UPCGComputeDataInterface::GetProducerSettings() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563003)

<a id="sym-573252"></a>

## UPCGComputeDataInterface::SetProducerKernel

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 34 · function

```
void UPCGComputeDataInterface::SetProducerKernel(TObjectPtr<const UPCGComputeKernel> InProducerKernel)
```

Выполняет присваивание ProducerKernel из InProducerKernel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в ProducerKernel значение InProducerKernel
```

<a id="sym-573253"></a>

## UPCGComputeDataInterface::GetProducerKernel

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 35 · function

```
TObjectPtr<const UPCGComputeKernel> UPCGComputeDataInterface::GetProducerKernel() const
```

AST · строки 35–35

```
35 Возвращает ProducerKernel
```

<a id="sym-573254"></a>

## UPCGComputeDataInterface::SetProducedByCPU

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 38 · function

```
void UPCGComputeDataInterface::SetProducedByCPU(bool bInProducedByCPU)
```

Выполняет присваивание bProducedByCPU из bInProducedByCPU. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bProducedByCPU значение bInProducedByCPU
```

<a id="sym-573255"></a>

## UPCGComputeDataInterface::IsProducedByCPU

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 39 · function

```
bool UPCGComputeDataInterface::IsProducedByCPU() const
```

AST · строки 39–39

```
39 Возвращает bProducedByCPU
```

<a id="sym-573256"></a>

## UPCGComputeDataInterface::SetGraphBindingIndex

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 41 · function

```
void UPCGComputeDataInterface::SetGraphBindingIndex(int32 InGraphBindingIndex)
```

Выполняет присваивание GraphBindingIndex из InGraphBindingIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в GraphBindingIndex значение InGraphBindingIndex
```

<a id="sym-573257"></a>

## UPCGComputeDataInterface::GetGraphBindingIndex

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 42 · function

```
int32 UPCGComputeDataInterface::GetGraphBindingIndex() const
```

AST · строки 42–42

```
42 Возвращает GraphBindingIndex
```

<a id="sym-573258"></a>

## UPCGComputeDataInterface::GetOutputPinLabel

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 44 · function

```
FName UPCGComputeDataInterface::GetOutputPinLabel() const
```

AST · строки 44–44

```
44 Возвращает OutputPinLabel
```

<a id="sym-573259"></a>

## UPCGComputeDataInterface::GetOutputPinLabelAlias

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 45 · function

```
FName UPCGComputeDataInterface::GetOutputPinLabelAlias() const
```

AST · строки 45–45

```
45 Возвращает OutputPinLabelAlias
```

<a id="sym-573260"></a>

## UPCGComputeDataInterface::GetDownstreamInputPinLabelAliases

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 46 · function

```
const TArray<FName> & UPCGComputeDataInterface::GetDownstreamInputPinLabelAliases() const
```

Границы Ctags · строки 46–46

```
46 Возвращает DownstreamInputPinLabelAliases
```

<a id="sym-573261"></a>

## UPCGComputeDataInterface::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 48 · prototype

```
void UPCGComputeDataInterface::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0564.md#sym-563004)

<a id="sym-573262"></a>

## UPCGComputeDataProvider::Initialize

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 84 · prototype

```
void UPCGComputeDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563005)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-573263"></a>

## UPCGComputeDataProvider::Reset

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 85 · prototype

```
void UPCGComputeDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563006)

<a id="sym-573264"></a>

## UPCGComputeDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 89 · function

```
bool UPCGComputeDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-573265"></a>

## UPCGComputeDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 92 · function

```
bool UPCGComputeDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-573266"></a>

## UPCGComputeDataProvider::PostExecute

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 95 · function

```
bool UPCGComputeDataProvider::PostExecute(UPCGDataBinding * InBinding)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-573267"></a>

## UPCGComputeDataProvider::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 98 · function

```
void UPCGComputeDataProvider::ReleaseTransientResources(const TCHAR * InReason=nullptr)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-573268"></a>

## UPCGComputeDataProvider::GetProducerSettings

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 100 · prototype

```
const UPCGSettings * UPCGComputeDataProvider::GetProducerSettings() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563007)

<a id="sym-573269"></a>

## UPCGComputeDataProvider::SetProducerSettings

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 101 · prototype

```
void UPCGComputeDataProvider::SetProducerSettings(const UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0564.md#sym-563008)

<a id="sym-573270"></a>

## UPCGComputeDataProvider::GetProducerKernel

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 103 · function

```
TObjectPtr<const UPCGComputeKernel> UPCGComputeDataProvider::GetProducerKernel() const
```

AST · строки 103–103

```
103 Возвращает ProducerKernel
```

<a id="sym-573271"></a>

## UPCGComputeDataProvider::IsProducedByCPU

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 106 · function

```
bool UPCGComputeDataProvider::IsProducedByCPU() const
```

AST · строки 106–106

```
106 Возвращает bProducedByCPU
```

<a id="sym-573272"></a>

## UPCGComputeDataProvider::GetGraphBindingIndex

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 107 · function

```
int32 UPCGComputeDataProvider::GetGraphBindingIndex() const
```

AST · строки 107–107

```
107 Возвращает GraphBindingIndex
```

<a id="sym-573273"></a>

## UPCGComputeDataProvider::GetOutputPinLabel

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 108 · function

```
FName UPCGComputeDataProvider::GetOutputPinLabel() const
```

AST · строки 108–108

```
108 Возвращает OutputPinLabel
```

<a id="sym-573274"></a>

## UPCGComputeDataProvider::GetOutputPinLabelAlias

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 109 · function

```
FName UPCGComputeDataProvider::GetOutputPinLabelAlias() const
```

AST · строки 109–109

```
109 Возвращает OutputPinLabelAlias
```

<a id="sym-573275"></a>

## UPCGComputeDataProvider::GetDownstreamInputPinLabelAliases

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 110 · function

```
const TArray<FName> & UPCGComputeDataProvider::GetDownstreamInputPinLabelAliases() const
```

Границы Ctags · строки 110–110

```
110 Возвращает DownstreamInputPinLabelAliases
```

<a id="sym-573276"></a>

## UPCGComputeDataProvider::GetGenerationCounter

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 111 · function

```
int64 UPCGComputeDataProvider::GetGenerationCounter() const
```

AST · строки 111–111

```
111 Возвращает GenerationCounter
```

<a id="sym-573277"></a>

## UPCGComputeDataProvider::NotifyProducerUploadedData

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 115 · prototype

```
void UPCGComputeDataProvider::NotifyProducerUploadedData(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563009)

<a id="sym-573278"></a>

## UPCGExportableDataInterface::SetRequiresExport

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 143 · function

```
void UPCGExportableDataInterface::SetRequiresExport(bool bInRequiresExport)
```

Выполняет присваивание bRequiresExport из bInRequiresExport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в bRequiresExport значение bInRequiresExport
```

<a id="sym-573279"></a>

## UPCGExportableDataInterface::GetRequiresExport

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 144 · function

```
bool UPCGExportableDataInterface::GetRequiresExport() const
```

AST · строки 144–144

```
144 Возвращает bRequiresExport
```

<a id="sym-573280"></a>

## UPCGExportableDataProvider::Initialize

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 159 · prototype

```
void UPCGExportableDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563010)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-573281"></a>

## UPCGExportableDataProvider::Reset

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 160 · prototype

```
void UPCGExportableDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563011)

<a id="sym-573282"></a>

## UPCGExportableDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 164 · prototype

```
bool UPCGExportableDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563012)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-573283"></a>

## UPCGExportableDataProvider::IsExportRequired

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 168 · function

```
bool UPCGExportableDataProvider::IsExportRequired() const
```

Результат определяет оператор != для левого операнда ExportMode и правого операнда EPCGExportMode::NoExport.

AST · строки 168–168

```
168 Возвращает ExportMode != EPCGExportMode::NoExport
```

<a id="sym-573284"></a>

## UPCGExportableDataProvider::GetExportMode

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 170 · function

```
EPCGExportMode UPCGExportableDataProvider::GetExportMode() const
```

AST · строки 170–170

```
170 Возвращает ExportMode
```

<a id="sym-573285"></a>

## UPCGExportableDataProvider::GetDataBinding

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 171 · function

```
UPCGDataBinding * UPCGExportableDataProvider::GetDataBinding() const
```

Возвращает результат Binding.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает Binding.Get()
```

<a id="sym-573286"></a>

## UPCGExportableDataProvider::GetPinDescription

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 172 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGExportableDataProvider::GetPinDescription() const
```

AST · строки 172–172

```
172 Возвращает PinDataDescription
```

<a id="sym-573287"></a>

## UPCGExportableDataProvider::DECLARE_EVENT

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 174 · prototype

```
UPCGExportableDataProvider::DECLARE_EVENT(UPCGExportableDataProvider,FOnDataExported)
```

Явное объявление · строки 174–174

```
Объявляет событие. Аргументы объявления — (UPCGExportableDataProvider,FOnDataExported). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-573288"></a>

## UPCGExportableDataProvider::OnDataExported_GameThread

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 175 · function

```
FOnDataExported & UPCGExportableDataProvider::OnDataExported_GameThread()
```

Границы Ctags · строки 175–175

```
175 Возвращает OnDataExported
```

<a id="sym-573289"></a>

## FPCGKernelParamLayout::IsValid

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 191 · function

```
bool FPCGKernelParamLayout::IsValid() const
```

Результат определяет оператор > для левого операнда BufferSize и правого операнда 0.

AST · строки 191–191

```
191 Возвращает BufferSize > 0
```

<a id="sym-573290"></a>

## FPCGKernelParamLayout::Build

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 194 · prototype

```
FPCGKernelParamLayout FPCGKernelParamLayout::Build(const TArray<FPCGKernelOverridableParam> & InParams)
```

[Разбор связанной реализации](symbols-0564.md#sym-563014)

Комментарий исходника

```
Compute the layout from a kernel's overridable params.
```

<a id="sym-573291"></a>

## UPCGKernelParamsDataInterface::GetClassName

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 220 · function

```
TCHAR const * UPCGKernelParamsDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGKernelParamsDataInterface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает TEXT("PCGKernelParamsDataInterface")
```

<a id="sym-573292"></a>

## UPCGKernelParamsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 221 · prototype

```
UComputeDataProvider * UPCGKernelParamsDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563016)

<a id="sym-573293"></a>

## UPCGKernelParamsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 222 · prototype

```
void UPCGKernelParamsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563017)

<a id="sym-573294"></a>

## UPCGKernelParamsDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 223 · prototype

```
void UPCGKernelParamsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563018)

<a id="sym-573295"></a>

## UPCGKernelParamsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 224 · prototype

```
void UPCGKernelParamsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563019)

<a id="sym-573296"></a>

## UPCGKernelParamsDataInterface::GetKernelParamLayout

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 228 · prototype

```
const FPCGKernelParamLayout & UPCGKernelParamsDataInterface::GetKernelParamLayout() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563015)

Комментарий исходника

```
Returns the cached param layout. Built once on first access.
```

<a id="sym-573297"></a>

## UPCGKernelParamsDataInterface::AddKernelShaderParams

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 232 · prototype

```
void UPCGKernelParamsDataInterface::AddKernelShaderParams(FShaderParametersMetadataBuilder & InOutBuilder,TArray<FShaderParametersMetadata * > & InOutNestedStructs,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563020)

Комментарий исходника

```
Add override param members to a shader parameter builder. Name strings are stored in InOutAllocations to outlive the metadata.
```

<a id="sym-573298"></a>

## UPCGKernelParamsDataProvider::Initialize

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 253 · prototype

```
void UPCGKernelParamsDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563021)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-573299"></a>

## UPCGKernelParamsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 254 · prototype

```
FComputeDataProviderRenderProxy * UPCGKernelParamsDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563024)

<a id="sym-573300"></a>

## UPCGKernelParamsDataProvider::Reset

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 255 · prototype

```
void UPCGKernelParamsDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563025)

<a id="sym-573301"></a>

## UPCGKernelParamsDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 259 · prototype

```
bool UPCGKernelParamsDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563022)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-573302"></a>

## UPCGKernelParamsDataProvider::WriteKernelParamValues

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 264 · prototype

```
void UPCGKernelParamsDataProvider::WriteKernelParamValues(uint8 * OutBuffer,const FPCGKernelParamLayout & InLayout) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563023)

Комментарий исходника

```
Write override param values into a byte buffer at offsets from the given layout. Writes one entry per CachedOverridableParam.
```

<a id="sym-573303"></a>

## FPCGKernelParamsDataProviderProxy::FPCGKernelParamsDataProviderProxy

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 277 · function

```
FPCGKernelParamsDataProviderProxy::FPCGKernelParamsDataProviderProxy(TArray<uint8> && InParameterData,uint32 InParameterStructSize)
```

AST · строки 277–280

```
278 Инициализирует — : ParameterData(MoveTemp(InParameterData)) , ParameterStructSize(InParameterStructSize)
280 Пустое тело функции.
```

<a id="sym-573304"></a>

## FPCGKernelParamsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 283 · prototype

```
bool FPCGKernelParamsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563026)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-573305"></a>

## FPCGKernelParamsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGComputeDataInterface.h, строка 284 · prototype

```
void FPCGKernelParamsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563027)

<a id="sym-573306"></a>

## UPCGRawBufferDataInterface::GetClassName

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 22 · function

```
TCHAR const * UPCGRawBufferDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGRawBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PCGRawBuffer")
```

<a id="sym-573307"></a>

## UPCGRawBufferDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 23 · prototype

```
void UPCGRawBufferDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563317)

<a id="sym-573308"></a>

## UPCGRawBufferDataInterface::GetSupportedOutputs

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 24 · prototype

```
void UPCGRawBufferDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563318)

<a id="sym-573309"></a>

## UPCGRawBufferDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 25 · prototype

```
void UPCGRawBufferDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573310"></a>

## UPCGRawBufferDataInterface::GetShaderVirtualPath

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 26 · prototype

```
TCHAR const * UPCGRawBufferDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563320)

<a id="sym-573311"></a>

## UPCGRawBufferDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 27 · prototype

```
void UPCGRawBufferDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563321)

<a id="sym-573312"></a>

## UPCGRawBufferDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 28 · prototype

```
void UPCGRawBufferDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563322)

<a id="sym-573313"></a>

## UPCGRawBufferDataInterface::GetRequiresReadback

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 29 · function

```
bool UPCGRawBufferDataInterface::GetRequiresReadback() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-573314"></a>

## UPCGRawBufferDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 30 · prototype

```
UComputeDataProvider * UPCGRawBufferDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563323)

<a id="sym-573315"></a>

## UPCGRawBufferDataInterface::GetRequiresZeroInitialization

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 33 · function

```
bool UPCGRawBufferDataInterface::GetRequiresZeroInitialization() const
```

AST · строки 33–33

```
33 Возвращает bRequiresZeroInitialization
```

<a id="sym-573316"></a>

## UPCGRawBufferDataInterface::SetRequiresZeroInitialization

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 34 · function

```
void UPCGRawBufferDataInterface::SetRequiresZeroInitialization(bool bInZeroInit)
```

Выполняет присваивание bRequiresZeroInitialization из bInZeroInit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bRequiresZeroInitialization значение bInZeroInit
```

<a id="sym-573317"></a>

## UPCGRawBufferDataProvider::Initialize

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 49 · prototype

```
void UPCGRawBufferDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0564.md#sym-563324)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-573318"></a>

## UPCGRawBufferDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 50 · prototype

```
bool UPCGRawBufferDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563325)

<a id="sym-573319"></a>

## UPCGRawBufferDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 51 · prototype

```
FComputeDataProviderRenderProxy * UPCGRawBufferDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0564.md#sym-563326)

<a id="sym-573320"></a>

## UPCGRawBufferDataProvider::Reset

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 52 · prototype

```
void UPCGRawBufferDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0564.md#sym-563329)

<a id="sym-573321"></a>

## FPCGRawBufferDataProviderProxy::FPCGRawBufferDataProviderProxy

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 85 · prototype

```
FPCGRawBufferDataProviderProxy::FPCGRawBufferDataProviderProxy(const FParams & InParams)
```

[Разбор связанной реализации](symbols-0564.md#sym-563330)

<a id="sym-573322"></a>

## FPCGRawBufferDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 88 · prototype

```
bool FPCGRawBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563331)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-573323"></a>

## FPCGRawBufferDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 89 · prototype

```
void FPCGRawBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563332)

<a id="sym-573324"></a>

## FPCGRawBufferDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 90 · prototype

```
void FPCGRawBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563333)

<a id="sym-573325"></a>

## FPCGRawBufferDataProviderProxy::GetReadbackData

Plugins/PCG/Source/PCG/Public/Compute/DataInterfaces/PCGRawBufferDataInterface.h, строка 91 · prototype

```
void FPCGRawBufferDataProviderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563334)

<a id="sym-573326"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 49 · prototype

```
ENUM_CLASS_FLAGS(EPCGExportMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-573327"></a>

## PCGComputeHelpers::GetElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 102 · prototype

```
FIntVector4 PCGComputeHelpers::GetElementCount(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563804)

Комментарий исходника

```
Gets the element count for a given data. E.g. number of points in a PointData, number of metadata entries in a ParamData, etc.
```

<a id="sym-573328"></a>

## PCGComputeHelpers::GetElementDimension

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 105 · prototype

```
EPCGElementDimension PCGComputeHelpers::GetElementDimension(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563805)

Комментарий исходника

```
Gets the element dimension for a given data. E.g. OneD for PointData, TwoD for TextureData, etc.
```

<a id="sym-573329"></a>

## PCGComputeHelpers::GetElementDimension

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 106 · prototype

```
EPCGElementDimension PCGComputeHelpers::GetElementDimension(const FPCGDataTypeIdentifier & InDataType)
```

[Разбор связанной реализации](symbols-0564.md#sym-563806)

<a id="sym-573330"></a>

## PCGComputeHelpers::GetMaxOutputDataCount

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 109 · prototype

```
int32 PCGComputeHelpers::GetMaxOutputDataCount(const FPCGDataTypeIdentifier & InDataType)
```

[Разбор связанной реализации](symbols-0564.md#sym-563807)

Комментарий исходника

```
Maximum number of data that a GPU node pin of the given type can receive/emit.
```

<a id="sym-573331"></a>

## PCGComputeHelpers::GetAllowedInputTypesList

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 112 · prototype

```
const TArray<FPCGDataTypeIdentifier> & PCGComputeHelpers::GetAllowedInputTypesList()
```

[Разбор связанной реализации](symbols-0564.md#sym-563808)

Комментарий исходника

```
PCG data types supported in GPU node inputs.
```

<a id="sym-573332"></a>

## PCGComputeHelpers::GetAllowedOutputTypesList

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 115 · prototype

```
const TArray<FPCGDataTypeIdentifier> & PCGComputeHelpers::GetAllowedOutputTypesList()
```

[Разбор связанной реализации](symbols-0564.md#sym-563809)

Комментарий исходника

```
PCG data types supported in GPU node outputs.
```

<a id="sym-573333"></a>

## PCGComputeHelpers::IsTypeAllowedAsInput

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 118 · prototype

```
bool PCGComputeHelpers::IsTypeAllowedAsInput(const FPCGDataTypeIdentifier & Type)
```

[Разбор связанной реализации](symbols-0564.md#sym-563813)

Комментарий исходника

```
True if 'Type' is valid on a GPU input pin.
```

<a id="sym-573334"></a>

## PCGComputeHelpers::IsTypeAllowedAsOutput

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 121 · prototype

```
bool PCGComputeHelpers::IsTypeAllowedAsOutput(const FPCGDataTypeIdentifier & Type)
```

[Разбор связанной реализации](symbols-0564.md#sym-563814)

Комментарий исходника

```
True if 'Type' is valid on a GPU output pin.
```

<a id="sym-573335"></a>

## PCGComputeHelpers::IsTypeAllowedInDataCollection

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 124 · prototype

```
bool PCGComputeHelpers::IsTypeAllowedInDataCollection(const FPCGDataTypeIdentifier & Type)
```

[Разбор связанной реализации](symbols-0564.md#sym-563815)

Комментарий исходника

```
True if 'Type' is valid in a GPU data collection. Some types are only supported as DataInterfaces, and cannot be uploaded in data collections.
```

<a id="sym-573336"></a>

## PCGComputeHelpers::ShouldImportAttributesFromData

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 127 · prototype

```
bool PCGComputeHelpers::ShouldImportAttributesFromData(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0564.md#sym-563816)

Комментарий исходника

```
Whether metadata attributes should be read from the given data and registered for use in GPU graphs.
```

<a id="sym-573337"></a>

## PCGComputeHelpers::LogKernelWarning

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 131 · prototype

```
void PCGComputeHelpers::LogKernelWarning(const FPCGContext * Context,const UPCGSettings * Settings,const FText & InText)
```

[Разбор связанной реализации](symbols-0564.md#sym-563817)

Комментарий исходника

```
Logs a warning on a GPU node in the graph and console.
```

<a id="sym-573338"></a>

## PCGComputeHelpers::LogKernelError

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 134 · prototype

```
void PCGComputeHelpers::LogKernelError(const FPCGContext * Context,const UPCGSettings * Settings,const FText & InText)
```

[Разбор связанной реализации](symbols-0564.md#sym-563818)

Комментарий исходника

```
Logs an error on a GPU node in the graph and console.
```

<a id="sym-573339"></a>

## PCGComputeHelpers::IsBufferSizeTooLarge

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 138 · prototype

```
bool PCGComputeHelpers::IsBufferSizeTooLarge(uint64 InBufferSizeBytes,bool bInLogError=true)
```

[Разбор связанной реализации](symbols-0564.md#sym-563819)

Комментарий исходника

```
Returns true if the given buffer size is dangerously large. Optionally emits error log.
```

<a id="sym-573340"></a>

## PCGComputeHelpers::CanPackIntoDataCollection

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 141 · prototype

```
bool PCGComputeHelpers::CanPackIntoDataCollection(const FPCGDataCollectionDesc & InDataCollectionDesc)
```

[Разбор связанной реализации](symbols-0564.md#sym-563820)

Комментарий исходника

```
True if all data descriptions share the same type and that type is allowed in a GPU data collection.
```

<a id="sym-573341"></a>

## PCGComputeHelpers::ComputeSizeBytes

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 145 · prototype

```
uint64 PCGComputeHelpers::ComputeSizeBytes(TSharedPtr<const FPCGDataCollectionDesc> InDataCollectionDesc)
```

[Разбор связанной реализации](symbols-0564.md#sym-563821)

Комментарий исходника

```
Computes total GPU memory size in bytes for a data collection descriptor, covering all output types:
data-collection types (Point, Param) via packing helpers, and non-collection types (textures, raw buffers) via element count and format.
```

<a id="sym-573342"></a>

## PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 147 · prototype

```
int32 PCGComputeHelpers::GetAttributeIdFromMetadataAttributeIndex(int32 InAttributeIndex)
```

[Разбор связанной реализации](symbols-0564.md#sym-563822)

<a id="sym-573343"></a>

## PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 148 · prototype

```
int32 PCGComputeHelpers::GetMetadataAttributeIndexFromAttributeId(int32 InAttributeId)
```

[Разбор связанной реализации](symbols-0564.md#sym-563823)

<a id="sym-573344"></a>

## PCGComputeHelpers::GetPrefixedDataLabel

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 151 · prototype

```
FString PCGComputeHelpers::GetPrefixedDataLabel(const FString & InLabel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563824)

Комментарий исходника

```
Produces the data label prefixed with PCGComputeConstants::DataLabelTagPrefix.
```

<a id="sym-573345"></a>

## PCGComputeHelpers::GetPrefixedDataLabel

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 152 · prototype

```
void PCGComputeHelpers::GetPrefixedDataLabel(const FString & InLabel,FString & OutPrefixedLabel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563825)

<a id="sym-573346"></a>

## PCGComputeHelpers::GetDataLabelResolverName

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 155 · prototype

```
FString PCGComputeHelpers::GetDataLabelResolverName(FName InPinLabel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563826)

Комментарий исходника

```
Produces the data interface name of a data label resolver.
```

<a id="sym-573347"></a>

## PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 157 · prototype

```
EPixelFormat PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat(EPCGRenderTargetFormat InRenderTargetFormat)
```

[Разбор связанной реализации](symbols-0564.md#sym-563827)

<a id="sym-573348"></a>

## PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 158 · prototype

```
EPCGRenderTargetFormat PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0564.md#sym-563828)

<a id="sym-573349"></a>

## PCGComputeHelpers::ExpandShaderTemplateForSRVUAV

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 170 · prototype

```
FString PCGComputeHelpers::ExpandShaderTemplateForSRVUAV(const FString & InTemplate)
```

[Разбор связанной реализации](symbols-0564.md#sym-563840)

Комментарий исходника

```
Processes a .ush template by expanding two directive forms:
 - {{BeginDuplicateForSRVUAV}} / {{EndDuplicateForSRVUAV}}: emit each region twice, {NameSuffix}=PCG_SRV {BufferSuffix}=SRV and {NameSuffix}=PCG_UAV {BufferSuffix}=UAV. Use for readers that work against either view.
 - {{BeginUAVOnly}} / {{EndUAVOnly}}: emit region with {NameSuffix}=PCG_UAV / {BufferSuffix}=UAV. Use for setters, atomics, and any UAV-only helper whose body calls into a duplicated reader or references the UAV buffer.

Names produced for the duplicated form should be registered C++-side via GetSRVFunction / GetUAVFunction so the suffixes stay in sync.

If the markers are missing or malformed, ensures and returns the template text unchanged.
```

<a id="sym-573350"></a>

## PCGComputeHelpers::GetSRVFunction

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 177 · prototype

```
FString PCGComputeHelpers::GetSRVFunction(const TCHAR * InBaseName)
```

[Разбор связанной реализации](symbols-0564.md#sym-563841)

Комментарий исходника

```
Builds the SRV/UAV-side function name produced by ExpandShaderTemplateForSRVUAV. Use these when populating FShaderFunctionDefinition entries that target a duplicated template region so the C++ and shader-side names stay in sync.
  GetSRVFunction(TEXT("Load")) -> "Load_PCG_SRV"
  GetUAVFunction(TEXT("Load")) -> "Load_PCG_UAV"
```

<a id="sym-573351"></a>

## PCGComputeHelpers::GetUAVFunction

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 178 · prototype

```
FString PCGComputeHelpers::GetUAVFunction(const TCHAR * InBaseName)
```

[Разбор связанной реализации](symbols-0564.md#sym-563842)

<a id="sym-573352"></a>

## PCGComputeHelpers::StripSRVUAVSuffix

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 181 · prototype

```
void PCGComputeHelpers::StripSRVUAVSuffix(FString & InOutName)
```

[Разбор связанной реализации](symbols-0564.md#sym-563843)

Комментарий исходника

```
Inverse of GetSRVFunction / GetUAVFunction: strips a trailing _PCG_SRV or _PCG_UAV suffix in place.
```

<a id="sym-573353"></a>

## PCGComputeHelpers::ConvertObjectPathToShaderFilePath

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 183 · prototype

```
void PCGComputeHelpers::ConvertObjectPathToShaderFilePath(FString & InOutPath)
```

[Разбор связанной реализации](symbols-0564.md#sym-563829)

<a id="sym-573354"></a>

## PCGComputeHelpers::CreateOutputPinDataInterface

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 196 · prototype

```
UPCGComputeDataInterface * PCGComputeHelpers::CreateOutputPinDataInterface(const FCreateDataInterfaceParams & InParams)
```

[Разбор связанной реализации](symbols-0564.md#sym-563830)

<a id="sym-573355"></a>

## PCGComputeHelpers::NotifyGPUToCPUReadback

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 198 · prototype

```
void PCGComputeHelpers::NotifyGPUToCPUReadback(UPCGDataBinding * InBinding,const UPCGComputeKernel * InKernel,const UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0564.md#sym-563832)

<a id="sym-573356"></a>

## PCGComputeHelpers::NotifyCPUToGPUUpload

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 199 · prototype

```
void PCGComputeHelpers::NotifyCPUToGPUUpload(UPCGDataBinding * InBinding,const UPCGComputeKernel * InKernel,const UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0564.md#sym-563834)

<a id="sym-573357"></a>

## PCGComputeHelpers::SanitizePinLabelForHLSL

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 202 · prototype

```
FString PCGComputeHelpers::SanitizePinLabelForHLSL(FName InLabel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563836)

Комментарий исходника

```
Sanitizes a pin label for use as a valid HLSL identifier. Replaces invalid characters with underscores and trims leading non-alpha characters.
```

<a id="sym-573358"></a>

## PCGComputeHelpers::IsValidHLSLPinLabel

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 205 · prototype

```
bool PCGComputeHelpers::IsValidHLSLPinLabel(FName InLabel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563837)

Комментарий исходника

```
Returns true if the pin label is already a valid HLSL identifier (i.e. sanitization would not change it).
```

<a id="sym-573359"></a>

## PCGComputeDummies::GetDummyFloatBuffer

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 211 · prototype

```
FRHIShaderResourceView * PCGComputeDummies::GetDummyFloatBuffer()
```

[Разбор связанной реализации](symbols-0564.md#sym-563847)

<a id="sym-573360"></a>

## PCGComputeDummies::GetDummyFloat2Buffer

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 212 · prototype

```
FRHIShaderResourceView * PCGComputeDummies::GetDummyFloat2Buffer()
```

[Разбор связанной реализации](symbols-0564.md#sym-563848)

<a id="sym-573361"></a>

## PCGComputeDummies::GetDummyFloat4Buffer

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 213 · prototype

```
FRHIShaderResourceView * PCGComputeDummies::GetDummyFloat4Buffer()
```

[Разбор связанной реализации](symbols-0564.md#sym-563849)

<a id="sym-573362"></a>

## FPCGPinReference::FPCGPinReference

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 220 · function

```
FPCGPinReference::FPCGPinReference(FName InLabel)
```

AST · строки 220–224

```
221 Инициализирует — : Kernel(nullptr) , Label(InLabel)
223 Пустое тело функции.
```

<a id="sym-573363"></a>

## FPCGPinReference::FPCGPinReference

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 227 · function

```
FPCGPinReference::FPCGPinReference(UPCGComputeKernel * InKernel,FName InLabel)
```

AST · строки 227–231

```
228 Инициализирует — : Kernel(InKernel) , Label(InLabel)
230 Пустое тело функции.
```

<a id="sym-573364"></a>

## FPCGPinReference::operator ==

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 233 · function

```
bool FPCGPinReference::operator ==(const FPCGPinReference & Other) const
```

AST · строки 233–237

```
235 Возвращает Label == Other.Label && Kernel == Other.Kernel
```

<a id="sym-573365"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 246 · prototype

```
uint32 GetTypeHash(const FPCGPinReference & In)
```

[Разбор связанной реализации](symbols-0564.md#sym-563850)

<a id="sym-573366"></a>

## FPCGKernelEdge::FPCGKernelEdge

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 251 · function

```
FPCGKernelEdge::FPCGKernelEdge(const FPCGPinReference & InUpstreamPin,const FPCGPinReference & InDownstreamPin)
```

AST · строки 251–255

```
252 Инициализирует — : UpstreamPin(InUpstreamPin) , DownstreamPin(InDownstreamPin)
254 Пустое тело функции.
```

<a id="sym-573367"></a>

## FPCGKernelEdge::IsConnectedToNodeInput

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 257 · function

```
bool FPCGKernelEdge::IsConnectedToNodeInput() const
```

Результат определяет оператор == для левого операнда UpstreamPin.Kernel и правого операнда nullptr.

AST · строки 257–257

```
257 Возвращает UpstreamPin.Kernel == nullptr
```

<a id="sym-573368"></a>

## FPCGKernelEdge::IsConnectedToNodeOutput

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 258 · function

```
bool FPCGKernelEdge::IsConnectedToNodeOutput() const
```

Результат определяет оператор == для левого операнда DownstreamPin.Kernel и правого операнда nullptr.

AST · строки 258–258

```
258 Возвращает DownstreamPin.Kernel == nullptr
```

<a id="sym-573369"></a>

## FPCGKernelEdge::GetUpstreamKernel

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 260 · function

```
UPCGComputeKernel * FPCGKernelEdge::GetUpstreamKernel() const
```

AST · строки 260–260

```
260 Возвращает UpstreamPin.Kernel
```

<a id="sym-573370"></a>

## FPCGKernelEdge::GetDownstreamKernel

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 261 · function

```
UPCGComputeKernel * FPCGKernelEdge::GetDownstreamKernel() const
```

AST · строки 261–261

```
261 Возвращает DownstreamPin.Kernel
```

<a id="sym-573371"></a>

## FPCGKernelPin::FPCGKernelPin

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 274 · prototype

```
FPCGKernelPin::FPCGKernelPin()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573372"></a>

## FPCGKernelPin::FPCGKernelPin

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 276 · function

```
FPCGKernelPin::FPCGKernelPin(int32 InKernelIndex,FName InPinLabel,bool bInIsInput)
```

AST · строки 276–281

```
277 Инициализирует — : KernelIndex(InKernelIndex) , PinLabel(InPinLabel) , bIsInput(bInIsInput)
280 Пустое тело функции.
```

<a id="sym-573373"></a>

## FPCGKernelPin::operator ==

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeCommon.h, строка 283 · prototype

```
bool FPCGKernelPin::operator ==(const FPCGKernelPin & Other) const
```

Явное объявление · строки 283–283

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-573374"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 36 · prototype

```
ENUM_CLASS_FLAGS(EPCGComputeKernelFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-573375"></a>

## FPCGKernelLogEntry::FPCGKernelLogEntry

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 51 · prototype

```
FPCGKernelLogEntry::FPCGKernelLogEntry()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573376"></a>

## FPCGKernelLogEntry::FPCGKernelLogEntry

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 53 · function

```
FPCGKernelLogEntry::FPCGKernelLogEntry(const FText & InMessage,EPCGKernelLogVerbosity InVerbosity)
```

AST · строки 53–56

```
54 Инициализирует — : Message(InMessage) , Verbosity(InVerbosity)
56 Пустое тело функции.
```

<a id="sym-573377"></a>

## UPCGComputeKernel::Initialize

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 108 · prototype

```
void UPCGComputeKernel::Initialize(const FPCGComputeKernelParams & InParams)
```

[Разбор связанной реализации](symbols-0564.md#sym-563890)

Комментарий исходника

```
Initialize kernel. Editor only as shader compilation only available in editor.
```

<a id="sym-573378"></a>

## UPCGComputeKernel::GetKernelIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 112 · function

```
int32 UPCGComputeKernel::GetKernelIndex() const
```

AST · строки 112–112

```
112 Возвращает KernelIndex
```

<a id="sym-573379"></a>

## UPCGComputeKernel::SetKernelIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 113 · function

```
void UPCGComputeKernel::SetKernelIndex(int32 InKernelIndex)
```

Выполняет присваивание KernelIndex из InKernelIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в KernelIndex значение InKernelIndex
```

<a id="sym-573380"></a>

## UPCGComputeKernel::GetSettings

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 116 · prototype

```
const UPCGSettings * UPCGComputeKernel::GetSettings() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563891)

Комментарий исходника

```
Gets settings for node associated with this kernel, if any.
```

<a id="sym-573381"></a>

## UPCGComputeKernel::GetNode

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 119 · prototype

```
const UPCGNode * UPCGComputeKernel::GetNode() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563892)

Комментарий исходника

```
Gets the PCG node associated with this kernel, if any. Stored during compilation to avoid relying on Settings->GetOuter() which fails for settings instances.
```

<a id="sym-573382"></a>

## UPCGComputeKernel::AreKernelSettingsValid

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 122 · prototype

```
bool UPCGComputeKernel::AreKernelSettingsValid(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563895)

Комментарий исходника

```
Performs settings validation and returns true if this node is suitable for execution.
```

<a id="sym-573383"></a>

## UPCGComputeKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 125 · prototype

```
bool UPCGComputeKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563896)

Комментарий исходника

```
Performs data validation and returns true if this node is suitable for deployment to the GPU.
```

<a id="sym-573384"></a>

## UPCGComputeKernel::GetCookedSource

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 129 · prototype

```
FString UPCGComputeKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563898)

Комментарий исходника

```
Produces the node specific portion of kernel shader source text, including the main entry point.
```

<a id="sym-573385"></a>

## UPCGComputeKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 132 · function

```
const TCHAR * UPCGComputeKernel::GetSourceFilePath() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–132

```
132 Возвращает nullptr
```

<a id="sym-573386"></a>

## UPCGComputeKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 135 · prototype

```
FString UPCGComputeKernel::GetEntryPoint() const
```

Явное объявление · строки 135–135

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573387"></a>

## UPCGComputeKernel::GatherAdditionalSources

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 142 · prototype

```
void UPCGComputeKernel::GatherAdditionalSources(TArray<TObjectPtr<class UComputeSource>> & OutAdditionalSources) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563899)

Комментарий исходника

```
Gathers additional compute sources referenced by this kernel.
This is preferred to directly using includes, since it allows us to detect hash diffs and recompile when additional sources are changed externally.
Note, you should not create new compute sources here, as their object names are not deterministic and will result in a new hash every time.
```

<a id="sym-573388"></a>

## UPCGComputeKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 145 · function

```
void UPCGComputeKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-573389"></a>

## UPCGComputeKernel::CreateKernelParamsDataInterface

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 148 · prototype

```
void UPCGComputeKernel::CreateKernelParamsDataInterface(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & InOutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563900)

Комментарий исходника

```
Create a UPCGKernelParamsDataInterface if this kernel has overridable params and one was not already provided by a subclass in CreateAdditionalInputDataInterfaces.
```

<a id="sym-573390"></a>

## UPCGComputeKernel::CreateAdditionalOutputDataInterfaces

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 151 · function

```
void UPCGComputeKernel::CreateAdditionalOutputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-573391"></a>

## UPCGComputeKernel::SplitGraphAtInput

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 154 · prototype

```
bool UPCGComputeKernel::SplitGraphAtInput(FName InPinLabel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563902)

Комментарий исходника

```
Whether compute graphs should be split at this input pin. Useful for overridable parameters.
```

<a id="sym-573392"></a>

## UPCGComputeKernel::SplitGraphAtOutput

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 157 · function

```
bool UPCGComputeKernel::SplitGraphAtOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-573393"></a>

## UPCGComputeKernel::AddInternalPin

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 160 · function

```
void UPCGComputeKernel::AddInternalPin(FName InPinLabel)
```

Передаёт управление InternalPinLabels.Add с аргументами InPinLabel. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает InternalPinLabels.Add(InPinLabel)
```

<a id="sym-573394"></a>

## UPCGComputeKernel::IsPinInternal

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 163 · function

```
bool UPCGComputeKernel::IsPinInternal(FName InPinLabel) const
```

Возвращает результат InternalPinLabels.Contains с аргументами InPinLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает InternalPinLabels.Contains(InPinLabel)
```

<a id="sym-573395"></a>

## UPCGComputeKernel::CreateOutputPinDataInterface

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 166 · prototype

```
UPCGComputeDataInterface * UPCGComputeKernel::CreateOutputPinDataInterface(const PCGComputeHelpers::FCreateDataInterfaceParams & InParams) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563903)

Комментарий исходника

```
Create a data interface for the given output pin.
```

<a id="sym-573396"></a>

## UPCGComputeKernel::UploadInputPinDataToGPU

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 169 · function

```
bool UPCGComputeKernel::UploadInputPinDataToGPU(FName InPinLabel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-573397"></a>

## UPCGComputeKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 173 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGComputeKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

Явное объявление · строки 173–173

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573398"></a>

## UPCGComputeKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 176 · prototype

```
int UPCGComputeKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

Явное объявление · строки 176–176

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573399"></a>

## UPCGComputeKernel::GetDataLabels

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 179 · function

```
void UPCGComputeKernel::GetDataLabels(FName InPinLabel,TArray<FString> & OutDataLabels) const
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-573400"></a>

## UPCGComputeKernel::DoesOutputPinRequireZeroInitialization

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 182 · function

```
bool UPCGComputeKernel::DoesOutputPinRequireZeroInitialization(FName InOutputPinLabel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–182

```
182 Возвращает false
```

<a id="sym-573401"></a>

## UPCGComputeKernel::AddStaticCreatedStrings

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 185 · function

```
void UPCGComputeKernel::AddStaticCreatedStrings(TArray<FString> & InOutStringTable) const
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-573402"></a>

## UPCGComputeKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 191 · function

```
void UPCGComputeKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-573403"></a>

## UPCGComputeKernel::GetThreadCountMultiplier

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 194 · function

```
uint32 UPCGComputeKernel::GetThreadCountMultiplier() const
```

AST · строки 194–194

```
194 Возвращает 1u
```

<a id="sym-573404"></a>

## UPCGComputeKernel::GetElementCountMultiplier

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 197 · function

```
uint32 UPCGComputeKernel::GetElementCountMultiplier(FName InOutputPinLabel) const
```

AST · строки 197–197

```
197 Возвращает 1u
```

<a id="sym-573405"></a>

## UPCGComputeKernel::ComputeDataDescFromPinProperties

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 200 · prototype

```
void UPCGComputeKernel::ComputeDataDescFromPinProperties(const FPCGPinPropertiesGPU & OutputPinProps,const TArrayView<const FPCGPinProperties> & InInputPinProps,UPCGDataBinding * InBinding,TSharedPtr<FPCGDataCollectionDesc> OutPinDesc) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563904)

Комментарий исходника

```
Helper to compute data descriptions when data is entirely determined by pin properties.
```

<a id="sym-573406"></a>

## UPCGComputeKernel::GetInputPins

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 202 · function

```
void UPCGComputeKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-573407"></a>

## UPCGComputeKernel::GetOutputPins

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 203 · function

```
void UPCGComputeKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-573408"></a>

## UPCGComputeKernel::GetInputPinsAndOverridablePins

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 206 · prototype

```
void UPCGComputeKernel::GetInputPinsAndOverridablePins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563909)

Комментарий исходника

```
Return the concatenation of GetInputPins() and GetOverridableParamPins().
```

<a id="sym-573409"></a>

## UPCGComputeKernel::GetCachedOverridableParams

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 208 · function

```
const TArray<FPCGKernelOverridableParam> & UPCGComputeKernel::GetCachedOverridableParams() const
```

Границы Ctags · строки 208–208

```
208 Возвращает CachedOverridableParams
```

<a id="sym-573410"></a>

## UPCGComputeKernel::GetLogDataDescriptions

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 210 · function

```
bool UPCGComputeKernel::GetLogDataDescriptions() const
```

AST · строки 210–210

```
210 Возвращает !!(PCGKernelFlags & EPCGComputeKernelFlags::LogDataDescriptions)
```

<a id="sym-573411"></a>

## UPCGComputeKernel::HasStaticValidationErrors

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 212 · function

```
bool UPCGComputeKernel::HasStaticValidationErrors() const
```

AST · строки 212–212

```
212 Возвращает !!(PCGKernelFlags & EPCGComputeKernelFlags::HasStaticValidationErrors)
```

<a id="sym-573412"></a>

## UPCGComputeKernel::RequiresPostTLASBuildExecutionGroup

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 215 · prototype

```
bool UPCGComputeKernel::RequiresPostTLASBuildExecutionGroup() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563893)

Комментарий исходника

```
True if this compute kernel must run after the TLAS is built. This will force the entire compute graph to execute in this group.
```

<a id="sym-573413"></a>

## UPCGComputeKernel::EnableRepeatDispatch

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 218 · function

```
void UPCGComputeKernel::EnableRepeatDispatch()
```

AST · строки 218–218

```
218 Обновляет PCGKernelFlags операцией |= с EPCGComputeKernelFlags::RepeatDispatchForProfiling
```

<a id="sym-573414"></a>

## UPCGComputeKernel::ShouldRepeatDispatch

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 221 · function

```
bool UPCGComputeKernel::ShouldRepeatDispatch() const
```

AST · строки 221–221

```
221 Возвращает !!(PCGKernelFlags & EPCGComputeKernelFlags::RepeatDispatchForProfiling)
```

<a id="sym-573415"></a>

## UPCGComputeKernel::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 224 · prototype

```
void UPCGComputeKernel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0564.md#sym-563894)

<a id="sym-573416"></a>

## UPCGComputeKernel::InitializeInternal

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 229 · function

```
void UPCGComputeKernel::InitializeInternal()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-573417"></a>

## UPCGComputeKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 232 · prototype

```
bool UPCGComputeKernel::PerformStaticValidation()
```

[Разбор связанной реализации](symbols-0564.md#sym-563910)

Комментарий исходника

```
Performs validation on compile time information (e.g. Node, Settings, etc.). Caches validation errors/warnings.
```

<a id="sym-573418"></a>

## UPCGComputeKernel::AddStaticLogEntry

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 235 · function

```
void UPCGComputeKernel::AddStaticLogEntry(ArgsType &&...Args)
```

AST · строки 235–238

```
237 Вызывает StaticLogEntries.Emplace(Forward<ArgsType>(Args)...)
```

<a id="sym-573419"></a>

## UPCGComputeKernel::ValidatePCGNode

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 241 · prototype

```
bool UPCGComputeKernel::ValidatePCGNode(TArray<FPCGKernelLogEntry> & OutLogEntries) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563911)

Комментарий исходника

```
Do any validation of the PCG node. Returns true if node is valid and GPU execution can proceed.
```

<a id="sym-573420"></a>

## UPCGComputeKernel::AreInputEdgesValid

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 244 · prototype

```
bool UPCGComputeKernel::AreInputEdgesValid(TArray<FPCGKernelLogEntry> & OutLogEntries) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563912)

Комментарий исходника

```
Validate input edges, for example checking connected pin types are compatible.
```

<a id="sym-573421"></a>

## UPCGComputeKernel::GetOverridableParamPins

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 248 · prototype

```
void UPCGComputeKernel::GetOverridableParamPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563913)

Комментарий исходника

```
Collects all param pins which are overridable on the GPU.
```

<a id="sym-573422"></a>

## UPCGComputeKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 286 · prototype

```
bool UPCGComputeKernel::IsKernelDataValid(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563897)

<a id="sym-573423"></a>

## PCGComputeKernel::GetDefaultAdditionalSourcePaths

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeKernel.h, строка 291 · prototype

```
TConstArrayView<FSoftObjectPath> PCGComputeKernel::GetDefaultAdditionalSourcePaths()
```

[Разбор связанной реализации](symbols-0564.md#sym-563889)

<a id="sym-573424"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGComputeSourceModified,const UPCGComputeSource *)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGComputeSourceModified,const UPCGComputeSource *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-573425"></a>

## UPCGComputeSource::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 26 · prototype

```
void UPCGComputeSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0564.md#sym-563916)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-573426"></a>

## UPCGComputeSource::PostEditUndo

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 27 · prototype

```
void UPCGComputeSource::PostEditUndo()
```

[Разбор связанной реализации](symbols-0564.md#sym-563917)

<a id="sym-573427"></a>

## UPCGComputeSource::GetSource

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 32 · prototype

```
UE_API FString UPCGComputeSource::GetSource() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563918)

Комментарий исходника

```
~ Begin UComputeSource Interface.
```

<a id="sym-573428"></a>

## UPCGComputeSource::GetVirtualPath

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 33 · prototype

```
UE_API FString UPCGComputeSource::GetVirtualPath() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563919)

<a id="sym-573429"></a>

## UPCGComputeSource::GetDeclarationsText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 38 · function

```
FString UPCGComputeSource::GetDeclarationsText() const
```

AST · строки 38–38

```
38 Возвращает {}
```

<a id="sym-573430"></a>

## UPCGComputeSource::GetSourceText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 39 · function

```
FString UPCGComputeSource::GetSourceText() const
```

Возвращает результат GetSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает GetSource()
```

<a id="sym-573431"></a>

## UPCGComputeSource::GetFunctionsText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 40 · function

```
FString UPCGComputeSource::GetFunctionsText() const
```

AST · строки 40–40

```
40 Возвращает {}
```

<a id="sym-573432"></a>

## UPCGComputeSource::SetSourceText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 41 · prototype

```
void UPCGComputeSource::SetSourceText(const FString & InText)
```

[Разбор связанной реализации](symbols-0564.md#sym-563920)

<a id="sym-573433"></a>

## UPCGComputeSource::SetFunctionsText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 42 · function

```
void UPCGComputeSource::SetFunctionsText(const FString & InText)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-573434"></a>

## UPCGComputeSource::IsReadOnly

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 43 · function

```
bool UPCGComputeSource::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-573435"></a>

## UPCGComputeSource::SetSource

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 46 · prototype

```
UE_API void UPCGComputeSource::SetSource(const FString & InSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-573436"></a>

## UPCGComputeSource::GetShaderText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 61 · function

```
FString UPCGComputeSource::GetShaderText() const
```

Возвращает результат GetSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает GetSource()
```

<a id="sym-573437"></a>

## UPCGComputeSource::GetShaderFunctionsText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 63 · function

```
FString UPCGComputeSource::GetShaderFunctionsText() const
```

AST · строки 63–63

```
63 Возвращает {}
```

<a id="sym-573438"></a>

## UPCGComputeSource::SetShaderFunctionsText

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 65 · function

```
void UPCGComputeSource::SetShaderFunctionsText(const FString & InText)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-573439"></a>

## UPCGComputeSource::IsShaderTextReadOnly

Plugins/PCG/Source/PCG/Public/Compute/PCGComputeSource.h, строка 67 · function

```
bool UPCGComputeSource::IsShaderTextReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-573440"></a>

## FPCGDataToDebug::FPCGDataToDebug

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 49 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGDataToDebug::FPCGDataToDebug()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573441"></a>

## FPCGDataToDebug::FPCGDataToDebug

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 50 · prototype

```
FPCGDataToDebug::FPCGDataToDebug(const FPCGDataToDebug & Other)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573442"></a>

## FPCGDataToDebug::operator =

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 51 · prototype

```
FPCGDataToDebug & FPCGDataToDebug::operator =(const FPCGDataToDebug & Other)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-573443"></a>

## UPCGDataBinding::Initialize

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 84 · prototype

```
void UPCGDataBinding::Initialize(const UPCGComputeGraph * InComputeGraph,FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0564.md#sym-563921)

Комментарий исходника

```
Pre-initialization, set up pointers and store input data.
```

<a id="sym-573444"></a>

## UPCGDataBinding::InitializeTables

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 87 · prototype

```
void UPCGDataBinding::InitializeTables(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0564.md#sym-563922)

Комментарий исходника

```
Initialization look up tables from input data.
```

<a id="sym-573445"></a>

## UPCGDataBinding::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 90 · prototype

```
void UPCGDataBinding::ReleaseTransientResources()
```

[Разбор связанной реализации](symbols-0564.md#sym-563923)

Комментарий исходника

```
Clear state and release any handles to resources such as GPU buffers.
```

<a id="sym-573446"></a>

## UPCGDataBinding::GetAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 92 · function

```
int32 UPCGDataBinding::GetAttributeId(const FPCGKernelAttributeKey & InAttribute) const
```

AST · строки 92–92

```
92 Вызывает ensure(bTablesInitialized)
92 Возвращает AttributeTable.GetAttributeId(InAttribute)
```

<a id="sym-573447"></a>

## UPCGDataBinding::GetAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 93 · function

```
int32 UPCGDataBinding::GetAttributeId(FPCGAttributeIdentifier InIdentifier,EPCGKernelAttributeType InType) const
```

AST · строки 93–93

```
93 Вызывает ensure(bTablesInitialized)
93 Возвращает AttributeTable.GetAttributeId(InIdentifier, InType)
```

<a id="sym-573448"></a>

## UPCGDataBinding::GetAttributeTableSize

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 95 · function

```
int32 UPCGDataBinding::GetAttributeTableSize() const
```

Возвращает результат AttributeTable.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает AttributeTable.Num()
```

<a id="sym-573449"></a>

## UPCGDataBinding::GetStringTable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 98 · function

```
const TArray<FString> & UPCGDataBinding::GetStringTable() const
```

Границы Ctags · строки 98–98

```
98 Вызывает ensure(bTablesInitialized)
98 Возвращает StringTable
```

<a id="sym-573450"></a>

## UPCGDataBinding::PrimeDataDescriptionCache

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 101 · prototype

```
void UPCGDataBinding::PrimeDataDescriptionCache()
```

[Разбор связанной реализации](symbols-0564.md#sym-563924)

Комментарий исходника

```
Computes a description of data for every pin in the compute graph and caches it.
```

<a id="sym-573451"></a>

## UPCGDataBinding::IsDataDescriptionCachePrimed

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 103 · function

```
bool UPCGDataBinding::IsDataDescriptionCachePrimed() const
```

AST · строки 103–103

```
103 Возвращает bIsDataDescriptionCachePrimed
```

<a id="sym-573452"></a>

## UPCGDataBinding::FlushDataDescriptionCache

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 106 · prototype

```
void UPCGDataBinding::FlushDataDescriptionCache()
```

[Разбор связанной реализации](symbols-0564.md#sym-563925)

Комментарий исходника

```
Flushes computed data descriptions. Subsequent attempts to retrieve from the cache will trigger errors.
```

<a id="sym-573453"></a>

## UPCGDataBinding::ComputeKernelPinDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 109 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::ComputeKernelPinDataDesc(const FPCGKernelPin & InKernelPin)
```

[Разбор связанной реализации](symbols-0564.md#sym-563926)

Комментарий исходника

```
Computes a description of data for a single pin in the compute graph and caches it.
```

<a id="sym-573454"></a>

## UPCGDataBinding::ComputeKernelBindingDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 110 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::ComputeKernelBindingDataDesc(int32 InGraphBindingIndex)
```

[Разбор связанной реализации](symbols-0564.md#sym-563927)

<a id="sym-573455"></a>

## UPCGDataBinding::GetCachedKernelPinDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 113 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::GetCachedKernelPinDataDesc(const UPCGComputeKernel * InKernel,FName InPinLabel,bool bIsInput) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563928)

Комментарий исходника

```
Get description of data produced by a pin.
```

<a id="sym-573456"></a>

## UPCGDataBinding::GetCachedKernelPinDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 114 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataBinding::GetCachedKernelPinDataDesc(int32 InGraphBindingIndex) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563929)

<a id="sym-573457"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 116 · prototype

```
void UPCGDataBinding::ReceiveDataFromGPU_GameThread(UPCGData * InData,const UPCGSettings * InProducerSettings,EPCGExportMode InExportMode,FName InPinLabel,FName InPinLabelAlias,const FPCGDataDesc & InDataDesc)
```

[Разбор связанной реализации](symbols-0564.md#sym-563930)

<a id="sym-573458"></a>

## UPCGDataBinding::GetSourceBufferAttributeToGraphAttributeIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 122 · prototype

```
const TMap<FSourceBufferAndAttributeIndex,int32> & UPCGDataBinding::GetSourceBufferAttributeToGraphAttributeIndex() const
```

Комментарий исходника

```
Get map from source buffer and source buffer attribute index to this-graph attribute index.
```

<a id="sym-573459"></a>

## UPCGDataBinding::GetGraphAttributeToSourceBufferAttributeIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 125 · prototype

```
const TMap<FGraphAttributeIndexAndSourceBuffer,int32> & UPCGDataBinding::GetGraphAttributeToSourceBufferAttributeIndex() const
```

Комментарий исходника

```
Get map from this-graph attribute index and upstream source buffer to upstream attribute index.
```

<a id="sym-573460"></a>

## UPCGDataBinding::GetSourceBufferToGraphStringKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 130 · prototype

```
const TMap<FSourceBufferAndStringKey,int32> & UPCGDataBinding::GetSourceBufferToGraphStringKey() const
```

Комментарий исходника

```
Map from string key value in graph to the key value for this string in the source buffer.
```

<a id="sym-573461"></a>

## UPCGDataBinding::GetGraphToSourceBufferStringKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 133 · prototype

```
const TMap<FSourceBufferAndStringKey,int32> & UPCGDataBinding::GetGraphToSourceBufferStringKey() const
```

Комментарий исходника

```
Map from string key value in source buffer to the key value usable in this graph.
```

<a id="sym-573462"></a>

## UPCGDataBinding::GetExecutionSource

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 135 · prototype

```
IPCGGraphExecutionSource * UPCGDataBinding::GetExecutionSource() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563935)

<a id="sym-573463"></a>

## UPCGDataBinding::GetFirstInputDataIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 138 · prototype

```
int32 UPCGDataBinding::GetFirstInputDataIndex(const UPCGComputeKernel * InKernel,FName InPinLabel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563936)

Комментарий исходника

```
Helper to get index in input data collection of the first data item for the given kernel and input pin label.
```

<a id="sym-573464"></a>

## UPCGDataBinding::GetPinInputDataIndices

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 141 · prototype

```
TArray<int32> UPCGDataBinding::GetPinInputDataIndices(const UPCGComputeKernel * InKernel,FName InPinLabel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563938)

Комментарий исходника

```
Returns indices of data in the input data collection arriving on the given kernel pin.
```

<a id="sym-573465"></a>

## UPCGDataBinding::ReadbackInputDataToCPU

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 146 · prototype

```
bool UPCGDataBinding::ReadbackInputDataToCPU(int32 InInputDataIndex)
```

[Разбор связанной реализации](symbols-0564.md#sym-563939)

Комментарий исходника

```
If there is a GPU proxy at the given index of the input data collection, triggers a readback and replaces the data item with CPU data if readback succeeds.
Returns false while readback is in progress.
```

<a id="sym-573466"></a>

## UPCGDataBinding::DebugLogDataDescriptions

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 148 · prototype

```
void UPCGDataBinding::DebugLogDataDescriptions() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563960)

<a id="sym-573467"></a>

## UPCGDataBinding::InitializeKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 153 · prototype

```
bool UPCGDataBinding::InitializeKernelParams(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0564.md#sym-563940)

Комментарий исходника

```
Initialize the kernel params cache. Performs readbacks of overridable params that require it, and caches all values for quick access from kernels and data providers.
Returns false while readback is in progress.
```

<a id="sym-573468"></a>

## UPCGDataBinding::GetCachedKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 156 · prototype

```
const FPCGKernelParams * UPCGDataBinding::GetCachedKernelParams(const UPCGComputeKernel * InKernel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563941)

Комментарий исходника

```
Look up the cached parameter struct for a kernel.
```

<a id="sym-573469"></a>

## UPCGDataBinding::GetCachedKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 157 · prototype

```
const FPCGKernelParams * UPCGDataBinding::GetCachedKernelParams(int32 InKernelIndex) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563942)

<a id="sym-573470"></a>

## UPCGDataBinding::GetContextHandle

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 159 · function

```
TWeakPtr<FPCGContextHandle> UPCGDataBinding::GetContextHandle() const
```

AST · строки 159–159

```
159 Возвращает ContextHandle
```

<a id="sym-573471"></a>

## UPCGDataBinding::GetDataToDebugMutable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 161 · prototype

```
TArray<FPCGDataToDebug> & UPCGDataBinding::GetDataToDebugMutable()
```

[Разбор связанной реализации](symbols-0564.md#sym-563943)

<a id="sym-573472"></a>

## UPCGDataBinding::GetDataToInspectMutable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 162 · prototype

```
TArray<FPCGDataToDebug> & UPCGDataBinding::GetDataToInspectMutable()
```

[Разбор связанной реализации](symbols-0564.md#sym-563944)

<a id="sym-573473"></a>

## UPCGDataBinding::AddCompletedMeshSpawnerKernel

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 164 · prototype

```
void UPCGDataBinding::AddCompletedMeshSpawnerKernel(TObjectPtr<const UComputeKernel> InCompletedMeshSpawnerKernel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563945)

<a id="sym-573474"></a>

## UPCGDataBinding::IsMeshSpawnerKernelComplete

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 165 · prototype

```
bool UPCGDataBinding::IsMeshSpawnerKernelComplete(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563946)

<a id="sym-573475"></a>

## UPCGDataBinding::AddMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 167 · prototype

```
void UPCGDataBinding::AddMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel,const FPCGSpawnerPrimitives & Primitives)
```

[Разбор связанной реализации](symbols-0564.md#sym-563947)

<a id="sym-573476"></a>

## UPCGDataBinding::AddMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 168 · prototype

```
void UPCGDataBinding::AddMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel,FPCGSpawnerPrimitives && Primitives)
```

[Разбор связанной реализации](symbols-0564.md#sym-563948)

<a id="sym-573477"></a>

## UPCGDataBinding::FindOrAddMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 169 · prototype

```
FPCGSpawnerPrimitives & UPCGDataBinding::FindOrAddMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563949)

<a id="sym-573478"></a>

## UPCGDataBinding::FindMeshSpawnerPrimitives

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 170 · prototype

```
FPCGSpawnerPrimitives * UPCGDataBinding::FindMeshSpawnerPrimitives(TObjectPtr<const UComputeKernel> InMeshSpawnerKernel)
```

[Разбор связанной реализации](symbols-0564.md#sym-563950)

<a id="sym-573479"></a>

## UPCGDataBinding::GetComputeGraph

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 172 · prototype

```
const UPCGComputeGraph * UPCGDataBinding::GetComputeGraph() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563951)

<a id="sym-573480"></a>

## UPCGDataBinding::GetInputDataCollection

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 174 · prototype

```
const FPCGDataCollection & UPCGDataBinding::GetInputDataCollection() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563952)

<a id="sym-573481"></a>

## UPCGDataBinding::GetInputDataCollectionMutable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 175 · prototype

```
FPCGDataCollection & UPCGDataBinding::GetInputDataCollectionMutable()
```

[Разбор связанной реализации](symbols-0564.md#sym-563953)

<a id="sym-573482"></a>

## UPCGDataBinding::GetOutputDataCollection

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 177 · prototype

```
const FPCGDataCollection & UPCGDataBinding::GetOutputDataCollection() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563954)

<a id="sym-573483"></a>

## UPCGDataBinding::GetMaxNumCullingCells

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 180 · prototype

```
FIntVector UPCGDataBinding::GetMaxNumCullingCells(int32 InCullingCellExtent) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563955)

Комментарий исходника

```
Compute how many culling cells are needed to cover the current generation volume.
```

<a id="sym-573484"></a>

## UPCGDataBinding::AddInputDataAttributesToTable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 184 · prototype

```
void UPCGDataBinding::AddInputDataAttributesToTable()
```

[Разбор связанной реализации](symbols-0564.md#sym-563956)

Комментарий исходника

```
Loop over all metadata attributes in all input data ensure all attributes are registered in attribute table.
```

<a id="sym-573485"></a>

## UPCGDataBinding::AddInputDataStringsToTable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 185 · prototype

```
void UPCGDataBinding::AddInputDataStringsToTable()
```

[Разбор связанной реализации](symbols-0564.md#sym-563957)

<a id="sym-573486"></a>

## UPCGDataBinding::AddInputDataTagsToTable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 186 · prototype

```
void UPCGDataBinding::AddInputDataTagsToTable()
```

[Разбор связанной реализации](symbols-0564.md#sym-563959)

<a id="sym-573487"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 248 · prototype

```
void UPCGDataBinding::ReceiveDataFromGPU_GameThread(UPCGData * InData,const UPCGSettings * InProducerSettings,EPCGExportMode InExportMode,FName InPinLabel,FName InPinLabelAlias)
```

[Разбор связанной реализации](symbols-0564.md#sym-563961)

<a id="sym-573488"></a>

## UPCGDataBinding::ReceiveDataFromGPU_GameThread

Plugins/PCG/Source/PCG/Public/Compute/PCGDataBinding.h, строка 250 · prototype

```
void UPCGDataBinding::ReceiveDataFromGPU_GameThread(UPCGData * InData,const UPCGSettings * InProducerSettings,EPCGExportMode InExportMode,FName InPinLabel,FName InPinLabelAlias,const TSet<FString> & AdditionalTags)
```

[Разбор связанной реализации](symbols-0564.md#sym-563962)

<a id="sym-573489"></a>

## FPCGKernelAttributeKey::FPCGKernelAttributeKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 42 · prototype

```
FPCGKernelAttributeKey::FPCGKernelAttributeKey()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573490"></a>

## FPCGKernelAttributeKey::FPCGKernelAttributeKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 44 · function

```
FPCGKernelAttributeKey::FPCGKernelAttributeKey(FPCGAttributeIdentifier InIdentifier,EPCGKernelAttributeType InType)
```

AST · строки 44–47

```
45 Инициализирует — : Identifier(InIdentifier) , Type(InType)
47 Пустое тело функции.
```

<a id="sym-573491"></a>

## FPCGKernelAttributeKey::FPCGKernelAttributeKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 49 · prototype

```
FPCGKernelAttributeKey::FPCGKernelAttributeKey(const FPCGAttributePropertySelector & InSelector,EPCGKernelAttributeType InType)
```

[Разбор связанной реализации](symbols-0564.md#sym-563966)

<a id="sym-573492"></a>

## FPCGKernelAttributeKey::GetIdentifier

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 51 · function

```
const FPCGAttributeIdentifier & FPCGKernelAttributeKey::GetIdentifier() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Identifier
```

<a id="sym-573493"></a>

## FPCGKernelAttributeKey::GetType

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 52 · function

```
EPCGKernelAttributeType FPCGKernelAttributeKey::GetType() const
```

AST · строки 52–52

```
52 Возвращает Type
```

<a id="sym-573494"></a>

## FPCGKernelAttributeKey::UpdateIdentifierFromSelector

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 55 · prototype

```
bool FPCGKernelAttributeKey::UpdateIdentifierFromSelector()
```

[Разбор связанной реализации](symbols-0564.md#sym-563968)

Комментарий исходника

```
To be called everytime the Selector changes, to update the Identifier. Return true if it has changed.
```

<a id="sym-573495"></a>

## FPCGKernelAttributeKey::IsValid

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 57 · prototype

```
bool FPCGKernelAttributeKey::IsValid() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563969)

<a id="sym-573496"></a>

## FPCGKernelAttributeKey::operator ==

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 59 · prototype

```
bool FPCGKernelAttributeKey::operator ==(const FPCGKernelAttributeKey & Other) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563970)

<a id="sym-573497"></a>

## FPCGKernelAttributeKey::SetSelector

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 64 · prototype

```
void FPCGKernelAttributeKey::SetSelector(const FPCGAttributePropertySelector & InSelector)
```

[Разбор связанной реализации](symbols-0564.md#sym-563967)

<a id="sym-573498"></a>

## FPCGKernelAttributeTable::FPCGKernelAttributeTable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 85 · prototype

```
FPCGKernelAttributeTable::FPCGKernelAttributeTable()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573499"></a>

## FPCGKernelAttributeTable::GetAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 87 · prototype

```
int32 FPCGKernelAttributeTable::GetAttributeId(const FPCGKernelAttributeKey & InAttribute) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563972)

<a id="sym-573500"></a>

## FPCGKernelAttributeTable::GetAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 89 · prototype

```
int32 FPCGKernelAttributeTable::GetAttributeId(FPCGAttributeIdentifier InIdentifier,EPCGKernelAttributeType InType) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563973)

<a id="sym-573501"></a>

## FPCGKernelAttributeTable::AddAttribute

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 92 · prototype

```
int32 FPCGKernelAttributeTable::AddAttribute(const FPCGKernelAttributeKey & Key)
```

[Разбор связанной реализации](symbols-0564.md#sym-563974)

Комментарий исходника

```
Adds an attribute of given name and type. Returns index or INDEX_NONE if add failed (happens if max table size reached).
```

<a id="sym-573502"></a>

## FPCGKernelAttributeTable::AddAttribute

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 93 · prototype

```
int32 FPCGKernelAttributeTable::AddAttribute(FPCGAttributeIdentifier InIdentifier,EPCGKernelAttributeType InType)
```

[Разбор связанной реализации](symbols-0564.md#sym-563975)

<a id="sym-573503"></a>

## FPCGKernelAttributeTable::AddAttributeAssumeUnique

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 96 · prototype

```
int32 FPCGKernelAttributeTable::AddAttributeAssumeUnique(const FPCGKernelAttributeKey & Key)
```

[Разбор связанной реализации](symbols-0564.md#sym-563976)

Комментарий исходника

```
Caller must not insert the same key twice.
```

<a id="sym-573504"></a>

## FPCGKernelAttributeTable::Num

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 98 · function

```
int32 FPCGKernelAttributeTable::Num() const
```

Возвращает результат AttributeTable.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает AttributeTable.Num()
```

<a id="sym-573505"></a>

## FPCGKernelAttributeTable::Empty

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 100 · function

```
void FPCGKernelAttributeTable::Empty()
```

Передаёт управление AttributeTable.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает AttributeTable.Empty()
```

<a id="sym-573506"></a>

## FPCGKernelAttributeTable::Reserve

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 102 · function

```
void FPCGKernelAttributeTable::Reserve(int32 InCapacity)
```

Передаёт управление AttributeTable.Reserve с аргументами InCapacity. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает AttributeTable.Reserve(InCapacity)
```

<a id="sym-573507"></a>

## FPCGKernelAttributeTable::Shrink

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 103 · function

```
void FPCGKernelAttributeTable::Shrink()
```

Передаёт управление AttributeTable.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает AttributeTable.Shrink()
```

<a id="sym-573508"></a>

## FPCGKernelAttributeTable::GetAttributeKeyToIndex

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 108 · prototype

```
FAttributeKeyToIndexMap FPCGKernelAttributeTable::GetAttributeKeyToIndex() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563977)

Комментарий исходника

```
Export a map of keys to attribute indices.
```

<a id="sym-573509"></a>

## FPCGKernelAttributeTable::DebugLog

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 111 · prototype

```
void FPCGKernelAttributeTable::DebugLog() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563978)

<a id="sym-573510"></a>

## FPCGKernelAttributeDesc::FPCGKernelAttributeDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 123 · prototype

```
FPCGKernelAttributeDesc::FPCGKernelAttributeDesc()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573511"></a>

## FPCGKernelAttributeDesc::FPCGKernelAttributeDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 125 · function

```
FPCGKernelAttributeDesc::FPCGKernelAttributeDesc(int32 InAttributeId,EPCGKernelAttributeType InAttributeType,FPCGAttributeIdentifier InAttributeIdentifier)
```

AST · строки 125–129

```
126 Инициализирует — : AttributeId(InAttributeId) , AttributeKey(InAttributeIdentifier, InAttributeType)
128 Пустое тело функции.
```

<a id="sym-573512"></a>

## FPCGKernelAttributeDesc::FPCGKernelAttributeDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 131 · function

```
FPCGKernelAttributeDesc::FPCGKernelAttributeDesc(int32 InAttributeId,EPCGKernelAttributeType InAttributeType,FPCGAttributeIdentifier InAttributeIdentifier,const TArray<int32> * InUniqueStringKeys)
```

AST · строки 131–139

```
132 Инициализирует — : AttributeId(InAttributeId) , AttributeKey(InAttributeIdentifier, InAttributeType)
135 Если (InUniqueStringKeys)
137   Записывает в UniqueStringKeys значение *InUniqueStringKeys
```

<a id="sym-573513"></a>

## FPCGKernelAttributeDesc::GetAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 141 · function

```
int32 FPCGKernelAttributeDesc::GetAttributeId() const
```

AST · строки 141–141

```
141 Возвращает AttributeId
```

<a id="sym-573514"></a>

## FPCGKernelAttributeDesc::SetAttributeId

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 142 · prototype

```
void FPCGKernelAttributeDesc::SetAttributeId(int32 InAttributeId)
```

[Разбор связанной реализации](symbols-0564.md#sym-563979)

<a id="sym-573515"></a>

## FPCGKernelAttributeDesc::GetAttributeKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 144 · function

```
const FPCGKernelAttributeKey & FPCGKernelAttributeDesc::GetAttributeKey() const
```

Границы Ctags · строки 144–144

```
144 Возвращает AttributeKey
```

<a id="sym-573516"></a>

## FPCGKernelAttributeDesc::AddUniqueStringKeys

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 146 · prototype

```
void FPCGKernelAttributeDesc::AddUniqueStringKeys(const TArray<int32> & InOtherStringKeys)
```

[Разбор связанной реализации](symbols-0564.md#sym-563980)

<a id="sym-573517"></a>

## FPCGKernelAttributeDesc::SetStringKeys

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 147 · prototype

```
void FPCGKernelAttributeDesc::SetStringKeys(const TConstArrayView<int32> & InStringKeys)
```

[Разбор связанной реализации](symbols-0564.md#sym-563981)

<a id="sym-573518"></a>

## FPCGKernelAttributeDesc::GetUniqueStringKeys

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 148 · function

```
const TArray<int32> & FPCGKernelAttributeDesc::GetUniqueStringKeys() const
```

Границы Ctags · строки 148–148

```
148 Возвращает UniqueStringKeys
```

<a id="sym-573519"></a>

## FPCGKernelAttributeDesc::operator ==

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 150 · prototype

```
bool FPCGKernelAttributeDesc::operator ==(const FPCGKernelAttributeDesc & Other) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563982)

<a id="sym-573520"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 165 · prototype

```
FPCGDataDesc::FPCGDataDesc()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573521"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 166 · prototype

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,int32 InElementCount)
```

[Разбор связанной реализации](symbols-0564.md#sym-563983)

<a id="sym-573522"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 167 · prototype

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,FIntPoint InElementCount)
```

[Разбор связанной реализации](symbols-0564.md#sym-563984)

<a id="sym-573523"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 168 · prototype

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,FIntVector3 InElementCount)
```

[Разбор связанной реализации](symbols-0564.md#sym-563985)

<a id="sym-573524"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 169 · prototype

```
FPCGDataDesc::FPCGDataDesc(FPCGDataTypeIdentifier InType,FIntVector4 InElementCount)
```

[Разбор связанной реализации](symbols-0564.md#sym-563986)

<a id="sym-573525"></a>

## FPCGDataDesc::FPCGDataDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 170 · prototype

```
FPCGDataDesc::FPCGDataDesc(const FPCGTaggedData & InTaggedData,const UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0564.md#sym-563987)

<a id="sym-573526"></a>

## FPCGDataDesc::HasElementsMetadataDomainAttributes

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 172 · prototype

```
bool FPCGDataDesc::HasElementsMetadataDomainAttributes() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563989)

<a id="sym-573527"></a>

## FPCGDataDesc::ContainsAttribute

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 174 · prototype

```
bool FPCGDataDesc::ContainsAttribute(FPCGAttributeIdentifier InAttributeIdentifier) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563991)

<a id="sym-573528"></a>

## FPCGDataDesc::ContainsAttribute

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 176 · prototype

```
bool FPCGDataDesc::ContainsAttribute(FPCGAttributeIdentifier InAttributeIdentifier,EPCGKernelAttributeType InAttributeType) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563993)

<a id="sym-573529"></a>

## FPCGDataDesc::AddAttribute

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 178 · prototype

```
void FPCGDataDesc::AddAttribute(FPCGKernelAttributeKey InAttribute,const UPCGDataBinding * InBinding,const TArray<int32> * InOptionalUniqueStringKeys=nullptr)
```

[Разбор связанной реализации](symbols-0564.md#sym-563995)

<a id="sym-573530"></a>

## FPCGDataDesc::GetType

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 180 · function

```
const FPCGDataTypeIdentifier & FPCGDataDesc::GetType() const
```

Границы Ctags · строки 180–180

```
180 Возвращает Type
```

<a id="sym-573531"></a>

## FPCGDataDesc::GetElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 182 · function

```
FIntVector4 FPCGDataDesc::GetElementCount() const
```

AST · строки 182–182

```
182 Возвращает ElementCount
```

<a id="sym-573532"></a>

## FPCGDataDesc::GetElementCountForAttribute

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 183 · prototype

```
FIntVector4 FPCGDataDesc::GetElementCountForAttribute(const FPCGKernelAttributeDesc & AttributeDesc) const
```

[Разбор связанной реализации](symbols-0564.md#sym-563996)

<a id="sym-573533"></a>

## FPCGDataDesc::GetElementDimension

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 184 · function

```
EPCGElementDimension FPCGDataDesc::GetElementDimension() const
```

AST · строки 184–184

```
184 Возвращает ElementDimension
```

<a id="sym-573534"></a>

## FPCGDataDesc::ComputeTotalElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 185 · prototype

```
int32 FPCGDataDesc::ComputeTotalElementCount() const
```

[Разбор связанной реализации](symbols-0564.md#sym-563997)

<a id="sym-573535"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 187 · prototype

```
void FPCGDataDesc::AddElementCount(int32 InElementCountToAdd)
```

[Разбор связанной реализации](symbols-0564.md#sym-563998)

<a id="sym-573536"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 188 · prototype

```
void FPCGDataDesc::AddElementCount(FIntPoint InElementCountToAdd)
```

[Разбор связанной реализации](symbols-0564.md#sym-563999)

<a id="sym-573537"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 189 · prototype

```
void FPCGDataDesc::AddElementCount(FIntVector3 InElementCountToAdd)
```

[Разбор связанной реализации](symbols-0564.md#sym-564000)

<a id="sym-573538"></a>

## FPCGDataDesc::AddElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 190 · prototype

```
void FPCGDataDesc::AddElementCount(FIntVector4 InElementCountToAdd)
```

[Разбор связанной реализации](symbols-0565.md#sym-564001)

<a id="sym-573539"></a>

## FPCGDataDesc::ScaleElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 191 · prototype

```
void FPCGDataDesc::ScaleElementCount(int32 InMultiplier)
```

[Разбор связанной реализации](symbols-0565.md#sym-564002)

<a id="sym-573540"></a>

## FPCGDataDesc::CombineElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 193 · prototype

```
FPCGDataDesc & FPCGDataDesc::CombineElementCount(const FPCGDataDesc & Other,EPCGElementMultiplicity Multiplicity)
```

[Разбор связанной реализации](symbols-0565.md#sym-564003)

<a id="sym-573541"></a>

## FPCGDataDesc::CombineElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 194 · prototype

```
FPCGDataDesc FPCGDataDesc::CombineElementCount(const FPCGDataDesc & A,const FPCGDataDesc & B,EPCGElementMultiplicity Multiplicity)
```

[Разбор связанной реализации](symbols-0565.md#sym-564004)

<a id="sym-573542"></a>

## FPCGDataDesc::GetAttributeDescriptions

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 196 · function

```
TConstArrayView<FPCGKernelAttributeDesc> FPCGDataDesc::GetAttributeDescriptions() const
```

Возвращает результат MakeConstArrayView с аргументами AttributeDescs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает MakeConstArrayView(AttributeDescs)
```

<a id="sym-573543"></a>

## FPCGDataDesc::GetAttributeDescriptionsMutable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 197 · function

```
TArray<FPCGKernelAttributeDesc> & FPCGDataDesc::GetAttributeDescriptionsMutable()
```

Границы Ctags · строки 197–197

```
197 Возвращает AttributeDescs
```

<a id="sym-573544"></a>

## FPCGDataDesc::AllocateProperties

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 199 · function

```
void FPCGDataDesc::AllocateProperties(EPCGPointNativeProperties InProperties)
```

AST · строки 199–199

```
199 Обновляет AllocatedPointProperties операцией |= с InProperties
```

<a id="sym-573545"></a>

## FPCGDataDesc::DeallocateProperties

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 200 · prototype

```
void FPCGDataDesc::DeallocateProperties(EPCGPointNativeProperties InProperties)
```

[Разбор связанной реализации](symbols-0564.md#sym-563988)

<a id="sym-573546"></a>

## FPCGDataDesc::GetAllocatedProperties

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 201 · function

```
EPCGPointNativeProperties FPCGDataDesc::GetAllocatedProperties() const
```

AST · строки 201–201

```
201 Возвращает AllocatedPointProperties
```

<a id="sym-573547"></a>

## FPCGDataDesc::IsAttributeAllocated

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 203 · function

```
bool FPCGDataDesc::IsAttributeAllocated(const FPCGKernelAttributeDesc & InAttributeDesc) const
```

AST · строки 203–203

```
203 Возвращает IsAttributeAllocated(InAttributeDesc.GetAttributeId())
```

<a id="sym-573548"></a>

## FPCGDataDesc::IsAttributeAllocated

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 204 · prototype

```
bool FPCGDataDesc::IsAttributeAllocated(int32 InAttributeId) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564005)

<a id="sym-573549"></a>

## FPCGDataDesc::GetTextureArraySize

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 206 · function

```
uint16 FPCGDataDesc::GetTextureArraySize() const
```

AST · строки 206–206

```
206 Возвращает TextureArraySize
```

<a id="sym-573550"></a>

## FPCGDataDesc::SetTextureArraySize

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 207 · function

```
void FPCGDataDesc::SetTextureArraySize(uint16 InTextureArraySize)
```

Выполняет присваивание TextureArraySize из InTextureArraySize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в TextureArraySize значение InTextureArraySize
```

<a id="sym-573551"></a>

## FPCGDataDesc::GetTextureTransform

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 209 · function

```
const FTransform & FPCGDataDesc::GetTextureTransform() const
```

Границы Ctags · строки 209–209

```
209 Возвращает TextureTransform
```

<a id="sym-573552"></a>

## FPCGDataDesc::SetTextureTransform

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 210 · function

```
void FPCGDataDesc::SetTextureTransform(const FTransform & InTransform)
```

Выполняет присваивание TextureTransform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–210

```
210 Записывает в TextureTransform значение InTransform
```

<a id="sym-573553"></a>

## FPCGDataDesc::GetTextureNumMips

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 213 · function

```
const int32 FPCGDataDesc::GetTextureNumMips() const
```

AST · строки 213–213

```
213 Возвращает 1
```

<a id="sym-573554"></a>

## FPCGDataDesc::GetTagStringKeys

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 215 · function

```
TConstArrayView<int32> FPCGDataDesc::GetTagStringKeys() const
```

Возвращает результат MakeConstArrayView с аргументами TagStringKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает MakeConstArrayView(TagStringKeys)
```

<a id="sym-573555"></a>

## FPCGDataDesc::GetTagStringKeysMutable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 216 · prototype

```
TArrayView<int32> FPCGDataDesc::GetTagStringKeysMutable()
```

[Разбор связанной реализации](symbols-0565.md#sym-564006)

<a id="sym-573556"></a>

## FPCGDataDesc::SetTagStringKeys

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 217 · function

```
void FPCGDataDesc::SetTagStringKeys(TConstArrayView<int32> InTagStringKeys)
```

Выполняет присваивание TagStringKeys из InTagStringKeys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–217

```
217 Записывает в TagStringKeys значение InTagStringKeys
```

<a id="sym-573557"></a>

## FPCGDataDesc::AddUniqueTagStringKey

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 218 · function

```
void FPCGDataDesc::AddUniqueTagStringKey(int32 InTagStringKey)
```

Передаёт управление TagStringKeys.AddUnique с аргументами InTagStringKey. Сам вызов записан как отдельная инструкция.

AST · строки 218–218

```
218 Вызывает TagStringKeys.AddUnique(InTagStringKey)
```

<a id="sym-573558"></a>

## FPCGDataDesc::GetRenderTargetFormat

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 220 · function

```
EPCGRenderTargetFormat FPCGDataDesc::GetRenderTargetFormat() const
```

AST · строки 220–220

```
220 Возвращает RenderTargetFormat
```

<a id="sym-573559"></a>

## FPCGDataDesc::SetRenderTargetFormat

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 221 · function

```
void FPCGDataDesc::SetRenderTargetFormat(EPCGRenderTargetFormat InRenderTargetFormat)
```

Выполняет присваивание RenderTargetFormat из InRenderTargetFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–221

```
221 Записывает в RenderTargetFormat значение InRenderTargetFormat
```

<a id="sym-573560"></a>

## FPCGDataDesc::GetTextureFilter

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 223 · function

```
EPCGTextureFilter FPCGDataDesc::GetTextureFilter() const
```

AST · строки 223–223

```
223 Возвращает TextureFilter
```

<a id="sym-573561"></a>

## FPCGDataDesc::SetTextureFilter

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 224 · function

```
void FPCGDataDesc::SetTextureFilter(EPCGTextureFilter InTextureFilter)
```

Выполняет присваивание TextureFilter из InTextureFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в TextureFilter значение InTextureFilter
```

<a id="sym-573562"></a>

## FPCGDataDesc::InitializeAttributeDescs

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 227 · prototype

```
void FPCGDataDesc::InitializeAttributeDescs(const UPCGData * InData,const UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0565.md#sym-564007)

<a id="sym-573563"></a>

## FPCGDataCollectionDesc::FPCGDataCollectionDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 252 · prototype

```
FPCGDataCollectionDesc::FPCGDataCollectionDesc(const FPCGDataCollectionDesc &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-573564"></a>

## FPCGDataCollectionDesc::operator =

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 253 · prototype

```
FPCGDataCollectionDesc & FPCGDataCollectionDesc::operator =(const FPCGDataCollectionDesc &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-573565"></a>

## FPCGDataCollectionDesc::FPCGDataCollectionDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 254 · prototype

```
FPCGDataCollectionDesc::FPCGDataCollectionDesc(FPCGDataCollectionDesc &&)
```

Явное объявление · строки 254–254

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-573566"></a>

## FPCGDataCollectionDesc::operator =

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 255 · prototype

```
FPCGDataCollectionDesc & FPCGDataCollectionDesc::operator =(FPCGDataCollectionDesc &&)
```

Явное объявление · строки 255–255

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-573567"></a>

## FPCGDataCollectionDesc::MakeShared

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 258 · prototype

```
TSharedPtr<FPCGDataCollectionDesc> FPCGDataCollectionDesc::MakeShared()
```

[Разбор связанной реализации](symbols-0565.md#sym-564009)

Комментарий исходника

```
Create an FPCGDataCollectionDesc.
```

<a id="sym-573568"></a>

## FPCGDataCollectionDesc::MakeSharedFrom

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 261 · prototype

```
TSharedPtr<FPCGDataCollectionDesc> FPCGDataCollectionDesc::MakeSharedFrom(const TSharedPtr<const FPCGDataCollectionDesc> InOtherDataDesc)
```

[Разбор связанной реализации](symbols-0565.md#sym-564010)

Комментарий исходника

```
Create an FPCGDataCollectionDesc from another FPCGDataCollectionDesc.
```

<a id="sym-573569"></a>

## FPCGDataCollectionDesc::GetDataDescriptions

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 263 · function

```
TConstArrayView<FPCGDataDesc> FPCGDataCollectionDesc::GetDataDescriptions() const
```

Возвращает результат MakeConstArrayView с аргументами DataDescs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает MakeConstArrayView(DataDescs)
```

<a id="sym-573570"></a>

## FPCGDataCollectionDesc::GetDataDescriptionsMutable

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 264 · function

```
TArray<FPCGDataDesc> & FPCGDataCollectionDesc::GetDataDescriptionsMutable()
```

Границы Ctags · строки 264–264

```
264 Возвращает DataDescs
```

<a id="sym-573571"></a>

## FPCGDataCollectionDesc::ComputeTotalElementCount

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 267 · prototype

```
uint32 FPCGDataCollectionDesc::ComputeTotalElementCount() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564011)

Комментарий исходника

```
Compute total number of processing elements.
```

<a id="sym-573572"></a>

## FPCGDataCollectionDesc::GetAttributeDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 271 · prototype

```
bool FPCGDataCollectionDesc::GetAttributeDesc(FPCGAttributeIdentifier InAttributeIdentifier,FPCGKernelAttributeDesc & OutAttributeDesc,bool & bOutConflictingTypesFound,bool & bOutPresentOnAllData) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564012)

Комментарий исходника

```
Get description of first attribute with matching identifier in input data. Returns true if such an attribute found and also signals whether multiple matching attributes
with conflicting names are present.
```

<a id="sym-573573"></a>

## FPCGDataCollectionDesc::ContainsAttributeOnAnyData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 273 · prototype

```
bool FPCGDataCollectionDesc::ContainsAttributeOnAnyData(FPCGAttributeIdentifier InAttributeIdentifier) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564013)

<a id="sym-573574"></a>

## FPCGDataCollectionDesc::AddAttributeToAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 276 · prototype

```
void FPCGDataCollectionDesc::AddAttributeToAllData(FPCGKernelAttributeKey InAttribute,const UPCGDataBinding * InBinding,const TArray<int32> * InOptionalUniqueStringKeys=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564015)

Комментарий исходника

```
Makes attribute present on all data. If data has existing attribute with same name then the given type will be applied.
```

<a id="sym-573575"></a>

## FPCGDataCollectionDesc::AllocatePropertiesForAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 278 · prototype

```
void FPCGDataCollectionDesc::AllocatePropertiesForAllData(EPCGPointNativeProperties InProperties)
```

[Разбор связанной реализации](symbols-0565.md#sym-564016)

<a id="sym-573576"></a>

## FPCGDataCollectionDesc::DeallocatePropertiesForAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 279 · prototype

```
void FPCGDataCollectionDesc::DeallocatePropertiesForAllData(EPCGPointNativeProperties InProperties)
```

[Разбор связанной реализации](symbols-0565.md#sym-564017)

<a id="sym-573577"></a>

## FPCGDataCollectionDesc::GetAllocatedPropertiesUnion

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 280 · prototype

```
EPCGPointNativeProperties FPCGDataCollectionDesc::GetAllocatedPropertiesUnion() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564018)

<a id="sym-573578"></a>

## FPCGDataCollectionDesc::GetUniqueStringKeyValues

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 282 · prototype

```
void FPCGDataCollectionDesc::GetUniqueStringKeyValues(int32 InAttributeId,TArray<int32> & OutUniqueStringKeys) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564019)

<a id="sym-573579"></a>

## FPCGDataCollectionDesc::GetNumStringKeyValues

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 284 · prototype

```
int FPCGDataCollectionDesc::GetNumStringKeyValues(int32 InAttributeId) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564020)

<a id="sym-573580"></a>

## FPCGDataCollectionDesc::SetRenderTargetFormatForAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 286 · prototype

```
void FPCGDataCollectionDesc::SetRenderTargetFormatForAllData(EPCGRenderTargetFormat InRenderTargetFormat)
```

[Разбор связанной реализации](symbols-0565.md#sym-564021)

<a id="sym-573581"></a>

## FPCGDataCollectionDesc::SetTextureFilterForAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 288 · prototype

```
void FPCGDataCollectionDesc::SetTextureFilterForAllData(EPCGTextureFilter InTextureFilter)
```

[Разбор связанной реализации](symbols-0565.md#sym-564022)

<a id="sym-573582"></a>

## FPCGDataCollectionDesc::SetTextureArraySizeForAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 290 · prototype

```
void FPCGDataCollectionDesc::SetTextureArraySizeForAllData(uint16 InTextureArraySize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564023)

<a id="sym-573583"></a>

## FPCGDataCollectionDesc::SetTextureTransformForAllData

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 292 · prototype

```
void FPCGDataCollectionDesc::SetTextureTransformForAllData(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0565.md#sym-564024)

<a id="sym-573584"></a>

## FPCGDataCollectionDesc::FPCGDataCollectionDesc

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 295 · prototype

```
FPCGDataCollectionDesc::FPCGDataCollectionDesc()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573585"></a>

## PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 305 · prototype

```
EPCGKernelAttributeType PCGDataDescriptionHelpers::GetAttributeTypeFromMetadataType(EPCGMetadataTypes MetadataType)
```

[Разбор связанной реализации](symbols-0564.md#sym-563964)

Комментарий исходника

```
Returns GPU type that will be used to represent the given metadata type.
```

<a id="sym-573586"></a>

## PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes

Plugins/PCG/Source/PCG/Public/Compute/PCGDataDescription.h, строка 307 · prototype

```
int PCGDataDescriptionHelpers::GetAttributeTypeStrideBytes(EPCGKernelAttributeType Type)
```

[Разбор связанной реализации](symbols-0564.md#sym-563965)

<a id="sym-573587"></a>

## PCGKernelHelpers::FCreateKernelParams::FCreateKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelHelpers.h, строка 19 · function

```
PCGKernelHelpers::FCreateKernelParams::FCreateKernelParams(UObject * InObjectOuter,const UPCGSettings * InSettings,const UPCGNode * InNode)
```

AST · строки 19–25

```
20 Инициализирует — : ObjectOuter(InObjectOuter) , OwnerSettings(InSettings) , OwnerNode(InNode) , bDumpDataDescriptions(InSettings && InSettings->bDumpDataDescriptions)
24 Пустое тело функции.
```

<a id="sym-573588"></a>

## PCGKernelHelpers::FCreateKernelParams::FCreateKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelHelpers.h, строка 28 · function

```
PCGKernelHelpers::FCreateKernelParams::FCreateKernelParams(UObject * InObjectOuter,const UPCGSettings * InSettings=nullptr)
```

AST · строки 28–31

```
29 Инициализирует — : FCreateKernelParams(InObjectOuter, InSettings, nullptr)
30 Пустое тело функции.
```

<a id="sym-573589"></a>

## PCGKernelHelpers::CreateKernel

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelHelpers.h, строка 52 · function

```
KernelType * PCGKernelHelpers::CreateKernel(FPCGGPUCompilationContext & InCompilationContext,const FCreateKernelParams & InParams,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutKernelEdges)
```

AST · строки 52–77

```
54 Объявляет — FPCGComputeKernelParams KernelParams;
55 Записывает в KernelParams.Settings значение InParams.OwnerSettings
56 Записывает в KernelParams.Node значение InParams.OwnerNode
57 Записывает в KernelParams.bLogDescriptions значение InParams.bDumpDataDescriptions
58 Записывает в KernelParams.bRequiresOverridableParams значение InParams.bRequiresOverridableParams
60 Объявляет — KernelType* Kernel = InCompilationContext.NewObject_AnyThread<KernelType>(InParams.ObjectOuter);
62 Вызывает Kernel->Initialize(KernelParams)
63 Вызывает OutKernels.Add(Kernel)
66 Перебор — for (FName PinLabel : InParams.NodeInputPinsToWire)
68   Вызывает OutKernelEdges.Emplace(FPCGPinReference(PinLabel), FPCGPinReference(Kernel, PinLabel))
71 Перебор — for (FName PinLabel : InParams.NodeOutputPinsToWire)
73   Вызывает OutKernelEdges.Emplace(FPCGPinReference(Kernel, PinLabel), FPCGPinReference(PinLabel))
76 Возвращает CastChecked<KernelType>(Kernel)
```

<a id="sym-573590"></a>

## FPCGKernelParams::GetValueBool

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 17 · prototype

```
bool FPCGKernelParams::GetValueBool(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564048)

<a id="sym-573591"></a>

## FPCGKernelParams::GetValueInt

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 18 · prototype

```
int FPCGKernelParams::GetValueInt(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564049)

<a id="sym-573592"></a>

## FPCGKernelParams::GetValueFloat

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 19 · prototype

```
float FPCGKernelParams::GetValueFloat(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564051)

<a id="sym-573593"></a>

## FPCGKernelParams::GetValueDouble

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 20 · prototype

```
double FPCGKernelParams::GetValueDouble(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564052)

<a id="sym-573594"></a>

## FPCGKernelParams::GetValueName

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 21 · prototype

```
FName FPCGKernelParams::GetValueName(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564050)

<a id="sym-573595"></a>

## FPCGKernelParams::GetValueVector2D

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 22 · prototype

```
FVector2D FPCGKernelParams::GetValueVector2D(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564053)

<a id="sym-573596"></a>

## FPCGKernelParams::GetValueVector

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 23 · prototype

```
FVector FPCGKernelParams::GetValueVector(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564054)

<a id="sym-573597"></a>

## FPCGKernelParams::GetValueVector4

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 24 · prototype

```
FVector4 FPCGKernelParams::GetValueVector4(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564055)

<a id="sym-573598"></a>

## FPCGKernelParams::GetValueQuat

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 25 · prototype

```
FQuat FPCGKernelParams::GetValueQuat(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564056)

<a id="sym-573599"></a>

## FPCGKernelParams::GetValueRotator

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 26 · prototype

```
FRotator FPCGKernelParams::GetValueRotator(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564057)

<a id="sym-573600"></a>

## FPCGKernelParams::GetValueTransform

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 27 · prototype

```
FTransform FPCGKernelParams::GetValueTransform(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564058)

<a id="sym-573601"></a>

## FPCGKernelParams::GetValueEnumAsUint

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 30 · prototype

```
uint32 FPCGKernelParams::GetValueEnumAsUint(FName InParamName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564059)

Комментарий исходника

```
Non-templated enum accessor that returns the raw unsigned integer value.
```

<a id="sym-573602"></a>

## FPCGKernelParams::GetValueEnum

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 33 · function

```
EnumValueType FPCGKernelParams::GetValueEnum(FName InParamName) const
```

AST · строки 33–55

```
35 Операция — static_assert(TIsEnum<EnumValueType>::Value, "Should only call this with enum types.");
37 Объявляет — EnumValueType Value{};
39 Объявляет — const FEnumProperty* Property = nullptr;
40 Объявляет — const void* ValuePtr = nullptr;
42 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
44   Записывает в Property значение CastField<FEnumProperty>(PropertyAndAddress->Key)
45   Записывает в ValuePtr значение PropertyAndAddress->Value
47 Иначе
47   Если (const UPCGSettings* Settings = WeakSettings.Get())
49     Записывает в Property значение CastField<FEnumProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
50     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
53 Объявляет — const FNumericProperty* NumericProperty = Property ? Property->GetUnderlyingProperty() : nullptr;
54 Возвращает static_cast<EnumValueType>(ensure(NumericProperty && ValuePtr) ? NumericProperty->GetUnsignedIntPropertyValue(ValuePtr) : 0)
```

<a id="sym-573603"></a>

## FPCGKernelParams::GetStructValue

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 59 · function

```
T FPCGKernelParams::GetStructValue(FName InParamName) const
```

AST · строки 59–81

```
61 Объявляет — const FStructProperty* Property = nullptr;
62 Объявляет — const void* ValuePtr = nullptr;
64 Если (const FPropertyAndAddress* PropertyAndAddress = OverriddenProperties.Find(InParamName))
66   Записывает в Property значение CastField<FStructProperty>(PropertyAndAddress->Key)
67   Записывает в ValuePtr значение PropertyAndAddress->Value
69 Иначе
69   Если (const UPCGSettings* Settings = WeakSettings.Get())
71     Записывает в Property значение CastField<FStructProperty>(Settings->GetClass()->FindPropertyByName(InParamName))
72     Записывает в ValuePtr значение Property ? Property->ContainerPtrToValuePtr<void>(Settings) : nullptr
75 Если (ensure(Property && ValuePtr && Property->Struct == TBaseStructure<T>::Get()))
77   Возвращает *static_cast<const T*>(ValuePtr)
80 Возвращает T{}
```

<a id="sym-573604"></a>

## FPCGKernelParamsCache::Initialize

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 105 · prototype

```
bool FPCGKernelParamsCache::Initialize(FPCGContext * InContext,UPCGDataBinding * InDataBinding)
```

[Разбор связанной реализации](symbols-0565.md#sym-564060)

Комментарий исходника

```
Performs a readback of any kernels with overridable parameters that require readback, and caches them for quick access from kernels and data providers.
Returns false while readback is in progress.
```

<a id="sym-573605"></a>

## FPCGKernelParamsCache::GetCachedKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 108 · prototype

```
const FPCGKernelParams * FPCGKernelParamsCache::GetCachedKernelParams(int32 InKernelIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564061)

Комментарий исходника

```
Look up the cached parameter struct for a kernel.
```

<a id="sym-573606"></a>

## FPCGKernelParamsCache::Reset

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 111 · prototype

```
void FPCGKernelParamsCache::Reset()
```

[Разбор связанной реализации](symbols-0565.md#sym-564062)

Комментарий исходника

```
Clear the cache.
```

<a id="sym-573607"></a>

## FPCGKernelParamsCache::CacheOverridableParamDataIndices

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 115 · prototype

```
void FPCGKernelParamsCache::CacheOverridableParamDataIndices(FPCGContext * InContext,const UPCGDataBinding * InDataBinding)
```

[Разбор связанной реализации](symbols-0565.md#sym-564063)

Комментарий исходника

```
Cache readback indices for any overridable param data that require readback.
```

<a id="sym-573608"></a>

## FPCGKernelParamsCache::ReadbackOverridableParamData

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 118 · prototype

```
bool FPCGKernelParamsCache::ReadbackOverridableParamData(UPCGDataBinding * InDataBinding)
```

[Разбор связанной реализации](symbols-0565.md#sym-564064)

Комментарий исходника

```
Poll readback for overridable param data. Returns false while readback is in progress.
```

<a id="sym-573609"></a>

## FPCGKernelParamsCache::CreateAndCacheKernelParams

Plugins/PCG/Source/PCG/Public/Compute/PCGKernelParamsCache.h, строка 121 · prototype

```
void FPCGKernelParamsCache::CreateAndCacheKernelParams(FPCGContext * InContext,const UPCGDataBinding * InDataBinding)
```

[Разбор связанной реализации](symbols-0565.md#sym-564065)

Комментарий исходника

```
Create and cache a property bag instance to store kernel param values and apply overrides if they exist.
```

<a id="sym-573610"></a>

## FPCGPinPropertiesGPU::FPCGPinPropertiesGPU

Plugins/PCG/Source/PCG/Public/Compute/PCGPinPropertiesGPU.h, строка 205 · prototype

```
FPCGPinPropertiesGPU::FPCGPinPropertiesGPU()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573611"></a>

## FPCGPinPropertiesGPU::FPCGPinPropertiesGPU

Plugins/PCG/Source/PCG/Public/Compute/PCGPinPropertiesGPU.h, строка 207 · function

```
FPCGPinPropertiesGPU::FPCGPinPropertiesGPU(const FName & InLabel,FPCGDataTypeIdentifier InAllowedTypes)
```

AST · строки 207–209

```
208 Инициализирует — : FPCGPinProperties(InLabel, InAllowedTypes)
209 Пустое тело функции.
```

<a id="sym-573612"></a>

## FPCGPinPropertiesGPU::FPCGPinPropertiesGPU

Plugins/PCG/Source/PCG/Public/Compute/PCGPinPropertiesGPU.h, строка 211 · function

```
FPCGPinPropertiesGPU::FPCGPinPropertiesGPU(const FPCGPinProperties & InPinProps)
```

AST · строки 211–213

```
212 Инициализирует — : FPCGPinProperties(InPinProps.Label, InPinProps.AllowedTypes)
213 Пустое тело функции.
```

<a id="sym-573613"></a>

## FPCGPinPropertiesGPU::GetElementCountMultiplier

Plugins/PCG/Source/PCG/Public/Compute/PCGPinPropertiesGPU.h, строка 215 · prototype

```
UE_API uint32 FPCGPinPropertiesGPU::GetElementCountMultiplier() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564066)

<a id="sym-573614"></a>

## FPCGPinPropertiesGPU::CanEditChange

Plugins/PCG/Source/PCG/Public/Compute/PCGPinPropertiesGPU.h, строка 218 · prototype

```
UE_API bool FPCGPinPropertiesGPU::CanEditChange(const FEditPropertyChain & PropertyChain) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564067)

<a id="sym-573615"></a>

## IPCGRuntimePrimitiveFactory::~IPCGRuntimePrimitiveFactory

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 13 · prototype

```
IPCGRuntimePrimitiveFactory::~IPCGRuntimePrimitiveFactory()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573616"></a>

## IPCGRuntimePrimitiveFactory::GetNumPrimitives

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 15 · prototype

```
int32 IPCGRuntimePrimitiveFactory::GetNumPrimitives() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573617"></a>

## IPCGRuntimePrimitiveFactory::GetSceneProxy

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 16 · prototype

```
FPrimitiveSceneProxy * IPCGRuntimePrimitiveFactory::GetSceneProxy(int32 InPrimitiveIndex) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573618"></a>

## IPCGRuntimePrimitiveFactory::IsPrimitiveValid

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 17 · function

```
bool IPCGRuntimePrimitiveFactory::IsPrimitiveValid(int32 InPrimitiveIndex) const
```

AST · строки 17–17

```
17 Вызывает ensureMsgf(false, TEXT("IsPrimitiveValid() should be overridden by classes implementing the IPCGRuntimePrimitiveFactory interface."))
17 Возвращает false
```

<a id="sym-573619"></a>

## IPCGRuntimePrimitiveFactory::GetNumInstances

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 18 · prototype

```
int32 IPCGRuntimePrimitiveFactory::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564101)

<a id="sym-573620"></a>

## IPCGRuntimePrimitiveFactory::GetNumInstancesTotal

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 19 · prototype

```
int32 IPCGRuntimePrimitiveFactory::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573621"></a>

## IPCGRuntimePrimitiveFactory::IsRenderStateCreated

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 20 · prototype

```
bool IPCGRuntimePrimitiveFactory::IsRenderStateCreated() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573622"></a>

## IPCGRuntimePrimitiveFactory::IsAnyRenderStateDirty

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 22 · prototype

```
bool IPCGRuntimePrimitiveFactory::IsAnyRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564102)

Комментарий исходника

```
True if any owned primitive is awaiting render state recreate; callers must defer GPU-slot writes until this returns false.
```

<a id="sym-573623"></a>

## IPCGRuntimePrimitiveFactory::GetNumInstances

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/IPCGRuntimePrimitiveFactory.h, строка 25 · function

```
int32 IPCGRuntimePrimitiveFactory::GetNumInstances(int32 InPrimitiveIndex) const
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-573624"></a>

## FPCGInstanceRange::FPCGInstanceRange

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 17 · function

```
FPCGInstanceRange::FPCGInstanceRange(uint32 InNumInstances)
```

AST · строки 17–20

```
18 Инициализирует — : NumInstances(InNumInstances)
19 Пустое тело функции.
```

<a id="sym-573625"></a>

## FPCGInstanceRange::FPCGInstanceRange

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 22 · function

```
FPCGInstanceRange::FPCGInstanceRange(uint32 InNumInstances,int32 InCellID)
```

AST · строки 22–26

```
23 Инициализирует — : NumInstances(InNumInstances) , CellID(InCellID)
25 Пустое тело функции.
```

<a id="sym-573626"></a>

## FPCGInstanceRange::GetNumInstances

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 28 · function

```
uint32 FPCGInstanceRange::GetNumInstances() const
```

AST · строки 28–28

```
28 Возвращает NumInstances
```

<a id="sym-573627"></a>

## FPCGInstanceRange::GetCellID

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 29 · function

```
int32 FPCGInstanceRange::GetCellID() const
```

AST · строки 29–29

```
29 Возвращает CellID
```

<a id="sym-573628"></a>

## IPCGPrimitiveFactoryISMBase::Initialize

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 61 · prototype

```
void IPCGPrimitiveFactoryISMBase::Initialize(FParameters && InParameters)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573629"></a>

## IPCGPrimitiveFactoryISMBase::Create

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 62 · prototype

```
bool IPCGPrimitiveFactoryISMBase::Create(FPCGContext * InContext)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573630"></a>

## IPCGPrimitiveFactoryISMBase::GetMeshBounds

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 63 · prototype

```
FBox IPCGPrimitiveFactoryISMBase::GetMeshBounds(int32 InPrimitiveIndex) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573631"></a>

## IPCGPrimitiveFactoryISMBase::PopulateHashes

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 67 · prototype

```
void IPCGPrimitiveFactoryISMBase::PopulateHashes(const FPCGPrimitiveInfo & InPrimitiveInfo,const FBox & InExecutionBounds,TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> & OutHashes,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564124)

Комментарий исходника

```
Produces spatial hash info which is an implicit cell in space plus instance counts. Also updates primitive bounds to tightly wrap populated cells.
```

<a id="sym-573632"></a>

## PCGPrimitiveFactoryHelpers::GetFastGeoPrimitiveFactory

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 72 · prototype

```
TSharedPtr<IPCGPrimitiveFactoryISMBase> PCGPrimitiveFactoryHelpers::GetFastGeoPrimitiveFactory()
```

[Разбор связанной реализации](symbols-0565.md#sym-564121)

<a id="sym-573633"></a>

## PCGPrimitiveFactoryHelpers::Private::SetupFastGeoPrimitiveFactory

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 78 · prototype

```
UE_EXPERIMENTAL (5.7,"This API is internal and not intended to be used.")void PCGPrimitiveFactoryHelpers::Private::SetupFastGeoPrimitiveFactory(TFunction<TSharedPtr<IPCGPrimitiveFactoryISMBase> ()> && Getter)
```

Реализация для этой записи пока не установлена.

<a id="sym-573634"></a>

## PCGPrimitiveFactoryHelpers::Private::ResetFastGeoPrimitiveFactory

Plugins/PCG/Source/PCG/Public/Compute/PrimitiveFactories/PCGPrimitiveFactoryISMBase.h, строка 81 · prototype

```
UE_EXPERIMENTAL (5.7,"This API is internal and not intended to be used.")void PCGPrimitiveFactoryHelpers::Private::ResetFastGeoPrimitiveFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-573635"></a>

## PCGDataView::Constants::FDataViewVersion::GetFriendlyName

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataView.h, строка 34 · function

```
FName PCGDataView::Constants::FDataViewVersion::GetFriendlyName()
```

Возвращает результат FName с аргументами FriendlyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FName(FriendlyName)
```

<a id="sym-573636"></a>

## FPCGDataView::FPCGDataView

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataView.h, строка 84 · prototype

```
FPCGDataView::FPCGDataView()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573637"></a>

## FPCGDataView::~FPCGDataView

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataView.h, строка 85 · prototype

```
FPCGDataView::~FPCGDataView()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573638"></a>

## FPCGDataView::IsValid

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataView.h, строка 88 · prototype

```
bool FPCGDataView::IsValid() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564144)

Комментарий исходника

```
The data exists and the selection is not empty.
```

<a id="sym-573639"></a>

## FPCGDataView::GetAllMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataView.h, строка 91 · prototype

```
TArray<FPCGMetadataDomainID> FPCGDataView::GetAllMetadataDomainIDs() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564145)

Комментарий исходника

```
Aggregate all domain IDs from the current selection
```

<a id="sym-573640"></a>

## FPCGDataView::GetResolvedSelection

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataView.h, строка 94 · prototype

```
TArray<FPCGAttributePropertySelector> FPCGDataView::GetResolvedSelection() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564146)

Комментарий исходника

```
Get the final selection. @todo_pcg: Could be cached.
```

<a id="sym-573641"></a>

## UPCGDataViewCSVConverter::SerializeToTargetStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewCSVConverter.h, строка 59 · prototype

```
TValueOrError<FInstancedStruct,FText> UPCGDataViewCSVConverter::SerializeToTargetStruct(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564151)

<a id="sym-573642"></a>

## UPCGDataViewCSVConverter::SerializeToString

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewCSVConverter.h, строка 60 · prototype

```
TValueOrError<FString,FText> UPCGDataViewCSVConverter::SerializeToString(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564152)

<a id="sym-573643"></a>

## UPCGDataViewCSVConverter::ConstructDataFromTarget

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewCSVConverter.h, строка 61 · prototype

```
TValueOrError<UPCGData *,FText> UPCGDataViewCSVConverter::ConstructDataFromTarget(const FInstancedStruct & InTargetStruct,UObject * Outer=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564153)

<a id="sym-573644"></a>

## UPCGDataViewCSVConverter::GetTargetStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewCSVConverter.h, строка 62 · function

```
UScriptStruct * UPCGDataViewCSVConverter::GetTargetStruct() const
```

Возвращает результат FPCGDataViewCSVOutput::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FPCGDataViewCSVOutput::StaticStruct()
```

<a id="sym-573645"></a>

## UPCGDataViewCSVConverter::GetParameterStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewCSVConverter.h, строка 63 · function

```
UScriptStruct * UPCGDataViewCSVConverter::GetParameterStruct() const
```

Возвращает результат FPCGDataViewCSVParameters::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает FPCGDataViewCSVParameters::StaticStruct()
```

<a id="sym-573646"></a>

## FPCGDataTypeInfoDataView::PCG_DECLARE_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 17 · prototype

```
FPCGDataTypeInfoDataView::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-573647"></a>

## UPCGDataViewData::PCG_ASSIGN_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 48 · prototype

```
UPCGDataViewData::PCG_ASSIGN_TYPE_INFO(FPCGDataTypeInfoDataView)
```

[Одноимённые определения макроса](macros.md#macro-1633)

<a id="sym-573648"></a>

## UPCGDataViewData::Initialize

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 51 · prototype

```
void UPCGDataViewData::Initialize(FPCGDataView && InDataView)
```

[Разбор связанной реализации](symbols-0565.md#sym-564155)

Комментарий исходника

```
Set up the data view upon creation.
```

<a id="sym-573649"></a>

## UPCGDataViewData::GetDataView

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 54 · prototype

```
const FPCGDataView & UPCGDataViewData::GetDataView() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564156)

Комментарий исходника

```
~ Begin UPCGData interface
```

<a id="sym-573650"></a>

## UPCGDataViewData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 57 · prototype

```
FPCGMetadataDomainID UPCGDataViewData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564157)

Комментарий исходника

```
Forwarding helper to get a domain ID from a selector, to the internal data.
```

<a id="sym-573651"></a>

## UPCGDataViewData::GetDefaultMetadataDomainID

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 59 · prototype

```
FPCGMetadataDomainID UPCGDataViewData::GetDefaultMetadataDomainID() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564158)

Комментарий исходника

```
Forwarding helper to get the default domain ID, to the internal data.
```

<a id="sym-573652"></a>

## UPCGDataViewData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 61 · prototype

```
TArray<FPCGMetadataDomainID> UPCGDataViewData::GetAllSupportedMetadataDomainIDs() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564159)

Комментарий исходника

```
Forwarding helper to get all supported domain IDs, to the internal data.
```

<a id="sym-573653"></a>

## UPCGDataViewData::ConstMetadata

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 63 · prototype

```
const UPCGMetadata * UPCGDataViewData::ConstMetadata() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564160)

Комментарий исходника

```
Forwarding helper to the underlying metadata.
```

<a id="sym-573654"></a>

## UPCGDataViewData::ComputeCrc

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 67 · prototype

```
FPCGCrc UPCGDataViewData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564161)

Комментарий исходника

```
Compute the Crc for the Data View and its underlying data.
```

<a id="sym-573655"></a>

## UPCGDataViewData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 69 · prototype

```
void UPCGDataViewData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564162)

Комментарий исходника

```
Serialize the Data View selection components into the Crc.
```

<a id="sym-573656"></a>

## UPCGDataViewData::SupportsFullDataCrc

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 70 · function

```
bool UPCGDataViewData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-573657"></a>

## UPCGDataViewData::GetSelectedAttributes

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewData.h, строка 75 · prototype

```
TArray<FPCGAttributePropertySelector> UPCGDataViewData::GetSelectedAttributes() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564163)

Комментарий исходника

```
The selection is stored lazily. Get Selected Attributes will create the array of selectors. @todo_pcg: Look into caching results.
```

<a id="sym-573658"></a>

## IPCGDataViewPropertySelector::~IPCGDataViewPropertySelector

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewInterface.h, строка 29 · prototype

```
IPCGDataViewPropertySelector::~IPCGDataViewPropertySelector()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573659"></a>

## IPCGDataViewPropertySelector::GetSelection

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewInterface.h, строка 32 · prototype

```
TArray<FPCGAttributePropertySelector> IPCGDataViewPropertySelector::GetSelection(const FPCGDataView & InDataView) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-573660"></a>

## FPCGDataViewPropertySelector::GetSelection

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewInterface.h, строка 38 · function

```
TArray<FPCGAttributePropertySelector> FPCGDataViewPropertySelector::GetSelection(const FPCGDataView & InDataView) const
```

AST · строки 38–38

```
38 Возвращает {}
```

<a id="sym-573661"></a>

## UPCGDataViewConverterBase::CanConvertToString

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewInterface.h, строка 47 · function

```
bool UPCGDataViewConverterBase::CanConvertToString() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-573662"></a>

## UPCGDataViewConverterBase::SerializeToTargetStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewInterface.h, строка 50 · prototype

```
TValueOrError<FInstancedStruct,FText> UPCGDataViewConverterBase::SerializeToTargetStruct(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573663"></a>

## UPCGDataViewJsonConverter::SerializeToTargetStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativeJsonConverters.h, строка 39 · prototype

```
TValueOrError<FInstancedStruct,FText> UPCGDataViewJsonConverter::SerializeToTargetStruct(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564165)

<a id="sym-573664"></a>

## UPCGDataViewJsonConverter::SerializeToString

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativeJsonConverters.h, строка 40 · prototype

```
TValueOrError<FString,FText> UPCGDataViewJsonConverter::SerializeToString(const FPCGDataView & InDataView,const FInstancedStruct & Parameters) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564168)

<a id="sym-573665"></a>

## UPCGDataViewJsonConverter::ConstructDataFromTarget

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativeJsonConverters.h, строка 41 · prototype

```
TValueOrError<UPCGData *,FText> UPCGDataViewJsonConverter::ConstructDataFromTarget(const FInstancedStruct & InTargetStruct,UObject * Outer=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564169)

<a id="sym-573666"></a>

## UPCGDataViewJsonConverter::GetTargetStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativeJsonConverters.h, строка 42 · function

```
UScriptStruct * UPCGDataViewJsonConverter::GetTargetStruct() const
```

Возвращает результат FPCGDataViewJsonOutput::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FPCGDataViewJsonOutput::StaticStruct()
```

<a id="sym-573667"></a>

## UPCGDataViewJsonConverter::GetParameterStruct

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativeJsonConverters.h, строка 43 · function

```
UScriptStruct * UPCGDataViewJsonConverter::GetParameterStruct() const
```

Возвращает результат FPCGDataViewJsonParameters::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FPCGDataViewJsonParameters::StaticStruct()
```

<a id="sym-573668"></a>

## UPCGDataViewJsonConverter::BuildJsonHeader

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativeJsonConverters.h, строка 47 · prototype

```
void UPCGDataViewJsonConverter::BuildJsonHeader(const FPCGDataView & InDataView,TSharedPtr<FJsonObject> & InOutJsonObject) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564170)

Комментарий исходника

```
Override to create a custom Json header.
```

<a id="sym-573669"></a>

## PCGDataView::Helpers::AppendAllAttributeSelectors

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativePropertySelectors.h, строка 10 · prototype

```
void PCGDataView::Helpers::AppendAllAttributeSelectors(const UPCGData * InData,TArray<FPCGAttributePropertySelector> & InOutSelectors,TOptional<FPCGMetadataDomainID> OptionalDomain={})
```

[Разбор связанной реализации](symbols-0565.md#sym-564171)

Комментарий исходника

```
Append all non-property attributes to the provided array of selectors.
```

<a id="sym-573670"></a>

## PCGDataView::Helpers::AppendAllPointPropertySelectors

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativePropertySelectors.h, строка 13 · prototype

```
void PCGDataView::Helpers::AppendAllPointPropertySelectors(TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

[Разбор связанной реализации](symbols-0565.md#sym-564172)

Комментарий исходника

```
Append all relevant point properties avoiding redundancy, i.e. Transform already includes Positions, Rotation, Scale
```

<a id="sym-573671"></a>

## PCGDataView::Helpers::AppendAllSplinePropertySelectors

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativePropertySelectors.h, строка 16 · prototype

```
void PCGDataView::Helpers::AppendAllSplinePropertySelectors(TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

[Разбор связанной реализации](symbols-0565.md#sym-564173)

Комментарий исходника

```
Append all relevant spline properties to the provided array of selectors.
```

<a id="sym-573672"></a>

## FPCGDataViewBasePointDataPropertySelector::GetSelection

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativePropertySelectors.h, строка 23 · prototype

```
TArray<FPCGAttributePropertySelector> FPCGDataViewBasePointDataPropertySelector::GetSelection(const FPCGDataView & InDataView) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564174)

Комментарий исходника

```
~Begin IPCGDataViewPropertySelector interface
```

<a id="sym-573673"></a>

## FPCGDataViewSplinePropertySelector::GetSelection

Plugins/PCG/Source/PCG/Public/Data/DataView/PCGDataViewNativePropertySelectors.h, строка 31 · prototype

```
TArray<FPCGAttributePropertySelector> FPCGDataViewSplinePropertySelector::GetSelection(const FPCGDataView & InDataView) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564175)

Комментарий исходника

```
~Begin IPCGDataViewPropertySelector interface
```

<a id="sym-573674"></a>

## FPCGDataTypeInfoPoint::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 56 · prototype

```
FPCGDataTypeInfoPoint::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Point)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-573675"></a>

## UPCGBasePointData::UPCGBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 67 · prototype

```
UE_API UPCGBasePointData::UPCGBasePointData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0565.md#sym-564209)

<a id="sym-573676"></a>

## UPCGBasePointData::GetPointAccessorMethods

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 70 · prototype

```
UE_API FPCGAttributeAccessorMethods UPCGBasePointData::GetPointAccessorMethods()
```

[Разбор связанной реализации](symbols-0565.md#sym-564210)

Комментарий исходника

```
Get the functions to the accessor factory
```

<a id="sym-573677"></a>

## UPCGBasePointData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 73 · prototype

```
UE_API void UPCGBasePointData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564252)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-573678"></a>

## UPCGBasePointData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 77 · function

```
int UPCGBasePointData::GetDimension() const
```

AST · строки 77–77

```
77 Возвращает 0
```

<a id="sym-573679"></a>

## UPCGBasePointData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 78 · prototype

```
UE_API bool UPCGBasePointData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564255)

<a id="sym-573680"></a>

## UPCGBasePointData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 79 · prototype

```
UE_API bool UPCGBasePointData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564256)

<a id="sym-573681"></a>

## UPCGBasePointData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 83 · prototype

```
UPCGBasePointData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoPoint)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData Interface
```

<a id="sym-573682"></a>

## UPCGBasePointData::SupportsFullDataCrc

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 87 · function

```
bool UPCGBasePointData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-573683"></a>

## UPCGBasePointData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 88 · prototype

```
UE_API void UPCGBasePointData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564263)

<a id="sym-573684"></a>

## UPCGBasePointData::GetDefaultMetadataDomainID

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 91 · function

```
FPCGMetadataDomainID UPCGBasePointData::GetDefaultMetadataDomainID() const
```

AST · строки 91–91

```
91 Возвращает PCGMetadataDomainID::Elements
```

<a id="sym-573685"></a>

## UPCGBasePointData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 92 · function

```
TArray<FPCGMetadataDomainID> UPCGBasePointData::GetAllSupportedMetadataDomainIDs() const
```

AST · строки 92–92

```
92 Возвращает {PCGMetadataDomainID::Data, PCGMetadataDomainID::Elements}
```

<a id="sym-573686"></a>

## UPCGBasePointData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 93 · prototype

```
UE_API FPCGMetadataDomainID UPCGBasePointData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564257)

<a id="sym-573687"></a>

## UPCGBasePointData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 94 · prototype

```
UE_API bool UPCGBasePointData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564258)

<a id="sym-573688"></a>

## UPCGBasePointData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 97 · prototype

```
UE_API bool UPCGBasePointData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,bool bUseBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564259)

<a id="sym-573689"></a>

## UPCGBasePointData::InitializeFromActor

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 100 · prototype

```
UE_API void UPCGBasePointData::InitializeFromActor(AActor * InActor,bool * bOutOptionalSanitizedTagAttributeName=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564253)

Комментарий исходника

```
Initializes a single point based on the given actor
```

<a id="sym-573690"></a>

## UPCGBasePointData::AddSinglePointFromActor

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 103 · prototype

```
UE_API void UPCGBasePointData::AddSinglePointFromActor(AActor * InActor,bool * bOutOptionalSanitizedTagAttributeName=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564254)

Комментарий исходника

```
Adds a single point based on the given actor
```

<a id="sym-573691"></a>

## UPCGBasePointData::IsValidRef

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 105 · prototype

```
bool UPCGBasePointData::IsValidRef(const PCGPointOctree::FPointRef & InPointRef) const
```

Явное объявление · строки 105–105

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573692"></a>

## UPCGBasePointData::GetNumPoints

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 108 · prototype

```
int32 UPCGBasePointData::GetNumPoints() const
```

Явное объявление · строки 108–108

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573693"></a>

## UPCGBasePointData::IsEmpty

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 111 · function

```
bool UPCGBasePointData::IsEmpty() const
```

AST · строки 111–111

```
111 Возвращает GetNumPoints() == 0
```

<a id="sym-573694"></a>

## UPCGBasePointData::SetNumPoints

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 114 · prototype

```
void UPCGBasePointData::SetNumPoints(int32 InNumPoints,bool bInitializeValues=true)
```

Явное объявление · строки 114–114

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573695"></a>

## UPCGBasePointData::BP_AllocateProperties

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 117 · function

```
void UPCGBasePointData::BP_AllocateProperties(int32 Properties)
```

AST · строки 117–117

```
117 Вызывает AllocateProperties((EPCGPointNativeProperties)Properties)
```

<a id="sym-573696"></a>

## UPCGBasePointData::AllocateProperties

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 119 · function

```
void UPCGBasePointData::AllocateProperties(EPCGPointNativeProperties Properties)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-573697"></a>

## UPCGBasePointData::FreeProperties

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 120 · function

```
void UPCGBasePointData::FreeProperties(EPCGPointNativeProperties Properties)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-573698"></a>

## UPCGBasePointData::MoveRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 121 · prototype

```
void UPCGBasePointData::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

Явное объявление · строки 121–121

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573699"></a>

## UPCGBasePointData::CopyUnallocatedPropertiesFrom

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 122 · function

```
void UPCGBasePointData::CopyUnallocatedPropertiesFrom(const UPCGBasePointData * InPointData)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-573700"></a>

## UPCGBasePointData::GetTransformsCopy

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 124 · prototype

```
TArray<FTransform> UPCGBasePointData::GetTransformsCopy() const
```

Явное объявление · строки 124–124

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573701"></a>

## UPCGBasePointData::GetValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 138 · prototype

```
TPCGValueRange<T> UPCGBasePointData::GetValueRange(EPCGPointNativeProperties NativeProperty,bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0574.md#sym-573787)

Комментарий исходника

```
Keeping for backward compatibility (prefer using enum template version)
```

<a id="sym-573702"></a>

## UPCGBasePointData::GetValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 141 · prototype

```
TPCGPointNativeProperty<Property>::ValueRange UPCGBasePointData::GetValueRange(bool bAllocate)
```

[Разбор связанной реализации](symbols-0574.md#sym-573785)

<a id="sym-573703"></a>

## UPCGBasePointData::GetTransformValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 143 · prototype

```
FPCGPointTransform::ValueRange UPCGBasePointData::GetTransformValueRange(bool bAllocate=true)
```

Явное объявление · строки 143–143

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573704"></a>

## UPCGBasePointData::GetDensityValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 144 · prototype

```
FPCGPointDensity::ValueRange UPCGBasePointData::GetDensityValueRange(bool bAllocate=true)
```

Явное объявление · строки 144–144

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573705"></a>

## UPCGBasePointData::GetBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 145 · prototype

```
FPCGPointBoundsMin::ValueRange UPCGBasePointData::GetBoundsMinValueRange(bool bAllocate=true)
```

Явное объявление · строки 145–145

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573706"></a>

## UPCGBasePointData::GetBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 146 · prototype

```
FPCGPointBoundsMax::ValueRange UPCGBasePointData::GetBoundsMaxValueRange(bool bAllocate=true)
```

Явное объявление · строки 146–146

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573707"></a>

## UPCGBasePointData::GetColorValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 147 · prototype

```
FPCGPointColor::ValueRange UPCGBasePointData::GetColorValueRange(bool bAllocate=true)
```

Явное объявление · строки 147–147

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573708"></a>

## UPCGBasePointData::GetSteepnessValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 148 · prototype

```
FPCGPointSteepness::ValueRange UPCGBasePointData::GetSteepnessValueRange(bool bAllocate=true)
```

Явное объявление · строки 148–148

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573709"></a>

## UPCGBasePointData::GetSeedValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 149 · prototype

```
FPCGPointSeed::ValueRange UPCGBasePointData::GetSeedValueRange(bool bAllocate=true)
```

Явное объявление · строки 149–149

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573710"></a>

## UPCGBasePointData::GetMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 150 · prototype

```
FPCGPointMetadataEntry::ValueRange UPCGBasePointData::GetMetadataEntryValueRange(bool bAllocate=true)
```

Явное объявление · строки 150–150

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573711"></a>

## UPCGBasePointData::GetConstValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 154 · prototype

```
TConstPCGValueRange<T> UPCGBasePointData::GetConstValueRange(EPCGPointNativeProperties NativeProperty) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573788)

Комментарий исходника

```
Keeping for backward compatibility (prefer using enum template version)
```

<a id="sym-573712"></a>

## UPCGBasePointData::GetConstValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 157 · prototype

```
TPCGPointNativeProperty<Property>::ConstValueRange UPCGBasePointData::GetConstValueRange() const
```

[Разбор связанной реализации](symbols-0574.md#sym-573786)

<a id="sym-573713"></a>

## UPCGBasePointData::GetConstTransformValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 159 · prototype

```
FPCGPointTransform::ConstValueRange UPCGBasePointData::GetConstTransformValueRange() const
```

Явное объявление · строки 159–159

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573714"></a>

## UPCGBasePointData::GetConstDensityValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 160 · prototype

```
FPCGPointDensity::ConstValueRange UPCGBasePointData::GetConstDensityValueRange() const
```

Явное объявление · строки 160–160

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573715"></a>

## UPCGBasePointData::GetConstBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 161 · prototype

```
FPCGPointBoundsMin::ConstValueRange UPCGBasePointData::GetConstBoundsMinValueRange() const
```

Явное объявление · строки 161–161

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573716"></a>

## UPCGBasePointData::GetConstBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 162 · prototype

```
FPCGPointBoundsMax::ConstValueRange UPCGBasePointData::GetConstBoundsMaxValueRange() const
```

Явное объявление · строки 162–162

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573717"></a>

## UPCGBasePointData::GetConstColorValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 163 · prototype

```
FPCGPointColor::ConstValueRange UPCGBasePointData::GetConstColorValueRange() const
```

Явное объявление · строки 163–163

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573718"></a>

## UPCGBasePointData::GetConstSteepnessValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 164 · prototype

```
FPCGPointSteepness::ConstValueRange UPCGBasePointData::GetConstSteepnessValueRange() const
```

Явное объявление · строки 164–164

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573719"></a>

## UPCGBasePointData::GetConstSeedValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 165 · prototype

```
FPCGPointSeed::ConstValueRange UPCGBasePointData::GetConstSeedValueRange() const
```

Явное объявление · строки 165–165

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573720"></a>

## UPCGBasePointData::GetConstMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 166 · prototype

```
FPCGPointMetadataEntry::ConstValueRange UPCGBasePointData::GetConstMetadataEntryValueRange() const
```

Явное объявление · строки 166–166

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-573721"></a>

## UPCGBasePointData::SetPointPropertyValues

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 169 · function

```
void UPCGBasePointData::SetPointPropertyValues(const typename TPCGPointNativeProperty<Property>::Type & InValue)
```

AST · строки 169–174

```
171 Вызывает FreeProperties(TPCGPointNativeProperty<Property>::EnumValue)
172 Объявляет — typename TPCGPointNativeProperty<Property>::ValueRange PropertyValueRange = GetValueRange<TPCGPointNativeProperty<Property>::EnumValue>(/*bAllocate=*/false);
173 Вызывает PropertyValueRange.Set(InValue)
```

<a id="sym-573722"></a>

## UPCGBasePointData::GetPointPropertyValue

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 177 · function

```
const typename TPCGPointNativeProperty<Property>::Type & UPCGBasePointData::GetPointPropertyValue(int32 InPointIndex) const
```

Границы Ctags · строки 177–190

```
179 Объявляет — const typename TPCGPointNativeProperty<Property>::ConstValueRange ConstPropertyValueRange = GetConstValueRange<TPCGPointNativeProperty<Property>::EnumValue>();
180 Если (ConstPropertyValueRange.IsValidIndex(InPointIndex))
182   Возвращает ConstPropertyValueRange[InPointIndex]
184 Иначе
186   Вызывает UE_LOGF(LogPCG, Error, "Invalid point index : %d", InPointIndex)
187   Объявляет — static typename TPCGPointNativeProperty<Property>::Type Invalid;
188   Возвращает Invalid
```

<a id="sym-573723"></a>

## UPCGBasePointData::SetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 193 · prototype

```
UE_API void UPCGBasePointData::SetTransform(const FTransform & InTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-573724"></a>

## UPCGBasePointData::SetDensity

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 196 · prototype

```
UE_API void UPCGBasePointData::SetDensity(float InDensity)
```

Реализация для этой записи пока не установлена.

<a id="sym-573725"></a>

## UPCGBasePointData::SetBoundsMin

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 199 · prototype

```
UE_API void UPCGBasePointData::SetBoundsMin(const FVector & InBoundsMin)
```

Реализация для этой записи пока не установлена.

<a id="sym-573726"></a>

## UPCGBasePointData::SetBoundsMax

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 202 · prototype

```
UE_API void UPCGBasePointData::SetBoundsMax(const FVector & InBoundsMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-573727"></a>

## UPCGBasePointData::SetColor

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 205 · prototype

```
UE_API void UPCGBasePointData::SetColor(const FVector4 & InColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-573728"></a>

## UPCGBasePointData::SetSteepness

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 208 · prototype

```
UE_API void UPCGBasePointData::SetSteepness(float InSteepness)
```

Реализация для этой записи пока не установлена.

<a id="sym-573729"></a>

## UPCGBasePointData::SetSeed

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 211 · prototype

```
UE_API void UPCGBasePointData::SetSeed(int32 InSeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-573730"></a>

## UPCGBasePointData::SetMetadataEntry

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 214 · prototype

```
UE_API void UPCGBasePointData::SetMetadataEntry(int64 InMetadataEntry)
```

Реализация для этой записи пока не установлена.

<a id="sym-573731"></a>

## UPCGBasePointData::SetExtents

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 217 · prototype

```
UE_API void UPCGBasePointData::SetExtents(const FVector & InExtents)
```

[Разбор связанной реализации](symbols-0565.md#sym-564234)

<a id="sym-573732"></a>

## UPCGBasePointData::SetLocalCenter

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 220 · prototype

```
UE_API void UPCGBasePointData::SetLocalCenter(const FVector & InLocalCenter)
```

[Разбор связанной реализации](symbols-0565.md#sym-564235)

<a id="sym-573733"></a>

## UPCGBasePointData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 223 · prototype

```
UE_API const FTransform & UPCGBasePointData::GetTransform(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573734"></a>

## UPCGBasePointData::GetDensity

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 226 · prototype

```
UE_API const float & UPCGBasePointData::GetDensity(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573735"></a>

## UPCGBasePointData::GetBoundsMin

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 229 · prototype

```
UE_API const FVector & UPCGBasePointData::GetBoundsMin(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573736"></a>

## UPCGBasePointData::GetBoundsMax

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 232 · prototype

```
UE_API const FVector & UPCGBasePointData::GetBoundsMax(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573737"></a>

## UPCGBasePointData::GetColor

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 235 · prototype

```
UE_API const FVector4 & UPCGBasePointData::GetColor(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573738"></a>

## UPCGBasePointData::GetSteepness

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 238 · prototype

```
UE_API const float & UPCGBasePointData::GetSteepness(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573739"></a>

## UPCGBasePointData::GetSeed

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 241 · prototype

```
UE_API const int32 & UPCGBasePointData::GetSeed(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573740"></a>

## UPCGBasePointData::GetMetadataEntry

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 244 · prototype

```
UE_API const int64 & UPCGBasePointData::GetMetadataEntry(int32 InPointIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-573741"></a>

## UPCGBasePointData::GetDensityBounds

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 247 · prototype

```
UE_API FBoxSphereBounds UPCGBasePointData::GetDensityBounds(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564244)

<a id="sym-573742"></a>

## UPCGBasePointData::GetLocalDensityBounds

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 250 · prototype

```
UE_API FBox UPCGBasePointData::GetLocalDensityBounds(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564245)

<a id="sym-573743"></a>

## UPCGBasePointData::GetLocalBounds

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 253 · prototype

```
UE_API FBox UPCGBasePointData::GetLocalBounds(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564246)

<a id="sym-573744"></a>

## UPCGBasePointData::GetLocalCenter

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 256 · prototype

```
UE_API FVector UPCGBasePointData::GetLocalCenter(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564247)

<a id="sym-573745"></a>

## UPCGBasePointData::GetExtents

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 259 · prototype

```
UE_API FVector UPCGBasePointData::GetExtents(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564248)

<a id="sym-573746"></a>

## UPCGBasePointData::GetScaledExtents

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 262 · prototype

```
UE_API FVector UPCGBasePointData::GetScaledExtents(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564249)

<a id="sym-573747"></a>

## UPCGBasePointData::GetLocalSize

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 265 · prototype

```
UE_API FVector UPCGBasePointData::GetLocalSize(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564250)

<a id="sym-573748"></a>

## UPCGBasePointData::GetScaledLocalSize

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 268 · prototype

```
UE_API FVector UPCGBasePointData::GetScaledLocalSize(int32 InPointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564251)

<a id="sym-573749"></a>

## UPCGBasePointData::IsPointOctreeDirty

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 271 · function

```
bool UPCGBasePointData::IsPointOctreeDirty() const
```

AST · строки 271–271

```
271 Возвращает bOctreeIsDirty
```

<a id="sym-573750"></a>

## UPCGBasePointData::GetPointOctree

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 272 · prototype

```
UE_API const PCGPointOctree::FPointOctree & UPCGBasePointData::GetPointOctree() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564224)

<a id="sym-573751"></a>

## UPCGBasePointData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 273 · prototype

```
UE_API FBox UPCGBasePointData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564215)

<a id="sym-573752"></a>

## UPCGBasePointData::BP_SetPointsFrom

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 276 · prototype

```
UE_API void UPCGBasePointData::BP_SetPointsFrom(const UPCGBasePointData * InData,const TArray<int32> & InDataIndices)
```

[Разбор связанной реализации](symbols-0565.md#sym-564220)

<a id="sym-573753"></a>

## UPCGBasePointData::SetPointsFrom

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 278 · prototype

```
UE_API void UPCGBasePointData::SetPointsFrom(const UPCGBasePointData * InData,const TArrayView<const int32> & InDataIndices)
```

[Разбор связанной реализации](symbols-0565.md#sym-564221)

<a id="sym-573754"></a>

## UPCGBasePointData::CopyPropertiesTo

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 280 · prototype

```
UE_API void UPCGBasePointData::CopyPropertiesTo(UPCGBasePointData * To,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count,EPCGPointNativeProperties Properties) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564216)

<a id="sym-573755"></a>

## UPCGBasePointData::CopyPropertiesTo

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 281 · prototype

```
UE_API void UPCGBasePointData::CopyPropertiesTo(UPCGBasePointData * To,const TArrayView<const int32> & ReadIndices,const TArrayView<const int32> & WriteIndices,EPCGPointNativeProperties Properties) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564217)

<a id="sym-573756"></a>

## UPCGBasePointData::CopyPointsTo

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 282 · prototype

```
UE_API void UPCGBasePointData::CopyPointsTo(UPCGBasePointData * To,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564218)

<a id="sym-573757"></a>

## UPCGBasePointData::CopyPointsTo

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 283 · prototype

```
UE_API void UPCGBasePointData::CopyPointsTo(UPCGBasePointData * To,const TArrayView<const int32> & ReadIndices,const TArrayView<const int32> & WriteIndices) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564219)

<a id="sym-573758"></a>

## UPCGBasePointData::GetAllocatedProperties

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 284 · function

```
EPCGPointNativeProperties UPCGBasePointData::GetAllocatedProperties(bool bWithInheritance=true) const
```

AST · строки 284–284

```
284 Возвращает EPCGPointNativeProperties::All
```

<a id="sym-573759"></a>

## UPCGBasePointData::SetPoints

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 286 · prototype

```
UE_API void UPCGBasePointData::SetPoints(const UPCGBasePointData * From,UPCGBasePointData * To,const TArrayView<const int32> & InDataIndices,bool bCopyAll)
```

[Разбор связанной реализации](symbols-0565.md#sym-564222)

<a id="sym-573760"></a>

## UPCGBasePointData::GetPropertiesToAllocateFromPointData

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 288 · function

```
EPCGPointNativeProperties UPCGBasePointData::GetPropertiesToAllocateFromPointData(const TArray<const UPCGBasePointData * > & PointDatas)
```

AST · строки 288–338

```
291 Объявляет — EPCGPointNativeProperties PropertiesToAllocate = EPCGPointNativeProperties::None;
292 Перебор — for (const UPCGBasePointData* PointInputData : PointDatas)
294   Обновляет PropertiesToAllocate операцией |= с PointInputData->GetAllocatedProperties()
297 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::Transform) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::Transform>(PointDatas))
299   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::Transform
302 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::Density) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::Density>(PointDatas))
304   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::Density
307 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::BoundsMin) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::BoundsMin>(PointDatas))
309   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::BoundsMin
312 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::BoundsMax) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::BoundsMax>(PointDatas))
314   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::BoundsMax
317 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::Color) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::Color>(PointDatas))
319   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::Color
322 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::Steepness) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::Steepness>(PointDatas))
324   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::Steepness
327 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::Seed) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::Seed>(PointDatas))
329   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::Seed
332 Если (!EnumHasAnyFlags(PropertiesToAllocate, EPCGPointNativeProperties::MetadataEntry) && NeedToAllocateSingleValueProperty<EPCGPointNativeProperties::MetadataEntry>(PointDatas))
334   Обновляет PropertiesToAllocate операцией |= с EPCGPointNativeProperties::MetadataEntry
337 Возвращает PropertiesToAllocate
```

<a id="sym-573761"></a>

## UPCGBasePointData::GetTransformValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 341 · prototype

```
TArray<FTransform> UPCGBasePointData::GetTransformValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564264)

<a id="sym-573762"></a>

## UPCGBasePointData::GetDensityValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 344 · prototype

```
TArray<float> UPCGBasePointData::GetDensityValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564265)

<a id="sym-573763"></a>

## UPCGBasePointData::GetBoundsMinValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 347 · prototype

```
TArray<FVector> UPCGBasePointData::GetBoundsMinValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564266)

<a id="sym-573764"></a>

## UPCGBasePointData::GetBoundsMaxValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 350 · prototype

```
TArray<FVector> UPCGBasePointData::GetBoundsMaxValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564267)

<a id="sym-573765"></a>

## UPCGBasePointData::GetColorValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 353 · prototype

```
TArray<FVector4> UPCGBasePointData::GetColorValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564268)

<a id="sym-573766"></a>

## UPCGBasePointData::GetSteepnessValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 356 · prototype

```
TArray<float> UPCGBasePointData::GetSteepnessValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564269)

<a id="sym-573767"></a>

## UPCGBasePointData::GetSeedValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 359 · prototype

```
TArray<int32> UPCGBasePointData::GetSeedValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564270)

<a id="sym-573768"></a>

## UPCGBasePointData::GetMetadataEntryValuesFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 362 · prototype

```
TArray<int64> UPCGBasePointData::GetMetadataEntryValuesFromRange(const FPCGPointInputRange & InputRange)
```

[Разбор связанной реализации](symbols-0565.md#sym-564271)

<a id="sym-573769"></a>

## UPCGBasePointData::SetTransformValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 365 · prototype

```
void UPCGBasePointData::SetTransformValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FTransform> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564272)

<a id="sym-573770"></a>

## UPCGBasePointData::SetDensityValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 368 · prototype

```
void UPCGBasePointData::SetDensityValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564273)

<a id="sym-573771"></a>

## UPCGBasePointData::SetBoundsMinValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 371 · prototype

```
void UPCGBasePointData::SetBoundsMinValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FVector> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564274)

<a id="sym-573772"></a>

## UPCGBasePointData::SetBoundsMaxValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 374 · prototype

```
void UPCGBasePointData::SetBoundsMaxValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FVector> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564275)

<a id="sym-573773"></a>

## UPCGBasePointData::SetColorValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 377 · prototype

```
void UPCGBasePointData::SetColorValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<FVector4> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564276)

<a id="sym-573774"></a>

## UPCGBasePointData::SetSteepnessValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 380 · prototype

```
void UPCGBasePointData::SetSteepnessValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564277)

<a id="sym-573775"></a>

## UPCGBasePointData::SetSeedValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 383 · prototype

```
void UPCGBasePointData::SetSeedValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<int32> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564278)

<a id="sym-573776"></a>

## UPCGBasePointData::SetMetadataEntryValuesOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 386 · prototype

```
void UPCGBasePointData::SetMetadataEntryValuesOnRange(FPCGPointOutputRange & OutputRange,const TArray<int64> & Values)
```

[Разбор связанной реализации](symbols-0565.md#sym-564279)

<a id="sym-573777"></a>

## UPCGBasePointData::GetPointFromRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 389 · prototype

```
FPCGPoint UPCGBasePointData::GetPointFromRange(const FPCGPointInputRange & InputRange,int32 Index)
```

[Разбор связанной реализации](symbols-0565.md#sym-564280)

<a id="sym-573778"></a>

## UPCGBasePointData::SetPointOnRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 392 · prototype

```
void UPCGBasePointData::SetPointOnRange(FPCGPointOutputRange & OutputRange,int32 Index,const FPCGPoint & Point)
```

[Разбор связанной реализации](symbols-0565.md#sym-564281)

<a id="sym-573779"></a>

## UPCGBasePointData::RebuildOctreeIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 396 · function

```
void UPCGBasePointData::RebuildOctreeIfNeeded() const
```

AST · строки 396–402

```
398 Если (bOctreeIsDirty || !PCGPointOctree.IsValid())
400   Вызывает RebuildOctree()
```

<a id="sym-573780"></a>

## UPCGBasePointData::RebuildOctree

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 404 · prototype

```
UE_API void UPCGBasePointData::RebuildOctree() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564225)

<a id="sym-573781"></a>

## UPCGBasePointData::RecomputeBoundsIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 406 · function

```
void UPCGBasePointData::RecomputeBoundsIfNeeded() const
```

AST · строки 406–412

```
408 Если (bBoundsAreDirty)
410   Вызывает RecomputeBounds()
```

<a id="sym-573782"></a>

## UPCGBasePointData::RecomputeBounds

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 414 · prototype

```
UE_API void UPCGBasePointData::RecomputeBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564223)

<a id="sym-573783"></a>

## UPCGBasePointData::DirtyCache

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 416 · function

```
void UPCGBasePointData::DirtyCache()
```

AST · строки 416–420

```
418 Записывает в bOctreeIsDirty значение true
419 Записывает в bBoundsAreDirty значение true
```

<a id="sym-573784"></a>

## UPCGBasePointData::NeedToAllocateSingleValueProperty

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 425 · function

```
bool UPCGBasePointData::NeedToAllocateSingleValueProperty(const TArray<const UPCGBasePointData * > & PointDatas)
```

AST · строки 425–446

```
427 Операция — using PropertyType = typename TPCGPointNativeProperty<Property>::Type;
430 Объявляет — TOptional<const PropertyType> DefaultValue;
431 Цикл — for (int32 i = 0; i < PointDatas.Num(); ++i)
433   Объявляет — const typename TPCGPointNativeProperty<Property>::ConstValueRange ValueRange = PointDatas[i]->GetConstValueRange<Property>();
434   Объявляет — TOptional<const PropertyType> SingleValue = ValueRange.GetSingleValue();
435   Если (!DefaultValue.IsSet())
437     Записывает в DefaultValue значение SingleValue
439   Иначе
439     Если (DefaultValue.IsSet() && SingleValue.IsSet() && !PCG::Private::MetadataTraits<PropertyType>::Equal(DefaultValue.GetValue(), SingleValue.GetValue()))
441       Возвращает true
445 Возвращает false
```

<a id="sym-573785"></a>

## UPCGBasePointData::GetValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 461 · function

```
TPCGPointNativeProperty<Property>::ValueRange UPCGBasePointData::GetValueRange(bool bAllocate)
```

AST · строки 461–500

```
463 Если (Property == EPCGPointNativeProperties::Transform)
465   Возвращает GetTransformValueRange(bAllocate)
467 Иначе
467   Если (Property == EPCGPointNativeProperties::Density)
469     Возвращает GetDensityValueRange(bAllocate)
471   Иначе
471     Если (Property == EPCGPointNativeProperties::Steepness)
473       Возвращает GetSteepnessValueRange(bAllocate)
475     Иначе
475       Если (Property == EPCGPointNativeProperties::BoundsMin)
477         Возвращает GetBoundsMinValueRange(bAllocate)
479       Иначе
479         Если (Property == EPCGPointNativeProperties::BoundsMax)
481           Возвращает GetBoundsMaxValueRange(bAllocate)
483         Иначе
483           Если (Property == EPCGPointNativeProperties::Color)
485             Возвращает GetColorValueRange(bAllocate)
487           Иначе
487             Если (Property == EPCGPointNativeProperties::Seed)
489               Возвращает GetSeedValueRange(bAllocate)
491             Иначе
491               Если (Property == EPCGPointNativeProperties::MetadataEntry)
493                 Возвращает GetMetadataEntryValueRange(bAllocate)
495               Иначе
497                 Операция — static_assert(TPCGPointUnsupportedProperty<Property>::Value, "Unsupported EPCGPointNativeProperties value");
498                 Возвращает TPCGPointNativeProperty<Property>::ValueRange()
```

<a id="sym-573786"></a>

## UPCGBasePointData::GetConstValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 503 · function

```
TPCGPointNativeProperty<Property>::ConstValueRange UPCGBasePointData::GetConstValueRange() const
```

AST · строки 503–542

```
505 Если (Property == EPCGPointNativeProperties::Transform)
507   Возвращает GetConstTransformValueRange()
509 Иначе
509   Если (Property == EPCGPointNativeProperties::Density)
511     Возвращает GetConstDensityValueRange()
513   Иначе
513     Если (Property == EPCGPointNativeProperties::Steepness)
515       Возвращает GetConstSteepnessValueRange()
517     Иначе
517       Если (Property == EPCGPointNativeProperties::BoundsMin)
519         Возвращает GetConstBoundsMinValueRange()
521       Иначе
521         Если (Property == EPCGPointNativeProperties::BoundsMax)
523           Возвращает GetConstBoundsMaxValueRange()
525         Иначе
525           Если (Property == EPCGPointNativeProperties::Color)
527             Возвращает GetConstColorValueRange()
529           Иначе
529             Если (Property == EPCGPointNativeProperties::Seed)
531               Возвращает GetConstSeedValueRange()
533             Иначе
533               Если (Property == EPCGPointNativeProperties::MetadataEntry)
535                 Возвращает GetConstMetadataEntryValueRange()
537               Иначе
539                 Операция — static_assert(TPCGPointUnsupportedProperty<Property>::Value, "Unsupported EPCGPointNativeProperties value");
540                 Возвращает TPCGPointNativeProperty<Property>::ConstValueRange()
```

<a id="sym-573787"></a>

## UPCGBasePointData::GetValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 545 · function

```
TPCGValueRange<T> UPCGBasePointData::GetValueRange(EPCGPointNativeProperties NativeProperty,bool bAllocate)
```

AST · строки 545–599

```
547 Если (std::is_same_v<T, FTransform>)
549   Если (NativeProperty == EPCGPointNativeProperties::Transform)
551     Возвращает GetTransformValueRange(bAllocate)
554 Иначе
554   Если (std::is_same_v<T, float>)
556     Если (NativeProperty == EPCGPointNativeProperties::Density)
558       Возвращает GetDensityValueRange(bAllocate)
560     Иначе
560       Если (NativeProperty == EPCGPointNativeProperties::Steepness)
562         Возвращает GetSteepnessValueRange(bAllocate)
565   Иначе
565     Если (std::is_same_v<T, FVector>)
567       Если (NativeProperty == EPCGPointNativeProperties::BoundsMin)
569         Возвращает GetBoundsMinValueRange(bAllocate)
571       Иначе
571         Если (NativeProperty == EPCGPointNativeProperties::BoundsMax)
573           Возвращает GetBoundsMaxValueRange(bAllocate)
576     Иначе
576       Если (std::is_same_v<T, FVector4>)
578         Если (NativeProperty == EPCGPointNativeProperties::Color)
580           Возвращает GetColorValueRange(bAllocate)
583       Иначе
583         Если (std::is_same_v<T, int32>)
585           Если (NativeProperty == EPCGPointNativeProperties::Seed)
587             Возвращает GetSeedValueRange(bAllocate)
590         Иначе
590           Если (std::is_same_v<T, int64>)
592             Если (NativeProperty == EPCGPointNativeProperties::MetadataEntry)
594               Возвращает GetMetadataEntryValueRange(bAllocate)
598 Возвращает TPCGValueRange<T>()
```

<a id="sym-573788"></a>

## UPCGBasePointData::GetConstValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 602 · function

```
TConstPCGValueRange<T> UPCGBasePointData::GetConstValueRange(EPCGPointNativeProperties NativeProperty) const
```

AST · строки 602–656

```
604 Если (std::is_same_v<T, FTransform>)
606   Если (NativeProperty == EPCGPointNativeProperties::Transform)
608     Возвращает GetConstTransformValueRange()
611 Иначе
611   Если (std::is_same_v<T, float>)
613     Если (NativeProperty == EPCGPointNativeProperties::Density)
615       Возвращает GetConstDensityValueRange()
617     Иначе
617       Если (NativeProperty == EPCGPointNativeProperties::Steepness)
619         Возвращает GetConstSteepnessValueRange()
622   Иначе
622     Если (std::is_same_v<T, FVector>)
624       Если (NativeProperty == EPCGPointNativeProperties::BoundsMin)
626         Возвращает GetConstBoundsMinValueRange()
628       Иначе
628         Если (NativeProperty == EPCGPointNativeProperties::BoundsMax)
630           Возвращает GetConstBoundsMaxValueRange()
633     Иначе
633       Если (std::is_same_v<T, FVector4>)
635         Если (NativeProperty == EPCGPointNativeProperties::Color)
637           Возвращает GetConstColorValueRange()
640       Иначе
640         Если (std::is_same_v<T, int32>)
642           Если (NativeProperty == EPCGPointNativeProperties::Seed)
644             Возвращает GetConstSeedValueRange()
647         Иначе
647           Если (std::is_same_v <T, int64>)
649             Если (NativeProperty == EPCGPointNativeProperties::MetadataEntry)
651               Возвращает GetConstMetadataEntryValueRange()
655 Возвращает TConstPCGValueRange<T>()
```

<a id="sym-573789"></a>

## FConstPCGPointValueRanges::FConstPCGPointValueRanges

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 660 · prototype

```
FConstPCGPointValueRanges::FConstPCGPointValueRanges()
```

Явное объявление · строки 660–660

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573790"></a>

## FConstPCGPointValueRanges::FConstPCGPointValueRanges

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 662 · function

```
FConstPCGPointValueRanges::FConstPCGPointValueRanges(const UPCGBasePointData * InBasePointData)
```

AST · строки 662–672

```
664 Записывает в TransformRange значение InBasePointData->GetConstTransformValueRange()
665 Записывает в DensityRange значение InBasePointData->GetConstDensityValueRange()
666 Записывает в SteepnessRange значение InBasePointData->GetConstSteepnessValueRange()
667 Записывает в BoundsMinRange значение InBasePointData->GetConstBoundsMinValueRange()
668 Записывает в BoundsMaxRange значение InBasePointData->GetConstBoundsMaxValueRange()
669 Записывает в ColorRange значение InBasePointData->GetConstColorValueRange()
670 Записывает в SeedRange значение InBasePointData->GetConstSeedValueRange()
671 Записывает в MetadataEntryRange значение InBasePointData->GetConstMetadataEntryValueRange()
```

<a id="sym-573791"></a>

## FConstPCGPointValueRanges::GetPoint

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 674 · function

```
FPCGPoint FConstPCGPointValueRanges::GetPoint(int32 Index) const
```

AST · строки 674–684

```
676 Объявляет — FPCGPoint Point(TransformRange[Index], DensityRange[Index], SeedRange[Index]);
677 Записывает в Point.BoundsMin значение BoundsMinRange[Index]
678 Записывает в Point.BoundsMax значение BoundsMaxRange[Index]
679 Записывает в Point.Steepness значение SteepnessRange[Index]
680 Записывает в Point.Color значение ColorRange[Index]
681 Записывает в Point.MetadataEntry значение MetadataEntryRange[Index]
683 Возвращает Point
```

<a id="sym-573792"></a>

## FPCGPointValueRanges::FPCGPointValueRanges

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 698 · prototype

```
FPCGPointValueRanges::FPCGPointValueRanges()
```

Явное объявление · строки 698–698

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573793"></a>

## FPCGPointValueRanges::FPCGPointValueRanges

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 700 · function

```
FPCGPointValueRanges::FPCGPointValueRanges(UPCGBasePointData * InBasePointData,bool bAllocate=true)
```

AST · строки 700–748

```
702 Объявляет — EPCGPointNativeProperties AllocatedProperties = InBasePointData->GetAllocatedProperties(/*bWithInheritance=*/false);
706 Объявляет — const bool bIsSingleOrphanPointData = !bAllocate && InBasePointData->GetNumPoints() == 1 && !InBasePointData->HasSpatialDataParent();
707 Объявляет — const bool bMustCreateRange = bAllocate || bIsSingleOrphanPointData;
709 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::Transform))
711   Записывает в TransformRange значение InBasePointData->GetTransformValueRange(bAllocate)
714 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::Density))
716   Записывает в DensityRange значение InBasePointData->GetDensityValueRange(bAllocate)
719 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::Steepness))
721   Записывает в SteepnessRange значение InBasePointData->GetSteepnessValueRange(bAllocate)
724 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::BoundsMin))
726   Записывает в BoundsMinRange значение InBasePointData->GetBoundsMinValueRange(bAllocate)
729 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::BoundsMax))
731   Записывает в BoundsMaxRange значение InBasePointData->GetBoundsMaxValueRange(bAllocate)
734 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::Color))
736   Записывает в ColorRange значение InBasePointData->GetColorValueRange(bAllocate)
739 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::Seed))
741   Записывает в SeedRange значение InBasePointData->GetSeedValueRange(bAllocate)
744 Если (bMustCreateRange || EnumHasAnyFlags(AllocatedProperties, EPCGPointNativeProperties::MetadataEntry))
746   Записывает в MetadataEntryRange значение InBasePointData->GetMetadataEntryValueRange(bAllocate)
```

<a id="sym-573794"></a>

## FPCGPointValueRanges::SetFromPoint

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 759 · function

```
void FPCGPointValueRanges::SetFromPoint(int32 Index,const FPCGPoint & Point)
```

AST · строки 759–800

```
761 Если (!TransformRange.IsEmpty())
763   Записывает в TransformRange[Index] значение Point.Transform
766 Если (!DensityRange.IsEmpty())
768   Записывает в DensityRange[Index] значение Point.Density
771 Если (!SteepnessRange.IsEmpty())
773   Записывает в SteepnessRange[Index] значение Point.Steepness
776 Если (!BoundsMinRange.IsEmpty())
778   Записывает в BoundsMinRange[Index] значение Point.BoundsMin
781 Если (!BoundsMaxRange.IsEmpty())
783   Записывает в BoundsMaxRange[Index] значение Point.BoundsMax
786 Если (!ColorRange.IsEmpty())
788   Записывает в ColorRange[Index] значение Point.Color
791 Если (!SeedRange.IsEmpty())
793   Записывает в SeedRange[Index] значение Point.Seed
796 Если (!MetadataEntryRange.IsEmpty())
798   Записывает в MetadataEntryRange[Index] значение Point.MetadataEntry
```

<a id="sym-573795"></a>

## FPCGPointValueRanges::SetFromValueRanges

Plugins/PCG/Source/PCG/Public/Data/PCGBasePointData.h, строка 802 · function

```
void FPCGPointValueRanges::SetFromValueRanges(int32 WriteIndex,const FConstPCGPointValueRanges & ReadRange,int32 ReadIndex)
```

AST · строки 802–843

```
804 Если (!TransformRange.IsEmpty())
806   Записывает в TransformRange[WriteIndex] значение ReadRange.TransformRange[ReadIndex]
809 Если (!DensityRange.IsEmpty())
811   Записывает в DensityRange[WriteIndex] значение ReadRange.DensityRange[ReadIndex]
814 Если (!SteepnessRange.IsEmpty())
816   Записывает в SteepnessRange[WriteIndex] значение ReadRange.SteepnessRange[ReadIndex]
819 Если (!BoundsMinRange.IsEmpty())
821   Записывает в BoundsMinRange[WriteIndex] значение ReadRange.BoundsMinRange[ReadIndex]
824 Если (!BoundsMaxRange.IsEmpty())
826   Записывает в BoundsMaxRange[WriteIndex] значение ReadRange.BoundsMaxRange[ReadIndex]
829 Если (!ColorRange.IsEmpty())
831   Записывает в ColorRange[WriteIndex] значение ReadRange.ColorRange[ReadIndex]
834 Если (!SeedRange.IsEmpty())
836   Записывает в SeedRange[WriteIndex] значение ReadRange.SeedRange[ReadIndex]
839 Если (!MetadataEntryRange.IsEmpty())
841   Записывает в MetadataEntryRange[WriteIndex] значение ReadRange.MetadataEntryRange[ReadIndex]
```

<a id="sym-573796"></a>

## FPCGCollisionShape::FPCGCollisionShape

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShape.h, строка 28 · prototype

```
FPCGCollisionShape::FPCGCollisionShape()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573797"></a>

## FPCGCollisionShape::FPCGCollisionShape

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShape.h, строка 29 · prototype

```
UE_API FPCGCollisionShape::FPCGCollisionShape(FCollisionShape InShape,const FPCGContext * InOptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564282)

<a id="sym-573798"></a>

## FPCGCollisionShape::ToCollisionShape

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShape.h, строка 55 · prototype

```
UE_API FCollisionShape FPCGCollisionShape::ToCollisionShape(const FPCGContext * InOptionalContext=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564283)

<a id="sym-573799"></a>

## UPCGCollisionShapeData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 24 · prototype

```
void UPCGCollisionShapeData::Initialize(UShapeComponent * InShape)
```

[Разбор связанной реализации](symbols-0565.md#sym-564284)

<a id="sym-573800"></a>

## UPCGCollisionShapeData::IsSupported

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 25 · prototype

```
bool UPCGCollisionShapeData::IsSupported(UShapeComponent * InShape)
```

[Разбор связанной реализации](symbols-0565.md#sym-564285)

<a id="sym-573801"></a>

## UPCGCollisionShapeData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 28 · prototype

```
UPCGCollisionShapeData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoPrimitive)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573802"></a>

## UPCGCollisionShapeData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 33 · function

```
int UPCGCollisionShapeData::GetDimension() const
```

AST · строки 33–33

```
33 Возвращает 3
```

<a id="sym-573803"></a>

## UPCGCollisionShapeData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 34 · function

```
FBox UPCGCollisionShapeData::GetBounds() const
```

AST · строки 34–34

```
34 Возвращает CachedBounds
```

<a id="sym-573804"></a>

## UPCGCollisionShapeData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 35 · function

```
FBox UPCGCollisionShapeData::GetStrictBounds() const
```

AST · строки 35–35

```
35 Возвращает CachedStrictBounds
```

<a id="sym-573805"></a>

## UPCGCollisionShapeData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 36 · prototype

```
bool UPCGCollisionShapeData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564287)

<a id="sym-573806"></a>

## UPCGCollisionShapeData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 40 · prototype

```
UPCGSpatialData * UPCGCollisionShapeData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564292)

<a id="sym-573807"></a>

## UPCGCollisionShapeData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 45 · prototype

```
const UPCGPointData * UPCGCollisionShapeData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564289)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache implementation
```

<a id="sym-573808"></a>

## UPCGCollisionShapeData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 46 · prototype

```
const UPCGPointArrayData * UPCGCollisionShapeData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564290)

<a id="sym-573809"></a>

## UPCGCollisionShapeData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 49 · function

```
const FTransform & UPCGCollisionShapeData::GetTransform() const
```

Границы Ctags · строки 49–49

```
49 Возвращает Transform
```

<a id="sym-573810"></a>

## UPCGCollisionShapeData::GetCollisionShape

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 50 · function

```
const FCollisionShape & UPCGCollisionShapeData::GetCollisionShape() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Shape
```

<a id="sym-573811"></a>

## UPCGCollisionShapeData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionShapeData.h, строка 53 · prototype

```
const UPCGBasePointData * UPCGCollisionShapeData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564291)

<a id="sym-573812"></a>

## FPCGCollisionWrapper::FPCGCollisionWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 30 · prototype

```
FPCGCollisionWrapper::FPCGCollisionWrapper()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573813"></a>

## FPCGCollisionWrapper::~FPCGCollisionWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 31 · prototype

```
UE_API FPCGCollisionWrapper::~FPCGCollisionWrapper()
```

[Разбор связанной реализации](symbols-0565.md#sym-564293)

<a id="sym-573814"></a>

## FPCGCollisionWrapper::FPCGCollisionWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 32 · prototype

```
FPCGCollisionWrapper::FPCGCollisionWrapper(const FPCGCollisionWrapper &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-573815"></a>

## FPCGCollisionWrapper::FPCGCollisionWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 33 · prototype

```
FPCGCollisionWrapper::FPCGCollisionWrapper(FPCGCollisionWrapper && Other)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573816"></a>

## FPCGCollisionWrapper::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 34 · prototype

```
FPCGCollisionWrapper & FPCGCollisionWrapper::operator =(const FPCGCollisionWrapper &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-573817"></a>

## FPCGCollisionWrapper::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 35 · prototype

```
FPCGCollisionWrapper & FPCGCollisionWrapper::operator =(FPCGCollisionWrapper && Other)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-573818"></a>

## FPCGCollisionWrapper::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 38 · prototype

```
UE_API bool FPCGCollisionWrapper::Initialize(const IPCGAttributeAccessor * Accessor,const IPCGAttributeAccessorKeys * Keys)
```

[Разбор связанной реализации](symbols-0565.md#sym-564298)

Комментарий исходника

```
Simple API - does both the prepare & create body instances in a single step
```

<a id="sym-573819"></a>

## FPCGCollisionWrapper::Uninitialize

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 39 · prototype

```
UE_API void FPCGCollisionWrapper::Uninitialize()
```

[Разбор связанной реализации](symbols-0565.md#sym-564294)

<a id="sym-573820"></a>

## FPCGCollisionWrapper::Prepare

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 42 · prototype

```
UE_API bool FPCGCollisionWrapper::Prepare(const IPCGAttributeAccessor * Accessor,const IPCGAttributeAccessorKeys * Keys,TArray<FSoftObjectPath> & MeshPathsToLoad)
```

[Разбор связанной реализации](symbols-0565.md#sym-564295)

Комментарий исходника

```
Advanced API - allows to do async loading as we separate the mesh finding part from the body creation part
```

<a id="sym-573821"></a>

## FPCGCollisionWrapper::CreateBodyInstances

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 43 · prototype

```
UE_API void FPCGCollisionWrapper::CreateBodyInstances(const TArray<FSoftObjectPath> & MeshPaths)
```

[Разбор связанной реализации](symbols-0565.md#sym-564297)

<a id="sym-573822"></a>

## FPCGCollisionWrapper::GetBodyInstance

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 46 · prototype

```
UE_API FBodyInstance * FPCGCollisionWrapper::GetBodyInstance(int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564299)

Комментарий исходника

```
Retrieves the body instance associated to the entry given by its index
```

<a id="sym-573823"></a>

## FPCGCollisionWrapper::GetShapeArray

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 49 · prototype

```
UE_API void FPCGCollisionWrapper::GetShapeArray(int32 EntryIndex,EPCGCollisionQueryFlag QueryFlag,PhysicsInterfaceTypes::FInlineShapeArray & OutShapeArray) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564300)

Комментарий исходника

```
Retrieves the shape list for a given entry matching the query flag
```

<a id="sym-573824"></a>

## FPCGCollisionWrapper::GetShapeArray

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 52 · prototype

```
UE_API bool FPCGCollisionWrapper::GetShapeArray(FBodyInstance * BodyInstance,EPCGCollisionQueryFlag QueryFlag,PhysicsInterfaceTypes::FInlineShapeArray & OutShapeArray)
```

[Разбор связанной реализации](symbols-0565.md#sym-564301)

Комментарий исходника

```
Retrieves the shape list for a given body, matching the query flag. Returns false if we selected the other type for the 'SimpleFirst' or 'ComplexFirst' cases.
```

<a id="sym-573825"></a>

## UPCGCollisionWrapperData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 68 · prototype

```
bool UPCGCollisionWrapperData::Initialize(const UPCGBasePointData * InPointData,const FPCGAttributePropertyInputSelector & InCollisionSelector,EPCGCollisionQueryFlag InCollisionQueryFlag)
```

[Разбор связанной реализации](symbols-0565.md#sym-564302)

Комментарий исходника

```
Inititializes the collision wrapper on a point data based on the provided attribute selector
```

<a id="sym-573826"></a>

## UPCGCollisionWrapperData::PreInitializeAndGatherMeshesEx

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 71 · prototype

```
bool UPCGCollisionWrapperData::PreInitializeAndGatherMeshesEx(const UPCGBasePointData * InPointData,const FPCGAttributePropertyInputSelector & InCollisionSelector,EPCGCollisionQueryFlag InCollisionQueryFlag,TArray<FSoftObjectPath> & OutMeshesToLoad)
```

[Разбор связанной реализации](symbols-0565.md#sym-564303)

Комментарий исходника

```
Advanced API for async loading
```

<a id="sym-573827"></a>

## UPCGCollisionWrapperData::FinalizeInitializationEx

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 72 · prototype

```
void UPCGCollisionWrapperData::FinalizeInitializationEx(const TArray<FSoftObjectPath> & InMeshPaths)
```

[Разбор связанной реализации](symbols-0565.md#sym-564304)

<a id="sym-573828"></a>

## UPCGCollisionWrapperData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 75 · prototype

```
UPCGCollisionWrapperData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoPrimitive)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData Interface
```

<a id="sym-573829"></a>

## UPCGCollisionWrapperData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 77 · prototype

```
void UPCGCollisionWrapperData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564307)

<a id="sym-573830"></a>

## UPCGCollisionWrapperData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 78 · prototype

```
void UPCGCollisionWrapperData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564308)

<a id="sym-573831"></a>

## UPCGCollisionWrapperData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 82 · function

```
int UPCGCollisionWrapperData::GetDimension() const
```

AST · строки 82–82

```
82 Возвращает 3
```

<a id="sym-573832"></a>

## UPCGCollisionWrapperData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 83 · prototype

```
FBox UPCGCollisionWrapperData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564309)

<a id="sym-573833"></a>

## UPCGCollisionWrapperData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 84 · prototype

```
FBox UPCGCollisionWrapperData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564310)

<a id="sym-573834"></a>

## UPCGCollisionWrapperData::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 85 · prototype

```
const UPCGPointData * UPCGCollisionWrapperData::ToPointData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564311)

<a id="sym-573835"></a>

## UPCGCollisionWrapperData::ToPointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 86 · prototype

```
const UPCGPointArrayData * UPCGCollisionWrapperData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564312)

<a id="sym-573836"></a>

## UPCGCollisionWrapperData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 87 · prototype

```
bool UPCGCollisionWrapperData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564313)

<a id="sym-573837"></a>

## UPCGCollisionWrapperData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 89 · prototype

```
UPCGSpatialData * UPCGCollisionWrapperData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564317)

<a id="sym-573838"></a>

## UPCGCollisionWrapperData::GetPointData

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 95 · function

```
const UPCGBasePointData * UPCGCollisionWrapperData::GetPointData() const
```

AST · строки 95–95

```
95 Возвращает RawPointData
```

<a id="sym-573839"></a>

## UPCGCollisionWrapperData::GetCollisionFlag

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 101 · function

```
EPCGCollisionQueryFlag UPCGCollisionWrapperData::GetCollisionFlag() const
```

AST · строки 101–101

```
101 Возвращает CollisionQueryFlag
```

<a id="sym-573840"></a>

## UPCGCollisionWrapperData::GetCollisionWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 102 · function

```
const FPCGCollisionWrapper & UPCGCollisionWrapperData::GetCollisionWrapper() const
```

Границы Ctags · строки 102–102

```
102 Возвращает CollisionWrapper
```

<a id="sym-573841"></a>

## UPCGCollisionWrapperData::GetCachedShapes

Plugins/PCG/Source/PCG/Public/Data/PCGCollisionWrapperData.h, строка 105 · prototype

```
const PhysicsInterfaceTypes::FInlineShapeArray & UPCGCollisionWrapperData::GetCachedShapes(int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564305)

<a id="sym-573842"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 23 · prototype

```
FPCGDataPtrWrapper::FPCGDataPtrWrapper()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-573843"></a>

## FPCGDataPtrWrapper::~FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 24 · prototype

```
UE_API FPCGDataPtrWrapper::~FPCGDataPtrWrapper()
```

[Разбор связанной реализации](symbols-0565.md#sym-564319)

<a id="sym-573844"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 25 · prototype

```
UE_API FPCGDataPtrWrapper::FPCGDataPtrWrapper(const FPCGDataPtrWrapper & InWrapper)
```

[Разбор связанной реализации](symbols-0565.md#sym-564320)

<a id="sym-573845"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 26 · prototype

```
UE_API FPCGDataPtrWrapper::FPCGDataPtrWrapper(FPCGDataPtrWrapper && InWrapper)
```

[Разбор связанной реализации](symbols-0565.md#sym-564321)

<a id="sym-573846"></a>

## FPCGDataPtrWrapper::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 27 · prototype

```
UE_API FPCGDataPtrWrapper & FPCGDataPtrWrapper::operator =(const FPCGDataPtrWrapper & InWrapper)
```

[Разбор связанной реализации](symbols-0565.md#sym-564322)

<a id="sym-573847"></a>

## FPCGDataPtrWrapper::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 28 · prototype

```
UE_API FPCGDataPtrWrapper & FPCGDataPtrWrapper::operator =(FPCGDataPtrWrapper && InWrapper)
```

[Разбор связанной реализации](symbols-0565.md#sym-564323)

<a id="sym-573848"></a>

## FPCGDataPtrWrapper::FPCGDataPtrWrapper

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 30 · prototype

```
UE_API FPCGDataPtrWrapper::FPCGDataPtrWrapper(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564324)

<a id="sym-573849"></a>

## FPCGDataPtrWrapper::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 31 · prototype

```
UE_API FPCGDataPtrWrapper & FPCGDataPtrWrapper::operator =(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564325)

<a id="sym-573850"></a>

## FPCGDataPtrWrapper::operator const UPCGData*

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 33 · function

```
FPCGDataPtrWrapper::operator const UPCGData*() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Data
```

<a id="sym-573851"></a>

## FPCGDataPtrWrapper::operator ->

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 34 · function

```
const UPCGData * FPCGDataPtrWrapper::operator ->() const
```

AST · строки 34–34

```
34 Возвращает Data
```

<a id="sym-573852"></a>

## FPCGDataPtrWrapper::Get

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 35 · function

```
const UPCGData * FPCGDataPtrWrapper::Get() const
```

AST · строки 35–35

```
35 Возвращает Data
```

<a id="sym-573853"></a>

## FPCGDataPtrWrapper::GetObjectPtr

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 36 · function

```
const TObjectPtr<const UPCGData> FPCGDataPtrWrapper::GetObjectPtr() const
```

AST · строки 36–36

```
36 Возвращает Data
```

<a id="sym-573854"></a>

## FPCGDataPtrWrapper::IsA

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 39 · function

```
bool FPCGDataPtrWrapper::IsA() const
```

AST · строки 39–42

```
41 Возвращает Data && Data.IsA<Class>()
```

<a id="sym-573855"></a>

## FPCGDataPtrWrapper::Serialize

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 44 · prototype

```
UE_API bool FPCGDataPtrWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0565.md#sym-564331)

<a id="sym-573856"></a>

## FPCGDataPtrWrapper::ImportTextItem

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 45 · prototype

```
UE_API bool FPCGDataPtrWrapper::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0565.md#sym-564332)

<a id="sym-573857"></a>

## FPCGDataPtrWrapper::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 46 · prototype

```
UE_API bool FPCGDataPtrWrapper::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0565.md#sym-564333)

<a id="sym-573858"></a>

## FPCGDataPtrWrapper::IncRefCount

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 49 · prototype

```
UE_API void FPCGDataPtrWrapper::IncRefCount(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564326)

<a id="sym-573859"></a>

## FPCGDataPtrWrapper::DecRefCount

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 50 · prototype

```
UE_API void FPCGDataPtrWrapper::DecRefCount(const TWeakObjectPtr<const UPCGData> & InWeakData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564328)

<a id="sym-573860"></a>

## FPCGDataPtrWrapper::IncRefCount

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 52 · prototype

```
UE_API void FPCGDataPtrWrapper::IncRefCount()
```

[Разбор связанной реализации](symbols-0565.md#sym-564327)

<a id="sym-573861"></a>

## FPCGDataPtrWrapper::DecRefCount

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 53 · prototype

```
UE_API void FPCGDataPtrWrapper::DecRefCount()
```

[Разбор связанной реализации](symbols-0565.md#sym-564330)

<a id="sym-573862"></a>

## Cast

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 77 · function

```
TCopyQualifiersFromTo_T<const TObjectPtr<const UPCGData>,To> * Cast(const FPCGDataPtrWrapper & InSrc)
```

AST · строки 77–80

```
79 Возвращает Cast<To>(InSrc.GetObjectPtr())
```

<a id="sym-573863"></a>

## CastChecked

Plugins/PCG/Source/PCG/Public/Data/PCGDataPtrWrapper.h, строка 83 · function

```
TCopyQualifiersFromTo_T<const TObjectPtr<const UPCGData>,To> * CastChecked(const FPCGDataPtrWrapper & InSrc,ECastCheckedType::Type CheckType=ECastCheckedType::NullChecked)
```

AST · строки 83–86

```
85 Возвращает CastChecked<To>(InSrc.GetObjectPtr(), CheckType)
```

<a id="sym-573864"></a>

## UPCGDifferenceData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 37 · prototype

```
UE_API void UPCGDifferenceData::Initialize(const UPCGSpatialData * InData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564335)

<a id="sym-573865"></a>

## UPCGDifferenceData::K2_AddDifference

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 40 · prototype

```
UE_API void UPCGDifferenceData::K2_AddDifference(const UPCGSpatialData * InDifference)
```

[Разбор связанной реализации](symbols-0565.md#sym-564336)

<a id="sym-573866"></a>

## UPCGDifferenceData::AddDifference

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 43 · function

```
void UPCGDifferenceData::AddDifference(const UPCGSpatialData * InDifference)
```

Передаёт управление AddDifference с аргументами nullptr, InDifference. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает AddDifference(nullptr, InDifference)
```

<a id="sym-573867"></a>

## UPCGDifferenceData::AddDifference

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 45 · prototype

```
UE_API void UPCGDifferenceData::AddDifference(FPCGContext * InContext,const UPCGSpatialData * InDifference)
```

[Разбор связанной реализации](symbols-0565.md#sym-564337)

<a id="sym-573868"></a>

## UPCGDifferenceData::SetDensityFunction

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 48 · prototype

```
UE_API void UPCGDifferenceData::SetDensityFunction(EPCGDifferenceDensityFunction InDensityFunction)
```

[Разбор связанной реализации](symbols-0565.md#sym-564338)

<a id="sym-573869"></a>

## UPCGDifferenceData::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 54 · prototype

```
UE_API void UPCGDifferenceData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0565.md#sym-564339)

<a id="sym-573870"></a>

## UPCGDifferenceData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 59 · prototype

```
UE_API void UPCGDifferenceData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564340)

<a id="sym-573871"></a>

## UPCGDifferenceData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 64 · prototype

```
UPCGDifferenceData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoComposite)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573872"></a>

## UPCGDifferenceData::ComputeCrc

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 68 · prototype

```
UE_API FPCGCrc UPCGDifferenceData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564342)

<a id="sym-573873"></a>

## UPCGDifferenceData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 69 · prototype

```
UE_API void UPCGDifferenceData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564343)

<a id="sym-573874"></a>

## UPCGDifferenceData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 74 · prototype

```
UE_API int UPCGDifferenceData::GetDimension() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564344)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-573875"></a>

## UPCGDifferenceData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 75 · prototype

```
UE_API FBox UPCGDifferenceData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564345)

<a id="sym-573876"></a>

## UPCGDifferenceData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 76 · prototype

```
UE_API FBox UPCGDifferenceData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564346)

<a id="sym-573877"></a>

## UPCGDifferenceData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 77 · prototype

```
UE_API bool UPCGDifferenceData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564347)

<a id="sym-573878"></a>

## UPCGDifferenceData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 78 · prototype

```
UE_API bool UPCGDifferenceData::HasNonTrivialTransform() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564348)

<a id="sym-573879"></a>

## UPCGDifferenceData::FindFirstConcreteShapeFromNetwork

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 79 · function

```
const UPCGSpatialData * UPCGDifferenceData::FindFirstConcreteShapeFromNetwork() const
```

AST · строки 79–79

```
79 Возвращает GetSource() ? GetSource()->FindFirstConcreteShapeFromNetwork() : nullptr
```

<a id="sym-573880"></a>

## UPCGDifferenceData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 80 · prototype

```
UE_API void UPCGDifferenceData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564354)

<a id="sym-573881"></a>

## UPCGDifferenceData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 82 · prototype

```
UE_API UPCGSpatialData * UPCGDifferenceData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564353)

<a id="sym-573882"></a>

## UPCGDifferenceData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 87 · prototype

```
UE_API const UPCGPointData * UPCGDifferenceData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564349)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-573883"></a>

## UPCGDifferenceData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 88 · prototype

```
UE_API const UPCGPointArrayData * UPCGDifferenceData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564350)

<a id="sym-573884"></a>

## UPCGDifferenceData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 103 · prototype

```
UE_API const UPCGBasePointData * UPCGDifferenceData::CreateBasePointData(FPCGContext * Context,const UPCGBasePointData * SourcePointData,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564351)

<a id="sym-573885"></a>

## UPCGDifferenceData::GetSource

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 106 · function

```
const UPCGSpatialData * UPCGDifferenceData::GetSource() const
```

AST · строки 106–106

```
106 Возвращает RawPointerSource
```

<a id="sym-573886"></a>

## UPCGDifferenceData::GetDifference

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 107 · function

```
const UPCGSpatialData * UPCGDifferenceData::GetDifference() const
```

AST · строки 107–107

```
107 Возвращает RawPointerDifference
```

<a id="sym-573887"></a>

## UPCGDifferenceData::GetDifferencesUnion

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 108 · function

```
UPCGUnionData * UPCGDifferenceData::GetDifferencesUnion() const
```

AST · строки 108–108

```
108 Возвращает RawPointerDifferencesUnion
```

<a id="sym-573888"></a>

## UPCGDifferenceData::GetSource

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 110 · function

```
const UPCGSpatialData * UPCGDifferenceData::GetSource() const
```

Возвращает результат Source.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает Source.Get()
```

<a id="sym-573889"></a>

## UPCGDifferenceData::GetDifference

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 111 · function

```
const UPCGSpatialData * UPCGDifferenceData::GetDifference() const
```

Возвращает результат Difference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Difference.Get()
```

<a id="sym-573890"></a>

## UPCGDifferenceData::GetDifferencesUnion

Plugins/PCG/Source/PCG/Public/Data/PCGDifferenceData.h, строка 112 · function

```
UPCGUnionData * UPCGDifferenceData::GetDifferencesUnion() const
```

Возвращает результат DifferencesUnion.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает DifferencesUnion.Get()
```

<a id="sym-573891"></a>

## FPCGDataTypeInfoDynamicMesh::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 24 · prototype

```
FPCGDataTypeInfoDynamicMesh::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::DynamicMesh)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-573892"></a>

## UPCGDynamicMeshData::UPCGDynamicMeshData

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 33 · prototype

```
UPCGDynamicMeshData::UPCGDynamicMeshData(const FObjectInitializer & ObjectInitializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-573893"></a>

## UPCGDynamicMeshData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 35 · prototype

```
void UPCGDynamicMeshData::Initialize(UDynamicMesh * InMesh,bool bCanTakeOwnership=false,const TArray<UMaterialInterface * > & InOptionalMaterials={})
```

[Разбор связанной реализации](symbols-0565.md#sym-564356)

<a id="sym-573894"></a>

## UPCGDynamicMeshData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 36 · prototype

```
void UPCGDynamicMeshData::Initialize(UE::Geometry::FDynamicMesh3 && InMesh,const TArray<UMaterialInterface * > & InOptionalMaterials={})
```

[Разбор связанной реализации](symbols-0565.md#sym-564357)

<a id="sym-573895"></a>

## UPCGDynamicMeshData::K2_Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 45 · function

```
void UPCGDynamicMeshData::K2_Initialize(UDynamicMesh * InMesh,const TArray<UMaterialInterface * > & InMaterials,bool bCanTakeOwnership=false)
```

Передаёт управление Initialize с аргументами InMesh, bCanTakeOwnership, InMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает Initialize(InMesh, bCanTakeOwnership, InMaterials)
```

<a id="sym-573896"></a>

## UPCGDynamicMeshData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 48 · prototype

```
UPCGDynamicMeshData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoDynamicMesh)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573897"></a>

## UPCGDynamicMeshData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 53 · function

```
int UPCGDynamicMeshData::GetDimension() const
```

AST · строки 53–53

```
53 Возвращает 3
```

<a id="sym-573898"></a>

## UPCGDynamicMeshData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 54 · prototype

```
FBox UPCGDynamicMeshData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564359)

<a id="sym-573899"></a>

## UPCGDynamicMeshData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 55 · prototype

```
bool UPCGDynamicMeshData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564361)

<a id="sym-573900"></a>

## UPCGDynamicMeshData::GetDynamicMeshOctree

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 60 · prototype

```
const UE::Geometry::FDynamicMeshOctree3 & UPCGDynamicMeshData::GetDynamicMeshOctree() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564363)

<a id="sym-573901"></a>

## UPCGDynamicMeshData::GetMutableDynamicMesh

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 62 · function

```
UDynamicMesh * UPCGDynamicMeshData::GetMutableDynamicMesh()
```

AST · строки 62–62

```
62 Записывает в bDynamicMeshBoundsAreDirty значение true
62 Записывает в bDynamicMeshOctreeIsDirty значение true
62 Возвращает DynamicMesh
```

<a id="sym-573902"></a>

## UPCGDynamicMeshData::GetDynamicMesh

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 63 · function

```
const UDynamicMesh * UPCGDynamicMeshData::GetDynamicMesh() const
```

AST · строки 63–63

```
63 Возвращает DynamicMesh
```

<a id="sym-573903"></a>

## UPCGDynamicMeshData::SetMaterials

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 66 · prototype

```
void UPCGDynamicMeshData::SetMaterials(const TArray<UMaterialInterface * > & InMaterials)
```

[Разбор связанной реализации](symbols-0565.md#sym-564368)

<a id="sym-573904"></a>

## UPCGDynamicMeshData::SetMaterials

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 68 · prototype

```
void UPCGDynamicMeshData::SetMaterials(TArray<UMaterialInterface * > && InMaterials)
```

[Разбор связанной реализации](symbols-0565.md#sym-564369)

<a id="sym-573905"></a>

## UPCGDynamicMeshData::GetMutableMaterials

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 70 · function

```
TArray<TObjectPtr<UMaterialInterface>> & UPCGDynamicMeshData::GetMutableMaterials()
```

Границы Ctags · строки 70–70

```
70 Возвращает Materials
```

<a id="sym-573906"></a>

## UPCGDynamicMeshData::GetMaterials

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 71 · function

```
const TArray<TObjectPtr<UMaterialInterface>> & UPCGDynamicMeshData::GetMaterials() const
```

Границы Ctags · строки 71–71

```
71 Возвращает Materials
```

<a id="sym-573907"></a>

## UPCGDynamicMeshData::InitializeDynamicMeshComponentFromData

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 74 · prototype

```
void UPCGDynamicMeshData::InitializeDynamicMeshComponentFromData(UDynamicMeshComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564370)

Комментарий исходника

```
Copy the mesh of the data into the component and set the materials.
```

<a id="sym-573908"></a>

## UPCGDynamicMeshData::SupportsFullDataCrc

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 78 · function

```
bool UPCGDynamicMeshData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-573909"></a>

## UPCGDynamicMeshData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 82 · prototype

```
UPCGSpatialData * UPCGDynamicMeshData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564371)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-573910"></a>

## UPCGDynamicMeshData::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 84 · prototype

```
const UPCGPointData * UPCGDynamicMeshData::ToPointData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564367)

<a id="sym-573911"></a>

## UPCGDynamicMeshData::ToPointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 85 · prototype

```
const UPCGPointArrayData * UPCGDynamicMeshData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564366)

<a id="sym-573912"></a>

## UPCGDynamicMeshData::ResetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 90 · prototype

```
void UPCGDynamicMeshData::ResetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564358)

Комментарий исходника

```
const but will set the mutable CachedBounds
```

<a id="sym-573913"></a>

## UPCGDynamicMeshData::ToBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGDynamicMeshData.h, строка 91 · prototype

```
const UPCGBasePointData * UPCGDynamicMeshData::ToBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564364)

<a id="sym-573914"></a>

## UPCGIntersectionData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 27 · prototype

```
UE_API void UPCGIntersectionData::Initialize(const UPCGSpatialData * InA,const UPCGSpatialData * InB)
```

[Разбор связанной реализации](symbols-0565.md#sym-564373)

<a id="sym-573915"></a>

## UPCGIntersectionData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 31 · prototype

```
UE_API void UPCGIntersectionData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564374)

<a id="sym-573916"></a>

## UPCGIntersectionData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 36 · prototype

```
UPCGIntersectionData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoComposite)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573917"></a>

## UPCGIntersectionData::ComputeCrc

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 40 · prototype

```
UE_API FPCGCrc UPCGIntersectionData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564376)

<a id="sym-573918"></a>

## UPCGIntersectionData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 41 · prototype

```
UE_API void UPCGIntersectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564377)

<a id="sym-573919"></a>

## UPCGIntersectionData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 46 · prototype

```
UE_API int UPCGIntersectionData::GetDimension() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564378)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-573920"></a>

## UPCGIntersectionData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 47 · prototype

```
UE_API FBox UPCGIntersectionData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564379)

<a id="sym-573921"></a>

## UPCGIntersectionData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 48 · prototype

```
UE_API FBox UPCGIntersectionData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564380)

<a id="sym-573922"></a>

## UPCGIntersectionData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 49 · prototype

```
UE_API bool UPCGIntersectionData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564381)

<a id="sym-573923"></a>

## UPCGIntersectionData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 50 · prototype

```
UE_API bool UPCGIntersectionData::HasNonTrivialTransform() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564382)

<a id="sym-573924"></a>

## UPCGIntersectionData::FindFirstConcreteShapeFromNetwork

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 51 · prototype

```
UE_API const UPCGSpatialData * UPCGIntersectionData::FindFirstConcreteShapeFromNetwork() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564383)

<a id="sym-573925"></a>

## UPCGIntersectionData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 52 · prototype

```
UE_API void UPCGIntersectionData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564390)

<a id="sym-573926"></a>

## UPCGIntersectionData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 54 · prototype

```
UE_API UPCGSpatialData * UPCGIntersectionData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564389)

<a id="sym-573927"></a>

## UPCGIntersectionData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 59 · prototype

```
UE_API const UPCGPointData * UPCGIntersectionData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564384)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-573928"></a>

## UPCGIntersectionData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 60 · prototype

```
UE_API const UPCGPointArrayData * UPCGIntersectionData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564385)

<a id="sym-573929"></a>

## UPCGIntersectionData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 74 · prototype

```
UE_API UPCGBasePointData * UPCGIntersectionData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564386)

<a id="sym-573930"></a>

## UPCGIntersectionData::CreateAndFilterPointData

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 75 · prototype

```
UE_API UPCGBasePointData * UPCGIntersectionData::CreateAndFilterPointData(FPCGContext * Context,const UPCGSpatialData * X,const UPCGSpatialData * Y,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564387)

<a id="sym-573931"></a>

## UPCGIntersectionData::GetA

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 84 · function

```
const UPCGSpatialData * UPCGIntersectionData::GetA() const
```

AST · строки 84–84

```
84 Возвращает RawPointerA
```

<a id="sym-573932"></a>

## UPCGIntersectionData::GetB

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 85 · function

```
const UPCGSpatialData * UPCGIntersectionData::GetB() const
```

AST · строки 85–85

```
85 Возвращает RawPointerB
```

<a id="sym-573933"></a>

## UPCGIntersectionData::GetA

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 87 · function

```
const UPCGSpatialData * UPCGIntersectionData::GetA() const
```

Возвращает результат A.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает A.Get()
```

<a id="sym-573934"></a>

## UPCGIntersectionData::GetB

Plugins/PCG/Source/PCG/Public/Data/PCGIntersectionData.h, строка 88 · function

```
const UPCGSpatialData * UPCGIntersectionData::GetB() const
```

Возвращает результат B.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает B.Get()
```

<a id="sym-573935"></a>

## UPCGLandscapeData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 73 · prototype

```
UE_API void UPCGLandscapeData::Initialize(const TArray<TWeakObjectPtr<ALandscapeProxy>> & InLandscapes,const FBox & InBounds,const FPCGLandscapeDataProps & InDataProps)
```

Реализация для этой записи пока не установлена.

<a id="sym-573936"></a>

## UPCGLandscapeData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 76 · prototype

```
UE_API void UPCGLandscapeData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564392)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-573937"></a>

## UPCGLandscapeData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 80 · prototype

```
UPCGLandscapeData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoLandscape)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573938"></a>

## UPCGLandscapeData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 85 · prototype

```
UE_API FBox UPCGLandscapeData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564394)

Комментарий исходника

```
~Begin UPGCSpatialData interface
```

<a id="sym-573939"></a>

## UPCGLandscapeData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 86 · prototype

```
UE_API FBox UPCGLandscapeData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564395)

<a id="sym-573940"></a>

## UPCGLandscapeData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 87 · prototype

```
UE_API bool UPCGLandscapeData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564396)

<a id="sym-573941"></a>

## UPCGLandscapeData::SamplePoints

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 88 · prototype

```
UE_API void UPCGLandscapeData::SamplePoints(const TArrayView<const TPair<FTransform,FBox>> & Samples,const TArrayView<FPCGPoint> & OutPoints,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564397)

<a id="sym-573942"></a>

## UPCGLandscapeData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 89 · prototype

```
UE_API bool UPCGLandscapeData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564399)

<a id="sym-573943"></a>

## UPCGLandscapeData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 90 · function

```
bool UPCGLandscapeData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-573944"></a>

## UPCGLandscapeData::PrepareForSpatialQuery

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 91 · prototype

```
UE_API TArray<FPCGTaskId> UPCGLandscapeData::PrepareForSpatialQuery(FPCGContext * InContext,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564406)

<a id="sym-573945"></a>

## UPCGLandscapeData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 92 · prototype

```
UE_API void UPCGLandscapeData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564408)

<a id="sym-573946"></a>

## UPCGLandscapeData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 94 · prototype

```
UE_API UPCGSpatialData * UPCGLandscapeData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564405)

<a id="sym-573947"></a>

## UPCGLandscapeData::SupportsBoundedPointData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 99 · function

```
bool UPCGLandscapeData::SupportsBoundedPointData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-573948"></a>

## UPCGLandscapeData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 100 · function

```
const UPCGPointData * UPCGLandscapeData::CreatePointData(FPCGContext * Context) const
```

AST · строки 100–100

```
100 Возвращает CreatePointData(Context, FBox(EForceInit::ForceInit))
```

<a id="sym-573949"></a>

## UPCGLandscapeData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 101 · prototype

```
UE_API const UPCGPointData * UPCGLandscapeData::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564400)

<a id="sym-573950"></a>

## UPCGLandscapeData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 102 · prototype

```
UE_API const UPCGPointArrayData * UPCGLandscapeData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564401)

<a id="sym-573951"></a>

## UPCGLandscapeData::IsUsingMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 109 · function

```
bool UPCGLandscapeData::IsUsingMetadata() const
```

AST · строки 109–109

```
109 Возвращает DataProps.bGetLayerWeights
```

<a id="sym-573952"></a>

## UPCGLandscapeData::CanSampleVirtualTextures

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 110 · function

```
bool UPCGLandscapeData::CanSampleVirtualTextures() const
```

AST · строки 110–110

```
110 Возвращает DataProps.bSampleVirtualTextures
```

<a id="sym-573953"></a>

## UPCGLandscapeData::CanSampleVirtualTextureNormals

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 111 · function

```
bool UPCGLandscapeData::CanSampleVirtualTextureNormals() const
```

AST · строки 111–111

```
111 Возвращает CanSampleVirtualTextures() && DataProps.bSampleVirtualTextureNormals
```

<a id="sym-573954"></a>

## UPCGLandscapeData::GetLandscapeInfo

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 117 · prototype

```
UE_API const ULandscapeInfo * UPCGLandscapeData::GetLandscapeInfo(const FVector & InPosition) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564404)

Комментарий исходника

```
Returns the landscape info associated to the first landscape that contains the given position
Note that this implicitly removes support for overlapping landscapes, which might be a future TODO
```

<a id="sym-573955"></a>

## UPCGLandscapeData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 119 · prototype

```
UE_API const UPCGBasePointData * UPCGLandscapeData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564402)

<a id="sym-573956"></a>

## UPCGLandscapeData::UseMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeData.h, строка 136 · prototype

```
bool UPCGLandscapeData::UseMetadata() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564403)

<a id="sym-573957"></a>

## UPCGLandscapeSplineData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 28 · prototype

```
UE_API void UPCGLandscapeSplineData::Initialize(ULandscapeSplinesComponent * InSplineComponent)
```

[Разбор связанной реализации](symbols-0565.md#sym-564411)

<a id="sym-573958"></a>

## UPCGLandscapeSplineData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 31 · prototype

```
UE_API void UPCGLandscapeSplineData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564412)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-573959"></a>

## UPCGLandscapeSplineData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 35 · prototype

```
UPCGLandscapeSplineData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoLandscapeSpline)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-573960"></a>

## UPCGLandscapeSplineData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 40 · prototype

```
UE_API FTransform UPCGLandscapeSplineData::GetTransform() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564414)

Комментарий исходника

```
~Begin UPCGPolyLineData interface
```

<a id="sym-573961"></a>

## UPCGLandscapeSplineData::GetNumSegments

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 41 · prototype

```
UE_API int UPCGLandscapeSplineData::GetNumSegments() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564415)

<a id="sym-573962"></a>

## UPCGLandscapeSplineData::GetSegmentLength

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 42 · prototype

```
UE_API FVector::FReal UPCGLandscapeSplineData::GetSegmentLength(int SegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564416)

<a id="sym-573963"></a>

## UPCGLandscapeSplineData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 43 · prototype

```
UE_API FTransform UPCGLandscapeSplineData::GetTransformAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace=true,FBox * OutBounds=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564417)

<a id="sym-573964"></a>

## UPCGLandscapeSplineData::GetCurvatureAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 44 · prototype

```
UE_API FVector::FReal UPCGLandscapeSplineData::GetCurvatureAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564418)

<a id="sym-573965"></a>

## UPCGLandscapeSplineData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 45 · prototype

```
UE_API float UPCGLandscapeSplineData::GetInputKeyAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564419)

<a id="sym-573966"></a>

## UPCGLandscapeSplineData::GetTangentsAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 46 · prototype

```
UE_API void UPCGLandscapeSplineData::GetTangentsAtSegmentStart(int SegmentIndex,FVector & OutArriveTangent,FVector & OutLeaveTangent) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564420)

<a id="sym-573967"></a>

## UPCGLandscapeSplineData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 47 · prototype

```
UE_API FVector::FReal UPCGLandscapeSplineData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564421)

<a id="sym-573968"></a>

## UPCGLandscapeSplineData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 48 · prototype

```
UE_API FVector UPCGLandscapeSplineData::GetLocationAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564422)

<a id="sym-573969"></a>

## UPCGLandscapeSplineData::GetTransformAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 49 · prototype

```
UE_API FTransform UPCGLandscapeSplineData::GetTransformAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564423)

<a id="sym-573970"></a>

## UPCGLandscapeSplineData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 53 · prototype

```
UE_API const UPCGPointData * UPCGLandscapeSplineData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564424)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-573971"></a>

## UPCGLandscapeSplineData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 54 · prototype

```
UE_API const UPCGPointArrayData * UPCGLandscapeSplineData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564425)

<a id="sym-573972"></a>

## UPCGLandscapeSplineData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 58 · prototype

```
UE_API FBox UPCGLandscapeSplineData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564427)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-573973"></a>

## UPCGLandscapeSplineData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 59 · prototype

```
UE_API bool UPCGLandscapeSplineData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564428)

<a id="sym-573974"></a>

## UPCGLandscapeSplineData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 61 · prototype

```
UE_API UPCGSpatialData * UPCGLandscapeSplineData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564429)

<a id="sym-573975"></a>

## UPCGLandscapeSplineData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 64 · prototype

```
UE_API const UPCGBasePointData * UPCGLandscapeSplineData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564426)

<a id="sym-573976"></a>

## UPCGLandscapeSplineData::UpdateReparamTable

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 67 · prototype

```
UE_API void UPCGLandscapeSplineData::UpdateReparamTable()
```

[Разбор связанной реализации](symbols-0565.md#sym-564430)

Комментарий исходника

```
Recompute the reparameterization of the spline by distance.
```

<a id="sym-573977"></a>

## UPCGLandscapeSplineData::GetInterpPointAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 70 · prototype

```
UE_API void UPCGLandscapeSplineData::GetInterpPointAtDistance(int SegmentIndex,FVector::FReal Distance,int32 & OutPointIndex,bool bComputeAlpha,FVector::FReal & OutAlpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564431)

Комментарий исходника

```
Get the index of the first interp point before a given distance. Also computes the Alpha describing how far (in [0, 1]) the sample is between the left and right points.
```

<a id="sym-573978"></a>

## UPCGLandscapeSplineData::CheckSpline

Plugins/PCG/Source/PCG/Public/Data/PCGLandscapeSplineData.h, строка 79 · prototype

```
bool UPCGLandscapeSplineData::CheckSpline() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-0565.md#sym-564414) · [строка 92](symbols-0565.md#sym-564415)

<a id="sym-573979"></a>

## UPCGPointArrayData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 18 · prototype

```
void UPCGPointArrayData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564432)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-573980"></a>

## UPCGPointArrayData::Flatten

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 21 · prototype

```
void UPCGPointArrayData::Flatten()
```

[Разбор связанной реализации](symbols-0565.md#sym-564440)

<a id="sym-573981"></a>

## UPCGPointArrayData::VisitDataNetwork

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 23 · prototype

```
void UPCGPointArrayData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564433)

<a id="sym-573982"></a>

## UPCGPointArrayData::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 24 · prototype

```
const UPCGPointData * UPCGPointArrayData::ToPointData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564434)

<a id="sym-573983"></a>

## UPCGPointArrayData::ToPointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 25 · function

```
const UPCGPointArrayData * UPCGPointArrayData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 25–25

```
25 Возвращает this
```

<a id="sym-573984"></a>

## UPCGPointArrayData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 26 · prototype

```
UPCGSpatialData * UPCGPointArrayData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564435)

<a id="sym-573985"></a>

## UPCGPointArrayData::CopyPropertiesTo

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 27 · prototype

```
void UPCGPointArrayData::CopyPropertiesTo(UPCGBasePointData * To,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count,EPCGPointNativeProperties Properties) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564436)

<a id="sym-573986"></a>

## UPCGPointArrayData::GetAllocatedProperties

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 28 · prototype

```
EPCGPointNativeProperties UPCGPointArrayData::GetAllocatedProperties(bool bWithInheritance=true) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564438)

<a id="sym-573987"></a>

## UPCGPointArrayData::SupportsSpatialDataInheritance

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 29 · prototype

```
bool UPCGPointArrayData::SupportsSpatialDataInheritance() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564439)

<a id="sym-573988"></a>

## UPCGPointArrayData::HasSpatialDataParent

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 30 · function

```
bool UPCGPointArrayData::HasSpatialDataParent() const
```

Результат определяет оператор != для левого операнда ParentData и правого операнда nullptr.

AST · строки 30–30

```
30 Возвращает ParentData != nullptr
```

<a id="sym-573989"></a>

## UPCGPointArrayData::IsValidRef

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 33 · function

```
bool UPCGPointArrayData::IsValidRef(const PCGPointOctree::FPointRef & InPointRef) const
```

AST · строки 33–33

```
33 Возвращает InPointRef.Index >= 0 && InPointRef.Index < GetNumPoints()
```

<a id="sym-573990"></a>

## UPCGPointArrayData::GetNumPoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 35 · function

```
int32 UPCGPointArrayData::GetNumPoints() const
```

Возвращает результат PointArray.GetNumPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает PointArray.GetNumPoints()
```

<a id="sym-573991"></a>

## UPCGPointArrayData::SetNumPoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 36 · prototype

```
void UPCGPointArrayData::SetNumPoints(int32 InNumPoints,bool bInitializeValues=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564442)

<a id="sym-573992"></a>

## UPCGPointArrayData::RemoveAt

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 37 · prototype

```
void UPCGPointArrayData::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-0565.md#sym-564443)

<a id="sym-573993"></a>

## UPCGPointArrayData::AllocateProperties

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 39 · prototype

```
void UPCGPointArrayData::AllocateProperties(EPCGPointNativeProperties Properties)
```

[Разбор связанной реализации](symbols-0565.md#sym-564444)

<a id="sym-573994"></a>

## UPCGPointArrayData::FreeProperties

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 40 · prototype

```
void UPCGPointArrayData::FreeProperties(EPCGPointNativeProperties Properties)
```

[Разбор связанной реализации](symbols-0565.md#sym-564445)

<a id="sym-573995"></a>

## UPCGPointArrayData::MoveRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 41 · prototype

```
void UPCGPointArrayData::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

[Разбор связанной реализации](symbols-0565.md#sym-564446)

<a id="sym-573996"></a>

## UPCGPointArrayData::CopyUnallocatedPropertiesFrom

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 42 · prototype

```
void UPCGPointArrayData::CopyUnallocatedPropertiesFrom(const UPCGBasePointData * InPointData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564447)

<a id="sym-573997"></a>

## UPCGPointArrayData::GetTransformsCopy

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 44 · prototype

```
TArray<FTransform> UPCGPointArrayData::GetTransformsCopy() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564448)

<a id="sym-573998"></a>

## UPCGPointArrayData::GetTransformValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 46 · prototype

```
FPCGPointTransform::ValueRange UPCGPointArrayData::GetTransformValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564450)

<a id="sym-573999"></a>

## UPCGPointArrayData::GetDensityValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 47 · prototype

```
FPCGPointDensity::ValueRange UPCGPointArrayData::GetDensityValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564451)

<a id="sym-574000"></a>

## UPCGPointArrayData::GetBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 48 · prototype

```
FPCGPointBoundsMin::ValueRange UPCGPointArrayData::GetBoundsMinValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564452)

