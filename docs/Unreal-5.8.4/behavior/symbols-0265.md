# Записи 264001–265000

[По модулям](README.md) · [Предыдущий том](symbols-0264.md) · [Следующий том](symbols-0266.md)

<a id="sym-264001"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 131 · function

```
TEST_METHOD(Verify_PreviewSection_Preserves_Transforms)
```

AST · строки 131–175

```
133 Объявляет — using namespace UE::MeshPartition;
135 Вызывает TestCommandBuilder .Do(TEXT("Create transformed mesh and build preview section"), [this]() { // Load reference mesh for comparison const bool bSuccessfullyLoadedMeshes = UE::MeshPartition::TestUtils::LoadMeshes(GroundTruthPreviewMeshes, { TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(TEXT("/MeshPartition/UnitTests/PreviewSectionTransforms_Test.PreviewSectionTransforms_Test"))) }); ASSERT_THAT(IsTrue(bSuccessfullyLoadedMeshes, TEXT("Failed to load GroundTruthPreviewMeshes."))); // Create modifier with specific transform TArray<FBox> Bounds; const FTransform Transform(FVector(1000., 2000., 3000.)); UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 100, 100, 100, 100, Bounds, Transform); // Build preview sections MeshPartitionEditorComponent->BuildMegaMeshPreviewSections({Bounds}); }) .Until(TEXT("Wait for preview section build to complete"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Verify preview section mesh matches ground truth"), [this]() { // Collect preview sections TArray<UE::MeshPartition::APreviewSection*> PreviewSections; MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { PreviewSections.Add(InPreviewSection); return true; }); // Verify section count constexpr int32 ExpectedCount = 1; ASSERT_THAT(AreEqual(ExpectedCount, PreviewSections.Num(), FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSections.Num()))); // Compare with ground truth const bool bAreMeshesEqual = UE::MeshPartition::TestUtils::CompareMesh(GroundTruthPreviewMeshes[0], PreviewSections[0]->GetPreviewMesh().Get()); ASSERT_THAT(IsTrue(bAreMeshesEqual, TEXT("Preview mesh doesn't match expected ground truth with transforms applied."))); })
```

<a id="sym-264002"></a>

## TEST_METHOD::__anone56b14dc0502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 137 · function

```
TEST_METHOD::__anone56b14dc0502()
```

Лямбда AST · строки 137–151

```
136 Захват лямбды — [this]
139 Объявляет — const bool bSuccessfullyLoadedMeshes = UE::MeshPartition::TestUtils::LoadMeshes(GroundTruthPreviewMeshes, { TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(TEXT("/MeshPartition/UnitTests/PreviewSectionTransforms_Test.PreviewSectionTransforms_Test"))) });
142 Вызывает ASSERT_THAT(IsTrue(bSuccessfullyLoadedMeshes, TEXT("Failed to load GroundTruthPreviewMeshes.")))
145 Объявляет — TArray<FBox> Bounds;
146 Объявляет — const FTransform Transform(FVector(1000., 2000., 3000.));
147 Вызывает UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 100, 100, 100, 100, Bounds, Transform)
150 Вызывает MeshPartitionEditorComponent->BuildMegaMeshPreviewSections({Bounds})
```

<a id="sym-264003"></a>

## TEST_METHOD::__anone56b14dc0602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 153 · function

```
TEST_METHOD::__anone56b14dc0602()
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this]
154 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264004"></a>

## TEST_METHOD::__anone56b14dc0702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 157 · function

```
TEST_METHOD::__anone56b14dc0702()
```

Лямбда AST · строки 157–174

```
156 Захват лямбды — [this]
159 Объявляет — TArray<UE::MeshPartition::APreviewSection*> PreviewSections;
160 Вызывает MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { PreviewSections.Add(InPreviewSection); return true; })
167 Объявляет — constexpr int32 ExpectedCount = 1;
168 Вызывает ASSERT_THAT(AreEqual(ExpectedCount, PreviewSections.Num(), FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSections.Num())))
172 Объявляет — const bool bAreMeshesEqual = UE::MeshPartition::TestUtils::CompareMesh(GroundTruthPreviewMeshes[0], PreviewSections[0]->GetPreviewMesh().Get());
173 Вызывает ASSERT_THAT(IsTrue(bAreMeshesEqual, TEXT("Preview mesh doesn't match expected ground truth with transforms applied.")))
```

<a id="sym-264005"></a>

## TEST_METHOD::__anone56b14dc0702::__anone56b14dc0802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 161 · function

```
TEST_METHOD::__anone56b14dc0702::__anone56b14dc0802(UE::MeshPartition::APreviewSection* InPreviewSection)
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — [&]
162 Вызывает PreviewSections.Add(InPreviewSection)
163 Возвращает true
```

<a id="sym-264006"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 180 · function

```
TEST_METHOD(Verify_PreviewSection_Merges_Overlapping_Geometry)
```

AST · строки 180–224

```
182 Объявляет — using namespace UE::MeshPartition;
184 Вызывает TestCommandBuilder .Do(TEXT("Create overlapping modifiers and build preview section"), [this]() { TArray<FBox> Bounds; // Create two base modifiers, a box on top of a plane, we expect them to be merged into a single preview section. UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds); { UE::Geometry::FMinimalBoxMeshGenerator BoxGen; BoxGen.Box = UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 1000.0 * FVector3d::One()); const AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&BoxGen.Generate()), {}, FTransform::Identity); Bounds.Emplace(BaseModifier->GetComponentsBoundingBox(/*bNonColliding = */ true, /* bIncludeChildActors = */ false)); } // Build preview sections MeshPartitionEditorComponent->BuildMegaMeshPreviewSections(Bounds); }) .Until(TEXT("Wait for preview section build to complete"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Verify overlapping geometry was merged into a single section"), [this]() { int32 PreviewSectionCount = 0; MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { ++PreviewSectionCount; return true; }); // We expect that two of the base modifiers got merged into a single preview section due to overlapping. constexpr int32 ExpectedCount = 1; ASSERT_THAT(AreEqual(ExpectedCount, PreviewSectionCount, FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSectionCount))); })
```

<a id="sym-264007"></a>

## TEST_METHOD::__anone56b14dc0902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 186 · function

```
TEST_METHOD::__anone56b14dc0902()
```

Лямбда AST · строки 186–205

```
185 Захват лямбды — [this]
187 Объявляет — TArray<FBox> Bounds;
190 Вызывает UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds)
192 Объявляет — UE::Geometry::FMinimalBoxMeshGenerator BoxGen;
193 Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 1000.0 * FVector3d::One())
195 Объявляет — const AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&BoxGen.Generate()), {}, FTransform::Identity);
200 Вызывает Bounds.Emplace(BaseModifier->GetComponentsBoundingBox(/*bNonColliding = */ true, /* bIncludeChildActors = */ false))
204 Вызывает MeshPartitionEditorComponent->BuildMegaMeshPreviewSections(Bounds)
```

<a id="sym-264008"></a>

## TEST_METHOD::__anone56b14dc0a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 207 · function

```
TEST_METHOD::__anone56b14dc0a02()
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [this]
208 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264009"></a>

## TEST_METHOD::__anone56b14dc0b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 211 · function

```
TEST_METHOD::__anone56b14dc0b02()
```

Лямбда AST · строки 211–223

```
210 Захват лямбды — [this]
212 Объявляет — int32 PreviewSectionCount = 0;
213 Вызывает MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { ++PreviewSectionCount; return true; })
220 Объявляет — constexpr int32 ExpectedCount = 1;
221 Вызывает ASSERT_THAT(AreEqual(ExpectedCount, PreviewSectionCount, FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSectionCount)))
```

<a id="sym-264010"></a>

## TEST_METHOD::__anone56b14dc0b02::__anone56b14dc0c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 214 · function

```
TEST_METHOD::__anone56b14dc0b02::__anone56b14dc0c02(UE::MeshPartition::APreviewSection* InPreviewSection)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — [&]
215 Операция — ++PreviewSectionCount
216 Возвращает true
```

<a id="sym-264011"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 229 · function

```
TEST_METHOD(Verify_PreviewSection_Preserves_NonOnverlapping_Geometry)
```

AST · строки 229–271

```
231 Объявляет — using namespace UE::MeshPartition;
233 Вызывает TestCommandBuilder .Do(TEXT("Create non-overlapping modifiers and build preview sections"), [this]() { TArray<FBox> Bounds; // Create two base modifiers, a box on top of a plane, we expect them to NOT be merged into a single preview section since they are not touching. UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds); { UE::Geometry::FMinimalBoxMeshGenerator BoxGen; BoxGen.Box = UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 1000.0 * FVector3d::One()); const AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&BoxGen.Generate()), {}, FTransform(FVector3d(0.f, 0.f, 2000.f))); Bounds.Emplace(BaseModifier->GetComponentsBoundingBox(/*bNonColliding = */ true, /* bIncludeChildActors = */ false)); } // Build preview sections MeshPartitionEditorComponent->BuildMegaMeshPreviewSections(Bounds); }) .Until(TEXT("Wait for preview section build to complete"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Verify overlapping geometry was merged into a single section"), [this]() { int32 PreviewSectionCount = 0; MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { ++PreviewSectionCount; return true; }); // We expect that two of the base modifiers weren't merged into a single preview section due to not overlapping. constexpr int32 ExpectedCount = 2; ASSERT_THAT(AreEqual(ExpectedCount, PreviewSectionCount, FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSectionCount))); })
```

<a id="sym-264012"></a>

## TEST_METHOD::__anone56b14dc0d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 235 · function

```
TEST_METHOD::__anone56b14dc0d02()
```

Лямбда AST · строки 235–252

```
234 Захват лямбды — [this]
236 Объявляет — TArray<FBox> Bounds;
239 Вызывает UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds)
241 Объявляет — UE::Geometry::FMinimalBoxMeshGenerator BoxGen;
242 Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 1000.0 * FVector3d::One())
243 Объявляет — const AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&BoxGen.Generate()), {}, FTransform(FVector3d(0.f, 0.f, 2000.f)));
247 Вызывает Bounds.Emplace(BaseModifier->GetComponentsBoundingBox(/*bNonColliding = */ true, /* bIncludeChildActors = */ false))
251 Вызывает MeshPartitionEditorComponent->BuildMegaMeshPreviewSections(Bounds)
```

<a id="sym-264013"></a>

## TEST_METHOD::__anone56b14dc0e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 254 · function

```
TEST_METHOD::__anone56b14dc0e02()
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [this]
255 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264014"></a>

## TEST_METHOD::__anone56b14dc0f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 258 · function

```
TEST_METHOD::__anone56b14dc0f02()
```

Лямбда AST · строки 258–270

```
257 Захват лямбды — [this]
259 Объявляет — int32 PreviewSectionCount = 0;
260 Вызывает MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { ++PreviewSectionCount; return true; })
267 Объявляет — constexpr int32 ExpectedCount = 2;
268 Вызывает ASSERT_THAT(AreEqual(ExpectedCount, PreviewSectionCount, FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSectionCount)))
```

<a id="sym-264015"></a>

## TEST_METHOD::__anone56b14dc0f02::__anone56b14dc1002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 261 · function

```
TEST_METHOD::__anone56b14dc0f02::__anone56b14dc1002(UE::MeshPartition::APreviewSection* InPreviewSection)
```

Лямбда AST · строки 261–264

```
260 Захват лямбды — [&]
262 Операция — ++PreviewSectionCount
263 Возвращает true
```

<a id="sym-264016"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 276 · function

```
TEST_METHOD(Verify_PreviewSection_Handles_Aggregated_Bounds)
```

AST · строки 276–329

```
278 Объявляет — using namespace UE::MeshPartition;
280 Вызывает TestCommandBuilder .Do(TEXT("Create multiple modifiers with different orientations"), [this]() { TArray<FBox> Bounds; // Create a base plane at the origin UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds); // Create a second plane rotated 90 degrees around Z and offset FTransform TransformA(FRotator3d(0.f, 0.f, 90.f)); TransformA.SetLocation(FVector3d(0.f, -5000.f, 5000.f)); UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds, TransformA); // Create a third plane rotated 90 degrees around Z and 180 degrees around Y and offset FTransform TransformB(FRotator3d(0.f, 180.f, 90.f)); TransformB.SetLocation(FVector3d(0.f, 5000.f, 5000.f)); UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds, TransformB); { UE::Geometry::FMinimalBoxMeshGenerator BoxGen; BoxGen.Box = UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 1000.0 * FVector3d::One()); AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&BoxGen.Generate()), {}, FTransform(FVector3d(0.f, 0.f, 5000.f))); Bounds.Emplace(BaseModifier->GetComponentsBoundingBox(/*bNonColliding = */ true, /* bIncludeChildActors = */ false)); } // Build preview sections MeshPartitionEditorComponent->BuildMegaMeshPreviewSections(Bounds); }) .Until(TEXT("Wait for preview section build to complete"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Verify correct preview section grouping"), [this]() { int32 PreviewSectionCount = 0; MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { ++PreviewSectionCount; return true; }); // We expect that two elevated planes will be grouped together, making total preview section to be 2 constexpr int32 ExpectedCount = 2; ASSERT_THAT(AreEqual(ExpectedCount, PreviewSectionCount, FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSectionCount))); })
```

<a id="sym-264017"></a>

## TEST_METHOD::__anone56b14dc1102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 282 · function

```
TEST_METHOD::__anone56b14dc1102()
```

Лямбда AST · строки 282–310

```
281 Захват лямбды — [this]
283 Объявляет — TArray<FBox> Bounds;
286 Вызывает UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds)
289 Объявляет — FTransform TransformA(FRotator3d(0.f, 0.f, 90.f));
290 Вызывает TransformA.SetLocation(FVector3d(0.f, -5000.f, 5000.f))
291 Вызывает UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds, TransformA)
294 Объявляет — FTransform TransformB(FRotator3d(0.f, 180.f, 90.f));
295 Вызывает TransformB.SetLocation(FVector3d(0.f, 5000.f, 5000.f))
296 Вызывает UE::MeshPartition::TestUtils::CreateRectangleModifier(MeshPartitionEditorComponent, 10000, 10000, 2, 2, Bounds, TransformB)
299 Объявляет — UE::Geometry::FMinimalBoxMeshGenerator BoxGen;
300 Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 1000.0 * FVector3d::One())
301 Объявляет — AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&BoxGen.Generate()), {}, FTransform(FVector3d(0.f, 0.f, 5000.f)));
305 Вызывает Bounds.Emplace(BaseModifier->GetComponentsBoundingBox(/*bNonColliding = */ true, /* bIncludeChildActors = */ false))
309 Вызывает MeshPartitionEditorComponent->BuildMegaMeshPreviewSections(Bounds)
```

<a id="sym-264018"></a>

## TEST_METHOD::__anone56b14dc1202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 312 · function

```
TEST_METHOD::__anone56b14dc1202()
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264019"></a>

## TEST_METHOD::__anone56b14dc1302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 316 · function

```
TEST_METHOD::__anone56b14dc1302()
```

Лямбда AST · строки 316–328

```
315 Захват лямбды — [this]
317 Объявляет — int32 PreviewSectionCount = 0;
318 Вызывает MeshPartitionEditorComponent->ForAllPreviewSections([&](UE::MeshPartition::APreviewSection* InPreviewSection) { ++PreviewSectionCount; return true; })
325 Объявляет — constexpr int32 ExpectedCount = 2;
326 Вызывает ASSERT_THAT(AreEqual(ExpectedCount, PreviewSectionCount, FString::Printf(TEXT("Expected preview count to be %d, found %d."), ExpectedCount, PreviewSectionCount)))
```

<a id="sym-264020"></a>

## TEST_METHOD::__anone56b14dc1302::__anone56b14dc1402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 319 · function

```
TEST_METHOD::__anone56b14dc1302::__anone56b14dc1402(UE::MeshPartition::APreviewSection* InPreviewSection)
```

Лямбда AST · строки 319–322

```
318 Захват лямбды — [&]
320 Операция — ++PreviewSectionCount
321 Возвращает true
```

<a id="sym-264021"></a>

## AFTER_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionPreviewBuildTests.cpp, строка 331 · function

```
AFTER_EACH()
```

AST · строки 331–335

```
333 Вызывает ScopedEditorWorld.Reset()
334 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-264022"></a>

## BEFORE_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 43 · function

```
BEFORE_EACH()
```

AST · строки 43–112

```
46 Объявляет — FWorldInitializationValues InitializationValues;
47 Вызывает InitializationValues.RequiresHitProxies(false)
48 Вызывает InitializationValues.ShouldSimulatePhysics(false)
49 Вызывает InitializationValues.EnableTraceCollision(false)
50 Вызывает InitializationValues.CreateNavigation(false)
51 Вызывает InitializationValues.CreateAISystem(false)
52 Вызывает InitializationValues.AllowAudioPlayback(false)
53 Вызывает InitializationValues.CreatePhysicsScene(true)
54 Вызывает InitializationValues.CreateWorldPartition(true)
57 Ветка препроцессора — #if AUTOMATED_TESTING_EXECUTE_IN_EDITOR_WORLD
58   Записывает в World значение GEditor->GetEditorWorldContext().World()
59   Ветка препроцессора — #else
61     Записывает в ScopedEditorWorld значение FAutomationEditorCommonUtils::CreateScopedEditorWorld(LevelPath, InitializationValues)
62     Вызывает ASSERT_THAT(IsNotNull(ScopedEditorWorld.Get(), TEXT("Failed to create scoped editor world")))
64     Записывает в World значение ScopedEditorWorld->GetWorld()
66 Вызывает ASSERT_THAT(IsNotNull(World, TEXT("World is not valid")))
69 Вызывает DisableDDCWrite.Emplace(TEXT("MegaMesh.Preview.EnableDDCWrite"), TEXT("0"))
70 Вызывает DisableDDCRead.Emplace(TEXT("MegaMesh.Preview.EnableDDCRead"), TEXT("0"))
73 Записывает в MeshPartition значение ImportHeightmap()
74 Вызывает ASSERT_THAT(IsNotNull(MeshPartition, TEXT("Failed to import heightmap into mesh terrain.")))
76 Записывает в MeshPartitionComponent значение Cast<UMeshPartitionEditorComponent>(MeshPartition->GetMeshPartitionComponent())
77 Вызывает ASSERT_THAT(IsNotNull(MeshPartitionComponent, TEXT("Failed to get MeshPartitionEditorComponent")))
80 Объявляет — const FString TestAutomationDefaultDefinitionPath = TEXT("/MeshPartition/UnitTests/DataAssets/MPD_AutomationTestDefault.MPD_AutomationTestDefault");
81 Объявляет — UMeshPartitionDefinition* MeshPartitionDefinition = LoadObject<UMeshPartitionDefinition>(nullptr, TestAutomationDefaultDefinitionPath);
82 Если (!MeshPartitionDefinition)
84   Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "Failed to load MeshPartitionDefinition (%ls)", *TestAutomationDefaultDefinitionPath)
87 Вызывает MeshPartition->SetMeshPartitionDefinition(MeshPartitionDefinition)
90 Вызывает MeshPartitionComponent->SetPauseTransformerPipeline(true)
93 Объявляет — const FActorSpawnParameters SpawnParams;
94 Записывает в RemeshModifierActor значение World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity, SpawnParams)
96 Объявляет — USceneComponent* SceneComponent = NewObject<USceneComponent>(RemeshModifierActor, TEXT("SceneComponent"));
97 Вызывает RemeshModifierActor->SetRootComponent(SceneComponent)
98 Вызывает SceneComponent->RegisterComponent()
101 Записывает в RemeshModifier значение TestUtils::CreateRemeshModifier( RemeshModifierActor, MeshPartition, FVector::ZeroVector, UnscaledCoverage )
107 Вызывает RemeshModifier->SetTargetEdgeLength(10)
110 Объявляет — const bool bSuccessfullyLoadedWorldPartition = TestUtils::LoadWorldPartitionRegion(World);
111 Вызывает ASSERT_THAT(IsTrue(bSuccessfullyLoadedWorldPartition, TEXT("Failed to load WorldPartition region")))
```

<a id="sym-264023"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 114 · function

```
TEST_METHOD(Verify_RemeshModifier_Can_Be_Added)
```

AST · строки 114–130

```
116 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Added_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264024"></a>

## TEST_METHOD::__anon6632c27d3102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 118 · function

```
TEST_METHOD::__anon6632c27d3102()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this]
119 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264025"></a>

## TEST_METHOD::__anon6632c27d3202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 122 · function

```
TEST_METHOD::__anon6632c27d3202()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264026"></a>

## TEST_METHOD::__anon6632c27d3302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 126 · function

```
TEST_METHOD::__anon6632c27d3302()
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [this]
127 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Added_GroundTruth");
128 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264027"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 132 · function

```
TEST_METHOD(Verify_RemeshModifier_Translation_Functions_Correctly)
```

AST · строки 132–158

```
134 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Apply translation to the actor"), [this]() { const FVector NewActorLocation = { 40., 0., 0. }; RemeshModifierActor->SetActorLocation(NewActorLocation); RemeshModifier->OnChanged(RemeshModifier->ComputeBounds(), EChangeType::StateChange); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Translation_Functions_Correctly_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264028"></a>

## TEST_METHOD::__anon6632c27d3402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 136 · function

```
TEST_METHOD::__anon6632c27d3402()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264029"></a>

## TEST_METHOD::__anon6632c27d3502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 140 · function

```
TEST_METHOD::__anon6632c27d3502()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264030"></a>

## TEST_METHOD::__anon6632c27d3602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 144 · function

```
TEST_METHOD::__anon6632c27d3602()
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [this]
145 Объявляет — const FVector NewActorLocation = { 40., 0., 0. };
146 Вызывает RemeshModifierActor->SetActorLocation(NewActorLocation)
147 Вызывает RemeshModifier->OnChanged(RemeshModifier->ComputeBounds(), EChangeType::StateChange)
```

<a id="sym-264031"></a>

## TEST_METHOD::__anon6632c27d3702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 150 · function

```
TEST_METHOD::__anon6632c27d3702()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this]
151 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264032"></a>

## TEST_METHOD::__anon6632c27d3802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 154 · function

```
TEST_METHOD::__anon6632c27d3802()
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [this]
155 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Translation_Functions_Correctly_GroundTruth");
156 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264033"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 160 · function

```
TEST_METHOD(Verify_RemeshModifier_Rotation_Functions_Correctly)
```

AST · строки 160–186

```
162 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Apply rotation to the actor"), [this]() { const FRotator NewActorRotation = { 20., 0., 0. }; RemeshModifierActor->SetActorRotation(NewActorRotation); RemeshModifier->OnChanged(RemeshModifier->ComputeBounds(), EChangeType::StateChange); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Rotation_Functions_Correctly_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264034"></a>

## TEST_METHOD::__anon6632c27d3902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 164 · function

```
TEST_METHOD::__anon6632c27d3902()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [this]
165 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264035"></a>

## TEST_METHOD::__anon6632c27d3a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 168 · function

```
TEST_METHOD::__anon6632c27d3a02()
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [this]
169 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264036"></a>

## TEST_METHOD::__anon6632c27d3b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 172 · function

```
TEST_METHOD::__anon6632c27d3b02()
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — [this]
173 Объявляет — const FRotator NewActorRotation = { 20., 0., 0. };
174 Вызывает RemeshModifierActor->SetActorRotation(NewActorRotation)
175 Вызывает RemeshModifier->OnChanged(RemeshModifier->ComputeBounds(), EChangeType::StateChange)
```

<a id="sym-264037"></a>

## TEST_METHOD::__anon6632c27d3c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 178 · function

```
TEST_METHOD::__anon6632c27d3c02()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this]
179 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264038"></a>

## TEST_METHOD::__anon6632c27d3d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 182 · function

```
TEST_METHOD::__anon6632c27d3d02()
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [this]
183 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Rotation_Functions_Correctly_GroundTruth");
184 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264039"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 188 · function

```
TEST_METHOD(Verify_RemeshModifier_Scaling_Functions_Correctly)
```

AST · строки 188–214

```
190 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Apply scaling to the actor"), [this]() { const FVector NewActorScale = { 0.75, 0.75, 0.75 }; RemeshModifierActor->SetActorScale3D(NewActorScale); RemeshModifier->OnChanged(RemeshModifier->ComputeBounds(), EChangeType::StateChange); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Scaling_Functions_Correctly_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264040"></a>

## TEST_METHOD::__anon6632c27d3e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 192 · function

```
TEST_METHOD::__anon6632c27d3e02()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264041"></a>

## TEST_METHOD::__anon6632c27d3f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 196 · function

```
TEST_METHOD::__anon6632c27d3f02()
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [this]
197 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264042"></a>

## TEST_METHOD::__anon6632c27d4002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 200 · function

```
TEST_METHOD::__anon6632c27d4002()
```

Лямбда AST · строки 200–204

```
199 Захват лямбды — [this]
201 Объявляет — const FVector NewActorScale = { 0.75, 0.75, 0.75 };
202 Вызывает RemeshModifierActor->SetActorScale3D(NewActorScale)
203 Вызывает RemeshModifier->OnChanged(RemeshModifier->ComputeBounds(), EChangeType::StateChange)
```

<a id="sym-264043"></a>

## TEST_METHOD::__anon6632c27d4102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 206 · function

```
TEST_METHOD::__anon6632c27d4102()
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [this]
207 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264044"></a>

## TEST_METHOD::__anon6632c27d4202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 210 · function

```
TEST_METHOD::__anon6632c27d4202()
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [this]
211 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Scaling_Functions_Correctly_GroundTruth");
212 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264045"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 216 · function

```
TEST_METHOD(Verify_RemeshModifier_EdgeLength_Affects_Triangulation)
```

AST · строки 216–241

```
218 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Apply new target edge length to the actor"), [this]() { constexpr float NewTargetEdgeLength = 50.0; RemeshModifier->SetTargetEdgeLength(NewTargetEdgeLength); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_EdgeLength_Affects_Triangulation_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264046"></a>

## TEST_METHOD::__anon6632c27d4302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 220 · function

```
TEST_METHOD::__anon6632c27d4302()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264047"></a>

## TEST_METHOD::__anon6632c27d4402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 224 · function

```
TEST_METHOD::__anon6632c27d4402()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264048"></a>

## TEST_METHOD::__anon6632c27d4502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 228 · function

```
TEST_METHOD::__anon6632c27d4502()
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [this]
229 Объявляет — constexpr float NewTargetEdgeLength = 50.0;
230 Вызывает RemeshModifier->SetTargetEdgeLength(NewTargetEdgeLength)
```

<a id="sym-264049"></a>

## TEST_METHOD::__anon6632c27d4602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 233 · function

```
TEST_METHOD::__anon6632c27d4602()
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264050"></a>

## TEST_METHOD::__anon6632c27d4702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 237 · function

```
TEST_METHOD::__anon6632c27d4702()
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — [this]
238 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_EdgeLength_Affects_Triangulation_GroundTruth");
239 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264051"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 243 · function

```
TEST_METHOD(Verify_RemeshModifier_Iterations_Are_Adjustable)
```

AST · строки 243–268

```
245 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Apply new iteration count to the actor"), [this]() { constexpr int32 NewIterationsCount = 1; RemeshModifier->SetRemeshIterations(NewIterationsCount); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Iterations_Are_Adjustable_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264052"></a>

## TEST_METHOD::__anon6632c27d4802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 247 · function

```
TEST_METHOD::__anon6632c27d4802()
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [this]
248 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264053"></a>

## TEST_METHOD::__anon6632c27d4902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 251 · function

```
TEST_METHOD::__anon6632c27d4902()
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [this]
252 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264054"></a>

## TEST_METHOD::__anon6632c27d4a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 255 · function

```
TEST_METHOD::__anon6632c27d4a02()
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [this]
256 Объявляет — constexpr int32 NewIterationsCount = 1;
257 Вызывает RemeshModifier->SetRemeshIterations(NewIterationsCount)
```

<a id="sym-264055"></a>

## TEST_METHOD::__anon6632c27d4b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 260 · function

```
TEST_METHOD::__anon6632c27d4b02()
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [this]
261 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264056"></a>

## TEST_METHOD::__anon6632c27d4c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 264 · function

```
TEST_METHOD::__anon6632c27d4c02()
```

Лямбда AST · строки 264–267

```
263 Захват лямбды — [this]
265 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Iterations_Are_Adjustable_GroundTruth");
266 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264057"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 270 · function

```
TEST_METHOD(Verify_RemeshModifier_Smoothing_Is_Adjustable)
```

AST · строки 270–295

```
272 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Apply new smoothing strength to the modifier"), [this]() { constexpr float NewSmoothingStrength = 1.0; RemeshModifier->SetSmoothingStrength(NewSmoothingStrength); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Smoothing_Is_Adjustable_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264058"></a>

## TEST_METHOD::__anon6632c27d4d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 274 · function

```
TEST_METHOD::__anon6632c27d4d02()
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [this]
275 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264059"></a>

## TEST_METHOD::__anon6632c27d4e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 278 · function

```
TEST_METHOD::__anon6632c27d4e02()
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [this]
279 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264060"></a>

## TEST_METHOD::__anon6632c27d4f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 282 · function

```
TEST_METHOD::__anon6632c27d4f02()
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [this]
283 Объявляет — constexpr float NewSmoothingStrength = 1.0;
284 Вызывает RemeshModifier->SetSmoothingStrength(NewSmoothingStrength)
```

<a id="sym-264061"></a>

## TEST_METHOD::__anon6632c27d5002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 287 · function

```
TEST_METHOD::__anon6632c27d5002()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264062"></a>

## TEST_METHOD::__anon6632c27d5102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 291 · function

```
TEST_METHOD::__anon6632c27d5102()
```

Лямбда AST · строки 291–294

```
290 Захват лямбды — [this]
292 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Smoothing_Is_Adjustable_GroundTruth");
293 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264063"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 297 · function

```
TEST_METHOD(Verify_RemeshModifier_Supports_Component_Tags)
```

AST · строки 297–320

```
299 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Add component tag to the modifier"), [this]() { TArray<FName>& ComponentTags = RemeshModifier->ComponentTags; ComponentTags.Add(ComponentTagName); }) .Then(TEXT("Verify that we can use ComponentTag to lookup component"), [this]() { const UActorComponent* FoundComponent = RemeshModifierActor->FindComponentByTag(URemeshModifier::StaticClass(), ComponentTagName); ASSERT_THAT(IsTrue(RemeshModifier->ComponentHasTag(ComponentTagName), *FString::Printf(TEXT("Failed to find component with tag %s"), *ComponentTagName.ToString()))); })
```

<a id="sym-264064"></a>

## TEST_METHOD::__anon6632c27d5202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 301 · function

```
TEST_METHOD::__anon6632c27d5202()
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [this]
302 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264065"></a>

## TEST_METHOD::__anon6632c27d5302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 305 · function

```
TEST_METHOD::__anon6632c27d5302()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this]
306 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264066"></a>

## TEST_METHOD::__anon6632c27d5402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 309 · function

```
TEST_METHOD::__anon6632c27d5402()
```

Лямбда AST · строки 309–312

```
308 Захват лямбды — [this]
310 Объявляет — TArray<FName>& ComponentTags = RemeshModifier->ComponentTags;
311 Вызывает ComponentTags.Add(ComponentTagName)
```

<a id="sym-264067"></a>

## TEST_METHOD::__anon6632c27d5502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 314 · function

```
TEST_METHOD::__anon6632c27d5502()
```

Лямбда AST · строки 314–319

```
313 Захват лямбды — [this]
315 Объявляет — const UActorComponent* FoundComponent = RemeshModifierActor->FindComponentByTag(URemeshModifier::StaticClass(), ComponentTagName);
317 Вызывает ASSERT_THAT(IsTrue(RemeshModifier->ComponentHasTag(ComponentTagName), *FString::Printf(TEXT("Failed to find component with tag %s"), *ComponentTagName.ToString())))
```

<a id="sym-264068"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 322 · function

```
TEST_METHOD(Verify_RemeshModifier_Can_Be_Disabled_And_Enabled)
```

AST · строки 322–372

```
324 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier); }) .Then(TEXT("Set disabled flag to true for the modifier"), [this]() { RemeshModifier->SetIsDisabledFlag(true); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Disabled_GroundTruth"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Set disabled flag to false for the modifier"), [this]() { RemeshModifier->SetIsDisabledFlag(false); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Added_GroundTruth"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Set disabled flag to true for the modifier"), [this]() { RemeshModifier->SetIsDisabledFlag(true); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Disabled_GroundTruth"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264069"></a>

## TEST_METHOD::__anon6632c27d5602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 326 · function

```
TEST_METHOD::__anon6632c27d5602()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this]
327 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264070"></a>

## TEST_METHOD::__anon6632c27d5702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 330 · function

```
TEST_METHOD::__anon6632c27d5702()
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [this]
331 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(RemeshModifier)
```

<a id="sym-264071"></a>

## TEST_METHOD::__anon6632c27d5802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 334 · function

```
TEST_METHOD::__anon6632c27d5802()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this]
335 Вызывает RemeshModifier->SetIsDisabledFlag(true)
```

<a id="sym-264072"></a>

## TEST_METHOD::__anon6632c27d5902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 338 · function

```
TEST_METHOD::__anon6632c27d5902()
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [this]
339 Возвращает !MeshPartitionComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264073"></a>

## TEST_METHOD::__anon6632c27d5a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 342 · function

```
TEST_METHOD::__anon6632c27d5a02()
```

Лямбда AST · строки 342–345

```
341 Захват лямбды — [this]
343 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Disabled_GroundTruth");
344 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264074"></a>

## TEST_METHOD::__anon6632c27d5b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 347 · function

```
TEST_METHOD::__anon6632c27d5b02()
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Вызывает RemeshModifier->SetIsDisabledFlag(false)
```

<a id="sym-264075"></a>

## TEST_METHOD::__anon6632c27d5c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 351 · function

```
TEST_METHOD::__anon6632c27d5c02()
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [this]
352 Возвращает !MeshPartitionComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264076"></a>

## TEST_METHOD::__anon6632c27d5d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 355 · function

```
TEST_METHOD::__anon6632c27d5d02()
```

Лямбда AST · строки 355–358

```
354 Захват лямбды — [this]
356 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Added_GroundTruth");
357 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264077"></a>

## TEST_METHOD::__anon6632c27d5e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 360 · function

```
TEST_METHOD::__anon6632c27d5e02()
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [this]
361 Вызывает RemeshModifier->SetIsDisabledFlag(true)
```

<a id="sym-264078"></a>

## TEST_METHOD::__anon6632c27d5f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 364 · function

```
TEST_METHOD::__anon6632c27d5f02()
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [this]
365 Возвращает !MeshPartitionComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264079"></a>

## TEST_METHOD::__anon6632c27d6002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 368 · function

```
TEST_METHOD::__anon6632c27d6002()
```

Лямбда AST · строки 368–371

```
367 Захват лямбды — [this]
369 Объявляет — const FString TestName = TEXT("Verify_RemeshModifier_Can_Be_Disabled_GroundTruth");
370 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264080"></a>

## AFTER_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionRemeshModifierTests.cpp, строка 374 · function

```
AFTER_EACH()
```

AST · строки 374–380

```
376 Вызывает MeshPartitionComponent->SetPauseTransformerPipeline(false)
378 Вызывает ScopedEditorWorld.Reset()
379 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-264081"></a>

## BEFORE_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 80 · function

```
BEFORE_EACH()
```

AST · строки 80–156

```
83 Объявляет — FWorldInitializationValues InitializationValues;
84 Вызывает InitializationValues.RequiresHitProxies(false)
85 Вызывает InitializationValues.ShouldSimulatePhysics(false)
86 Вызывает InitializationValues.EnableTraceCollision(false)
87 Вызывает InitializationValues.CreateNavigation(false)
88 Вызывает InitializationValues.CreateAISystem(false)
89 Вызывает InitializationValues.AllowAudioPlayback(false)
90 Вызывает InitializationValues.CreatePhysicsScene(true)
91 Вызывает InitializationValues.CreateWorldPartition(true)
93 Ветка препроцессора — #if AUTOMATED_TESTING_EXECUTE_IN_EDITOR_WORLD
94   Записывает в World значение GEditor->GetEditorWorldContext().World()
95   Ветка препроцессора — #else
97     Записывает в ScopedEditorWorld значение FAutomationEditorCommonUtils::CreateScopedEditorWorld(LevelPath, InitializationValues)
98     Вызывает ASSERT_THAT(IsNotNull(ScopedEditorWorld.Get(), TEXT("Failed to create scoped editor world")))
100     Записывает в World значение ScopedEditorWorld->GetWorld()
102 Вызывает ASSERT_THAT(IsNotNull(World, TEXT("Failed to create valid test world")))
105 Вызывает DisableDDCWrite.Emplace(TEXT("MegaMesh.Preview.EnableDDCWrite"), TEXT("0"))
106 Вызывает DisableDDCRead.Emplace(TEXT("MegaMesh.Preview.EnableDDCRead"), TEXT("0"))
109 Записывает в MeshPartition значение TestUtils::CreateTestMesh(World, MeshWidth, MeshHeight, MeshWidthVertexCount, MeshHeightVertexCount)
110 Вызывает ASSERT_THAT(IsNotNull(MeshPartition, TEXT("Failed to create MeshPartition")))
112 Записывает в MeshPartitionEditorComponent значение Cast<UMeshPartitionEditorComponent>(MeshPartition->GetMeshPartitionComponent())
113 Вызывает ASSERT_THAT(IsNotNull(MeshPartitionEditorComponent, TEXT("Failed to get MeshPartitionEditorComponent")))
116 Вызывает MeshPartitionEditorComponent->SetPauseTransformerPipeline(true)
119 Объявляет — const bool bSuccessfullyLoadedWorldPartition = TestUtils::LoadWorldPartitionRegion(World);
120 Вызывает ASSERT_THAT(IsTrue(bSuccessfullyLoadedWorldPartition, TEXT("Failed to load WorldPartition region")))
123 Записывает в SplineActor значение World->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity)
124 Вызывает ASSERT_THAT(IsNotNull(SplineActor, TEXT("Failed to create a spline actor")))
126 Записывает в SplineComponent значение NewObject<USplineComponent>(SplineActor, USplineComponent::StaticClass())
127 Вызывает ASSERT_THAT(IsNotNull(SplineComponent, TEXT("Failed to create spline component")))
130 Вызывает SplineActor->AddInstanceComponent(SplineComponent)
131 Вызывает SplineActor->SetRootComponent(SplineComponent)
132 Вызывает SplineComponent->RegisterComponent()
135 Вызывает SplineComponent->ClearSplinePoints()
136 Вызывает SplineComponent->AddSplinePoint(FVector(0.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World)
137 Вызывает SplineComponent->AddSplinePoint(FVector(100.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World)
138 Вызывает SplineComponent->AddSplinePoint(FVector(200.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World)
139 Вызывает SplineComponent->UpdateSpline()
142 Записывает в SplineModifier значение NewObject<USplineModifier>(SplineActor, USplineModifier::StaticClass(), NAME_None, RF_Transactional)
143 Вызывает ASSERT_THAT(IsNotNull(SplineModifier, TEXT("Failed to create spline modifier")))
145 Вызывает SplineModifier->SetWorldLocation(FVector::ZeroVector)
146 Вызывает SplineModifier->SetPriority(1.0)
147 Вызывает SplineModifier->SetAffectedMeshPartition(MeshPartition)
148 Вызывает SplineActor->AddInstanceComponent(SplineModifier)
150 Вызывает SplineModifier->AttachToComponent(SplineComponent, FAttachmentTransformRules::KeepWorldTransform)
151 Вызывает SplineModifier->SetSplineComponent(SplineComponent, true)
152 Вызывает SplineModifier->RegisterComponent()
155 Вызывает MeshPartitionEditorComponent->OnModifierAssigned()
```

<a id="sym-264082"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 159 · function

```
TEST_METHOD(Verify_Adding_A_Spline_Modifier_To_The_Existing_Mesh_Terrain)
```

AST · строки 159–166

```
161 Вызывает TestCommandBuilder .Then(TEXT("Verify that spline modifier has been attached to the existing mesh partition"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->GetAffectedMeshPartition() == MeshPartition, TEXT("Mesh partition does not contain specified modifier"))); })
```

<a id="sym-264083"></a>

## TEST_METHOD::__anonbcd8ef844902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 163 · function

```
TEST_METHOD::__anonbcd8ef844902()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this]
164 Вызывает ASSERT_THAT(IsTrue(SplineModifier->GetAffectedMeshPartition() == MeshPartition, TEXT("Mesh partition does not contain specified modifier")))
```

<a id="sym-264084"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 169 · function

```
TEST_METHOD(Verify_Manually_Updating_Spline_Data_Translation_GroundTruth)
```

Передаёт управление ManualUpdateSplineDataTest с аргументами SplineTransformTestType::Translation. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает ManualUpdateSplineDataTest(SplineTransformTestType::Translation)
```

<a id="sym-264085"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 175 · function

```
TEST_METHOD(Verify_Manually_Updating_Spline_Data_Rotation_GroundTruth)
```

Передаёт управление ManualUpdateSplineDataTest с аргументами SplineTransformTestType::Rotation. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает ManualUpdateSplineDataTest(SplineTransformTestType::Rotation)
```

<a id="sym-264086"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 181 · function

```
TEST_METHOD(Verify_Manually_Updating_Spline_Data_Scale_GroundTruth)
```

Передаёт управление ManualUpdateSplineDataTest с аргументами SplineTransformTestType::Scale. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает ManualUpdateSplineDataTest(SplineTransformTestType::Scale)
```

<a id="sym-264087"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 187 · function

```
TEST_METHOD(Verify_Specifying_A_Priority_Layer_For_Spline_Modifier)
```

Передаёт управление SpecifyPriorityLayerTest с аргументами PriorityLayer. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает SpecifyPriorityLayerTest(PriorityLayer)
```

<a id="sym-264088"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 193 · function

```
TEST_METHOD(Verify_Specifying_Sub_Priority_For_The_Spline_Modifier)
```

Передаёт управление SpecifySubPriorityTest с аргументами SubPriority. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает SpecifySubPriorityTest(SubPriority)
```

<a id="sym-264089"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 199 · function

```
TEST_METHOD(Verify_Extending_Spline_Falloff_Bounds)
```

Передаёт управление ExtendSplineFalloffBoundsTest с аргументами FalloffBounds. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает ExtendSplineFalloffBoundsTest(FalloffBounds)
```

<a id="sym-264090"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 205 · function

```
TEST_METHOD(Verify_Adjusting_Spline_Modifier_Projection_Bounds_By_Z_Axis)
```

Передаёт управление AdjustProjectionBoundsByZAxisTest с аргументами ZAxisBoundsValue. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает AdjustProjectionBoundsByZAxisTest(ZAxisBoundsValue)
```

<a id="sym-264091"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 211 · function

```
TEST_METHOD(Verify_Extending_Spline_Modifier_Projection_Bounds_In_All_Directions)
```

Передаёт управление ExtendProjectionBoundsTest с аргументами ZAxisBoundsValue, MaxProjectionHeightExtent. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает ExtendProjectionBoundsTest(ZAxisBoundsValue, MaxProjectionHeightExtent)
```

<a id="sym-264092"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 217 · function

```
TEST_METHOD(Verify_Using_Relative_Projection_Direction_For_Mesh_Projection_Translation_GroundTruth)
```

Передаёт управление RelativeProjectionDirectionTest с аргументами SplineTransformTestType::Translation. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает RelativeProjectionDirectionTest(SplineTransformTestType::Translation)
```

<a id="sym-264093"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 223 · function

```
TEST_METHOD(Verify_Using_Relative_Projection_Direction_For_Mesh_Projection_Rotation_GroundTruth)
```

Передаёт управление RelativeProjectionDirectionTest с аргументами SplineTransformTestType::Rotation. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает RelativeProjectionDirectionTest(SplineTransformTestType::Rotation)
```

<a id="sym-264094"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 229 · function

```
TEST_METHOD(Verify_Using_Relative_Projection_Direction_For_Mesh_Projection_Scale_GroundTruth)
```

Передаёт управление RelativeProjectionDirectionTest с аргументами SplineTransformTestType::Scale. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает RelativeProjectionDirectionTest(SplineTransformTestType::Scale)
```

<a id="sym-264095"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 235 · function

```
TEST_METHOD(Verify_Using_Nearest_Spline_Frame_For_Displacement)
```

AST · строки 235–316

```
237 Вызывает TestCommandBuilder .Until(TEXT("Wait for initial modifier processing to complete"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Enable Displace Nearest Frame and modify spline rotations"), [this]() { // Pre-Setup: Set rotations at spline points for validation SplineComponent->Modify(); SplineComponent->SetRotationAtSplinePoint(0, FRotator(0.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World); SplineComponent->SetRotationAtSplinePoint(1, FRotator(45.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World); SplineComponent->SetRotationAtSplinePoint(2, FRotator(90.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World); SplineComponent->UpdateSpline(); }) .Until(TEXT("Wait for modifier to finish processing rebuild"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Enable Displace Nearest Frame and modify spline rotations"), [this]() { //Enable Displace Nearest Frame const FScopedTransaction Transaction(FText::FromString(TEXT("Set Displace Nearest Frame to true"))); SplineModifier->Modify(); SplineModifier->SetUseNearestSplineFrameForDisplacement(true); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier to finish processing rebuild"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate generated mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_Using_Nearest_Spline_Frame_For_Displacement_Updated"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Undo function on the feature"), [this]() { GEditor->UndoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Undo function: Displace Nearest Frame should be set to false"), [this]() { const FString TestName = TEXT("Verify_Using_Nearest_Spline_Frame_For_Displacement_Initial"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Redo function on the feature"), [this]() { GEditor->RedoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Redo function: Displace Nearest Frame should be set to true"), [this]() { const FString TestName = TEXT("Verify_Using_Nearest_Spline_Frame_For_Displacement_Updated"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Set spline Closed Loop value to true"), [this]() { const FScopedTransaction Transaction(FText::FromString(TEXT("Set spline Closed Loop value to true"))); SplineComponent->Modify(); SplineComponent->SetClosedLoop(true); SplineComponent->UpdateSpline(); }) .Until(TEXT("Wait for modifier to finish processing rebuild"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate Displace Nearest Frame is ignored when spline is closed loop"), [this]() { const FString TestName = TEXT("Verify_Display_Nearest_Frame_Ignored_When_Closed_Loop"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264096"></a>

## TEST_METHOD::__anonbcd8ef844a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 239 · function

```
TEST_METHOD::__anonbcd8ef844a02()
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [this]
240 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264097"></a>

## TEST_METHOD::__anonbcd8ef844b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 243 · function

```
TEST_METHOD::__anonbcd8ef844b02()
```

Лямбда AST · строки 243–250

```
242 Захват лямбды — [this]
245 Вызывает SplineComponent->Modify()
246 Вызывает SplineComponent->SetRotationAtSplinePoint(0, FRotator(0.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World)
247 Вызывает SplineComponent->SetRotationAtSplinePoint(1, FRotator(45.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World)
248 Вызывает SplineComponent->SetRotationAtSplinePoint(2, FRotator(90.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World)
249 Вызывает SplineComponent->UpdateSpline()
```

<a id="sym-264098"></a>

## TEST_METHOD::__anonbcd8ef844c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 252 · function

```
TEST_METHOD::__anonbcd8ef844c02()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this]
253 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264099"></a>

## TEST_METHOD::__anonbcd8ef844d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 256 · function

```
TEST_METHOD::__anonbcd8ef844d02()
```

Лямбда AST · строки 256–263

```
255 Захват лямбды — [this]
258 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Set Displace Nearest Frame to true")));
259 Вызывает SplineModifier->Modify()
261 Вызывает SplineModifier->SetUseNearestSplineFrameForDisplacement(true)
262 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264100"></a>

## TEST_METHOD::__anonbcd8ef844e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 265 · function

```
TEST_METHOD::__anonbcd8ef844e02()
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [this]
266 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264101"></a>

## TEST_METHOD::__anonbcd8ef844f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 269 · function

```
TEST_METHOD::__anonbcd8ef844f02()
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — [this]
270 Объявляет — const FString TestName = TEXT("Verify_Using_Nearest_Spline_Frame_For_Displacement_Updated");
271 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264102"></a>

## TEST_METHOD::__anonbcd8ef845002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 274 · function

```
TEST_METHOD::__anonbcd8ef845002()
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [this]
275 Вызывает GEditor->UndoTransaction()
```

<a id="sym-264103"></a>

## TEST_METHOD::__anonbcd8ef845102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 278 · function

```
TEST_METHOD::__anonbcd8ef845102()
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [this]
279 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264104"></a>

## TEST_METHOD::__anonbcd8ef845202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 282 · function

```
TEST_METHOD::__anonbcd8ef845202()
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [this]
283 Объявляет — const FString TestName = TEXT("Verify_Using_Nearest_Spline_Frame_For_Displacement_Initial");
284 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264105"></a>

## TEST_METHOD::__anonbcd8ef845302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 287 · function

```
TEST_METHOD::__anonbcd8ef845302()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает GEditor->RedoTransaction()
```

<a id="sym-264106"></a>

## TEST_METHOD::__anonbcd8ef845402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 291 · function

```
TEST_METHOD::__anonbcd8ef845402()
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this]
292 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264107"></a>

## TEST_METHOD::__anonbcd8ef845502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 295 · function

```
TEST_METHOD::__anonbcd8ef845502()
```

Лямбда AST · строки 295–298

```
294 Захват лямбды — [this]
296 Объявляет — const FString TestName = TEXT("Verify_Using_Nearest_Spline_Frame_For_Displacement_Updated");
297 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264108"></a>

## TEST_METHOD::__anonbcd8ef845602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 300 · function

```
TEST_METHOD::__anonbcd8ef845602()
```

Лямбда AST · строки 300–306

```
299 Захват лямбды — [this]
301 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Set spline Closed Loop value to true")));
302 Вызывает SplineComponent->Modify()
304 Вызывает SplineComponent->SetClosedLoop(true)
305 Вызывает SplineComponent->UpdateSpline()
```

<a id="sym-264109"></a>

## TEST_METHOD::__anonbcd8ef845702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 308 · function

```
TEST_METHOD::__anonbcd8ef845702()
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [this]
309 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264110"></a>

## TEST_METHOD::__anonbcd8ef845802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 312 · function

```
TEST_METHOD::__anonbcd8ef845802()
```

Лямбда AST · строки 312–315

```
311 Захват лямбды — [this]
313 Объявляет — const FString TestName = TEXT("Verify_Display_Nearest_Frame_Ignored_When_Closed_Loop");
314 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264111"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 319 · function

```
TEST_METHOD(Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier)
```

AST · строки 319–383

```
321 Вызывает TestCommandBuilder .Until(TEXT("Wait for initial modifier processing to complete"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Increase Falloff Distance value"), [this]() { const FScopedTransaction Transaction(FText::FromString(TEXT("Modify Falloff Distance"))); SplineModifier->Modify(); SplineModifier->SetFalloffDistance(SplineModifier->GetFalloffDistance() + 100.0f); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate generated mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Updated"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Undo function on the feature"), [this]() { GEditor->UndoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Undo function: Falloff Distance should be set to initial value of 500.0f"), [this]() { const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Initial"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Redo function on the feature"), [this]() { GEditor->RedoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Redo function: Falloff Distance should be set to updated value of 600.0f"), [this]() { const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Updated"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Decrease Falloff Distance value to initial value"), [this]() { SplineModifier->SetFalloffDistance(SplineModifier->GetFalloffDistance() - 100.0f); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate generated mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Initial"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264112"></a>

## TEST_METHOD::__anonbcd8ef845902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 323 · function

```
TEST_METHOD::__anonbcd8ef845902()
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [this]
324 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264113"></a>

## TEST_METHOD::__anonbcd8ef845a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 327 · function

```
TEST_METHOD::__anonbcd8ef845a02()
```

Лямбда AST · строки 327–333

```
326 Захват лямбды — [this]
328 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Modify Falloff Distance")));
329 Вызывает SplineModifier->Modify()
331 Вызывает SplineModifier->SetFalloffDistance(SplineModifier->GetFalloffDistance() + 100.0f)
332 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264114"></a>

## TEST_METHOD::__anonbcd8ef845b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 335 · function

```
TEST_METHOD::__anonbcd8ef845b02()
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [this]
336 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264115"></a>

## TEST_METHOD::__anonbcd8ef845c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 339 · function

```
TEST_METHOD::__anonbcd8ef845c02()
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [this]
340 Объявляет — const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Updated");
341 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264116"></a>

## TEST_METHOD::__anonbcd8ef845d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 344 · function

```
TEST_METHOD::__anonbcd8ef845d02()
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — [this]
345 Вызывает GEditor->UndoTransaction()
```

<a id="sym-264117"></a>

## TEST_METHOD::__anonbcd8ef845e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 348 · function

```
TEST_METHOD::__anonbcd8ef845e02()
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [this]
349 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264118"></a>

## TEST_METHOD::__anonbcd8ef845f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 352 · function

```
TEST_METHOD::__anonbcd8ef845f02()
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [this]
353 Объявляет — const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Initial");
354 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264119"></a>

## TEST_METHOD::__anonbcd8ef846002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 357 · function

```
TEST_METHOD::__anonbcd8ef846002()
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [this]
358 Вызывает GEditor->RedoTransaction()
```

<a id="sym-264120"></a>

## TEST_METHOD::__anonbcd8ef846102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 361 · function

```
TEST_METHOD::__anonbcd8ef846102()
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264121"></a>

## TEST_METHOD::__anonbcd8ef846202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 365 · function

```
TEST_METHOD::__anonbcd8ef846202()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [this]
366 Объявляет — const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Updated");
367 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264122"></a>

## TEST_METHOD::__anonbcd8ef846302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 370 · function

```
TEST_METHOD::__anonbcd8ef846302()
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [this]
371 Вызывает SplineModifier->SetFalloffDistance(SplineModifier->GetFalloffDistance() - 100.0f)
372 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264123"></a>

## TEST_METHOD::__anonbcd8ef846402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 375 · function

```
TEST_METHOD::__anonbcd8ef846402()
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [this]
376 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264124"></a>

## TEST_METHOD::__anonbcd8ef846502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 379 · function

```
TEST_METHOD::__anonbcd8ef846502()
```

Лямбда AST · строки 379–382

```
378 Захват лямбды — [this]
380 Объявляет — const FString TestName = TEXT("Verify_Specifying_A_Falloff_Distance_For_The_Spline_Modifier_Initial");
381 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264125"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 386 · function

```
TEST_METHOD(Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior)
```

AST · строки 386–436

```
388 Вызывает TestCommandBuilder .Until(TEXT("Wait for initial modifier processing to complete"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Increase Spline Polygon Error Tolerance value to 100.0f"), [this]() { const FScopedTransaction Transaction(FText::FromString(TEXT("Increase Spline Polygon Error Tolerance value"))); SplineModifier->Modify(); SplineModifier->SetSplinePolygonErrorTolerance(100.0f); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the increased Spline Polygon Error Tolerance value on the spline modifier"), [this]() { const FString TestName = TEXT("Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior_Updated"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Undo function on the feature"), [this]() { GEditor->UndoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Undo function: Spline Polygon Error Tolerance value should be reverted back to the initial value"), [this]() { const FString TestName = TEXT("Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior_Initial"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Redo function on the feature"), [this]() { GEditor->RedoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Redo function: Spline Polygon Error Tolerance value should be updated to the increased value"), [this]() { const FString TestName = TEXT("Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior_Updated"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264126"></a>

## TEST_METHOD::__anonbcd8ef846602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 390 · function

```
TEST_METHOD::__anonbcd8ef846602()
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this]
391 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264127"></a>

## TEST_METHOD::__anonbcd8ef846702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 394 · function

```
TEST_METHOD::__anonbcd8ef846702()
```

Лямбда AST · строки 394–400

```
393 Захват лямбды — [this]
395 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Increase Spline Polygon Error Tolerance value")));
396 Вызывает SplineModifier->Modify()
398 Вызывает SplineModifier->SetSplinePolygonErrorTolerance(100.0f)
399 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264128"></a>

## TEST_METHOD::__anonbcd8ef846802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 402 · function

```
TEST_METHOD::__anonbcd8ef846802()
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this]
403 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264129"></a>

## TEST_METHOD::__anonbcd8ef846902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 406 · function

```
TEST_METHOD::__anonbcd8ef846902()
```

Лямбда AST · строки 406–409

```
405 Захват лямбды — [this]
407 Объявляет — const FString TestName = TEXT("Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior_Updated");
408 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264130"></a>

## TEST_METHOD::__anonbcd8ef846a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 411 · function

```
TEST_METHOD::__anonbcd8ef846a02()
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this]
412 Вызывает GEditor->UndoTransaction()
```

<a id="sym-264131"></a>

## TEST_METHOD::__anonbcd8ef846b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 415 · function

```
TEST_METHOD::__anonbcd8ef846b02()
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [this]
416 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264132"></a>

## TEST_METHOD::__anonbcd8ef846c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 419 · function

```
TEST_METHOD::__anonbcd8ef846c02()
```

Лямбда AST · строки 419–422

```
418 Захват лямбды — [this]
420 Объявляет — const FString TestName = TEXT("Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior_Initial");
421 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264133"></a>

## TEST_METHOD::__anonbcd8ef846d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 424 · function

```
TEST_METHOD::__anonbcd8ef846d02()
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this]
425 Вызывает GEditor->RedoTransaction()
```

<a id="sym-264134"></a>

## TEST_METHOD::__anonbcd8ef846e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 428 · function

```
TEST_METHOD::__anonbcd8ef846e02()
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [this]
429 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264135"></a>

## TEST_METHOD::__anonbcd8ef846f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 432 · function

```
TEST_METHOD::__anonbcd8ef846f02()
```

Лямбда AST · строки 432–435

```
431 Захват лямбды — [this]
433 Объявляет — const FString TestName = TEXT("Verify_Adjusting_Error_Tolerance_For_The_Spline_Modifier_Interior_Updated");
434 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264136"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 439 · function

```
TEST_METHOD(Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior)
```

AST · строки 439–495

```
441 Объявляет — const double SharedOriginalNumTriTarget = SplineModifier->GetMeshedInteriorNumTriTarget();
442 Объявляет — const double SharedTargetNumTriTarget = SharedOriginalNumTriTarget + 500.0;
444 Вызывает TestCommandBuilder .Until(TEXT("Wait for initial modifier processing to complete"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Increase Num Tri Target value"), [this, SharedTargetNumTriTarget]() { const FScopedTransaction Transaction(FText::FromString(TEXT("Increase Num Tri Target value"))); SplineModifier->Modify(); SplineModifier->SetMeshedInteriorNumTriTarget(SharedTargetNumTriTarget); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Verify that the Num Tri Target value have been updated, and validate generated mesh against ground truth"), [this, SharedTargetNumTriTarget]() { ASSERT_THAT(IsTrue(FMath::IsNearlyEqual(SplineModifier->GetMeshedInteriorNumTriTarget(), SharedTargetNumTriTarget), TEXT("Updated Num Tri Target value does not match the target value"))); const FString TestName = TEXT("Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior_Updated"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Undo function on the feature"), [this]() { GEditor->UndoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Undo function: Num Tri Target value should be reverted back to the initial value, and the geometry should be reverted"), [this, SharedOriginalNumTriTarget]() { ASSERT_THAT(IsTrue(FMath::IsNearlyEqual(SplineModifier->GetMeshedInteriorNumTriTarget(), SharedOriginalNumTriTarget), TEXT("Undo did not revert the Num Tri Target value to the original value"))); const FString TestName = TEXT("Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior_Initial"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Redo function on the feature"), [this]() { GEditor->RedoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Redo function: Num Tri Target value should be updated to the increased value, and the geometry should be updated"), [this, SharedTargetNumTriTarget]() { ASSERT_THAT(IsTrue(FMath::IsNearlyEqual(SplineModifier->GetMeshedInteriorNumTriTarget(), SharedTargetNumTriTarget), TEXT("Redo did not update the Num Tri Target value to the updated value"))); const FString TestName = TEXT("Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior_Updated"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264137"></a>

## TEST_METHOD::__anonbcd8ef847002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 446 · function

```
TEST_METHOD::__anonbcd8ef847002()
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [this]
447 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264138"></a>

## TEST_METHOD::__anonbcd8ef847102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 450 · function

```
TEST_METHOD::__anonbcd8ef847102()
```

Лямбда AST · строки 450–456

```
449 Захват лямбды — [this, SharedTargetNumTriTarget]
451 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Increase Num Tri Target value")));
452 Вызывает SplineModifier->Modify()
454 Вызывает SplineModifier->SetMeshedInteriorNumTriTarget(SharedTargetNumTriTarget)
455 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264139"></a>

## TEST_METHOD::__anonbcd8ef847202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 458 · function

```
TEST_METHOD::__anonbcd8ef847202()
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [this]
459 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264140"></a>

## TEST_METHOD::__anonbcd8ef847302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 462 · function

```
TEST_METHOD::__anonbcd8ef847302()
```

Лямбда AST · строки 462–466

```
461 Захват лямбды — [this, SharedTargetNumTriTarget]
463 Вызывает ASSERT_THAT(IsTrue(FMath::IsNearlyEqual(SplineModifier->GetMeshedInteriorNumTriTarget(), SharedTargetNumTriTarget), TEXT("Updated Num Tri Target value does not match the target value")))
464 Объявляет — const FString TestName = TEXT("Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior_Updated");
465 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264141"></a>

## TEST_METHOD::__anonbcd8ef847402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 468 · function

```
TEST_METHOD::__anonbcd8ef847402()
```

Лямбда AST · строки 468–470

```
467 Захват лямбды — [this]
469 Вызывает GEditor->UndoTransaction()
```

<a id="sym-264142"></a>

## TEST_METHOD::__anonbcd8ef847502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 472 · function

```
TEST_METHOD::__anonbcd8ef847502()
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — [this]
473 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264143"></a>

## TEST_METHOD::__anonbcd8ef847602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 476 · function

```
TEST_METHOD::__anonbcd8ef847602()
```

Лямбда AST · строки 476–480

```
475 Захват лямбды — [this, SharedOriginalNumTriTarget]
477 Вызывает ASSERT_THAT(IsTrue(FMath::IsNearlyEqual(SplineModifier->GetMeshedInteriorNumTriTarget(), SharedOriginalNumTriTarget), TEXT("Undo did not revert the Num Tri Target value to the original value")))
478 Объявляет — const FString TestName = TEXT("Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior_Initial");
479 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264144"></a>

## TEST_METHOD::__anonbcd8ef847702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 482 · function

```
TEST_METHOD::__anonbcd8ef847702()
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [this]
483 Вызывает GEditor->RedoTransaction()
```

<a id="sym-264145"></a>

## TEST_METHOD::__anonbcd8ef847802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 486 · function

```
TEST_METHOD::__anonbcd8ef847802()
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [this]
487 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264146"></a>

## TEST_METHOD::__anonbcd8ef847902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 490 · function

```
TEST_METHOD::__anonbcd8ef847902()
```

Лямбда AST · строки 490–494

```
489 Захват лямбды — [this, SharedTargetNumTriTarget]
491 Вызывает ASSERT_THAT(IsTrue(FMath::IsNearlyEqual(SplineModifier->GetMeshedInteriorNumTriTarget(), SharedTargetNumTriTarget), TEXT("Redo did not update the Num Tri Target value to the updated value")))
492 Объявляет — const FString TestName = TEXT("Verify_Adjusting_Tri_Count_For_The_Spline_Modifier_Interior_Updated");
493 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264147"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 498 · function

```
TEST_METHOD(Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier)
```

AST · строки 498–554

```
500 Вызывает TestCommandBuilder .Until(TEXT("Wait for initial modifier processing to complete"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Set disabled flag to true for the modifier"), [this]() { const FScopedTransaction Transaction(FText::FromString(TEXT("Disable Spline Modifier"))); SplineModifier->Modify(); SplineModifier->SetIsDisabledFlag(true); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Verify that Spline modifier is disabled"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->IsDisabled(), TEXT("Spline modifier is not disabled"))); const FString TestName = TEXT("Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier_Disabled"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Undo function on the feature"), [this]() { GEditor->UndoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate the effects of the Undo function: Spline Modifier should be enabled"), [this]() { ASSERT_THAT(IsFalse(SplineModifier->IsDisabled(), TEXT("Undo did not enable the modifier"))); const FString TestName = TEXT("Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier_Enabled"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Redo function on the feature"), [this]() { GEditor->RedoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive(); }) .Then(TEXT("Validate the effects of the Redo function: Spline Modifier should be disabled"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->IsDisabled(), TEXT("Redo did not disable the modifier"))); const FString TestName = TEXT("Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier_Disabled"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264148"></a>

## TEST_METHOD::__anonbcd8ef847a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 502 · function

```
TEST_METHOD::__anonbcd8ef847a02()
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [this]
503 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264149"></a>

## TEST_METHOD::__anonbcd8ef847b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 506 · function

```
TEST_METHOD::__anonbcd8ef847b02()
```

Лямбда AST · строки 506–512

```
505 Захват лямбды — [this]
507 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Disable Spline Modifier")));
508 Вызывает SplineModifier->Modify()
510 Вызывает SplineModifier->SetIsDisabledFlag(true)
511 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264150"></a>

## TEST_METHOD::__anonbcd8ef847c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 514 · function

```
TEST_METHOD::__anonbcd8ef847c02()
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [this]
515 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264151"></a>

## TEST_METHOD::__anonbcd8ef847d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 518 · function

```
TEST_METHOD::__anonbcd8ef847d02()
```

Лямбда AST · строки 518–523

```
517 Захват лямбды — [this]
519 Вызывает ASSERT_THAT(IsTrue(SplineModifier->IsDisabled(), TEXT("Spline modifier is not disabled")))
521 Объявляет — const FString TestName = TEXT("Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier_Disabled");
522 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264152"></a>

## TEST_METHOD::__anonbcd8ef847e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 525 · function

```
TEST_METHOD::__anonbcd8ef847e02()
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — [this]
526 Вызывает GEditor->UndoTransaction()
```

<a id="sym-264153"></a>

## TEST_METHOD::__anonbcd8ef847f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 529 · function

```
TEST_METHOD::__anonbcd8ef847f02()
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — [this]
530 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264154"></a>

## TEST_METHOD::__anonbcd8ef848002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 533 · function

```
TEST_METHOD::__anonbcd8ef848002()
```

Лямбда AST · строки 533–538

```
532 Захват лямбды — [this]
534 Вызывает ASSERT_THAT(IsFalse(SplineModifier->IsDisabled(), TEXT("Undo did not enable the modifier")))
536 Объявляет — const FString TestName = TEXT("Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier_Enabled");
537 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264155"></a>

## TEST_METHOD::__anonbcd8ef848102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 540 · function

```
TEST_METHOD::__anonbcd8ef848102()
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [this]
541 Вызывает GEditor->RedoTransaction()
```

<a id="sym-264156"></a>

## TEST_METHOD::__anonbcd8ef848202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 544 · function

```
TEST_METHOD::__anonbcd8ef848202()
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [this]
545 Возвращает !MeshPartitionEditorComponent->IsAnyPreviewSectionBuildActive()
```

<a id="sym-264157"></a>

## TEST_METHOD::__anonbcd8ef848302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 548 · function

```
TEST_METHOD::__anonbcd8ef848302()
```

Лямбда AST · строки 548–553

```
547 Захват лямбды — [this]
549 Вызывает ASSERT_THAT(IsTrue(SplineModifier->IsDisabled(), TEXT("Redo did not disable the modifier")))
551 Объявляет — const FString TestName = TEXT("Verify_Completely_Disabling_Processing_Of_The_Spline_Modifier_Disabled");
552 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264158"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 557 · function

```
TEST_METHOD(Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior)
```

AST · строки 557–627

```
559 Вызывает TestCommandBuilder .Until(TEXT("Wait for initial modifier processing to complete"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Set Interior Smooth Mode to Smooth"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Simple, TEXT("Default Interior Smooth Mode is not set to Simple"))); const FScopedTransaction Transaction(FText::FromString(TEXT("Set Interior Smooth Mode to Smooth"))); SplineModifier->Modify(); SplineModifier->SetInteriorSmoothMode(ESplineModifierInteriorSmoothMode::Smooth); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate generated mesh against ground truth: Interior Smooth Mode should be set to Smooth"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Smooth, TEXT("Interior Smooth Mode is not set to Smooth"))); const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_Smooth"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Undo function on the feature"), [this]() { GEditor->UndoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Undo function: Interior Smooth Mode should be set to Simple"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Simple, TEXT("Interior Smooth Mode is not set to Simple"))); const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_Simple"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Test Redo function on the feature"), [this]() { GEditor->RedoTransaction(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate the effects of the Redo function: Interior Smooth Mode should be set to Smooth"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Smooth, TEXT("Interior Smooth Mode is not set to Smooth"))); const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_Smooth"); CompareToReferenceAsset(TestName); }) .Then(TEXT("Set Interior Smooth Mode to Detail Preserving"), [this]() { SplineModifier->SetInteriorSmoothMode(ESplineModifierInteriorSmoothMode::DetailPreserving); SplineModifier->UpdateSplineData(); }) .Until(TEXT("Wait for modifier update to process"), [this]() { return !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier); }) .Then(TEXT("Validate generated mesh against ground truth: Interior Smooth Mode should be set to Detail Preserving"), [this]() { ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::DetailPreserving, TEXT("Interior Smooth Mode is not set to Detail Preserving"))); const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_DetailPreserving"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264159"></a>

## TEST_METHOD::__anonbcd8ef848402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 561 · function

```
TEST_METHOD::__anonbcd8ef848402()
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — [this]
562 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264160"></a>

## TEST_METHOD::__anonbcd8ef848502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 565 · function

```
TEST_METHOD::__anonbcd8ef848502()
```

Лямбда AST · строки 565–573

```
564 Захват лямбды — [this]
566 Вызывает ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Simple, TEXT("Default Interior Smooth Mode is not set to Simple")))
568 Объявляет — const FScopedTransaction Transaction(FText::FromString(TEXT("Set Interior Smooth Mode to Smooth")));
569 Вызывает SplineModifier->Modify()
571 Вызывает SplineModifier->SetInteriorSmoothMode(ESplineModifierInteriorSmoothMode::Smooth)
572 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264161"></a>

## TEST_METHOD::__anonbcd8ef848602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 575 · function

```
TEST_METHOD::__anonbcd8ef848602()
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [this]
576 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264162"></a>

## TEST_METHOD::__anonbcd8ef848702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 579 · function

```
TEST_METHOD::__anonbcd8ef848702()
```

Лямбда AST · строки 579–583

```
578 Захват лямбды — [this]
580 Вызывает ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Smooth, TEXT("Interior Smooth Mode is not set to Smooth")))
581 Объявляет — const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_Smooth");
582 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264163"></a>

## TEST_METHOD::__anonbcd8ef848802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 585 · function

```
TEST_METHOD::__anonbcd8ef848802()
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [this]
586 Вызывает GEditor->UndoTransaction()
```

<a id="sym-264164"></a>

## TEST_METHOD::__anonbcd8ef848902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 589 · function

```
TEST_METHOD::__anonbcd8ef848902()
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [this]
590 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264165"></a>

## TEST_METHOD::__anonbcd8ef848a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 593 · function

```
TEST_METHOD::__anonbcd8ef848a02()
```

Лямбда AST · строки 593–597

```
592 Захват лямбды — [this]
594 Вызывает ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Simple, TEXT("Interior Smooth Mode is not set to Simple")))
595 Объявляет — const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_Simple");
596 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264166"></a>

## TEST_METHOD::__anonbcd8ef848b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 599 · function

```
TEST_METHOD::__anonbcd8ef848b02()
```

Лямбда AST · строки 599–601

```
598 Захват лямбды — [this]
600 Вызывает GEditor->RedoTransaction()
```

<a id="sym-264167"></a>

## TEST_METHOD::__anonbcd8ef848c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 603 · function

```
TEST_METHOD::__anonbcd8ef848c02()
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [this]
604 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264168"></a>

## TEST_METHOD::__anonbcd8ef848d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 607 · function

```
TEST_METHOD::__anonbcd8ef848d02()
```

Лямбда AST · строки 607–611

```
606 Захват лямбды — [this]
608 Вызывает ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::Smooth, TEXT("Interior Smooth Mode is not set to Smooth")))
609 Объявляет — const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_Smooth");
610 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264169"></a>

## TEST_METHOD::__anonbcd8ef848e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 613 · function

```
TEST_METHOD::__anonbcd8ef848e02()
```

Лямбда AST · строки 613–616

```
612 Захват лямбды — [this]
614 Вызывает SplineModifier->SetInteriorSmoothMode(ESplineModifierInteriorSmoothMode::DetailPreserving)
615 Вызывает SplineModifier->UpdateSplineData()
```

<a id="sym-264170"></a>

## TEST_METHOD::__anonbcd8ef848f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 618 · function

```
TEST_METHOD::__anonbcd8ef848f02()
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [this]
619 Возвращает !MeshPartitionEditorComponent->IsModifierParticipatingInActivePreviewSectionBuild(SplineModifier)
```

<a id="sym-264171"></a>

## TEST_METHOD::__anonbcd8ef849002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 622 · function

```
TEST_METHOD::__anonbcd8ef849002()
```

Лямбда AST · строки 622–626

```
621 Захват лямбды — [this]
623 Вызывает ASSERT_THAT(IsTrue(SplineModifier->GetInteriorSmoothMode() == ESplineModifierInteriorSmoothMode::DetailPreserving, TEXT("Interior Smooth Mode is not set to Detail Preserving")))
624 Объявляет — const FString TestName = TEXT("Verify_Applying_Smooth_Modes_For_The_Spline_Modifier_Interior_DetailPreserving");
625 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264172"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 629 · function

```
TEST_METHOD(Verify_Bounds_Expand_By_Uniform_Spline_Scale)
```

AST · строки 629–639

```
631 Объявляет — const float UniformScaleY = 3.0f;
632 Цикл — for (int32 PointIndex = 0; PointIndex < SplineComponent->GetNumberOfSplinePoints(); ++PointIndex)
634   Вызывает SplineComponent->SetScaleAtSplinePoint(PointIndex, FVector(1.0f, UniformScaleY, 1.0f))
636 Вызывает SplineComponent->UpdateSpline()
638 Вызывает VerifyBoundsContainScaledFalloff(UniformScaleY)
```

<a id="sym-264173"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 641 · function

```
TEST_METHOD(Verify_Bounds_Expand_By_Max_Spline_Scale)
```

AST · строки 641–650

```
644 Вызывает SplineComponent->SetScaleAtSplinePoint(0, FVector(1.0f, 1.0f, 1.0f))
645 Вызывает SplineComponent->SetScaleAtSplinePoint(1, FVector(1.0f, 5.0f, 1.0f))
646 Вызывает SplineComponent->SetScaleAtSplinePoint(2, FVector(1.0f, 2.0f, 1.0f))
647 Вызывает SplineComponent->UpdateSpline()
649 Вызывает VerifyBoundsContainScaledFalloff(5.0f)
```

<a id="sym-264174"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 652 · function

```
TEST_METHOD(Verify_Bounds_Account_For_Hermite_Tangent_Overshoot)
```

AST · строки 652–715

```
658 Вызывает SplineComponent->ClearSplinePoints()
659 Вызывает SplineComponent->AddSplinePoint(FVector(0.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World, false)
660 Вызывает SplineComponent->AddSplinePoint(FVector(100.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World, false)
661 Вызывает SplineComponent->AddSplinePoint(FVector(200.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World, false)
662 Вызывает SplineComponent->AddSplinePoint(FVector(300.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World, false)
663 Вызывает SplineComponent->AddSplinePoint(FVector(400.0f, 0.0f, 0.0f), ESplineCoordinateSpace::World, false)
664 Вызывает SplineComponent->UpdateSpline()
666 Вызывает SplineComponent->SetScaleAtSplinePoint(0, FVector(1.0f, 1.0f, 1.0f))
667 Вызывает SplineComponent->SetScaleAtSplinePoint(1, FVector(1.0f, 1.0f, 1.0f))
668 Вызывает SplineComponent->SetScaleAtSplinePoint(2, FVector(1.0f, 10.0f, 1.0f))
669 Вызывает SplineComponent->SetScaleAtSplinePoint(3, FVector(1.0f, 10.0f, 1.0f))
670 Вызывает SplineComponent->SetScaleAtSplinePoint(4, FVector(1.0f, 1.0f, 1.0f))
671 Вызывает SplineComponent->UpdateSpline()
673 Вызывает SplineModifier->SetUseSplineScaleForFalloff(true)
674 Вызывает SplineModifier->SetExpandBoundsBySplineScale(true)
675 Вызывает SplineModifier->UpdateSplineData()
677 Объявляет — const FSplineCurves SplineCurves = SplineComponent->GetSplineCurves();
681 Объявляет — float MaxControlPointScaleY = 0.0f;
682 Перебор — for (const FInterpCurvePoint<FVector>& ScalePoint : SplineCurves.Scale.Points)
684   Записывает в MaxControlPointScaleY значение FMath::Max(MaxControlPointScaleY, FMath::Abs(ScalePoint.OutVal.Y))
690 Объявляет — float MaxSampledScaleY = 0.0f;
691 Объявляет — const int32 NumSamples = 9;
692 Цикл — for (int32 SampleIndex = 0; SampleIndex <= NumSamples; ++SampleIndex)
694   Объявляет — const float T = SplineCurves.Scale.Points[0].InVal + (SplineCurves.Scale.Points.Last().InVal - SplineCurves.Scale.Points[0].InVal) * SampleIndex / NumSamples;
696   Объявляет — const float SampledScaleY = SplineCurves.Scale.Eval(T).Y;
697   Записывает в MaxSampledScaleY значение FMath::Max(MaxSampledScaleY, FMath::Abs(SampledScaleY))
701 Вызывает ASSERT_THAT(IsTrue(MaxSampledScaleY > MaxControlPointScaleY, *FString::Printf(TEXT("Test setup should produce interpolation overshoot: MaxSampledScaleY (%.2f) should be > MaxControlPointScaleY (%.2f)"), MaxSampledScaleY, MaxControlPointScaleY)))
706 Объявляет — const TArray<FBox> Bounds = SplineModifier->ComputeBounds();
707 Вызывает ASSERT_THAT(IsTrue(Bounds.Num() > 0, TEXT("ComputeBounds returned no bounds")))
709 Объявляет — const float FalloffDistance = SplineModifier->GetFalloffDistance();
710 Объявляет — const FVector Extent = Bounds[0].GetExtent();
712 Вызывает ASSERT_THAT(IsTrue(Extent.Y > FalloffDistance * MaxControlPointScaleY, *FString::Printf(TEXT("Bounds Y extent (%.2f) should be > FalloffDistance * MaxControlPointScaleY (%.2f) due to tangent overshoot"), Extent.Y, FalloffDistance * MaxControlPointScaleY)))
```

<a id="sym-264175"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 717 · function

```
TEST_METHOD(Verify_Bounds_Use_FalloffBoundsMultiplier_When_ExpandBySplineScale_Disabled)
```

AST · строки 717–750

```
721 Объявляет — const float MultiplierValue = 4.0f;
724 Вызывает SplineComponent->SetScaleAtSplinePoint(0, FVector(1.0f, 8.0f, 1.0f))
725 Вызывает SplineComponent->SetScaleAtSplinePoint(1, FVector(1.0f, 8.0f, 1.0f))
726 Вызывает SplineComponent->SetScaleAtSplinePoint(2, FVector(1.0f, 8.0f, 1.0f))
727 Вызывает SplineComponent->UpdateSpline()
729 Вызывает SplineModifier->SetUseSplineScaleForFalloff(true)
730 Вызывает SplineModifier->SetExpandBoundsBySplineScale(false)
731 Вызывает SplineModifier->SetFalloffBoundsMultiplier(MultiplierValue)
732 Вызывает SplineModifier->UpdateSplineData()
734 Объявляет — const TArray<FBox> Bounds = SplineModifier->ComputeBounds();
735 Вызывает ASSERT_THAT(IsTrue(Bounds.Num() > 0, TEXT("ComputeBounds returned no bounds")))
737 Объявляет — const FVector Extent = Bounds[0].GetExtent();
738 Объявляет — const float FalloffDistance = SplineModifier->GetFalloffDistance();
741 Объявляет — const float ExpectedExtent = FalloffDistance * MultiplierValue;
742 Объявляет — const float OverExpectedExtent = FalloffDistance * 8.0f;
744 Вызывает ASSERT_THAT(IsTrue(Extent.Y >= ExpectedExtent, *FString::Printf(TEXT("Bounds Y extent (%.2f) should be >= FalloffDistance * FalloffBoundsMultiplier = %.2f"), Extent.Y, ExpectedExtent)))
747 Вызывает ASSERT_THAT(IsTrue(Extent.Y < OverExpectedExtent, *FString::Printf(TEXT("Bounds Y extent (%.2f) should be < FalloffDistance * SplineScale = %.2f (should not use spline scale)"), Extent.Y, OverExpectedExtent)))
```

<a id="sym-264176"></a>

## AFTER_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionSplineModifierTests.cpp, строка 752 · function

```
AFTER_EACH()
```

AST · строки 752–756

```
754 Вызывает ScopedEditorWorld.Reset()
755 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-264177"></a>

## UE::MeshPartition::UTestModifierComponent::UTestModifierComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestModifier.h, строка 16 · function

```
UE::MeshPartition::UTestModifierComponent::UTestModifierComponent()
```

AST · строки 16–20

```
18 Записывает в InitCount значение MakeShared<int32>(0)
19 Записывает в UninitCount значение MakeShared<int32>(0)
```

<a id="sym-264178"></a>

## UE::MeshPartition::UTestModifierComponent::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestModifier.h, строка 23 · function

```
void UE::MeshPartition::UTestModifierComponent::InitializeModifier()
```

AST · строки 23–23

```
23 Операция — (*InitCount)++
```

<a id="sym-264179"></a>

## UE::MeshPartition::UTestModifierComponent::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestModifier.h, строка 24 · function

```
void UE::MeshPartition::UTestModifierComponent::UninitializeModifier()
```

AST · строки 24–24

```
24 Операция — (*UninitCount)++
```

<a id="sym-264180"></a>

## UE::MeshPartition::UTestModifierComponent::GetInitCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestModifier.h, строка 26 · function

```
TSharedPtr<int32> UE::MeshPartition::UTestModifierComponent::GetInitCount() const
```

AST · строки 26–26

```
26 Возвращает InitCount
```

<a id="sym-264181"></a>

## UE::MeshPartition::UTestModifierComponent::GetUninitCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestModifier.h, строка 27 · function

```
TSharedPtr<int32> UE::MeshPartition::UTestModifierComponent::GetUninitCount() const
```

AST · строки 27–27

```
27 Возвращает UninitCount
```

<a id="sym-264182"></a>

## UE::MeshPartition::UTestModifierComponent::ResetCounts

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestModifier.h, строка 28 · function

```
void UE::MeshPartition::UTestModifierComponent::ResetCounts()
```

AST · строки 28–32

```
30 Записывает в *InitCount значение 0
31 Записывает в *UninitCount значение 0
```

<a id="sym-264183"></a>

## UE::MeshPartition::TestUtils::ShouldUpdateReferenceAssets

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 34 · function

```
bool UE::MeshPartition::TestUtils::ShouldUpdateReferenceAssets()
```

AST · строки 34–37

```
36 Возвращает bUpdateReferenceAssets
```

<a id="sym-264184"></a>

## UE::MeshPartition::TestUtils::CreateTestMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 40 · function

```
AMeshPartition * UE::MeshPartition::TestUtils::CreateTestMesh(UWorld * InWorld,int InWidth,int InHeight,int InWidthVertexCount,int InHeightVertexCount)
```

AST · строки 40–64

```
42 Объявляет — AMeshPartition* MeshPartition = InWorld->SpawnActor<AMeshPartition>(AMeshPartition::StaticClass(), FTransform::Identity);
43 Объявляет — UMeshPartitionEditorComponent* MeshPartitionEditorComponent = NewObject<UMeshPartitionEditorComponent>(MeshPartition, UMeshPartitionEditorComponent::StaticClass(), TEXT("MegaMeshEditorComponent"));
44 Вызывает MeshPartitionEditorComponent->SetForceSynchronousPreviewSectionBuild(true)
45 Вызывает MeshPartition->SetMeshPartitionComponent(MeshPartitionEditorComponent)
47 Объявляет — const FString TestAutomationDefaultDefinitionPath = TEXT("/MeshPartition/UnitTests/DataAssets/MPD_AutomationTestDefault.MPD_AutomationTestDefault");
48 Объявляет — UMeshPartitionDefinition* MeshPartitionDefinition = LoadObject<UMeshPartitionDefinition>(nullptr, TestAutomationDefaultDefinitionPath);
49 Если (!MeshPartitionDefinition)
51   Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "CreateTestMesh: Failed to load MeshPartitionDefinition (%ls)", *TestAutomationDefaultDefinitionPath)
54 Вызывает MeshPartition->SetMeshPartitionDefinition(MeshPartitionDefinition)
56 Объявляет — Geometry::FRectangleMeshGenerator RectGen;
57 Записывает в RectGen.Width значение InWidth
58 Записывает в RectGen.Height значение InHeight
59 Записывает в RectGen.WidthVertexCount значение InWidthVertexCount
60 Записывает в RectGen.HeightVertexCount значение InHeightVertexCount
61 Вызывает MeshPartitionEditorComponent->SpawnBaseModifier(FDynamicMesh3(&RectGen.Generate()), {}, FTransform::Identity)
63 Возвращает MeshPartition
```

<a id="sym-264185"></a>

## UE::MeshPartition::TestUtils::CreateRectangleModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 66 · function

```
AActor * UE::MeshPartition::TestUtils::CreateRectangleModifier(UMeshPartitionEditorComponent * MeshPartitionEditorComponent,const double Width,const double Height,const int32 WidthVertexCount,const int32 HeightVertexCount,TArray<FBox> & OutBounds,const FTransform & Transform)
```

AST · строки 66–89

```
70 Объявляет — Geometry::FRectangleMeshGenerator RectGen;
71 Записывает в RectGen.Width значение Width
72 Записывает в RectGen.Height значение Height
73 Записывает в RectGen.WidthVertexCount значение WidthVertexCount
74 Записывает в RectGen.HeightVertexCount значение HeightVertexCount
77 Объявляет — AActor* BaseModifier = MeshPartitionEditorComponent->SpawnBaseModifier( FDynamicMesh3(&RectGen.Generate()), {}, Transform );
84 Вызывает OutBounds.Emplace(BaseModifier->GetComponentsBoundingBox( /* bNonColliding = */ true, /* bIncludeChildActors = */ false ))
88 Возвращает BaseModifier
```

<a id="sym-264186"></a>

## UE::MeshPartition::TestUtils::CreatePatchModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 91 · function

```
UPatchModifier * UE::MeshPartition::TestUtils::CreatePatchModifier(AActor * PatchActor,AMeshPartition * MeshPartition,const FVector & ModifierWorldLocation,const float Priority)
```

AST · строки 91–141

```
93 Если (!IsValid(PatchActor))
95   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "CreatePatchModifier: PatchActor is null or invalid")
96   Возвращает nullptr
99 Если (!IsValid(MeshPartition))
101   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "CreatePatchModifier: MeshPartition is null or invalid")
102   Возвращает nullptr
105 Объявляет — USceneComponent* SceneComponent = NewObject<USceneComponent>(PatchActor, TEXT("SceneComponent"));
106 Вызывает PatchActor->SetRootComponent(SceneComponent)
107 Вызывает SceneComponent->RegisterComponent()
110 Объявляет — UPatchModifier* PatchModifier = NewObject<UPatchModifier>( PatchActor, UPatchModifier::StaticClass() );
116 Если (!PatchModifier)
118   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "CreatePatchModifier: Failed to create UPatchModifier object")
119   Возвращает nullptr
123 Вызывает PatchModifier->SetWorldLocation(ModifierWorldLocation)
124 Вызывает PatchModifier->SetPriority(Priority)
125 Вызывает PatchActor->AddInstanceComponent(PatchModifier)
126 Вызывает PatchModifier->SetAffectedMeshPartition(MeshPartition)
128 Если (USceneComponent* RootComp = PatchActor->GetRootComponent())
130   Вызывает PatchModifier->AttachToComponent(RootComp, FAttachmentTransformRules::KeepWorldTransform)
132 Иначе
134   Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "CreatePatchModifier: PatchActor has no root component, component will not be attached")
138 Вызывает PatchModifier->RegisterComponent()
140 Возвращает PatchModifier
```

<a id="sym-264187"></a>

## UE::MeshPartition::TestUtils::CreateRemeshModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 143 · function

```
URemeshModifier * UE::MeshPartition::TestUtils::CreateRemeshModifier(AActor * Actor,AMeshPartition * MeshPartition,const FVector & ModifierWorldLocation,const FVector3d & UnscaledCoverage)
```

AST · строки 143–191

```
146 Если (!IsValid(Actor))
148   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "CreateRemeshModifier: Actor is null or invalid")
149   Возвращает nullptr
152 Если (!IsValid(MeshPartition))
154   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "CreateRemeshModifier: MeshPartition is null or invalid")
155   Возвращает nullptr
159 Объявляет — URemeshModifier* RemeshModifier = NewObject<URemeshModifier>( Actor, URemeshModifier::StaticClass() );
165 Если (!RemeshModifier)
167   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "CreateRemeshModifier: Failed to create UMegaMeshRemeshModifier object")
168   Возвращает nullptr
172 Вызывает RemeshModifier->SetWorldLocation(ModifierWorldLocation)
173 Вызывает RemeshModifier->SetUnscaledCoverage(UnscaledCoverage)
174 Вызывает Actor->AddInstanceComponent(RemeshModifier)
175 Вызывает RemeshModifier->SetAffectedMeshPartition(MeshPartition)
177 Если (USceneComponent* RootComp = Actor->GetRootComponent())
179   Вызывает RemeshModifier->AttachToComponent(RootComp, FAttachmentTransformRules::KeepWorldTransform)
181 Иначе
183   Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "CreateRemeshModifier: Actor has no root component, component will not be attached")
188 Вызывает RemeshModifier->RegisterComponent()
190 Возвращает RemeshModifier
```

<a id="sym-264188"></a>

## UE::MeshPartition::TestUtils::CreateTestMeshSectioned

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 193 · function

```
AMeshPartition * UE::MeshPartition::TestUtils::CreateTestMeshSectioned(UWorld * InWorld,int InSectionCountX,int InSectionCountY,int InSectionWidth,int InSectionHeight,int InSectionWidthVertexCount,int InSectionHeightVertexCount)
```

AST · строки 193–214

```
195 Объявляет — AMeshPartition* MeshPartition = InWorld->SpawnActor<AMeshPartition>(AMeshPartition::StaticClass(), FTransform::Identity);
196 Объявляет — UMeshPartitionEditorComponent* MeshPartitionEditorComponent = NewObject<UMeshPartitionEditorComponent>(MeshPartition, UMeshPartitionEditorComponent::StaticClass(), TEXT("MegaMeshEditorComponent"));
197 Вызывает MeshPartitionEditorComponent->SetForceSynchronousPreviewSectionBuild(true)
198 Вызывает MeshPartition->SetMeshPartitionComponent(MeshPartitionEditorComponent)
200 Цикл — for (int SectionIndexY = 0; SectionIndexY < InSectionCountY; ++SectionIndexY)
202   Цикл — for (int SectionIndexX = 0; SectionIndexX < InSectionCountX; ++SectionIndexX)
204     Объявляет — Geometry::FRectangleMeshGenerator RectGen;
205     Записывает в RectGen.Width значение InSectionWidth
206     Записывает в RectGen.Height значение InSectionHeight
207     Записывает в RectGen.WidthVertexCount значение InSectionWidthVertexCount
208     Записывает в RectGen.HeightVertexCount значение InSectionHeightVertexCount
209     Вызывает MeshPartitionEditorComponent->SpawnBaseModifier(FDynamicMesh3(&RectGen.Generate()), {}, FTransform(FVector(SectionIndexX * InSectionWidth, SectionIndexY * InSectionHeight, 0.)))
213 Возвращает MeshPartition
```

<a id="sym-264189"></a>

## UE::MeshPartition::TestUtils::LoadMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 216 · function

```
bool UE::MeshPartition::TestUtils::LoadMeshes(TArray<TObjectPtr<UStaticMesh>> & OutMeshes,TArrayView<const TSoftObjectPtr<UStaticMesh>> InSoftPointers)
```

AST · строки 216–232

```
218 Вызывает OutMeshes.Reserve(InSoftPointers.Num())
220 Перебор — for (TSoftObjectPtr<UStaticMesh> StaticMeshPtr : InSoftPointers)
222   Объявляет — UStaticMesh* Mesh = StaticMeshPtr.LoadSynchronous();
223   Если (Mesh == nullptr)
225     Возвращает false
228   Вызывает OutMeshes.Add(Mesh)
231 Возвращает true
```

<a id="sym-264190"></a>

## UE::MeshPartition::TestUtils::LoadWorldPartitionRegion

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 234 · function

```
bool UE::MeshPartition::TestUtils::LoadWorldPartitionRegion(UWorld * InWorld,const FVector & InWorldBoxExtent)
```

AST · строки 234–255

```
236 Объявляет — FBox WorldBox(-InWorldBoxExtent, InWorldBoxExtent);
237 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
238 Если (!WorldPartition)
240   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "WorldPartition is null.")
241   Возвращает false
244 Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = WorldPartition->CreateEditorLoaderAdapter<FLoaderAdapterShape>(InWorld, WorldBox, TEXT("Loaded Region"));
246 Если (!EditorLoaderAdapter)
248   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Editor loader adapter creation failed.")
249   Возвращает false
251 Вызывает EditorLoaderAdapter->GetLoaderAdapter()->SetUserCreated(true)
252 Вызывает EditorLoaderAdapter->GetLoaderAdapter()->Load()
254 Возвращает true
```

<a id="sym-264191"></a>

## UE::MeshPartition::TestUtils::ValidatePreviewMeshAgainstGroundTruth

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 257 · function

```
bool UE::MeshPartition::TestUtils::ValidatePreviewMeshAgainstGroundTruth(const UMeshPartitionEditorComponent * InMeshPartitionComponent,const TArray<FString> & InGroundTruthPaths,FString & OutErrorMessage)
```

AST · строки 257–328

```
261 Объявляет — TArray<APreviewSection*> PreviewSections;
262 Вызывает InMeshPartitionComponent->ForAllPreviewSections([&](APreviewSection* InPreviewSection) { if (IsValid(InPreviewSection)) { PreviewSections.Add(InPreviewSection); } return true; })
270 Если (PreviewSections.IsEmpty())
272   Записывает в OutErrorMessage значение TEXT("No preview sections generated")
273   Возвращает false
276 Объявляет — TArray<TSoftObjectPtr<UStaticMesh>> GroundTruthPaths;
277 Перебор — for (const FString& Path : InGroundTruthPaths)
279   Вызывает GroundTruthPaths.Add(TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(Path)))
282 Объявляет — TArray<TObjectPtr<UStaticMesh>> GroundTruthPreviewMeshes;
283 Объявляет — const bool bMeshesLoaded = TestUtils::LoadMeshes( GroundTruthPreviewMeshes, GroundTruthPaths);
286 Если (!bMeshesLoaded)
288   Записывает в OutErrorMessage значение TEXT("Failed to load ground truth meshes")
289   Возвращает false
293 Если (PreviewSections.Num() != GroundTruthPreviewMeshes.Num())
295   Записывает в OutErrorMessage значение FString::Printf( TEXT("Preview section count (%d) doesn't match ground truth count (%d)"), PreviewSections.Num(), GroundTruthPreviewMeshes.Num() )
300   Возвращает false
304 Цикл — for (int32 i = 0; i < PreviewSections.Num(); ++i)
306   Объявляет — const TSharedPtr<const FMeshData> GeneratedMesh = PreviewSections[i]->GetPreviewMesh();
308   Если (!GeneratedMesh.IsValid())
310     Записывает в OutErrorMessage значение FString::Printf( TEXT("Generated preview mesh at index %d is invalid"), i )
314     Возвращает false
317   Если (!CompareMesh(GroundTruthPreviewMeshes[i], GeneratedMesh.Get()))
319     Записывает в OutErrorMessage значение FString::Printf( TEXT("Generated mesh at index %d doesn't match expected ground truth"), i )
323     Возвращает false
327 Возвращает true
```

<a id="sym-264192"></a>

## UE::MeshPartition::TestUtils::ValidatePreviewMeshAgainstGroundTruth::__anonc68ca5680102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 263 · function

```
UE::MeshPartition::TestUtils::ValidatePreviewMeshAgainstGroundTruth::__anonc68ca5680102(APreviewSection* InPreviewSection)
```

Лямбда AST · строки 263–269

```
262 Захват лямбды — [&]
264 Если (IsValid(InPreviewSection))
266   Вызывает PreviewSections.Add(InPreviewSection)
268 Возвращает true
```

<a id="sym-264193"></a>

## UE::MeshPartition::TestUtils::CreateOrUpdateReference

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 330 · function

```
bool UE::MeshPartition::TestUtils::CreateOrUpdateReference(const UMeshPartitionEditorComponent * MeshPartitionComponent,const FString & ReferencePackage,const TArray<FString> & ReferenceMeshNames,const FString & TestName)
```

AST · строки 330–493

```
333 Объявляет — FMessageLog MessageLog("AutomationTestingLog");
335 Объявляет — auto Error = [&TestName, &MessageLog](const FString& Contents) { MessageLog.Error(FText::FromString(FString::Printf( TEXT("Errors when updating references for test '%s': %s."), *TestName, *Contents))); };
341 Объявляет — auto ErrorForPath = [&TestName, &MessageLog](const FString& Contents, const FString& Path) { MessageLog.Error(FText::FromString(FString::Printf( TEXT("Errors when updating reference mesh for test '%s' in path '%s': %s."), *TestName, *Path, *Contents))); };
347 Объявляет — const TArray<APreviewSection*> PreviewSections = [&MeshPartitionComponent] { TArray<APreviewSection*> Result; MeshPartitionComponent->ForAllPreviewSections([&Result](APreviewSection* InPreviewSection) { if (IsValid(InPreviewSection)) { Result.Add(InPreviewSection); } return true; }); return Result; }();
361 Если (PreviewSections.IsEmpty())
363   Вызывает Error(TEXT("No preview sections available"))
364   Возвращает false
367 Если (PreviewSections.Num() != ReferenceMeshNames.Num())
369   Вызывает Error(FString::Printf( TEXT("Preview section count (%d) does not match reference mesh count (%d)"), PreviewSections.Num(), ReferenceMeshNames.Num()))
371   Возвращает false
374 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
375 Если (!EditorAssetSubsystem)
377   Вызывает Error(TEXT("Failed to access Editor Asset Subsystem"))
378   Возвращает false
381 Объявляет — TArray<TObjectPtr<UStaticMesh>> ReferenceMeshes;
383 Перебор — for (const FString& ReferenceMeshName : ReferenceMeshNames)
385   Объявляет — const FString ReferenceMeshPath = ReferencePackage + "." + ReferenceMeshName;
386   Объявляет — TSoftObjectPtr<UStaticMesh> ReferenceMeshPtr = TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(ReferenceMeshPath));
388   Если (ReferenceMeshPtr.IsNull())
390     Вызывает ErrorForPath(TEXT("Path for reference mesh is not valid"), ReferenceMeshPath)
391     Возвращает false
394   Если (!EditorAssetSubsystem->DoesAssetExist(ReferenceMeshPath))
398     Объявляет — FPackageName::EErrorCode ErrorCode;
399     Если (!FPackageName::IsValidTextForLongPackageName(ReferencePackage, &ErrorCode))
401       Вызывает Error(FString::Printf( TEXT("Reference package path is not valid as long package name (%s)"), *FPackageName::FormatErrorAsString(ReferencePackage, ErrorCode)))
404       Возвращает false
407     Объявляет — AssetUtils::FStaticMeshAssetOptions Options;
408     Записывает в Options.NewAssetPath значение FPackageName::ObjectPathToPackageName(ReferenceMeshPath)
408     Операция — ;
409     Записывает в Options.NumSourceModels значение 1
410     Записывает в Options.bEnableRecomputeNormals значение false
411     Записывает в Options.bEnableRecomputeTangents значение false
412     Записывает в Options.bCreatePhysicsBody значение true
413     Записывает в Options.CollisionType значение CTF_UseComplexAsSimple
414     Записывает в Options.bGenerateNaniteEnabledMesh значение true
415     Записывает в Options.NaniteSettings.FallbackPercentTriangles значение 1.0f
417     Если (FPackageName::DoesPackageExist(ReferencePackage))
419       Записывает в Options.UsePackage значение FindPackage(nullptr, *ReferencePackage)
420       Если (Options.UsePackage == nullptr)
422         Записывает в Options.UsePackage значение LoadPackage(nullptr, *ReferencePackage, LOAD_None)
426     Объявляет — AssetUtils::FStaticMeshResults Results;
427     Если (AssetUtils::CreateStaticMeshAsset(Options, Results) != AssetUtils::ECreateStaticMeshResult::Ok)
429       Вызывает ErrorForPath(TEXT("Could not create reference mesh asset"), ReferenceMeshPath)
430       Возвращает false
433     Вызывает check(Results.StaticMesh)
435     Вызывает ReferenceMeshes.Add(Results.StaticMesh)
437   Иначе
441     Объявляет — UStaticMesh* ReferenceMesh = ReferenceMeshPtr.LoadSynchronous();
442     Если (ReferenceMesh == nullptr)
444       Вызывает ErrorForPath(TEXT("Could not load reference mesh asset"), ReferenceMeshPath)
445       Возвращает false
448     Вызывает ReferenceMeshes.Add(ReferenceMesh)
452 Вызывает check(PreviewSections.Num() == ReferenceMeshes.Num())
456 Цикл — for (int32 i = 0; i < ReferenceMeshes.Num(); ++i)
458   Объявляет — TObjectPtr<UStaticMesh> ReferenceMesh = ReferenceMeshes[i];
461   Объявляет — const int32 NumLODs = ReferenceMesh->GetNumSourceModels();
462   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
464     Объявляет — FStaticMeshSourceModel& SourceModel = ReferenceMesh->GetSourceModel(LODIndex);
465     Если (SourceModel.StaticMeshDescriptionBulkData)
467       Вызывает SourceModel.StaticMeshDescriptionBulkData->RemoveMeshDescription()
468       Вызывает SourceModel.StaticMeshDescriptionBulkData->CommitMeshDescription(false)
473   Объявляет — const TSharedPtr<const FMeshData> PreviewMesh = PreviewSections[i]->GetPreviewMesh();
474   Вызывает check(PreviewMesh.IsValid())
475   Объявляет — FMeshDescription PreviewMeshDescription;
476   Вызывает FStaticMeshAttributes(PreviewMeshDescription).Register()
477   Вызывает PreviewMesh->ConvertToMeshDescription(PreviewMeshDescription)
478   Вызывает ReferenceMesh->SetNumSourceModels(1)
479   Объявляет — FStaticMeshSourceModel& LOD0 = ReferenceMesh->GetSourceModel(0);
480   Вызывает check(LOD0.StaticMeshDescriptionBulkData)
481   Объявляет — UMeshDescriptionBase* ReferenceMeshDescription = LOD0.StaticMeshDescriptionBulkData->CreateMeshDescription();
482   Вызывает ReferenceMeshDescription->SetMeshDescription(MoveTemp(PreviewMeshDescription))
483   Вызывает LOD0.StaticMeshDescriptionBulkData->CommitMeshDescription(true)
485   Вызывает ReferenceMesh->MarkPackageDirty()
486   Вызывает ReferenceMesh->PostEditChange()
489 Вызывает MessageLog.Warning(FText::FromString(FString::Printf( TEXT("Updated reference assets for test '%s' in package at path '%s'."), *TestName, *ReferencePackage)))
492 Возвращает true
```

<a id="sym-264194"></a>

## UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 336 · function

```
UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680202(const FString& Contents)
```

Лямбда AST · строки 336–339

```
335 Захват лямбды — [&TestName, &MessageLog]
337 Вызывает MessageLog.Error(FText::FromString(FString::Printf( TEXT("Errors when updating references for test '%s': %s."), *TestName, *Contents)))
```

<a id="sym-264195"></a>

## UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 342 · function

```
UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680302(const FString& Contents, const FString& Path)
```

Лямбда AST · строки 342–345

```
341 Захват лямбды — [&TestName, &MessageLog]
343 Вызывает MessageLog.Error(FText::FromString(FString::Printf( TEXT("Errors when updating reference mesh for test '%s' in path '%s': %s."), *TestName, *Path, *Contents)))
```

<a id="sym-264196"></a>

## UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 348 · function

```
UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680402
```

Лямбда AST · строки 348–359

```
347 Захват лямбды — [&MeshPartitionComponent]
349 Объявляет — TArray<APreviewSection*> Result;
350 Вызывает MeshPartitionComponent->ForAllPreviewSections([&Result](APreviewSection* InPreviewSection) { if (IsValid(InPreviewSection)) { Result.Add(InPreviewSection); } return true; })
358 Возвращает Result
```

<a id="sym-264197"></a>

## UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680402::__anonc68ca5680502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTestUtils.cpp, строка 351 · function

```
UE::MeshPartition::TestUtils::CreateOrUpdateReference::__anonc68ca5680402::__anonc68ca5680502(APreviewSection* InPreviewSection)
```

Лямбда AST · строки 351–357

```
350 Захват лямбды — [&Result]
352 Если (IsValid(InPreviewSection))
354   Вызывает Result.Add(InPreviewSection)
356 Возвращает true
```

<a id="sym-264198"></a>

## BEFORE_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 50 · function

```
BEFORE_EACH()
```

AST · строки 50–109

```
53 Объявляет — FWorldInitializationValues InitializationValues;
54 Вызывает InitializationValues.RequiresHitProxies(false)
55 Вызывает InitializationValues.ShouldSimulatePhysics(false)
56 Вызывает InitializationValues.EnableTraceCollision(false)
57 Вызывает InitializationValues.CreateNavigation(false)
58 Вызывает InitializationValues.CreateAISystem(false)
59 Вызывает InitializationValues.AllowAudioPlayback(false)
60 Вызывает InitializationValues.CreatePhysicsScene(true)
61 Вызывает InitializationValues.CreateWorldPartition(true)
63 Ветка препроцессора — #if AUTOMATED_TESTING_EXECUTE_IN_EDITOR_WORLD
64   Записывает в World значение GEditor->GetEditorWorldContext().World()
65   Ветка препроцессора — #else
67     Записывает в ScopedEditorWorld значение FAutomationEditorCommonUtils::CreateScopedEditorWorld(LevelPath, InitializationValues)
68     Вызывает ASSERT_THAT(IsNotNull(ScopedEditorWorld.Get(), TEXT("Failed to create scoped editor world")))
70     Записывает в World значение ScopedEditorWorld->GetWorld()
73 Вызывает ASSERT_THAT(IsNotNull(World, TEXT("Failed to create valid test world")))
76 Вызывает DisableDDCWrite.Emplace(TEXT("MegaMesh.Preview.EnableDDCWrite"), TEXT("0"))
77 Вызывает DisableDDCRead.Emplace(TEXT("MegaMesh.Preview.EnableDDCRead"), TEXT("0"))
79 Записывает в MeshPartition значение TestUtils::CreateTestMesh( World, MeshWidth, MeshHeight, MeshWidthVertexCount, MeshHeightVertexCount )
82 Вызывает ASSERT_THAT(IsNotNull(MeshPartition, TEXT("Failed to create MeshPartition")))
84 Записывает в MeshPartitionComponent значение Cast<UMeshPartitionEditorComponent>(MeshPartition->GetMeshPartitionComponent())
85 Вызывает ASSERT_THAT(IsNotNull(MeshPartitionComponent, TEXT("Failed to get MeshPartitionComponent")))
88 Вызывает MeshPartitionComponent->SetPauseTransformerPipeline(true)
90 Записывает в TexturePatchActor значение CreateTexturePatchModifierActor()
91 Вызывает ASSERT_THAT(IsNotNull(TexturePatchActor, TEXT("Failed to create texture patch actor")))
93 Записывает в TexturePatchModifier значение CreateTexturePatchModifier(FVector::ZeroVector)
94 Вызывает ASSERT_THAT(IsNotNull(TexturePatchModifier, TEXT("Failed to create Texture Patch Modifier")))
96 Записывает в TexturePatchHeightEntry значение NewObject<UTexturePatchHeightEntry>( TexturePatchModifier, UTexturePatchHeightEntry::StaticClass() )
101 Объявляет — UTexture2D* Texture = LoadObject<UTexture2D>(nullptr, TEXT("/MeshPartition/UnitTests/Textures/T_UELogo_FromTG.T_UELogo_FromTG"));
102 Вызывает TexturePatchHeightEntry->SetTextureAsset(Texture)
104 Вызывает TexturePatchModifier->SetHeightChannel(TexturePatchHeightEntry)
107 Объявляет — const bool bSuccessfullyLoadedWorldPartition = TestUtils::LoadWorldPartitionRegion(World);
108 Вызывает ASSERT_THAT(IsTrue(bSuccessfullyLoadedWorldPartition, TEXT("Failed to load WorldPartition region")))
```

<a id="sym-264199"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 111 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_TextureAsset_Input_Projects_To_MeshTerrain)
```

AST · строки 111–127

```
113 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_TextureAsset_Input_Projects_To_MeshTerrain"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264200"></a>

## TEST_METHOD::__anon443dae5a3802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 115 · function

```
TEST_METHOD::__anon443dae5a3802()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264201"></a>

## TEST_METHOD::__anon443dae5a3902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 119 · function

```
TEST_METHOD::__anon443dae5a3902()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264202"></a>

## TEST_METHOD::__anon443dae5a3a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 123 · function

```
TEST_METHOD::__anon443dae5a3a02()
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this]
124 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_TextureAsset_Input_Projects_To_MeshTerrain");
125 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264203"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 129 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_UnscaledPatchCoverage_Adjusts_Terrain)
```

AST · строки 129–154

```
131 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the new unscaled coverage value"), [this]() { const FVector2D NewUnscaledCoverage = {800.0, 800.0}; TexturePatchModifier->SetUnscaledCoverage(NewUnscaledCoverage); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_UnscaledPatchCoverage_Adjusts_Terrain"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264204"></a>

## TEST_METHOD::__anon443dae5a3b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 133 · function

```
TEST_METHOD::__anon443dae5a3b02()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this]
134 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264205"></a>

## TEST_METHOD::__anon443dae5a3c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 137 · function

```
TEST_METHOD::__anon443dae5a3c02()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this]
138 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264206"></a>

## TEST_METHOD::__anon443dae5a3d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 141 · function

```
TEST_METHOD::__anon443dae5a3d02()
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [this]
142 Объявляет — const FVector2D NewUnscaledCoverage = {800.0, 800.0};
143 Вызывает TexturePatchModifier->SetUnscaledCoverage(NewUnscaledCoverage)
```

<a id="sym-264207"></a>

## TEST_METHOD::__anon443dae5a3e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 146 · function

```
TEST_METHOD::__anon443dae5a3e02()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [this]
147 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264208"></a>

## TEST_METHOD::__anon443dae5a3f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 150 · function

```
TEST_METHOD::__anon443dae5a3f02()
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [this]
151 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_UnscaledPatchCoverage_Adjusts_Terrain");
152 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264209"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 156 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_Rotation_Applies_Correct_Angle)
```

AST · строки 156–183

```
158 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the new rotation value"), [this]() { const FRotator NewRotation = FRotator(45.0f, 0.0f, 0.0f); TexturePatchModifier->SetRelativeRotation(NewRotation); TexturePatchModifier->TriggerUpdate(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_Rotation_Applies_Correct_Angle"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264210"></a>

## TEST_METHOD::__anon443dae5a4002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 160 · function

```
TEST_METHOD::__anon443dae5a4002()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264211"></a>

## TEST_METHOD::__anon443dae5a4102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 164 · function

```
TEST_METHOD::__anon443dae5a4102()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [this]
165 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264212"></a>

## TEST_METHOD::__anon443dae5a4202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 168 · function

```
TEST_METHOD::__anon443dae5a4202()
```

Лямбда AST · строки 168–173

```
167 Захват лямбды — [this]
169 Объявляет — const FRotator NewRotation = FRotator(45.0f, 0.0f, 0.0f);
170 Вызывает TexturePatchModifier->SetRelativeRotation(NewRotation)
172 Вызывает TexturePatchModifier->TriggerUpdate()
```

<a id="sym-264213"></a>

## TEST_METHOD::__anon443dae5a4302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 175 · function

```
TEST_METHOD::__anon443dae5a4302()
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [this]
176 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264214"></a>

## TEST_METHOD::__anon443dae5a4402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 179 · function

```
TEST_METHOD::__anon443dae5a4402()
```

Лямбда AST · строки 179–182

```
178 Захват лямбды — [this]
180 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_Rotation_Applies_Correct_Angle");
181 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264215"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 185 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_Translation_Moves_To_Target_Location)
```

AST · строки 185–212

```
187 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the new translation value"), [this]() { const FVector Translation = FVector(50.0f, 0.0f, 0.0f); TexturePatchModifier->SetRelativeLocation(Translation); TexturePatchModifier->TriggerUpdate(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_Translation_Moves_To_Target_Location"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264216"></a>

## TEST_METHOD::__anon443dae5a4502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 189 · function

```
TEST_METHOD::__anon443dae5a4502()
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [this]
190 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264217"></a>

## TEST_METHOD::__anon443dae5a4602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 193 · function

```
TEST_METHOD::__anon443dae5a4602()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this]
194 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264218"></a>

## TEST_METHOD::__anon443dae5a4702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 197 · function

```
TEST_METHOD::__anon443dae5a4702()
```

Лямбда AST · строки 197–202

```
196 Захват лямбды — [this]
198 Объявляет — const FVector Translation = FVector(50.0f, 0.0f, 0.0f);
199 Вызывает TexturePatchModifier->SetRelativeLocation(Translation)
201 Вызывает TexturePatchModifier->TriggerUpdate()
```

<a id="sym-264219"></a>

## TEST_METHOD::__anon443dae5a4802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 204 · function

```
TEST_METHOD::__anon443dae5a4802()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264220"></a>

## TEST_METHOD::__anon443dae5a4902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 208 · function

```
TEST_METHOD::__anon443dae5a4902()
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — [this]
209 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_Translation_Moves_To_Target_Location");
210 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264221"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 214 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_TextureChannel_Projects_Specified_Channel)
```

AST · строки 214–240

```
216 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the texture channel to alpha value"), [this]() { // We pick alpha (3) for texture channel to project constexpr int32 NewTextureChannelIndex = 3; TexturePatchHeightEntry->SetTextureChannelIndex(NewTextureChannelIndex); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_TextureChannel_Projects_Specified_Channel"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264222"></a>

## TEST_METHOD::__anon443dae5a4a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 218 · function

```
TEST_METHOD::__anon443dae5a4a02()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this]
219 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264223"></a>

## TEST_METHOD::__anon443dae5a4b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 222 · function

```
TEST_METHOD::__anon443dae5a4b02()
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this]
223 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264224"></a>

## TEST_METHOD::__anon443dae5a4c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 226 · function

```
TEST_METHOD::__anon443dae5a4c02()
```

Лямбда AST · строки 226–230

```
225 Захват лямбды — [this]
228 Объявляет — constexpr int32 NewTextureChannelIndex = 3;
229 Вызывает TexturePatchHeightEntry->SetTextureChannelIndex(NewTextureChannelIndex)
```

<a id="sym-264225"></a>

## TEST_METHOD::__anon443dae5a4d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 232 · function

```
TEST_METHOD::__anon443dae5a4d02()
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [this]
233 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264226"></a>

## TEST_METHOD::__anon443dae5a4e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 236 · function

```
TEST_METHOD::__anon443dae5a4e02()
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this]
237 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_TextureChannel_Projects_Specified_Channel");
238 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264227"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 242 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_AlphaMode_ThisAlpha_Uses_Specified_Channel)
```

AST · строки 242–267

```
244 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the alpha blending mode to ThisAlphaChannel"), [this]() { constexpr ETexturePatchAlphaMode NewAlphaMode = ETexturePatchAlphaMode::ThisAlphaChannel; TexturePatchHeightEntry->SetAlphaBlendingMode(NewAlphaMode); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = "Verify_TexturePatch_Modifier_AlphaMode_ThisAlpha_Uses_Specified_Channel"; CompareToReferenceAsset(TestName); })
```

<a id="sym-264228"></a>

## TEST_METHOD::__anon443dae5a4f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 246 · function

```
TEST_METHOD::__anon443dae5a4f02()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [this]
247 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264229"></a>

## TEST_METHOD::__anon443dae5a5002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 250 · function

```
TEST_METHOD::__anon443dae5a5002()
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [this]
251 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264230"></a>

## TEST_METHOD::__anon443dae5a5102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 254 · function

```
TEST_METHOD::__anon443dae5a5102()
```

Лямбда AST · строки 254–257

```
253 Захват лямбды — [this]
255 Объявляет — constexpr ETexturePatchAlphaMode NewAlphaMode = ETexturePatchAlphaMode::ThisAlphaChannel;
256 Вызывает TexturePatchHeightEntry->SetAlphaBlendingMode(NewAlphaMode)
```

<a id="sym-264231"></a>

## TEST_METHOD::__anon443dae5a5202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 259 · function

```
TEST_METHOD::__anon443dae5a5202()
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [this]
260 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264232"></a>

## TEST_METHOD::__anon443dae5a5302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 263 · function

```
TEST_METHOD::__anon443dae5a5302()
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [this]
264 Объявляет — const FString TestName = "Verify_TexturePatch_Modifier_AlphaMode_ThisAlpha_Uses_Specified_Channel";
265 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264233"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 269 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_BlendMode_Max_Limits_Upward_Vertices)
```

AST · строки 269–294

```
271 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the texture blend mode to max"), [this]() { constexpr ETexturePatchBlendMode NewBlendMode = ETexturePatchBlendMode::Max; TexturePatchHeightEntry->SetTexturePatchBlendMode(NewBlendMode); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_BlendMode_Max_Limits_Upward_Vertices"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264234"></a>

## TEST_METHOD::__anon443dae5a5402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 273 · function

```
TEST_METHOD::__anon443dae5a5402()
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [this]
274 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264235"></a>

## TEST_METHOD::__anon443dae5a5502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 277 · function

```
TEST_METHOD::__anon443dae5a5502()
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [this]
278 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264236"></a>

## TEST_METHOD::__anon443dae5a5602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 281 · function

```
TEST_METHOD::__anon443dae5a5602()
```

Лямбда AST · строки 281–284

```
280 Захват лямбды — [this]
282 Объявляет — constexpr ETexturePatchBlendMode NewBlendMode = ETexturePatchBlendMode::Max;
283 Вызывает TexturePatchHeightEntry->SetTexturePatchBlendMode(NewBlendMode)
```

<a id="sym-264237"></a>

## TEST_METHOD::__anon443dae5a5702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 286 · function

```
TEST_METHOD::__anon443dae5a5702()
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264238"></a>

## TEST_METHOD::__anon443dae5a5802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 290 · function

```
TEST_METHOD::__anon443dae5a5802()
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — [this]
291 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_BlendMode_Max_Limits_Upward_Vertices");
292 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264239"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 296 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_ApplyComponentZScale_Scales_ZAxis)
```

AST · строки 296–331

```
298 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set ComponentZScale to true"), [this]() { constexpr bool bApplyComponentZScale = true; TexturePatchModifier->SetApplyComponentZScale(bApplyComponentZScale); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Change Z scale"), [this]() { const FVector NewScale = { 1.0f, 1.0f, 5.0f }; TexturePatchModifier->SetRelativeScale3D(NewScale); TexturePatchModifier->TriggerUpdate(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_ApplyComponentZScale_Scales_ZAxis"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264240"></a>

## TEST_METHOD::__anon443dae5a5902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 300 · function

```
TEST_METHOD::__anon443dae5a5902()
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this]
301 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264241"></a>

## TEST_METHOD::__anon443dae5a5a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 304 · function

```
TEST_METHOD::__anon443dae5a5a02()
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [this]
305 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264242"></a>

## TEST_METHOD::__anon443dae5a5b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 308 · function

```
TEST_METHOD::__anon443dae5a5b02()
```

Лямбда AST · строки 308–311

```
307 Захват лямбды — [this]
309 Объявляет — constexpr bool bApplyComponentZScale = true;
310 Вызывает TexturePatchModifier->SetApplyComponentZScale(bApplyComponentZScale)
```

<a id="sym-264243"></a>

## TEST_METHOD::__anon443dae5a5c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 313 · function

```
TEST_METHOD::__anon443dae5a5c02()
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [this]
314 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264244"></a>

## TEST_METHOD::__anon443dae5a5d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 317 · function

```
TEST_METHOD::__anon443dae5a5d02()
```

Лямбда AST · строки 317–321

```
316 Захват лямбды — [this]
318 Объявляет — const FVector NewScale = { 1.0f, 1.0f, 5.0f };
319 Вызывает TexturePatchModifier->SetRelativeScale3D(NewScale)
320 Вызывает TexturePatchModifier->TriggerUpdate()
```

<a id="sym-264245"></a>

## TEST_METHOD::__anon443dae5a5e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 323 · function

```
TEST_METHOD::__anon443dae5a5e02()
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [this]
324 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264246"></a>

## TEST_METHOD::__anon443dae5a5f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 327 · function

```
TEST_METHOD::__anon443dae5a5f02()
```

Лямбда AST · строки 327–330

```
326 Захват лямбды — [this]
328 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_ApplyComponentZScale_Scales_ZAxis");
329 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264247"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 333 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_ValueCurve_Remaps_TextureValues)
```

AST · строки 333–363

```
335 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the value curve to pre-determined float curve"), [this]() { TexturePatchHeightEntry->SetUseValueCurve(true); const FString CurvePath = TEXT("/MeshPartition/UnitTests/TexturePatchModifierTests/TexturePatchModifierValueCurve.TexturePatchModifierValueCurve"); UCurveFloat* NewModifierCurve = LoadObject<UCurveFloat>(nullptr, CurvePath); ASSERT_THAT(IsNotNull(NewModifierCurve, TEXT("Failed to load modifier float curve asset"))); TexturePatchHeightEntry->SetValueCurve(NewModifierCurve); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_ValueCurve_Remaps_TextureValues"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264248"></a>

## TEST_METHOD::__anon443dae5a6002

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 337 · function

```
TEST_METHOD::__anon443dae5a6002()
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this]
338 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264249"></a>

## TEST_METHOD::__anon443dae5a6102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 341 · function

```
TEST_METHOD::__anon443dae5a6102()
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this]
342 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264250"></a>

## TEST_METHOD::__anon443dae5a6202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 345 · function

```
TEST_METHOD::__anon443dae5a6202()
```

Лямбда AST · строки 345–353

```
344 Захват лямбды — [this]
346 Вызывает TexturePatchHeightEntry->SetUseValueCurve(true)
348 Объявляет — const FString CurvePath = TEXT("/MeshPartition/UnitTests/TexturePatchModifierTests/TexturePatchModifierValueCurve.TexturePatchModifierValueCurve");
349 Объявляет — UCurveFloat* NewModifierCurve = LoadObject<UCurveFloat>(nullptr, CurvePath);
350 Вызывает ASSERT_THAT(IsNotNull(NewModifierCurve, TEXT("Failed to load modifier float curve asset")))
352 Вызывает TexturePatchHeightEntry->SetValueCurve(NewModifierCurve)
```

<a id="sym-264251"></a>

## TEST_METHOD::__anon443dae5a6302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 355 · function

```
TEST_METHOD::__anon443dae5a6302()
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [this]
356 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264252"></a>

## TEST_METHOD::__anon443dae5a6402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 359 · function

```
TEST_METHOD::__anon443dae5a6402()
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [this]
360 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_ValueCurve_Remaps_TextureValues");
361 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264253"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 365 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_TessellationFast_Applies)
```

AST · строки 365–390

```
367 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the adaptive tessellation mode to fast"), [this]() { constexpr ETexturePatchTessellationMode TessellationMode = ETexturePatchTessellationMode::AdaptiveFast; TexturePatchModifier->SetAdaptiveTessellationMode(TessellationMode); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_TessellationFast_Applies"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264254"></a>

## TEST_METHOD::__anon443dae5a6502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 369 · function

```
TEST_METHOD::__anon443dae5a6502()
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [this]
370 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264255"></a>

## TEST_METHOD::__anon443dae5a6602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 373 · function

```
TEST_METHOD::__anon443dae5a6602()
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [this]
374 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264256"></a>

## TEST_METHOD::__anon443dae5a6702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 377 · function

```
TEST_METHOD::__anon443dae5a6702()
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [this]
378 Объявляет — constexpr ETexturePatchTessellationMode TessellationMode = ETexturePatchTessellationMode::AdaptiveFast;
379 Вызывает TexturePatchModifier->SetAdaptiveTessellationMode(TessellationMode)
```

<a id="sym-264257"></a>

## TEST_METHOD::__anon443dae5a6802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 382 · function

```
TEST_METHOD::__anon443dae5a6802()
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [this]
383 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264258"></a>

## TEST_METHOD::__anon443dae5a6902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 386 · function

```
TEST_METHOD::__anon443dae5a6902()
```

Лямбда AST · строки 386–389

```
385 Захват лямбды — [this]
387 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_TessellationFast_Applies");
388 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264259"></a>

## TEST_METHOD

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 392 · function

```
TEST_METHOD(Verify_TexturePatch_Modifier_IsDisabled_Removes_Modifier)
```

AST · строки 392–416

```
394 Вызывает TestCommandBuilder .Do(TEXT("Notify MeshPartition that modifier has been assigned"), [this]() { MeshPartitionComponent->OnModifierAssigned(); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Set the Disabled flag to true"), [this]() { TexturePatchModifier->SetIsDisabledFlag(true); }) .Until(TEXT("Wait for preview build completion"), [this]() { return !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier); }) .Then(TEXT("Validate preview mesh against ground truth"), [this]() { const FString TestName = TEXT("Verify_TexturePatch_Modifier_IsDisabled_Removes_Modifier"); CompareToReferenceAsset(TestName); })
```

<a id="sym-264260"></a>

## TEST_METHOD::__anon443dae5a6a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 396 · function

```
TEST_METHOD::__anon443dae5a6a02()
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this]
397 Вызывает MeshPartitionComponent->OnModifierAssigned()
```

<a id="sym-264261"></a>

## TEST_METHOD::__anon443dae5a6b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 400 · function

```
TEST_METHOD::__anon443dae5a6b02()
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [this]
401 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264262"></a>

## TEST_METHOD::__anon443dae5a6c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 404 · function

```
TEST_METHOD::__anon443dae5a6c02()
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [this]
405 Вызывает TexturePatchModifier->SetIsDisabledFlag(true)
```

<a id="sym-264263"></a>

## TEST_METHOD::__anon443dae5a6d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 408 · function

```
TEST_METHOD::__anon443dae5a6d02()
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [this]
409 Возвращает !MeshPartitionComponent->IsModifierParticipatingInActivePreviewSectionBuild(TexturePatchModifier)
```

<a id="sym-264264"></a>

## TEST_METHOD::__anon443dae5a6e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 412 · function

```
TEST_METHOD::__anon443dae5a6e02()
```

Лямбда AST · строки 412–415

```
411 Захват лямбды — [this]
413 Объявляет — const FString TestName = TEXT("Verify_TexturePatch_Modifier_IsDisabled_Removes_Modifier");
414 Вызывает CompareToReferenceAsset(TestName)
```

<a id="sym-264265"></a>

## AFTER_EACH

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/Test/MeshPartitionTexturePatchModifierTests.cpp, строка 418 · function

```
AFTER_EACH()
```

AST · строки 418–427

```
420 Если (MeshPartitionComponent)
422   Вызывает MeshPartitionComponent->SetPauseTransformerPipeline(false)
425 Вызывает ScopedEditorWorld.Reset()
426 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-264266"></a>

## UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 64 · function

```
int32 UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild(MeshPartition::FModifierDescriptorCache * InDescriptorCache)
```

AST · строки 64–85

```
66 Объявляет — int32 TotalNumberOfSectionsToBuild = 0;
68 Если (!ensure(InDescriptorCache != nullptr))
70   Возвращает 0
73 Вызывает InDescriptorCache->ForAllCachedDescriptors([&TotalNumberOfSectionsToBuild](const FSoftObjectPath& MeshPartitionPath, const TSharedPtr<MeshPartition::FCachedDescriptors>& CachedDescriptors) { CachedDescriptors->ForAllBuildVariants([&TotalNumberOfSectionsToBuild](const MeshPartition::FModifierGrouping& BuildVariant) { TotalNumberOfSectionsToBuild += BuildVariant.GetModifierGroups().Num(); return true; }); return true; })
84 Возвращает TotalNumberOfSectionsToBuild
```

<a id="sym-264267"></a>

## UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild::__anonc65561510102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 74 · function

```
UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild::__anonc65561510102(const FSoftObjectPath& MeshPartitionPath, const TSharedPtr<MeshPartition::FCachedDescriptors>& CachedDescriptors)
```

Лямбда AST · строки 74–82

```
73 Захват лямбды — [&TotalNumberOfSectionsToBuild]
75 Вызывает CachedDescriptors->ForAllBuildVariants([&TotalNumberOfSectionsToBuild](const MeshPartition::FModifierGrouping& BuildVariant) { TotalNumberOfSectionsToBuild += BuildVariant.GetModifierGroups().Num(); return true; })
81 Возвращает true
```

<a id="sym-264268"></a>

## UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild::__anonc65561510102::__anonc65561510202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 76 · function

```
UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild::__anonc65561510102::__anonc65561510202(const MeshPartition::FModifierGrouping& BuildVariant)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&TotalNumberOfSectionsToBuild]
77 Обновляет TotalNumberOfSectionsToBuild операцией += с BuildVariant.GetModifierGroups().Num()
78 Возвращает true
```

<a id="sym-264269"></a>

## UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::LogBuildProgress

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 87 · function

```
void UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::LogBuildProgress(const int32 InTotalSectionNumber,const int32 InTotalNumberOfSectionsToBuild)
```

Передаёт управление UE_LOGF с аргументами LogMegaMeshEditor, Display, "[%i / %i] Building compiled sections...", InTotalSectionNumber, InTotalNumberOfSectionsToBuild. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "[%i / %i] Building compiled sections...", InTotalSectionNumber, InTotalNumberOfSectionsToBuild)
```

<a id="sym-264270"></a>

## UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::ResolveDefinitionOrDefault

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 92 · function

```
TNotNull<const UMeshPartitionDefinition * > UE::MeshPartition::WorldPartitionMeshPartitionBuilderLocals::ResolveDefinitionOrDefault(const AMeshPartition * InMeshPartition)
```

AST · строки 92–101

```
94 Если (const UMeshPartitionDefinition* Definition = InMeshPartition->GetMeshPartitionDefinition())
96   Возвращает Definition
99 Вызывает UE_LOGF(LogMegaMeshEditor, Verbose, "No Mesh Partition Definition provided for %ls, using default settings.", *InMeshPartition->GetActorNameOrLabel())
100 Возвращает UMeshPartitionDefinition::StaticClass()->GetDefaultObject<UMeshPartitionDefinition>()
```

<a id="sym-264271"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::UWorldPartitionMeshPartitionBuilder

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 104 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::UWorldPartitionMeshPartitionBuilder(const FObjectInitializer & InObjectInitializer)
```

AST · строки 104–107

```
105 Инициализирует — : Super(InObjectInitializer)
106 Пустое тело функции.
```

<a id="sym-264272"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::PreRun

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 109 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 109–114

```
111 Объявляет — TArray<FString> Tokens, Switches;
112 Вызывает UCommandlet::ParseCommandLine(*GetBuilderArgs(), Tokens, Switches)
113 Возвращает UCommandlet::ApplyCommandLineSwitches(this, Switches)
```

<a id="sym-264273"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RunInternal

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 116 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RunInternal(UWorld * InWorld,const FCellInfo & InCellInfo,FPackageSourceControlHelper & InPackageHelper)
```

AST · строки 116–338

```
118 Объявляет — using namespace Utils;
120 Записывает в WorldPartition значение InWorld->GetWorldPartition()
121 Если (WorldPartition == nullptr)
123   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Failed to retrieve WorldPartition, cannot run Mesh Partition Build for World %ls.", *InWorld->GetName())
124   Возвращает false
127 Объявляет — MeshPartition::FModifierDescriptorCache* DescriptorCache = UMeshPartitionEditorSubsystem::GetDescriptorCache();
128 Если (DescriptorCache == nullptr)
130   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Cannot access Mesh Partition DescriptorCache, cannot run Mesh Partition Build for World %ls.", *InWorld->GetName())
131   Возвращает false
134 Объявляет — TArray<FGuid> AllMeshPartitionGuidsInWorld;
135 Вызывает DescriptorCache->UpdateCacheForAllMeshPartitionsInWorld(InWorld, &AllMeshPartitionGuidsInWorld)
138 Объявляет — const FGuid BuildKey = FGuid::NewGuid();
140 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "Build for World %ls (%d Mesh Partitions, BuildKey %.8ls)", *InWorld->GetName(), AllMeshPartitionGuidsInWorld.Num(), *BuildKey.ToString())
142 Вызывает CompiledSectionActorDescGuidsToKeep.Empty()
143 Записывает в TotalBuiltCompiledSections значение 0
144 Записывает в TotalFailedCompiledSections значение 0
145 Записывает в TotalReusedCompiledSections значение 0
146 Записывает в TotalNumberOfSectionsToBuild значение WorldPartitionMeshPartitionBuilderLocals::GetTotalNumberOfSectionsToBuild(DescriptorCache)
147 Вызывает ModifiedFiles.Empty()
149 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "[%i / %i] Initializing compiled sections build...", 0, TotalNumberOfSectionsToBuild)
153 Объявляет — FSourceControlHelper SourceControlHelper(InPackageHelper, ModifiedFiles);
155 Объявляет — int32 TotalFailedMeshPartitions = 0;
158 Объявляет — TSet<const UMeshPartitionDefinition*> UsedDefinitions;
161 Перебор — for (const FGuid& MeshPartitionGUID : AllMeshPartitionGuidsInWorld)
164   Объявляет — FWorldPartitionReference MeshPartitionActorRef(WorldPartition.Get(), MeshPartitionGUID);
165   Объявляет — const AMeshPartition* MeshPartition = Cast<AMeshPartition>(MeshPartitionActorRef.GetActor());
168   Если (MeshPartition != nullptr)
170     Вызывает UsedDefinitions.Add(WorldPartitionMeshPartitionBuilderLocals::ResolveDefinitionOrDefault(MeshPartition))
172     Если (!BuildMeshPartition(MeshPartition, BuildKey, *DescriptorCache, SourceControlHelper))
174       Вызывает UE_LOGF(LogMegaMeshEditor, Error, "BuildMeshPartition failed for '%ls' (%.6ls)", *MeshPartition->GetActorNameOrLabel(), *MeshPartitionGUID.ToString())
175       Операция — ++TotalFailedMeshPartitions
182 Если (!UsedDefinitions.IsEmpty())
184   Если (AMeshPartitionDataLayerContainer* Container = AMeshPartitionDataLayerContainer::Get(InWorld))
186     Объявляет — const int32 NumPruned = Container->PruneUnusedDefinitions(UsedDefinitions);
188     Если (NumPruned > 0)
190       Вызывает UE_LOGF(LogMegaMeshEditor, Display, "Pruned %d stale data layer container entries.", NumPruned)
191       Вызывает SavePackages({ Container->GetPackage() }, SourceControlHelper)
197 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "Removing out-of-date compiled sections from World %ls", *InWorld->GetName())
199 Объявляет — TArray<UPackage*> PackagesToCleanup;
200 Объявляет — int32 TotalRemovedCompiledSections = 0;
201 Объявляет — int32 TotalFailedToRemoveCompiledSections = 0;
202 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToUnload;
203 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, MeshPartition::ACompiledSection::StaticClass(), [InWorld, WorldPartition = WorldPartition, BuildKey, CompiledSectionActorDescGuidsToKeep = CompiledSectionActorDescGuidsToKeep, &TotalRemovedCompiledSections, &TotalFailedToRemoveCompiledSections, &PackagesToCleanup, &ActorsToUnload, &SourceControlHelper](const FWorldPartitionActorDescInstance* ActorDescInstance) { const FGuid& ActorDescGuid = ActorDescInstance->GetGuid(); if (CompiledSectionActorDescGuidsToKeep.Contains(ActorDescGuid)) { // we're keeping this existing compiled section as part of an incremental build, don't delete it. return true; } // if the actor has a build key, it is a compiled section we should check if (const MeshPartition::FCompiledSectionActorDesc* CompiledSectionActorDesc = MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance(*ActorDescInstance)) { if (CompiledSectionActorDesc->GetBuildInfo().BuildKey == BuildKey) { // this actor was just built by this builder, don't delete it.
				return true;
			}
		}

		// the actor is not in our keep list, and was not built by this builder -- if it is a compiled section, then delete it
		if (ActorDescInstance->GetActorNativeClass() == MeshPartition::ACompiledSection::StaticClass())
		{
			{
				// try to load the compiled section into memory (must be loaded to delete it...)
				FWorldPartitionReference CompiledSectionActorRef(WorldPartition.Get(), ActorDescGuid);
				MeshPartition::ACompiledSection* CompiledSection = CastChecked<MeshPartition::ACompiledSection>(ActorDescInstance->GetActor());
				if (CompiledSection != nullptr)					
				{
					const MeshPartition::FCompiledSectionBuildInfo& BuildInfo = CompiledSection->GetBuildInfo();
					UE_LOGF(LogMegaMeshEditor, Display, "  Deleting compiled section %.6ls (BuildKey %.8ls, %d Modifiers, Hash %.8ls, BuildVariant %ls %.8ls",
						*ActorDescGuid.ToString(),
						*BuildInfo.BuildKey.ToString(),
						BuildInfo.BaseModifierPaths.Num(),
						*BuildInfo.ModifiersHash.ToString(),
						*BuildInfo.BuildVariantName.ToString(),
						*BuildInfo.BuildVariantHash.ToString()
					);

					check(BuildInfo.BuildKey != BuildKey); // shouldn't be deleting any actors that were just built // before deleting, check if the package is exclusively checked out by someone else in source control. // If so, skip deletion to avoid a conflict // (we don't require deletion, the system can filter out old out-of-date files)
					// If performance becomes a concern, the file states could be batch-prefetched with SCCProvider.UpdateStatus(...) before the ForEachActorDescInstance call and then use EStateCacheUsage::Use here.
					{
						const FString PackageFilename = SourceControlHelpers::PackageFilename(CompiledSection->GetPackage());
						ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
						if (SCCProvider.IsEnabled())
						{
							FSourceControlStatePtr SCCState = SCCProvider.GetState(PackageFilename, EStateCacheUsage::ForceUpdate);
							if (SCCState.IsValid())
							{
								if (SCCState->IsCheckedOutOther())
								{
									// don't attempt to delete if it is exclusively checked out by someone else UE_LOGF(LogMegaMeshEditor, Display, "  Skipping deletion of compiled section %.6ls: package '%ls' is exclusively checked out by another user (%ls).", *ActorDescGuid.ToString(), *PackageFilename, *SCCState->GetDisplayName().ToString()); TotalFailedToRemoveCompiledSections++; return true; } } } } // Open the package for delete in source control (auto-records as FileDeleted in ModifiedFiles). if (!SourceControlHelper.Delete(CompiledSection->GetPackage())) { UE_LOGF(LogMegaMeshEditor, Warning, "  Failed to delete compiled section %.6ls: source control could not open package '%ls' for delete.", *ActorDescGuid.ToString(), *CompiledSection->GetPackage()->GetName()); TotalFailedToRemoveCompiledSections++; return true; } PackagesToCleanup.Emplace(CompiledSection->GetPackage()); ActorsToUnload.Add(CompiledSection); InWorld->DestroyActor(CompiledSection); TotalRemovedCompiledSections++; } // closing the scope releases the reference } // run a garbage collection tick to evict the deleted actor and related resources if (FWorldPartitionHelpers::ShouldCollectGarbage()) { // cleanup any pending deleted packages ObjectTools::CleanupAfterSuccessfulDelete(PackagesToCleanup, true); PackagesToCleanup.Empty(); // Simulate an engine tick to make sure engine & render resources that are queued for deletion are processed. FWorldPartitionHelpers::FakeEngineTick(InWorld); FWorldPartitionHelpers::DoCollectGarbage(); // Double check that our deleted actors were actually garbage collected UE::MeshPartition::EditorUtils::ValidateObjectsAreUnloaded(ActorsToUnload); ActorsToUnload.Empty(); } } return true; })
307 Если (PackagesToCleanup.Num() > 0)
309   Вызывает ObjectTools::CleanupAfterSuccessfulDelete(PackagesToCleanup, true)
310   Вызывает PackagesToCleanup.Empty()
314 Если ((TotalBuiltCompiledSections + TotalReusedCompiledSections) > 0)
316   Если (!WorldPartition->HasRuntimeCellTransformerOfType(MeshPartition::UPlatformCellTransformer::StaticClass()))
318     Вызывает WorldPartition->AddRuntimeCellTransformerOfType(TSubclassOf<UWorldPartitionRuntimeCellTransformer>(MeshPartition::UPlatformCellTransformer::StaticClass()))
319     Вызывает SavePackages( { WorldPartition->GetPackage() }, SourceControlHelper)
323 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "Finished Build for World %ls (Built %d, Reused %d, Failed %d, Removed %d, Could Not Remove %d Compiled Sections, %d Failed Mesh Partitions)", *InWorld->GetName(), TotalBuiltCompiledSections, TotalReusedCompiledSections, TotalFailedCompiledSections, TotalRemovedCompiledSections, TotalFailedToRemoveCompiledSections, TotalFailedMeshPartitions)
331 Объявляет — const bool bSubmitSuccess = SubmitToSourceControl(InWorld);
332 Если (!bSubmitSuccess)
334   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Failed to submit Mesh Partition build results to source control for World %ls", *InWorld->GetName())
337 Возвращает bSubmitSuccess && (TotalFailedCompiledSections == 0) && (TotalFailedMeshPartitions == 0)
```

<a id="sym-264274"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RunInternal::__anonc65561510302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 205 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::RunInternal::__anonc65561510302(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 205–304

```
204 Захват лямбды — [InWorld, WorldPartition = WorldPartition, BuildKey, CompiledSectionActorDescGuidsToKeep = CompiledSectionActorDescGuidsToKeep, &TotalRemovedCompiledSections, &TotalFailedToRemoveCompiledSections, &PackagesToCleanup, &ActorsToUnload, &SourceControlHelper]
206 Объявляет — const FGuid& ActorDescGuid = ActorDescInstance->GetGuid();
207 Если (CompiledSectionActorDescGuidsToKeep.Contains(ActorDescGuid))
210   Возвращает true
214 Если (const MeshPartition::FCompiledSectionActorDesc* CompiledSectionActorDesc = MeshPartition::FCompiledSectionActorDesc::GetFromActorDescInstance(*ActorDescInstance))
216   Если (CompiledSectionActorDesc->GetBuildInfo().BuildKey == BuildKey)
219     Возвращает true
224 Если (ActorDescInstance->GetActorNativeClass() == MeshPartition::ACompiledSection::StaticClass())
228   Объявляет — FWorldPartitionReference CompiledSectionActorRef(WorldPartition.Get(), ActorDescGuid);
229   Объявляет — MeshPartition::ACompiledSection* CompiledSection = CastChecked<MeshPartition::ACompiledSection>(ActorDescInstance->GetActor());
230   Если (CompiledSection != nullptr)
232     Объявляет — const MeshPartition::FCompiledSectionBuildInfo& BuildInfo = CompiledSection->GetBuildInfo();
233     Вызывает UE_LOGF(LogMegaMeshEditor, Display, "  Deleting compiled section %.6ls (BuildKey %.8ls, %d Modifiers, Hash %.8ls, BuildVariant %ls %.8ls", *ActorDescGuid.ToString(), *BuildInfo.BuildKey.ToString(), BuildInfo.BaseModifierPaths.Num(), *BuildInfo.ModifiersHash.ToString(), *BuildInfo.BuildVariantName.ToString(), *BuildInfo.BuildVariantHash.ToString() )
242     Вызывает check(BuildInfo.BuildKey != BuildKey)
249     Объявляет — const FString PackageFilename = SourceControlHelpers::PackageFilename(CompiledSection->GetPackage());
250     Объявляет — ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
251     Если (SCCProvider.IsEnabled())
253       Объявляет — FSourceControlStatePtr SCCState = SCCProvider.GetState(PackageFilename, EStateCacheUsage::ForceUpdate);
254       Если (SCCState.IsValid())
256         Если (SCCState->IsCheckedOutOther())
259           Вызывает UE_LOGF(LogMegaMeshEditor, Display, "  Skipping deletion of compiled section %.6ls: package '%ls' is exclusively checked out by another user (%ls).", *ActorDescGuid.ToString(), *PackageFilename, *SCCState->GetDisplayName().ToString())
262           Операция — TotalFailedToRemoveCompiledSections++
263           Возвращает true
270     Если (!SourceControlHelper.Delete(CompiledSection->GetPackage()))
272       Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "  Failed to delete compiled section %.6ls: source control could not open package '%ls' for delete.", *ActorDescGuid.ToString(), *CompiledSection->GetPackage()->GetName())
275       Операция — TotalFailedToRemoveCompiledSections++
276       Возвращает true
278     Вызывает PackagesToCleanup.Emplace(CompiledSection->GetPackage())
279     Вызывает ActorsToUnload.Add(CompiledSection)
280     Вызывает InWorld->DestroyActor(CompiledSection)
281     Операция — TotalRemovedCompiledSections++
287   Если (FWorldPartitionHelpers::ShouldCollectGarbage())
290     Вызывает ObjectTools::CleanupAfterSuccessfulDelete(PackagesToCleanup, true)
291     Вызывает PackagesToCleanup.Empty()
294     Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
295     Вызывает FWorldPartitionHelpers::DoCollectGarbage()
298     Вызывает UE::MeshPartition::EditorUtils::ValidateObjectsAreUnloaded(ActorsToUnload)
299     Вызывает ActorsToUnload.Empty()
303 Возвращает true
```

<a id="sym-264275"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 340 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartition(const AMeshPartition * InMeshPartition,const FGuid & BuildKey,MeshPartition::FModifierDescriptorCache & DescriptorCache,FSourceControlHelper & InSourceControlHelper)
```

AST · строки 340–510

```
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionMeshPartitionBuilder::BuildMeshPartition)
344 Объявляет — const FGuid& MeshPartitionGUID = InMeshPartition->GetActorGuid();
345 Если (!MeshPartitionGUID.IsValid())
347   Возвращает false
350 Объявляет — UWorld* World = InMeshPartition->GetWorld();
351 Вызывает check(World)
354 Объявляет — MeshPartition::FCompiledSectionBuildInfo BuildInfo;
355 Записывает в BuildInfo.BuildKey значение BuildKey
356 Записывает в BuildInfo.MegaMeshGUID значение MeshPartitionGUID
357 Записывает в BuildInfo.MegaMeshPath значение InMeshPartition
359 Объявляет — TSharedPtr<const MeshPartition::FCachedDescriptors> Descriptors = DescriptorCache.GetCachedDescriptors(InMeshPartition);
360 Если (!Descriptors.IsValid())
362   Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "Could not gather descriptors for the Mesh Partition '%ls'", *InMeshPartition->GetActorNameOrLabel())
363   Возвращает false
365 Объявляет — TArrayView<const FCompiledSectionDescriptor> OldCompiledSections = Descriptors->GetCompiledSections();
368 Объявляет — FWorldPartitionReference MeshPartitionActorRef(WorldPartition.Get(), MeshPartitionGUID);
369 Вызывает check(InMeshPartition == CastChecked<AMeshPartition>(MeshPartitionActorRef.GetActor()))
371 Объявляет — TNotNull<const UMeshPartitionDefinition*> MeshPartitionDefinition = WorldPartitionMeshPartitionBuilderLocals::ResolveDefinitionOrDefault(InMeshPartition);
372 Вызывает BuildInfo.SetMegaMeshDefinition(MeshPartitionDefinition)
374 Объявляет — TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> BuildVariants = MeshPartitionDefinition->GetCompiledSectionBuildVariants();
375 Вызывает check(BuildVariants.Num() > 0)
377 Объявляет — UMeshPartitionEditorComponent* MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(InMeshPartition->GetMeshPartitionComponent());
378 Вызывает check(MeshPartitionEditorComponent != nullptr)
380 Вызывает MeshPartitionEditorComponent->SetPreviewSectionBuildEnabled(false)
382 Объявляет — const FTransform& Transform = InMeshPartition->GetTransform();
384 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "-- %.6ls Build Mesh Partition %ls (%d Variants, %d Existing Compiled Sections", *MeshPartitionGUID.ToString(), *InMeshPartition->GetActorNameOrLabel(), BuildVariants.Num(), OldCompiledSections.Num())
388 Если (AMeshPartitionDataLayerContainer* Container = AMeshPartitionDataLayerContainer::GetOrCreate(World))
390   Объявляет — TArray<UPackage*> PackagesToSave;
391   Если (Container->UpdateDataLayersFromDefinition(MeshPartitionDefinition))
393     Вызывает PackagesToSave.Add(Container->GetPackage())
395   Если (Container->InitializeDataLayerInstancesWithWorld(MeshPartitionDefinition))
397     Вызывает PackagesToSave.Add(World->GetWorldDataLayers()->GetPackage())
400   Вызывает SavePackages(PackagesToSave, InSourceControlHelper)
404 Перебор — for (const MeshPartition::FCompiledSectionBuildVariant& BuildVariant : BuildVariants)
406   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT( *FString::Format(TEXT("UWorldPartitionMeshPartitionBuilder::BuildMeshPartitionVariant {0}"), {BuildVariant.Name.ToString()}))
410   Записывает в BuildInfo.BuildVariantName значение BuildVariant.Name
412   Объявляет — FDependencyHash DependencyHash;
413   Вызывает InMeshPartition->GatherDependencies(DependencyHash)
414   Вызывает BuildInfo.GetMegaMeshDefinition()->GatherDependencies(DependencyHash, BuildVariant.Name)
417   Объявляет — FGridSettings GridSettings;
419   Если (BuildVariant.bSplitSectionsToMatchWorldPartitionRuntimeGrid)
421     Записывает в GridSettings значение WorldPartitionHelpers::ResolveGridFromPipeline(BuildVariant, World)
422     Вызывает GridSettings.GatherDependencies(DependencyHash)
425   Записывает в BuildInfo.BuildVariantHash значение DependencyHash.GetDependentDataHash()
427   Вызывает UE_LOGF(LogMegaMeshEditor, Display, "-- %.6ls -- %ls Build Variant", *MeshPartitionGUID.ToString(), *BuildVariant.Name.ToString())
429   Объявляет — TArrayView<const MeshPartition::FModifierGroup> ModifierGroups = Descriptors->GetModifierGroups(BuildVariant);
431   Вызывает MeshPartitionEditorComponent->ResetGroupRegistry(ModifierGroups)
433   Объявляет — MeshPartition::FBuilderSettings Settings;
434   Записывает в Settings.BuildType значение MeshPartition::EBuildType::CompiledSection
435   Записывает в Settings.Transform значение Transform
436   Записывает в Settings.TypePriorities значение MeshPartitionDefinition->GetModifierTypePriorities()
437   Записывает в Settings.MaxSectionComplexity значение BuildVariant.MaxSectionComplexity
438   Записывает в Settings.bRecomputeNormals значение true
439   Записывает в Settings.bRecomputeTangents значение true
440   Записывает в Settings.TexcoordGenerationOptions значение FChannelCollectionUVLayoutOptions::GetFromDefinition(MeshPartitionDefinition)
442   Если (Settings.TexcoordGenerationOptions->UVLayoutMethod == EChannelCollectionUVLayoutMethod::FastBoxProject)
444     Записывает в Settings.TexcoordGenerationOptions->UVLayoutMethod значение EChannelCollectionUVLayoutMethod::ReferenceBoxProject
448   Объявляет — TIndirectArray<FModifierGroupTask> ModifierGroupTasks;
451   Перебор — for (const MeshPartition::FModifierGroup& ModifierGroup : ModifierGroups)
453     Вызывает BuildInfo.BaseModifierPaths.Empty()
454     Вызывает Algo::Transform(ModifierGroup.BaseDescs(), BuildInfo.BaseModifierPaths, [](const MeshPartition::FModifierDesc& BaseDescriptor) { return BaseDescriptor.ModifierPath; })
456     Объявляет — FModifierGroupTask* ModifierGroupTask = new FModifierGroupTask(ModifierGroup, Settings, BuildInfo, BuildVariant, MeshPartitionEditorComponent, *this, OldCompiledSections);
458     Записывает в ModifierGroupTask->GridSettings значение GridSettings
459     Вызывает ModifierGroupTasks.Add(ModifierGroupTask)
460     Записывает в ModifierGroupTask->State значение ETaskState::Ready
463   Вызывает ExecuteModifierGroupTasks(ModifierGroupTasks, World, InMeshPartition, InSourceControlHelper)
465   Объявляет — int32 BuiltCompiledSections = 0;
466   Объявляет — int32 FailedCompiledSections = 0;
467   Объявляет — int32 ReusedCompiledSections = 0;
468   Перебор — for (FModifierGroupTask& ModifierGroupTask : ModifierGroupTasks)
470     Выбор ветви — switch (ModifierGroupTask.Result)
472       Ветка ETaskResult::BuildSuccess
473         Операция — BuiltCompiledSections++
474         Выходит из ближайшего цикла или switch — break;
475       Ветка ETaskResult::ReuseExisting
476         Операция — ReusedCompiledSections++
477         Вызывает check(!ModifierGroupTask.ReuseCompiledSectionActorDescGuids.IsEmpty())
479         Перебор — for (const FGuid& Guid : ModifierGroupTask.ReuseCompiledSectionActorDescGuids)
481           Вызывает CompiledSectionActorDescGuidsToKeep.Add(Guid)
483         Выходит из ближайшего цикла или switch — break;
484       Ветка default
485         Операция — FailedCompiledSections++
486         Выходит из ближайшего цикла или switch — break;
491   Вызывает ModifierGroupTasks.Empty()
492   Вызывает MeshPartitionEditorComponent->ResetGroupRegistry()
494   Вызывает UE_LOGF(LogMegaMeshEditor, Display, "-- %.6ls -- %ls Finish Variant (Built %d, Reused %d, Failed %d Compiled Sections)", *MeshPartitionGUID.ToString(), *BuildVariant.Name.ToString(), BuiltCompiledSections, ReusedCompiledSections, FailedCompiledSections)
499   Обновляет TotalBuiltCompiledSections операцией += с BuiltCompiledSections
500   Обновляет TotalReusedCompiledSections операцией += с ReusedCompiledSections
501   Обновляет TotalFailedCompiledSections операцией += с FailedCompiledSections
504   Вызывает FWorldPartitionHelpers::FakeEngineTick(World)
505   Вызывает FWorldPartitionHelpers::DoCollectGarbage()
508 Вызывает UE_LOGF(LogMegaMeshEditor, Display, "-- %.6ls -- Finished Mesh Partition Build (%ls)", *MeshPartitionGUID.ToString(), *InMeshPartition->GetActorNameOrLabel())
509 Возвращает true
```

<a id="sym-264276"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartition::__anonc65561510402

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 454 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartition::__anonc65561510402(const MeshPartition::FModifierDesc& BaseDescriptor)
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — []
454 Возвращает BaseDescriptor.ModifierPath
```

<a id="sym-264277"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::CanBuildMeshPartitions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 512 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::CanBuildMeshPartitions(const UWorld * InWorld,FName InBuildOption)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 512–515

```
514 Возвращает true
```

<a id="sym-264278"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartitions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 517 · function

```
EEditorBuildResult UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartitions(UWorld * InWorld,EMeshPartitionReuseMode ReuseMode)
```

AST · строки 517–649

```
519 Вызывает check(InWorld)
522 Если (!InWorld->IsPartitionedWorld(InWorld))
524   Объявляет — const static FText MessageTitle = FText::FromString("Level is not using World Partition");
525   Объявляет — FString MessageString = FString::Printf(TEXT("The Mesh Partition Builder requires World Partition to be enabled. Conversion to World Partition is available via \"Tools > Convert Level...\"."));
526   Объявляет — FText MessageText = FText::FromString(MessageString);
527   Вызывает FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::Ok, EAppReturnType::Ok, MessageText, MessageTitle)
528   Возвращает EEditorBuildResult::Skipped
532 Цикл — for (TActorIterator<AMeshPartition> MeshPartitionIterator(InWorld); MeshPartitionIterator; ++MeshPartitionIterator)
534   Объявляет — const AMeshPartition* MeshPartition = *MeshPartitionIterator;
535   Вызывает check(MeshPartition != nullptr)
537   Объявляет — const UMeshPartitionDefinition* MeshPartitionDefinition = MeshPartition->GetMeshPartitionDefinition();
538   Если (MeshPartitionDefinition == nullptr)
540     Объявляет — const static FText MessageTitle = FText::FromString("No Mesh Partition Definition provided");
541     Объявляет — FString MessageString = FString::Printf(TEXT("No Mesh Partition Definition provided for '%s'. Build using default settings?"), *MeshPartition->GetActorNameOrLabel());
542     Объявляет — FText MessageText = FText::FromString(MessageString);
543     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::OkCancel, EAppReturnType::Ok, MessageText, MessageTitle);
544     Если (Result == EAppReturnType::Cancel)
546       Возвращает EEditorBuildResult::Skipped
549   Иначе
551     Объявляет — TConstArrayView<MeshPartition::FCompiledSectionBuildVariant> BuildVariants = MeshPartitionDefinition->GetCompiledSectionBuildVariants();
552     Вызывает check(BuildVariants.Num() > 0)
556 Объявляет — const FString& PackageToReloadOnSuccess = GetNameSafe(InWorld->GetPackage());
559 Объявляет — const FString ProjectPath = FPaths::IsProjectFilePathSet() ? FPaths::GetProjectFilePath() : FApp::GetProjectName();
561 Объявляет — const ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
563 Объявляет — FString ReuseModeString = UEnum::GetValueAsString(ReuseMode);
564 Записывает в ReuseModeString значение ReuseModeString.RightChop(ReuseModeString.Find("::") + 2)
566 Объявляет — const FString LogFileName = TEXT("WPMeshPartitionBuilderLog.txt");
567 Объявляет — const FString LogFileArg = TEXT("-log=") + LogFileName;
569 Объявляет — const FString Arguments = FString::Printf(TEXT("\"%s\" -run=WorldPartitionBuilderCommandlet %s %s -ReuseMode=%s %s -SCCProvider=%s%s"), *ProjectPath, *PackageToReloadOnSuccess, TEXT("-AllowCommandletRendering -Builder=WorldPartitionMeshPartitionBuilder"), *ReuseModeString, *LogFileArg, *SCCProvider.GetName().ToString(), CVarMeshPartitionMeshBuildCommandWaitForDebugger->GetBool() ? TEXT(" -waitforattach") : TEXT(""));
578 Объявляет — FString FullLogPath = FPaths::ProjectLogDir() + LogFileName;
579 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
580 Объявляет — FDateTime LastCreationTime;
581 Объявляет — int64 LastReadPos = 0;
583 Объявляет — const FFileStatData FileStat = PlatformFile.GetStatData(*FullLogPath);
584 Записывает в LastCreationTime значение (FileStat.bIsValid) ? FileStat.CreationTime : FDateTime()
585 Записывает в LastReadPos значение (FileStat.bIsValid) ? FileStat.FileSize : 0
588 Объявляет — const FRegexPattern LogProgressPattern(TEXT("Display:\\s\\[([0-9]+)\\s\\/\\s([0-9]+)\\]\\s(.+)?(?=\\.{3})"));
590 Объявляет — auto OnProcRunningTick = [&FullLogPath, &LastCreationTime, &LastReadPos, &LogProgressPattern, &PlatformFile](FScopedSlowTask& SlowTask) { const FFileStatData FileStat = PlatformFile.GetStatData(*FullLogPath); if (!FileStat.bIsValid) { return; } const bool bLogRotated = (FileStat.CreationTime > LastCreationTime) || (FileStat.FileSize < LastReadPos); if (bLogRotated) { LastCreationTime = FileStat.CreationTime; LastReadPos = 0; } if (FileStat.FileSize > LastReadPos) { TUniquePtr<FArchive> LogReader(IFileManager::Get().CreateFileReader(*FullLogPath, FILEREAD_AllowWrite)); if (LogReader != nullptr) { // Cap the read to avoid int64->int32 narrowing on TArray size. We only need recent // progress lines, so reading the tail of the log is sufficient. constexpr int64 MaxReadSize = 64 * 1024 * 1024; // 64 MB const int64 BytesAvailable = FileStat.FileSize - LastReadPos; const int64 ReadStart = (BytesAvailable > MaxReadSize) ? (FileStat.FileSize - MaxReadSize) : LastReadPos; const int32 BytesToRead = static_cast<int32>(FMath::Min(BytesAvailable, MaxReadSize)); TArray<uint8> Buffer; LogReader->Seek(ReadStart); Buffer.SetNumUninitialized(BytesToRead); LogReader->Serialize(Buffer.GetData(), Buffer.Num()); FString LogString = FString(Buffer.Num(), StringCast<TCHAR>(reinterpret_cast<const char*>(Buffer.GetData()), Buffer.Num()).Get()); FRegexMatcher Regex(LogProgressPattern, LogString); while (Regex.FindNext()) { // Update slow task progress & message SlowTask.CompletedWork = FCString::Atoi(*Regex.GetCaptureGroup(1)); SlowTask.TotalAmountOfWork = FCString::Atoi(*Regex.GetCaptureGroup(2)); SlowTask.DefaultMessage = FText::FromString(Regex.GetCaptureGroup(3)); } LastReadPos = FileStat.FileSize; } } };
642 Объявляет — const bool bSuccess = FEditorBuildUtils::RunWorldPartitionBuilder(PackageToReloadOnSuccess, LOCTEXT("WorldPartitionBuildMeshPartitionProgress", "Building Mesh Partition..."), LOCTEXT("WorldPartitionBuildMeshPartitionCancelled", "Building Mesh Partition cancelled!"), LOCTEXT("WorldPartitionBuildMeshPartitionFailed", "Errors occured during the build process, please refer to the logs ('WPMeshPartitionBuilderLog.txt')."), Arguments, OnProcRunningTick);
648 Возвращает bSuccess ? EEditorBuildResult::Success : EEditorBuildResult::Skipped
```

<a id="sym-264279"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartitions::__anonc65561510502

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 591 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::BuildMeshPartitions::__anonc65561510502(FScopedSlowTask& SlowTask)
```

Лямбда AST · строки 591–640

```
590 Захват лямбды — [&FullLogPath, &LastCreationTime, &LastReadPos, &LogProgressPattern, &PlatformFile]
592 Объявляет — const FFileStatData FileStat = PlatformFile.GetStatData(*FullLogPath);
594 Если (!FileStat.bIsValid)
596   Завершает вызов без значения
599 Объявляет — const bool bLogRotated = (FileStat.CreationTime > LastCreationTime) || (FileStat.FileSize < LastReadPos);
601 Если (bLogRotated)
603   Записывает в LastCreationTime значение FileStat.CreationTime
604   Записывает в LastReadPos значение 0
607 Если (FileStat.FileSize > LastReadPos)
609   Объявляет — TUniquePtr<FArchive> LogReader(IFileManager::Get().CreateFileReader(*FullLogPath, FILEREAD_AllowWrite));
611   Если (LogReader != nullptr)
615     Объявляет — constexpr int64 MaxReadSize = 64 * 1024 * 1024;
616     Объявляет — const int64 BytesAvailable = FileStat.FileSize - LastReadPos;
617     Объявляет — const int64 ReadStart = (BytesAvailable > MaxReadSize) ? (FileStat.FileSize - MaxReadSize) : LastReadPos;
618     Объявляет — const int32 BytesToRead = static_cast<int32>(FMath::Min(BytesAvailable, MaxReadSize));
620     Объявляет — TArray<uint8> Buffer;
622     Вызывает LogReader->Seek(ReadStart)
623     Вызывает Buffer.SetNumUninitialized(BytesToRead)
624     Вызывает LogReader->Serialize(Buffer.GetData(), Buffer.Num())
626     Объявляет — FString LogString = FString(Buffer.Num(), StringCast<TCHAR>(reinterpret_cast<const char*>(Buffer.GetData()), Buffer.Num()).Get());
627     Объявляет — FRegexMatcher Regex(LogProgressPattern, LogString);
629     Цикл с условием — while (Regex.FindNext())
632       Записывает в SlowTask.CompletedWork значение FCString::Atoi(*Regex.GetCaptureGroup(1))
633       Записывает в SlowTask.TotalAmountOfWork значение FCString::Atoi(*Regex.GetCaptureGroup(2))
634       Записывает в SlowTask.DefaultMessage значение FText::FromString(Regex.GetCaptureGroup(3))
637     Записывает в LastReadPos значение FileStat.FileSize
```

<a id="sym-264280"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 651 · function

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes(FModifierGroupTask & InOutTask,IAssetRegistry & AssetRegistry)
```

AST · строки 651–689

```
653 Объявляет — using namespace EditorUtils;
654 Объявляет — FDependencyContext DependencyContext;
657 Если (const UMeshPartitionDefinition* MeshPartitionDefinition = InOutTask.BuildInfo.GetMegaMeshDefinition())
659   Вызывает DependencyContext.AddPackageDependency(MeshPartitionDefinition)
660   Вызывает DependencyContext.AddClassDependency(MeshPartitionDefinition->GetClass())
661   Вызывает MeshPartitionDefinition->GatherDependencies(DependencyContext, InOutTask.BuildVariant.Name)
665 Вызывает InOutTask.ModifierGroup.ForAllModifiers([&DependencyContext](MeshPartition::UModifierComponent* Modifier) { if (ensure(Modifier != nullptr)) { DependencyContext.AddPackageDependency(Modifier); DependencyContext.AddClassDependency(Modifier->GetClass()); Modifier->GatherDependencies(DependencyContext); } return true; })
678 Записывает в InOutTask.BuildInfo.PackageDependencies значение DependencyContext.GetPackageDependencies(AssetRegistry)
679 Записывает в InOutTask.BuildInfo.PackageHash значение ComputePackageHash(AssetRegistry, InOutTask.BuildInfo.PackageDependencies, &InOutTask.BuildInfo.PackageChecksums)
682 Объявляет — TArray<const UClass*> Classes = DependencyContext.GetClassDependencies();
683 Вызывает Algo::Transform(Classes, InOutTask.BuildInfo.ClassDependencies, [](const UClass* Class) { FSoftClassPath Path(Class); return FName(Path.ToString()); })
688 Записывает в InOutTask.BuildInfo.ClassHash значение ComputeClassHash(Classes, &InOutTask.BuildInfo.ClassChecksums)
```

<a id="sym-264281"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes::__anonc65561510602

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 666 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes::__anonc65561510602(MeshPartition::UModifierComponent* Modifier)
```

Лямбда AST · строки 666–675

```
665 Захват лямбды — [&DependencyContext]
667 Если (ensure(Modifier != nullptr))
669   Вызывает DependencyContext.AddPackageDependency(Modifier)
670   Вызывает DependencyContext.AddClassDependency(Modifier->GetClass())
671   Вызывает Modifier->GatherDependencies(DependencyContext)
674 Возвращает true
```

<a id="sym-264282"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes::__anonc65561510702

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 684 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::GatherDependenciesAndComputeHashes::__anonc65561510702(const UClass* Class)
```

Лямбда AST · строки 684–687

```
683 Захват лямбды — []
685 Объявляет — FSoftClassPath Path(Class);
686 Возвращает FName(Path.ToString())
```

<a id="sym-264283"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 691 · function

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks(TIndirectArray<FModifierGroupTask> & ModifierGroupTasks,UWorld * InWorld,const AMeshPartition * InMeshPartition,FSourceControlHelper & InSourceControlHelper)
```

AST · строки 691–964

```
693 Объявляет — using namespace EditorUtils;
695 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
696 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
698 Если ((ReuseMode == EMeshPartitionReuseMode::ByPackageHash) || (ReuseMode == EMeshPartitionReuseMode::ValidateHashes))
702   Вызывает AssetRegistry.WaitForCompletion()
705 Объявляет — bool AllTaskCompleted = false;
706 Объявляет — int32 SectionsBuilt = 0;
707 Объявляет — int32 SectionsReused = 0;
708 Объявляет — bool bUpdateLog = false;
710 Объявляет — auto GetTotalSectionNumber = [&]() { return TotalBuiltCompiledSections + TotalFailedCompiledSections + TotalReusedCompiledSections + SectionsBuilt + SectionsReused; };
715 Объявляет — int NumTasksInFlight = 0;
717 Цикл с условием — while (!AllTaskCompleted)
719   Записывает в AllTaskCompleted значение true
721   Перебор — for (FModifierGroupTask& Task : ModifierGroupTasks)
723     Выбор ветви — switch (Task.State)
725       Ветка ETaskState::Ready
726         Если (NumTasksInFlight < MaxTasksInFlight && !FWorldPartitionHelpers::HasExceededMaxMemory())
728           Вызывает Task.ReuseCompiledSectionActorDescGuids.Empty()
731           Записывает в Task.BuildInfo.ModifierSetHash значение Task.ModifierGroup.ComputeModifierSetHash()
734           Если ((ReuseMode == EMeshPartitionReuseMode::ByPackageHash) || (ReuseMode == EMeshPartitionReuseMode::ValidateHashes))
736             Записывает в Task.ReuseCompiledSectionActorDescGuids значение FindMatchingCompiledSectionsFromPackageHashes(Task.OldCompiledSectionDescriptors, Task.BuildInfo, AssetRegistry)
740           Если (Task.ReuseCompiledSectionActorDescGuids.IsEmpty() || (ReuseMode == EMeshPartitionReuseMode::ValidateHashes))
743             Вызывает LoadActors(InMeshPartition, Task)
744             Записывает в Task.State значение ETaskState::ActorLoaded
747             Записывает в Task.BuildInfo.ModifiersHash значение Task.ModifierGroup.UpdateAndComputeModifierGroupHash()
749             Если (ReuseMode == EMeshPartitionReuseMode::ByModifierHash)
751               Записывает в Task.ReuseCompiledSectionActorDescGuids значение FindMatchingCompiledSectionsFromModifierHash(Task.OldCompiledSectionDescriptors, Task.BuildInfo)
753             Иначе
753               Если (ReuseMode == EMeshPartitionReuseMode::ValidateHashes)
755                 Объявляет — TArray<FGuid> ModifierHashReuseGuids = FindMatchingCompiledSectionsFromModifierHash(Task.OldCompiledSectionDescriptors, Task.BuildInfo);
761                 Вызывает Task.ReuseCompiledSectionActorDescGuids.Sort()
762                 Вызывает ModifierHashReuseGuids.Sort()
765                 Если (!Task.ReuseCompiledSectionActorDescGuids.IsEmpty())
768                   Вызывает check(Task.ReuseCompiledSectionActorDescGuids == ModifierHashReuseGuids)
772                 Если (ModifierHashReuseGuids.IsEmpty())
775                   Вызывает check(Task.ReuseCompiledSectionActorDescGuids.Num() == 0)
783           Если (!Task.ReuseCompiledSectionActorDescGuids.IsEmpty() && Task.GridSettings.IsGridSplit())
785             Объявляет — int32 TotalStructuralMatches = 0;
787             Перебор — for (const FCompiledSectionDescriptor& Desc : Task.OldCompiledSectionDescriptors)
789               Если (Desc.Info.TargetsSameCompiledSectionAs(Task.BuildInfo) && Desc.Info.BuildVariantHash == Task.BuildInfo.BuildVariantHash && Desc.Info.ModifierSetHash == Task.BuildInfo.ModifierSetHash)
793                 Операция — TotalStructuralMatches++
797             Если (Task.ReuseCompiledSectionActorDescGuids.Num() < TotalStructuralMatches)
799               Вызывает UE_LOGF(LogMegaMeshEditor, Warning, "Grid-split reuse: only %d of %d cells have up-to-date hashes, forcing rebuild", Task.ReuseCompiledSectionActorDescGuids.Num(), TotalStructuralMatches)
801               Вызывает Task.ReuseCompiledSectionActorDescGuids.Empty()
805           Если (!Task.ReuseCompiledSectionActorDescGuids.IsEmpty())
807             Записывает в Task.Result значение ETaskResult::ReuseExisting
808             Записывает в Task.State значение ETaskState::Completed
809             Операция — SectionsReused++
810             Записывает в bUpdateLog значение true
812             Вызывает WorldPartitionMeshPartitionBuilderLocals::LogBuildProgress(GetTotalSectionNumber(), TotalNumberOfSectionsToBuild)
814           Иначе
817             Вызывает GatherDependenciesAndComputeHashes(Task, AssetRegistry)
820             Вызывает Task.ModifierGroup.SetBuildType(MeshPartition::EBuildType::CompiledSection)
821             Вызывает Task.ModifierGroup.ProgressToState(MeshPartition::FModifierGroup::EState::BackgroundOpsCreated)
823             Записывает в Task.ModifierTaskGraph значение MakeShared<MeshPartition::FModifierTaskGraph>()
825             Записывает в Task.State значение ETaskState::LaunchedProcessModifierTask
827             Объявляет — Tasks::FTask ProcessModifiersTask = Tasks::Launch(TEXT("UWorldPartitionMeshPartitionBuilder_ProcessModifiersTask"), [&Task, Group = Task.ModifierGroup.CreateAsyncBuildGroup()]() mutable { TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionMeshPartitionBuilder::ProcessModifiersTask); Tasks::FTask ProcessComplete = BuildHelpers::ProcessModifierGroup(Task.BuilderSettings, Group, Task.ModifierTaskGraph); Tasks::AddNested(ProcessComplete); } );
838             Объявляет — Tasks::TTask<MeshPartition::FMeshData> GenerateUVLayoutTask = Tasks::Launch(TEXT("UWorldPartitionMeshPartitionMeshBuilder_GenerateUVLayoutTask"), [&Task] { MeshPartition::FMeshData MeshData = MoveTemp(Task.ModifierTaskGraph->GetResultMesh()); if (Task.BuilderSettings.TexcoordGenerationOptions.IsSet()) { MeshPartition::FChannelTextureRenderer::CreateSectionUVLayout(MeshData, Task.BuilderSettings.TexcoordGenerationOptions.GetValue()); } return MoveTemp(MeshData); }, Tasks::Prerequisites(ProcessModifiersTask) );
852             Записывает в Task.ProcessModifierTask значение Tasks::Launch(TEXT("UWorldPartitionMeshPartitionMeshBuilder_FinishProcessModifiersTask"), [&Task, GenerateUVLayoutTask]() mutable { MeshPartition::FMeshData MeshData = MoveTemp(GenerateUVLayoutTask.GetResult()); Task.State = ETaskState::ModifiersProcessed; return MoveTemp(MeshData); }, Tasks::Prerequisites(GenerateUVLayoutTask) )
863             Операция — ++NumTasksInFlight
866         Выходит из ближайшего цикла или switch — break;
868       Ветка ETaskState::ModifiersProcessed
870         Объявляет — MeshPartition::FMeshData& FullMesh = Task.ProcessModifierTask.GetResult();
871         Объявляет — FPrepareCompiledSectionsParams CompiledSectionsParams {.FullMesh = FullMesh, .GridSettings = Task.GridSettings};
873         Записывает в Task.CompiledSections значение Task.MeshPartitionEditorComponent->PrepareCompiledSections(Task.BuildInfo, Task.BuildVariant, CompiledSectionsParams)
875         Если (Task.CompiledSections.IsEmpty())
877           Вызывает UE_LOGF(LogMegaMeshEditor, Error, "PrepareCompiledSections produced no sections for modifier group. Skipping.")
878           Записывает в Task.Result значение ETaskResult::BuildFail
879           Записывает в Task.State значение ETaskState::Completed
880           Операция — NumTasksInFlight--
881           Выходит из ближайшего цикла или switch — break;
884         Объявляет — TArray<TWeakObjectPtr<MeshPartition::UModifierComponent>> ModifierPtrs = Task.ModifierGroup.AllResolvedModifierPtrs();
885         Объявляет — TArray<MeshPartition::FTransformerUnit> InitialUnits;
886         Вызывает InitialUnits.Reserve(Task.CompiledSections.Num())
888         Цикл — for (int32 CompiledSectionIndex = 0; CompiledSectionIndex < Task.CompiledSections.Num(); ++CompiledSectionIndex)
890           Объявляет — MeshPartition::ACompiledSection* Section = Task.CompiledSections[CompiledSectionIndex];
891           Объявляет — MeshPartition::FMeshData* CellMeshPtr = CompiledSectionsParams.OutCellMeshes.Find(Section->GetBuildInfo().GridCellCoord);
892           Объявляет — MeshPartition::FMeshData& SectionMesh = CellMeshPtr ? *CellMeshPtr : FullMesh;
894           Вызывает Task.MeshPartitionEditorComponent->BuildMegaMeshCompiledSectionTextures(Section, Task.ModifierGroup, SectionMesh)
895           Вызывает Task.MeshPartitionEditorComponent->PostBuildSectionMesh(Section, SectionMesh, ModifierPtrs)
897           Вызывает InitialUnits.Add(MeshPartition::MakeTransformerUnit(Section, MakeShared<const MeshPartition::FMeshData>(MoveTemp(SectionMesh))))
900         Объявляет — MeshPartition::UMeshPartitionDefinition* Definition = Task.MeshPartitionEditorComponent->GetMegaMeshDefinition();
901         Записывает в Task.TransformerContext значение Task.MeshPartitionEditorComponent->LaunchTransformers(MoveTemp(InitialUnits), Definition, Task.BuildVariant)
904         Если (Task.TransformerContext.IsValid())
906           Записывает в Task.State значение ETaskState::TransformersLaunched
908         Иначе
910           Записывает в Task.State значение ETaskState::TransformersExecuted
913         Выходит из ближайшего цикла или switch — break;
915       Ветка ETaskState::TransformersLaunched
916         Если (Task.TransformerContext->JoinTask.IsValid() && Task.TransformerContext->JoinTask.IsCompleted())
918           Записывает в Task.State значение ETaskState::TransformersExecuted
921         Выходит из ближайшего цикла или switch — break;
923       Ветка ETaskState::TransformersExecuted
925         Объявляет — TArray<TWeakObjectPtr<MeshPartition::UModifierComponent>> ModifierPtrs = Task.ModifierGroup.AllResolvedModifierPtrs();
927         Перебор — for (MeshPartition::ACompiledSection* CellSection : Task.CompiledSections)
929           Вызывает Task.ModifiedPackages.Emplace(CellSection->GetPackage())
930           Вызывает Task.MeshPartitionEditorComponent->PostProcessSection(CellSection, ModifierPtrs)
931           Вызывает AssignSectionToPlatformDataLayers(CellSection)
936         Вызывает SaveAndCollectGarbage(InWorld, InSourceControlHelper, Task)
937         Записывает в Task.Result значение ETaskResult::BuildSuccess
938         Записывает в Task.State значение ETaskState::Completed
939         Операция — SectionsBuilt++
940         Записывает в bUpdateLog значение true
941         Операция — NumTasksInFlight--
943         Объявляет — int32 TotalSectionNumber = TotalBuiltCompiledSections + TotalFailedCompiledSections + TotalReusedCompiledSections + SectionsBuilt + SectionsReused;
944         Вызывает WorldPartitionMeshPartitionBuilderLocals::LogBuildProgress(GetTotalSectionNumber(), TotalNumberOfSectionsToBuild)
946         Выходит из ближайшего цикла или switch — break;
949     Если (Task.State != ETaskState::Completed)
951       Записывает в AllTaskCompleted значение false
955   Если (bUpdateLog)
957     Записывает в bUpdateLog значение false
958     Вызывает UE_LOGF(LogMegaMeshEditor, Log, "Sections: %d built, %d reused out of %d total", SectionsBuilt, SectionsReused, ModifierGroupTasks.Num())
962   Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
```

<a id="sym-264284"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510802

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 711 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510802()
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [&]
712 Возвращает TotalBuiltCompiledSections + TotalFailedCompiledSections + TotalReusedCompiledSections + SectionsBuilt + SectionsReused
```

<a id="sym-264285"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510902

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 829 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510902()
```

Лямбда AST · строки 829–835

```
828 Захват лямбды — [&Task, Group = Task.ModifierGroup.CreateAsyncBuildGroup()]
830 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionMeshPartitionBuilder::ProcessModifiersTask)
832 Объявляет — Tasks::FTask ProcessComplete = BuildHelpers::ProcessModifierGroup(Task.BuilderSettings, Group, Task.ModifierTaskGraph);
834 Вызывает Tasks::AddNested(ProcessComplete)
```

<a id="sym-264286"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510a02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 840 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510a02
```

Лямбда AST · строки 840–848

```
839 Захват лямбды — [&Task]
841 Объявляет — MeshPartition::FMeshData MeshData = MoveTemp(Task.ModifierTaskGraph->GetResultMesh());
843 Если (Task.BuilderSettings.TexcoordGenerationOptions.IsSet())
845   Вызывает MeshPartition::FChannelTextureRenderer::CreateSectionUVLayout(MeshData, Task.BuilderSettings.TexcoordGenerationOptions.GetValue())
847 Возвращает MoveTemp(MeshData)
```

<a id="sym-264287"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510b02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 854 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::ExecuteModifierGroupTasks::__anonc65561510b02()
```

Лямбда AST · строки 854–859

```
853 Захват лямбды — [&Task, GenerateUVLayoutTask]
855 Объявляет — MeshPartition::FMeshData MeshData = MoveTemp(GenerateUVLayoutTask.GetResult());
857 Записывает в Task.State значение ETaskState::ModifiersProcessed
858 Возвращает MoveTemp(MeshData)
```

<a id="sym-264288"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 966 · function

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors(const AMeshPartition * InMeshPartition,FModifierGroupTask & InModifierGroupTask)
```

AST · строки 966–993

```
968 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionMeshPartitionBuilder::LoadActors)
970 Если (InMeshPartition == nullptr)
972   Завершает вызов без значения
975 Объявляет — UMeshPartitionEditorComponent* MeshPartitionEditorComponent = Cast<UMeshPartitionEditorComponent>(InMeshPartition->GetMeshPartitionComponent());
976 Если (MeshPartitionEditorComponent == nullptr)
978   Завершает вызов без значения
981 Объявляет — auto OnActorLoaded = [this, &InModifierGroupTask](AActor* Actor, bool bIsInLevelInstance) { InModifierGroupTask.ModifierOwners.Emplace(Actor); };
987 Объявляет — auto OnModifierLoaded = [this, MeshPartitionEditorComponent, &InModifierGroupTask](MeshPartition::UModifierComponent* Modifier, bool bIsInLevelInstance) { MeshPartitionEditorComponent->OnModifierLoaded(Modifier); };
992 Вызывает WorldPartitionHelpers::LoadAllRelevantMegaMeshActors(InModifierGroupTask.ModifierGroup, InMeshPartition, InModifierGroupTask.ActorRefs, OnActorLoaded, OnModifierLoaded)
```

<a id="sym-264289"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors::__anonc65561510c02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 982 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors::__anonc65561510c02(AActor* Actor, bool bIsInLevelInstance)
```

Лямбда AST · строки 982–984

```
981 Захват лямбды — [this, &InModifierGroupTask]
983 Вызывает InModifierGroupTask.ModifierOwners.Emplace(Actor)
```

<a id="sym-264290"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors::__anonc65561510d02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 988 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::LoadActors::__anonc65561510d02(MeshPartition::UModifierComponent* Modifier, bool bIsInLevelInstance)
```

Лямбда AST · строки 988–990

```
987 Захват лямбды — [this, MeshPartitionEditorComponent, &InModifierGroupTask]
989 Вызывает MeshPartitionEditorComponent->OnModifierLoaded(Modifier)
```

<a id="sym-264291"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::AssignSectionToPlatformDataLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 995 · function

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::AssignSectionToPlatformDataLayers(MeshPartition::ACompiledSection * InCompiledSection) const
```

AST · строки 995–1011

```
997 Объявляет — const UWorld* World = InCompiledSection->GetWorld();
998 Если (AMeshPartitionDataLayerContainer* Container = AMeshPartitionDataLayerContainer::Get(World))
1000   Если (TObjectPtr<UDataLayerAsset> DataLayer = Container->FindVariantDataLayer(InCompiledSection->GetParentMegaMesh()->GetMeshPartitionDefinition(), InCompiledSection->GetBuildInfo().BuildVariantName); ensure(DataLayer))
1002     Если (UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(World); ensure(DataLayerManager))
1004       Если (const UDataLayerInstance* Instance = DataLayerManager->GetDataLayerInstance(DataLayer); ensure(Instance))
1006         Вызывает Instance->AddActor(InCompiledSection)
```

<a id="sym-264292"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SavePackages

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 1013 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SavePackages(const TArray<UPackage * > & PackagesToSave,FSourceControlHelper & InSourceControlHelper)
```

AST · строки 1013–1025

```
1017 Если (!InSourceControlHelper.Save(PackagesToSave))
1019   Объявляет — TArray<FString> PackageNames;
1020   Вызывает Algo::Transform(PackagesToSave, PackageNames, [](const UPackage* Package) { return Package->GetName(); })
1021   Вызывает UE_LOGF(LogMegaMeshEditor, Error, "Error saving packages: %ls.", *FString::Join(PackageNames, TEXT(", ")))
1022   Возвращает false
1024 Возвращает true
```

<a id="sym-264293"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SavePackages::__anonc65561510e02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 1020 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SavePackages::__anonc65561510e02(const UPackage* Package)
```

Лямбда AST · строки 1020–1020

```
1020 Захват лямбды — []
1020 Возвращает Package->GetName()
```

<a id="sym-264294"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 1027 · function

```
void UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage(UWorld * InWorld,FSourceControlHelper & InSourceControlHelper,FModifierGroupTask & InModifierGroupTask)
```

AST · строки 1027–1071

```
1029 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage)
1031 Объявляет — TArray<UObject*> ObjectsToFinish;
1033 Перебор — for (MeshPartition::ACompiledSection* Section : InModifierGroupTask.CompiledSections)
1035   Вызывает ForEachObjectWithOuter(Section, [&ObjectsToFinish](UObject* Object) { if (const IInterface_AsyncCompilation* AsyncCompilationIF = Cast<IInterface_AsyncCompilation>(Object)) { ObjectsToFinish.Emplace(Object); } return true; })
1046 Если (!ObjectsToFinish.IsEmpty())
1048   Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects(ObjectsToFinish)
1051 Если (!InModifierGroupTask.ModifiedPackages.IsEmpty())
1053   Вызывает SavePackages(InModifierGroupTask.ModifiedPackages, InSourceControlHelper)
1057 Перебор — for (MeshPartition::ACompiledSection* Section : InModifierGroupTask.CompiledSections)
1059   Вызывает InWorld->DestroyActor(Section)
1063 Вызывает InModifierGroupTask.CompiledSections.Reset()
1064 Вызывает InModifierGroupTask.ModifiedPackages.Empty()
1065 Вызывает InModifierGroupTask.ModifierOwners.Empty()
1066 Вызывает InModifierGroupTask.ActorRefs.Empty()
1069 Вызывает FWorldPartitionHelpers::FakeEngineTick(InWorld)
1070 Вызывает FWorldPartitionHelpers::DoCollectGarbage()
```

<a id="sym-264295"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage::__anonc65561510f02

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 1036 · function

```
UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SaveAndCollectGarbage::__anonc65561510f02(UObject* Object)
```

Лямбда AST · строки 1036–1043

```
1035 Захват лямбды — [&ObjectsToFinish]
1037 Если (const IInterface_AsyncCompilation* AsyncCompilationIF = Cast<IInterface_AsyncCompilation>(Object))
1039   Вызывает ObjectsToFinish.Emplace(Object)
1042 Возвращает true
```

<a id="sym-264296"></a>

## UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SubmitToSourceControl

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Private/WorldPartitionMeshPartitionBuilder.cpp, строка 1073 · function

```
bool UE::MeshPartition::UWorldPartitionMeshPartitionBuilder::SubmitToSourceControl(UWorld * InWorld)
```

AST · строки 1073–1080

```
1076 Вызывает UPackage::WaitForAsyncFileWrites()
1078 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Rebuilt Mesh Partition Compiled Sections for %s"), *InWorld->GetPackage()->GetName());
1079 Возвращает OnFilesModified(ModifiedFiles.GetAllFiles(), ChangeDescription)
```

<a id="sym-264297"></a>

## UE::MeshPartition::FPerModifierBuildPerfStats::AddInstanceStat

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionBuildPerfStats.h, строка 15 · function

```
void UE::MeshPartition::FPerModifierBuildPerfStats::AddInstanceStat(double InInstanceExecTime)
```

AST · строки 15–21

```
17 Обновляет InstanceCount операцией += с 1
18 Обновляет TotalExecutionTime операцией += с InInstanceExecTime
19 Записывает в MinInstanceExecutionTime значение FMath::Min(MinInstanceExecutionTime, InInstanceExecTime)
20 Записывает в MaxInstanceExecutionTime значение FMath::Max(MaxInstanceExecutionTime, InInstanceExecTime)
```

<a id="sym-264298"></a>

## UE::MeshPartition::FChannelCollectionUVLayoutOptions::GetDefaults

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 58 · prototype

```
FChannelCollectionUVLayoutOptions UE::MeshPartition::FChannelCollectionUVLayoutOptions::GetDefaults()
```

[Разбор связанной реализации](symbols-0263.md#sym-262088)

<a id="sym-264299"></a>

## UE::MeshPartition::FChannelCollectionUVLayoutOptions::GetFromDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 59 · prototype

```
FChannelCollectionUVLayoutOptions UE::MeshPartition::FChannelCollectionUVLayoutOptions::GetFromDefinition(const UMeshPartitionDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262089)

<a id="sym-264300"></a>

## UE::MeshPartition::FSectionDomainMapping::GetGutterTexelCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 88 · function

```
float UE::MeshPartition::FSectionDomainMapping::GetGutterTexelCount() const
```

AST · строки 88–88

```
88 Возвращает GutterTexelCount
```

<a id="sym-264301"></a>

## UE::MeshPartition::FSectionDomainMapping::GetGutterUV

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 89 · function

```
float UE::MeshPartition::FSectionDomainMapping::GetGutterUV() const
```

AST · строки 89–89

```
89 Возвращает GetGutterTexelCount() / (float) ImageResolution
```

<a id="sym-264302"></a>

## UE::MeshPartition::ApplyChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 102 · prototype

```
UE_API void UE::MeshPartition::ApplyChannels(ACompiledSection * InSection,const FSectionChannels & InChannels,const float InMaterialCacheTexelSize)
```

[Разбор связанной реализации](symbols-0263.md#sym-262085)

Комментарий исходника

```
Apply pre-built channel data (texture, texcoord metrics, table) to a compiled section.
```

<a id="sym-264303"></a>

## UE::MeshPartition::FChannelTextureRenderer::BuildTextureForSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 127 · prototype

```
UE_API Tasks::TTask<FSectionChannels> UE::MeshPartition::FChannelTextureRenderer::BuildTextureForSection(const FMeshData & InSectionMesh,UObject * InOwner,bool bInDownloadToAsset,const MeshPartition::FChannelMap & InChannels,float InTexelResolution)
```

Комментарий исходника

```
Builds the texture for the different bases contained in a modifier group and their associated modifiers. Will also update the MegaMesh's texture collection.
@param InSectionMesh The Section mesh generated by the MeshPartition pipeline containing the Channel information that needs to be rasterized in the channel texture
@param InOwner An optional owner for the texture generated (otherwise, it is the ChannelCollection). This is used for compiled section, where the texture generated is directly assigned to its section actor
@param bInDownloadToAsset whether to download the mip data from video memory into the UTexture asset. Must be used for serialized compiled sections.
@param InChannels Channel to attribute id mapping.
@param InTexelSize worldspace size of a texel in the output channel textures.
```

<a id="sym-264304"></a>

## UE::MeshPartition::FChannelTextureRenderer::BuildTextureForSectionWithCachedTopology

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 129 · prototype

```
UE_API Tasks::TTask<FSectionChannels> UE::MeshPartition::FChannelTextureRenderer::BuildTextureForSectionWithCachedTopology(const Geometry::FDynamicMesh3 & InSectionMesh,const FChannelRenderUVMeshTopology & InCachedTopology,UObject * InOwner,bool bInDownloadToAsset,const MeshPartition::FChannelMap & InChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-264305"></a>

## UE::MeshPartition::FChannelTextureRenderer::GenerateUVMeshTopology

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 136 · prototype

```
UE_API FChannelRenderUVMeshTopology UE::MeshPartition::FChannelTextureRenderer::GenerateUVMeshTopology(const Geometry::FDynamicMesh3 & InSectionMesh,FVector InScale,float InTexelResolution)
```

[Разбор связанной реализации](symbols-0263.md#sym-262142)

<a id="sym-264306"></a>

## UE::MeshPartition::FChannelTextureRenderer::FSection::FUVMesh::NumIndices

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 164 · function

```
int32 UE::MeshPartition::FChannelTextureRenderer::FSection::FUVMesh::NumIndices() const
```

Возвращает результат Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Indices.Num()
```

<a id="sym-264307"></a>

## UE::MeshPartition::FChannelTextureRenderer::FSection::FUVMesh::NumChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 165 · function

```
int32 UE::MeshPartition::FChannelTextureRenderer::FSection::FUVMesh::NumChannels() const
```

AST · строки 165–165

```
165 Возвращает (VertexCount ? Channels.Num() / VertexCount : 0)
```

<a id="sym-264308"></a>

## UE::MeshPartition::FChannelTextureRenderer::FSection::NumActivePages

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 175 · function

```
int32 UE::MeshPartition::FChannelTextureRenderer::FSection::NumActivePages() const
```

AST · строки 175–175

```
175 Возвращает FMath::DivideAndRoundUp(UVmesh.ActiveChannelIndices.Num(), NumChannelsPerPage)
```

<a id="sym-264309"></a>

## UE::MeshPartition::FChannelTextureRenderer::GetDefaultTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 201 · prototype

```
UTexture * UE::MeshPartition::FChannelTextureRenderer::GetDefaultTexture()
```

[Разбор связанной реализации](symbols-0263.md#sym-262090)

<a id="sym-264310"></a>

## UE::MeshPartition::FChannelTextureRenderer::GenerateSectionMeshUVs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 203 · prototype

```
UE_API void UE::MeshPartition::FChannelTextureRenderer::GenerateSectionMeshUVs(const FMeshData & InSectionMesh,FSection & InSection,float InTexelResolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-264311"></a>

## UE::MeshPartition::FChannelTextureRenderer::GenerateSectionMeshChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 204 · prototype

```
UE_API void UE::MeshPartition::FChannelTextureRenderer::GenerateSectionMeshChannels(const FMeshData & InSectionMesh,FSection & InSection,const MeshPartition::FChannelMap & InChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-264312"></a>

## UE::MeshPartition::FChannelTextureRenderer::GenerateSectionMeshChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 205 · prototype

```
UE_API void UE::MeshPartition::FChannelTextureRenderer::GenerateSectionMeshChannels(const Geometry::FDynamicMesh3 & InSectionMesh,FSection & InSection,const MeshPartition::FChannelMap & InChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-264313"></a>

## UE::MeshPartition::FChannelTextureRenderer::BuildSectionFromCachedTopology

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 207 · prototype

```
UE_API FSection UE::MeshPartition::FChannelTextureRenderer::BuildSectionFromCachedTopology(const FChannelRenderUVMeshTopology & InTopology)
```

[Разбор связанной реализации](symbols-0263.md#sym-262141)

<a id="sym-264314"></a>

## UE::MeshPartition::FChannelTextureRenderer::AllocateSectionTextureResource

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 209 · prototype

```
UE_API UTexture * UE::MeshPartition::FChannelTextureRenderer::AllocateSectionTextureResource(int32 InSizeX,int32 InSizeY,int32 InArraySize,EPixelFormat InFormat,UObject * InOuter,const FName InName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262102)

<a id="sym-264315"></a>

## UE::MeshPartition::FChannelTextureRenderer::RenderSectionChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 210 · prototype

```
UE_API void UE::MeshPartition::FChannelTextureRenderer::RenderSectionChannels(UTexture * InOutSectionTextures,FSection InSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-264316"></a>

## UE::MeshPartition::FChannelTextureRenderer::DownloadSectionTextureToAsset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 211 · prototype

```
UE_API void UE::MeshPartition::FChannelTextureRenderer::DownloadSectionTextureToAsset(UTexture * InAllocatedTexture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262106)

<a id="sym-264317"></a>

## UE::MeshPartition::FChannelTextureRenderer::LaunchAllocateTextureTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 213 · prototype

```
Tasks::TTask<TOptional<UTexture * >> UE::MeshPartition::FChannelTextureRenderer::LaunchAllocateTextureTask(Tasks::TTask<FSection> InBuildSectionTask,UObject * InOwner)
```

[Разбор связанной реализации](symbols-0263.md#sym-262091)

<a id="sym-264318"></a>

## UE::MeshPartition::FChannelTextureRenderer::LaunchRenderTextureTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 214 · prototype

```
Tasks::TTask<FSectionChannels> UE::MeshPartition::FChannelTextureRenderer::LaunchRenderTextureTask(Tasks::TTask<FSection> InBuildSectionTask,Tasks::TTask<TOptional<UTexture * >> InAllocateTextureTask,bool bInDownloadToAsset,bool bInExtractUVSectionMeshData=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 315](symbols-0263.md#sym-262096) · [строка 342](symbols-0263.md#sym-262098)

<a id="sym-264319"></a>

## UE::MeshPartition::FChannelTextureRenderer::CreateSectionUVLayout

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionChannelCollection.h, строка 218 · prototype

```
UE_API void UE::MeshPartition::FChannelTextureRenderer::CreateSectionUVLayout(FMeshData & InOutSectionMesh,const FChannelCollectionUVLayoutOptions & GenerationOptions,const FTransform & OptionalWorldTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0263.md#sym-262136)

Комментарий исходника

```
@param OptionalWorldTransform World transform of the associated section, used for debug/visualization tooling
```

<a id="sym-264320"></a>

## UE::MeshPartition::FCollisionTransformer::FCollisionTransformer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionCollisionTransformer.h, строка 27 · prototype

```
UE_API UE::MeshPartition::FCollisionTransformer::FCollisionTransformer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264321"></a>

## UE::MeshPartition::FCollisionTransformer::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionCollisionTransformer.h, строка 29 · prototype

```
UE_API void UE::MeshPartition::FCollisionTransformer::Initialize(const MeshPartition::UMeshPartitionDefinition * InDefinition,const MeshPartition::FCommonBuildVariant & InVariant)
```

[Разбор связанной реализации](symbols-0263.md#sym-262182)

<a id="sym-264322"></a>

## UE::MeshPartition::FCollisionTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionCollisionTransformer.h, строка 31 · prototype

```
UE_API bool UE::MeshPartition::FCollisionTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262183)

<a id="sym-264323"></a>

## UE::MeshPartition::FCollisionTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionCollisionTransformer.h, строка 33 · prototype

```
UE_API void UE::MeshPartition::FCollisionTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262186)

<a id="sym-264324"></a>

## UE::MeshPartition::FCollisionTransformer::BuildCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionCollisionTransformer.h, строка 36 · prototype

```
void UE::MeshPartition::FCollisionTransformer::BuildCollisionData(const MeshPartition::FTransformerContext & InTransformerContext,const int32 InEntryIndex,TArray<TSharedPtr<FMeshPartitionCollisionData>> & OutCollisionData) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262187)

<a id="sym-264325"></a>

## UE::MeshPartition::FCollisionTransformer::FinalizeCollisionData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionCollisionTransformer.h, строка 38 · prototype

```
void UE::MeshPartition::FCollisionTransformer::FinalizeCollisionData(const MeshPartition::FTransformerContext & InTransformerContext,const TArray<TSharedPtr<FMeshPartitionCollisionData>> & InCollisionData) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262188)

<a id="sym-264326"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::FNoOpArchive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 24 · function

```
UE::MeshPartition::FDependencyContext::FNoOpArchive::FNoOpArchive()
```

Передаёт управление FArchive::SetIsSaving с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FArchive::SetIsSaving(true)
```

<a id="sym-264327"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::Reset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 29 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::Reset()
```

AST · строки 29–33

```
31 Вызывает FArchive::Reset()
32 Вызывает FArchive::SetIsSaving(true)
```

<a id="sym-264328"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 35 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::Serialize(void *,int64)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-264329"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeBool

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 36 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeBool(bool &)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-264330"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeBits

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 37 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeBits(void *,int64)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-264331"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeBulkData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 38 · function

```
bool UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeBulkData(FBulkData &,const FBulkDataSerializationParams &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-264332"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeInt

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 39 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeInt(uint32 &,uint32)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-264333"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeIntPacked

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 40 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeIntPacked(uint32 &)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-264334"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeIntPacked64

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 41 · function

```
void UE::MeshPartition::FDependencyContext::FNoOpArchive::SerializeIntPacked64(uint64 &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-264335"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 43 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FName &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 43–43

```
43 Возвращает *this
```

<a id="sym-264336"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 44 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FText &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 44–44

```
44 Возвращает *this
```

<a id="sym-264337"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 45 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(UObject * &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 45–45

```
45 Возвращает *this
```

<a id="sym-264338"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 46 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FField * &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 46–46

```
46 Возвращает *this
```

<a id="sym-264339"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 47 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FLazyObjectPtr &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 47–47

```
47 Возвращает *this
```

<a id="sym-264340"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 48 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FObjectPtr &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 48–48

```
48 Возвращает *this
```

<a id="sym-264341"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 49 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FSoftObjectPtr &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 49–49

```
49 Возвращает *this
```

<a id="sym-264342"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 50 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FSoftObjectPath &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 50–50

```
50 Возвращает *this
```

<a id="sym-264343"></a>

## UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 51 · function

```
FArchive & UE::MeshPartition::FDependencyContext::FNoOpArchive::operator <<(FWeakObjectPtr &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 51–51

```
51 Возвращает *this
```

<a id="sym-264344"></a>

## UE::MeshPartition::FDependencyContext::GetPackageDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 61 · prototype

```
TArray<FName> UE::MeshPartition::FDependencyContext::GetPackageDependencies(const IAssetRegistry & InAssetRegistry) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262189)

<a id="sym-264345"></a>

## UE::MeshPartition::FDependencyContext::GetClassDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 62 · prototype

```
TArray<const UClass * > UE::MeshPartition::FDependencyContext::GetClassDependencies() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262191)

<a id="sym-264346"></a>

## UE::MeshPartition::FDependencyContext::FDependencyContext

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 65 · prototype

```
UE::MeshPartition::FDependencyContext::FDependencyContext()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264347"></a>

## UE::MeshPartition::FDependencyContext::~FDependencyContext

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 66 · prototype

```
UE::MeshPartition::FDependencyContext::~FDependencyContext()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264348"></a>

## UE::MeshPartition::FDependencyContext::AddPackageDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 68 · prototype

```
void UE::MeshPartition::FDependencyContext::AddPackageDependency(const UObject * InObject,EDependencyFlags InDependencyFlags=EDependencyFlags::None)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 113](symbols-0263.md#sym-262196) · [строка 118](symbols-0263.md#sym-262197) · [строка 123](symbols-0263.md#sym-262198) · [строка 133](symbols-0263.md#sym-262200)

<a id="sym-264349"></a>

## UE::MeshPartition::FDependencyContext::AddPackageDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 69 · prototype

```
void UE::MeshPartition::FDependencyContext::AddPackageDependency(TArrayView<UObject * > InObjectArray)
```

[Разбор связанной реализации](symbols-0263.md#sym-262194)

<a id="sym-264350"></a>

## UE::MeshPartition::FDependencyContext::AddClassDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 70 · prototype

```
void UE::MeshPartition::FDependencyContext::AddClassDependency(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0263.md#sym-262195)

<a id="sym-264351"></a>

## UE::MeshPartition::FDependencyContext::GetDependentDataArchive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 71 · function

```
FArchive & UE::MeshPartition::FDependencyContext::GetDependentDataArchive()
```

Границы Ctags · строки 71–71

```
71 Возвращает NoOpArchive
```

<a id="sym-264352"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 73 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const UDynamicMesh & InMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262196)

<a id="sym-264353"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 74 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const UStaticMesh & InMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262197)

<a id="sym-264354"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 75 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const UTexture & InTexture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262198)

<a id="sym-264355"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 76 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const UTexture2D & InTexture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262199)

<a id="sym-264356"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 77 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const UCurveFloat & InCurveFloat)
```

[Разбор связанной реализации](symbols-0263.md#sym-262200)

<a id="sym-264357"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 78 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const USplineComponent & InSpline)
```

[Разбор связанной реализации](symbols-0263.md#sym-262201)

<a id="sym-264358"></a>

## UE::MeshPartition::FDependencyContext::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 79 · prototype

```
void UE::MeshPartition::FDependencyContext::operator +=(const UObject & InObject)
```

[Разбор связанной реализации](symbols-0263.md#sym-262202)

<a id="sym-264359"></a>

## UE::MeshPartition::FDependencyHash::FDependencyHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 88 · prototype

```
UE::MeshPartition::FDependencyHash::FDependencyHash()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264360"></a>

## UE::MeshPartition::FDependencyHash::~FDependencyHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 89 · prototype

```
UE::MeshPartition::FDependencyHash::~FDependencyHash()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264361"></a>

## UE::MeshPartition::FDependencyHash::AddPackageDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 91 · function

```
void UE::MeshPartition::FDependencyHash::AddPackageDependency(const UObject * InObject,EDependencyFlags InDependencyFlags=EDependencyFlags::None)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-264362"></a>

## UE::MeshPartition::FDependencyHash::AddPackageDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 92 · function

```
void UE::MeshPartition::FDependencyHash::AddPackageDependency(TArrayView<UObject * > InObjectArray)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-264363"></a>

## UE::MeshPartition::FDependencyHash::AddClassDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 93 · function

```
void UE::MeshPartition::FDependencyHash::AddClassDependency(const UClass * InClass)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-264364"></a>

## UE::MeshPartition::FDependencyHash::GetDependentDataArchive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 94 · function

```
FArchive & UE::MeshPartition::FDependencyHash::GetDependentDataArchive()
```

Границы Ctags · строки 94–94

```
94 Возвращает HashArchive
```

<a id="sym-264365"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 96 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const UDynamicMesh & InMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262204)

<a id="sym-264366"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 97 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const UStaticMesh & InMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262205)

<a id="sym-264367"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 98 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const UTexture & InTexture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262206)

<a id="sym-264368"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 99 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const UTexture2D & InTexture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262207)

<a id="sym-264369"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 100 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const UCurveFloat & InCurveFloat)
```

[Разбор связанной реализации](symbols-0263.md#sym-262208)

<a id="sym-264370"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 101 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const USplineComponent & InSpline)
```

[Разбор связанной реализации](symbols-0263.md#sym-262210)

<a id="sym-264371"></a>

## UE::MeshPartition::FDependencyHash::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 102 · prototype

```
void UE::MeshPartition::FDependencyHash::operator +=(const UObject & InObject)
```

[Разбор связанной реализации](symbols-0263.md#sym-262211)

<a id="sym-264372"></a>

## UE::MeshPartition::FDependencyHash::GetDependentDataHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 105 · prototype

```
FGuid UE::MeshPartition::FDependencyHash::GetDependentDataHash() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262203)

Комментарий исходника

```
return the hash of all dependencies hashed up until this point
```

<a id="sym-264373"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::FHashArchive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 112 · function

```
UE::MeshPartition::FDependencyHash::FHashArchive::FHashArchive()
```

Передаёт управление FArchive::SetIsSaving с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает FArchive::SetIsSaving(true)
```

<a id="sym-264374"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::Reset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 117 · function

```
void UE::MeshPartition::FDependencyHash::FHashArchive::Reset()
```

AST · строки 117–122

```
119 Вызывает FArchive::Reset()
120 Вызывает FArchive::SetIsSaving(true)
121 Вызывает HashBuilder.Reset()
```

<a id="sym-264375"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 124 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::operator <<(UObject * & Value)
```

Возвращает результат CheckObjectReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–124

```
124 Возвращает CheckObjectReferences()
```

<a id="sym-264376"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 125 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат CheckObjectReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–125

```
125 Возвращает CheckObjectReferences()
```

<a id="sym-264377"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 126 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::operator <<(FObjectPtr & Value)
```

Возвращает результат CheckObjectReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–126

```
126 Возвращает CheckObjectReferences()
```

<a id="sym-264378"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 127 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат CheckObjectReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 127–127

```
127 Возвращает CheckObjectReferences()
```

<a id="sym-264379"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 128 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::operator <<(FSoftObjectPath & Value)
```

Возвращает результат CheckObjectReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–128

```
128 Возвращает CheckObjectReferences()
```

<a id="sym-264380"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 129 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат CheckObjectReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–129

```
129 Возвращает CheckObjectReferences()
```

<a id="sym-264381"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 131 · function

```
void UE::MeshPartition::FDependencyHash::FHashArchive::Serialize(void * Data,const int64 Num)
```

AST · строки 131–134

```
133 Вызывает HashBuilder.Update(Data, static_cast<uint64>(Num))
```

<a id="sym-264382"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::GetHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 136 · function

```
FBlake3Hash UE::MeshPartition::FDependencyHash::FHashArchive::GetHash() const
```

Возвращает результат HashBuilder.Finalize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает HashBuilder.Finalize()
```

<a id="sym-264383"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::IgnoreObjectReferences

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 142 · function

```
void UE::MeshPartition::FDependencyHash::FHashArchive::IgnoreObjectReferences(TUniqueFunction<void ()> && SerializeFunc)
```

AST · строки 142–147

```
144 Записывает в bAllowIgnoringObjectReferences значение true
145 Вызывает SerializeFunc()
146 Записывает в bAllowIgnoringObjectReferences значение false
```

<a id="sym-264384"></a>

## UE::MeshPartition::FDependencyHash::FHashArchive::CheckObjectReferences

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDependencyContext.h, строка 150 · function

```
FArchive & UE::MeshPartition::FDependencyHash::FHashArchive::CheckObjectReferences()
```

Границы Ctags · строки 150–155

```
153 Вызывает ensureMsgf(bAllowIgnoringObjectReferences, TEXT("Hashing of object references is not allowed."))
154 Возвращает *this
```

<a id="sym-264385"></a>

## UE::MeshPartition::FModifierGrouping::FModifierGrouping

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 28 · prototype

```
UE::MeshPartition::FModifierGrouping::FModifierGrouping(const MeshPartition::FCompiledSectionBuildVariant & InBuildVariant,const UMeshPartitionDefinition & InDefinition,const MeshPartition::FModifierGroup & AllModifiersGroupSorted)
```

[Разбор связанной реализации](symbols-0263.md#sym-262214)

<a id="sym-264386"></a>

## UE::MeshPartition::FModifierGrouping::GetModifierGroups

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 39 · function

```
TConstArrayView<MeshPartition::FModifierGroup> UE::MeshPartition::FModifierGrouping::GetModifierGroups() const
```

AST · строки 39–39

```
39 Возвращает ModifierGroups
```

<a id="sym-264387"></a>

## UE::MeshPartition::FModifierGrouping::GetBuildVariantName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 41 · function

```
FName UE::MeshPartition::FModifierGrouping::GetBuildVariantName() const
```

AST · строки 41–41

```
41 Возвращает BuildVariantName
```

<a id="sym-264388"></a>

## UE::MeshPartition::FCachedDescriptors::FCachedDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 52 · prototype

```
UE::MeshPartition::FCachedDescriptors::FCachedDescriptors(const AMeshPartition * InMeshPartition,TConstArrayView<MeshPartition::FModifierDesc> InAllModifiersSorted,TArray<FCompiledSectionDescriptor> && InCompiledSections)
```

[Разбор связанной реализации](symbols-0263.md#sym-262213)

<a id="sym-264389"></a>

## UE::MeshPartition::FCachedDescriptors::FCachedDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 56 · prototype

```
UE::MeshPartition::FCachedDescriptors::FCachedDescriptors(const FGuid & InMeshPartitionGUID,const AMeshPartition * InMeshPartitionActor)
```

[Разбор связанной реализации](symbols-0263.md#sym-262212)

Комментарий исходника

```
this constructor initializes the cached descriptors, but does not fill out the data.  Used in the construction by FWorldCachedDescriptors
TODO: this should be private
```

<a id="sym-264390"></a>

## UE::MeshPartition::FCachedDescriptors::BuildModifierGroupForBaseModifierPaths

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 75 · prototype

```
MeshPartition::FModifierGroup UE::MeshPartition::FCachedDescriptors::BuildModifierGroupForBaseModifierPaths(TConstArrayView<FSoftObjectPath> BaseModifierPaths) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262215)

<a id="sym-264391"></a>

## UE::MeshPartition::FCachedDescriptors::GetAllModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 77 · function

```
TConstArrayView<FModifierDesc> UE::MeshPartition::FCachedDescriptors::GetAllModifiers() const
```

Возвращает результат AllModifiersGroup.AllModifierDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AllModifiersGroup.AllModifierDescs()
```

<a id="sym-264392"></a>

## UE::MeshPartition::FCachedDescriptors::GetAllBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 82 · function

```
TConstArrayView<FModifierDesc> UE::MeshPartition::FCachedDescriptors::GetAllBaseModifiers() const
```

Возвращает результат AllModifiersGroup.BaseDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает AllModifiersGroup.BaseDescs()
```

<a id="sym-264393"></a>

## UE::MeshPartition::FCachedDescriptors::GetCompiledSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 87 · function

```
TConstArrayView<FCompiledSectionDescriptor> UE::MeshPartition::FCachedDescriptors::GetCompiledSections() const
```

AST · строки 87–90

```
89 Возвращает CompiledSections
```

<a id="sym-264394"></a>

## UE::MeshPartition::FCachedDescriptors::GetCachedBuildVariant

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 92 · function

```
const MeshPartition::FModifierGrouping * UE::MeshPartition::FCachedDescriptors::GetCachedBuildVariant(const FName & InBuildVariantName) const
```

AST · строки 92–99

```
94 Если (const MeshPartition::FModifierGrouping* CachedBuildVariant = BuildVariants.Find(InBuildVariantName))
96   Возвращает CachedBuildVariant
98 Возвращает nullptr
```

<a id="sym-264395"></a>

## UE::MeshPartition::FCachedDescriptors::GetModifierGroups

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 101 · function

```
TConstArrayView<MeshPartition::FModifierGroup> UE::MeshPartition::FCachedDescriptors::GetModifierGroups(const MeshPartition::FCompiledSectionBuildVariant & BuildVariant) const
```

AST · строки 101–109

```
103 Если (const MeshPartition::FModifierGrouping* CachedBuildVariant = BuildVariants.Find(BuildVariant.Name))
105   Возвращает CachedBuildVariant->GetModifierGroups()
108 Возвращает TConstArrayView<MeshPartition::FModifierGroup>()
```

<a id="sym-264396"></a>

## UE::MeshPartition::FCachedDescriptors::GetMeshPartitionPath

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 111 · function

```
const FSoftObjectPath & UE::MeshPartition::FCachedDescriptors::GetMeshPartitionPath() const
```

Возвращает результат MeshPartitionActor.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает MeshPartitionActor.GetUniqueID()
```

<a id="sym-264397"></a>

## UE::MeshPartition::FCachedDescriptors::GetMeshPartitionGUID

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 116 · function

```
const FGuid & UE::MeshPartition::FCachedDescriptors::GetMeshPartitionGUID() const
```

Границы Ctags · строки 116–119

```
118 Возвращает MeshPartitionGUID
```

<a id="sym-264398"></a>

## UE::MeshPartition::FCachedDescriptors::GetMeshPartitionActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 121 · function

```
const AMeshPartition * UE::MeshPartition::FCachedDescriptors::GetMeshPartitionActor() const
```

Возвращает результат MeshPartitionActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает MeshPartitionActor.Get()
```

<a id="sym-264399"></a>

## UE::MeshPartition::FCachedDescriptors::ForAllBuildVariants

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 126 · prototype

```
void UE::MeshPartition::FCachedDescriptors::ForAllBuildVariants(TFunctionRef<bool (const MeshPartition::FModifierGrouping &)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262217)

<a id="sym-264400"></a>

## UE::MeshPartition::FWorldCachedDescriptors::FindOrAddByActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 151 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FWorldCachedDescriptors::FindOrAddByActor(const AMeshPartition & MeshPartitionActor)
```

[Разбор связанной реализации](symbols-0263.md#sym-262229)

<a id="sym-264401"></a>

## UE::MeshPartition::FWorldCachedDescriptors::FindOrAddByGUID

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 152 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FWorldCachedDescriptors::FindOrAddByGUID(const FGuid & MeshPartitionGUID)
```

[Разбор связанной реализации](symbols-0263.md#sym-262230)

<a id="sym-264402"></a>

## UE::MeshPartition::FWorldCachedDescriptors::GetCachedDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 155 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FWorldCachedDescriptors::GetCachedDescriptors(const AMeshPartition & MeshPartitionActor) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262228)

<a id="sym-264403"></a>

## UE::MeshPartition::FWorldCachedDescriptors::GetCachedDescriptorsByPath

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 156 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FWorldCachedDescriptors::GetCachedDescriptorsByPath(const FSoftObjectPath & MeshPartitionPath) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262226)

<a id="sym-264404"></a>

## UE::MeshPartition::FWorldCachedDescriptors::GetCachedDescriptorsByGuid

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 157 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FWorldCachedDescriptors::GetCachedDescriptorsByGuid(const FGuid & MeshPartitionGUID) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262227)

<a id="sym-264405"></a>

## UE::MeshPartition::FWorldCachedDescriptors::GetAllMeshPartitionsCachedDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 158 · function

```
TConstArrayView<TSharedPtr<MeshPartition::FCachedDescriptors>> UE::MeshPartition::FWorldCachedDescriptors::GetAllMeshPartitionsCachedDescriptors() const
```

AST · строки 158–158

```
158 Возвращает AllMeshPartitionsCachedDescriptors
```

<a id="sym-264406"></a>

## UE::MeshPartition::FModifierDescriptorCache::UpdateCacheForAllMeshPartitionsInWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 165 · prototype

```
void UE::MeshPartition::FModifierDescriptorCache::UpdateCacheForAllMeshPartitionsInWorld(UWorld * World,TArray<FGuid> * OutAllMeshPartitionGuidsInWorld=nullptr)
```

[Разбор связанной реализации](symbols-0263.md#sym-262219)

Комментарий исходника

```
returns an array of the mesh partition guids that exist in the world
```

<a id="sym-264407"></a>

## UE::MeshPartition::FModifierDescriptorCache::GetCachedDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 167 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FModifierDescriptorCache::GetCachedDescriptors(const AMeshPartition * MeshPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262225)

<a id="sym-264408"></a>

## UE::MeshPartition::FModifierDescriptorCache::GetCachedDescriptorsByPath

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 168 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FModifierDescriptorCache::GetCachedDescriptorsByPath(FSoftObjectPath MeshPartitionPath)
```

[Разбор связанной реализации](symbols-0263.md#sym-262222)

<a id="sym-264409"></a>

## UE::MeshPartition::FModifierDescriptorCache::GetCachedDescriptorsByGuid

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 169 · prototype

```
TSharedPtr<MeshPartition::FCachedDescriptors> UE::MeshPartition::FModifierDescriptorCache::GetCachedDescriptorsByGuid(FGuid MeshPartitionGUID)
```

[Разбор связанной реализации](symbols-0263.md#sym-262223)

<a id="sym-264410"></a>

## UE::MeshPartition::FModifierDescriptorCache::ForAllCachedDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 171 · prototype

```
void UE::MeshPartition::FModifierDescriptorCache::ForAllCachedDescriptors(TFunctionRef<bool (const FSoftObjectPath &,const TSharedPtr<MeshPartition::FCachedDescriptors> &)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262224)

<a id="sym-264411"></a>

## UE::MeshPartition::FModifierDescriptorCache::AddMeshPartitionToGuidMap

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 174 · prototype

```
void UE::MeshPartition::FModifierDescriptorCache::AddMeshPartitionToGuidMap(const AMeshPartition * MeshPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262218)

<a id="sym-264412"></a>

## UE::MeshPartition::FModifierDescriptorCache::GetDescriptorsForAllMeshPartitionsInWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionDescriptorCache.h, строка 185 · prototype

```
TSharedPtr<FWorldCachedDescriptors> UE::MeshPartition::FModifierDescriptorCache::GetDescriptorsForAllMeshPartitionsInWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0263.md#sym-262231)

Комментарий исходника

```
returns the set of MeshPartition-relevant descriptors in the input World
```

<a id="sym-264413"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 21 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-264414"></a>

## UE::MeshPartition::FPreviewSectionBuildContext::GENERATED_USTRUCT_BODY

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 49 · prototype

```
UE::MeshPartition::FPreviewSectionBuildContext::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-264415"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::UMeshPartitionEditorComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 86 · prototype

```
UE_API UE::MeshPartition::UMeshPartitionEditorComponent::UMeshPartitionEditorComponent()
```

[Разбор связанной реализации](symbols-0263.md#sym-262240)

<a id="sym-264416"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::~UMeshPartitionEditorComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 87 · prototype

```
UE_API UE::MeshPartition::UMeshPartitionEditorComponent::~UMeshPartitionEditorComponent()
```

[Разбор связанной реализации](symbols-0263.md#sym-262241)

<a id="sym-264417"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnUnregister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0263.md#sym-262242)

Комментарий исходника

```
Begin ActorComponent Implementation
```

<a id="sym-264418"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::CheckForErrors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 91 · prototype

```
void UE::MeshPartition::UMeshPartitionEditorComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0263.md#sym-262243)

<a id="sym-264419"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::PostRegisterMegaMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 95 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::PostRegisterMegaMeshComponents()
```

[Разбор связанной реализации](symbols-0263.md#sym-262244)

Комментарий исходника

```
Begin UMeshPartitionComponent Implementation
```

<a id="sym-264420"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::PostUnregisterMegaMeshComponents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 96 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::PostUnregisterMegaMeshComponents()
```

[Разбор связанной реализации](symbols-0263.md#sym-262245)

<a id="sym-264421"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::Update

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 100 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::Update()
```

[Разбор связанной реализации](symbols-0263.md#sym-262246)

Комментарий исходника

```
Updates the UMeshPartitionEditorComponent flushing pending async tasks and rebuilding pending modifications if needed.
```

<a id="sym-264422"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetBuildModifierFilterFunction

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 106 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::SetBuildModifierFilterFunction(FModifierFilterFunc InFunc)
```

Комментарий исходника

```
Assigns a filter function to control which modifiers are included in the build process
@param InFunc the filter function to use
```

<a id="sym-264423"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ClearBuildModifierFilterFunction

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 111 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ClearBuildModifierFilterFunction()
```

[Разбор связанной реализации](symbols-0263.md#sym-262248)

Комментарий исходника

```
Clears any assigned filter function to control which modifiers are included in the build process
```

<a id="sym-264424"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ForceRebuildAllSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 117 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ForceRebuildAllSections(const EChangeType InChangeType)
```

Комментарий исходника

```
Force rebuild the entire megamesh 
@param InChangeType The type of change to trigger
```

<a id="sym-264425"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::BuildMegaMeshPreviewSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 123 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::BuildMegaMeshPreviewSections(TConstArrayView<const FBox> InBounds)
```

Комментарий исходника

```
Builds one or multiple APreviewSections encompassing the provided bounds. MeshPartition::APreviewSection is a EditorOnly class.
@param InBounds The bounds to use to build the compiled section.
```

<a id="sym-264426"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::PrepareCompiledSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 135 · prototype

```
UE_API TArray<MeshPartition::ACompiledSection * > UE::MeshPartition::UMeshPartitionEditorComponent::PrepareCompiledSections(const MeshPartition::FCompiledSectionBuildInfo & InBuildInfo,const MeshPartition::FCompiledSectionBuildVariant & InBuildVariant,MeshPartition::FPrepareCompiledSectionsParams & InParams) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262251)

Комментарий исходника

```
Spawns one or more ACompiledSection actors for a modifier group.
Dispatches to a grid-aligned split or a single section based on InBuildVariant.bSplitSectionsToMatchWorldPartitionRuntimeGrid and InParams.GridSettings.IsGridSplit():
  - Grid path (bSplitSectionsToMatchWorldPartitionRuntimeGrid=true, InParams.GridSettings.IsGridSplit()):
      Splits FullMesh by GridSettings (honoring bIs2D), spawns one section per intersecting cell,
      populates OutCellMeshes with the per-cell sub-meshes.
  - Single path (all other cases):
      Spawns one section. Warns if bSplitSectionsToMatchWorldPartitionRuntimeGrid=true but GridSettings.IsGridSplit() is false.
@return Array of spawned/reused sections; never empty on success.
```

<a id="sym-264427"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ExecuteTransformers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 148 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ExecuteTransformers(MeshPartition::UPreviewMeshComponent * InPreviewMeshComponent,const MeshPartition::UMeshPartitionDefinition * InDefinition,const MeshPartition::FCommonBuildVariant & InBuildVariant)
```

[Разбор связанной реализации](symbols-0263.md#sym-262253)

Комментарий исходника

```
Only used when building a preview section. Executes transformers on a preview mesh component.
This is a synchronous operation and should only be used to be able to render properly the preview mesh.
Any expensive operation should be delayed until building proper derived data.
@param InPreviewMeshComponent The preview component the transformer will be executed on.
@param InDefinition The definition in use.
@param InVariant The build variant in use.
```

<a id="sym-264428"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::LaunchTransformers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 157 · prototype

```
UE_API TUniquePtr<MeshPartition::FTransformerContext> UE::MeshPartition::UMeshPartitionEditorComponent::LaunchTransformers(TArray<MeshPartition::FTransformerUnit> && InTransformerUnits,const MeshPartition::UMeshPartitionDefinition * InDefinition,const MeshPartition::FCommonBuildVariant & InBuildVariant)
```

[Разбор связанной реализации](symbols-0263.md#sym-262254)

Комментарий исходника

```
Launches transformers associated with this build variant, seeding the pipeline with the provided initial units.
@param InTransformerUnits The initial transformer units for the pipeline. The pipeline will take ownership of all units.
@param InDefinition The definition used to launch the transformer pipeline.
@param InBuildVariant The variant used to launch the transformer pipeline.
@return If successful, launches the transformer pipeline and returns a new FTransformerContext.
```

<a id="sym-264429"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::BuildMegaMeshCompiledSectionTextures

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 163 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::BuildMegaMeshCompiledSectionTextures(MeshPartition::ACompiledSection * InCompiledSection,const MeshPartition::FModifierGroup & InModifierGroup,FMeshData & InOutBuiltMesh)
```

Комментарий исходника

```
Builds the collection of textures containing the channel map information and binds it to the compiled section's material.
Modify the UVs of the MeshData for the Section
```

<a id="sym-264430"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SpawnBaseModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 172 · prototype

```
UE_API AActor * UE::MeshPartition::UMeshPartitionEditorComponent::SpawnBaseModifier(FDynamicMesh3 && InMesh,const TArray<UMaterialInterface * > & InMaterials,const FTransform & InTransform,const bool bRegisterModifier=true)
```

[Разбор связанной реализации](symbols-0263.md#sym-262258)

Комментарий исходника

```
Spawns a Base Modifier using the provided mesh and transform.
@param InMesh The dynamic mesh to setup
@param InMaterials The initial material used by the base.
@param InTransform The transform to use.
@return If successful, returns the new Base Modifier, nullptr otherwise.
```

<a id="sym-264431"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SpawnTransientActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 181 · function

```
ActorType * UE::MeshPartition::UMeshPartitionEditorComponent::SpawnTransientActor(const FTransform & InActorTransform=FTransform::Identity)
```

AST · строки 181–184

```
183 Возвращает CastChecked<ActorType>(SpawnTransientActor(ActorType::StaticClass(), InActorTransform))
```

<a id="sym-264432"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SpawnTransientActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 191 · prototype

```
UE_API AActor * UE::MeshPartition::UMeshPartitionEditorComponent::SpawnTransientActor(TSubclassOf<AActor> InClass,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0263.md#sym-262259)

Комментарий исходника

```
Spawns a transient preview actor of the specified type into the persistent level of this component's world.
Forces the spawn into the persistent level of the editor component so these actors are never placed inside
the currently edited level instance or external data layer.
```

<a id="sym-264433"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::UpdateMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 194 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::UpdateMaterial()
```

[Разбор связанной реализации](symbols-0263.md#sym-262260)

Комментарий исходника

```
Updates the currently used material resources (section material instance and channel textures).
```

<a id="sym-264434"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::PostBuildSectionMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 203 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::PostBuildSectionMesh(AActor * InSection,const MeshPartition::FMeshData & InBuiltMesh,TConstArrayView<TWeakObjectPtr<MeshPartition::UModifierComponent>> InModifiers) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262261)

Комментарий исходника

```
Called after a MeshPartition::APreviewSection or MeshPartition::ACompiledSection FMeshData has been built.
Will call modifiers in need of performing additional processing.
@param InSection The section on which the processing can be performed.
@param InBuiltMesh The result of the build operation.
@param InModifiers The modifiers applied to this section.
```

<a id="sym-264435"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::PostProcessSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 211 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::PostProcessSection(AActor * InSection,TConstArrayView<TWeakObjectPtr<MeshPartition::UModifierComponent>> InModifiers) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262262)

Комментарий исходника

```
Called after a MeshPartition::APreviewSection or MeshPartition::ACompiledSection has been built and their associate mesh finalized.
Will call modifiers in need of performing additional processing.
@param InSection The section on which the processing can be performed.
@param InModifiers The modifiers applied to this section.
```

<a id="sym-264436"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ApplyBuiltMeshToSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 223 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ApplyBuiltMeshToSection(MeshPartition::ACompiledSection * InSection,TSharedPtr<const MeshPartition::FMeshData> InMesh,const MeshPartition::FSectionChannels & InChannels,const MeshPartition::FModifierGroup & InModifierGroup)
```

[Разбор связанной реализации](symbols-0263.md#sym-262263)

Комментарий исходника

```
Runs the full synchronous post-build pipeline on a compiled section:
PrepareCompiledSections → ApplyChannels → PostBuildSectionMesh → Transformers (wait) → PostProcessSection.
Resolves Definition and BuildVariant from the section's BuildInfo internally.
Callers must ensure the section's BuildInfo is up-to-date before calling.
@param InSection The section to finalize.
@param InMesh The built mesh data (shared ownership for transformer pipeline).
@param InChannels Pre-built channel data (texture, texcoord metrics, table).
@param InModifierGroup The modifier group for this section.
```

<a id="sym-264437"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 234 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierChanged(MeshPartition::UModifierComponent * InChangedModifier,TConstArrayView<FBox> InBounds,const EChangeType InChangeType)
```

Комментарий исходника

```
Called when a modifier contributing to the MegaMesh changed. Will invalidate and trigger a rebuilt of changed areas.
@param InChangedModifier The modifier which has changed.
@param InBounds The bounds impacted by the modifier.
@param InChangeType the type of this change event.
```

<a id="sym-264438"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnBoundsChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 235 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnBoundsChanged(TConstArrayView<FBox> InBounds,const EChangeType InChangeType)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 390](symbols-0263.md#sym-262249)

<a id="sym-264439"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierAssigned

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 240 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierAssigned()
```

[Разбор связанной реализации](symbols-0263.md#sym-262266)

Комментарий исходника

```
Called when a MeshPartition::UModifierComponent is assigned or unassigned to this MegaMesh.
```

<a id="sym-264440"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::UpdateModifierList

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 245 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::UpdateModifierList()
```

[Разбор связанной реализации](symbols-0263.md#sym-262286)

Комментарий исходника

```
Recreates list of relevant modifiers by looking through all the loaded modifiers.
```

<a id="sym-264441"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersFiltered

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 252 · prototype

```
UE_API TArray<MeshPartition::UModifierComponent * > UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersFiltered(TFunctionRef<bool (const MeshPartition::UModifierComponent *)> InFilter) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262267)

Комментарий исходника

```
Returns a list of all MegaMeshModifiers that affect this MegaMesh and  all match the passed filter.
@param InFilter If this function returns true for a given modifier, it will be added to the returned list.
@return The list of matching modifiers.
```

<a id="sym-264442"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ForAllCurrentModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 258 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ForAllCurrentModifiers(TFunctionRef<bool (MeshPartition::UModifierComponent *)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262269)

Комментарий исходника

```
Calls the provided function on all currently loaded MeshPartition::UModifierComponent belonging to the owner MegaMesh.
@param InFunc The function that will be called on MeshPartition::UModifierComponent. Should return true to continue iteration, false to stop.
```

<a id="sym-264443"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ForAllPreviewSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 264 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ForAllPreviewSections(TFunctionRef<bool (MeshPartition::APreviewSection *)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262270)

Комментарий исходника

```
Calls the provided function on all APreviewSections belonging to the owner MegaMesh.
@param InFunc The function that will be called on MeshPartition::APreviewSection. Should return true to continue iteration, false to stop.
```

<a id="sym-264444"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersToProcessForPreviews

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 272 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersToProcessForPreviews(TSet<MeshPartition::UModifierComponent * > & OutModifiers,const TArray<MeshPartition::APreviewSection * > & InPreviewSections,TConstArrayView<FBox> InBoundsToBuild) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262299)

Комментарий исходника

```
Retrieves all currently loaded modifiers to process, intersecting the provided bounds or belonging to the provided preview sections.
@param OutModifiers A set containing the MeshPartition::UModifierComponent to process.
@param InPreviewSections the preview sections used to retrieve base modifiers.
@param InBoundsToBuild The bounds used to filter the modifiers.
```

<a id="sym-264445"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::InvalidateConflictingPreviewSectionBuildContexts

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 284 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::InvalidateConflictingPreviewSectionBuildContexts(TSet<MeshPartition::UModifierComponent * > & InOutModifiers,const TArray<MeshPartition::APreviewSection * > & InPreviewSections,const MeshPartition::FPreviewSectionBuildContext & InCurrentBuildContext)
```

Комментарий исходника

```
Iterates through current preview section async builds.
Invalidating builds containing common bases with the most recent one.
Taking ownership of intersecting preview sections and modifiers contained in conflicting builds.
@param InOutModifiers An array containing the MeshPartition::UModifierComponent to process.
@param InPreviewSections the preview sections used to retrieve base modifiers.
@param InCurrentBuildContext The most recent build context.
```

<a id="sym-264446"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersWithinBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 293 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersWithinBounds(TArray<MeshPartition::UModifierComponent * > & OutModifiers,TConstArrayView<const FBox> InBoundsToBuild) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262307)

Комментарий исходника

```
Retrieves all currently loaded modifiers which intersect with the passed bounding boxes.
@param OutModifiers An array containing the MeshPartition::UModifierComponent within the provided bounds.
@param InBoundsToBuild The bounds used to filter the modifiers.
```

<a id="sym-264447"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersAffectingBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 300 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersAffectingBounds(TArray<MeshPartition::UModifierComponent * > & OutModifiers,TConstArrayView<const FBox> InBoundsToBuild) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262309)

Комментарий исходника

```
Retrieves all currently loaded modifiers which affect the passed bounding boxes, taking into account chained modifications.
@param OutModifiers An array containing the MeshPartition::UModifierComponent affecting the provided bounds.
@param InBoundsToBuild The bounds used to filter the modifiers.
```

<a id="sym-264448"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersAffectingModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 307 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::GetModifiersAffectingModifiers(TArray<MeshPartition::UModifierComponent * > & OutModifiers,const TArray<MeshPartition::UModifierComponent * > & InModifiers) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262311)

Комментарий исходника

```
Retrieves all currently loaded modifiers which affect the passed modifiers, taking into account chained modifications.
@param OutModifiers An array containing the MeshPartition::UModifierComponent affecting the provided modifiers.
@param InModifiers The modifiers used to filter the result.
```

<a id="sym-264449"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetPreviewBuildVariant

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 309 · prototype

```
UE_API const MeshPartition::FCommonBuildVariant & UE::MeshPartition::UMeshPartitionEditorComponent::GetPreviewBuildVariant() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262314)

<a id="sym-264450"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetBaseModifiersHidden

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 311 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::SetBaseModifiersHidden(bool bInHideBaseModifiers)
```

[Разбор связанной реализации](symbols-0263.md#sym-262271)

<a id="sym-264451"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ShouldHideBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 312 · function

```
bool UE::MeshPartition::UMeshPartitionEditorComponent::ShouldHideBaseModifiers() const
```

AST · строки 312–312

```
312 Возвращает bHideBaseModifiers
```

<a id="sym-264452"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetModifierLayerIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 319 · prototype

```
UE_API uint32 UE::MeshPartition::UMeshPartitionEditorComponent::GetModifierLayerIndex(const FName & InModifierLayer) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262273)

Комментарий исходника

```
Returns the effective layer stack ordering index for a modifier's layer name, depending on if a definition is available or not.
@param InModifierLayer The modifier's layer name
@return Index of the layer
```

<a id="sym-264453"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetPreviewSectionBuildEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 325 · function

```
void UE::MeshPartition::UMeshPartitionEditorComponent::SetPreviewSectionBuildEnabled(const bool bInEnabled)
```

Выполняет присваивание bBuildPreviewSection из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–325

```
325 Записывает в bBuildPreviewSection значение bInEnabled
```

<a id="sym-264454"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::IsPreviewSectionBuildEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 326 · function

```
bool UE::MeshPartition::UMeshPartitionEditorComponent::IsPreviewSectionBuildEnabled() const
```

AST · строки 326–326

```
326 Возвращает bBuildPreviewSection
```

<a id="sym-264455"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ArePreviewSectionsVisible

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 332 · function

```
bool UE::MeshPartition::UMeshPartitionEditorComponent::ArePreviewSectionsVisible() const
```

AST · строки 332–332

```
332 Возвращает bArePreviewSectionsVisible
```

<a id="sym-264456"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetPreviewSectionsVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 333 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::SetPreviewSectionsVisibility(const bool bInArePreviewSectionsVisible)
```

[Разбор связанной реализации](symbols-0263.md#sym-262274)

<a id="sym-264457"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetToolTargetVisibility

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 340 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::SetToolTargetVisibility(const TArray<MeshPartition::APreviewSection * > InPreviewSections,const bool bInVisible)
```

Комментарий исходника

```
Called when preview sections are targeted by tools. Is responsible to hide/unhide appropriate preview and interactive sections.
@param InPreviewSections The targtted preview sections.
@param bInVisible True if they should be visible, false otherwise.
```

<a id="sym-264458"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 345 · prototype

```
UE_API UMeshPartitionDefinition * UE::MeshPartition::UMeshPartitionEditorComponent::GetMegaMeshDefinition() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262276)

Комментарий исходника

```
@return The Owner's currently used UMeshPartitionDefinition.
```

<a id="sym-264459"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnDefinitionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 350 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnDefinitionChanged(UMeshPartitionDefinition * InNewDefinition)
```

Комментарий исходника

```
Callback called when the owner's currently used UMeshPartitionDefinition changed.
```

<a id="sym-264460"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetDefinitionMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 355 · prototype

```
UE_API UMaterialInterface * UE::MeshPartition::UMeshPartitionEditorComponent::GetDefinitionMaterial() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262340)

Комментарий исходника

```
@return the Material described by the definition and generated for this MegaMesh instance
```

<a id="sym-264461"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetEditorOverrideMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 357 · function

```
UMaterialInterface * UE::MeshPartition::UMeshPartitionEditorComponent::GetEditorOverrideMaterial() const
```

AST · строки 357–357

```
357 Возвращает EditorMaterialOverride ? EditorMaterialOverride.Get() : GetDefinitionMaterial()
```

<a id="sym-264462"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierLoaded

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 363 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierLoaded(MeshPartition::UModifierComponent * InModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262280)

Комментарий исходника

```
Called when a MeshPartition::UModifierComponent has been loaded via WorldPartition.
@param InModifier The loaded Modifier.
```

<a id="sym-264463"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierUnloaded

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 369 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnModifierUnloaded(MeshPartition::UModifierComponent * InModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262281)

Комментарий исходника

```
Called when a MeshPartition::UModifierComponent has been unloaded via WorldPartition.
@param InModifier The unloaded Modifier.
```

<a id="sym-264464"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::IsSynchronousPreviewSectionBuildForced

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 374 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionEditorComponent::IsSynchronousPreviewSectionBuildForced() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262282)

Комментарий исходника

```
@return true if the preview section build process is forced to synchronous.
```

<a id="sym-264465"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetForceSynchronousPreviewSectionBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 375 · function

```
void UE::MeshPartition::UMeshPartitionEditorComponent::SetForceSynchronousPreviewSectionBuild(const bool bInForced)
```

Выполняет присваивание bForceSynchronousPreviewSectionBuild из bInForced. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в bForceSynchronousPreviewSectionBuild значение bInForced
```

<a id="sym-264466"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetPauseTransformerPipeline

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 383 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::SetPauseTransformerPipeline(const bool bInShouldPauseTransformerPipeline)
```

[Разбор связанной реализации](symbols-0263.md#sym-262320)

Комментарий исходника

```
Pauses/Unpauses PreviewSections' transformers execution depending on the provided argument.
In case of pause, will also take care of notifying the user the build have been paused.
In case of unpause, will also launch the previously paused builds.
@param bInShouldPauseTransformerPipeline Should preview sections' transformer execution be paused.
```

<a id="sym-264467"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::IsModifierParticipatingInActivePreviewSectionBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 386 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionEditorComponent::IsModifierParticipatingInActivePreviewSectionBuild(const MeshPartition::UModifierComponent * InModifier) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262322)

Комментарий исходника

```
Search all active preview section builds and check if a given modifier is participating in one or more builds.
```

<a id="sym-264468"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::IsAnyPreviewSectionBuildActive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 389 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionEditorComponent::IsAnyPreviewSectionBuildActive() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262324)

Комментарий исходника

```
Check if any of the preview section builds are running.
```

<a id="sym-264469"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ResetGroupRegistry

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 392 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ResetGroupRegistry(TConstArrayView<const MeshPartition::FModifierGroup> InModifierGroups)
```

[Разбор связанной реализации](symbols-0263.md#sym-262325)

Комментарий исходника

```
Re-initializes the group registry with the provided modifier groups.
```

<a id="sym-264470"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ResetGroupRegistry

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 393 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ResetGroupRegistry()
```

[Разбор связанной реализации](symbols-0263.md#sym-262326)

<a id="sym-264471"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::FindGroupInRegistry

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 395 · prototype

```
UE_API const MeshPartition::FModifierGroup * UE::MeshPartition::UMeshPartitionEditorComponent::FindGroupInRegistry(const FGuid & InGroupKey) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262327)

<a id="sym-264472"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ShouldRecomputeTangents

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 398 · prototype

```
bool UE::MeshPartition::UMeshPartitionEditorComponent::ShouldRecomputeTangents() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262328)

Комментарий исходника

```
Will return true if preview section transformer pipeline is paused and the recompute tangents feature is enabled.
```

<a id="sym-264473"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnLoadedActorAddedToLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 404 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnLoadedActorAddedToLevel(const TArray<AActor * > &)
```

[Разбор связанной реализации](symbols-0263.md#sym-262283)

Комментарий исходника

```
Called after loading or unloading actors in the current level.
```

<a id="sym-264474"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnLoadedActorRemovedFromLevel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 405 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnLoadedActorRemovedFromLevel(AActor &)
```

[Разбор связанной реализации](symbols-0263.md#sym-262284)

<a id="sym-264475"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnLevelActorDeleted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 410 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0263.md#sym-262285)

Комментарий исходника

```
Called during actor deletion, giving us a chance to uninitialize modifiers
```

<a id="sym-264476"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnSelectionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 415 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnSelectionChanged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0263.md#sym-262290)

Комментарий исходника

```
Called when selection changed in the editor.
```

<a id="sym-264477"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::QueuePendingModifierChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 420 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::QueuePendingModifierChange(MeshPartition::UModifierComponent * InChangedModifier,TConstArrayView<FBox> InBoundingBoxes,const EChangeType InChangeType)
```

Комментарий исходника

```
Adds the modifier change information to a pending queue of modifier changes to be bulk processed together usually on the next tick.
```

<a id="sym-264478"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetIntersectingPreviewSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 428 · prototype

```
UE_API TArray<FBox> UE::MeshPartition::UMeshPartitionEditorComponent::GetIntersectingPreviewSections(TConstArrayView<FBox> InBounds,TArray<TObjectPtr<MeshPartition::APreviewSection>> & OutIntersectingPreviewSections)
```

[Разбор связанной реализации](symbols-0263.md#sym-262292)

Комментарий исходника

```
Gets the PreviewSection intersecting the provided bounds in the provided array.
@param InBounds The bounds to rebuild.
@param OutIntersectingPreviewSections Output argument, returns the intersecting preview sections.
@return An adjusted array of FBox, encompassing the provided bounds plus intersecting preview sections.
```

<a id="sym-264479"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::DestroyPreviewSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 434 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::DestroyPreviewSections(TArray<TObjectPtr<MeshPartition::APreviewSection>> & InSectionsToDestroy)
```

[Разбор связанной реализации](symbols-0263.md#sym-262296)

Комментарий исходника

```
Destroys the provided preview sections. Nullifying any links.
@param InSectionsToDestroy The preview sections to be destroyed.
```

<a id="sym-264480"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::UpdateLinks

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 441 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::UpdateLinks(const MeshPartition::FModifierGroup & InModifierGroup,MeshPartition::APreviewSection * InPreviewSection)
```

Комментарий исходника

```
Updates the relationship links between bases and preview sections.
@param InModifierGroup The modifier group used to build the preview section.
@param InPreviewSection The preview section resulting from the modifier group.
```

<a id="sym-264481"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnDefinitionModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 448 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnDefinitionModified(const FName & InMemberName,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262337)

Комментарий исходника

```
Callback called when properties are modified in the owner's currently used UMeshPartitionDefinition.
@param InMemberName The member name of the changed property.
@param InPropertyName The name of the changed property.
```

<a id="sym-264482"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::ResetInteractiveSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 451 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::ResetInteractiveSection()
```

[Разбор связанной реализации](symbols-0263.md#sym-262329)

Комментарий исходника

```
Resets the state of the interactive preview section and all preview sections intersecting it.
```

<a id="sym-264483"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::SetInteractiveModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 457 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::SetInteractiveModifiers(const TArray<MeshPartition::UModifierComponent * > & InModifiers)
```

[Разбор связанной реализации](symbols-0263.md#sym-262330)

Комментарий исходника

```
Setup interactive section, preview sections and the provided modifiers to be able to enter interactive mode.
@param The modifiers to setup. Can be an empty array to clear the previously setup interactive modifiers.
```

<a id="sym-264484"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::IsInteractiveModeEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 462 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionEditorComponent::IsInteractiveModeEnabled() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262333)

Комментарий исходника

```
@return True if interactive mode is currently enabled.
```

<a id="sym-264485"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::IsInteractiveModeReady

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 467 · prototype

```
UE_API bool UE::MeshPartition::UMeshPartitionEditorComponent::IsInteractiveModeReady() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262334)

Комментарий исходника

```
@return True if interactive mode is currently enabled, setup and ready to be used.
```

<a id="sym-264486"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::OnPreviewSectionSimplificationEnabledChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 470 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::OnPreviewSectionSimplificationEnabledChanged(IConsoleVariable * InConsoleVariable)
```

[Разбор связанной реализации](symbols-0263.md#sym-262335)

Комментарий исходника

```
Will invalidate any simplified preview section if the simplification is disabled.
```

<a id="sym-264487"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::FinalizeAsyncTasks

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 477 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::FinalizeAsyncTasks(const bool bInCompleteAllTasks=false)
```

[Разбор связанной реализации](symbols-0263.md#sym-262315)

Комментарий исходника

```
Takes care of managing async tasks. Should be only called from gamethread.
@param bInCompleteAllTasks If true, will try to finalize all completed tasks. False will just complete one task.
```

<a id="sym-264488"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::FinalizePreviewSectionBuilds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 482 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorComponent::FinalizePreviewSectionBuilds()
```

[Разбор связанной реализации](symbols-0263.md#sym-262316)

Комментарий исходника

```
Takes care of managing preview section async tasks. Should be only called from gamethread.
```

<a id="sym-264489"></a>

## UE::MeshPartition::UMeshPartitionEditorComponent::GetPreviewSectionBuildNumber

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorComponent.h, строка 487 · prototype

```
UE_API uint32 UE::MeshPartition::UMeshPartitionEditorComponent::GetPreviewSectionBuildNumber() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262318)

Комментарий исходника

```
@return The current number of preview section being built.
```

<a id="sym-264490"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMegaMeshEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-264491"></a>

## UE::MeshPartition::FMeshPartitionEditorModule::StartupModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 19 · prototype

```
void UE::MeshPartition::FMeshPartitionEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0263.md#sym-262342)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-264492"></a>

## UE::MeshPartition::FMeshPartitionEditorModule::ShutdownModule

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 20 · prototype

```
void UE::MeshPartition::FMeshPartitionEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0263.md#sym-262345)

<a id="sym-264493"></a>

## UE::MeshPartition::FMeshPartitionEditorModule::OnPostEngineInit

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 23 · prototype

```
void UE::MeshPartition::FMeshPartitionEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0263.md#sym-262346)

<a id="sym-264494"></a>

## UE::MeshPartition::FMeshPartitionEditorModule::ModulesChangedCallback

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 24 · prototype

```
void UE::MeshPartition::FMeshPartitionEditorModule::ModulesChangedCallback(FName InModuleName,EModuleChangeReason InChangeReason)
```

[Разбор связанной реализации](symbols-0263.md#sym-262351)

<a id="sym-264495"></a>

## UE::MeshPartition::FMeshPartitionEditorModule::RegisterFoliageBaseIDClassIgnoreList

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 26 · prototype

```
void UE::MeshPartition::FMeshPartitionEditorModule::RegisterFoliageBaseIDClassIgnoreList()
```

[Разбор связанной реализации](symbols-0263.md#sym-262352)

<a id="sym-264496"></a>

## UE::MeshPartition::FMeshPartitionEditorModule::OnMinimapWarmupTick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorModule.h, строка 28 · prototype

```
void UE::MeshPartition::FMeshPartitionEditorModule::OnMinimapWarmupTick(UWorld * World)
```

[Разбор связанной реализации](symbols-0263.md#sym-262353)

<a id="sym-264497"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::DECLARE_EVENT_OneParam

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 71 · prototype

```
UE::MeshPartition::UMeshPartitionEditorSubsystem::DECLARE_EVENT_OneParam(UMeshPartitionEditorSubsystem,FOnMegaMeshChanged,const FOnChangedEventInfo &)
```

Явное объявление · строки 71–71

```
Объявляет событие. Аргументы объявления — (UMeshPartitionEditorSubsystem,FOnMegaMeshChanged,const FOnChangedEventInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-264498"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::UMeshPartitionEditorSubsystem

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 73 · prototype

```
UE_API UE::MeshPartition::UMeshPartitionEditorSubsystem::UMeshPartitionEditorSubsystem()
```

[Разбор связанной реализации](symbols-0263.md#sym-262356)

<a id="sym-264499"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 76 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0263.md#sym-262357)

Комментарий исходника

```
Begin FTickableEditorObject implementation
```

<a id="sym-264500"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::IsTickable

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 77 · function

```
bool UE::MeshPartition::UMeshPartitionEditorSubsystem::IsTickable() const
```

AST · строки 77–77

```
77 Возвращает bIsTickable
```

<a id="sym-264501"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetTickableTickType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 78 · function

```
ETickableTickType UE::MeshPartition::UMeshPartitionEditorSubsystem::GetTickableTickType() const
```

AST · строки 78–78

```
78 Возвращает ETickableTickType::Conditional
```

<a id="sym-264502"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetStatId

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 79 · prototype

```
UE_API TStatId UE::MeshPartition::UMeshPartitionEditorSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262358)

<a id="sym-264503"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::Initialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 82 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0263.md#sym-262359)

<a id="sym-264504"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::Deinitialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 83 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0263.md#sym-262360)

<a id="sym-264505"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::Get

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 85 · prototype

```
UE_API UMeshPartitionEditorSubsystem * UE::MeshPartition::UMeshPartitionEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0263.md#sym-262361)

<a id="sym-264506"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetGraphCache

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 87 · function

```
MeshPartition::FModifierGraphCache * UE::MeshPartition::UMeshPartitionEditorSubsystem::GetGraphCache()
```

AST · строки 87–91

```
89 Объявляет — UMeshPartitionEditorSubsystem* Instance = UMeshPartitionEditorSubsystem::Get();
90 Возвращает Instance ? &Instance->GraphCache : nullptr
```

<a id="sym-264507"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetMeshBuilder

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 93 · function

```
MeshPartition::FMeshBuilder * UE::MeshPartition::UMeshPartitionEditorSubsystem::GetMeshBuilder()
```

AST · строки 93–97

```
95 Объявляет — UMeshPartitionEditorSubsystem* Instance = UMeshPartitionEditorSubsystem::Get();
96 Возвращает Instance ? &Instance->MeshBuilder : nullptr
```

<a id="sym-264508"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetDescriptorCache

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 99 · function

```
MeshPartition::FModifierDescriptorCache * UE::MeshPartition::UMeshPartitionEditorSubsystem::GetDescriptorCache()
```

AST · строки 99–103

```
101 Объявляет — UMeshPartitionEditorSubsystem* Instance = UMeshPartitionEditorSubsystem::Get();
102 Возвращает Instance ? &Instance->DescriptorCache : nullptr
```

<a id="sym-264509"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetPIEPathFixer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 105 · function

```
MeshPartition::EditorUtils::FPIEPathFixer & UE::MeshPartition::UMeshPartitionEditorSubsystem::GetPIEPathFixer()
```

Границы Ctags · строки 105–110

```
107 Объявляет — UMeshPartitionEditorSubsystem* Instance = UMeshPartitionEditorSubsystem::Get();
108 Вызывает check(Instance)
109 Возвращает Instance->PIEPathFixer
```

<a id="sym-264510"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::BuildPlaceholderCompiledSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 115 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::BuildPlaceholderCompiledSection(MeshPartition::ACompiledSection * CompiledSection)
```

[Разбор связанной реализации](symbols-0263.md#sym-262362)

Комментарий исходника

```
Fill out a placeholder compiled section by building the mesh for the relevant megamesh modifiers
```

<a id="sym-264511"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetTotalPreviewSectionBuildNumber

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 120 · prototype

```
UE_API uint32 UE::MeshPartition::UMeshPartitionEditorSubsystem::GetTotalPreviewSectionBuildNumber() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262363)

Комментарий исходника

```
@return The current total number of preview sections being built for all MegaMeshes.
```

<a id="sym-264512"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetTotalInteractiveSectionBuildNumber

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 125 · prototype

```
UE_API uint32 UE::MeshPartition::UMeshPartitionEditorSubsystem::GetTotalInteractiveSectionBuildNumber() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262365)

Комментарий исходника

```
@return The current total number of interactive sections being built for all MegaMeshes.
```

<a id="sym-264513"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::SetPreviewSectionBuildNumber

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 132 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::SetPreviewSectionBuildNumber(UMeshPartitionEditorComponent * InMegaMeshEditorComponent,uint32 InPreviewSectionBuildNumber)
```

[Разбор связанной реализации](symbols-0263.md#sym-262366)

Комментарий исходника

```
Sets the number of preview sections being built by a given MegaMeshEditorComponent.
@param InMegaMeshEditorComponent The editor component to update.
@param InPreviewSectionBuildNumber The new number of preview sections being built.
```

<a id="sym-264514"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::SetInteractiveSectionBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 139 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::SetInteractiveSectionBuild(UMeshPartitionEditorComponent * InMegaMeshEditorComponent,const bool bInIsBuilding)
```

[Разбор связанной реализации](symbols-0263.md#sym-262367)

Комментарий исходника

```
Sets the state of the interactive section build owned by a MegaMeshEditorComponent.
@param InMegaMeshEditorComponent The editor component holding the interactive section to update.
@param bInIsBuilding True if the editor component is currently preparing the interactive section.
```

<a id="sym-264515"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetPreviewSectionNameFormat

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 141 · prototype

```
UE_API FTextFormat UE::MeshPartition::UMeshPartitionEditorSubsystem::GetPreviewSectionNameFormat() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262368)

<a id="sym-264516"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetInteractiveSectionNameFormat

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 142 · prototype

```
UE_API FTextFormat UE::MeshPartition::UMeshPartitionEditorSubsystem::GetInteractiveSectionNameFormat() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262369)

<a id="sym-264517"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::OnMegaMeshChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 144 · function

```
FOnMegaMeshChanged & UE::MeshPartition::UMeshPartitionEditorSubsystem::OnMegaMeshChanged()
```

Границы Ctags · строки 144–144

```
144 Возвращает MegaMeshChangedEvent
```

<a id="sym-264518"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::GetPIEWorldUpdaterForWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 146 · prototype

```
UE_API TSharedPtr<FMeshPartitionWorldUpdater> UE::MeshPartition::UMeshPartitionEditorSubsystem::GetPIEWorldUpdaterForWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0263.md#sym-262381)

<a id="sym-264519"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::OnStartPIE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 148 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::OnStartPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0263.md#sym-262376)

<a id="sym-264520"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::OnPostPIEStarted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 149 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::OnPostPIEStarted(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0263.md#sym-262377)

<a id="sym-264521"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::OnPrepareEditorGameWorldForPIE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 151 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::OnPrepareEditorGameWorldForPIE(UWorldPartition * WorldPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262374)

<a id="sym-264522"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::OnShutdownEditorGameWorldForPIE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 152 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::OnShutdownEditorGameWorldForPIE(UWorldPartition * WorldPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262375)

<a id="sym-264523"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::EndPIE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 154 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::EndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0263.md#sym-262378)

<a id="sym-264524"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::ShutdownPIE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 155 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::ShutdownPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0263.md#sym-262379)

<a id="sym-264525"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::CancelPIE

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 156 · prototype

```
UE_API void UE::MeshPartition::UMeshPartitionEditorSubsystem::CancelPIE()
```

[Разбор связанной реализации](symbols-0263.md#sym-262380)

<a id="sym-264526"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::CountMeshPartitions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 158 · prototype

```
UE_API int32 UE::MeshPartition::UMeshPartitionEditorSubsystem::CountMeshPartitions(UWorld * World)
```

[Разбор связанной реализации](symbols-0263.md#sym-262370)

<a id="sym-264527"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::TrackGarbagePreviewSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 160 · prototype

```
void UE::MeshPartition::UMeshPartitionEditorSubsystem::TrackGarbagePreviewSection(MeshPartition::APreviewSection * InPreviewSectionToDestroy)
```

[Разбор связанной реализации](symbols-0263.md#sym-262371)

<a id="sym-264528"></a>

## UE::MeshPartition::UMeshPartitionEditorSubsystem::OnPostGC

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorSubsystem.h, строка 161 · prototype

```
void UE::MeshPartition::UMeshPartitionEditorSubsystem::OnPostGC()
```

[Разбор связанной реализации](symbols-0263.md#sym-262373)

<a id="sym-264529"></a>

## UE::MeshPartition::EditorUtils::GetMegaMeshClassVersionFromClass

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 32 · prototype

```
int32 UE::MeshPartition::EditorUtils::GetMegaMeshClassVersionFromClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0263.md#sym-262384)

Комментарий исходника

```
Get the MegaMesh-specific version key of the specified class
(NOTE: We use positive MegaMeshClassVersion numbers to indicate deterministic cache keys.)
```

<a id="sym-264530"></a>

## UE::MeshPartition::EditorUtils::ComputePackageHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 40 · prototype

```
FGuid UE::MeshPartition::EditorUtils::ComputePackageHash(IAssetRegistry & AssetRegistry,TArrayView<const FName> PackageNames,TArray<uint32> * OutPackageChecksums=nullptr)
```

[Разбор связанной реализации](symbols-0263.md#sym-262385)

Комментарий исходника

```
Compute the combined PackageHash for a set of packages
@param AssetRegistry the asset registry used to query each package's file hash.  You should call AssetRegistry.WaitForCompletion() prior to calling this function.
@param PackageNames the set of Packages to compute the hash of. Assumed to already be in a deterministic sorted order.
@param OutPackageChecksums if non-null, a package checksum is appended for each input Package
```

<a id="sym-264531"></a>

## UE::MeshPartition::EditorUtils::ComputeClassHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 48 · prototype

```
FGuid UE::MeshPartition::EditorUtils::ComputeClassHash(TArrayView<const UClass * > Classes,TArray<uint32> * OutClassChecksums=nullptr)
```

[Разбор связанной реализации](symbols-0263.md#sym-262386)

Комментарий исходника

```
Compute the combined ClassHash for a set of classes (hash of their MegaMeshClassVersion metadata)
This is used to detect when a modifier implementation has changed.
@param Classes the set of classes to compute the hash of.
@param OutClassChecksums if non-null, a class checksum is appended to the array for each input Class
```

<a id="sym-264532"></a>

## UE::MeshPartition::EditorUtils::PackageHashIsUpToDate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 52 · prototype

```
bool UE::MeshPartition::EditorUtils::PackageHashIsUpToDate(const MeshPartition::FCompiledSectionBuildInfo & BuildInfo,IAssetRegistry & AssetRegistry)
```

[Разбор связанной реализации](symbols-0263.md#sym-262387)

Комментарий исходника

```
Check if the package and class hashes recorded on a compiled section are up to date
```

<a id="sym-264533"></a>

## UE::MeshPartition::EditorUtils::ClassHashIsUpToDate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 53 · prototype

```
bool UE::MeshPartition::EditorUtils::ClassHashIsUpToDate(const MeshPartition::FCompiledSectionBuildInfo & BuildInfo)
```

[Разбор связанной реализации](symbols-0263.md#sym-262388)

<a id="sym-264534"></a>

## UE::MeshPartition::EditorUtils::FindMatchingCompiledSectionsFromPackageHashes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 60 · prototype

```
TArray<FGuid> UE::MeshPartition::EditorUtils::FindMatchingCompiledSectionsFromPackageHashes(TArrayView<const FCompiledSectionDescriptor> CompiledSectionDescriptorsToSearch,const MeshPartition::FCompiledSectionBuildInfo & BuildInfo,IAssetRegistry & AssetRegistry)
```

[Разбор связанной реализации](symbols-0263.md#sym-262390)

Комментарий исходника

```
Find all pre-existing compiled sections that match BuildInfo by identity, BuildVariantHash, ModifierSetHash,
PackageHash, and ClassHash. Returns GUIDs for all matching siblings (e.g. N grid-split sections from the same group).
Empty result means no reuse is possible. Does not require loading modifiers.
```

<a id="sym-264535"></a>

## UE::MeshPartition::EditorUtils::FindMatchingCompiledSectionsFromModifierHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 69 · prototype

```
TArray<FGuid> UE::MeshPartition::EditorUtils::FindMatchingCompiledSectionsFromModifierHash(TArrayView<const FCompiledSectionDescriptor> CompiledSectionDescriptorsToSearch,const MeshPartition::FCompiledSectionBuildInfo & BuildInfo)
```

[Разбор связанной реализации](symbols-0263.md#sym-262391)

Комментарий исходника

```
Find all pre-existing compiled sections that match BuildInfo by identity, BuildVariantHash, and ModifiersHash.
Returns GUIDs for all matching siblings. Empty result means no reuse is possible.
```

<a id="sym-264536"></a>

## UE::MeshPartition::EditorUtils::ValidateObjectsAreUnloaded

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 78 · prototype

```
bool UE::MeshPartition::EditorUtils::ValidateObjectsAreUnloaded(TConstArrayView<TWeakObjectPtr<AActor>> InActorsToValidate)
```

[Разбор связанной реализации](symbols-0263.md#sym-262392)

Комментарий исходника

```
Check if a set of objects are unloaded, and if not, log the GC refs that are keeping them from being garbage collected
@param a list of weak object pointers to actors that should have been unloaded in a call to GarbageCollect
@return true if the objects were unloaded, false if any are still in memory
```

<a id="sym-264537"></a>

## UE::MeshPartition::EditorUtils::CreateStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 86 · prototype

```
UStaticMesh * UE::MeshPartition::EditorUtils::CreateStaticMesh(UObject * InOuter,const FName InStaticMeshName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262393)

Комментарий исходника

```
Creates a static mesh UObject.
@param InOuter The outer UObject to use when creating the UStaticMesh.
@param InStaticMeshName The name to use as a base to generate a unique name.
@return The created UStaticMesh.
```

<a id="sym-264538"></a>

## UE::MeshPartition::EditorUtils::BuildSourceModel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 95 · prototype

```
void UE::MeshPartition::EditorUtils::BuildSourceModel(FStaticMeshSourceModel & OutSourceModel,const FMeshData & InBuiltMesh,bool bInRecomputeNormals=false,bool bInRecomputeTangents=true)
```

Комментарий исходника

```
Builds a FStaticMeshSourceModel from the provided built MegaMesh Mesh.
@param OutSourceModel The result of the conversion.
@param InBuiltMesh The Mesh to use as source.
@param bInRecomputeNormals Should normals be recomputed while building the static mesh
@param bInRecomputeTangents Should tangents be recomputed while building the static mesh
```

<a id="sym-264539"></a>

## UE::MeshPartition::EditorUtils::FinalizeStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 114 · prototype

```
void UE::MeshPartition::EditorUtils::FinalizeStaticMesh(const FFinalizeStaticMeshParams & InParams)
```

[Разбор связанной реализации](symbols-0263.md#sym-262395)

Комментарий исходника

```
Finalizes the build of the provided static mesh given the settings contained in the passed struct.
```

<a id="sym-264540"></a>

## UE::MeshPartition::EditorUtils::FPIEPathFixer::Reset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 124 · prototype

```
void UE::MeshPartition::EditorUtils::FPIEPathFixer::Reset()
```

[Разбор связанной реализации](symbols-0263.md#sym-262396)

<a id="sym-264541"></a>

## UE::MeshPartition::EditorUtils::FPIEPathFixer::FixInPlace

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 125 · prototype

```
void UE::MeshPartition::EditorUtils::FPIEPathFixer::FixInPlace(FSoftObjectPath & InOutPath)
```

[Разбор связанной реализации](symbols-0263.md#sym-262397)

<a id="sym-264542"></a>

## UE::MeshPartition::EditorUtils::GetPreviewPlatform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 132 · prototype

```
ITargetPlatform * UE::MeshPartition::EditorUtils::GetPreviewPlatform(FName & OutPreviewPlatformName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262400)

Комментарий исходника

```
Get the current preview platform, if any (null if no preview is set)
@param OutPreviewPlatformName The name of the preview platform, only valid if ITargetPlatform is returned
```

<a id="sym-264543"></a>

## UE::MeshPartition::EditorUtils::GetTargetPlatforms

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 139 · prototype

```
TArray<ITargetPlatform * > UE::MeshPartition::EditorUtils::GetTargetPlatforms()
```

[Разбор связанной реализации](symbols-0263.md#sym-262401)

Комментарий исходника

```
Return the set of current target platforms.  When cooking, this will be the set of active target platforms.
When preview mode is active, it will be the preview platform (as best we can determine).
Otherwise it will be the current platform.
```

<a id="sym-264544"></a>

## UE::MeshPartition::EditorUtils::GetOrCreateMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorUtils.h, строка 142 · prototype

```
UMaterialInstanceDynamic * UE::MeshPartition::EditorUtils::GetOrCreateMaterialInstance(UMaterialInstanceDynamic * InMID,const UMaterialInterface * InBaseMegaMeshMaterial,UObject * InOuter,const FName & InName,EObjectFlags InAdditionalObjectFlags)
```

[Разбор связанной реализации](symbols-0263.md#sym-262402)

Комментарий исходника

```
Creates or reuses a dynamic material instance.
```

<a id="sym-264545"></a>

## UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::IsTickable

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorWorldSubsystem.h, строка 16 · function

```
bool UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-264546"></a>

## UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::IsTickableInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorWorldSubsystem.h, строка 17 · function

```
bool UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-264547"></a>

## UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::DoesSupportWorldType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorWorldSubsystem.h, строка 18 · function

```
bool UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::DoesSupportWorldType(EWorldType::Type InWorldType) const
```

Результат определяет оператор == для левого операнда InWorldType и правого операнда EWorldType::Editor.

AST · строки 18–18

```
18 Возвращает InWorldType == EWorldType::Editor
```

<a id="sym-264548"></a>

## UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::GetStatId

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorWorldSubsystem.h, строка 19 · prototype

```
TStatId UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262404)

<a id="sym-264549"></a>

## UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorWorldSubsystem.h, строка 21 · prototype

```
void UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0263.md#sym-262405)

<a id="sym-264550"></a>

## UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::ReportSectionStatus

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionEditorWorldSubsystem.h, строка 23 · prototype

```
void UE::MeshPartition::UMeshPartitionEditorWorldSubsystem::ReportSectionStatus()
```

[Разбор связанной реализации](symbols-0263.md#sym-262403)

<a id="sym-264551"></a>

## UE::MeshPartition::FFarFieldTransformer::FFarFieldTransformer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionFarFieldTransformer.h, строка 27 · prototype

```
UE_API UE::MeshPartition::FFarFieldTransformer::FFarFieldTransformer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264552"></a>

## UE::MeshPartition::FFarFieldTransformer::Execute

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionFarFieldTransformer.h, строка 29 · prototype

```
UE_API bool UE::MeshPartition::FFarFieldTransformer::Execute(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262406)

<a id="sym-264553"></a>

## UE::MeshPartition::FFarFieldTransformer::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionFarFieldTransformer.h, строка 31 · prototype

```
UE_API void UE::MeshPartition::FFarFieldTransformer::GatherDependencies(MeshPartition::IDependencyInterface & InDependencies) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262410)

<a id="sym-264554"></a>

## UE::MeshPartition::FFarFieldTransformer::CreateStaticMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionFarFieldTransformer.h, строка 34 · prototype

```
TArray<UStaticMesh * > UE::MeshPartition::FFarFieldTransformer::CreateStaticMeshes(MeshPartition::FTransformerContext & InTransformerContext) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262411)

<a id="sym-264555"></a>

## UE::MeshPartition::FFarFieldTransformer::BuildStaticMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionFarFieldTransformer.h, строка 36 · prototype

```
void UE::MeshPartition::FFarFieldTransformer::BuildStaticMesh(MeshPartition::FTransformerContext & InTransformerContext,UE::Tasks::TTask<TArray<UStaticMesh * >> & InCreateStaticMeshesTask,const int32 InTransformerUnitIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262412)

<a id="sym-264556"></a>

## UE::MeshPartition::FFarFieldTransformer::FinalizeStaticMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionFarFieldTransformer.h, строка 38 · prototype

```
void UE::MeshPartition::FFarFieldTransformer::FinalizeStaticMeshes(MeshPartition::FTransformerContext & InTransformerContext,UE::Tasks::TTask<TArray<UStaticMesh * >> & InCreateStaticMeshesTask) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262413)

<a id="sym-264557"></a>

## UE::MeshPartition::FModifierGroupRegistry::GetGroupRegistryKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 36 · prototype

```
FGuid UE::MeshPartition::FModifierGroupRegistry::GetGroupRegistryKey(const MeshPartition::FModifierGroup & InGroup)
```

[Разбор связанной реализации](symbols-0263.md#sym-262415)

Комментарий исходника

```
Generates a unique registry key for the given group based on its contents.

@param InGroup The group to evaluate.
@return A unique FGuid representing the group.
```

<a id="sym-264558"></a>

## UE::MeshPartition::FModifierGroupRegistry::StageGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 44 · prototype

```
FGuid UE::MeshPartition::FModifierGroupRegistry::StageGroup(const MeshPartition::FModifierGroup & InGroup)
```

[Разбор связанной реализации](symbols-0263.md#sym-262416)

Комментарий исходника

```
Adds a group to the staged collection, pending commit.

@param InGroup The group to stage.
@return A unique FGuid representing the staged group.
```

<a id="sym-264559"></a>

## UE::MeshPartition::FModifierGroupRegistry::CommitStagedGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 52 · prototype

```
bool UE::MeshPartition::FModifierGroupRegistry::CommitStagedGroup(const FGuid & InGroupKey)
```

[Разбор связанной реализации](symbols-0263.md#sym-262417)

Комментарий исходника

```
Moves a staged group into the committed collection.

@param InGroupKey The key identifying the staged group to commit.
@return true if the group have been successfully committed.
```

<a id="sym-264560"></a>

## UE::MeshPartition::FModifierGroupRegistry::RevertStagedGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 60 · prototype

```
bool UE::MeshPartition::FModifierGroupRegistry::RevertStagedGroup(const FGuid & InGroupKey)
```

[Разбор связанной реализации](symbols-0263.md#sym-262418)

Комментарий исходника

```
Discards a staged group without committing it.

@param InGroupKey The key identifying the staged group to revert.
@return true if the group have been successfully reverted.
```

<a id="sym-264561"></a>

## UE::MeshPartition::FModifierGroupRegistry::RemoveGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 67 · prototype

```
void UE::MeshPartition::FModifierGroupRegistry::RemoveGroup(const FGuid & InGroupKey)
```

[Разбор связанной реализации](symbols-0263.md#sym-262419)

Комментарий исходника

```
Removes a committed group from the registry.

@param InGroupKey The key identifying the group to remove.
```

<a id="sym-264562"></a>

## UE::MeshPartition::FModifierGroupRegistry::Reset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 72 · prototype

```
void UE::MeshPartition::FModifierGroupRegistry::Reset()
```

[Разбор связанной реализации](symbols-0263.md#sym-262420)

Комментарий исходника

```
Clears both committed and staged groups.
```

<a id="sym-264563"></a>

## UE::MeshPartition::FModifierGroupRegistry::Reset

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 83 · prototype

```
void UE::MeshPartition::FModifierGroupRegistry::Reset(TConstArrayView<const MeshPartition::FModifierGroup> InModifierGroups)
```

[Разбор связанной реализации](symbols-0263.md#sym-262421)

Комментарий исходника

```
Resets the modifier group registry with a predefined set of groups.

This clears any existing committed and staged groups, then populates the registry
with the provided collection. Each group is keyed using its generated registry key.

@param InModifierGroups  Array of modifier groups to register as the initial state.
                         All groups are considered committed after initialization.
```

<a id="sym-264564"></a>

## UE::MeshPartition::FModifierGroupRegistry::GetGroups

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 86 · function

```
const FGroupKeyToGroup & UE::MeshPartition::FModifierGroupRegistry::GetGroups() const
```

Границы Ctags · строки 86–86

```
86 Возвращает Groups
```

<a id="sym-264565"></a>

## UE::MeshPartition::FModifierGroupRegistry::GetStagedGroups

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 89 · function

```
const FGroupKeyToGroup & UE::MeshPartition::FModifierGroupRegistry::GetStagedGroups() const
```

Границы Ctags · строки 89–89

```
89 Возвращает StagedGroups
```

<a id="sym-264566"></a>

## UE::MeshPartition::FModifierGroupRegistry::FindGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 97 · prototype

```
UE_API const MeshPartition::FModifierGroup * UE::MeshPartition::FModifierGroupRegistry::FindGroup(const FGuid & InKey) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262422)

Комментарий исходника

```
Finds a committed group by its key.

@param InKey The group identifier.
@return Pointer to the group if found, otherwise nullptr.
```

<a id="sym-264567"></a>

## UE::MeshPartition::FModifierGroupRegistry::FindStagedGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 105 · prototype

```
UE_API const MeshPartition::FModifierGroup * UE::MeshPartition::FModifierGroupRegistry::FindStagedGroup(const FGuid & InKey) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262423)

Комментарий исходника

```
Finds a staged group by its key.

@param InKey The group identifier.
@return Pointer to the staged group if found, otherwise nullptr.
```

<a id="sym-264568"></a>

## UE::MeshPartition::FModifierGroupRegistry::FindGroupsContainingModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 113 · prototype

```
UE_API TArray<MeshPartition::FModifierGroup> UE::MeshPartition::FModifierGroupRegistry::FindGroupsContainingModifiers(TConstArrayView<MeshPartition::FModifierDesc> InModifiers) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262424)

Комментарий исходника

```
Searches for groups containing the given set of modifiers.

@param InModifiers List of modifiers to search for.
@return Array of groups that contain at least one of the specified modifiers.
```

<a id="sym-264569"></a>

## UE::MeshPartition::FModifierGroupRegistry::FindGroupsIntersectingBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionGroupRegistry.h, строка 121 · prototype

```
UE_API TArray<MeshPartition::FModifierGroup> UE::MeshPartition::FModifierGroupRegistry::FindGroupsIntersectingBounds(TConstArrayView<const FBox> InBounds) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262426)

Комментарий исходника

```
Searches for groups intersecting the provided bounds.

@param InBounds List of bounds to check for.
@return Array of groups that contain at least one of the specified bounds.
```

<a id="sym-264570"></a>

## UE::MeshPartition::FHeightmapImporter::FHeightmapImporter

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 62 · prototype

```
UE_API UE::MeshPartition::FHeightmapImporter::FHeightmapImporter(const FHeightmapImportParams & InParams)
```

[Разбор связанной реализации](symbols-0263.md#sym-262428)

<a id="sym-264571"></a>

## UE::MeshPartition::FHeightmapImporter::Import

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 69 · prototype

```
UE_API bool UE::MeshPartition::FHeightmapImporter::Import(FPackageSourceControlHelper * InSourceControlHelper)
```

[Разбор связанной реализации](symbols-0263.md#sym-262433)

Комментарий исходника

```
Execute the import operation. If an FPackageSourceControlHelper is provided, newly created packages will also be added to source control.
Returns true if the operation succeeded, false otherwise.
Note: On failure, a diagnostic error message can be retrieved with `GetErrorText`.
```

<a id="sym-264572"></a>

## UE::MeshPartition::FHeightmapImporter::GetErrorText

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 72 · function

```
const FText & UE::MeshPartition::FHeightmapImporter::GetErrorText() const
```

Границы Ctags · строки 72–72

```
72 Возвращает ErrorText
```

<a id="sym-264573"></a>

## UE::MeshPartition::FHeightmapImporter::GetMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 75 · function

```
AMeshPartition * UE::MeshPartition::FHeightmapImporter::GetMegaMesh() const
```

AST · строки 75–75

```
75 Возвращает MegaMesh
```

<a id="sym-264574"></a>

## UE::MeshPartition::FHeightmapImporter::GetSectionInfos

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 78 · prototype

```
UE_API TArray<FSectionInfo> UE::MeshPartition::FHeightmapImporter::GetSectionInfos(const FHeightmapImportParams & Params)
```

[Разбор связанной реализации](symbols-0263.md#sym-262429)

Комментарий исходника

```
Returns the sections that need to be generated based on a given set of parameters.
```

<a id="sym-264575"></a>

## UE::MeshPartition::FHeightmapImporter::BeginLoadHeightmapFile

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 81 · prototype

```
UE_API bool UE::MeshPartition::FHeightmapImporter::BeginLoadHeightmapFile()
```

[Разбор связанной реализации](symbols-0263.md#sym-262430)

<a id="sym-264576"></a>

## UE::MeshPartition::FHeightmapImporter::SaveActorPackages

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 82 · prototype

```
UE_API void UE::MeshPartition::FHeightmapImporter::SaveActorPackages(const TArray<TWeakObjectPtr<AActor>> & InActorsToSave)
```

[Разбор связанной реализации](symbols-0263.md#sym-262437)

<a id="sym-264577"></a>

## UE::MeshPartition::FHeightmapImporter::CancelAndWait

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 85 · prototype

```
UE_API void UE::MeshPartition::FHeightmapImporter::CancelAndWait()
```

[Разбор связанной реализации](symbols-0263.md#sym-262440)

Комментарий исходника

```
Cancel and block until all outstanding tasks are finished executing.
```

<a id="sym-264578"></a>

## UE::MeshPartition::FHeightmapImporter::UnloadActors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionHeightmapImporter.h, строка 87 · prototype

```
UE_API void UE::MeshPartition::FHeightmapImporter::UnloadActors(const TArray<TWeakObjectPtr<AActor>> & InActorsToUnload) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262438)

<a id="sym-264579"></a>

## UE::MeshPartition::AInteractiveSection::AInteractiveSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 44 · prototype

```
UE_API UE::MeshPartition::AInteractiveSection::AInteractiveSection()
```

[Разбор связанной реализации](symbols-0263.md#sym-262460)

<a id="sym-264580"></a>

## UE::MeshPartition::AInteractiveSection::Tick

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 47 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0263.md#sym-262461)

Комментарий исходника

```
AActor Implementation
```

<a id="sym-264581"></a>

## UE::MeshPartition::AInteractiveSection::ShouldTickIfViewportsOnly

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 48 · function

```
bool UE::MeshPartition::AInteractiveSection::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-264582"></a>

## UE::MeshPartition::AInteractiveSection::Update

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 51 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::Update()
```

[Разбор связанной реализации](symbols-0263.md#sym-262462)

<a id="sym-264583"></a>

## UE::MeshPartition::AInteractiveSection::SetParent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 52 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::SetParent(AMeshPartition * InMegaMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262463)

<a id="sym-264584"></a>

## UE::MeshPartition::AInteractiveSection::GetMegaMeshEditorComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 54 · prototype

```
UE_API UMeshPartitionEditorComponent * UE::MeshPartition::AInteractiveSection::GetMegaMeshEditorComponent() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262464)

<a id="sym-264585"></a>

## UE::MeshPartition::AInteractiveSection::GetInteractiveModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 57 · function

```
const TArray<TObjectPtr<MeshPartition::UModifierComponent>> & UE::MeshPartition::AInteractiveSection::GetInteractiveModifiers() const
```

Границы Ctags · строки 57–57

```
57 Возвращает InteractiveModifiers
```

<a id="sym-264586"></a>

## UE::MeshPartition::AInteractiveSection::SetInteractiveModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 64 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::SetInteractiveModifiers(const TArray<MeshPartition::UModifierComponent * > & InModifiers,MeshPartition::FBuilderSettings && InSettings)
```

[Разбор связанной реализации](symbols-0263.md#sym-262465)

Комментарий исходника

```
Setup the current interactive modifier to be used by this interactive section.
@param InModifiers The modifiers to setup.
@param InSettings The settings used to build the initial base on top of which to apply the interactive modifier.
```

<a id="sym-264587"></a>

## UE::MeshPartition::AInteractiveSection::ClearInteractiveModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 67 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::ClearInteractiveModifiers()
```

[Разбор связанной реализации](symbols-0263.md#sym-262467)

Комментарий исходника

```
Resets the current interactive modifiers for this interactive section. Cancelling all pending tasks if possible.
```

<a id="sym-264588"></a>

## UE::MeshPartition::AInteractiveSection::OnModifierChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 70 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::OnModifierChanged()
```

[Разбор связанной реализации](symbols-0263.md#sym-262468)

Комментарий исходника

```
Called when the current interactive modifier changed to update the interactive section.
```

<a id="sym-264589"></a>

## UE::MeshPartition::AInteractiveSection::InteractiveSectionBaseFilter

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 78 · prototype

```
UE_API FModifierFilterFunc UE::MeshPartition::AInteractiveSection::InteractiveSectionBaseFilter(const TArray<MeshPartition::UModifierComponent * > & InModifiers,TConstArrayView<FName> InTypePriorities)
```

[Разбор связанной реализации](symbols-0263.md#sym-262470)

Комментарий исходника

```
Will filter any modifiers that should be applied after the provided modifiers. Will also filter all provided modifiers.
@param InModifiers The modifiers that will be applied on top of the base.
@param InTypePriorities The type priorities to use.
@return A FModifierFilterFunc to be used in the builder.
```

<a id="sym-264590"></a>

## UE::MeshPartition::AInteractiveSection::AddModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 84 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::AddModifier(MeshPartition::UModifierComponent * InModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262473)

Комментарий исходника

```
Adds a modifier to the list of managed interactive modifiers.
@param InModifier The modifier to add.
```

<a id="sym-264591"></a>

## UE::MeshPartition::AInteractiveSection::RemoveModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 90 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::RemoveModifier(MeshPartition::UModifierComponent * InModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262474)

Комментарий исходника

```
Removes a modifier to the list of managed interactive modifiers.
@param InModifier The modifier to remove.
```

<a id="sym-264592"></a>

## UE::MeshPartition::AInteractiveSection::IsInteractiveSectionActive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 93 · function

```
bool UE::MeshPartition::AInteractiveSection::IsInteractiveSectionActive() const
```

Результат определяет оператор != для левого операнда State и правого операнда EInteractiveSectionState::Initialized.

AST · строки 93–93

```
93 Возвращает State != EInteractiveSectionState::Initialized
```

<a id="sym-264593"></a>

## UE::MeshPartition::AInteractiveSection::GetMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 95 · function

```
UMaterialInstanceDynamic * UE::MeshPartition::AInteractiveSection::GetMaterialInstance() const
```

AST · строки 95–95

```
95 Возвращает MaterialInstance
```

<a id="sym-264594"></a>

## UE::MeshPartition::AInteractiveSection::SetMaterialInstance

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 96 · function

```
void UE::MeshPartition::AInteractiveSection::SetMaterialInstance(UMaterialInstanceDynamic * InMaterialInstance)
```

Выполняет присваивание MaterialInstance из InMaterialInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в MaterialInstance значение InMaterialInstance
```

<a id="sym-264595"></a>

## UE::MeshPartition::AInteractiveSection::UpdateBuildingBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 100 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::UpdateBuildingBase()
```

[Разбор связанной реализации](symbols-0263.md#sym-262475)

Комментарий исходника

```
Will transition and launch the preparing base task if building the initial base task completed.
```

<a id="sym-264596"></a>

## UE::MeshPartition::AInteractiveSection::UpdatePreparingBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 103 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::UpdatePreparingBase()
```

[Разбор связанной реализации](symbols-0263.md#sym-262477)

Комментарий исходника

```
Will transition and apply the current interactive modifier if preparing the base task completed.
```

<a id="sym-264597"></a>

## UE::MeshPartition::AInteractiveSection::UpdateBuildingPreviewMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 106 · prototype

```
UE_API void UE::MeshPartition::AInteractiveSection::UpdateBuildingPreviewMesh()
```

[Разбор связанной реализации](symbols-0263.md#sym-262478)

Комментарий исходника

```
Will transition and setup the mesh component with the built result if the preview mesh is available and copies are done.
```

<a id="sym-264598"></a>

## UE::MeshPartition::AInteractiveSection::GetCurrentSourceBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 109 · function

```
FMeshData & UE::MeshPartition::AInteractiveSection::GetCurrentSourceBase()
```

Возвращает результат индексирования BaseMeshes значением CurrentSourceBase. Проверка допустимости индекса внутри оператора [] зависит от типа BaseMeshes.

Границы Ctags · строки 109–109

```
109 Возвращает BaseMeshes[CurrentSourceBase]
```

<a id="sym-264599"></a>

## UE::MeshPartition::AInteractiveSection::GetCurrentCopySource

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 112 · function

```
FMeshData & UE::MeshPartition::AInteractiveSection::GetCurrentCopySource()
```

Границы Ctags · строки 112–112

```
112 Возвращает BaseMeshes[(CurrentSourceBase + 1) % 3]
```

<a id="sym-264600"></a>

## UE::MeshPartition::AInteractiveSection::GetCurrentCopyDestination

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 115 · function

```
FMeshData & UE::MeshPartition::AInteractiveSection::GetCurrentCopyDestination()
```

Границы Ctags · строки 115–115

```
115 Возвращает BaseMeshes[(CurrentSourceBase + 2) % 3]
```

<a id="sym-264601"></a>

## UE::MeshPartition::AInteractiveSection::RotateBaseMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionInteractiveSection.h, строка 118 · function

```
void UE::MeshPartition::AInteractiveSection::RotateBaseMeshes()
```

AST · строки 118–118

```
118 Записывает в CurrentSourceBase значение (CurrentSourceBase + 1) % 3
```

<a id="sym-264602"></a>

## UE::MeshPartition::MaterialExpression::CompilePickChannelTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 16 · prototype

```
int32 UE::MeshPartition::MaterialExpression::CompilePickChannelTexture(class FMaterialCompiler * Compiler,int32 InTextureCollection_IDX,int32 InChannelPage_IDX)
```

Реализация для этой записи пока не установлена.

<a id="sym-264603"></a>

## UE::MeshPartition::MaterialExpression::CompileFetchChannel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 17 · prototype

```
int32 UE::MeshPartition::MaterialExpression::CompileFetchChannel(class FMaterialCompiler * Compiler,int32 InTextureCollection_IDX,int32 InChannel_IDX)
```

[Разбор связанной реализации](symbols-0263.md#sym-262494)

<a id="sym-264604"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionResource::Compile

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 37 · prototype

```
int32 UE::MeshPartition::UMaterialExpressionMeshPartitionResource::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262488)

<a id="sym-264605"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetCaption

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 38 · prototype

```
void UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262489)

<a id="sym-264606"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetParameterExpressionId

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 41 · prototype

```
FGuid & UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetParameterExpressionId()
```

[Разбор связанной реализации](symbols-0263.md#sym-262490)

<a id="sym-264607"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionResource::CanReferenceTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 42 · function

```
bool UE::MeshPartition::UMaterialExpressionMeshPartitionResource::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-264608"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetReferencedTexture

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 43 · prototype

```
UObject * UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262487)

<a id="sym-264609"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetOutputType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 45 · function

```
uint32 UE::MeshPartition::UMaterialExpressionMeshPartitionResource::GetOutputType(int32 OutputIndex)
```

AST · строки 45–48

```
47 Возвращает MCT_Texture2DArray
```

<a id="sym-264610"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionTexcoord::Compile

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 62 · prototype

```
int32 UE::MeshPartition::UMaterialExpressionMeshPartitionTexcoord::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262496)

<a id="sym-264611"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionTexcoord::GetCaption

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 63 · prototype

```
void UE::MeshPartition::UMaterialExpressionMeshPartitionTexcoord::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262497)

<a id="sym-264612"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionTexcoord::GetOutputType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 66 · function

```
uint32 UE::MeshPartition::UMaterialExpressionMeshPartitionTexcoord::GetOutputType(int32 OutputIndex)
```

AST · строки 66–69

```
68 Возвращает MCT_Float2
```

<a id="sym-264613"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::Compile

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 83 · prototype

```
int32 UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262499)

<a id="sym-264614"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetInputValueType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 84 · prototype

```
EMaterialValueType UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262500)

<a id="sym-264615"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetOutputValueType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 85 · prototype

```
EMaterialValueType UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262501)

<a id="sym-264616"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetCaption

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 86 · prototype

```
void UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262502)

<a id="sym-264617"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetDefinitionChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 97 · prototype

```
TArray<FName> UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::GetDefinitionChannels() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262503)

Комментарий исходника

```
Retrieve the list of Channels available in the associated MeshPartitionDefinition
```

<a id="sym-264618"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::FindChannelIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 98 · prototype

```
int32 UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSample::FindChannelIndex(FName InChannel) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262504)

<a id="sym-264619"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::Compile

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 121 · prototype

```
int32 UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262506)

<a id="sym-264620"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::GetInputValueType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 122 · prototype

```
EMaterialValueType UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262507)

<a id="sym-264621"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::GetOutputValueType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 123 · prototype

```
EMaterialValueType UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262508)

<a id="sym-264622"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::GetCaption

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 124 · prototype

```
void UE::MeshPartition::UMaterialExpressionMeshPartitionChannelSampleIndex::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262509)

<a id="sym-264623"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::Compile

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 153 · prototype

```
int32 UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262511)

<a id="sym-264624"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::GetInputValueType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 154 · prototype

```
EMaterialValueType UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262512)

<a id="sym-264625"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::GetOutputValueType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 155 · prototype

```
EMaterialValueType UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262513)

<a id="sym-264626"></a>

## UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::GetCaption

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMaterialExpressionUtils.h, строка 156 · prototype

```
void UE::MeshPartition::UMaterialExpressionMeshPartitionInspector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262514)

<a id="sym-264627"></a>

## UE::MeshPartition::FilterHelpers::FindLayerPriorityIndexFromName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 20 · prototype

```
uint32 UE::MeshPartition::FilterHelpers::FindLayerPriorityIndexFromName(TConstArrayView<FName> InLayerStack,const FName & InLayerName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262515)

<a id="sym-264628"></a>

## UE::MeshPartition::FilterHelpers::FilterModifiersByLastLayerToBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 25 · prototype

```
FModifierFilterFunc UE::MeshPartition::FilterHelpers::FilterModifiersByLastLayerToBuild(const FName & InLastLayerToBuild,bool bInInclusive=true)
```

[Разбор связанной реализации](symbols-0263.md#sym-262516)

Комментарий исходника

```
Filters the list of modifier descriptors to remove any modifiers which belong in layers higher than the passed layer.
```

<a id="sym-264629"></a>

## UE::MeshPartition::FilterHelpers::FilterModifiersUntilSubpriorityWithinLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 30 · prototype

```
FModifierFilterFunc UE::MeshPartition::FilterHelpers::FilterModifiersUntilSubpriorityWithinLayer(const FName & InLastLayerToBuild,double InLastSubPriorityToBuild,bool bInInclusive=true)
```

[Разбор связанной реализации](symbols-0263.md#sym-262518)

Комментарий исходника

```
Filters the list of modifier descriptors to remove any modifiers which belong in layers higher than the passed layer and sub priority.
```

<a id="sym-264630"></a>

## UE::MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 35 · prototype

```
FModifierFilterFunc UE::MeshPartition::FilterHelpers::FilterModifiersByLastModifierToBuild(const MeshPartition::FModifierDesc & InModifierDescriptor,bool bInInclusive=true)
```

[Разбор связанной реализации](symbols-0263.md#sym-262524)

Комментарий исходника

```
Filters the list of modifier descriptors to remove any modifiers which are sorted after the passed modifier.
```

<a id="sym-264631"></a>

## UE::MeshPartition::FilterHelpers::FilterModifiersByIndexToBuild

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 40 · prototype

```
FModifierFilterFunc UE::MeshPartition::FilterHelpers::FilterModifiersByIndexToBuild(const uint32 & InIndexToBuild,bool bInInclusive)
```

[Разбор связанной реализации](symbols-0263.md#sym-262520)

Комментарий исходника

```
Filters the list of modifier descriptors to remove any modifiers which belong in layers higher than the passed layer index.
```

<a id="sym-264632"></a>

## UE::MeshPartition::FilterHelpers::FilterOnlyBaseModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 45 · prototype

```
FModifierFilterFunc UE::MeshPartition::FilterHelpers::FilterOnlyBaseModifiers()
```

[Разбор связанной реализации](symbols-0263.md#sym-262522)

Комментарий исходника

```
Filters the list of modifier descriptors to keep only the bases.
```

<a id="sym-264633"></a>

## UE::MeshPartition::Build::LaunchBuilds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 51 · prototype

```
TArray<MeshPartition::FBuildTaskHandle> UE::MeshPartition::Build::LaunchBuilds(const MeshPartition::FBuilderSettings & InSettings)
```

[Разбор связанной реализации](symbols-0263.md#sym-262565)

Комментарий исходника

```
Starts the async mesh build tasks.
```

<a id="sym-264634"></a>

## UE::MeshPartition::Build::Wait

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 54 · prototype

```
void UE::MeshPartition::Build::Wait(TConstArrayView<MeshPartition::FBuildTaskHandle> InTasks)
```

[Разбор связанной реализации](symbols-0263.md#sym-262563)

Комментарий исходника

```
Blocks the current thread until all async mesh build tasks are complete
```

<a id="sym-264635"></a>

## UE::MeshPartition::Build::AreAllTasksComplete

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 57 · prototype

```
bool UE::MeshPartition::Build::AreAllTasksComplete(TConstArrayView<MeshPartition::FBuildTaskHandle> InTasks)
```

[Разбор связанной реализации](symbols-0263.md#sym-262564)

Комментарий исходника

```
Returns true if all InTasks are completed.
```

<a id="sym-264636"></a>

## UE::MeshPartition::GridHelpers::ComputeLocalAnchor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 79 · prototype

```
FVector UE::MeshPartition::GridHelpers::ComputeLocalAnchor(const MeshPartition::FGridSettings & InGridSettings,const FTransform & InLocalToWorld)
```

[Разбор связанной реализации](symbols-0263.md#sym-262528)

Комментарий исходника

```
Returns the snap anchor in translated by the passed argument.
Translation-only: LocalAnchor = InGridSettings.WorldOriginOffset - InLocalToWorld.GetTranslation().
@param InGridSettings Grid configuration carrying the world-space WP origin.
@param InLocalToWorld The transform to offset the grid. Pass FTransform::Identity for non world space aligned splits.
@return The snap anchor expressed in the same space as the mesh bounds (mesh-local).
```

<a id="sym-264637"></a>

## UE::MeshPartition::GridHelpers::ComputeGridDimensions

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 93 · prototype

```
FGridDimensions UE::MeshPartition::GridHelpers::ComputeGridDimensions(const FBox & InBounds,const MeshPartition::FGridSettings & InGridSettings,const FTransform & InLocalToWorld)
```

[Разбор связанной реализации](symbols-0263.md#sym-262529)

Комментарий исходника

```
Computes grid dimensions from bounds and grid configuration.
Snaps bounds min to grid-aligned coordinate (floor) anchored on ComputeLocalAnchor(InGridSettings, InLocalToWorld),
then divides the snapped extents. With WorldOriginOffset=Zero and InLocalToWorld=Identity, this reproduces the
legacy world-zero-anchored snap. Pass the actor's LocalToWorld to align the lattice with a WP runtime grid even
when the MeshPartition actor is translated.
This is the single source of truth for grid dimension logic — used by both BuildSections and EstimateGridCells.
@param InBounds The bounding box to subdivide (mesh-local space when InLocalToWorld is the actor transform).
@param InGridSettings Grid configuration. CellSize must be > 0; bIs2D collapses Z into a single column; WorldOriginOffset offsets the lattice.
@param InLocalToWorld Actor transform used to shift WorldOriginOffset into the same space as InBounds. Pass FTransform::Identity for non world space aligned splits.
@return Grid dimensions including snapped origin, per-axis cell counts, and per-axis cell extent.
```

<a id="sym-264638"></a>

## UE::MeshPartition::GridHelpers::BuildGridCellMeshes

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 104 · prototype

```
TMap<FIntVector,MeshPartition::FMeshData> UE::MeshPartition::GridHelpers::BuildGridCellMeshes(const MeshPartition::FMeshData & InMesh,const MeshPartition::FGridSettings & InGridSettings,const FTransform & InLocalToWorld)
```

[Разбор связанной реализации](symbols-0263.md#sym-262530)

Комментарий исходника

```
Splits a mesh into grid-aligned cells and returns a map keyed by absolute world-space grid coordinates.
Each coordinate component = floor((cellLocalMin - LocalAnchor) / CellSize), making it independent of the input bounds.
Empty cells are excluded from the result.
@param InMesh The mesh to split.
@param InGridSettings Grid configuration. CellSize must be > 0; bIs2D collapses Z (all cells share Z=0; cell mesh spans full source Z range).
@param InLocalToWorld Actor transform used by ComputeLocalAnchor to align cells with a WP runtime grid. Pass FTransform::Identity for non world space aligned splits.
@return Map from absolute grid coordinate to cell mesh. Only non-empty cells are included.
```

<a id="sym-264639"></a>

## UE::MeshPartition::BuildHelpers::ShouldApplyBaseSimplificationForGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 115 · prototype

```
bool UE::MeshPartition::BuildHelpers::ShouldApplyBaseSimplificationForGroup(const MeshPartition::FModifierGroup & InGroup,const MeshPartition::FBuilderSettings & InSettings)
```

Комментарий исходника

```
Returns true if the base simplifications is enabled, taking into account the provided group and build settings.
@param InGroup The group to check.
@param InSettings The build settings associated with the provided group.
@return True if the base simplifications is enabled.
```

<a id="sym-264640"></a>

## UE::MeshPartition::BuildHelpers::ComputeBaseCacheKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 123 · prototype

```
FGuid UE::MeshPartition::BuildHelpers::ComputeBaseCacheKey(const MeshPartition::FModifierGroup & InGroup,const MeshPartition::FBuilderSettings & InSettings)
```

Комментарий исходника

```
Returns the cache key for the bases of the provided group, taking into account the build settings.
@param InGroup The group used to compute the cache key.
@param InSettings The build settings associated with the provided group.
@return An FGuid, representing the base cache key.
```

<a id="sym-264641"></a>

## UE::MeshPartition::BuildHelpers::ProcessModifierGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 132 · prototype

```
UE::Tasks::FTask UE::MeshPartition::BuildHelpers::ProcessModifierGroup(const MeshPartition::FBuilderSettings & InSettings,MeshPartition::FModifierGroup InModifierGroup,TSharedPtr<MeshPartition::FModifierTaskGraph> InTaskGraph)
```

Комментарий исходника

```
Collapses the modifier stack. Returning a modified FDynamicMesh3 provided as argument.
@param InSettings The build settings associated with the provided group
@param InModifierGroup The modifier group to process.
@param InTaskGraph The task graph used for the processing.
@return A processing task.
```

<a id="sym-264642"></a>

## UE::MeshPartition::BuildHelpers::InitializeModifierDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 137 · prototype

```
TArray<MeshPartition::FModifierDesc> UE::MeshPartition::BuildHelpers::InitializeModifierDescriptors(const MeshPartition::FBuilderSettings & InSettings)
```

[Разбор связанной реализации](symbols-0263.md#sym-262546)

<a id="sym-264643"></a>

## UE::MeshPartition::BuildHelpers::BuildSections

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 150 · prototype

```
TArray<MeshPartition::FMeshData> UE::MeshPartition::BuildHelpers::BuildSections(const MeshPartition::FMeshData & InMesh,const GridHelpers::FGridDimensions & InGridDimensions,const bool bInFilterEmptyMeshes)
```

[Разбор связанной реализации](symbols-0263.md#sym-262549)

Комментарий исходника

```
Splits the given mesh into multiple meshes according to pre-computed grid dimensions.
Callers compute FGridDimensions via GridHelpers::ComputeGridDimensions and pass it here -- this avoids
recomputing dimensions when the caller already needs them (e.g. BuildGridCellMeshes), and keeps BuildSections
agnostic of how the grid was resolved (FGridSettings, FTransform, future fields, ...).
@param InMesh The mesh to split.
@param InGridDimensions Pre-computed grid dimensions. Determines per-cell extent, count, and snapping origin.
@param bInFilterEmptyMeshes When true, empty cells are removed from the output; when false all cells are included.
@return An array containing the splitted mesh.
```

<a id="sym-264644"></a>

## UE::MeshPartition::BuildHelpers::SimplifyMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 160 · prototype

```
MeshPartition::FMeshData UE::MeshPartition::BuildHelpers::SimplifyMesh(const MeshPartition::FMeshData & InSourceMesh,const float InEdgeLength,const bool bInTransferAttributes,const bool bTransferNormals)
```

[Разбор связанной реализации](symbols-0263.md#sym-262556)

Комментарий исходника

```
Produces a simplified version of the input mesh by collapsing edges whose lengths fall below the requested tolerance.
@param InSourceMesh          The source mesh to simplify.
@param InEdgeLength          Target edge-length tolerance in Unreal units.
@param bInTransferAttributes If true, per-element attributes are propagated to the simplified mesh.
@param bTransferNormals 		If true, normals will be propagated to the simplified mesh.
@return A new mesh containing the simplified geometry.
```

<a id="sym-264645"></a>

## UE::MeshPartition::FMeshBuilder::FMeshBuilder

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 178 · prototype

```
UE::MeshPartition::FMeshBuilder::FMeshBuilder()
```

[Разбор связанной реализации](symbols-0263.md#sym-262584)

<a id="sym-264646"></a>

## UE::MeshPartition::FMeshBuilder::Build

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 185 · prototype

```
MeshPartition::FBuildTaskHandle UE::MeshPartition::FMeshBuilder::Build(const MeshPartition::FBuilderSettings & InSettings,const MeshPartition::FModifierGroup & InModifierGroup,bool bAllowDDC)
```

Комментарий исходника

```
Start the async mesh build task or returns a result from its internal cache.
```

<a id="sym-264647"></a>

## UE::MeshPartition::FMeshBuilder::Cancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 190 · prototype

```
void UE::MeshPartition::FMeshBuilder::Cancel(const TSharedPtr<MeshPartition::FBuildTask> & InBuildTask)
```

[Разбор связанной реализации](symbols-0263.md#sym-262588)

Комментарий исходника

```
Cancel an in flight async mesh build task.
```

<a id="sym-264648"></a>

## UE::MeshPartition::FMeshBuilder::ClearCache

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 195 · prototype

```
void UE::MeshPartition::FMeshBuilder::ClearCache()
```

[Разбор связанной реализации](symbols-0263.md#sym-262587)

Комментарий исходника

```
Clears the internal cache.
```

<a id="sym-264649"></a>

## UE::MeshPartition::FMeshBuilder::GetCacheTotalMemoryUsageMB

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 200 · prototype

```
double UE::MeshPartition::FMeshBuilder::GetCacheTotalMemoryUsageMB() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262585)

Комментарий исходника

```
Returns the total size used by the cache (Mesh + Spatial)
```

<a id="sym-264650"></a>

## UE::MeshPartition::FMeshBuilder::Build_Internal

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 206 · prototype

```
MeshPartition::FBuildTaskHandle UE::MeshPartition::FMeshBuilder::Build_Internal(const MeshPartition::FBuilderSettings & InSettings,MeshPartition::FModifierGroup && InModifierGroup,bool bAllowDDC)
```

Комментарий исходника

```
Start the async mesh build task or returns a result from its internal cache.  This version can be called on any thread, and requires the modifier group to be prepared ahead of time.
```

<a id="sym-264651"></a>

## UE::MeshPartition::FMeshBuilder::QueryCache

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 208 · prototype

```
bool UE::MeshPartition::FMeshBuilder::QueryCache(const MeshPartition::FBuilderSettings & InSettings,FBlake3Hash InKey,MeshPartition::FBuildTaskHandle & OutHandle)
```

[Разбор связанной реализации](symbols-0263.md#sym-262589)

<a id="sym-264652"></a>

## UE::MeshPartition::FMeshBuilder::EnforceMemoryBudget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilder.h, строка 209 · prototype

```
void UE::MeshPartition::FMeshBuilder::EnforceMemoryBudget()
```

[Разбор связанной реализации](symbols-0263.md#sym-262586)

<a id="sym-264653"></a>

## UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 117 · prototype

```
UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264654"></a>

## UE::MeshPartition::FBuildTaskHandle::~FBuildTaskHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 118 · prototype

```
UE::MeshPartition::FBuildTaskHandle::~FBuildTaskHandle()
```

[Разбор связанной реализации](symbols-0263.md#sym-262567)

<a id="sym-264655"></a>

## UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 119 · prototype

```
UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle(MeshPartition::FBuildTaskHandle && InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-264656"></a>

## UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 120 · prototype

```
UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle(const MeshPartition::FBuildTaskHandle & InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-264657"></a>

## UE::MeshPartition::FBuildTaskHandle::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 121 · prototype

```
FBuildTaskHandle & UE::MeshPartition::FBuildTaskHandle::operator =(const MeshPartition::FBuildTaskHandle & InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-264658"></a>

## UE::MeshPartition::FBuildTaskHandle::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 122 · prototype

```
FBuildTaskHandle & UE::MeshPartition::FBuildTaskHandle::operator =(MeshPartition::FBuildTaskHandle && InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-264659"></a>

## UE::MeshPartition::FBuildTaskHandle::Wait

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 124 · prototype

```
bool UE::MeshPartition::FBuildTaskHandle::Wait() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262573)

<a id="sym-264660"></a>

## UE::MeshPartition::FBuildTaskHandle::IsCompleted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 125 · prototype

```
bool UE::MeshPartition::FBuildTaskHandle::IsCompleted() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262574)

<a id="sym-264661"></a>

## UE::MeshPartition::FBuildTaskHandle::Cancel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 126 · prototype

```
void UE::MeshPartition::FBuildTaskHandle::Cancel()
```

[Разбор связанной реализации](symbols-0263.md#sym-262575)

<a id="sym-264662"></a>

## UE::MeshPartition::FBuildTaskHandle::IsCancelled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 128 · function

```
bool UE::MeshPartition::FBuildTaskHandle::IsCancelled() const
```

AST · строки 128–128

```
128 Возвращает bIsCancelled
```

<a id="sym-264663"></a>

## UE::MeshPartition::FBuildTaskHandle::GetTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 129 · function

```
const TSharedPtr<MeshPartition::FBuildTask> & UE::MeshPartition::FBuildTaskHandle::GetTask() const
```

Границы Ctags · строки 129–129

```
129 Возвращает Task
```

<a id="sym-264664"></a>

## UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 134 · prototype

```
UE::MeshPartition::FBuildTaskHandle::FBuildTaskHandle(const TSharedPtr<MeshPartition::FBuildTask> & InBuildTask)
```

[Разбор связанной реализации](symbols-0263.md#sym-262566)

<a id="sym-264665"></a>

## UE::MeshPartition::FBuildTaskHandle::Release

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 135 · prototype

```
void UE::MeshPartition::FBuildTaskHandle::Release(const TSharedPtr<MeshPartition::FBuildTask> & InTask,bool bCancel)
```

[Разбор связанной реализации](symbols-0263.md#sym-262572)

<a id="sym-264666"></a>

## UE::MeshPartition::FBuildTask::GetTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 149 · function

```
const FTransform & UE::MeshPartition::FBuildTask::GetTransform() const
```

Границы Ctags · строки 149–149

```
149 Возвращает Transform
```

<a id="sym-264667"></a>

## UE::MeshPartition::FBuildTask::GetGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 150 · function

```
const MeshPartition::FModifierGroup & UE::MeshPartition::FBuildTask::GetGroup() const
```

Границы Ctags · строки 150–150

```
150 Возвращает Group
```

<a id="sym-264668"></a>

## UE::MeshPartition::FBuildTask::GetByteCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 151 · function

```
const SIZE_T UE::MeshPartition::FBuildTask::GetByteCount() const
```

AST · строки 151–151

```
151 Возвращает MeshByteCount + SpatialByteCount
```

<a id="sym-264669"></a>

## UE::MeshPartition::FBuildTask::GetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 153 · prototype

```
TSharedPtr<const FMeshData> UE::MeshPartition::FBuildTask::GetMesh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-264670"></a>

## UE::MeshPartition::FBuildTask::GetMutableMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 154 · prototype

```
TSharedPtr<FMeshData> UE::MeshPartition::FBuildTask::GetMutableMesh()
```

Реализация для этой записи пока не установлена.

<a id="sym-264671"></a>

## UE::MeshPartition::FBuildTask::GetSpatial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 156 · prototype

```
TSharedPtr<const FMeshABBTree3> UE::MeshPartition::FBuildTask::GetSpatial() const
```

Реализация для этой записи пока не установлена.

<a id="sym-264672"></a>

## UE::MeshPartition::FBuildTask::GetSectionChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 158 · prototype

```
TSharedPtr<const MeshPartition::FSectionChannels> UE::MeshPartition::FBuildTask::GetSectionChannels() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262581)

<a id="sym-264673"></a>

## UE::MeshPartition::FBuildTask::CreateHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 160 · prototype

```
MeshPartition::FBuildTaskHandle UE::MeshPartition::FBuildTask::CreateHandle()
```

[Разбор связанной реализации](symbols-0263.md#sym-262576)

<a id="sym-264674"></a>

## UE::MeshPartition::FBuildTask::GetBuildPerfStats

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 162 · prototype

```
MeshPartition::FBuildPerfStats UE::MeshPartition::FBuildTask::GetBuildPerfStats() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262577)

<a id="sym-264675"></a>

## UE::MeshPartition::FBuildTask::Wait

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshBuilderCommon.h, строка 164 · prototype

```
bool UE::MeshPartition::FBuildTask::Wait() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262582)

<a id="sym-264676"></a>

## UE::MeshPartition::AddMeshSkirt

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshSkirt.h, строка 54 · prototype

```
UE_API void UE::MeshPartition::AddMeshSkirt(FMeshData & InOutMeshData,const FMeshSkirtSettings & InSettings)
```

[Разбор связанной реализации](symbols-0263.md#sym-262607)

<a id="sym-264677"></a>

## UE::MeshPartition::ENUM_CLASS_FLAGS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 36 · prototype

```
UE::MeshPartition::ENUM_CLASS_FLAGS(EMeshViewComponents)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-264678"></a>

## UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 47 · prototype

```
UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh(const FMeshData & InSourceMesh,const TArray<int> & InTriangles,TSet<Geometry::FIndex2i> && InEdgesOnSubmeshBoundary)
```

[Разбор связанной реализации](symbols-0263.md#sym-262614)

<a id="sym-264679"></a>

## UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 49 · function

```
UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-264680"></a>

## UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 50 · prototype

```
UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh(const FDynamicSubmesh & InOther)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264681"></a>

## UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 51 · prototype

```
UE::MeshPartition::FDynamicSubmesh::FDynamicSubmesh(FDynamicSubmesh && InOther)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264682"></a>

## UE::MeshPartition::FDynamicSubmesh::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 52 · prototype

```
FDynamicSubmesh & UE::MeshPartition::FDynamicSubmesh::operator =(const FDynamicSubmesh & InOther)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-264683"></a>

## UE::MeshPartition::FDynamicSubmesh::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 53 · prototype

```
FDynamicSubmesh & UE::MeshPartition::FDynamicSubmesh::operator =(FDynamicSubmesh && InOther)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-264684"></a>

## UE::MeshPartition::FDynamicSubmesh::GetSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 55 · function

```
const Geometry::FDynamicMesh3 & UE::MeshPartition::FDynamicSubmesh::GetSubmesh() const
```

Границы Ctags · строки 55–55

```
55 Возвращает Mesh
```

<a id="sym-264685"></a>

## UE::MeshPartition::FDynamicSubmesh::GetSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 56 · function

```
Geometry::FDynamicMesh3 & UE::MeshPartition::FDynamicSubmesh::GetSubmesh()
```

Границы Ctags · строки 56–56

```
56 Возвращает Mesh
```

<a id="sym-264686"></a>

## UE::MeshPartition::FDynamicSubmesh::MapVertexToSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 58 · function

```
int UE::MeshPartition::FDynamicSubmesh::MapVertexToSubmesh(int VertexID) const
```

Возвращает результат VertexMap.GetTo с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает VertexMap.GetTo(VertexID)
```

<a id="sym-264687"></a>

## UE::MeshPartition::FDynamicSubmesh::VertexExistsInBaseMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 60 · prototype

```
bool UE::MeshPartition::FDynamicSubmesh::VertexExistsInBaseMesh(int VertexID) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262616)

<a id="sym-264688"></a>

## UE::MeshPartition::FDynamicSubmesh::MapVertexToBaseMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 61 · function

```
int UE::MeshPartition::FDynamicSubmesh::MapVertexToBaseMesh(int VertexID) const
```

Возвращает результат VertexMap.GetFrom с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает VertexMap.GetFrom(VertexID)
```

<a id="sym-264689"></a>

## UE::MeshPartition::FDynamicSubmesh::RemapToParentMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 63 · prototype

```
void UE::MeshPartition::FDynamicSubmesh::RemapToParentMesh(const FMeshData & InNewSourceMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262617)

<a id="sym-264690"></a>

## UE::MeshPartition::FDynamicSubmesh::GetSubmeshInternalBoundaryEdges

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 65 · prototype

```
bool UE::MeshPartition::FDynamicSubmesh::GetSubmeshInternalBoundaryEdges(TSet<int> & OutSubmeshInternalBoundaryEdges) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262619)

<a id="sym-264691"></a>

## UE::MeshPartition::FDynamicSubmesh::GetByteCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 67 · function

```
SIZE_T UE::MeshPartition::FDynamicSubmesh::GetByteCount() const
```

AST · строки 67–73

```
69 Возвращает Mesh.GetByteCount() + VertexMap.GetAllocatedSize() + TriangleMap.GetAllocatedSize() + EdgesOnSubmeshBoundary.GetAllocatedSize()
```

<a id="sym-264692"></a>

## UE::MeshPartition::FDynamicSubmesh::GetSubmeshWeightLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 77 · prototype

```
TMap<FName,Geometry::FDynamicMeshWeightAttribute * > UE::MeshPartition::FDynamicSubmesh::GetSubmeshWeightLayers()
```

[Разбор связанной реализации](symbols-0263.md#sym-262620)

<a id="sym-264693"></a>

## UE::MeshPartition::FMeshView::FMeshView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 102 · prototype

```
UE::MeshPartition::FMeshView::FMeshView()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264694"></a>

## UE::MeshPartition::FMeshView::FMeshView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 105 · prototype

```
UE::MeshPartition::FMeshView::FMeshView(FMeshData * InMesh,FBox InBounds,EMeshViewComponents InReadComponents,EMeshViewComponents InWriteComponents,const TArray<FName> & InUsedChannels)
```

[Разбор связанной реализации](symbols-0263.md#sym-262621)

Комментарий исходника

```
@param InBounds The bounds over which we colllect the view data. Expected to be in the local space of the input mesh.
```

<a id="sym-264695"></a>

## UE::MeshPartition::FMeshView::FMeshView

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 106 · prototype

```
UE::MeshPartition::FMeshView::FMeshView(const FMeshView &)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264696"></a>

## UE::MeshPartition::FMeshView::operator =

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 107 · prototype

```
FMeshView & UE::MeshPartition::FMeshView::operator =(const FMeshView &)
```

Явное объявление · строки 107–107

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-264697"></a>

## UE::MeshPartition::FMeshView::Compare

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 109 · prototype

```
bool UE::MeshPartition::FMeshView::Compare(const FMeshView & InOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-264698"></a>

## UE::MeshPartition::FMeshView::GetVertexPos

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 112 · prototype

```
FVector3d UE::MeshPartition::FMeshView::GetVertexPos(int InVertexIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262625)

Комментарий исходника

```
Returns the vertex position of the base mesh for a given vertex index.
```

<a id="sym-264699"></a>

## UE::MeshPartition::FMeshView::GetVertexAttributeWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 115 · prototype

```
float UE::MeshPartition::FMeshView::GetVertexAttributeWeight(FName InChannelName,int InVertexIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262626)

Комментарий исходника

```
Returns the weight of the vertex attribute for the requested channel.
```

<a id="sym-264700"></a>

## UE::MeshPartition::FMeshView::GetVertexUV

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 117 · prototype

```
FVector2f UE::MeshPartition::FMeshView::GetVertexUV(int InVertexIndex,int InUVChannelIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262627)

<a id="sym-264701"></a>

## UE::MeshPartition::FMeshView::SetVertexPos

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 120 · prototype

```
void UE::MeshPartition::FMeshView::SetVertexPos(int InVertexIndex,FVector3d InNewVertexPos)
```

[Разбор связанной реализации](symbols-0263.md#sym-262628)

Комментарий исходника

```
Sets the vertex position in the base mesh for a given vertex index.
```

<a id="sym-264702"></a>

## UE::MeshPartition::FMeshView::SetVertexAttributeWeight

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 123 · prototype

```
void UE::MeshPartition::FMeshView::SetVertexAttributeWeight(FName InChannelName,int InVertexIndex,float InNewVertexWeight)
```

[Разбор связанной реализации](symbols-0263.md#sym-262630)

Комментарий исходника

```
Sets the weight of the vertex attribute for the requested channel.
```

<a id="sym-264703"></a>

## UE::MeshPartition::FMeshView::SetVertexUV

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 125 · prototype

```
void UE::MeshPartition::FMeshView::SetVertexUV(int InVertexIndex,FVector2f InNewVertexUV,int InUVChannelIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262629)

<a id="sym-264704"></a>

## UE::MeshPartition::FMeshView::VertexCount

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 127 · function

```
int UE::MeshPartition::FMeshView::VertexCount() const
```

AST · строки 127–131

```
129 Вызывает ensureMsgf(EnumHasAnyFlags(ReadComponents, EMeshViewComponents::VertexPos | EMeshViewComponents::DynamicSubmesh), TEXT("Attempted to retrieve vertex ids but mesh view components doesn't contain vertex data"))
130 Возвращает VertexIDs.Num()
```

<a id="sym-264705"></a>

## UE::MeshPartition::FMeshView::GetSubmesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 137 · function

```
const Geometry::FDynamicMesh3 & UE::MeshPartition::FMeshView::GetSubmesh() const
```

Границы Ctags · строки 137–141

```
139 Вызывает ensureMsgf(EnumHasAnyFlags(ReadComponents, EMeshViewComponents::DynamicSubmesh), TEXT("Attempted to retrieve mesh from view but mesh view components doesn't contain dynamic mesh data"))
140 Возвращает Submesh.GetSubmesh()
```

<a id="sym-264706"></a>

## UE::MeshPartition::FMeshView::GetSubmeshMutable

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 147 · function

```
Geometry::FDynamicMesh3 & UE::MeshPartition::FMeshView::GetSubmeshMutable()
```

Границы Ctags · строки 147–151

```
149 Вызывает ensureMsgf(EnumHasAnyFlags(WriteComponents, EMeshViewComponents::DynamicSubmesh), TEXT("Attempted to retrieve mesh from view but mesh view components doesn't contain dynamic mesh data"))
150 Возвращает Submesh.GetSubmesh()
```

<a id="sym-264707"></a>

## UE::MeshPartition::FMeshView::GetSubmeshVID

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 153 · function

```
int UE::MeshPartition::FMeshView::GetSubmeshVID(int InVertexIndex) const
```

AST · строки 153–158

```
155 Вызывает ensure(EnumHasAnyFlags(ReadComponents | WriteComponents, EMeshViewComponents::DynamicSubmesh))
156 Объявляет — const int VertexID = VertexIDs[InVertexIndex];
157 Возвращает Submesh.MapVertexToSubmesh(VertexID)
```

<a id="sym-264708"></a>

## UE::MeshPartition::FMeshView::GetSubmeshInternalBoundaryEdges

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 166 · prototype

```
bool UE::MeshPartition::FMeshView::GetSubmeshInternalBoundaryEdges(TSet<int32> & OutSubmeshEIDs) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262633)

Комментарий исходника

```
Gets the edges in the submesh that have a neighboring triangle in the base mesh. If an edge in this set
 were to be split, it would create a crack when merging the submesh back, because the new vertex will not
 be in the base mesh version of the edge.
@return True if successul (we found all edge correspondences we expected)
```

<a id="sym-264709"></a>

## UE::MeshPartition::FMeshView::GetMemoryUsageMB

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 171 · prototype

```
double UE::MeshPartition::FMeshView::GetMemoryUsageMB() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262634)

Комментарий исходника

```
Returns the current memory usage of this mesh view in megabytes.
```

<a id="sym-264710"></a>

## UE::MeshPartition::FMeshView::Build

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 178 · prototype

```
void UE::MeshPartition::FMeshView::Build()
```

[Разбор связанной реализации](symbols-0263.md#sym-262623)

Комментарий исходника

```
Builds the mesh view of a dynamic mesh, collecting all the attributes from the ReadComponents that are within the set bounds of the view.
```

<a id="sym-264711"></a>

## UE::MeshPartition::FMeshView::RemapParentMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 184 · prototype

```
void UE::MeshPartition::FMeshView::RemapParentMesh(FMeshData * InNewMeshInternal)
```

[Разбор связанной реализации](symbols-0263.md#sym-262624)

Комментарий исходника

```
Remaps all internal data structures which reference a specific base DynamicMesh to point to the new dynamic mesh.
This is used to retarged the mesh view output data so it can be applied to a new base mesh.
```

<a id="sym-264712"></a>

## UE::MeshPartition::FMeshView::Writeback

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 189 · prototype

```
void UE::MeshPartition::FMeshView::Writeback()
```

[Разбор связанной реализации](symbols-0263.md#sym-262631)

Комментарий исходника

```
Applies any writes made to the view by a modifier back to the internal mesh.
```

<a id="sym-264713"></a>

## UE::MeshPartition::FMeshView::Release

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionMeshView.h, строка 194 · prototype

```
void UE::MeshPartition::FMeshView::Release()
```

[Разбор связанной реализации](symbols-0263.md#sym-262632)

Комментарий исходника

```
Release any memory held by this mesh view.
```

<a id="sym-264714"></a>

## UE::MeshPartition::AModifierActor::AModifierActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierActor.h, строка 28 · prototype

```
UE_API UE::MeshPartition::AModifierActor::AModifierActor()
```

[Разбор связанной реализации](symbols-0263.md#sym-262639)

<a id="sym-264715"></a>

## UE::MeshPartition::UModifierActorFactory::SpawnActor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierActor.h, строка 44 · prototype

```
UE_API AActor * UE::MeshPartition::UModifierActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0263.md#sym-262642)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-264716"></a>

## UE::MeshPartition::UModifierActorFactory::CanCreateActorFrom

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierActor.h, строка 45 · prototype

```
UE_API bool UE::MeshPartition::UModifierActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0263.md#sym-262641)

<a id="sym-264717"></a>

## UE::MeshPartition::UModifierActorFactory::GetDefaultActorLabel

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierActor.h, строка 46 · prototype

```
UE_API FString UE::MeshPartition::UModifierActorFactory::GetDefaultActorLabel(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262643)

<a id="sym-264718"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 22 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-264719"></a>

## UE::MeshPartition::MegaMeshModifierComponentLocals::SetSpriteSize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 38 · prototype

```
void UE::MeshPartition::MegaMeshModifierComponentLocals::SetSpriteSize(float Size)
```

[Разбор связанной реализации](symbols-0263.md#sym-262654)

Комментарий исходника

```
for friending
```

<a id="sym-264720"></a>

## UE::MeshPartition::MegaMeshModifierComponentLocals::SetSpritePath

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 39 · prototype

```
void UE::MeshPartition::MegaMeshModifierComponentLocals::SetSpritePath(const FString & Path)
```

[Разбор связанной реализации](symbols-0263.md#sym-262652)

<a id="sym-264721"></a>

## UE::MeshPartition::FPriorityLayerName::FPriorityLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 51 · prototype

```
UE::MeshPartition::FPriorityLayerName::FPriorityLayerName()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264722"></a>

## UE::MeshPartition::FPriorityLayerName::FPriorityLayerName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 52 · function

```
UE::MeshPartition::FPriorityLayerName::FPriorityLayerName(const FName & NameIn)
```

AST · строки 52–52

```
52 Инициализирует — : FNameWrapper(NameIn)
52 Пустое тело функции.
```

<a id="sym-264723"></a>

## UE::MeshPartition::IModifierBackgroundOp::IModifierBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 65 · prototype

```
UE::MeshPartition::IModifierBackgroundOp::IModifierBackgroundOp(const FName & InOperationName)
```

[Разбор связанной реализации](symbols-0263.md#sym-262655)

<a id="sym-264724"></a>

## UE::MeshPartition::IModifierBackgroundOp::~IModifierBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 67 · function

```
UE::MeshPartition::IModifierBackgroundOp::~IModifierBackgroundOp()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-264725"></a>

## UE::MeshPartition::IModifierBackgroundOp::GetInstancesInBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 73 · prototype

```
void UE::MeshPartition::IModifierBackgroundOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-264726"></a>

## UE::MeshPartition::IModifierBackgroundOp::ApplyModifications

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 80 · prototype

```
void UE::MeshPartition::IModifierBackgroundOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceInfo) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-264727"></a>

## UE::MeshPartition::IModifierBackgroundOp::GetAsyncPrepareTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 82 · function

```
UE::Tasks::FTask UE::MeshPartition::IModifierBackgroundOp::GetAsyncPrepareTask() const
```

AST · строки 82–82

```
82 Возвращает AsyncPrepareTask
```

<a id="sym-264728"></a>

## UE::MeshPartition::IModifierBackgroundOp::GetOperationName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 84 · function

```
FName UE::MeshPartition::IModifierBackgroundOp::GetOperationName() const
```

AST · строки 84–84

```
84 Возвращает OperationName
```

<a id="sym-264729"></a>

## UE::MeshPartition::IModifierBackgroundOp::DisableDDCWrite

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 89 · prototype

```
bool UE::MeshPartition::IModifierBackgroundOp::DisableDDCWrite() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-264730"></a>

## UE::MeshPartition::IModifierBackgroundOp::GetMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 94 · function

```
TSharedPtr<const FDynamicMesh3> UE::MeshPartition::IModifierBackgroundOp::GetMesh() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–94

```
94 Возвращает nullptr
```

<a id="sym-264731"></a>

## UE::MeshPartition::IModifierBackgroundOp::GetMeshTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 98 · function

```
FTransform UE::MeshPartition::IModifierBackgroundOp::GetMeshTransform() const
```

AST · строки 98–98

```
98 Возвращает FTransform::Identity
```

<a id="sym-264732"></a>

## UE::MeshPartition::IModifierBackgroundOp::AddDefaultInstanceIfIntersects

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 102 · function

```
bool UE::MeshPartition::IModifierBackgroundOp::AddDefaultInstanceIfIntersects(const FBox & ModifierBounds,const FBox & QueryBounds,TArray<FInstanceInfo> & InstanceInfosOut)
```

AST · строки 102–115

```
104 Если (ModifierBounds.Intersect(QueryBounds))
106   Объявляет — FInstanceInfo Info;
107   Записывает в Info.Bounds значение ModifierBounds
108   Записывает в Info.InstanceID значение 0
109   Записывает в Info.ReadViewComponents значение EMeshViewComponents::VertexPos
110   Записывает в Info.WriteViewComponents значение EMeshViewComponents::VertexPos
111   Вызывает InstanceInfosOut.Add(Info)
112   Возвращает true
114 Возвращает false
```

<a id="sym-264733"></a>

## UE::MeshPartition::FPassthroughBackgroundOp::FPassthroughBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 128 · function

```
UE::MeshPartition::FPassthroughBackgroundOp::FPassthroughBackgroundOp(const FName & InOperationName)
```

AST · строки 128–128

```
128 Инициализирует — : MeshPartition::IModifierBackgroundOp(InOperationName)
128 Пустое тело функции.
```

<a id="sym-264734"></a>

## UE::MeshPartition::FPassthroughBackgroundOp::GetInstancesInBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 130 · function

```
void UE::MeshPartition::FPassthroughBackgroundOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

Передаёт управление AddDefaultInstanceIfIntersects с аргументами GlobalBounds, InBounds, OutInstanceInfos. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает AddDefaultInstanceIfIntersects(GlobalBounds, InBounds, OutInstanceInfos)
```

<a id="sym-264735"></a>

## UE::MeshPartition::FPassthroughBackgroundOp::ApplyModifications

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 135 · function

```
void UE::MeshPartition::FPassthroughBackgroundOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceDesc) const
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-264736"></a>

## UE::MeshPartition::FPassthroughBackgroundOp::DisableDDCWrite

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 139 · function

```
bool UE::MeshPartition::FPassthroughBackgroundOp::DisableDDCWrite() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-264737"></a>

## UE::MeshPartition::IBaseMeshProviderOp::IBaseMeshProviderOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 151 · function

```
UE::MeshPartition::IBaseMeshProviderOp::IBaseMeshProviderOp(const FName & InOperationName)
```

AST · строки 151–151

```
151 Инициализирует — : MeshPartition::IModifierBackgroundOp(InOperationName)
151 Пустое тело функции.
```

<a id="sym-264738"></a>

## UE::MeshPartition::IBaseMeshProviderOp::GetInstancesInBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 153 · function

```
void UE::MeshPartition::IBaseMeshProviderOp::GetInstancesInBounds(const FBox & InBounds,TArray<FInstanceInfo> & OutInstanceInfos) const
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-264739"></a>

## UE::MeshPartition::IBaseMeshProviderOp::ApplyModifications

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 160 · function

```
void UE::MeshPartition::IBaseMeshProviderOp::ApplyModifications(MeshPartition::FMeshView & InMeshView,const FTransform3d & InTransform,const FInstanceInfo & InInstanceInfo) const
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-264740"></a>

## UE::MeshPartition::IBaseMeshProviderOp::DisableDDCWrite

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 165 · function

```
bool UE::MeshPartition::IBaseMeshProviderOp::DisableDDCWrite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–165

```
165 Возвращает false
```

<a id="sym-264741"></a>

## UE::MeshPartition::UModifierComponent::UModifierComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 225 · prototype

```
UE_API UE::MeshPartition::UModifierComponent::UModifierComponent()
```

[Разбор связанной реализации](symbols-0263.md#sym-262656)

<a id="sym-264742"></a>

## UE::MeshPartition::UModifierComponent::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 228 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0263.md#sym-262657)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-264743"></a>

## UE::MeshPartition::UModifierComponent::IsEditorOnly

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 229 · function

```
bool UE::MeshPartition::UModifierComponent::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–229

```
229 Возвращает true
```

<a id="sym-264744"></a>

## UE::MeshPartition::UModifierComponent::PreEditChange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 230 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0263.md#sym-262658)

<a id="sym-264745"></a>

## UE::MeshPartition::UModifierComponent::PostEditChangeProperty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 232 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0263.md#sym-262659)

<a id="sym-264746"></a>

## UE::MeshPartition::UModifierComponent::PostDuplicate

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 233 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0263.md#sym-262662)

<a id="sym-264747"></a>

## UE::MeshPartition::UModifierComponent::PreEditUndo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 234 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-0263.md#sym-262660)

<a id="sym-264748"></a>

## UE::MeshPartition::UModifierComponent::PostEditUndo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 235 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0263.md#sym-262661)

<a id="sym-264749"></a>

## UE::MeshPartition::UModifierComponent::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 239 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0263.md#sym-262663)

Комментарий исходника

```
UActorComponent Implementation
```

<a id="sym-264750"></a>

## UE::MeshPartition::UModifierComponent::OnUnregister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 240 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0263.md#sym-262664)

<a id="sym-264751"></a>

## UE::MeshPartition::UModifierComponent::OnComponentDestroyed

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 241 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0263.md#sym-262665)

<a id="sym-264752"></a>

## UE::MeshPartition::UModifierComponent::CreateClassComponentDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 242 · prototype

```
UE_API TUniquePtr<FWorldPartitionComponentDesc> UE::MeshPartition::UModifierComponent::CreateClassComponentDesc() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262666)

<a id="sym-264753"></a>

## UE::MeshPartition::UModifierComponent::GetStreamingBoundsEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 243 · prototype

```
UE_API FBox UE::MeshPartition::UModifierComponent::GetStreamingBoundsEditor() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262668)

<a id="sym-264754"></a>

## UE::MeshPartition::UModifierComponent::GetComponentInstanceData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 244 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> UE::MeshPartition::UModifierComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262667)

<a id="sym-264755"></a>

## UE::MeshPartition::UModifierComponent::CalcBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 246 · prototype

```
UE_API FBoxSphereBounds UE::MeshPartition::UModifierComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262671)

Комментарий исходника

```
We need this for the SceneProxy to function properly.
```

<a id="sym-264756"></a>

## UE::MeshPartition::UModifierComponent::PostEditComponentMove

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 250 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::PostEditComponentMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0263.md#sym-262669)

Комментарий исходника

```
USceneComponent Implementation
```

<a id="sym-264757"></a>

## UE::MeshPartition::UModifierComponent::OnUpdateTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 251 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::OnUpdateTransform(EUpdateTransformFlags InUpdateTransformFlags,ETeleportType InTeleport)
```

[Разбор связанной реализации](symbols-0263.md#sym-262670)

<a id="sym-264758"></a>

## UE::MeshPartition::UModifierComponent::CreateSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 256 · prototype

```
UE_API FPrimitiveSceneProxy * UE::MeshPartition::UModifierComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0263.md#sym-262672)

<a id="sym-264759"></a>

## UE::MeshPartition::UModifierComponent::InitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 263 · function

```
void UE::MeshPartition::UModifierComponent::InitializeModifier()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-264760"></a>

## UE::MeshPartition::UModifierComponent::UninitializeModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 268 · function

```
void UE::MeshPartition::UModifierComponent::UninitializeModifier()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-264761"></a>

## UE::MeshPartition::UModifierComponent::PrepareResources

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 271 · prototype

```
void UE::MeshPartition::UModifierComponent::PrepareResources()
```

[Разбор связанной реализации](symbols-0263.md#sym-262673)

Комментарий исходника

```
Ensures any async resources required by this modifier are prepared.
```

<a id="sym-264762"></a>

## UE::MeshPartition::UModifierComponent::GetAsyncPrepareResourcesTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 273 · function

```
UE::Tasks::FTask UE::MeshPartition::UModifierComponent::GetAsyncPrepareResourcesTask() const
```

AST · строки 273–273

```
273 Возвращает {}
```

<a id="sym-264763"></a>

## UE::MeshPartition::UModifierComponent::MarkAsRegisteredWithMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 279 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::MarkAsRegisteredWithMeshPartition(const AMeshPartition * InMeshPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262675)

Комментарий исходника

```
Called by UMeshPartitionEditorComponent when gathering all of its modifiers to let the modifier know that
 it has been registered, so that it doesn't try to call OnModifierAssigned unnecessarily.
```

<a id="sym-264764"></a>

## UE::MeshPartition::UModifierComponent::GetAffectedMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 284 · prototype

```
UE_API AMeshPartition * UE::MeshPartition::UModifierComponent::GetAffectedMeshPartition() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262676)

Комментарий исходника

```
@return The MeshPartition currently affected by this modifier.
```

<a id="sym-264765"></a>

## UE::MeshPartition::UModifierComponent::GetMeshPartitionEditorComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 290 · prototype

```
UE_API UMeshPartitionEditorComponent * UE::MeshPartition::UModifierComponent::GetMeshPartitionEditorComponent() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262677)

Комментарий исходника

```
A helper to retrieve the parent AMeshPartition's UMeshPartitionEditorComponent. 
@return the UMeshPartitionEditorComponent used by the parent AMeshPartition.
```

<a id="sym-264766"></a>

## UE::MeshPartition::UModifierComponent::SetAffectedMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 296 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::SetAffectedMeshPartition(AMeshPartition * InMeshPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262678)

Комментарий исходника

```
Sets the MeshPartition to be affected by this modifier.
@param InMeshPartition to be affected by this modifier.
```

<a id="sym-264767"></a>

## UE::MeshPartition::UModifierComponent::BP_SetAffectedMegaMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 304 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::BP_SetAffectedMegaMesh(AMeshPartition * InMeshPartition)
```

[Разбор связанной реализации](symbols-0263.md#sym-262679)

Комментарий исходника

```
Sets the MeshPartition to be affected by this modifier.
@param InMeshParitition to be affected by this modifier.
```

<a id="sym-264768"></a>

## UE::MeshPartition::UModifierComponent::BindToNearestMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 310 · prototype

```
UE_API AActor * UE::MeshPartition::UModifierComponent::BindToNearestMeshPartition()
```

[Разбор связанной реализации](symbols-0263.md#sym-262680)

Комментарий исходника

```
Binds the modifier to the nearest MeshPartition in the world
@return Nearest attached actor of the bound mesh partition. Otherwise, nullptr if no valid mesh partition was found.
```

<a id="sym-264769"></a>

## UE::MeshPartition::UModifierComponent::BP_BindToNearestMeshPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 317 · prototype

```
UE_API AActor * UE::MeshPartition::UModifierComponent::BP_BindToNearestMeshPartition()
```

[Разбор связанной реализации](symbols-0263.md#sym-262684)

Комментарий исходника

```
Binds the modifier to the nearest MeshPartition.
@return Nearest attached actor of the bound mesh partition. Otherwise, nullptr if no valid mesh partition was found.
```

<a id="sym-264770"></a>

## UE::MeshPartition::UModifierComponent::GetPreviewSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 322 · function

```
MeshPartition::APreviewSection * UE::MeshPartition::UModifierComponent::GetPreviewSection() const
```

Возвращает результат PreviewSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает PreviewSection.Get()
```

<a id="sym-264771"></a>

## UE::MeshPartition::UModifierComponent::SetPreviewSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 328 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::SetPreviewSection(MeshPartition::APreviewSection * InPreviewSection)
```

[Разбор связанной реализации](symbols-0263.md#sym-262685)

Комментарий исходника

```
Sets the internal preview section. Meaning this base modifier is used to build the preview section.
@param InPreviewSection The preview section to set.
```

<a id="sym-264772"></a>

## UE::MeshPartition::UModifierComponent::IsFree

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 333 · function

```
bool UE::MeshPartition::UModifierComponent::IsFree() const
```

AST · строки 333–333

```
333 Возвращает !PreviewSection.IsValid()
```

<a id="sym-264773"></a>

## UE::MeshPartition::UModifierComponent::GetBaseGrowth

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 338 · function

```
const MeshPartition::FBaseGrowth & UE::MeshPartition::UModifierComponent::GetBaseGrowth() const
```

Границы Ctags · строки 338–338

```
338 Возвращает BaseGrowth
```

<a id="sym-264774"></a>

## UE::MeshPartition::UModifierComponent::SetBaseGrowth

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 344 · prototype

```
void UE::MeshPartition::UModifierComponent::SetBaseGrowth(const FBaseGrowth & InBaseGrowth)
```

[Разбор связанной реализации](symbols-0263.md#sym-262686)

Комментарий исходника

```
Sets the BaseGrowth structure, representing how a given modifier should grow the base bounds.
@param InBaseGrowth FBaseGrowth structure to set.
```

<a id="sym-264775"></a>

## UE::MeshPartition::UModifierComponent::GetType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 349 · function

```
const FName & UE::MeshPartition::UModifierComponent::GetType() const
```

Границы Ctags · строки 349–349

```
349 Возвращает Type
```

<a id="sym-264776"></a>

## UE::MeshPartition::UModifierComponent::GetPriority

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 354 · function

```
double UE::MeshPartition::UModifierComponent::GetPriority() const
```

AST · строки 354–354

```
354 Возвращает Priority
```

<a id="sym-264777"></a>

## UE::MeshPartition::UModifierComponent::SetPriority

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 355 · function

```
void UE::MeshPartition::UModifierComponent::SetPriority(const double InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–355

```
355 Записывает в Priority значение InPriority
```

<a id="sym-264778"></a>

## UE::MeshPartition::UModifierComponent::GetCacheKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 360 · function

```
const FGuid & UE::MeshPartition::UModifierComponent::GetCacheKey() const
```

Границы Ctags · строки 360–360

```
360 Возвращает CacheKey
```

<a id="sym-264779"></a>

## UE::MeshPartition::UModifierComponent::SetType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 366 · function

```
void UE::MeshPartition::UModifierComponent::SetType(const FName & InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–366

```
366 Записывает в Type значение InType
```

<a id="sym-264780"></a>

## UE::MeshPartition::UModifierComponent::SetIgnoreChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 372 · function

```
void UE::MeshPartition::UModifierComponent::SetIgnoreChanged(const bool bInIgnoreChanged)
```

Выполняет присваивание bIgnoreChanged из bInIgnoreChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в bIgnoreChanged значение bInIgnoreChanged
```

<a id="sym-264781"></a>

## UE::MeshPartition::UModifierComponent::ComputeCombinedBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 378 · function

```
FBox UE::MeshPartition::UModifierComponent::ComputeCombinedBounds() const
```

AST · строки 378–378

```
378 Возвращает Algo::Accumulate(ComputeBounds(), FBox())
```

<a id="sym-264782"></a>

## UE::MeshPartition::UModifierComponent::ComputeBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 386 · function

```
TArray<FBox> UE::MeshPartition::UModifierComponent::ComputeBounds() const
```

AST · строки 386–386

```
386 Возвращает { GetOwnerBounds(false) }
```

<a id="sym-264783"></a>

## UE::MeshPartition::UModifierComponent::UpdateLastAppliedBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 391 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::UpdateLastAppliedBounds()
```

[Разбор связанной реализации](symbols-0263.md#sym-262687)

Комментарий исходника

```
Last applied bounds is updated when the modifier is applied to the mesh so changes to those bounds can be tracked and updates can be triggered.
```

<a id="sym-264784"></a>

## UE::MeshPartition::UModifierComponent::IntersectsAnyBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 396 · prototype

```
UE_API bool UE::MeshPartition::UModifierComponent::IntersectsAnyBounds(TConstArrayView<FBox> InBoundsToTest) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262688)

Комментарий исходника

```
@return True if any of the input bounds intersects this modifiers bounds
```

<a id="sym-264785"></a>

## UE::MeshPartition::UModifierComponent::IsContiguous

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 401 · function

```
bool UE::MeshPartition::UModifierComponent::IsContiguous() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-264786"></a>

## UE::MeshPartition::UModifierComponent::BuildPropertyKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 409 · prototype

```
UE_API FName UE::MeshPartition::UModifierComponent::BuildPropertyKey(const FString & InModifierIndex,const FName & InKey)
```

[Разбор связанной реализации](symbols-0263.md#sym-262691)

Комментарий исходника

```
Builds a PropertyKey to be used in ActorDesc properties.
@param InModifierIndex The index of this modifier in the actor descriptor's list of modifiers.
@param InKey The key of the property.
@return A FName ready to be used in ActorDesc properties.
```

<a id="sym-264787"></a>

## UE::MeshPartition::UModifierComponent::OnChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 416 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::OnChanged(TConstArrayView<const FBox> InBoundingBoxes,EChangeType InChangeType)
```

Комментарий исходника

```
Called when the modifier changed and needs to be processed again. Will forward the call to the appropriate UMeshPartitionEditorComponent.
@param InBoundingBox The invalidated BoundingBox. Should encompass the whole actor.
@param bInChangeNondeterministicCacheKeys True will change the cache key (for modifiers with non-deterministic cache keys), invalidating any cached megamesh sections produced by the modifier.
```

<a id="sym-264788"></a>

## UE::MeshPartition::UModifierComponent::PropertyChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 422 · function

```
void UE::MeshPartition::UModifierComponent::PropertyChanged(FPropertyChangedEvent & InPropertyChangedEvent)
```

Границы Ctags · строки 422–422

```
422 Пустое тело функции.
```

<a id="sym-264789"></a>

## UE::MeshPartition::UModifierComponent::CreateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 429 · function

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::UModifierComponent::CreateBackgroundOp(const MeshPartition::EBuildType InBuildType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 429–429

```
429 Возвращает nullptr
```

<a id="sym-264790"></a>

## UE::MeshPartition::UModifierComponent::AllocateBackgroundOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 432 · function

```
TSharedPtr<T> UE::MeshPartition::UModifierComponent::AllocateBackgroundOp(const FName & InOpName,InArgs &&...Args) const
```

AST · строки 432–437

```
434 Объявляет — auto Result = MakeShared<T>(InOpName, Forward<InArgs>(Args)...);
435 Записывает в Result->AsyncPrepareTask значение GetAsyncPrepareResourcesTask()
436 Возвращает Result
```

<a id="sym-264791"></a>

## UE::MeshPartition::UModifierComponent::CanRender

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 442 · function

```
bool UE::MeshPartition::UModifierComponent::CanRender() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 442–442

```
442 Возвращает false
```

<a id="sym-264792"></a>

## UE::MeshPartition::UModifierComponent::PostBuildSectionMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 451 · function

```
void UE::MeshPartition::UModifierComponent::PostBuildSectionMesh(AActor * InSection,const MeshPartition::FMeshData & InBuiltMesh)
```

AST · строки 451–451

```
451 Пустое тело функции.
```

<a id="sym-264793"></a>

## UE::MeshPartition::UModifierComponent::PostProcessSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 459 · function

```
void UE::MeshPartition::UModifierComponent::PostProcessSection(AActor * InSection)
```

AST · строки 459–459

```
459 Пустое тело функции.
```

<a id="sym-264794"></a>

## UE::MeshPartition::UModifierComponent::GetComplexity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 466 · function

```
double UE::MeshPartition::UModifierComponent::GetComplexity() const
```

AST · строки 466–466

```
466 Возвращает 0.f
```

<a id="sym-264795"></a>

## UE::MeshPartition::UModifierComponent::GetComplexityMultiplier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 473 · function

```
float UE::MeshPartition::UModifierComponent::GetComplexityMultiplier() const
```

AST · строки 473–473

```
473 Возвращает 1.f
```

<a id="sym-264796"></a>

## UE::MeshPartition::UModifierComponent::IsBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 479 · function

```
bool UE::MeshPartition::UModifierComponent::IsBase() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 479–479

```
479 Возвращает false
```

<a id="sym-264797"></a>

## UE::MeshPartition::UModifierComponent::OnMegaMeshDefinitionChanged

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 485 · function

```
void UE::MeshPartition::UModifierComponent::OnMegaMeshDefinitionChanged(const UMeshPartitionDefinition * InDefinition)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-264798"></a>

## UE::MeshPartition::UModifierComponent::OnMegaMeshDefinitionModified

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 492 · function

```
void UE::MeshPartition::UModifierComponent::OnMegaMeshDefinitionModified(const UMeshPartitionDefinition * InDefinition,const FName & InPropertyName)
```

AST · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-264799"></a>

## UE::MeshPartition::UModifierComponent::SetIsTemporarilyHiddenInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 498 · function

```
void UE::MeshPartition::UModifierComponent::SetIsTemporarilyHiddenInEditor(const bool bInIsHidden)
```

AST · строки 498–498

```
498 Пустое тело функции.
```

<a id="sym-264800"></a>

## UE::MeshPartition::UModifierComponent::IsAffectedMeshPartitionPropertyName

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 500 · function

```
bool UE::MeshPartition::UModifierComponent::IsAffectedMeshPartitionPropertyName(const FName & InName)
```

AST · строки 500–500

```
500 Возвращает InName == GET_MEMBER_NAME_CHECKED(MeshPartition::UModifierComponent, AffectedMegaMesh)
```

<a id="sym-264801"></a>

## UE::MeshPartition::UModifierComponent::DrawVisualization

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 507 · function

```
void UE::MeshPartition::UModifierComponent::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

Границы Ctags · строки 507–507

```
507 Пустое тело функции.
```

<a id="sym-264802"></a>

## UE::MeshPartition::UModifierComponent::GetMegaMeshDefinitionChannels

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 514 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UModifierComponent::GetMegaMeshDefinitionChannels() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262693)

Комментарий исходника

```
Function collecting the current list of channels declared in the MegaMesh Definition
 This is used by the ui of any Modifier presenting a channel option.
```

<a id="sym-264803"></a>

## UE::MeshPartition::UModifierComponent::GetDefinitionPriorityLayers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 520 · prototype

```
UE_API TArray<FName> UE::MeshPartition::UModifierComponent::GetDefinitionPriorityLayers() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262694)

Комментарий исходника

```
Function collecting the current list of priority layers declared in the Mesh Partition Definition.
```

<a id="sym-264804"></a>

## UE::MeshPartition::UModifierComponent::SetPriorityLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 527 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::SetPriorityLayer(const FName PriorityLayer)
```

[Разбор связанной реализации](symbols-0263.md#sym-262695)

Комментарий исходника

```
Function setting the priority layer for this modifier from the declared priority layers
in the Mesh Partition Definition.
```

<a id="sym-264805"></a>

## UE::MeshPartition::UModifierComponent::GetPriorityLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 534 · prototype

```
UE_API FName UE::MeshPartition::UModifierComponent::GetPriorityLayer() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262696)

Комментарий исходника

```
Function getting the priority layer for this modifier from the declared priority layers
in the Mesh Partition Definition.
```

<a id="sym-264806"></a>

## UE::MeshPartition::UModifierComponent::EditorUnselectedModifierColor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 539 · prototype

```
UE_API FColor UE::MeshPartition::UModifierComponent::EditorUnselectedModifierColor() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262697)

Комментарий исходника

```
Get the color of the modifier in it's unselected state for scene proxy drawing.
```

<a id="sym-264807"></a>

## UE::MeshPartition::UModifierComponent::SetDrawBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 544 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::SetDrawBounds(bool bEnabled)
```

[Разбор связанной реализации](symbols-0263.md#sym-262705)

Комментарий исходника

```
Called by the SceneProxy to determine if the component should be visualized at the current moment.
```

<a id="sym-264808"></a>

## UE::MeshPartition::UModifierComponent::ShouldDrawBoundingBox

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 545 · prototype

```
UE_API bool UE::MeshPartition::UModifierComponent::ShouldDrawBoundingBox() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262706)

<a id="sym-264809"></a>

## UE::MeshPartition::UModifierComponent::UpdateCacheKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 554 · prototype

```
UE_API FGuid UE::MeshPartition::UModifierComponent::UpdateCacheKey(bool bInChangeCacheKey=false)
```

[Разбор связанной реализации](symbols-0263.md#sym-262702)

Комментарий исходника

```
Updates the stored cache key.
Deterministic cache keys are always recomputed (by calling GatherDependencies).
Non-determinstic cache keys are only changed when bInChangeCacheKey is true.
   UpdateCacheKey(true) is called when changes are made to the properties.
(NOTE: We use positive MegaMeshClassVersion numbers to indicate deterministic cache keys.)
```

<a id="sym-264810"></a>

## UE::MeshPartition::UModifierComponent::GetMegaMeshClassVersion

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 563 · prototype

```
UE_API int32 UE::MeshPartition::UModifierComponent::GetMegaMeshClassVersion() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262700)

Комментарий исходника

```
Get the MegaMeshClassVersion of this modifier.
  Final, because this is just a helper function that calls GetMegaMeshClassVersionFromClass.
  It MUST return the same value as GetMegaMeshClassVersionFromClass().
(NOTE: We use positive MegaMeshClassVersion numbers to indicate we should use deterministic cache keys
calculated from the dependencies gathered via GatherDependencies())
```

<a id="sym-264811"></a>

## UE::MeshPartition::UModifierComponent::GetCodeVersionKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 565 · function

```
FGuid UE::MeshPartition::UModifierComponent::GetCodeVersionKey() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает FGuid()
```

<a id="sym-264812"></a>

## UE::MeshPartition::UModifierComponent::IsTemporarilyDisabledInEditor

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 572 · function

```
bool UE::MeshPartition::UModifierComponent::IsTemporarilyDisabledInEditor() const
```

AST · строки 572–572

```
572 Возвращает bIsTemporarilyDisabledInEditor
```

<a id="sym-264813"></a>

## UE::MeshPartition::UModifierComponent::GetIsDisabledFlag

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 577 · function

```
bool UE::MeshPartition::UModifierComponent::GetIsDisabledFlag() const
```

AST · строки 577–577

```
577 Возвращает bIsDisabled
```

<a id="sym-264814"></a>

## UE::MeshPartition::UModifierComponent::SetIsDisabledFlag

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 582 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::SetIsDisabledFlag(const bool bInIsDisabled)
```

[Разбор связанной реализации](symbols-0263.md#sym-262701)

Комментарий исходника

```
@param bInIsDisabled Sets disabled flag for the modifier.
```

<a id="sym-264815"></a>

## UE::MeshPartition::UModifierComponent::IsDisabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 587 · function

```
bool UE::MeshPartition::UModifierComponent::IsDisabled() const
```

AST · строки 587–587

```
587 Возвращает GetIsDisabledFlag() || IsTemporarilyDisabledInEditor()
```

<a id="sym-264816"></a>

## UE::MeshPartition::UModifierComponent::SetIsInteractive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 592 · function

```
void UE::MeshPartition::UModifierComponent::SetIsInteractive(const bool bInIsInteractive)
```

Выполняет присваивание bIsInteractive из bInIsInteractive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–592

```
592 Записывает в bIsInteractive значение bInIsInteractive
```

<a id="sym-264817"></a>

## UE::MeshPartition::UModifierComponent::IsInteractive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 595 · function

```
bool UE::MeshPartition::UModifierComponent::IsInteractive() const
```

AST · строки 595–595

```
595 Возвращает bIsInteractive
```

<a id="sym-264818"></a>

## UE::MeshPartition::UModifierComponent::GetInteractiveProxies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 598 · function

```
TArray<UModifierComponent * > UE::MeshPartition::UModifierComponent::GetInteractiveProxies()
```

AST · строки 598–598

```
598 Возвращает TArray<UModifierComponent*>()
```

<a id="sym-264819"></a>

## UE::MeshPartition::UModifierComponent::GetOwnerBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 608 · prototype

```
UE_API FBox UE::MeshPartition::UModifierComponent::GetOwnerBounds(const bool bShouldBeRegistered) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262698)

Комментарий исходника

```
Gets the bound of the actor owning this component.
@param bShouldBeRegistered True if the method should also take into account unregistered components.
@return The bounding box of the owner.
```

<a id="sym-264820"></a>

## UE::MeshPartition::UModifierComponent::GatherDependencies

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 641 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::GatherDependencies(MeshPartition::IDependencyInterface & Dependencies) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262703)

Комментарий исходника

```
Gather Dependencies for this modifier, including asset and class dependencies
and other relevant data (for example local settings) that affect the modifier apply behavior.

The dependencies are used to detect changes to the modifier that would require rebuilding sections that use this modifier.
Both incremental build of compiled sections, as well as the in-editor build of preview sections track the declared dependencies.

PackageHash incremental build is a method to detect changes by that does not require loading the Modifiers into memory,
so is much faster than a ModifierHash check, and is usually the best method to use for incremental iterative local builds on large worlds.

PackageHash requires that all relevant assets and classes that affect the application of this modifier (in the current state) 
are declared in GatherDependencies(), so it can track whether the packages have changed on disk, or class implementations have changed.

You do not need to declare the modifier itself, it's parent actor, or the modifier's class as dependencies in GatherDependencies().
Those are automatically pulled in by the system.  Any additional assets or classes used should be declared (especially assets stored in different packages).

Note that the class implementations are tracked by their MegaMeshClassVersion metadata, so any class that is modified in a way that affects
modifier application behavior needs to change it's MegaMeshClassVersion metadata.

If a derived modifier class does NOT override this function, it should set its MegaMeshClassVersion to a non-positive number (N <= 0) to indicate that
it wishes to use non-deterministic cache keys -- stateful cache keys that are simply randomized whenever the editor makes a change to the modifier.

When a derived modifier DOES override this function, it should set its MegaMeshClassVersion to a positive number (N > 0) to indicate that
it is using a deterministic cache key, that can be recomputed at any time by calling this function.

Whenever a derived modifier changes the implementation of GatherDependencies(),
OR changes the implementation of the Apply in a way that modifies its behavior, the MegaMeshClassVersion should also be changed.

@param Dependencies The dependency context used to report dependencies.
```

<a id="sym-264821"></a>

## UE::MeshPartition::UModifierComponent::GetMegaMeshDefinition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 647 · prototype

```
UE_API UMeshPartitionDefinition * UE::MeshPartition::UModifierComponent::GetMegaMeshDefinition() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262704)

Комментарий исходника

```
A helper to retrieve the parent AMeshPartition's UMeshPartitionDefinition. 
@return the UMeshPartitionDefinition used by the parent AMeshPartition.
```

<a id="sym-264822"></a>

## UE::MeshPartition::UModifierComponent::ShouldShowSpriteComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 656 · function

```
bool UE::MeshPartition::UModifierComponent::ShouldShowSpriteComponent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 656–656

```
656 Возвращает true
```

<a id="sym-264823"></a>

## UE::MeshPartition::UModifierComponent::RegisterWithMegaMeshIfNeeded

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 661 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::RegisterWithMegaMeshIfNeeded()
```

[Разбор связанной реализации](symbols-0263.md#sym-262707)

Комментарий исходника

```
If bNeedToRegisterWithMegaMesh is true and we have a MegaMesh, notifies it of
our existence and sets bNeedToRegisterWithMegaMesh to false.
```

<a id="sym-264824"></a>

## UE::MeshPartition::UModifierComponent::IsInRelevantWorld

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 664 · prototype

```
UE_API bool UE::MeshPartition::UModifierComponent::IsInRelevantWorld() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262708)

Комментарий исходника

```
Used to filter out modifiers that are a template in the BP editor, or are in the BP preview viewport
```

<a id="sym-264825"></a>

## UE::MeshPartition::UModifierComponent::CreateModifierSpriteComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 667 · prototype

```
UE_API void UE::MeshPartition::UModifierComponent::CreateModifierSpriteComponent()
```

[Разбор связанной реализации](symbols-0263.md#sym-262709)

<a id="sym-264826"></a>

## UE::MeshPartition::FModifierComponentInstanceData::FModifierComponentInstanceData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 743 · function

```
UE::MeshPartition::FModifierComponentInstanceData::FModifierComponentInstanceData()
```

AST · строки 743–745

```
744 Инициализирует — : bIsTemporarilyDisabledInEditor(false)
745 Пустое тело функции.
```

<a id="sym-264827"></a>

## UE::MeshPartition::FModifierComponentInstanceData::FModifierComponentInstanceData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 746 · function

```
UE::MeshPartition::FModifierComponentInstanceData::FModifierComponentInstanceData(const MeshPartition::UModifierComponent * SourceComponent)
```

AST · строки 746–749

```
747 Инициализирует — : Super(SourceComponent) , bIsTemporarilyDisabledInEditor(SourceComponent && SourceComponent->bIsTemporarilyDisabledInEditor)
749 Пустое тело функции.
```

<a id="sym-264828"></a>

## UE::MeshPartition::FModifierComponentInstanceData::~FModifierComponentInstanceData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 750 · prototype

```
UE::MeshPartition::FModifierComponentInstanceData::~FModifierComponentInstanceData()
```

Явное объявление · строки 750–750

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-264829"></a>

## UE::MeshPartition::FModifierComponentInstanceData::ContainsData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 752 · function

```
bool UE::MeshPartition::FModifierComponentInstanceData::ContainsData() const
```

AST · строки 752–755

```
754 Возвращает Super::ContainsData() || bIsTemporarilyDisabledInEditor
```

<a id="sym-264830"></a>

## UE::MeshPartition::FModifierComponentInstanceData::ApplyToComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponent.h, строка 757 · function

```
void UE::MeshPartition::FModifierComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 757–761

```
759 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
760 Записывает в CastChecked<MeshPartition::UModifierComponent>(Component)->bIsTemporarilyDisabledInEditor значение bIsTemporarilyDisabledInEditor
```

<a id="sym-264831"></a>

## UE::MeshPartition::FWorldPartitionModifierComponentDesc::GetSizeOf

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponentDesc.h, строка 14 · prototype

```
uint32 UE::MeshPartition::FWorldPartitionModifierComponentDesc::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262710)

<a id="sym-264832"></a>

## UE::MeshPartition::FWorldPartitionModifierComponentDesc::Init

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponentDesc.h, строка 15 · prototype

```
void UE::MeshPartition::FWorldPartitionModifierComponentDesc::Init(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0263.md#sym-262711)

<a id="sym-264833"></a>

## UE::MeshPartition::FWorldPartitionModifierComponentDesc::Serialize

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierComponentDesc.h, строка 16 · prototype

```
void UE::MeshPartition::FWorldPartitionModifierComponentDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0263.md#sym-262712)

<a id="sym-264834"></a>

## UE::MeshPartition::FBaseGrowth::operator []

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 61 · prototype

```
const bool & UE::MeshPartition::FBaseGrowth::operator [](const uint32 InIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262713)

<a id="sym-264835"></a>

## UE::MeshPartition::FBaseGrowth::ToString

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 62 · prototype

```
FString UE::MeshPartition::FBaseGrowth::ToString() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262714)

<a id="sym-264836"></a>

## UE::MeshPartition::FBaseGrowth::InitFromString

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 63 · prototype

```
bool UE::MeshPartition::FBaseGrowth::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-0263.md#sym-262715)

<a id="sym-264837"></a>

## UE::MeshPartition::operator <<

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 65 · function

```
FArchive & UE::MeshPartition::operator <<(FArchive & Ar,FBaseGrowth & BaseGrowth)
```

Границы Ctags · строки 65–68

```
67 Возвращает Ar << BaseGrowth.X << BaseGrowth.Y << BaseGrowth.Z
```

<a id="sym-264838"></a>

## UE::MeshPartition::FBaseGrowth::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 79 · prototype

```
bool UE::MeshPartition::FBaseGrowth::operator ==(const FBaseGrowth &) const
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-264839"></a>

## UE::MeshPartition::FModifierDesc::FModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 116 · prototype

```
UE::MeshPartition::FModifierDesc::FModifierDesc()
```

[Разбор связанной реализации](symbols-0263.md#sym-262716)

Комментарий исходника

```
construct an empty / default descriptor
```

<a id="sym-264840"></a>

## UE::MeshPartition::FModifierDesc::FModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 119 · prototype

```
UE::MeshPartition::FModifierDesc::FModifierDesc(const MeshPartition::UModifierComponent & InModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262717)

Комментарий исходника

```
construct from a modifier
```

<a id="sym-264841"></a>

## UE::MeshPartition::FModifierDesc::FModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 123 · prototype

```
UE::MeshPartition::FModifierDesc::FModifierDesc(const FWorldPartitionActorDescInstance & InActorDescInstance,int32 InModifierIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262719)

Комментарий исходника

```
construct from InActorDescInstance (which can have multiple modifiers, this builds the one indicated by InModifierIndex)
#todo: remove once all modifiers in older maps have been resaved.
```

<a id="sym-264842"></a>

## UE::MeshPartition::FModifierDesc::FModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 124 · prototype

```
UE::MeshPartition::FModifierDesc::FModifierDesc(const FWorldPartitionActorDescInstance & InActorDescInstance,const FWorldPartitionModifierComponentDesc & InComponentDesc)
```

[Разбор связанной реализации](symbols-0263.md#sym-262721)

<a id="sym-264843"></a>

## UE::MeshPartition::FModifierDesc::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 126 · prototype

```
bool UE::MeshPartition::FModifierDesc::operator ==(const FModifierDesc &) const
```

Явное объявление · строки 126–126

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-264844"></a>

## UE::MeshPartition::FModifierDesc::IsValid

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 128 · prototype

```
bool UE::MeshPartition::FModifierDesc::IsValid() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262718)

<a id="sym-264845"></a>

## UE::MeshPartition::FModifierDesc::IsBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 129 · function

```
bool UE::MeshPartition::FModifierDesc::IsBase() const
```

AST · строки 129–129

```
129 Возвращает bIsBase
```

<a id="sym-264846"></a>

## UE::MeshPartition::FModifierIndex::FModifierIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 137 · function

```
UE::MeshPartition::FModifierIndex::FModifierIndex()
```

AST · строки 137–137

```
137 Инициализирует — : Index(INDEX_NONE)
137 Пустое тело функции.
```

<a id="sym-264847"></a>

## UE::MeshPartition::FModifierIndex::FModifierIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 138 · function

```
UE::MeshPartition::FModifierIndex::FModifierIndex(IndexType InIndex)
```

AST · строки 138–138

```
138 Инициализирует — : Index(InIndex)
138 Пустое тело функции.
```

<a id="sym-264848"></a>

## UE::MeshPartition::FModifierIndex::operator IndexType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 143 · function

```
UE::MeshPartition::FModifierIndex::operator IndexType() const
```

Границы Ctags · строки 143–143

```
143 Возвращает Index
```

<a id="sym-264849"></a>

## UE::MeshPartition::FInstanceIndex::FInstanceIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 151 · function

```
UE::MeshPartition::FInstanceIndex::FInstanceIndex()
```

AST · строки 151–151

```
151 Инициализирует — : Index(INDEX_NONE)
151 Пустое тело функции.
```

<a id="sym-264850"></a>

## UE::MeshPartition::FInstanceIndex::FInstanceIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 152 · function

```
UE::MeshPartition::FInstanceIndex::FInstanceIndex(IndexType InIndex)
```

AST · строки 152–152

```
152 Инициализирует — : Index(InIndex)
152 Пустое тело функции.
```

<a id="sym-264851"></a>

## UE::MeshPartition::FInstanceIndex::operator IndexType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 157 · function

```
UE::MeshPartition::FInstanceIndex::operator IndexType() const
```

Границы Ctags · строки 157–157

```
157 Возвращает Index
```

<a id="sym-264852"></a>

## UE::MeshPartition::TIndexIterator::operator ==

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 183 · function

```
bool UE::MeshPartition::TIndexIterator::operator ==(const TIndexIterator<IndexType> & InOther) const
```

Результат определяет оператор == для левого операнда Index и правого операнда InOther.Index.

AST · строки 183–186

```
185 Возвращает Index == InOther.Index
```

<a id="sym-264853"></a>

## UE::MeshPartition::TIndexIterator::operator !=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 187 · function

```
bool UE::MeshPartition::TIndexIterator::operator !=(const TIndexIterator<IndexType> & InOther) const
```

Результат определяет оператор != для левого операнда Index и правого операнда InOther.Index.

AST · строки 187–190

```
189 Возвращает Index != InOther.Index
```

<a id="sym-264854"></a>

## UE::MeshPartition::TIndexIterator::operator *

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 192 · function

```
IndexType UE::MeshPartition::TIndexIterator::operator *() const
```

Возвращает результат IndexType с аргументами this->Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает IndexType(this->Index)
```

<a id="sym-264855"></a>

## UE::MeshPartition::TIndexIterator::operator ++

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 197 · function

```
TIndexIterator<IndexType> & UE::MeshPartition::TIndexIterator::operator ++()
```

Границы Ctags · строки 197–201

```
199 Вызывает this->Next()
200 Возвращает *this
```

<a id="sym-264856"></a>

## UE::MeshPartition::TIndexIterator::operator ++

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 202 · function

```
TIndexIterator<IndexType> UE::MeshPartition::TIndexIterator::operator ++(int32)
```

AST · строки 202–207

```
204 Объявляет — TIndexIterator copy(*this);
205 Вызывает this->Next()
206 Возвращает copy
```

<a id="sym-264857"></a>

## UE::MeshPartition::TIndexIterator::TIndexIterator

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 209 · function

```
UE::MeshPartition::TIndexIterator::TIndexIterator(int32 InIndex)
```

AST · строки 209–212

```
210 Инициализирует — : Index(InIndex)
211 Пустое тело функции.
```

<a id="sym-264858"></a>

## UE::MeshPartition::TIndexIterator::Next

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 214 · function

```
void UE::MeshPartition::TIndexIterator::Next()
```

AST · строки 214–217

```
216 Операция — ++Index
```

<a id="sym-264859"></a>

## UE::MeshPartition::TIndexRange::TIndexRange

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 229 · function

```
UE::MeshPartition::TIndexRange::TIndexRange(int32 InStart,int32 InEnd)
```

AST · строки 229–232

```
230 Инициализирует — : Start(InStart) , End(InEnd)
232 Пустое тело функции.
```

<a id="sym-264860"></a>

## UE::MeshPartition::TIndexRange::begin

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 234 · function

```
TIndexIterator<IndexType> UE::MeshPartition::TIndexRange::begin()
```

AST · строки 234–237

```
236 Возвращает TIndexIterator<IndexType>(Start)
```

<a id="sym-264861"></a>

## UE::MeshPartition::TIndexRange::end

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 238 · function

```
TIndexIterator<IndexType> UE::MeshPartition::TIndexRange::end()
```

AST · строки 238–241

```
240 Возвращает TIndexIterator<IndexType>(End)
```

<a id="sym-264862"></a>

## UE::MeshPartition::IModifierResolver::ResolveModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 250 · prototype

```
MeshPartition::UModifierComponent * UE::MeshPartition::IModifierResolver::ResolveModifier(const MeshPartition::FModifierDesc & ModifierDesc)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-264863"></a>

## UE::MeshPartition::IModifierResolver::~IModifierResolver

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 251 · function

```
UE::MeshPartition::IModifierResolver::~IModifierResolver()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-264864"></a>

## UE::MeshPartition::FModifierGroup::ShouldApplyModifierBefore

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 274 · prototype

```
bool UE::MeshPartition::FModifierGroup::ShouldApplyModifierBefore(TConstArrayView<FName> InLayerPriorities,const MeshPartition::FModifierDesc & InModifier,const MeshPartition::FModifierDesc & InOtherModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262736)

Комментарий исходника

```
Returns true if the first passed modifier should be applied before the second according to the passed list of type priorities.
```

<a id="sym-264865"></a>

## UE::MeshPartition::FModifierGroup::ShouldApplyInstanceBefore

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 277 · prototype

```
bool UE::MeshPartition::FModifierGroup::ShouldApplyInstanceBefore(TConstArrayView<FName> InLayerPriorities,const FInstanceInfo & InInstance,const FInstanceInfo & InOtherInstance) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262735)

Комментарий исходника

```
Returns true if the first passed modifier instance should be applied before the second according to the passed list of type priorities.
```

<a id="sym-264866"></a>

## UE::MeshPartition::FModifierGroup::ShouldApplyInstanceBefore

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 278 · function

```
bool UE::MeshPartition::FModifierGroup::ShouldApplyInstanceBefore(TConstArrayView<FName> InLayerPriorities,FInstanceIndex InInstanceIndex,FInstanceIndex InOtherInstanceIndex) const
```

AST · строки 278–281

```
280 Возвращает ShouldApplyInstanceBefore(InLayerPriorities, GetInstanceInfo(InInstanceIndex), GetInstanceInfo(InOtherInstanceIndex))
```

<a id="sym-264867"></a>

## UE::MeshPartition::FModifierGroup::SetModifierResolver

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 283 · function

```
void UE::MeshPartition::FModifierGroup::SetModifierResolver(TSharedPtr<MeshPartition::IModifierResolver> InModifierResolver)
```

Выполняет присваивание this->ModifierResolver из InModifierResolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–283

```
283 Записывает в this->ModifierResolver значение InModifierResolver
```

<a id="sym-264868"></a>

## UE::MeshPartition::FModifierGroup::HasDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 286 · prototype

```
bool UE::MeshPartition::FModifierGroup::HasDependency(const MeshPartition::FModifierDesc & InModifier,const MeshPartition::FModifierDesc & InOtherModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262738)

Комментарий исходника

```
Returns true if the passed modifiers have a build dependency on each other.
```

<a id="sym-264869"></a>

## UE::MeshPartition::FModifierGroup::HasDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 287 · prototype

```
bool UE::MeshPartition::FModifierGroup::HasDependency(const FInstanceInfo & InInstance,const FInstanceInfo & InOtherInstance) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262737)

<a id="sym-264870"></a>

## UE::MeshPartition::FModifierGroup::HasDependency

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 288 · function

```
bool UE::MeshPartition::FModifierGroup::HasDependency(FInstanceIndex InInstanceIndex,FInstanceIndex InOtherInstanceIndex) const
```

AST · строки 288–291

```
290 Возвращает HasDependency(GetInstanceInfo(InInstanceIndex), GetInstanceInfo(InOtherInstanceIndex))
```

<a id="sym-264871"></a>

## UE::MeshPartition::FModifierGroup::ValidateIsSorted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 294 · prototype

```
bool UE::MeshPartition::FModifierGroup::ValidateIsSorted(TConstArrayView<FName> InLayerPriorities) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262739)

Комментарий исходника

```
Returns true if the modifier descriptor list is correctly sorted by priority. Used for debug validation only.
```

<a id="sym-264872"></a>

## UE::MeshPartition::FModifierGroup::ComputeBaseBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 296 · prototype

```
FBox UE::MeshPartition::FModifierGroup::ComputeBaseBounds() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262747)

<a id="sym-264873"></a>

## UE::MeshPartition::FModifierGroup::ComputeBaseComplexity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 297 · prototype

```
double UE::MeshPartition::FModifierGroup::ComputeBaseComplexity() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262748)

<a id="sym-264874"></a>

## UE::MeshPartition::FModifierGroup::ComputeTotalComplexity

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 298 · prototype

```
double UE::MeshPartition::FModifierGroup::ComputeTotalComplexity() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262750)

<a id="sym-264875"></a>

## UE::MeshPartition::FModifierGroup::Add

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 300 · prototype

```
void UE::MeshPartition::FModifierGroup::Add(const MeshPartition::FModifierDesc & InBaseDesc)
```

[Разбор связанной реализации](symbols-0263.md#sym-262742)

<a id="sym-264876"></a>

## UE::MeshPartition::FModifierGroup::AddBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 301 · prototype

```
void UE::MeshPartition::FModifierGroup::AddBase(const MeshPartition::FModifierDesc & InBaseDesc)
```

[Разбор связанной реализации](symbols-0263.md#sym-262743)

<a id="sym-264877"></a>

## UE::MeshPartition::FModifierGroup::AddModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 302 · prototype

```
void UE::MeshPartition::FModifierGroup::AddModifier(const MeshPartition::FModifierDesc & InModifierDesc)
```

[Разбор связанной реализации](symbols-0263.md#sym-262744)

<a id="sym-264878"></a>

## UE::MeshPartition::FModifierGroup::AddModifierSorted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 304 · prototype

```
void UE::MeshPartition::FModifierGroup::AddModifierSorted(TConstArrayView<FName> InModifierTypePriorities,const MeshPartition::FModifierDesc & InModifierDesc)
```

[Разбор связанной реализации](symbols-0263.md#sym-262745)

Комментарий исходника

```
Inserts a new modifier to this group at the correct index considering the sort priority.
```

<a id="sym-264879"></a>

## UE::MeshPartition::FModifierGroup::Sort

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 307 · prototype

```
void UE::MeshPartition::FModifierGroup::Sort(TConstArrayView<FName> InModifierTypePriorities)
```

[Разбор связанной реализации](symbols-0263.md#sym-262746)

Комментарий исходника

```
Sorts the modifiers in this group in sort priority.
```

<a id="sym-264880"></a>

## UE::MeshPartition::FModifierGroup::RemoveDisabledModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 310 · prototype

```
void UE::MeshPartition::FModifierGroup::RemoveDisabledModifiers()
```

[Разбор связанной реализации](symbols-0263.md#sym-262752)

Комментарий исходника

```
Removes all disabled modifiers from the group.
```

<a id="sym-264881"></a>

## UE::MeshPartition::FModifierGroup::IsEmpty

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 311 · prototype

```
bool UE::MeshPartition::FModifierGroup::IsEmpty() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262741)

<a id="sym-264882"></a>

## UE::MeshPartition::FModifierGroup::GetBuildType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 313 · function

```
const TOptional<MeshPartition::EBuildType> & UE::MeshPartition::FModifierGroup::GetBuildType() const
```

Границы Ctags · строки 313–313

```
313 Возвращает BuildType
```

<a id="sym-264883"></a>

## UE::MeshPartition::FModifierGroup::SetBuildType

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 315 · function

```
void UE::MeshPartition::FModifierGroup::SetBuildType(MeshPartition::EBuildType InBuildType)
```

Выполняет присваивание BuildType из InBuildType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в BuildType значение InBuildType
```

<a id="sym-264884"></a>

## UE::MeshPartition::FModifierGroup::ProgressToState

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 320 · prototype

```
void UE::MeshPartition::FModifierGroup::ProgressToState(EState InTarget)
```

[Разбор связанной реализации](symbols-0263.md#sym-262753)

<a id="sym-264885"></a>

## UE::MeshPartition::FModifierGroup::CreateAsyncBuildGroup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 323 · prototype

```
MeshPartition::FModifierGroup UE::MeshPartition::FModifierGroup::CreateAsyncBuildGroup()
```

[Разбор связанной реализации](symbols-0263.md#sym-262758)

Комментарий исходника

```
Creates a copy of the build group for async processing.
```

<a id="sym-264886"></a>

## UE::MeshPartition::FModifierGroup::GetModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 325 · function

```
const MeshPartition::FModifierDesc & UE::MeshPartition::FModifierGroup::GetModifierDesc(FInstanceIndex InInstanceIndex) const
```

Границы Ctags · строки 325–328

```
327 Возвращает GetModifierDesc(GetInstanceInfo(InInstanceIndex))
```

<a id="sym-264887"></a>

## UE::MeshPartition::FModifierGroup::GetModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 330 · function

```
const MeshPartition::FModifierDesc & UE::MeshPartition::FModifierGroup::GetModifierDesc(const FInstanceInfo & InInstance) const
```

Возвращает результат индексирования ModifierDescriptors значением InInstance.ModifierIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ModifierDescriptors.

Границы Ctags · строки 330–333

```
332 Возвращает ModifierDescriptors[InInstance.ModifierIndex]
```

<a id="sym-264888"></a>

## UE::MeshPartition::FModifierGroup::GetModifierDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 335 · function

```
const MeshPartition::FModifierDesc & UE::MeshPartition::FModifierGroup::GetModifierDesc(FModifierIndex InIndex) const
```

Возвращает результат индексирования ModifierDescriptors значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ModifierDescriptors.

Границы Ctags · строки 335–338

```
337 Возвращает ModifierDescriptors[InIndex]
```

<a id="sym-264889"></a>

## UE::MeshPartition::FModifierGroup::GetInstanceInfo

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 340 · function

```
const FInstanceInfo & UE::MeshPartition::FModifierGroup::GetInstanceInfo(FInstanceIndex InIndex) const
```

Границы Ctags · строки 340–344

```
342 Вызывает checkf(bAsyncGroup, TEXT("Modifier instances are created on the async thread and only for the async copy of the group"))
343 Возвращает InstanceInfos[InIndex]
```

<a id="sym-264890"></a>

## UE::MeshPartition::FModifierGroup::GetModifierIndex

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 346 · function

```
FModifierIndex UE::MeshPartition::FModifierGroup::GetModifierIndex(FInstanceIndex InIndex) const
```

AST · строки 346–351

```
348 Вызывает ensure(CurrentState >= EState::InstancesReady)
349 Вызывает checkf(bAsyncGroup, TEXT("Modifier instances are created on the async thread and only for the async copy of the group"))
350 Возвращает GetInstanceInfo(InIndex).ModifierIndex
```

<a id="sym-264891"></a>

## UE::MeshPartition::FModifierGroup::GetModifierOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 353 · function

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::FModifierGroup::GetModifierOp(FModifierIndex InIndex) const
```

AST · строки 353–357

```
355 Вызывает ensure(CurrentState >= EState::BackgroundOpsCreated)
356 Возвращает ModifierOps[InIndex]
```

<a id="sym-264892"></a>

## UE::MeshPartition::FModifierGroup::GetModifierOp

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 359 · function

```
TSharedPtr<const MeshPartition::IModifierBackgroundOp> UE::MeshPartition::FModifierGroup::GetModifierOp(FInstanceIndex InIndex) const
```

AST · строки 359–363

```
361 Вызывает ensure(CurrentState >= EState::InstancesReady)
362 Возвращает GetModifierOp(GetInstanceInfo(InIndex).ModifierIndex)
```

<a id="sym-264893"></a>

## UE::MeshPartition::FModifierGroup::GetModifierPtr

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 365 · prototype

```
TWeakObjectPtr<MeshPartition::UModifierComponent> UE::MeshPartition::FModifierGroup::GetModifierPtr(FModifierIndex InIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262759)

<a id="sym-264894"></a>

## UE::MeshPartition::FModifierGroup::GetModifierCacheKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 367 · function

```
FGuid UE::MeshPartition::FModifierGroup::GetModifierCacheKey(FModifierIndex InIndex) const
```

AST · строки 367–372

```
369 Вызывает ensure(CurrentState >= EState::ModifiersResolved)
370 Вызывает ensure(ModifierCacheKeys[InIndex].IsValid())
371 Возвращает ModifierCacheKeys[InIndex]
```

<a id="sym-264895"></a>

## UE::MeshPartition::FModifierGroup::GetModifierCacheKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 374 · function

```
FGuid UE::MeshPartition::FModifierGroup::GetModifierCacheKey(FInstanceIndex InIndex) const
```

AST · строки 374–378

```
376 Вызывает check(CurrentState >= EState::InstancesReady)
377 Возвращает GetModifierCacheKey(GetInstanceInfo(InIndex).ModifierIndex)
```

<a id="sym-264896"></a>

## UE::MeshPartition::FModifierGroup::ComputeBaseModifierSetHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 380 · prototype

```
FGuid UE::MeshPartition::FModifierGroup::ComputeBaseModifierSetHash() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262760)

<a id="sym-264897"></a>

## UE::MeshPartition::FModifierGroup::ComputeBaseCacheKey

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 381 · prototype

```
FGuid UE::MeshPartition::FModifierGroup::ComputeBaseCacheKey() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262761)

<a id="sym-264898"></a>

## UE::MeshPartition::FModifierGroup::ComputeModifierSetHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 382 · prototype

```
FGuid UE::MeshPartition::FModifierGroup::ComputeModifierSetHash() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262762)

<a id="sym-264899"></a>

## UE::MeshPartition::FModifierGroup::UpdateAndComputeModifierGroupHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 383 · prototype

```
FGuid UE::MeshPartition::FModifierGroup::UpdateAndComputeModifierGroupHash()
```

[Разбор связанной реализации](symbols-0263.md#sym-262763)

<a id="sym-264900"></a>

## UE::MeshPartition::FModifierGroup::ComputeGroupBuildHash

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 385 · prototype

```
FBlake3Hash UE::MeshPartition::FModifierGroup::ComputeGroupBuildHash() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262764)

<a id="sym-264901"></a>

## UE::MeshPartition::FModifierGroup::AllModifierIndices

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 387 · function

```
TIndexRange<FModifierIndex> UE::MeshPartition::FModifierGroup::AllModifierIndices() const
```

AST · строки 387–390

```
389 Возвращает TIndexRange<FModifierIndex>(0, ModifierDescriptors.Num())
```

<a id="sym-264902"></a>

## UE::MeshPartition::FModifierGroup::BaseIndices

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 391 · function

```
TIndexRange<FModifierIndex> UE::MeshPartition::FModifierGroup::BaseIndices() const
```

AST · строки 391–394

```
393 Возвращает TIndexRange<FModifierIndex>(0, NumBases)
```

<a id="sym-264903"></a>

## UE::MeshPartition::FModifierGroup::ModifierIndices

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 395 · function

```
TIndexRange<FModifierIndex> UE::MeshPartition::FModifierGroup::ModifierIndices() const
```

AST · строки 395–398

```
397 Возвращает TIndexRange<FModifierIndex>(NumBases, ModifierDescriptors.Num())
```

<a id="sym-264904"></a>

## UE::MeshPartition::FModifierGroup::InstanceIndices

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 399 · function

```
TIndexRange<FInstanceIndex> UE::MeshPartition::FModifierGroup::InstanceIndices() const
```

AST · строки 399–404

```
401 Вызывает check(bAsyncGroup)
402 Вызывает ensure(CurrentState >= EState::InstancesReady)
403 Возвращает TIndexRange<FInstanceIndex>(0, InstanceInfos.Num())
```

<a id="sym-264905"></a>

## UE::MeshPartition::FModifierGroup::AllModifierDescs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 406 · function

```
TConstArrayView<MeshPartition::FModifierDesc> UE::MeshPartition::FModifierGroup::AllModifierDescs() const
```

Возвращает результат MakeConstArrayView с аргументами ModifierDescriptors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает MakeConstArrayView(ModifierDescriptors)
```

<a id="sym-264906"></a>

## UE::MeshPartition::FModifierGroup::BaseDescs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 410 · function

```
TConstArrayView<MeshPartition::FModifierDesc> UE::MeshPartition::FModifierGroup::BaseDescs() const
```

AST · строки 410–413

```
412 Возвращает MakeConstArrayView(ModifierDescriptors.GetData(), NumBases)
```

<a id="sym-264907"></a>

## UE::MeshPartition::FModifierGroup::ModifierDescs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 414 · function

```
TConstArrayView<MeshPartition::FModifierDesc> UE::MeshPartition::FModifierGroup::ModifierDescs() const
```

AST · строки 414–417

```
416 Возвращает MakeConstArrayView(ModifierDescriptors.GetData() + (NumBases), ModifierDescriptors.Num() - NumBases)
```

<a id="sym-264908"></a>

## UE::MeshPartition::FModifierGroup::Instances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 418 · function

```
TConstArrayView<FInstanceInfo> UE::MeshPartition::FModifierGroup::Instances() const
```

AST · строки 418–422

```
420 Вызывает check(bAsyncGroup)
421 Возвращает MakeConstArrayView(InstanceInfos)
```

<a id="sym-264909"></a>

## UE::MeshPartition::FModifierGroup::ForAllModifiers

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 425 · prototype

```
void UE::MeshPartition::FModifierGroup::ForAllModifiers(TFunctionRef<bool (MeshPartition::UModifierComponent *)> InFunc,bool bSkipInvalidModifiers=false) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262728)

Комментарий исходника

```
@param bSkipInvalidModifiers If true, silently skip null modifiers. (Otherwise, we will still skip them but will trigger an ensure)
```

<a id="sym-264910"></a>

## UE::MeshPartition::FModifierGroup::ForEachBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 427 · prototype

```
void UE::MeshPartition::FModifierGroup::ForEachBase(TFunctionRef<bool (MeshPartition::UModifierComponent *)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262729)

<a id="sym-264911"></a>

## UE::MeshPartition::FModifierGroup::ForEachModifier

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 429 · prototype

```
void UE::MeshPartition::FModifierGroup::ForEachModifier(TFunctionRef<bool (MeshPartition::UModifierComponent *)> InFunc) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262730)

<a id="sym-264912"></a>

## UE::MeshPartition::FModifierGroup::AllResolvedModifierPtrs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 431 · prototype

```
UE_API TArray<TWeakObjectPtr<MeshPartition::UModifierComponent>> UE::MeshPartition::FModifierGroup::AllResolvedModifierPtrs() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262731)

<a id="sym-264913"></a>

## UE::MeshPartition::FModifierGroup::ForEachModifier_Internal

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 434 · prototype

```
void UE::MeshPartition::FModifierGroup::ForEachModifier_Internal(TConstArrayView<TSoftObjectPtr<MeshPartition::UModifierComponent>> InModifierPtrs,TFunctionRef<bool (MeshPartition::UModifierComponent *)> InFunc,bool bSkipInvalidModifiers=false) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262733)

<a id="sym-264914"></a>

## UE::MeshPartition::FModifierGroup::AllModifierPtrs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 436 · function

```
TConstArrayView<TSoftObjectPtr<MeshPartition::UModifierComponent>> UE::MeshPartition::FModifierGroup::AllModifierPtrs() const
```

AST · строки 436–441

```
438 Вызывает check(IsInGameThread())
439 Вызывает ensure(CurrentState >= EState::ModifiersResolved)
440 Возвращает MakeConstArrayView(ModifierPointers)
```

<a id="sym-264915"></a>

## UE::MeshPartition::FModifierGroup::BasePtrs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 442 · function

```
TConstArrayView<TSoftObjectPtr<MeshPartition::UModifierComponent>> UE::MeshPartition::FModifierGroup::BasePtrs() const
```

AST · строки 442–447

```
444 Вызывает check(IsInGameThread())
445 Вызывает ensure(CurrentState >= EState::ModifiersResolved)
446 Возвращает MakeConstArrayView(ModifierPointers.GetData(), NumBases)
```

<a id="sym-264916"></a>

## UE::MeshPartition::FModifierGroup::ModifierPtrs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 448 · function

```
TConstArrayView<TSoftObjectPtr<MeshPartition::UModifierComponent>> UE::MeshPartition::FModifierGroup::ModifierPtrs() const
```

AST · строки 448–453

```
450 Вызывает check(IsInGameThread())
451 Вызывает ensure(CurrentState >= EState::ModifiersResolved)
452 Возвращает MakeConstArrayView(ModifierPointers.GetData() + (NumBases), ModifierPointers.Num() - NumBases)
```

<a id="sym-264917"></a>

## UE::MeshPartition::FModifierGroup::CompareModifierOrder

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 455 · prototype

```
int8 UE::MeshPartition::FModifierGroup::CompareModifierOrder(TConstArrayView<FName> InLayerPriorities,const MeshPartition::FModifierDesc & InModifier,const MeshPartition::FModifierDesc & InOtherModifier)
```

[Разбор связанной реализации](symbols-0263.md#sym-262734)

<a id="sym-264918"></a>

## UE::MeshPartition::FModifierGroup::ResolveModifierPtrs

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 458 · prototype

```
void UE::MeshPartition::FModifierGroup::ResolveModifierPtrs()
```

[Разбор связанной реализации](symbols-0263.md#sym-262754)

Комментарий исходника

```
Resolves the MeshPartition::UModifierComponent pointers from the soft object paths in the descriptors.
```

<a id="sym-264919"></a>

## UE::MeshPartition::FModifierGroup::PrepareResources

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 460 · prototype

```
void UE::MeshPartition::FModifierGroup::PrepareResources()
```

[Разбор связанной реализации](symbols-0263.md#sym-262755)

Комментарий исходника

```
Calls MeshPartition::UModifierComponent::PrepareResources on each modifier in the group.
```

<a id="sym-264920"></a>

## UE::MeshPartition::FModifierGroup::CreateBackgroundOps

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 462 · prototype

```
void UE::MeshPartition::FModifierGroup::CreateBackgroundOps(MeshPartition::EBuildType InBuildType)
```

[Разбор связанной реализации](symbols-0263.md#sym-262756)

Комментарий исходника

```
Create the async background operators
```

<a id="sym-264921"></a>

## UE::MeshPartition::FModifierGroup::InitInstances

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 464 · prototype

```
void UE::MeshPartition::FModifierGroup::InitInstances()
```

[Разбор связанной реализации](symbols-0263.md#sym-262757)

Комментарий исходника

```
Initializes all modifier instances for processing on the async thread by the task graph.
```

<a id="sym-264922"></a>

## UE::MeshPartition::SortModifierDescriptors

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 491 · prototype

```
UE_API void UE::MeshPartition::SortModifierDescriptors(TConstArrayView<const FName> InModifierTypePriorities,TArray<MeshPartition::FModifierDesc> & InOutModifierDescriptors)
```

[Разбор связанной реализации](symbols-0263.md#sym-262766)

<a id="sym-264923"></a>

## UE::MeshPartition::BuildModifierGroups

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 492 · prototype

```
TArray<MeshPartition::FModifierGroup> UE::MeshPartition::BuildModifierGroups(TConstArrayView<MeshPartition::FModifierDesc> InModifierDescriptors,const MeshPartition::FBuilderSettings & InSettings)
```

[Разбор связанной реализации](symbols-0263.md#sym-262768)

<a id="sym-264924"></a>

## UE::MeshPartition::BuildModifierGroupForBase

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierDescriptors.h, строка 493 · prototype

```
MeshPartition::FModifierGroup UE::MeshPartition::BuildModifierGroupForBase(TConstArrayView<MeshPartition::FModifierDesc> InBaseSet,TConstArrayView<MeshPartition::FModifierDesc> InAllNonBaseModifiersSorted)
```

[Разбор связанной реализации](symbols-0263.md#sym-262722)

<a id="sym-264925"></a>

## UE::MeshPartition::FModifierGraphCache::FModifierGraphCache

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 18 · prototype

```
UE::MeshPartition::FModifierGraphCache::FModifierGraphCache()
```

[Разбор связанной реализации](symbols-0263.md#sym-262771)

<a id="sym-264926"></a>

## UE::MeshPartition::FModifierGraphCache::CacheMergedBaseMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 25 · prototype

```
void UE::MeshPartition::FModifierGraphCache::CacheMergedBaseMesh(const FGuid & InCacheKey,const FMeshData & InMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262772)

Комментарий исходника

```
Stores a new mesh result in the cache with the corresponding cache key.
@param InCacheKey The combined hash of all the base modifiers composing the merged base
@param InMesh The resulting intermediate mesh at the cached layer.
```

<a id="sym-264927"></a>

## UE::MeshPartition::FModifierGraphCache::GetCachedMergedBaseMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 33 · prototype

```
bool UE::MeshPartition::FModifierGraphCache::GetCachedMergedBaseMesh(const FGuid & InCacheKey,FMeshData & OutCachedMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262773)

Комментарий исходника

```
Retrieves a copy of an entry of the cache, if it exists.
@param InCacheKey key created from hashing base modifier cache keys
@param OutCachedMesh If cache hit, result is copied to the out param.
@return True if a cache hit occured and cache entry was copied to the OutCachedMesh param.
```

<a id="sym-264928"></a>

## UE::MeshPartition::FModifierGraphCache::GetTotalMemoryUsageMB

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 36 · prototype

```
double UE::MeshPartition::FModifierGraphCache::GetTotalMemoryUsageMB() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262774)

Комментарий исходника

```
Returns the current memory usage of the cache in MB.
```

<a id="sym-264929"></a>

## UE::MeshPartition::FModifierGraphCache::GetViewCacheMemoryUsageMB

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 39 · prototype

```
double UE::MeshPartition::FModifierGraphCache::GetViewCacheMemoryUsageMB() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262775)

Комментарий исходника

```
Returns the current memory usage of the view cache in MB.
```

<a id="sym-264930"></a>

## UE::MeshPartition::FModifierGraphCache::GetMergedBaseCacheMemoryUsageMB

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 42 · function

```
double UE::MeshPartition::FModifierGraphCache::GetMergedBaseCacheMemoryUsageMB() const
```

AST · строки 42–42

```
42 Возвращает BaseMeshMemoryUsedMB
```

<a id="sym-264931"></a>

## UE::MeshPartition::FModifierGraphCache::Clear

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 45 · prototype

```
void UE::MeshPartition::FModifierGraphCache::Clear()
```

[Разбор связанной реализации](symbols-0263.md#sym-262777)

Комментарий исходника

```
Clears all cache entries and resets the cache.
```

<a id="sym-264932"></a>

## UE::MeshPartition::FModifierGraphCache::IsCachingEnabled

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 47 · prototype

```
bool UE::MeshPartition::FModifierGraphCache::IsCachingEnabled()
```

[Разбор связанной реализации](symbols-0263.md#sym-262770)

<a id="sym-264933"></a>

## UE::MeshPartition::FModifierGraphCache::FModifierCacheData::GetMemoryUsageMB

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 60 · prototype

```
double UE::MeshPartition::FModifierGraphCache::FModifierCacheData::GetMemoryUsageMB() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262776)

<a id="sym-264934"></a>

## UE::MeshPartition::FModifierGraphCache::CopyBaseGroupViewCacheData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 79 · prototype

```
bool UE::MeshPartition::FModifierGraphCache::CopyBaseGroupViewCacheData(const FGuid & InBaseGroupKey,TConstArrayView<FSoftObjectPath> InModifierPaths,FBaseGroupViewCacheData & OutBaseGroupViewCacheData)
```

[Разбор связанной реализации](symbols-0263.md#sym-262778)

Комментарий исходника

```
Copies all cache entries for the passed set of modifier guids in a given base set into the output cache data.
@param InBaseGroupCacheKey Hash of all the base modifier cache keys. Views are cached per modifier per base group, so the same
                           modifier may have a different view if it applies to multiple bases.
@param InModifierPaths The list of modifier paths whose cache entries should be retrieved.
@param OutbaseGroupCacheData Output parameter where the requested cache data will be stored.
@return Returns true if there is an existing cache entry for this base group.
```

<a id="sym-264935"></a>

## UE::MeshPartition::FModifierGraphCache::CacheBaseGroupViewCacheData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 89 · prototype

```
void UE::MeshPartition::FModifierGraphCache::CacheBaseGroupViewCacheData(const FGuid & InBaseGroupCacheKey,FBaseGroupViewCacheData && InBaseGroupViewCacheData)
```

[Разбор связанной реализации](symbols-0263.md#sym-262780)

Комментарий исходника

```
Writes the InBaseGroupCacheData into the persistent cache, moving the data out of the input parameter.
InBaseGroupCacheData may contain only a subset of all the modifiers which are affecting the cache.
In the case where local builders are executing, this may be the case.
@param InBaseGroupKey Hash of all base modifier guids.
@param InBaseGroupCacheData Set of modifier views to add to the cache for the base group. Data will be moved out of this parameter
                            so should no longer be referenced after calling this function.
```

<a id="sym-264936"></a>

## UE::MeshPartition::FModifierGraphCache::CopyMesh

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 92 · prototype

```
void UE::MeshPartition::FModifierGraphCache::CopyMesh(const FMeshData & InSourceMesh,FMeshData & OutMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262783)

<a id="sym-264937"></a>

## UE::MeshPartition::FModifierGraphCache::AddMergedBaseToCache_Unsafe

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 94 · prototype

```
void UE::MeshPartition::FModifierGraphCache::AddMergedBaseToCache_Unsafe(const FGuid & InCacheKey,const FMeshData & InMesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262784)

<a id="sym-264938"></a>

## UE::MeshPartition::FModifierGraphCache::EnsureViewMemoryBudget

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 97 · prototype

```
void UE::MeshPartition::FModifierGraphCache::EnsureViewMemoryBudget()
```

[Разбор связанной реализации](symbols-0263.md#sym-262782)

Комментарий исходника

```
Ensures that the view cache does not exceed the memory budget. Evicts LRU entries if memory budget is exceeded.
```

<a id="sym-264939"></a>

## UE::MeshPartition::FModifierGraphCache::RemoveLeastRecentlyUsedMergedBase_Unsafe

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 99 · prototype

```
double UE::MeshPartition::FModifierGraphCache::RemoveLeastRecentlyUsedMergedBase_Unsafe()
```

[Разбор связанной реализации](symbols-0263.md#sym-262785)

<a id="sym-264940"></a>

## UE::MeshPartition::FModifierGraphCache::RemoveLeastRecentlyUsedViewCache_Unsafe

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierGraphCache.h, строка 100 · prototype

```
double UE::MeshPartition::FModifierGraphCache::RemoveLeastRecentlyUsedViewCache_Unsafe()
```

[Разбор связанной реализации](symbols-0263.md#sym-262786)

<a id="sym-264941"></a>

## UE::MeshPartition::Utils::CollectBoundingBoxesForSpline

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 30 · prototype

```
TArray<FBox> UE::MeshPartition::Utils::CollectBoundingBoxesForSpline(const USplineComponent * SplineComponent,TFunctionRef<float (float)> GetWidthForDistanceAlongSpline,TFunctionRef<float (float)> GetHeightForDistanceAlongSpline,float MaxSquaredDistance)
```

[Разбор связанной реализации](symbols-0263.md#sym-262837)

<a id="sym-264942"></a>

## UE::MeshPartition::Utils::FRectangleFalloffData::FRectangleFalloffData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 48 · prototype

```
UE::MeshPartition::Utils::FRectangleFalloffData::FRectangleFalloffData(const FVector2d & RectangleExtentIn,double CornerRadiusIn,double FalloffDistanceIn,ERectangleFalloffMode FalloffModeIn=ERectangleFalloffMode::Smooth,TSharedPtr<const FRichCurve> FalloffCurveIn=nullptr)
```

[Разбор связанной реализации](symbols-0263.md#sym-262840)

<a id="sym-264943"></a>

## UE::MeshPartition::Utils::GetRectangleFalloffAlpha

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 64 · prototype

```
double UE::MeshPartition::Utils::GetRectangleFalloffAlpha(const FVector2d Local2DCoordinates,const FRectangleFalloffData & FalloffData)
```

[Разбор связанной реализации](symbols-0263.md#sym-262841)

<a id="sym-264944"></a>

## UE::MeshPartition::Utils::BetterHashCombine

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 67 · prototype

```
FGuid UE::MeshPartition::Utils::BetterHashCombine(const FGuid & GuidA,const FGuid & GuidB)
```

[Разбор связанной реализации](symbols-0263.md#sym-262842)

Комментарий исходника

```
better deterministic hash combine, that mixes the data between the four DWORDs of the FGuid, instead of just hashing each independently
```

<a id="sym-264945"></a>

## UE::MeshPartition::Utils::FHashArchive::FHashArchive

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 73 · function

```
UE::MeshPartition::Utils::FHashArchive::FHashArchive()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-264946"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 75 · prototype

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const UDynamicMesh & Mesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262843)

<a id="sym-264947"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 76 · prototype

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const UDynamicMesh * Mesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262844)

<a id="sym-264948"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 78 · prototype

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const UStaticMesh & Mesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262845)

<a id="sym-264949"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 79 · prototype

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-0263.md#sym-262846)

<a id="sym-264950"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 81 · prototype

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const UTexture & Texture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262847)

<a id="sym-264951"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 82 · prototype

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-0263.md#sym-262848)

<a id="sym-264952"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 87 · function

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(T * Data)
```

AST · строки 87–90

```
89 Обновляет *this операцией += с const_cast<const T*>(Data)
```

<a id="sym-264953"></a>

## UE::MeshPartition::Utils::FHashArchive::operator +=

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 94 · function

```
void UE::MeshPartition::Utils::FHashArchive::operator +=(const T & Data)
```

AST · строки 94–98

```
96 Объявляет — T DataCopy = Data;
97 Операция — *this << DataCopy
```

<a id="sym-264954"></a>

## UE::MeshPartition::Utils::ForEachMegaMeshDescInWorldPartition

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 107 · prototype

```
void UE::MeshPartition::Utils::ForEachMegaMeshDescInWorldPartition(UWorldPartition * InWorldPartition,TFunctionRef<void (MeshPartition::FModifierDesc & Descriptor)> PerModifierCallback,TFunctionRef<void (FCompiledSectionDescriptor & Descriptor)> PerSectionCallback)
```

[Разбор связанной реализации](symbols-0263.md#sym-262849)

Комментарий исходника

```
Gathers descriptors for all of the mega mesh modifiers and compiled sections in the world partition
@param InWorldPartition The world partition to use to iterate actor descriptors.
@param PerModifierCallback the callback function that is invoked for each Modifier descriptor found.
@param PerSectionCallback the callback function that is invoked for each CompiledSection descriptor found.
```

<a id="sym-264955"></a>

## UE::MeshPartition::Utils::ForEachModifierDescInActorDesc

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 114 · prototype

```
void UE::MeshPartition::Utils::ForEachModifierDescInActorDesc(const FWorldPartitionActorDescInstance * ActorDescInstance,TFunctionRef<void (MeshPartition::FModifierDesc & Descriptor)> PerModifierCallback)
```

[Разбор связанной реализации](symbols-0263.md#sym-262851)

Комментарий исходника

```
Gathers descriptors for mega mesh modifiers from the ActorDescInstance
@param ActorDescInstance The world partition actor descriptor to gather modifier from.
@param PerModifierCallback the callback function that is invoked for each Modifier descriptor found.
```

<a id="sym-264956"></a>

## UE::MeshPartition::Utils::IsNonzeroWeightLayer

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 119 · prototype

```
bool UE::MeshPartition::Utils::IsNonzeroWeightLayer(const UE::Geometry::FDynamicMesh3 & Mesh,int32 WeightLayerIndex)
```

[Разбор связанной реализации](symbols-0263.md#sym-262852)

Комментарий исходника

```
Returns true if the given index weight layer exists on the mesh, and has a nonzero value on at least one vertex.
```

<a id="sym-264957"></a>

## UE::MeshPartition::Utils::TAsyncTransform::__anonc7bcea510102

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 141 · function

```
UE::MeshPartition::Utils::TAsyncTransform::__anonc7bcea510102()
```

Лямбда AST · строки 141–145

```
140 Захват лямбды — [Data = MoveTemp(InData), AsyncData = AsyncData, AsyncInitFunc = MoveTemp(AsyncInitFunc)]
142 Объявляет — TUniqueFunction<OutputT(const InputT&)> AsyncInitFuncWrapper = MoveTemp(AsyncInitFunc);
143 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TAsyncTransform::Init)
144 Записывает в *AsyncData значение AsyncInitFuncWrapper(*Data)
```

<a id="sym-264958"></a>

## UE::MeshPartition::Utils::TAsyncTransform::TAsyncTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 137 · function

```
UE::MeshPartition::Utils::TAsyncTransform::TAsyncTransform(TSharedRef<const InputT> InData,F && AsyncInitFunc,UE::Tasks::FTask Prerequisite={})
```

AST · строки 137–147

```
138 Инициализирует — : AsyncData(MakeShared<OutputT>()) , AsyncInitTask(Tasks::Launch(TEXT("TAsyncInitData::AsyncInit"), [Data = MoveTemp(InData), AsyncData = AsyncData, AsyncInitFunc = MoveTemp(AsyncInitFunc)]() mutable { TUniqueFunction<OutputT(const InputT&)> AsyncInitFuncWrapper = MoveTemp(AsyncInitFunc); TRACE_CPUPROFILER_EVENT_SCOPE(TAsyncTransform::Init); *AsyncData = AsyncInitFuncWrapper(*Data); }, Prerequisite))
146 Пустое тело функции.
```

<a id="sym-264959"></a>

## UE::MeshPartition::Utils::TAsyncTransform::__anonc7bcea510202

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 154 · function

```
UE::MeshPartition::Utils::TAsyncTransform::__anonc7bcea510202()
```

Лямбда AST · строки 154–158

```
153 Захват лямбды — [Data = MoveTemp(InData), AsyncData = AsyncData, AsyncInitFunc = MoveTemp(AsyncInitFunc)]
155 Объявляет — TUniqueFunction<OutputT(InputT)> AsyncInitFuncWrapper = MoveTemp(AsyncInitFunc);
156 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TAsyncTransform::Init)
157 Записывает в *AsyncData значение AsyncInitFuncWrapper(MoveTemp(Data))
```

<a id="sym-264960"></a>

## UE::MeshPartition::Utils::TAsyncTransform::TAsyncTransform

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 150 · function

```
UE::MeshPartition::Utils::TAsyncTransform::TAsyncTransform(InputT InData,F && AsyncInitFunc,UE::Tasks::FTask Prerequisite={})
```

AST · строки 150–160

```
151 Инициализирует — : AsyncData(MakeShared<OutputT>()) , AsyncInitTask(Tasks::Launch(TEXT("TAsyncInitData::AsyncInit"), [Data = MoveTemp(InData), AsyncData = AsyncData, AsyncInitFunc = MoveTemp(AsyncInitFunc)]() mutable { TUniqueFunction<OutputT(InputT)> AsyncInitFuncWrapper = MoveTemp(AsyncInitFunc); TRACE_CPUPROFILER_EVENT_SCOPE(TAsyncTransform::Init); *AsyncData = AsyncInitFuncWrapper(MoveTemp(Data)); }, Prerequisite))
159 Пустое тело функции.
```

<a id="sym-264961"></a>

## UE::MeshPartition::Utils::TAsyncTransform::GetResult

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 162 · function

```
const OutputT & UE::MeshPartition::Utils::TAsyncTransform::GetResult() const
```

Границы Ctags · строки 162–170

```
164 Если (!AsyncInitTask.IsCompleted())
166   Объявляет — [[maybe_unused]] bool bIsCompleted = AsyncInitTask.Wait();
169 Возвращает *AsyncData
```

<a id="sym-264962"></a>

## UE::MeshPartition::Utils::TAsyncTransform::IsCompleted

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 172 · function

```
bool UE::MeshPartition::Utils::TAsyncTransform::IsCompleted() const
```

Возвращает результат AsyncInitTask.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает AsyncInitTask.IsCompleted()
```

<a id="sym-264963"></a>

## UE::MeshPartition::Utils::TAsyncTransform::GetAsyncInitTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 177 · function

```
UE::Tasks::FTask UE::MeshPartition::Utils::TAsyncTransform::GetAsyncInitTask() const
```

AST · строки 177–180

```
179 Возвращает AsyncInitTask
```

<a id="sym-264964"></a>

## UE::MeshPartition::Utils::TAsyncTransform::Chain

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 183 · function

```
TAsyncTransform<ChainedOutputT> UE::MeshPartition::Utils::TAsyncTransform::Chain(TUniqueFunction<ChainedOutputT (const OutputT &)> && AsyncInitFunc) const
```

AST · строки 183–189

```
185 Объявляет — TSharedRef<const OutputT> ChainInput = AsyncData;
186 Возвращает TAsyncTransform<ChainedOutputT>(ChainInput, MoveTemp(AsyncInitFunc), GetAsyncInitTask())
```

<a id="sym-264965"></a>

## UE::MeshPartition::Utils::TAsyncInitData::TAsyncInitData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 208 · function

```
UE::MeshPartition::Utils::TAsyncInitData::TAsyncInitData(TSharedRef<const ConstDataType> InData,AsyncInitFuncType && AsyncInitFunc,UE::Tasks::FTask Prerequisite={})
```

AST · строки 208–212

```
209 Инициализирует — : Super(InData, MoveTemp(AsyncInitFunc), Prerequisite) , Data(InData)
211 Пустое тело функции.
```

<a id="sym-264966"></a>

## UE::MeshPartition::Utils::TAsyncInitData::TAsyncInitData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 214 · function

```
UE::MeshPartition::Utils::TAsyncInitData::TAsyncInitData(TSharedRef<const ConstDataType> InData)
```

AST · строки 214–218

```
215 Инициализирует — : Super(InData) , Data(InData)
217 Пустое тело функции.
```

<a id="sym-264967"></a>

## UE::MeshPartition::Utils::TAsyncInitData::GetImmutable

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 220 · function

```
const ConstDataType & UE::MeshPartition::Utils::TAsyncInitData::GetImmutable() const
```

Границы Ctags · строки 220–223

```
222 Возвращает *Data
```

<a id="sym-264968"></a>

## UE::MeshPartition::Utils::TAsyncInitData::GetAsyncData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 225 · function

```
const AsyncDataType & UE::MeshPartition::Utils::TAsyncInitData::GetAsyncData() const
```

Возвращает результат Super::GetResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 225–228

```
227 Возвращает Super::GetResult()
```

<a id="sym-264969"></a>

## UE::MeshPartition::Utils::MakeJoinTask

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 236 · function

```
UE::Tasks::FTask UE::MeshPartition::Utils::MakeJoinTask(TasksTypes &&...InitTasks)
```

AST · строки 236–246

```
238 Объявляет — TStaticArray<UE::Tasks::FTask, sizeof...(InitTasks)> Prereqs = {InitTasks.GetAsyncInitTask()...};
239 Возвращает UE::Tasks::Launch( TEXT("TAsyncInitTask::Join"), [](){}, Prereqs, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::TaskEvent )
```

<a id="sym-264970"></a>

## UE::MeshPartition::Utils::MakeJoinTask::__anonc7bcea510302

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionModifierUtils.h, строка 241 · function

```
UE::MeshPartition::Utils::MakeJoinTask::__anonc7bcea510302()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — []
241 Пустое тело функции.
```

<a id="sym-264971"></a>

## UE::MeshPartition::UPlatformCellTransformer::ShouldStripRuntimeCell

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPlatformCellTransformer.h, строка 19 · prototype

```
bool UE::MeshPartition::UPlatformCellTransformer::ShouldStripRuntimeCell(const UWorldPartitionRuntimeCell * InCell) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262867)

<a id="sym-264972"></a>

## UE::MeshPartition::UPlatformCellTransformer::TransformRuntimeCell

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPlatformCellTransformer.h, строка 20 · prototype

```
void UE::MeshPartition::UPlatformCellTransformer::TransformRuntimeCell(UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-0263.md#sym-262868)

<a id="sym-264973"></a>

## UE::MeshPartition::UStaticMeshPreviewComponent::CreateMeshHitProxy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 33 · prototype

```
HHitProxy * UE::MeshPartition::UStaticMeshPreviewComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262869)

Комментарий исходника

```
Static mesh scene proxy calls into this method to set up hit proxies for different sections (note:
there is still also a hitproxy that points to the preview component itself, but that doesn't seem
to get in the way).
```

<a id="sym-264974"></a>

## UE::MeshPartition::UPreviewMeshComponent::UPreviewMeshComponent

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 43 · prototype

```
UE::MeshPartition::UPreviewMeshComponent::UPreviewMeshComponent()
```

[Разбор связанной реализации](symbols-0263.md#sym-262870)

<a id="sym-264975"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetResourceSizeEx

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 45 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::GetResourceSizeEx(FResourceSizeEx & Size)
```

[Разбор связанной реализации](symbols-0263.md#sym-262871)

<a id="sym-264976"></a>

## UE::MeshPartition::UPreviewMeshComponent::SetMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 47 · prototype

```
UE_API void UE::MeshPartition::UPreviewMeshComponent::SetMeshData(TSharedRef<const MeshPartition::FMeshData> InMeshData)
```

[Разбор связанной реализации](symbols-0263.md#sym-262872)

<a id="sym-264977"></a>

## UE::MeshPartition::UPreviewMeshComponent::SetMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 48 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::SetMeshData(MeshPartition::FMeshData && InMeshData)
```

Реализация для этой записи пока не установлена.

<a id="sym-264978"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 50 · function

```
TSharedPtr<const FMeshData> UE::MeshPartition::UPreviewMeshComponent::GetMeshData()
```

AST · строки 50–50

```
50 Возвращает MeshData
```

<a id="sym-264979"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetCustomSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 53 · prototype

```
UE_API FMegaMeshCustomPreviewSceneProxy * UE::MeshPartition::UPreviewMeshComponent::GetCustomSceneProxy() const
```

[Разбор связанной реализации](symbols-0263.md#sym-262890)

Комментарий исходника

```
Returns the custom preview scene proxy if one has been created, otherwise nullptr.
```

<a id="sym-264980"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetNumMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 55 · function

```
int32 UE::MeshPartition::UPreviewMeshComponent::GetNumMaterials() const
```

AST · строки 55–55

```
55 Возвращает 1
```

<a id="sym-264981"></a>

## UE::MeshPartition::UPreviewMeshComponent::SetMaterial

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 56 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0263.md#sym-262887)

<a id="sym-264982"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetUsedMaterials

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 57 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262888)

<a id="sym-264983"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetBodySetup

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 58 · prototype

```
UBodySetup * UE::MeshPartition::UPreviewMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0263.md#sym-262880)

<a id="sym-264984"></a>

## UE::MeshPartition::UPreviewMeshComponent::CalcBounds

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 60 · prototype

```
FBoxSphereBounds UE::MeshPartition::UPreviewMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262874)

<a id="sym-264985"></a>

## UE::MeshPartition::UPreviewMeshComponent::OnRegister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 62 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0263.md#sym-262875)

<a id="sym-264986"></a>

## UE::MeshPartition::UPreviewMeshComponent::OnUnregister

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 63 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0263.md#sym-262876)

<a id="sym-264987"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetPhysicsTriMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 66 · prototype

```
bool UE::MeshPartition::UPreviewMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-0263.md#sym-262882)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-264988"></a>

## UE::MeshPartition::UPreviewMeshComponent::ContainsPhysicsTriMeshData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 67 · prototype

```
bool UE::MeshPartition::UPreviewMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262883)

<a id="sym-264989"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetTriMeshSizeEstimates

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 68 · prototype

```
bool UE::MeshPartition::UPreviewMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-0263.md#sym-262884)

<a id="sym-264990"></a>

## UE::MeshPartition::UPreviewMeshComponent::GetMeshId

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 69 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::GetMeshId(FString & OutMeshId)
```

[Разбор связанной реализации](symbols-0263.md#sym-262885)

<a id="sym-264991"></a>

## UE::MeshPartition::UPreviewMeshComponent::CreateSceneProxy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 73 · prototype

```
FPrimitiveSceneProxy * UE::MeshPartition::UPreviewMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0263.md#sym-262889)

<a id="sym-264992"></a>

## UE::MeshPartition::UPreviewMeshComponent::RebuildPhysicsData

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 75 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::RebuildPhysicsData()
```

[Разбор связанной реализации](symbols-0263.md#sym-262877)

<a id="sym-264993"></a>

## UE::MeshPartition::UPreviewMeshComponent::CreateBodySetupHelper

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 76 · prototype

```
UBodySetup * UE::MeshPartition::UPreviewMeshComponent::CreateBodySetupHelper()
```

[Разбор связанной реализации](symbols-0263.md#sym-262881)

<a id="sym-264994"></a>

## UE::MeshPartition::UPreviewMeshComponent::AbortPendingPhysicsCook

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 78 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::AbortPendingPhysicsCook()
```

[Разбор связанной реализации](symbols-0263.md#sym-262879)

<a id="sym-264995"></a>

## UE::MeshPartition::UPreviewMeshComponent::FinishPhysicsAsyncCook

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 79 · prototype

```
void UE::MeshPartition::UPreviewMeshComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

[Разбор связанной реализации](symbols-0263.md#sym-262878)

<a id="sym-264996"></a>

## UE::MeshPartition::HPreviewProxy::DECLARE_HIT_PROXY

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 101 · prototype

```
UE::MeshPartition::HPreviewProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-264997"></a>

## UE::MeshPartition::HPreviewProxy::HPreviewProxy

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 103 · prototype

```
UE::MeshPartition::HPreviewProxy::HPreviewProxy(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0263.md#sym-262891)

<a id="sym-264998"></a>

## UE::MeshPartition::HPreviewProxy::GetElementHandle

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewComponents.h, строка 107 · function

```
FTypedElementHandle UE::MeshPartition::HPreviewProxy::GetElementHandle() const
```

AST · строки 107–113

```
111 Возвращает Component.IsValid() ? HComponentVisProxy::GetElementHandle() : FTypedElementHandle()
```

<a id="sym-264999"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 17 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-265000"></a>

## UE::MeshPartition::APreviewSection::APreviewSection

Plugins/Experimental/MeshPartition/Source/MeshPartitionEditor/Public/MeshPartitionPreviewSection.h, строка 44 · prototype

```
UE_API UE::MeshPartition::APreviewSection::APreviewSection()
```

[Разбор связанной реализации](symbols-0263.md#sym-262912)

