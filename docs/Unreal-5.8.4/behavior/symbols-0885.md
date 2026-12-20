# Записи 884001–885000

[По модулям](README.md) · [Предыдущий том](symbols-0884.md) · [Следующий том](symbols-0886.md)

<a id="sym-884001"></a>

## UE::LevelSnapshots::Private::SpecialActorPropertySupport::FSpecialActorPropertySupport::FSpecialActorPropertySupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SpecialActorPropertySupport.cpp, строка 16 · function

```
UE::LevelSnapshots::Private::SpecialActorPropertySupport::FSpecialActorPropertySupport::FSpecialActorPropertySupport()
```

Передаёт управление check с аргументами Property_bIsSpatiallyLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает check(Property_bIsSpatiallyLoaded)
```

<a id="sym-884002"></a>

## UE::LevelSnapshots::Private::SpecialActorPropertySupport::FSpecialActorPropertySupport::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SpecialActorPropertySupport.cpp, строка 21 · function

```
EPropertyComparison UE::LevelSnapshots::Private::SpecialActorPropertySupport::FSpecialActorPropertySupport::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

AST · строки 21–30

```
23 Если (Params.LeafProperty == Property_bIsSpatiallyLoaded)
25   Возвращает Params.WorldActor->CanChangeIsSpatiallyLoadedFlag() ? EPropertyComparison::CheckNormally : EPropertyComparison::TreatEqual
29 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-884003"></a>

## UE::LevelSnapshots::Private::SpecialActorPropertySupport::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SpecialActorPropertySupport.cpp, строка 33 · function

```
void UE::LevelSnapshots::Private::SpecialActorPropertySupport::Register(FLevelSnapshotsModule & Module)
```

AST · строки 33–37

```
35 Объявляет — const TSharedRef<FSpecialActorPropertySupport> SpecialActorPropertySupport = MakeShared<FSpecialActorPropertySupport>();
36 Вызывает Module.RegisterPropertyComparer(AActor::StaticClass(), SpecialActorPropertySupport)
```

<a id="sym-884004"></a>

## UE::LevelSnapshots::Private::SpecialActorPropertySupport::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SpecialActorPropertySupport.h, строка 9 · prototype

```
void UE::LevelSnapshots::Private::SpecialActorPropertySupport::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0885.md#sym-884003)

<a id="sym-884005"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 17 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest(const FString & Parameters)
```

AST · строки 17–72

```
19 Объявляет — const FVector StartLocation(100.f, -200.f, 300.f);
20 Объявляет — const FVector EndLocation(500.f, -625.f, 750.f);
21 Объявляет — const FRotator StartRotation(20.f, 30.f, -30.f);
22 Объявляет — const FRotator EndRotation(50.f, -60.f, -40.f);
23 Объявляет — const FVector StartScale(1.f, 1.f, 2.f);
24 Объявляет — const FVector EndScale(2.f, 3.f, -2.f);
26 Объявляет — const float StartRadius = 200.f;
27 Объявляет — const float EndRadius = 500.f;
28 Объявляет — const FColor StartColor = FColor::Red;
29 Объявляет — const FColor EndColor = FColor::Blue;
30 Объявляет — const uint32 bStartCastShadows = true;
31 Объявляет — const uint32 bEndCastShaodws = false;
33 Объявляет — AStaticMeshActor* StaticMesh = nullptr;
34 Объявляет — APointLight* PointLight = nullptr;
36 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { StaticMesh = World->SpawnActor<AStaticMeshActor>(StartLocation, StartRotation); StaticMesh->SetActorScale3D(StartScale); PointLight = World->SpawnActor<APointLight>(StartLocation, StartRotation); PointLight->PointLightComponent->AttenuationRadius = StartRadius; PointLight->PointLightComponent->LightColor = StartColor; PointLight->PointLightComponent->CastShadows = bStartCastShadows; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { StaticMesh->SetActorLocationAndRotation(EndLocation, EndRotation); StaticMesh->SetActorScale3D(EndScale); PointLight->PointLightComponent->AttenuationRadius = EndRadius; PointLight->PointLightComponent->LightColor = EndColor; PointLight->PointLightComponent->CastShadows = bEndCastShaodws; }) .ApplySnapshot() .RunTest([&]() { TestEqual(TEXT("Static Mesh Location"), StaticMesh->GetActorLocation(), StartLocation); TestEqual(TEXT("Static Mesh Rotation"), StaticMesh->GetActorRotation(), StartRotation); TestEqual(TEXT("Static Mesh Scale"), StaticMesh->GetActorScale3D(), StartScale); TestEqual(TEXT("Point Light Radius"), PointLight->PointLightComponent->AttenuationRadius, StartRadius); TestEqual(TEXT("Point Light Colour"), PointLight->PointLightComponent->LightColor, StartColor); TestEqual(TEXT("Point Light Cast Shadows"), PointLight->PointLightComponent->CastShadows, bStartCastShadows); })
71 Возвращает true
```

<a id="sym-884006"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest::__anon61f931480102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 38 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest::__anon61f931480102(UWorld* World)
```

Лямбда AST · строки 38–46

```
37 Захват лямбды — [&]
39 Записывает в StaticMesh значение World->SpawnActor<AStaticMeshActor>(StartLocation, StartRotation)
40 Вызывает StaticMesh->SetActorScale3D(StartScale)
42 Записывает в PointLight значение World->SpawnActor<APointLight>(StartLocation, StartRotation)
43 Записывает в PointLight->PointLightComponent->AttenuationRadius значение StartRadius
44 Записывает в PointLight->PointLightComponent->LightColor значение StartColor
45 Записывает в PointLight->PointLightComponent->CastShadows значение bStartCastShadows
```

<a id="sym-884007"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest::__anon61f931480202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 50 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest::__anon61f931480202(UWorld* World)
```

Лямбда AST · строки 50–57

```
49 Захват лямбды — [&]
51 Вызывает StaticMesh->SetActorLocationAndRotation(EndLocation, EndRotation)
52 Вызывает StaticMesh->SetActorScale3D(EndScale)
54 Записывает в PointLight->PointLightComponent->AttenuationRadius значение EndRadius
55 Записывает в PointLight->PointLightComponent->LightColor значение EndColor
56 Записывает в PointLight->PointLightComponent->CastShadows значение bEndCastShaodws
```

<a id="sym-884008"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest::__anon61f931480302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 61 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSimpleProperties::RunTest::__anon61f931480302()
```

Лямбда AST · строки 61–69

```
60 Захват лямбды — [&]
62 Вызывает TestEqual(TEXT("Static Mesh Location"), StaticMesh->GetActorLocation(), StartLocation)
63 Вызывает TestEqual(TEXT("Static Mesh Rotation"), StaticMesh->GetActorRotation(), StartRotation)
64 Вызывает TestEqual(TEXT("Static Mesh Scale"), StaticMesh->GetActorScale3D(), StartScale)
66 Вызывает TestEqual(TEXT("Point Light Radius"), PointLight->PointLightComponent->AttenuationRadius, StartRadius)
67 Вызывает TestEqual(TEXT("Point Light Colour"), PointLight->PointLightComponent->LightColor, StartColor)
68 Вызывает TestEqual(TEXT("Point Light Cast Shadows"), PointLight->PointLightComponent->CastShadows, bStartCastShadows)
```

<a id="sym-884009"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 75 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest(const FString & Parameters)
```

AST · строки 75–142

```
77 Цикл — for (TFieldIterator<FProperty> FieldIt(ASnapshotTestActor::StaticClass()); FieldIt; ++FieldIt)
79   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(*FieldIt))
81     Объявляет — FSoftObjectPath ClassPath(StructProperty->Struct);
82     Объявляет — FString AsString = ClassPath.ToString();
83     Вызывает UE_LOGF(LogTemp, Log, "%ls", *AsString)
86 Объявляет — ASnapshotTestActor* FirstActor = nullptr;
87 Объявляет — ASnapshotTestActor* SecondActor = nullptr;
88 Объявляет — ASnapshotTestActor* PointToSelfActor = nullptr;
89 Объявляет — ASnapshotTestActor* FromWorldToExternal = nullptr;
90 Объявляет — ASnapshotTestActor* FromExternalToWorld = nullptr;
91 Объявляет — ASnapshotTestActor* MaterialAndMesh = nullptr;
93 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { FirstActor = ASnapshotTestActor::Spawn(World, "FirstActor"); SecondActor = ASnapshotTestActor::Spawn(World, "SecondActor"); PointToSelfActor = ASnapshotTestActor::Spawn(World, "PointToSelfActor"); FromWorldToExternal = ASnapshotTestActor::Spawn(World, "FromWorldToExternal"); FromExternalToWorld = ASnapshotTestActor::Spawn(World, "FromExternalToWorld"); MaterialAndMesh = ASnapshotTestActor::Spawn(World, "MaterialAndMesh"); FirstActor->SetObjectReference(SecondActor); SecondActor->SetObjectReference(FirstActor); PointToSelfActor->SetObjectReference(PointToSelfActor); FromWorldToExternal->SetObjectReference(FirstActor); FromExternalToWorld->SetObjectReference(FromExternalToWorld->CubeMesh); MaterialAndMesh->InstancedMeshComponent->SetStaticMesh(MaterialAndMesh->CubeMesh); MaterialAndMesh->InstancedMeshComponent->SetMaterial(0, MaterialAndMesh->GradientLinearMaterial); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { FirstActor->ClearObjectReferences(); // No change to SecondActor PointToSelfActor->SetObjectReference(FirstActor); FromWorldToExternal->SetObjectReference(FromWorldToExternal->CubeMesh); FromExternalToWorld->SetObjectReference(FirstActor); MaterialAndMesh->InstancedMeshComponent->SetStaticMesh(MaterialAndMesh->CylinderMesh); MaterialAndMesh->InstancedMeshComponent->SetMaterial(0, MaterialAndMesh->GradientLinearMaterial); }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("Cyclic Reference Restored"), FirstActor->HasObjectReference(SecondActor)); TestTrue(TEXT("Reference Not Lost"), SecondActor->HasObjectReference(FirstActor)); TestTrue(TEXT("Restore Pointing To Self"), PointToSelfActor->HasObjectReference(PointToSelfActor)); TestTrue(TEXT("World > External > World"), FromWorldToExternal->HasObjectReference(FirstActor)); TestTrue(TEXT("External > World > External"), FromExternalToWorld->HasObjectReference(FromExternalToWorld->CubeMesh)); TestEqual(TEXT("Mesh"), MaterialAndMesh->InstancedMeshComponent->GetStaticMesh().Get(), ToRawPtr(MaterialAndMesh->CubeMesh)); TestEqual(TEXT("Material"), MaterialAndMesh->InstancedMeshComponent->GetMaterial(0), ToRawPtr(MaterialAndMesh->GradientLinearMaterial)); })
141 Возвращает true
```

<a id="sym-884010"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest::__anon61f931480402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 95 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest::__anon61f931480402(UWorld* World)
```

Лямбда AST · строки 95–112

```
94 Захват лямбды — [&]
96 Записывает в FirstActor значение ASnapshotTestActor::Spawn(World, "FirstActor")
97 Записывает в SecondActor значение ASnapshotTestActor::Spawn(World, "SecondActor")
98 Записывает в PointToSelfActor значение ASnapshotTestActor::Spawn(World, "PointToSelfActor")
99 Записывает в FromWorldToExternal значение ASnapshotTestActor::Spawn(World, "FromWorldToExternal")
100 Записывает в FromExternalToWorld значение ASnapshotTestActor::Spawn(World, "FromExternalToWorld")
102 Записывает в MaterialAndMesh значение ASnapshotTestActor::Spawn(World, "MaterialAndMesh")
104 Вызывает FirstActor->SetObjectReference(SecondActor)
105 Вызывает SecondActor->SetObjectReference(FirstActor)
106 Вызывает PointToSelfActor->SetObjectReference(PointToSelfActor)
107 Вызывает FromWorldToExternal->SetObjectReference(FirstActor)
108 Вызывает FromExternalToWorld->SetObjectReference(FromExternalToWorld->CubeMesh)
110 Вызывает MaterialAndMesh->InstancedMeshComponent->SetStaticMesh(MaterialAndMesh->CubeMesh)
111 Вызывает MaterialAndMesh->InstancedMeshComponent->SetMaterial(0, MaterialAndMesh->GradientLinearMaterial)
```

<a id="sym-884011"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest::__anon61f931480502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 116 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest::__anon61f931480502(UWorld* World)
```

Лямбда AST · строки 116–125

```
115 Захват лямбды — [&]
117 Вызывает FirstActor->ClearObjectReferences()
119 Вызывает PointToSelfActor->SetObjectReference(FirstActor)
120 Вызывает FromWorldToExternal->SetObjectReference(FromWorldToExternal->CubeMesh)
121 Вызывает FromExternalToWorld->SetObjectReference(FirstActor)
123 Вызывает MaterialAndMesh->InstancedMeshComponent->SetStaticMesh(MaterialAndMesh->CylinderMesh)
124 Вызывает MaterialAndMesh->InstancedMeshComponent->SetMaterial(0, MaterialAndMesh->GradientLinearMaterial)
```

<a id="sym-884012"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest::__anon61f931480602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 129 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreReferenceProperties::RunTest::__anon61f931480602()
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — [&]
130 Вызывает TestTrue(TEXT("Cyclic Reference Restored"), FirstActor->HasObjectReference(SecondActor))
131 Вызывает TestTrue(TEXT("Reference Not Lost"), SecondActor->HasObjectReference(FirstActor))
132 Вызывает TestTrue(TEXT("Restore Pointing To Self"), PointToSelfActor->HasObjectReference(PointToSelfActor))
133 Вызывает TestTrue(TEXT("World > External > World"), FromWorldToExternal->HasObjectReference(FirstActor))
134 Вызывает TestTrue(TEXT("External > World > External"), FromExternalToWorld->HasObjectReference(FromExternalToWorld->CubeMesh))
136 Вызывает TestEqual(TEXT("Mesh"), MaterialAndMesh->InstancedMeshComponent->GetStaticMesh().Get(), ToRawPtr(MaterialAndMesh->CubeMesh))
137 Вызывает TestEqual(TEXT("Material"), MaterialAndMesh->InstancedMeshComponent->GetMaterial(0), ToRawPtr(MaterialAndMesh->GradientLinearMaterial))
```

<a id="sym-884013"></a>

## UE::LevelSnapshots::Private::Tests::FReorderReferenceCollections::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 149 · function

```
bool UE::LevelSnapshots::Private::Tests::FReorderReferenceCollections::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–153

```
152 Возвращает true
```

<a id="sym-884014"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 156 · function

```
bool UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest(const FString & Parameters)
```

AST · строки 156–196

```
158 Объявляет — ASnapshotTestActor* MaterialAndMesh = nullptr;
160 Объявляет — const FTransform StartFirstTransform(FRotator(100.f).Quaternion(), FVector(110.f) , FVector(1.f));
161 Объявляет — const FTransform EndFirstTransform(FRotator(200.f).Quaternion(), FVector(210.f) , FVector(2.f));
162 Объявляет — const FTransform StartSecondTransform(FRotator(100.f).Quaternion(), FVector(-1100.f) , FVector(1.f));
163 Объявляет — const FTransform NewThirdTransform(FRotator(-300.f).Quaternion(), FVector(-310.f) , FVector(30.f));
165 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { MaterialAndMesh = ASnapshotTestActor::Spawn(World); MaterialAndMesh->InstancedMeshComponent->AddInstance(StartFirstTransform); MaterialAndMesh->InstancedMeshComponent->AddInstance(StartSecondTransform); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { MaterialAndMesh->InstancedMeshComponent->UpdateInstanceTransform(0, EndFirstTransform); MaterialAndMesh->InstancedMeshComponent->AddInstance(NewThirdTransform); }) .ApplySnapshot() .RunTest([&]() { TestEqual(TEXT("Instance Count"), MaterialAndMesh->InstancedMeshComponent->GetInstanceCount(), 2); FTransform ActualFirstTransform, ActualSecondTransform; MaterialAndMesh->InstancedMeshComponent->GetInstanceTransform(0, ActualFirstTransform); MaterialAndMesh->InstancedMeshComponent->GetInstanceTransform(1, ActualSecondTransform); // TODO: Investigate rotation not working correcty... it is some kind of math problem that causes angle to flip, i.e. 80 and 100 represent the same angle but are obviously not equal floats... TestTrue(TEXT("Instance 1"), ActualFirstTransform.GetLocation().Equals(StartFirstTransform.GetLocation()) && ActualFirstTransform.GetScale3D().Equals(StartFirstTransform.GetScale3D())); TestTrue(TEXT("Instance 2"), ActualSecondTransform.GetLocation().Equals(StartSecondTransform.GetLocation())&& ActualSecondTransform.GetScale3D().Equals(StartSecondTransform.GetScale3D())); })
195 Возвращает true
```

<a id="sym-884015"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest::__anon61f931480702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 167 · function

```
UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest::__anon61f931480702(UWorld* World)
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [&]
168 Записывает в MaterialAndMesh значение ASnapshotTestActor::Spawn(World)
170 Вызывает MaterialAndMesh->InstancedMeshComponent->AddInstance(StartFirstTransform)
171 Вызывает MaterialAndMesh->InstancedMeshComponent->AddInstance(StartSecondTransform)
```

<a id="sym-884016"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest::__anon61f931480802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 176 · function

```
UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest::__anon61f931480802(UWorld* World)
```

Лямбда AST · строки 176–179

```
175 Захват лямбды — [&]
177 Вызывает MaterialAndMesh->InstancedMeshComponent->UpdateInstanceTransform(0, EndFirstTransform)
178 Вызывает MaterialAndMesh->InstancedMeshComponent->AddInstance(NewThirdTransform)
```

<a id="sym-884017"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest::__anon61f931480902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 183 · function

```
UE::LevelSnapshots::Private::Tests::FInstancedStaticMesh::RunTest::__anon61f931480902()
```

Лямбда AST · строки 183–193

```
182 Захват лямбды — [&]
184 Вызывает TestEqual(TEXT("Instance Count"), MaterialAndMesh->InstancedMeshComponent->GetInstanceCount(), 2)
186 Объявляет — FTransform ActualFirstTransform, ActualSecondTransform;
187 Вызывает MaterialAndMesh->InstancedMeshComponent->GetInstanceTransform(0, ActualFirstTransform)
188 Вызывает MaterialAndMesh->InstancedMeshComponent->GetInstanceTransform(1, ActualSecondTransform)
191 Вызывает TestTrue(TEXT("Instance 1"), ActualFirstTransform.GetLocation().Equals(StartFirstTransform.GetLocation()) && ActualFirstTransform.GetScale3D().Equals(StartFirstTransform.GetScale3D()))
192 Вызывает TestTrue(TEXT("Instance 2"), ActualSecondTransform.GetLocation().Equals(StartSecondTransform.GetLocation())&& ActualSecondTransform.GetScale3D().Equals(StartSecondTransform.GetScale3D()))
```

<a id="sym-884018"></a>

## UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 199 · function

```
bool UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest(const FString & Parameters)
```

AST · строки 199–224

```
201 Объявляет — ASnapshotTestActor* TestActor = nullptr;
203 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { TestActor = ASnapshotTestActor::Spawn(World); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { TestActor->DeprecatedProperty_DEPRECATED = 500; TestActor->TransientProperty = 500; }) .ApplySnapshot() .RunTest([&]() { TestEqual(TEXT("Skip Deprecated Property"), TestActor->DeprecatedProperty_DEPRECATED, 500); TestEqual(TEXT("Skip Transient Property"), TestActor->TransientProperty, 500); })
223 Возвращает true
```

<a id="sym-884019"></a>

## UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest::__anon61f931480a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 205 · function

```
UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest::__anon61f931480a02(UWorld* World)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [&]
206 Записывает в TestActor значение ASnapshotTestActor::Spawn(World)
```

<a id="sym-884020"></a>

## UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest::__anon61f931480b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 211 · function

```
UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest::__anon61f931480b02(UWorld* World)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [&]
212 Записывает в TestActor->DeprecatedProperty_DEPRECATED значение 500
213 Записывает в TestActor->TransientProperty значение 500
```

<a id="sym-884021"></a>

## UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest::__anon61f931480c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 218 · function

```
UE::LevelSnapshots::Private::Tests::FSkipTransientAndDeprecatedProperties::RunTest::__anon61f931480c02()
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — [&]
219 Вызывает TestEqual(TEXT("Skip Deprecated Property"), TestActor->DeprecatedProperty_DEPRECATED, 500)
220 Вызывает TestEqual(TEXT("Skip Transient Property"), TestActor->TransientProperty, 500)
```

<a id="sym-884022"></a>

## UE::LevelSnapshots::Private::Tests::FUnchangedActorHasNoDiff::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 230 · function

```
bool UE::LevelSnapshots::Private::Tests::FUnchangedActorHasNoDiff::RunTest(const FString & Parameters)
```

AST · строки 230–246

```
232 Объявляет — ASnapshotTestActor* Actor = nullptr;
233 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World); Actor->AllocateSubobjects(); }) .TakeSnapshot() .FilterProperties(Actor, [&](const FPropertySelectionMap& PropertySelection) { TestEqual(TEXT("Actor stays unchanged"), PropertySelection.GetKeyCount(), 0); })
245 Возвращает true
```

<a id="sym-884023"></a>

## UE::LevelSnapshots::Private::Tests::FUnchangedActorHasNoDiff::RunTest::__anon61f931480d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 235 · function

```
UE::LevelSnapshots::Private::Tests::FUnchangedActorHasNoDiff::RunTest::__anon61f931480d02(UWorld* World)
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — [&]
236 Записывает в Actor значение ASnapshotTestActor::Spawn(World)
237 Вызывает Actor->AllocateSubobjects()
```

<a id="sym-884024"></a>

## UE::LevelSnapshots::Private::Tests::FUnchangedActorHasNoDiff::RunTest::__anon61f931480e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 241 · function

```
UE::LevelSnapshots::Private::Tests::FUnchangedActorHasNoDiff::RunTest::__anon61f931480e02(const FPropertySelectionMap& PropertySelection)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [&]
242 Вызывает TestEqual(TEXT("Actor stays unchanged"), PropertySelection.GetKeyCount(), 0)
```

<a id="sym-884025"></a>

## UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 249 · function

```
bool UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest(const FString & Parameters)
```

AST · строки 249–318

```
251 Объявляет — ASnapshotTestActor* ParentOne = nullptr;
252 Объявляет — ASnapshotTestActor* ParentTwo = nullptr;
253 Объявляет — ASnapshotTestActor* Child = nullptr;
255 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ParentOne = ASnapshotTestActor::Spawn(World, "ParentOne"); ParentTwo = ASnapshotTestActor::Spawn(World, "ParentTwo"); Child = ASnapshotTestActor::Spawn(World, "Child"); Child->AttachToActor(ParentOne, FAttachmentTransformRules::KeepRelativeTransform); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Child->AttachToActor(ParentTwo, FAttachmentTransformRules::KeepRelativeTransform); }) .FilterProperties(Child, [&](const FPropertySelectionMap& PropertySelection) { const FPropertySelection* ComponentSelection = PropertySelection.GetObjectSelection(Child->GetRootComponent()).GetPropertySelection(); const bool bRootComponentSelected = ComponentSelection != nullptr; TestTrue(TEXT("Root Component has changed properties"), bRootComponentSelected); TestEqual(TEXT("No other objects changed"), PropertySelection.GetKeyCount(), 1); if (bRootComponentSelected) { // 13 = AttachParent + Relative Loc & Rot & Scale + X & Y & Z of each of Loc & Rot & Scale // See FAttachParentShowsTransformProperties for more info TestEqual(TEXT("No other properties changed"), ComponentSelection->GetSelectedProperties().Num(), 13); const FProperty* AttachParentProperty = USceneComponent::StaticClass()->FindPropertyByName(FName("AttachParent")); const FProperty* RelativeLocation = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeLocationPropertyName()); const FProperty* RelativeRotation = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeRotationPropertyName()); const FProperty* RelativeScale = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeScale3DPropertyName()); ensureMsgf(AttachParentProperty && RelativeLocation && RelativeRotation && RelativeScale, TEXT("Did property name change?")); TestTrue(TEXT("AttachParent changed"), ComponentSelection->IsPropertySelected(nullptr, AttachParentProperty)); TestTrue(TEXT("RelativeLocation changed"), ComponentSelection->IsPropertySelected(nullptr, RelativeLocation)); TestTrue(TEXT("RelativeRotation changed"), ComponentSelection->IsPropertySelected(nullptr, RelativeRotation)); TestTrue(TEXT("RelativeScale changed"), ComponentSelection->IsPropertySelected(nullptr, RelativeScale)); } }) .AccessSnapshot([&](ULevelSnapshot* Snapshot) { const TOptional<TNonNullPtr<AActor>> SnapshotChild = Snapshot->GetDeserializedActor(Child); const TOptional<TNonNullPtr<AActor>> SnapshotParentOne = Snapshot->GetDeserializedActor(ParentOne); const bool bParentsWereDeserialized = SnapshotChild && SnapshotParentOne; TestTrue(TEXT("Parents were deserialized"), bParentsWereDeserialized); if (bParentsWereDeserialized) { const bool bHasOriginalChanged = UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(Snapshot, SnapshotChild.GetValue(), Child); TestTrue(TEXT("HasOriginalChangedPropertiesSinceSnapshotWasTaken == true"), bHasOriginalChanged); TestTrue(TEXT("Snapshot has correct attach parent"), SnapshotChild.GetValue()->GetAttachParentActor() == SnapshotParentOne.GetValue()); } }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("Attach parent restored correctly"), Child->GetAttachParentActor() == ParentOne); })
317 Возвращает true
```

<a id="sym-884026"></a>

## UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931480f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 257 · function

```
UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931480f02(UWorld* World)
```

Лямбда AST · строки 257–263

```
256 Захват лямбды — [&]
258 Записывает в ParentOne значение ASnapshotTestActor::Spawn(World, "ParentOne")
259 Записывает в ParentTwo значение ASnapshotTestActor::Spawn(World, "ParentTwo")
260 Записывает в Child значение ASnapshotTestActor::Spawn(World, "Child")
262 Вызывает Child->AttachToActor(ParentOne, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-884027"></a>

## UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 267 · function

```
UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481002(UWorld* World)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [&]
268 Вызывает Child->AttachToActor(ParentTwo, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-884028"></a>

## UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 271 · function

```
UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481102(const FPropertySelectionMap& PropertySelection)
```

Лямбда AST · строки 271–293

```
270 Захват лямбды — [&]
272 Объявляет — const FPropertySelection* ComponentSelection = PropertySelection.GetObjectSelection(Child->GetRootComponent()).GetPropertySelection();
274 Объявляет — const bool bRootComponentSelected = ComponentSelection != nullptr;
275 Вызывает TestTrue(TEXT("Root Component has changed properties"), bRootComponentSelected)
276 Вызывает TestEqual(TEXT("No other objects changed"), PropertySelection.GetKeyCount(), 1)
277 Если (bRootComponentSelected)
281   Вызывает TestEqual(TEXT("No other properties changed"), ComponentSelection->GetSelectedProperties().Num(), 13)
283   Объявляет — const FProperty* AttachParentProperty = USceneComponent::StaticClass()->FindPropertyByName(FName("AttachParent"));
284   Объявляет — const FProperty* RelativeLocation = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeLocationPropertyName());
285   Объявляет — const FProperty* RelativeRotation = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeRotationPropertyName());
286   Объявляет — const FProperty* RelativeScale = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeScale3DPropertyName());
287   Вызывает ensureMsgf(AttachParentProperty && RelativeLocation && RelativeRotation && RelativeScale, TEXT("Did property name change?"))
288   Вызывает TestTrue(TEXT("AttachParent changed"), ComponentSelection->IsPropertySelected(nullptr, AttachParentProperty))
289   Вызывает TestTrue(TEXT("RelativeLocation changed"), ComponentSelection->IsPropertySelected(nullptr, RelativeLocation))
290   Вызывает TestTrue(TEXT("RelativeRotation changed"), ComponentSelection->IsPropertySelected(nullptr, RelativeRotation))
291   Вызывает TestTrue(TEXT("RelativeScale changed"), ComponentSelection->IsPropertySelected(nullptr, RelativeScale))
```

<a id="sym-884029"></a>

## UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 296 · function

```
UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481202(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 296–309

```
295 Захват лямбды — [&]
297 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotChild = Snapshot->GetDeserializedActor(Child);
298 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotParentOne = Snapshot->GetDeserializedActor(ParentOne);
300 Объявляет — const bool bParentsWereDeserialized = SnapshotChild && SnapshotParentOne;
301 Вызывает TestTrue(TEXT("Parents were deserialized"), bParentsWereDeserialized)
302 Если (bParentsWereDeserialized)
304   Объявляет — const bool bHasOriginalChanged = UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(Snapshot, SnapshotChild.GetValue(), Child);
305   Вызывает TestTrue(TEXT("HasOriginalChangedPropertiesSinceSnapshotWasTaken == true"), bHasOriginalChanged)
307   Вызывает TestTrue(TEXT("Snapshot has correct attach parent"), SnapshotChild.GetValue()->GetAttachParentActor() == SnapshotParentOne.GetValue())
```

<a id="sym-884030"></a>

## UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ApplyToWorldTests.cpp, строка 313 · function

```
UE::LevelSnapshots::Private::Tests::FActorAttachParentRestores::RunTest::__anon61f931481302()
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [&]
314 Вызывает TestTrue(TEXT("Attach parent restored correctly"), Child->GetAttachParentActor() == ParentOne)
```

<a id="sym-884031"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::MakeTestName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 22 · function

```
FString UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::MakeTestName(const TCHAR * TestName) const
```

AST · строки 22–25

```
24 Возвращает FString::Printf(TEXT("%s - %s"), *BaseName, TestName)
```

<a id="sym-884032"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::FAssetUserDataTestCase

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 29 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::FAssetUserDataTestCase(FString BaseName,FAutomationTestBase & Test)
```

AST · строки 29–32

```
30 Инициализирует — : BaseName(MoveTemp(BaseName)) , Test(Test)
32 Пустое тело функции.
```

<a id="sym-884033"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::~FAssetUserDataTestCase

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 33 · prototype

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::~FAssetUserDataTestCase()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884034"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::SpawnAssetUserDataStorerObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 35 · prototype

```
TScriptInterface<IInterface_AssetUserData> UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::SpawnAssetUserDataStorerObject(UWorld * World)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884035"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::GetAsserUserDataStorerObjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 36 · prototype

```
TScriptInterface<IInterface_AssetUserData> UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::GetAsserUserDataStorerObjectInSnapshotWorld(ULevelSnapshot * Snapshot,const TScriptInterface<IInterface_AssetUserData> & MainWorldObject)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884036"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 38 · function

```
void UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest()
```

AST · строки 38–220

```
40 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Data_Persistent;
41 Объявляет — ULevelSnapshotsTestAssetUserData_MarkedTransient* Data_MarkedTransient;
42 Объявляет — ULevelSnapshotsTestAssetUserData_TransientPackage* Data_TransientPackage;
44 Объявляет — ULevelSnapshotsTestAssetUserData_MarkedTransient* Data_MarkedTransient_Snapshot;
45 Объявляет — ULevelSnapshotsTestAssetUserData_TransientPackage* Data_TransientPackage_Snapshot;
47 Объявляет — TScriptInterface<IInterface_AssetUserData> DataStorage;
48 Объявляет — auto GetActorFromDataStorage = [&DataStorage]() { return DataStorage.GetObject()->IsA<AActor>() ? Cast<AActor>(DataStorage.GetObject()) : DataStorage.GetObject()->GetTypedOuter<AActor>(); };
56 Вызывает FSnapshotTestRunner(ETestFlags::NonTransientWorld) .ModifyWorld([&](UWorld* World) { DataStorage = SpawnAssetUserDataStorerObject(World); Data_Persistent = NewObject<ULevelSnapshotsTestAssetUserData_Persistent>(DataStorage.GetObject()); Data_MarkedTransient = NewObject<ULevelSnapshotsTestAssetUserData_MarkedTransient>(DataStorage.GetObject(), ULevelSnapshotsTestAssetUserData_MarkedTransient::StaticClass(), NAME_None, RF_Transient); Data_TransientPackage = NewObject<ULevelSnapshotsTestAssetUserData_TransientPackage>(GetTransientPackage()); Data_Persistent->Value = 10; // Intentionally put the persistent data inbetween the two transient ones that will be removed to test more positioning cases. DataStorage->AddAssetUserData(Data_MarkedTransient); DataStorage->AddAssetUserData(Data_Persistent); DataStorage->AddAssetUserData(Data_TransientPackage); }) // After taking a snapshot the asset user data is still there .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>(); ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>(); ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>(); Test.TestTrue(MakeTestName(TEXT("Persistent - After taking snapshot")), Retrieved_Persistent == Data_Persistent); Test.TestTrue(MakeTestName(TEXT("Marked Transient - After taking snapshot")), Retrieved_MarkedTransient == Data_MarkedTransient); Test.TestTrue(MakeTestName(TEXT("Transient Package - After taking snapshot")), Retrieved_TransientPackage == Data_TransientPackage); // Not implemented by UActorComponent... if (DataStorage->GetAssetUserDataArray()) { Test.TestEqual(MakeTestName(TEXT("No null entries - After taking snapshot")), DataStorage->GetAssetUserDataArray()->Num(), 3); } }) // After filtering a snapshot the asset user data is still there .FilterProperties(GetActorFromDataStorage(), [&](const FPropertySelectionMap& SelectionMap) { ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>(); ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>(); ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>(); Test.TestTrue(MakeTestName(TEXT("Persistent - After filtering")), Retrieved_Persistent == Data_Persistent); Test.TestTrue(MakeTestName(TEXT("Marked Transient - After filtering")), Retrieved_MarkedTransient == Data_MarkedTransient); Test.TestTrue(MakeTestName(TEXT("Transient Package - After filtering")), Retrieved_TransientPackage == Data_TransientPackage); // Not implemented by UActorComponent... if (DataStorage->GetAssetUserDataArray()) { Test.TestEqual(MakeTestName(TEXT("No null entries - After filtering")), DataStorage->GetAssetUserDataArray()->Num(), 3); } const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys(); Test.TestEqual(MakeTestName(TEXT("No changes detected")), ModifiedObjects.Num(), 0); }) // After applying a snapshot without diff, the data is still there .ApplySnapshot() .RunTest([&]() { ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>(); ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>(); ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>(); Test.TestTrue(MakeTestName(TEXT("Persistent - After applying")), Retrieved_Persistent == Data_Persistent); Test.TestTrue(MakeTestName(TEXT("Marked Transient - After applying")), Retrieved_MarkedTransient == Data_MarkedTransient); Test.TestTrue(MakeTestName(TEXT("Transient Package - After applying")), Retrieved_TransientPackage == Data_TransientPackage); // Not implemented by UActorComponent... if (DataStorage->GetAssetUserDataArray()) { Test.TestEqual(MakeTestName(TEXT("No null entries - After applying")), DataStorage->GetAssetUserDataArray()->Num(), 3); } }) // Removing the transient data will not restore it nor add null entries ... .ModifyWorld([&](UWorld* World) { DataStorage->RemoveUserDataOfClass(ULevelSnapshotsTestAssetUserData_MarkedTransient::StaticClass()); DataStorage->RemoveUserDataOfClass(ULevelSnapshotsTestAssetUserData_TransientPackage::StaticClass()); }) .FilterProperties(GetActorFromDataStorage(), [&](const FPropertySelectionMap& SelectionMap) { const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys(); Test.TestEqual(MakeTestName(TEXT("Transient objects should not be added back")), ModifiedObjects.Num(), 0); }) .ApplySnapshot() .RunTest([&]() { ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>(); Test.TestTrue(MakeTestName(TEXT("Persistent - Still exists after removing transient data")), Retrieved_Persistent == Data_Persistent); // Not implemented by UActorComponent... if (DataStorage->GetAssetUserDataArray()) { Test.TestEqual(MakeTestName(TEXT("Persistent - No null entries were added after removing transient data")), DataStorage->GetAssetUserDataArray()->Num(), 1); } }) // ... and adding transient data will not prompt to remove it .TakeSnapshot(TEXT("WithoutTransientData")) .FilterProperties(GetActorFromDataStorage(), [&](const FPropertySelectionMap& SelectionMap) { const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys(); Test.TestEqual(MakeTestName(TEXT("Transient objects should not be added back")), ModifiedObjects.Num(), 0); }, nullptr, TEXT("WithoutTransientData")) .ApplySnapshot(nullptr, TEXT("WithoutTransientData")) .RunTest([&]() { ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>(); Test.TestTrue(MakeTestName(TEXT("Persistent - Still exists after removing transient data")), Retrieved_Persistent == Data_Persistent); // Not implemented by UActorComponent... if (DataStorage->GetAssetUserDataArray()) { Test.TestEqual(MakeTestName(TEXT("Persistent - No null entries were added after removing transient data")), DataStorage->GetAssetUserDataArray()->Num(), 1); } }) // Manually add back the transient data to perform more tests .ModifyWorld([&](UWorld* World) { DataStorage->AddAssetUserData(Data_MarkedTransient); DataStorage->AddAssetUserData(Data_TransientPackage); }) // Simulate some engine system adding the transient object to the snapshot version... .AccessSnapshot([&](ULevelSnapshot* Snapshot) { const TScriptInterface<IInterface_AssetUserData> SnapshotObject = GetAsserUserDataStorerObjectInSnapshotWorld(Snapshot, DataStorage); Data_MarkedTransient_Snapshot = NewObject<ULevelSnapshotsTestAssetUserData_MarkedTransient>(SnapshotObject.GetObject(), ULevelSnapshotsTestAssetUserData_MarkedTransient::StaticClass(), NAME_None, RF_Transient); Data_TransientPackage_Snapshot = NewObject<ULevelSnapshotsTestAssetUserData_TransientPackage>(GetTransientPackage()); SnapshotObject->AddAssetUserData(Data_MarkedTransient_Snapshot); SnapshotObject->AddAssetUserData(Data_TransientPackage_Snapshot); }) .FilterProperties(GetActorFromDataStorage(), [&](const FPropertySelectionMap& SelectionMap) { const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys(); Test.TestEqual(MakeTestName(TEXT("Transient objects in snapshot world are ignored")), ModifiedObjects.Num(), 0); }) // Persistent asset user data is restored and transient ones are left untouched .ModifyWorld([&](UWorld* World) { DataStorage->RemoveUserDataOfClass(ULevelSnapshotsTestAssetUserData_Persistent::StaticClass()); }) .ApplySnapshot() .RunTest([&]() { ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>(); ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>(); ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>(); Test.TestTrue(MakeTestName(TEXT("Persistent - After removing and applying")), Retrieved_Persistent != nullptr); if (Retrieved_Persistent) { Test.TestEqual(MakeTestName(TEXT("Persistent - Correct value restored")), Retrieved_Persistent->Value, 10); } Test.TestTrue(MakeTestName(TEXT("Marked Transient - After removing and applying")), Retrieved_MarkedTransient == Data_MarkedTransient); Test.TestTrue(MakeTestName(TEXT("Transient Package - After removing and applying")), Retrieved_TransientPackage == Data_TransientPackage); // Not implemented by UActorComponent... if (DataStorage->GetAssetUserDataArray()) { Test.TestEqual(MakeTestName(TEXT("No null entries - After removing and applying")), DataStorage->GetAssetUserDataArray()->Num(), 3); } })
```

<a id="sym-884037"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 49 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300102()
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [&DataStorage]
50 Возвращает DataStorage.GetObject()->IsA<AActor>() ? Cast<AActor>(DataStorage.GetObject()) : DataStorage.GetObject()->GetTypedOuter<AActor>()
```

<a id="sym-884038"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 58 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300202(UWorld* World)
```

Лямбда AST · строки 58–71

```
57 Захват лямбды — [&]
59 Записывает в DataStorage значение SpawnAssetUserDataStorerObject(World)
61 Записывает в Data_Persistent значение NewObject<ULevelSnapshotsTestAssetUserData_Persistent>(DataStorage.GetObject())
62 Записывает в Data_MarkedTransient значение NewObject<ULevelSnapshotsTestAssetUserData_MarkedTransient>(DataStorage.GetObject(), ULevelSnapshotsTestAssetUserData_MarkedTransient::StaticClass(), NAME_None, RF_Transient)
63 Записывает в Data_TransientPackage значение NewObject<ULevelSnapshotsTestAssetUserData_TransientPackage>(GetTransientPackage())
65 Записывает в Data_Persistent->Value значение 10
68 Вызывает DataStorage->AddAssetUserData(Data_MarkedTransient)
69 Вызывает DataStorage->AddAssetUserData(Data_Persistent)
70 Вызывает DataStorage->AddAssetUserData(Data_TransientPackage)
```

<a id="sym-884039"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 76 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300302(UWorld* World)
```

Лямбда AST · строки 76–89

```
75 Захват лямбды — [&]
77 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>();
78 Объявляет — ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>();
79 Объявляет — ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>();
81 Вызывает Test.TestTrue(MakeTestName(TEXT("Persistent - After taking snapshot")), Retrieved_Persistent == Data_Persistent)
82 Вызывает Test.TestTrue(MakeTestName(TEXT("Marked Transient - After taking snapshot")), Retrieved_MarkedTransient == Data_MarkedTransient)
83 Вызывает Test.TestTrue(MakeTestName(TEXT("Transient Package - After taking snapshot")), Retrieved_TransientPackage == Data_TransientPackage)
85 Если (DataStorage->GetAssetUserDataArray())
87   Вызывает Test.TestEqual(MakeTestName(TEXT("No null entries - After taking snapshot")), DataStorage->GetAssetUserDataArray()->Num(), 3)
```

<a id="sym-884040"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 93 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300402(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 93–109

```
92 Захват лямбды — [&]
94 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>();
95 Объявляет — ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>();
96 Объявляет — ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>();
98 Вызывает Test.TestTrue(MakeTestName(TEXT("Persistent - After filtering")), Retrieved_Persistent == Data_Persistent)
99 Вызывает Test.TestTrue(MakeTestName(TEXT("Marked Transient - After filtering")), Retrieved_MarkedTransient == Data_MarkedTransient)
100 Вызывает Test.TestTrue(MakeTestName(TEXT("Transient Package - After filtering")), Retrieved_TransientPackage == Data_TransientPackage)
102 Если (DataStorage->GetAssetUserDataArray())
104   Вызывает Test.TestEqual(MakeTestName(TEXT("No null entries - After filtering")), DataStorage->GetAssetUserDataArray()->Num(), 3)
107 Объявляет — const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys();
108 Вызывает Test.TestEqual(MakeTestName(TEXT("No changes detected")), ModifiedObjects.Num(), 0)
```

<a id="sym-884041"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 114 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300502()
```

Лямбда AST · строки 114–127

```
113 Захват лямбды — [&]
115 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>();
116 Объявляет — ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>();
117 Объявляет — ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>();
119 Вызывает Test.TestTrue(MakeTestName(TEXT("Persistent - After applying")), Retrieved_Persistent == Data_Persistent)
120 Вызывает Test.TestTrue(MakeTestName(TEXT("Marked Transient - After applying")), Retrieved_MarkedTransient == Data_MarkedTransient)
121 Вызывает Test.TestTrue(MakeTestName(TEXT("Transient Package - After applying")), Retrieved_TransientPackage == Data_TransientPackage)
123 Если (DataStorage->GetAssetUserDataArray())
125   Вызывает Test.TestEqual(MakeTestName(TEXT("No null entries - After applying")), DataStorage->GetAssetUserDataArray()->Num(), 3)
```

<a id="sym-884042"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 131 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300602(UWorld* World)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [&]
132 Вызывает DataStorage->RemoveUserDataOfClass(ULevelSnapshotsTestAssetUserData_MarkedTransient::StaticClass())
133 Вызывает DataStorage->RemoveUserDataOfClass(ULevelSnapshotsTestAssetUserData_TransientPackage::StaticClass())
```

<a id="sym-884043"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 136 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300702(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 136–139

```
135 Захват лямбды — [&]
137 Объявляет — const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys();
138 Вызывает Test.TestEqual(MakeTestName(TEXT("Transient objects should not be added back")), ModifiedObjects.Num(), 0)
```

<a id="sym-884044"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 142 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300802()
```

Лямбда AST · строки 142–150

```
141 Захват лямбды — [&]
143 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>();
144 Вызывает Test.TestTrue(MakeTestName(TEXT("Persistent - Still exists after removing transient data")), Retrieved_Persistent == Data_Persistent)
146 Если (DataStorage->GetAssetUserDataArray())
148   Вызывает Test.TestEqual(MakeTestName(TEXT("Persistent - No null entries were added after removing transient data")), DataStorage->GetAssetUserDataArray()->Num(), 1)
```

<a id="sym-884045"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 155 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300902(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [&]
156 Объявляет — const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys();
157 Вызывает Test.TestEqual(MakeTestName(TEXT("Transient objects should not be added back")), ModifiedObjects.Num(), 0)
```

<a id="sym-884046"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 161 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300a02()
```

Лямбда AST · строки 161–169

```
160 Захват лямбды — [&]
162 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>();
163 Вызывает Test.TestTrue(MakeTestName(TEXT("Persistent - Still exists after removing transient data")), Retrieved_Persistent == Data_Persistent)
165 Если (DataStorage->GetAssetUserDataArray())
167   Вызывает Test.TestEqual(MakeTestName(TEXT("Persistent - No null entries were added after removing transient data")), DataStorage->GetAssetUserDataArray()->Num(), 1)
```

<a id="sym-884047"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 173 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300b02(UWorld* World)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [&]
174 Вызывает DataStorage->AddAssetUserData(Data_MarkedTransient)
175 Вызывает DataStorage->AddAssetUserData(Data_TransientPackage)
```

<a id="sym-884048"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 180 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300c02(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [&]
181 Объявляет — const TScriptInterface<IInterface_AssetUserData> SnapshotObject = GetAsserUserDataStorerObjectInSnapshotWorld(Snapshot, DataStorage);
182 Записывает в Data_MarkedTransient_Snapshot значение NewObject<ULevelSnapshotsTestAssetUserData_MarkedTransient>(SnapshotObject.GetObject(), ULevelSnapshotsTestAssetUserData_MarkedTransient::StaticClass(), NAME_None, RF_Transient)
183 Записывает в Data_TransientPackage_Snapshot значение NewObject<ULevelSnapshotsTestAssetUserData_TransientPackage>(GetTransientPackage())
184 Вызывает SnapshotObject->AddAssetUserData(Data_MarkedTransient_Snapshot)
185 Вызывает SnapshotObject->AddAssetUserData(Data_TransientPackage_Snapshot)
```

<a id="sym-884049"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 188 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300d02(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — [&]
189 Объявляет — const TArray<FSoftObjectPath> ModifiedObjects = SelectionMap.GetKeys();
190 Вызывает Test.TestEqual(MakeTestName(TEXT("Transient objects in snapshot world are ignored")), ModifiedObjects.Num(), 0)
```

<a id="sym-884050"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 195 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300e02(UWorld* World)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [&]
196 Вызывает DataStorage->RemoveUserDataOfClass(ULevelSnapshotsTestAssetUserData_Persistent::StaticClass())
```

<a id="sym-884051"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 200 · function

```
UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase::RunTest::__anon1eb89a300f02()
```

Лямбда AST · строки 200–218

```
199 Захват лямбды — [&]
201 Объявляет — ULevelSnapshotsTestAssetUserData_Persistent* Retrieved_Persistent = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_Persistent>();
202 Объявляет — ULevelSnapshotsTestAssetUserData_MarkedTransient* Retrieved_MarkedTransient = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_MarkedTransient>();
203 Объявляет — ULevelSnapshotsTestAssetUserData_TransientPackage* Retrieved_TransientPackage = DataStorage->GetAssetUserData<ULevelSnapshotsTestAssetUserData_TransientPackage>();
205 Вызывает Test.TestTrue(MakeTestName(TEXT("Persistent - After removing and applying")), Retrieved_Persistent != nullptr)
206 Если (Retrieved_Persistent)
208   Вызывает Test.TestEqual(MakeTestName(TEXT("Persistent - Correct value restored")), Retrieved_Persistent->Value, 10)
211 Вызывает Test.TestTrue(MakeTestName(TEXT("Marked Transient - After removing and applying")), Retrieved_MarkedTransient == Data_MarkedTransient)
212 Вызывает Test.TestTrue(MakeTestName(TEXT("Transient Package - After removing and applying")), Retrieved_TransientPackage == Data_TransientPackage)
214 Если (DataStorage->GetAssetUserDataArray())
216   Вызывает Test.TestEqual(MakeTestName(TEXT("No null entries - After removing and applying")), DataStorage->GetAssetUserDataArray()->Num(), 3)
```

<a id="sym-884052"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase_InComponent::SpawnAssetUserDataStorerObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 230 · function

```
TScriptInterface<IInterface_AssetUserData> UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase_InComponent::SpawnAssetUserDataStorerObject(UWorld * World)
```

AST · строки 230–233

```
232 Возвращает ASnapshotTestActor::Spawn(World)->TestComponent
```

<a id="sym-884053"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase_InComponent::GetAsserUserDataStorerObjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 235 · function

```
TScriptInterface<IInterface_AssetUserData> UE::LevelSnapshots::Private::Tests::FAssetUserDataTestCase_InComponent::GetAsserUserDataStorerObjectInSnapshotWorld(ULevelSnapshot * Snapshot,const TScriptInterface<IInterface_AssetUserData> & MainWorldObject)
```

AST · строки 235–240

```
237 Объявляет — UActorComponent* Component = Cast<UActorComponent>(MainWorldObject.GetObject());
238 Объявляет — TOptional<TNonNullPtr<AActor>> SnapshotActor = Snapshot->GetDeserializedActor(Component->GetOwner());
239 Возвращает SnapshotActor ? Cast<ASnapshotTestActor>(SnapshotActor->Get())->TestComponent : nullptr
```

<a id="sym-884054"></a>

## UE::LevelSnapshots::Private::Tests::FAssetUserDataTests::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/AssetUserDataTests.cpp, строка 252 · function

```
bool UE::LevelSnapshots::Private::Tests::FAssetUserDataTests::RunTest(const FString & Parameters)
```

AST · строки 252–260

```
254 Объявляет — FAssetUserDataTestCase_InComponent ComponentTest(TEXT("ComponentTest"), *this);
257 Вызывает ComponentTest.RunTest()
259 Возвращает true
```

<a id="sym-884055"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 30 · function

```
bool UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest(const FString & Parameters)
```

AST · строки 30–131

```
32 Объявляет — ASnapshotTestActor* Actor = nullptr;
33 Объявляет — UStaticMeshComponent* InstancedStaysOnActor = nullptr;
34 Объявляет — UStaticMeshComponent* InstancedRemovedFromActor = nullptr;
35 Объявляет — UStaticMeshComponent* InstancedAddedToActor = nullptr;
36 Объявляет — UStaticMeshComponent* NativeRemovedFromActor = nullptr;
37 Объявляет — UStaticMeshComponent* NativedAddedWithoutPropertyReference = nullptr;
38 Объявляет — UStaticMeshComponent* NativedAddedWithPropertyReference = nullptr;
41 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World);; InstancedStaysOnActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedStaysOnActor"); Actor->AddInstanceComponent(InstancedStaysOnActor); InstancedRemovedFromActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedRemovedFromActor"); Actor->AddInstanceComponent(InstancedRemovedFromActor); NativeRemovedFromActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "NativeRemovedFromActor"); InstancedStaysOnActor->SetRelativeLocation(FVector(10,20,30)); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->RemoveOwnedComponent(InstancedRemovedFromActor); Actor->RemoveOwnedComponent(NativeRemovedFromActor); InstancedAddedToActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedAddedToActor"); Actor->AddInstanceComponent(InstancedAddedToActor); NativedAddedWithoutPropertyReference = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "NativedAddedWithoutPropertyReference"); InstancedStaysOnActor->SetRelativeLocation(FVector(100,200,300)); }) .FilterProperties(Actor, [&](const FPropertySelectionMap& PropertySelectionMap) { const UE::LevelSnapshots::FRestorableObjectSelection ObjectSelection = PropertySelectionMap.GetObjectSelection(Actor); const UE::LevelSnapshots::FAddedAndRemovedComponentInfo* Selection = ObjectSelection.GetComponentSelection(); TestTrue(TEXT("Has Component Diff"), Selection != nullptr); if (!Selection) { return; } TestTrue(TEXT("Added instanced component should be removed"), Selection->EditorWorldComponentsToRemove.Contains(InstancedAddedToActor)); TestEqual(TEXT("Num components to remove"), Selection->EditorWorldComponentsToRemove.Num(), 1); // Native components are only tracked if they have a component reference; see FComponentEditorUtils::CanEditComponentInstance TestTrue(TEXT("Added native component without property references is ignored"), !Selection->EditorWorldComponentsToRemove.Contains(NativedAddedWithoutPropertyReference)); // NativeRemovedFromActor has no component reference so it is skipped; see FComponentEditorUtils::CanEditComponentInstance. TestEqual(TEXT("Num components to add back"), Selection->SnapshotComponentsToAdd.Num(), 1); TSet<FString> NamesToCheck { "InstancedRemovedFromActor" }; for (auto AddBackIt = Selection->SnapshotComponentsToAdd.CreateConstIterator(); AddBackIt; ++AddBackIt) { TestTrue(TEXT("Component should be added back"), NamesToCheck.Contains(AddBackIt->Get()->GetName())); } TestTrue(TEXT("Remaining instanced component has property selection"), PropertySelectionMap.GetObjectSelection(InstancedStaysOnActor).GetPropertySelection() != nullptr); })
96 Объявляет — AActor* ActorWithAddedComponent = nullptr;
97 Объявляет — UActorComponent* AddedComponent = nullptr;
98 Объявляет — AActor* ActorWithRemovedComponent = nullptr;
99 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ActorWithAddedComponent = ASnapshotTestActor::Spawn(World, "ActorWithAddedComponent"); ActorWithRemovedComponent = ASnapshotTestActor::Spawn(World, "ActorWithRemovedComponent"); AddedComponent = NewObject<UStaticMeshComponent>(ActorWithRemovedComponent, UStaticMeshComponent::StaticClass(), "AddedComponent"); ActorWithRemovedComponent->AddInstanceComponent(AddedComponent); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ActorWithRemovedComponent->RemoveOwnedComponent(AddedComponent); AddedComponent = NewObject<UStaticMeshComponent>(ActorWithAddedComponent, UStaticMeshComponent::StaticClass(), "AddedComponent"); ActorWithAddedComponent->AddInstanceComponent(AddedComponent); }) .AccessSnapshot([&](ULevelSnapshot* Snapshot) { const TOptional<TNonNullPtr<AActor>> SnapshotActorWithAddedComponent = Snapshot->GetDeserializedActor(ActorWithAddedComponent); const TOptional<TNonNullPtr<AActor>> SnapshotActorWithRemovedComponent = Snapshot->GetDeserializedActor(ActorWithRemovedComponent); if (!ensure(SnapshotActorWithAddedComponent.IsSet() && SnapshotActorWithRemovedComponent.IsSet())) { return; } TestTrue(TEXT("ActorWithAddedComponent: HasOriginalChangedPropertiesSinceSnapshotWasTaken"), UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(Snapshot, SnapshotActorWithAddedComponent.GetValue(), ActorWithAddedComponent)); TestTrue(TEXT("ActorWithRemovedComponent: HasOriginalChangedPropertiesSinceSnapshotWasTaken"), UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(Snapshot, SnapshotActorWithRemovedComponent.GetValue(), ActorWithRemovedComponent)); })
130 Возвращает true
```

<a id="sym-884056"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 43 · function

```
UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0102(UWorld* World)
```

Лямбда AST · строки 43–53

```
42 Захват лямбды — [&]
44 Записывает в Actor значение ASnapshotTestActor::Spawn(World)
44 Операция — ;
46 Записывает в InstancedStaysOnActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedStaysOnActor")
47 Вызывает Actor->AddInstanceComponent(InstancedStaysOnActor)
48 Записывает в InstancedRemovedFromActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedRemovedFromActor")
49 Вызывает Actor->AddInstanceComponent(InstancedRemovedFromActor)
50 Записывает в NativeRemovedFromActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "NativeRemovedFromActor")
52 Вызывает InstancedStaysOnActor->SetRelativeLocation(FVector(10,20,30))
```

<a id="sym-884057"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 56 · function

```
UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0202(UWorld* World)
```

Лямбда AST · строки 56–65

```
55 Захват лямбды — [&]
57 Вызывает Actor->RemoveOwnedComponent(InstancedRemovedFromActor)
58 Вызывает Actor->RemoveOwnedComponent(NativeRemovedFromActor)
60 Записывает в InstancedAddedToActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedAddedToActor")
61 Вызывает Actor->AddInstanceComponent(InstancedAddedToActor)
62 Записывает в NativedAddedWithoutPropertyReference значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "NativedAddedWithoutPropertyReference")
64 Вызывает InstancedStaysOnActor->SetRelativeLocation(FVector(100,200,300))
```

<a id="sym-884058"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 68 · function

```
UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0302(const FPropertySelectionMap& PropertySelectionMap)
```

Лямбда AST · строки 68–93

```
67 Захват лямбды — [&]
69 Объявляет — const UE::LevelSnapshots::FRestorableObjectSelection ObjectSelection = PropertySelectionMap.GetObjectSelection(Actor);
71 Объявляет — const UE::LevelSnapshots::FAddedAndRemovedComponentInfo* Selection = ObjectSelection.GetComponentSelection();
72 Вызывает TestTrue(TEXT("Has Component Diff"), Selection != nullptr)
73 Если (!Selection)
75   Завершает вызов без значения
78 Вызывает TestTrue(TEXT("Added instanced component should be removed"), Selection->EditorWorldComponentsToRemove.Contains(InstancedAddedToActor))
79 Вызывает TestEqual(TEXT("Num components to remove"), Selection->EditorWorldComponentsToRemove.Num(), 1)
82 Вызывает TestTrue(TEXT("Added native component without property references is ignored"), !Selection->EditorWorldComponentsToRemove.Contains(NativedAddedWithoutPropertyReference))
85 Вызывает TestEqual(TEXT("Num components to add back"), Selection->SnapshotComponentsToAdd.Num(), 1)
86 Объявляет — TSet<FString> NamesToCheck { "InstancedRemovedFromActor" };
87 Цикл — for (auto AddBackIt = Selection->SnapshotComponentsToAdd.CreateConstIterator(); AddBackIt; ++AddBackIt)
89   Вызывает TestTrue(TEXT("Component should be added back"), NamesToCheck.Contains(AddBackIt->Get()->GetName()))
92 Вызывает TestTrue(TEXT("Remaining instanced component has property selection"), PropertySelectionMap.GetObjectSelection(InstancedStaysOnActor).GetPropertySelection() != nullptr)
```

<a id="sym-884059"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 101 · function

```
UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0402(UWorld* World)
```

Лямбда AST · строки 101–107

```
100 Захват лямбды — [&]
102 Записывает в ActorWithAddedComponent значение ASnapshotTestActor::Spawn(World, "ActorWithAddedComponent")
103 Записывает в ActorWithRemovedComponent значение ASnapshotTestActor::Spawn(World, "ActorWithRemovedComponent")
105 Записывает в AddedComponent значение NewObject<UStaticMeshComponent>(ActorWithRemovedComponent, UStaticMeshComponent::StaticClass(), "AddedComponent")
106 Вызывает ActorWithRemovedComponent->AddInstanceComponent(AddedComponent)
```

<a id="sym-884060"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 111 · function

```
UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0502(UWorld* World)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [&]
112 Вызывает ActorWithRemovedComponent->RemoveOwnedComponent(AddedComponent)
114 Записывает в AddedComponent значение NewObject<UStaticMeshComponent>(ActorWithAddedComponent, UStaticMeshComponent::StaticClass(), "AddedComponent")
115 Вызывает ActorWithAddedComponent->AddInstanceComponent(AddedComponent)
```

<a id="sym-884061"></a>

## UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 118 · function

```
UE::LevelSnapshots::Private::Tests::FAddedAndRemovedComponentsCorrectOnSnapshotActorAndGenerateDiff::RunTest::__anoncdfe9e2a0602(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 118–128

```
117 Захват лямбды — [&]
119 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotActorWithAddedComponent = Snapshot->GetDeserializedActor(ActorWithAddedComponent);
120 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotActorWithRemovedComponent = Snapshot->GetDeserializedActor(ActorWithRemovedComponent);
121 Если (!ensure(SnapshotActorWithAddedComponent.IsSet() && SnapshotActorWithRemovedComponent.IsSet()))
123   Завершает вызов без значения
126 Вызывает TestTrue(TEXT("ActorWithAddedComponent: HasOriginalChangedPropertiesSinceSnapshotWasTaken"), UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(Snapshot, SnapshotActorWithAddedComponent.GetValue(), ActorWithAddedComponent))
127 Вызывает TestTrue(TEXT("ActorWithRemovedComponent: HasOriginalChangedPropertiesSinceSnapshotWasTaken"), UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(Snapshot, SnapshotActorWithRemovedComponent.GetValue(), ActorWithRemovedComponent))
```

<a id="sym-884062"></a>

## UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 144 · function

```
bool UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest(const FString & Parameters)
```

AST · строки 144–172

```
146 Объявляет — ASnapshotTestActor* Actor = nullptr;
148 Объявляет — UInstancedStaticMeshComponent* OriginalMeshComp = nullptr;
149 Объявляет — UPointLightComponent* OriginalLightComp = nullptr;
151 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World);; OriginalMeshComp = Actor->InstancedMeshComponent; OriginalLightComp = Actor->PointLightComponent; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->PointLightComponent = nullptr; }) .ApplySnapshot() .RunTest([&]() { TestEqual(TEXT("Component reference was not changed"), ToRawPtr(Actor->InstancedMeshComponent), OriginalMeshComp); TestEqual(TEXT("Component reference is correctly restored"), ToRawPtr(Actor->PointLightComponent), OriginalLightComp); })
171 Возвращает true
```

<a id="sym-884063"></a>

## UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest::__anoncdfe9e2a0702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 153 · function

```
UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest::__anoncdfe9e2a0702(UWorld* World)
```

Лямбда AST · строки 153–158

```
152 Захват лямбды — [&]
154 Записывает в Actor значение ASnapshotTestActor::Spawn(World)
154 Операция — ;
156 Записывает в OriginalMeshComp значение Actor->InstancedMeshComponent
157 Записывает в OriginalLightComp значение Actor->PointLightComponent
```

<a id="sym-884064"></a>

## UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest::__anoncdfe9e2a0802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 161 · function

```
UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest::__anoncdfe9e2a0802(UWorld* World)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&]
162 Записывает в Actor->PointLightComponent значение nullptr
```

<a id="sym-884065"></a>

## UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest::__anoncdfe9e2a0902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 166 · function

```
UE::LevelSnapshots::Private::Tests::FAreComponentReferenceValidAfterRestore::RunTest::__anoncdfe9e2a0902()
```

Лямбда AST · строки 166–169

```
165 Захват лямбды — [&]
167 Вызывает TestEqual(TEXT("Component reference was not changed"), ToRawPtr(Actor->InstancedMeshComponent), OriginalMeshComp)
168 Вызывает TestEqual(TEXT("Component reference is correctly restored"), ToRawPtr(Actor->PointLightComponent), OriginalLightComp)
```

<a id="sym-884066"></a>

## UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 184 · function

```
bool UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest(const FString & Parameters)
```

AST · строки 184–211

```
186 Объявляет — ASnapshotTestActor* Actor = nullptr;
188 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World);; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { // Just here so we definitely detect changes on the actor Actor->IntProperty = 12345; }) .FilterProperties(Actor, [&](const FPropertySelectionMap& PropertySelectionMap) { const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Actor).GetPropertySelection(); const FProperty* PointLightComponent = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, PointLightComponent)); const FProperty* CubeMesh = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, CubeMesh)); TestTrue(TEXT("Component does not have diff"), !SelectedSubobjectProperties->IsPropertySelected(nullptr, PointLightComponent)); TestTrue(TEXT("Asset does not have diff"), !SelectedSubobjectProperties->IsPropertySelected(nullptr, CubeMesh)); })
210 Возвращает true
```

<a id="sym-884067"></a>

## UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest::__anoncdfe9e2a0a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 190 · function

```
UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest::__anoncdfe9e2a0a02(UWorld* World)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [&]
191 Записывает в Actor значение ASnapshotTestActor::Spawn(World)
191 Операция — ;
```

<a id="sym-884068"></a>

## UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest::__anoncdfe9e2a0b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 195 · function

```
UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest::__anoncdfe9e2a0b02(UWorld* World)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [&]
197 Записывает в Actor->IntProperty значение 12345
```

<a id="sym-884069"></a>

## UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest::__anoncdfe9e2a0c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 200 · function

```
UE::LevelSnapshots::Private::Tests::FEquivalentObjectReferencesDoNotHaveDiff::RunTest::__anoncdfe9e2a0c02(const FPropertySelectionMap& PropertySelectionMap)
```

Лямбда AST · строки 200–208

```
199 Захват лямбды — [&]
201 Объявляет — const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Actor).GetPropertySelection();
203 Объявляет — const FProperty* PointLightComponent = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, PointLightComponent));
204 Объявляет — const FProperty* CubeMesh = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, CubeMesh));
206 Вызывает TestTrue(TEXT("Component does not have diff"), !SelectedSubobjectProperties->IsPropertySelected(nullptr, PointLightComponent))
207 Вызывает TestTrue(TEXT("Asset does not have diff"), !SelectedSubobjectProperties->IsPropertySelected(nullptr, CubeMesh))
```

<a id="sym-884070"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 219 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest(const FString & Parameters)
```

AST · строки 219–323

```
221 Объявляет — ASnapshotTestActor* Actor = nullptr;
222 Объявляет — UStaticMeshComponent* InstancedStaysOnActor = nullptr;
223 Объявляет — UStaticMeshComponent* InstancedRemovedFromActor = nullptr;
224 Объявляет — UStaticMeshComponent* InstancedAddedToActor = nullptr;
226 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World);; // This component will stay on the actor InstancedStaysOnActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedStaysOnActor"); Actor->AddInstanceComponent(InstancedStaysOnActor); InstancedStaysOnActor->SetStaticMesh(Actor->CubeMesh); InstancedStaysOnActor->SetRelativeLocation(FVector(100, 200, 300)); InstancedStaysOnActor->AttachToComponent(Actor->GetMesh(), FAttachmentTransformRules::KeepRelativeTransform); // This component will be recreated InstancedRemovedFromActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedRemovedFromActor"); Actor->AddInstanceComponent(InstancedRemovedFromActor); InstancedRemovedFromActor->SetStaticMesh(Actor->CylinderMesh); InstancedRemovedFromActor->SetRelativeLocation(FVector(1, 2, 3)); InstancedRemovedFromActor->AttachToComponent(Actor->GetMesh(), FAttachmentTransformRules::KeepRelativeTransform); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { InstancedStaysOnActor->SetStaticMesh(nullptr); InstancedStaysOnActor->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform); InstancedStaysOnActor->SetRelativeLocation(FVector(1000, 2000, 3000)); InstancedRemovedFromActor->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform); InstancedRemovedFromActor->SetRelativeLocation(FVector(10, 20, 30)); InstancedRemovedFromActor->DestroyComponent(); InstancedAddedToActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedAddedToActor"); Actor->AddInstanceComponent(InstancedAddedToActor); }) // Exists on snapshot? .AccessSnapshot([&](ULevelSnapshot* Snapshot) { const TOptional<TNonNullPtr<AActor>> CounterpartActor = Snapshot->GetDeserializedActor(Actor); if (!ensureAlways(CounterpartActor)) { return; } UActorComponent* const* CounterpartComponent = CounterpartActor.GetValue()->GetInstanceComponents().FindByPredicate([](UActorComponent* Component) { return Component->GetFName() == "InstancedStaysOnActor"; }); TestTrue(TEXT("Instanced component in InstancedComponents array on snapshot counterpart"), CounterpartComponent != nullptr); if (!CounterpartComponent) { return; } USceneComponent* AsSceneComponent = Cast<USceneComponent>(*CounterpartComponent); ASnapshotTestActor* CastedCounterpartActor = Cast<ASnapshotTestActor>(CounterpartActor->Get()); check(AsSceneComponent); TestTrue(TEXT("Snapshot attach parent correct"), AsSceneComponent->GetAttachParent() == CastedCounterpartActor->GetMesh()); }) // Restores correctly? .ApplySnapshot() .RunTest([&]() { // Instanced component that stayed TestEqual(TEXT("Instanced component static mesh was restored"), ToRawPtr(InstancedStaysOnActor->GetStaticMesh()), ToRawPtr(Actor->CubeMesh)); TestEqual(TEXT("Instanced component relative location was restored"), InstancedStaysOnActor->GetRelativeLocation(), FVector(100, 200, 300)); TestTrue(TEXT("Instanced component attach parent was restored"), InstancedStaysOnActor->GetAttachParent() == Actor->GetMesh()); // Component was removed UActorComponent* const* RemovedComponent = Actor->GetInstanceComponents().FindByPredicate([&](UActorComponent* Component) { return Component->GetFName() == "InstancedAddedToActor"; }); TestTrue(TEXT("Instanced component was removed from actor"), RemovedComponent == nullptr); TestTrue(TEXT("Removed component is marked from destroy"), !IsValid(InstancedAddedToActor)); // Component was added back UActorComponent* const* PossibleRecreatedComponent = Actor->GetInstanceComponents().FindByPredicate([&](UActorComponent* Component) { return Component->GetFName() == "InstancedRemovedFromActor"; }); if (!PossibleRecreatedComponent) { AddError(TEXT("Removed instanced component was not added back.")); return; } UStaticMeshComponent* RecreatedComponent = Cast<UStaticMeshComponent>(*PossibleRecreatedComponent); TestEqual(TEXT("Recreated component has correct mesh"), ToRawPtr(RecreatedComponent->GetStaticMesh()), ToRawPtr(Actor->CylinderMesh)); TestEqual(TEXT("Recreated component has correct relative location"), RecreatedComponent->GetRelativeLocation(), FVector(1, 2, 3)); TestTrue(TEXT("Recreated component attach parent was restored"), RecreatedComponent->GetAttachParent() == Actor->GetMesh()); })
322 Возвращает true
```

<a id="sym-884071"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 228 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0d02(UWorld* World)
```

Лямбда AST · строки 228–247

```
227 Захват лямбды — [&]
229 Записывает в Actor значение ASnapshotTestActor::Spawn(World)
229 Операция — ;
232 Записывает в InstancedStaysOnActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedStaysOnActor")
233 Вызывает Actor->AddInstanceComponent(InstancedStaysOnActor)
235 Вызывает InstancedStaysOnActor->SetStaticMesh(Actor->CubeMesh)
236 Вызывает InstancedStaysOnActor->SetRelativeLocation(FVector(100, 200, 300))
237 Вызывает InstancedStaysOnActor->AttachToComponent(Actor->GetMesh(), FAttachmentTransformRules::KeepRelativeTransform)
241 Записывает в InstancedRemovedFromActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedRemovedFromActor")
242 Вызывает Actor->AddInstanceComponent(InstancedRemovedFromActor)
244 Вызывает InstancedRemovedFromActor->SetStaticMesh(Actor->CylinderMesh)
245 Вызывает InstancedRemovedFromActor->SetRelativeLocation(FVector(1, 2, 3))
246 Вызывает InstancedRemovedFromActor->AttachToComponent(Actor->GetMesh(), FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-884072"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 250 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0e02(UWorld* World)
```

Лямбда AST · строки 250–261

```
249 Захват лямбды — [&]
251 Вызывает InstancedStaysOnActor->SetStaticMesh(nullptr)
252 Вызывает InstancedStaysOnActor->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
253 Вызывает InstancedStaysOnActor->SetRelativeLocation(FVector(1000, 2000, 3000))
255 Вызывает InstancedRemovedFromActor->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
256 Вызывает InstancedRemovedFromActor->SetRelativeLocation(FVector(10, 20, 30))
257 Вызывает InstancedRemovedFromActor->DestroyComponent()
259 Записывает в InstancedAddedToActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedAddedToActor")
260 Вызывает Actor->AddInstanceComponent(InstancedAddedToActor)
```

<a id="sym-884073"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 265 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0f02(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 265–286

```
264 Захват лямбды — [&]
266 Объявляет — const TOptional<TNonNullPtr<AActor>> CounterpartActor = Snapshot->GetDeserializedActor(Actor);
267 Если (!ensureAlways(CounterpartActor))
269   Завершает вызов без значения
272 Объявляет — UActorComponent* const* CounterpartComponent = CounterpartActor.GetValue()->GetInstanceComponents().FindByPredicate([](UActorComponent* Component) { return Component->GetFName() == "InstancedStaysOnActor"; });
276 Вызывает TestTrue(TEXT("Instanced component in InstancedComponents array on snapshot counterpart"), CounterpartComponent != nullptr)
277 Если (!CounterpartComponent)
279   Завершает вызов без значения
282 Объявляет — USceneComponent* AsSceneComponent = Cast<USceneComponent>(*CounterpartComponent);
283 Объявляет — ASnapshotTestActor* CastedCounterpartActor = Cast<ASnapshotTestActor>(CounterpartActor->Get());
284 Вызывает check(AsSceneComponent)
285 Вызывает TestTrue(TEXT("Snapshot attach parent correct"), AsSceneComponent->GetAttachParent() == CastedCounterpartActor->GetMesh())
```

<a id="sym-884074"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0f02::__anoncdfe9e2a1002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 273 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a0f02::__anoncdfe9e2a1002(UActorComponent* Component)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — []
274 Возвращает Component->GetFName() == "InstancedStaysOnActor"
```

<a id="sym-884075"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a1102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 291 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a1102()
```

Лямбда AST · строки 291–320

```
290 Захват лямбды — [&]
293 Вызывает TestEqual(TEXT("Instanced component static mesh was restored"), ToRawPtr(InstancedStaysOnActor->GetStaticMesh()), ToRawPtr(Actor->CubeMesh))
294 Вызывает TestEqual(TEXT("Instanced component relative location was restored"), InstancedStaysOnActor->GetRelativeLocation(), FVector(100, 200, 300))
295 Вызывает TestTrue(TEXT("Instanced component attach parent was restored"), InstancedStaysOnActor->GetAttachParent() == Actor->GetMesh())
299 Объявляет — UActorComponent* const* RemovedComponent = Actor->GetInstanceComponents().FindByPredicate([&](UActorComponent* Component) { return Component->GetFName() == "InstancedAddedToActor"; });
303 Вызывает TestTrue(TEXT("Instanced component was removed from actor"), RemovedComponent == nullptr)
304 Вызывает TestTrue(TEXT("Removed component is marked from destroy"), !IsValid(InstancedAddedToActor))
307 Объявляет — UActorComponent* const* PossibleRecreatedComponent = Actor->GetInstanceComponents().FindByPredicate([&](UActorComponent* Component) { return Component->GetFName() == "InstancedRemovedFromActor"; });
311 Если (!PossibleRecreatedComponent)
313   Вызывает AddError(TEXT("Removed instanced component was not added back."))
314   Завершает вызов без значения
316 Объявляет — UStaticMeshComponent* RecreatedComponent = Cast<UStaticMeshComponent>(*PossibleRecreatedComponent);
317 Вызывает TestEqual(TEXT("Recreated component has correct mesh"), ToRawPtr(RecreatedComponent->GetStaticMesh()), ToRawPtr(Actor->CylinderMesh))
318 Вызывает TestEqual(TEXT("Recreated component has correct relative location"), RecreatedComponent->GetRelativeLocation(), FVector(1, 2, 3))
319 Вызывает TestTrue(TEXT("Recreated component attach parent was restored"), RecreatedComponent->GetAttachParent() == Actor->GetMesh())
```

<a id="sym-884076"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a1102::__anoncdfe9e2a1202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 300 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a1102::__anoncdfe9e2a1202(UActorComponent* Component)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [&]
301 Возвращает Component->GetFName() == "InstancedAddedToActor"
```

<a id="sym-884077"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a1102::__anoncdfe9e2a1302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 308 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreInstancedComponent::RunTest::__anoncdfe9e2a1102::__anoncdfe9e2a1302(UActorComponent* Component)
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [&]
309 Возвращает Component->GetFName() == "InstancedRemovedFromActor"
```

<a id="sym-884078"></a>

## UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 326 · function

```
bool UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest(const FString & Parameters)
```

AST · строки 326–383

```
328 Объявляет — AActor* Actor = nullptr;
329 Объявляет — UStaticMeshComponent* InstancedRemovedFromActor = nullptr;
330 Объявляет — UStaticMeshComponent* NativeRemovedFromActor = nullptr;
332 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { FActorSpawnParameters SpawnParams; SpawnParams.Name = "TestActor"; Actor = World->SpawnActor<AActor>(SpawnParams); InstancedRemovedFromActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedRemovedFromActor"); Actor->AddInstanceComponent(InstancedRemovedFromActor); NativeRemovedFromActor = NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "NativeRemovedFromActor"); InstancedRemovedFromActor->SetRelativeLocation(FVector(10,20,30)); NativeRemovedFromActor->SetRelativeLocation(FVector(11,22,33)); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { World->DestroyActor(Actor); Actor = nullptr; }) .ApplySnapshot() .ModifyWorld([&](UWorld* World) { for (TActorIterator<AActor> It(World); It; ++It) { if (It->GetName().Equals("TestActor")) { Actor = *It; } } if (!ensure(Actor)) { return; } TInlineComponentArray<UActorComponent*> Components(Actor); UActorComponent** InstancedComp = Components.FindByPredicate([](UActorComponent* Component) { return Component->GetName().Equals("InstancedRemovedFromActor"); }); UActorComponent** NativeComp = Components.FindByPredicate([](UActorComponent* Component) { return Component->GetName().Equals("NativeRemovedFromActor"); }); TestTrue(TEXT("Instance Component was recreated"), InstancedComp != nullptr); TestTrue(TEXT("Native Component without property referenced was not recreated"), NativeComp == nullptr); if (!InstancedComp || !NativeComp) { return; } TestEqual(TEXT("Instance Component had properties restored"), Cast<UStaticMeshComponent>(*InstancedComp)->GetRelativeLocation(), FVector(10,20,30)); })
382 Возвращает true
```

<a id="sym-884079"></a>

## UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 334 · function

```
UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1402(UWorld* World)
```

Лямбда AST · строки 334–345

```
333 Захват лямбды — [&]
335 Объявляет — FActorSpawnParameters SpawnParams;
336 Записывает в SpawnParams.Name значение "TestActor"
337 Записывает в Actor значение World->SpawnActor<AActor>(SpawnParams)
339 Записывает в InstancedRemovedFromActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "InstancedRemovedFromActor")
340 Вызывает Actor->AddInstanceComponent(InstancedRemovedFromActor)
341 Записывает в NativeRemovedFromActor значение NewObject<UStaticMeshComponent>(Actor, UStaticMeshComponent::StaticClass(), "NativeRemovedFromActor")
343 Вызывает InstancedRemovedFromActor->SetRelativeLocation(FVector(10,20,30))
344 Вызывает NativeRemovedFromActor->SetRelativeLocation(FVector(11,22,33))
```

<a id="sym-884080"></a>

## UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 348 · function

```
UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1502(UWorld* World)
```

Лямбда AST · строки 348–351

```
347 Захват лямбды — [&]
349 Вызывает World->DestroyActor(Actor)
350 Записывает в Actor значение nullptr
```

<a id="sym-884081"></a>

## UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 354 · function

```
UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1602(UWorld* World)
```

Лямбда AST · строки 354–380

```
353 Захват лямбды — [&]
355 Цикл — for (TActorIterator<AActor> It(World); It; ++It)
357   Если (It->GetName().Equals("TestActor"))
359     Записывает в Actor значение *It
363 Если (!ensure(Actor))
365   Завершает вызов без значения
368 Объявляет — TInlineComponentArray<UActorComponent*> Components(Actor);
369 Объявляет — UActorComponent** InstancedComp = Components.FindByPredicate([](UActorComponent* Component) { return Component->GetName().Equals("InstancedRemovedFromActor"); });
370 Объявляет — UActorComponent** NativeComp = Components.FindByPredicate([](UActorComponent* Component) { return Component->GetName().Equals("NativeRemovedFromActor"); });
372 Вызывает TestTrue(TEXT("Instance Component was recreated"), InstancedComp != nullptr)
373 Вызывает TestTrue(TEXT("Native Component without property referenced was not recreated"), NativeComp == nullptr)
374 Если (!InstancedComp || !NativeComp)
376   Завершает вызов без значения
379 Вызывает TestEqual(TEXT("Instance Component had properties restored"), Cast<UStaticMeshComponent>(*InstancedComp)->GetRelativeLocation(), FVector(10,20,30))
```

<a id="sym-884082"></a>

## UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1602::__anoncdfe9e2a1702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 369 · function

```
UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1602::__anoncdfe9e2a1702(UActorComponent* Component)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — []
369 Возвращает Component->GetName().Equals("InstancedRemovedFromActor")
```

<a id="sym-884083"></a>

## UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1602::__anoncdfe9e2a1802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 370 · function

```
UE::LevelSnapshots::Private::Tests::FRecreatedActorHasAllComponents::RunTest::__anoncdfe9e2a1602::__anoncdfe9e2a1802(UActorComponent* Component)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Возвращает Component->GetName().Equals("NativeRemovedFromActor")
```

<a id="sym-884084"></a>

## UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 390 · function

```
bool UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest(const FString & Parameters)
```

AST · строки 390–500

```
392 Операция — struct Local { static FSnapshotTestRunner CreateDuplicateComponentNameTest(ASnapshotTestActor*& CorrectComponentOrder, ASnapshotTestActor*& OutOfOrder) { FSnapshotTestRunner Result; Result.ModifyWorld([&](UWorld* World) { CorrectComponentOrder = ASnapshotTestActor::Spawn(World, "CorrectComponentOrder"); { UStaticMeshComponent* ComponentWithActorAsOuter = NewObject<UStaticMeshComponent>(CorrectComponentOrder, UStaticMeshComponent::StaticClass(), "DuplicateName"); CorrectComponentOrder->AddInstanceComponent(ComponentWithActorAsOuter); ComponentWithActorAsOuter->SetupAttachment(CorrectComponentOrder->GetRootComponent()); ComponentWithActorAsOuter->SetRelativeLocation(FVector(10.f)); UStaticMeshComponent* ComponentWithComponentAsOuter = NewObject<UStaticMeshComponent>(ComponentWithActorAsOuter, UStaticMeshComponent::StaticClass(), "DuplicateName"); CorrectComponentOrder->AddInstanceComponent(ComponentWithComponentAsOuter); ComponentWithComponentAsOuter->SetupAttachment(ComponentWithActorAsOuter); ComponentWithComponentAsOuter->SetRelativeLocation(FVector(20.f)); // Makes finding easier in test CorrectComponentOrder->ObjectArray.Add(ComponentWithActorAsOuter); CorrectComponentOrder->ObjectArray.Add(ComponentWithComponentAsOuter); } OutOfOrder = ASnapshotTestActor::Spawn(World, "OutOfOrder"); { UStaticMeshComponent* ComponentWithActorAsOuter = NewObject<UStaticMeshComponent>(OutOfOrder, UStaticMeshComponent::StaticClass(), "DuplicateName"); ComponentWithActorAsOuter->SetupAttachment(OutOfOrder->GetRootComponent()); ComponentWithActorAsOuter->SetRelativeLocation(FVector(10.f)); UStaticMeshComponent* ComponentWithComponentAsOuter = NewObject<UStaticMeshComponent>(ComponentWithActorAsOuter, UStaticMeshComponent::StaticClass(), "DuplicateName"); ComponentWithComponentAsOuter->SetupAttachment(ComponentWithActorAsOuter); ComponentWithComponentAsOuter->SetRelativeLocation(FVector(20.f)); // Makes finding easier in test OutOfOrder->ObjectArray.Add(ComponentWithActorAsOuter); OutOfOrder->ObjectArray.Add(ComponentWithComponentAsOuter); OutOfOrder->RemoveOwnedComponent(ComponentWithActorAsOuter); OutOfOrder->RemoveOwnedComponent(ComponentWithComponentAsOuter); OutOfOrder->AddOwnedComponent(ComponentWithComponentAsOuter); OutOfOrder->AddOwnedComponent(ComponentWithActorAsOuter); OutOfOrder->AddInstanceComponent(ComponentWithComponentAsOuter); OutOfOrder->AddInstanceComponent(ComponentWithActorAsOuter); } }); return MoveTemp(Result); } static void TestRecreatedActor(UWorld* World, FAutomationTestBase& Test) { ASnapshotTestActor* Actor = FindObject<ASnapshotTestActor>(World->PersistentLevel, TEXT("CorrectComponentOrder")); if (Actor) { const bool bObjectArrayWasRestored = Actor && Actor->ObjectArray.Num() == 2 && Actor->ObjectArray[0] != nullptr && Actor->ObjectArray[1] != nullptr && Actor->ObjectArray[0] != Actor->ObjectArray[1]; if (!bObjectArrayWasRestored) { Test.AddError(TEXT("ObjectArray was not restored")); return; } UStaticMeshComponent* ComponentWithActorAsOuter = Cast<UStaticMeshComponent>(Actor->ObjectArray[0]); UStaticMeshComponent* ComponentWithComponentAsOuter = Cast<UStaticMeshComponent>(Actor->ObjectArray[1]); const bool bComponentsAreValid = ComponentWithActorAsOuter && ComponentWithComponentAsOuter; if (!bComponentsAreValid) { Test.AddError(TEXT("Components were not recreated")); return; } Test.TestTrue(TEXT("Component names are equal"), ComponentWithActorAsOuter->GetFName() == ComponentWithComponentAsOuter->GetFName()); Test.TestTrue(TEXT("Component are different instances"), ComponentWithActorAsOuter != ComponentWithComponentAsOuter); Test.TestTrue(TEXT("ComponentWithActorAsOuter->GetAttachParent() == Actor->GetRootComponent()"), ComponentWithActorAsOuter->GetAttachParent() == Actor->GetRootComponent()); Test.TestTrue(TEXT("ComponentWithComponentAsOuter->GetAttachParent() == ComponentWithActorAsOuter"), ComponentWithComponentAsOuter->GetAttachParent() == ComponentWithActorAsOuter); Test.TestEqual(TEXT("ComponentWithActorAsOuter->RelativeLocation"), ComponentWithActorAsOuter->GetRelativeLocation(), FVector(10.f)); Test.TestEqual(TEXT("ComponentWithActorAsOuter->RelativeLocation"), ComponentWithComponentAsOuter->GetRelativeLocation(), FVector(20.f)); } else { Test.AddError(TEXT("Actor was not recreated")); } } }
480 Объявляет — ASnapshotTestActor* CorrectComponentOrder = nullptr;
481 Объявляет — ASnapshotTestActor* OutOfOrder = nullptr;
483 Вызывает Local::CreateDuplicateComponentNameTest(CorrectComponentOrder, OutOfOrder) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { World->DestroyActor(CorrectComponentOrder); World->DestroyActor(OutOfOrder); CorrectComponentOrder = nullptr; OutOfOrder = nullptr; }) .ApplySnapshot() .ModifyWorld([this](UWorld* World) { Local::TestRecreatedActor(World, *this); Local::TestRecreatedActor(World, *this); })
499 Возвращает true
```

<a id="sym-884085"></a>

## UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::Local::CreateDuplicateComponentNameTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 394 · function

```
FSnapshotTestRunner UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::Local::CreateDuplicateComponentNameTest(ASnapshotTestActor * & CorrectComponentOrder,ASnapshotTestActor * & OutOfOrder)
```

AST · строки 394–441

```
396 Объявляет — FSnapshotTestRunner Result;
397 Вызывает Result.ModifyWorld([&](UWorld* World) { CorrectComponentOrder = ASnapshotTestActor::Spawn(World, "CorrectComponentOrder"); { UStaticMeshComponent* ComponentWithActorAsOuter = NewObject<UStaticMeshComponent>(CorrectComponentOrder, UStaticMeshComponent::StaticClass(), "DuplicateName"); CorrectComponentOrder->AddInstanceComponent(ComponentWithActorAsOuter); ComponentWithActorAsOuter->SetupAttachment(CorrectComponentOrder->GetRootComponent()); ComponentWithActorAsOuter->SetRelativeLocation(FVector(10.f)); UStaticMeshComponent* ComponentWithComponentAsOuter = NewObject<UStaticMeshComponent>(ComponentWithActorAsOuter, UStaticMeshComponent::StaticClass(), "DuplicateName"); CorrectComponentOrder->AddInstanceComponent(ComponentWithComponentAsOuter); ComponentWithComponentAsOuter->SetupAttachment(ComponentWithActorAsOuter); ComponentWithComponentAsOuter->SetRelativeLocation(FVector(20.f)); // Makes finding easier in test CorrectComponentOrder->ObjectArray.Add(ComponentWithActorAsOuter); CorrectComponentOrder->ObjectArray.Add(ComponentWithComponentAsOuter); } OutOfOrder = ASnapshotTestActor::Spawn(World, "OutOfOrder"); { UStaticMeshComponent* ComponentWithActorAsOuter = NewObject<UStaticMeshComponent>(OutOfOrder, UStaticMeshComponent::StaticClass(), "DuplicateName"); ComponentWithActorAsOuter->SetupAttachment(OutOfOrder->GetRootComponent()); ComponentWithActorAsOuter->SetRelativeLocation(FVector(10.f)); UStaticMeshComponent* ComponentWithComponentAsOuter = NewObject<UStaticMeshComponent>(ComponentWithActorAsOuter, UStaticMeshComponent::StaticClass(), "DuplicateName"); ComponentWithComponentAsOuter->SetupAttachment(ComponentWithActorAsOuter); ComponentWithComponentAsOuter->SetRelativeLocation(FVector(20.f)); // Makes finding easier in test OutOfOrder->ObjectArray.Add(ComponentWithActorAsOuter); OutOfOrder->ObjectArray.Add(ComponentWithComponentAsOuter); OutOfOrder->RemoveOwnedComponent(ComponentWithActorAsOuter); OutOfOrder->RemoveOwnedComponent(ComponentWithComponentAsOuter); OutOfOrder->AddOwnedComponent(ComponentWithComponentAsOuter); OutOfOrder->AddOwnedComponent(ComponentWithActorAsOuter); OutOfOrder->AddInstanceComponent(ComponentWithComponentAsOuter); OutOfOrder->AddInstanceComponent(ComponentWithActorAsOuter); } })
440 Возвращает MoveTemp(Result)
```

<a id="sym-884086"></a>

## UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::Local::CreateDuplicateComponentNameTest::__anoncdfe9e2a1902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 398 · function

```
UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::Local::CreateDuplicateComponentNameTest::__anoncdfe9e2a1902(UWorld* World)
```

Лямбда AST · строки 398–438

```
397 Захват лямбды — [&]
399 Записывает в CorrectComponentOrder значение ASnapshotTestActor::Spawn(World, "CorrectComponentOrder")
401 Объявляет — UStaticMeshComponent* ComponentWithActorAsOuter = NewObject<UStaticMeshComponent>(CorrectComponentOrder, UStaticMeshComponent::StaticClass(), "DuplicateName");
402 Вызывает CorrectComponentOrder->AddInstanceComponent(ComponentWithActorAsOuter)
403 Вызывает ComponentWithActorAsOuter->SetupAttachment(CorrectComponentOrder->GetRootComponent())
404 Вызывает ComponentWithActorAsOuter->SetRelativeLocation(FVector(10.f))
406 Объявляет — UStaticMeshComponent* ComponentWithComponentAsOuter = NewObject<UStaticMeshComponent>(ComponentWithActorAsOuter, UStaticMeshComponent::StaticClass(), "DuplicateName");
407 Вызывает CorrectComponentOrder->AddInstanceComponent(ComponentWithComponentAsOuter)
408 Вызывает ComponentWithComponentAsOuter->SetupAttachment(ComponentWithActorAsOuter)
409 Вызывает ComponentWithComponentAsOuter->SetRelativeLocation(FVector(20.f))
412 Вызывает CorrectComponentOrder->ObjectArray.Add(ComponentWithActorAsOuter)
413 Вызывает CorrectComponentOrder->ObjectArray.Add(ComponentWithComponentAsOuter)
416 Записывает в OutOfOrder значение ASnapshotTestActor::Spawn(World, "OutOfOrder")
418 Объявляет — UStaticMeshComponent* ComponentWithActorAsOuter = NewObject<UStaticMeshComponent>(OutOfOrder, UStaticMeshComponent::StaticClass(), "DuplicateName");
419 Вызывает ComponentWithActorAsOuter->SetupAttachment(OutOfOrder->GetRootComponent())
420 Вызывает ComponentWithActorAsOuter->SetRelativeLocation(FVector(10.f))
422 Объявляет — UStaticMeshComponent* ComponentWithComponentAsOuter = NewObject<UStaticMeshComponent>(ComponentWithActorAsOuter, UStaticMeshComponent::StaticClass(), "DuplicateName");
423 Вызывает ComponentWithComponentAsOuter->SetupAttachment(ComponentWithActorAsOuter)
424 Вызывает ComponentWithComponentAsOuter->SetRelativeLocation(FVector(20.f))
427 Вызывает OutOfOrder->ObjectArray.Add(ComponentWithActorAsOuter)
428 Вызывает OutOfOrder->ObjectArray.Add(ComponentWithComponentAsOuter)
430 Вызывает OutOfOrder->RemoveOwnedComponent(ComponentWithActorAsOuter)
431 Вызывает OutOfOrder->RemoveOwnedComponent(ComponentWithComponentAsOuter)
433 Вызывает OutOfOrder->AddOwnedComponent(ComponentWithComponentAsOuter)
434 Вызывает OutOfOrder->AddOwnedComponent(ComponentWithActorAsOuter)
435 Вызывает OutOfOrder->AddInstanceComponent(ComponentWithComponentAsOuter)
436 Вызывает OutOfOrder->AddInstanceComponent(ComponentWithActorAsOuter)
```

<a id="sym-884087"></a>

## UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::Local::TestRecreatedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 443 · function

```
void UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::Local::TestRecreatedActor(UWorld * World,FAutomationTestBase & Test)
```

AST · строки 443–477

```
445 Объявляет — ASnapshotTestActor* Actor = FindObject<ASnapshotTestActor>(World->PersistentLevel, TEXT("CorrectComponentOrder"));
446 Если (Actor)
448   Объявляет — const bool bObjectArrayWasRestored = Actor && Actor->ObjectArray.Num() == 2 && Actor->ObjectArray[0] != nullptr && Actor->ObjectArray[1] != nullptr && Actor->ObjectArray[0] != Actor->ObjectArray[1];
449   Если (!bObjectArrayWasRestored)
451     Вызывает Test.AddError(TEXT("ObjectArray was not restored"))
452     Завершает вызов без значения
455   Объявляет — UStaticMeshComponent* ComponentWithActorAsOuter = Cast<UStaticMeshComponent>(Actor->ObjectArray[0]);
456   Объявляет — UStaticMeshComponent* ComponentWithComponentAsOuter = Cast<UStaticMeshComponent>(Actor->ObjectArray[1]);
457   Объявляет — const bool bComponentsAreValid = ComponentWithActorAsOuter && ComponentWithComponentAsOuter;
458   Если (!bComponentsAreValid)
460     Вызывает Test.AddError(TEXT("Components were not recreated"))
461     Завершает вызов без значения
464   Вызывает Test.TestTrue(TEXT("Component names are equal"), ComponentWithActorAsOuter->GetFName() == ComponentWithComponentAsOuter->GetFName())
465   Вызывает Test.TestTrue(TEXT("Component are different instances"), ComponentWithActorAsOuter != ComponentWithComponentAsOuter)
467   Вызывает Test.TestTrue(TEXT("ComponentWithActorAsOuter->GetAttachParent() == Actor->GetRootComponent()"), ComponentWithActorAsOuter->GetAttachParent() == Actor->GetRootComponent())
468   Вызывает Test.TestTrue(TEXT("ComponentWithComponentAsOuter->GetAttachParent() == ComponentWithActorAsOuter"), ComponentWithComponentAsOuter->GetAttachParent() == ComponentWithActorAsOuter)
470   Вызывает Test.TestEqual(TEXT("ComponentWithActorAsOuter->RelativeLocation"), ComponentWithActorAsOuter->GetRelativeLocation(), FVector(10.f))
471   Вызывает Test.TestEqual(TEXT("ComponentWithActorAsOuter->RelativeLocation"), ComponentWithComponentAsOuter->GetRelativeLocation(), FVector(20.f))
473 Иначе
475   Вызывает Test.AddError(TEXT("Actor was not recreated"))
```

<a id="sym-884088"></a>

## UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::__anoncdfe9e2a1a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 486 · function

```
UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::__anoncdfe9e2a1a02(UWorld* World)
```

Лямбда AST · строки 486–491

```
485 Захват лямбды — [&]
487 Вызывает World->DestroyActor(CorrectComponentOrder)
488 Вызывает World->DestroyActor(OutOfOrder)
489 Записывает в CorrectComponentOrder значение nullptr
490 Записывает в OutOfOrder значение nullptr
```

<a id="sym-884089"></a>

## UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::__anoncdfe9e2a1b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/ComponentTests.cpp, строка 494 · function

```
UE::LevelSnapshots::Private::Tests::FComponentsHaveComponentsAsOuters::RunTest::__anoncdfe9e2a1b02(UWorld* World)
```

Лямбда AST · строки 494–497

```
493 Захват лямбды — [this]
495 Вызывает Local::TestRecreatedActor(World, *this)
496 Вызывает Local::TestRecreatedActor(World, *this)
```

<a id="sym-884090"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 23 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 23–199

```
25 Операция — enum class EFunctionCall { OnTakeSnapshot, FindOrRecreateSubobjectInSnapshotWorld, FindOrRecreateSubobjectInEditorWorld, FindSubobjectInEditorWorld, OnPostSerializeSnapshotSubobject, OnPostSerializeEditorSubobject, PreApplySnapshotProperties, PostApplySnapshotProperties }
37 Операция — class FStub : public ICustomObjectSnapshotSerializer { FRestoreActorCustomSubobject& Test; public: FStub(FRestoreActorCustomSubobject& Test) : Test(Test) {} virtual void OnTakeSnapshot(UObject* EditorObject, ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::OnTakeSnapshot); Test.TestTrue(TEXT("Correct editor object passed in"), EditorObject == TestActor); const int32 Index = DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject); DataStorage.GetSubobjectMetaData(Index)->WriteObjectAnnotation(FObjectAnnotator::CreateLambda([](FArchive& Archive) { int32 TestSubobjectInfo = 42; Archive << TestSubobjectInfo; })); DataStorage.WriteObjectAnnotation(FObjectAnnotator::CreateLambda([](FArchive& Archive) { int32 TestActorInfo = 21; Archive << TestActorInfo; })); } virtual UObject* FindOrRecreateSubobjectInSnapshotWorld(UObject* SnapshotObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::FindOrRecreateSubobjectInSnapshotWorld); if (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject)) { return SnapshotActor->InstancedOnlySubobject_DefaultSubobject; } Test.AddError(TEXT("Expected SnapshotObject to be an instance of ASnapshotTestActor")); return nullptr; } virtual UObject* FindOrRecreateSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::FindOrRecreateSubobjectInEditorWorld); Test.TestTrue(TEXT("Correct editor object passed in"), EditorObject == TestActor); return TestActor->InstancedOnlySubobject_DefaultSubobject; } virtual UObject* FindSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::FindSubobjectInEditorWorld); Test.TestTrue(TEXT("Correct editor object passed in"), EditorObject == TestActor); int32 TestSubobjectInfo = 0; ObjectData.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([&TestSubobjectInfo](FArchive& Archive) { Archive << TestSubobjectInfo; })); Test.TestEqual(TEXT("Saved custom subobject data is correct"), TestSubobjectInfo, 42); int32 TestActorInfo = 0; DataStorage.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([&TestActorInfo](FArchive& Archive) { Archive << TestActorInfo; })); Test.TestEqual(TEXT("Saved custom actor data is correct"), TestActorInfo, 21); return TestActor->InstancedOnlySubobject_DefaultSubobject; } virtual void OnPostSerializeSnapshotSubobject(UObject* Subobject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::OnPostSerializeSnapshotSubobject); } virtual void OnPostSerializeEditorSubobject(UObject* Subobject, const ISnapshotSubobjectMetaData& ObjectData,const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::OnPostSerializeEditorSubobject); } virtual void PreApplyToSnapshotObject(UObject* OriginalObject, const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::PreApplySnapshotProperties); } virtual void PostApplyToSnapshotObject(UObject* OriginalObject, const ICustomSnapshotSerializationData& DataStorage) override { CallOrder.Add(EFunctionCall::PostApplySnapshotProperties); } virtual void PreApplyToEditorObject(UObject* OriginalObject, const ICustomSnapshotSerializationData& DataStorage, const FPropertySelectionMap& SelectionMap) override { CallOrder.Add(EFunctionCall::PreApplySnapshotProperties); } virtual void PostApplyToEditorObject(UObject* OriginalObject, const ICustomSnapshotSerializationData& DataStorage, const FPropertySelectionMap& SelectionMap) override { CallOrder.Add(EFunctionCall::PostApplySnapshotProperties); } TArray<EFunctionCall> CallOrder; ASnapshotTestActor* TestActor; }
142 Объявляет — TSharedRef<FStub> Stub = MakeShared<FStub>(*this);
143 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
144 Вызывает Module.RegisterCustomObjectSerializer(ASnapshotTestActor::StaticClass(), Stub)
145 Вызывает DisallowSubobjectProperties()
146 Операция — ON_SCOPE_EXIT { Module.UnregisterCustomObjectSerializer(ASnapshotTestActor::StaticClass())
149 Вызывает ReallowSubobjectProperties()
```

<a id="sym-884091"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FStub

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 42 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FStub(FRestoreActorCustomSubobject & Test)
```

AST · строки 42–44

```
43 Инициализирует — : Test(Test)
44 Пустое тело функции.
```

<a id="sym-884092"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 46 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 46–63

```
48 Вызывает CallOrder.Add(EFunctionCall::OnTakeSnapshot)
50 Вызывает Test.TestTrue(TEXT("Correct editor object passed in"), EditorObject == TestActor)
51 Объявляет — const int32 Index = DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject);
52 Вызывает DataStorage.GetSubobjectMetaData(Index)->WriteObjectAnnotation(FObjectAnnotator::CreateLambda([](FArchive& Archive) { int32 TestSubobjectInfo = 42; Archive << TestSubobjectInfo; }))
58 Вызывает DataStorage.WriteObjectAnnotation(FObjectAnnotator::CreateLambda([](FArchive& Archive) { int32 TestActorInfo = 21; Archive << TestActorInfo; }))
```

<a id="sym-884093"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnTakeSnapshot::__anon410545e70102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 53 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnTakeSnapshot::__anon410545e70102(FArchive& Archive)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — []
54 Объявляет — int32 TestSubobjectInfo = 42;
55 Операция — Archive << TestSubobjectInfo
```

<a id="sym-884094"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnTakeSnapshot::__anon410545e70202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 59 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnTakeSnapshot::__anon410545e70202(FArchive& Archive)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — []
60 Объявляет — int32 TestActorInfo = 21;
61 Операция — Archive << TestActorInfo
```

<a id="sym-884095"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 65 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 65–76

```
67 Вызывает CallOrder.Add(EFunctionCall::FindOrRecreateSubobjectInSnapshotWorld)
69 Если (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject))
71   Возвращает SnapshotActor->InstancedOnlySubobject_DefaultSubobject
74 Вызывает Test.AddError(TEXT("Expected SnapshotObject to be an instance of ASnapshotTestActor"))
75 Возвращает nullptr
```

<a id="sym-884096"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 78 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 78–84

```
80 Вызывает CallOrder.Add(EFunctionCall::FindOrRecreateSubobjectInEditorWorld)
82 Вызывает Test.TestTrue(TEXT("Correct editor object passed in"), EditorObject == TestActor)
83 Возвращает TestActor->InstancedOnlySubobject_DefaultSubobject
```

<a id="sym-884097"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 86 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 86–107

```
88 Вызывает CallOrder.Add(EFunctionCall::FindSubobjectInEditorWorld)
90 Вызывает Test.TestTrue(TEXT("Correct editor object passed in"), EditorObject == TestActor)
92 Объявляет — int32 TestSubobjectInfo = 0;
93 Вызывает ObjectData.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([&TestSubobjectInfo](FArchive& Archive) { Archive << TestSubobjectInfo; }))
97 Вызывает Test.TestEqual(TEXT("Saved custom subobject data is correct"), TestSubobjectInfo, 42)
99 Объявляет — int32 TestActorInfo = 0;
100 Вызывает DataStorage.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([&TestActorInfo](FArchive& Archive) { Archive << TestActorInfo; }))
104 Вызывает Test.TestEqual(TEXT("Saved custom actor data is correct"), TestActorInfo, 21)
106 Возвращает TestActor->InstancedOnlySubobject_DefaultSubobject
```

<a id="sym-884098"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindSubobjectInEditorWorld::__anon410545e70302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 94 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindSubobjectInEditorWorld::__anon410545e70302(FArchive& Archive)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&TestSubobjectInfo]
95 Операция — Archive << TestSubobjectInfo
```

<a id="sym-884099"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindSubobjectInEditorWorld::__anon410545e70402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 101 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::FindSubobjectInEditorWorld::__anon410545e70402(FArchive& Archive)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&TestActorInfo]
102 Операция — Archive << TestActorInfo
```

<a id="sym-884100"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnPostSerializeSnapshotSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 110 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnPostSerializeSnapshotSubobject(UObject * Subobject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление CallOrder.Add с аргументами EFunctionCall::OnPostSerializeSnapshotSubobject. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает CallOrder.Add(EFunctionCall::OnPostSerializeSnapshotSubobject)
```

<a id="sym-884101"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnPostSerializeEditorSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 115 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::OnPostSerializeEditorSubobject(UObject * Subobject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление CallOrder.Add с аргументами EFunctionCall::OnPostSerializeEditorSubobject. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает CallOrder.Add(EFunctionCall::OnPostSerializeEditorSubobject)
```

<a id="sym-884102"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PreApplyToSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 120 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PreApplyToSnapshotObject(UObject * OriginalObject,const ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление CallOrder.Add с аргументами EFunctionCall::PreApplySnapshotProperties. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает CallOrder.Add(EFunctionCall::PreApplySnapshotProperties)
```

<a id="sym-884103"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PostApplyToSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 124 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PostApplyToSnapshotObject(UObject * OriginalObject,const ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление CallOrder.Add с аргументами EFunctionCall::PostApplySnapshotProperties. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает CallOrder.Add(EFunctionCall::PostApplySnapshotProperties)
```

<a id="sym-884104"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PreApplyToEditorObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 128 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PreApplyToEditorObject(UObject * OriginalObject,const ICustomSnapshotSerializationData & DataStorage,const FPropertySelectionMap & SelectionMap)
```

Передаёт управление CallOrder.Add с аргументами EFunctionCall::PreApplySnapshotProperties. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает CallOrder.Add(EFunctionCall::PreApplySnapshotProperties)
```

<a id="sym-884105"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PostApplyToEditorObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 132 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::FStub::PostApplyToEditorObject(UObject * OriginalObject,const ICustomSnapshotSerializationData & DataStorage,const FPropertySelectionMap & SelectionMap)
```

Передаёт управление CallOrder.Add с аргументами EFunctionCall::PostApplySnapshotProperties. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает CallOrder.Add(EFunctionCall::PostApplySnapshotProperties)
```

<a id="sym-884106"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::__anon410545e70502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 154 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::__anon410545e70502(UWorld* World)
```

Лямбда AST · строки 154–161

```
153 Захват лямбды — [&]
155 Записывает в Stub->TestActor значение ASnapshotTestActor::Spawn(World)
155 Операция — ;
157 Записывает в Stub->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 42.f
158 Записывает в Stub->TestActor->InstancedOnlySubobject_DefaultSubobject->IntProperty значение 21
159 Записывает в Stub->TestActor->IntProperty значение 42
160 Записывает в Stub->TestActor->TestComponent->IntProperty значение 42
```

<a id="sym-884107"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::__anon410545e70602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 165 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::__anon410545e70602(UWorld* World)
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — [&]
166 Записывает в Stub->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 420.f
167 Записывает в Stub->TestActor->InstancedOnlySubobject_DefaultSubobject->IntProperty значение 210
168 Записывает в Stub->TestActor->IntProperty значение 420
169 Записывает в Stub->TestActor->TestComponent->IntProperty значение 420
```

<a id="sym-884108"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::__anon410545e70702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 174 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorCustomSubobject::RunTest::__anon410545e70702()
```

Лямбда AST · строки 174–196

```
173 Захват лямбды — [&]
176 Объявляет — const int32 TakeSnapshotIndex = Stub->CallOrder.Find(EFunctionCall::OnTakeSnapshot);
177 Объявляет — const int32 OnPostSerializeSnapshotSubobjectIndex = Stub->CallOrder.Find(EFunctionCall::OnPostSerializeSnapshotSubobject);
178 Объявляет — const int32 OnPostSerializeEditorSubobjectIndex = Stub->CallOrder.Find(EFunctionCall::OnPostSerializeEditorSubobject);
179 Объявляет — const int32 PreApplySnapshotPropertiesIndex = Stub->CallOrder.Find(EFunctionCall::PreApplySnapshotProperties);
180 Объявляет — const int32 PostApplySnapshotPropertiesIndex = Stub->CallOrder.Find(EFunctionCall::PostApplySnapshotProperties);
183 Вызывает TestTrue(TEXT("OnTakeSnapshot was called"), TakeSnapshotIndex != INDEX_NONE)
184 Вызывает TestTrue(TEXT("OnPostSerializeSnapshotSubobject was called"), OnPostSerializeSnapshotSubobjectIndex != INDEX_NONE)
185 Вызывает TestTrue(TEXT("OnPostSerializeEditorSubobject was called"), OnPostSerializeEditorSubobjectIndex != INDEX_NONE)
186 Вызывает TestTrue(TEXT("PreApplySnapshotProperties was called"), PreApplySnapshotPropertiesIndex != INDEX_NONE)
187 Вызывает TestTrue(TEXT("PostApplySnapshotProperties was called"), PostApplySnapshotPropertiesIndex != INDEX_NONE)
188 Вызывает TestTrue(TEXT("PreApplySnapshotProperties called before PostApplySnapshotPropertiesIndex"), PreApplySnapshotPropertiesIndex < OnPostSerializeEditorSubobjectIndex)
191 Вызывает TestEqual(TEXT("FloatProperty restored"), Stub->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 42.f)
192 Вызывает TestEqual(TEXT("IntProperty restored"), Stub->TestActor->InstancedOnlySubobject_DefaultSubobject->IntProperty, 21)
194 Вызывает TestEqual(TEXT("Actor property still restored"), Stub->TestActor->IntProperty, 42)
195 Вызывает TestEqual(TEXT("Component property still restored"), Stub->TestActor->TestComponent->IntProperty, 42)
```

<a id="sym-884109"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 205 · function

```
bool UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 205–340

```
207 Операция — class FStub : public ICustomObjectSnapshotSerializer { FSaveAndLoadObjectAnnotation& Test; public: FStub(FSaveAndLoadObjectAnnotation& Test) : Test(Test) {} virtual void OnTakeSnapshot(UObject* EditorObject, ICustomSnapshotSerializationData& DataStorage) override { ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(EditorObject); const int32 Index = DataStorage.AddSubobjectSnapshot(Actor->NonReflectedSubobject.Get()); DataStorage.WriteObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { UObject* Object = Actor->NonReflectedObjectProperty.Get(); Archive << Actor->NonReflectedName; Archive << Object; Archive << Actor->NonReflectedSoftPtr; })); DataStorage.GetSubobjectMetaData(Index)->WriteObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { Archive << Actor->NonReflectedSubobject->NonReflectedName; Archive << Actor->NonReflectedSubobject->NonReflectedObjectProperty; Archive << Actor->NonReflectedSubobject->NonReflectedSoftPtr; })); } virtual UObject* FindOrRecreateSubobjectInSnapshotWorld(UObject* SnapshotObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(SnapshotObject); Actor->AllocateNonReflectedSubobject(); return Actor->NonReflectedSubobject.Get(); } virtual UObject* FindOrRecreateSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(EditorObject); Actor->AllocateNonReflectedSubobject(); return Actor->NonReflectedSubobject.Get(); } virtual UObject* FindSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(EditorObject); return Actor->NonReflectedSubobject.Get(); } virtual void PostApplyToSnapshotObject(UObject* OriginalObject, const ICustomSnapshotSerializationData& DataStorage) override { ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(OriginalObject); DataStorage.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { UObject* Object = nullptr; Archive << Actor->NonReflectedName; Archive << Object; Archive << Actor->NonReflectedSoftPtr; Actor->NonReflectedObjectProperty.Reset(Object); })); DataStorage.GetSubobjectMetaData(0)->ReadObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { Archive << Actor->NonReflectedSubobject->NonReflectedName; Archive << Actor->NonReflectedSubobject->NonReflectedObjectProperty; Archive << Actor->NonReflectedSubobject->NonReflectedSoftPtr; })); } }
277 Объявляет — TSharedRef<FStub> Stub = MakeShared<FStub>(*this);
278 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
279 Вызывает Module.RegisterCustomObjectSerializer(ASnapshotTestActor::StaticClass(), Stub)
280 Вызывает DisallowSubobjectProperties()
281 Операция — ON_SCOPE_EXIT { Module.UnregisterCustomObjectSerializer(ASnapshotTestActor::StaticClass())
284 Вызывает ReallowSubobjectProperties()
```

<a id="sym-884110"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FStub

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 212 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FStub(FSaveAndLoadObjectAnnotation & Test)
```

AST · строки 212–214

```
213 Инициализирует — : Test(Test)
214 Пустое тело функции.
```

<a id="sym-884111"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 216 · function

```
void UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 216–233

```
218 Объявляет — ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(EditorObject);
219 Объявляет — const int32 Index = DataStorage.AddSubobjectSnapshot(Actor->NonReflectedSubobject.Get());
220 Вызывает DataStorage.WriteObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { UObject* Object = Actor->NonReflectedObjectProperty.Get(); Archive << Actor->NonReflectedName; Archive << Object; Archive << Actor->NonReflectedSoftPtr; }))
227 Вызывает DataStorage.GetSubobjectMetaData(Index)->WriteObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { Archive << Actor->NonReflectedSubobject->NonReflectedName; Archive << Actor->NonReflectedSubobject->NonReflectedObjectProperty; Archive << Actor->NonReflectedSubobject->NonReflectedSoftPtr; }))
```

<a id="sym-884112"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::OnTakeSnapshot::__anon410545e70802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 221 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::OnTakeSnapshot::__anon410545e70802(FArchive& Archive)
```

Лямбда AST · строки 221–226

```
220 Захват лямбды — [Actor]
222 Объявляет — UObject* Object = Actor->NonReflectedObjectProperty.Get();
223 Операция — Archive << Actor->NonReflectedName
224 Операция — Archive << Object
225 Операция — Archive << Actor->NonReflectedSoftPtr
```

<a id="sym-884113"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::OnTakeSnapshot::__anon410545e70902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 228 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::OnTakeSnapshot::__anon410545e70902(FArchive& Archive)
```

Лямбда AST · строки 228–232

```
227 Захват лямбды — [Actor]
229 Операция — Archive << Actor->NonReflectedSubobject->NonReflectedName
230 Операция — Archive << Actor->NonReflectedSubobject->NonReflectedObjectProperty
231 Операция — Archive << Actor->NonReflectedSubobject->NonReflectedSoftPtr
```

<a id="sym-884114"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 235 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 235–240

```
237 Объявляет — ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(SnapshotObject);
238 Вызывает Actor->AllocateNonReflectedSubobject()
239 Возвращает Actor->NonReflectedSubobject.Get()
```

<a id="sym-884115"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 242 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 242–247

```
244 Объявляет — ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(EditorObject);
245 Вызывает Actor->AllocateNonReflectedSubobject()
246 Возвращает Actor->NonReflectedSubobject.Get()
```

<a id="sym-884116"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 249 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 249–253

```
251 Объявляет — ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(EditorObject);
252 Возвращает Actor->NonReflectedSubobject.Get()
```

<a id="sym-884117"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::PostApplyToSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 255 · function

```
void UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::PostApplyToSnapshotObject(UObject * OriginalObject,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 255–273

```
257 Объявляет — ASnapshotTestActor* Actor = Cast<ASnapshotTestActor>(OriginalObject);
258 Вызывает DataStorage.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { UObject* Object = nullptr; Archive << Actor->NonReflectedName; Archive << Object; Archive << Actor->NonReflectedSoftPtr; Actor->NonReflectedObjectProperty.Reset(Object); }))
267 Вызывает DataStorage.GetSubobjectMetaData(0)->ReadObjectAnnotation(FObjectAnnotator::CreateLambda([Actor](FArchive& Archive) { Archive << Actor->NonReflectedSubobject->NonReflectedName; Archive << Actor->NonReflectedSubobject->NonReflectedObjectProperty; Archive << Actor->NonReflectedSubobject->NonReflectedSoftPtr; }))
```

<a id="sym-884118"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::PostApplyToSnapshotObject::__anon410545e70a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 259 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::PostApplyToSnapshotObject::__anon410545e70a02(FArchive& Archive)
```

Лямбда AST · строки 259–265

```
258 Захват лямбды — [Actor]
260 Объявляет — UObject* Object = nullptr;
261 Операция — Archive << Actor->NonReflectedName
262 Операция — Archive << Object
263 Операция — Archive << Actor->NonReflectedSoftPtr
264 Вызывает Actor->NonReflectedObjectProperty.Reset(Object)
```

<a id="sym-884119"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::PostApplyToSnapshotObject::__anon410545e70b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 268 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::FStub::PostApplyToSnapshotObject::__anon410545e70b02(FArchive& Archive)
```

Лямбда AST · строки 268–272

```
267 Захват лямбды — [Actor]
269 Операция — Archive << Actor->NonReflectedSubobject->NonReflectedName
270 Операция — Archive << Actor->NonReflectedSubobject->NonReflectedObjectProperty
271 Операция — Archive << Actor->NonReflectedSubobject->NonReflectedSoftPtr
```

<a id="sym-884120"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::__anon410545e70c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 294 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::__anon410545e70c02(UWorld* World)
```

Лямбда AST · строки 294–309

```
293 Захват лямбды — [&]
295 Записывает в TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
296 Вызывает TestActor->AllocateNonReflectedSubobject()
298 Записывает в FirstReferencedActor значение World->SpawnActor<AStaticMeshActor>(FVector(500.f), FRotator())
299 Записывает в SecondReferencedActor значение World->SpawnActor<AStaticMeshActor>(FVector(-500.f), FRotator())
301 Записывает в TestActor->IntProperty значение 1
302 Записывает в TestActor->NonReflectedName значение FName("TestNonReflectedName_OnActor")
303 Вызывает TestActor->NonReflectedObjectProperty.Reset(FirstReferencedActor)
304 Записывает в TestActor->NonReflectedSoftPtr значение FirstReferencedActor
306 Записывает в TestActor->NonReflectedSubobject->NonReflectedName значение FName("TestNonReflectedName_OnSubobject")
307 Записывает в TestActor->NonReflectedSubobject->NonReflectedObjectProperty значение SecondReferencedActor
308 Записывает в TestActor->NonReflectedSubobject->NonReflectedSoftPtr значение SecondReferencedActor
```

<a id="sym-884121"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::__anon410545e70d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 313 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::__anon410545e70d02(UWorld* World)
```

Лямбда AST · строки 313–324

```
312 Захват лямбды — [&]
315 Записывает в TestActor->IntProperty значение 2
317 Записывает в TestActor->NonReflectedName значение FName(NAME_None)
318 Записывает в TestActor->NonReflectedObjectProperty значение nullptr
319 Записывает в TestActor->NonReflectedSoftPtr значение nullptr
321 Записывает в TestActor->NonReflectedSubobject->NonReflectedName значение FName(NAME_None)
322 Записывает в TestActor->NonReflectedSubobject->NonReflectedObjectProperty значение nullptr
323 Записывает в TestActor->NonReflectedSubobject->NonReflectedSoftPtr значение nullptr
```

<a id="sym-884122"></a>

## UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::__anon410545e70e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 328 · function

```
UE::LevelSnapshots::Private::Tests::FSaveAndLoadObjectAnnotation::RunTest::__anon410545e70e02()
```

Лямбда AST · строки 328–337

```
327 Захват лямбды — [&]
329 Вызывает TestEqual(TEXT("TestActor->NonReflectedName"), TestActor->NonReflectedName, FName("TestNonReflectedName_OnActor"))
330 Вызывает TestTrue(TEXT("TestActor->NonReflectedObjectProperty"), TestActor->NonReflectedObjectProperty.Get() == FirstReferencedActor)
331 Вызывает TestTrue(TEXT("TestActor->NonReflectedSoftPtr"), TestActor->NonReflectedSoftPtr == FirstReferencedActor)
333 Вызывает TestEqual(TEXT("TestActor->NonReflectedSubobject->NonReflectedName"), TestActor->NonReflectedSubobject->NonReflectedName, FName("TestNonReflectedName_OnSubobject"))
334 Вызывает TestTrue(TEXT("TestActor->NonReflectedSubobject->NonReflectedObjectProperty"), TestActor->NonReflectedSubobject->NonReflectedObjectProperty == SecondReferencedActor)
335 Вызывает TestTrue(TEXT("TestActor->NonReflectedSubobject->NonReflectedSoftPtr"), TestActor->NonReflectedSubobject->NonReflectedSoftPtr == SecondReferencedActor)
```

<a id="sym-884123"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 346 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 346–481

```
348 Операция — class FActorSerializer : public ICustomObjectSnapshotSerializer { public: virtual void OnTakeSnapshot(UObject* EditorObject, ICustomSnapshotSerializationData& DataStorage) override { DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject); } virtual UObject* FindOrRecreateSubobjectInSnapshotWorld(UObject* SnapshotObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { if (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject)) { return SnapshotActor->InstancedOnlySubobject_DefaultSubobject; } checkNoEntry(); return nullptr; } virtual UObject* FindOrRecreateSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { return TestActor->InstancedOnlySubobject_DefaultSubobject; } virtual UObject* FindSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { return TestActor->InstancedOnlySubobject_DefaultSubobject; } ASnapshotTestActor* TestActor; }
381 Операция — class FSubobjectSerializer : public ICustomObjectSnapshotSerializer { public: virtual void OnTakeSnapshot(UObject* EditorObject, ICustomSnapshotSerializationData& DataStorage) override { DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild); } virtual UObject* FindOrRecreateSubobjectInSnapshotWorld(UObject* SnapshotObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { if (USubobject* Subobject = Cast<USubobject>(SnapshotObject)) { return Subobject->NestedChild; } checkNoEntry(); return nullptr; } virtual UObject* FindOrRecreateSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { return TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild; } virtual UObject* FindSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { return TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild; } ASnapshotTestActor* TestActor; }
415 Объявляет — TSharedRef<FActorSerializer> ActorSerializer = MakeShared<FActorSerializer>();
416 Объявляет — TSharedRef<FSubobjectSerializer> SubobjectSerializer = MakeShared<FSubobjectSerializer>();
417 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
418 Вызывает Module.RegisterCustomObjectSerializer(ASnapshotTestActor::StaticClass(), ActorSerializer)
419 Вызывает Module.RegisterCustomObjectSerializer(USubobject::StaticClass(), SubobjectSerializer)
420 Вызывает DisallowSubobjectProperties()
421 Операция — ON_SCOPE_EXIT { Module.UnregisterCustomObjectSerializer(ASnapshotTestActor::StaticClass())
424 Вызывает Module.UnregisterCustomObjectSerializer(USubobject::StaticClass())
425 Вызывает ReallowSubobjectProperties()
```

<a id="sym-884124"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 352 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление DataStorage.AddSubobjectSnapshot с аргументами TestActor->InstancedOnlySubobject_DefaultSubobject. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject)
```

<a id="sym-884125"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 357 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 357–366

```
359 Если (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject))
361   Возвращает SnapshotActor->InstancedOnlySubobject_DefaultSubobject
364 Вызывает checkNoEntry()
365 Возвращает nullptr
```

<a id="sym-884126"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 368 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 368–371

```
370 Возвращает TestActor->InstancedOnlySubobject_DefaultSubobject
```

<a id="sym-884127"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 373 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FActorSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 373–376

```
375 Возвращает TestActor->InstancedOnlySubobject_DefaultSubobject
```

<a id="sym-884128"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 385 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление DataStorage.AddSubobjectSnapshot с аргументами TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild)
```

<a id="sym-884129"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 390 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 390–399

```
392 Если (USubobject* Subobject = Cast<USubobject>(SnapshotObject))
394   Возвращает Subobject->NestedChild
397 Вызывает checkNoEntry()
398 Возвращает nullptr
```

<a id="sym-884130"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 401 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 401–404

```
403 Возвращает TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild
```

<a id="sym-884131"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 406 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::FSubobjectSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 406–409

```
408 Возвращает TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild
```

<a id="sym-884132"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e70f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 433 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e70f02(UWorld* World)
```

Лямбда AST · строки 433–440

```
432 Захват лямбды — [&]
434 Записывает в TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
435 Записывает в ActorSerializer->TestActor значение TestActor
436 Записывает в SubobjectSerializer->TestActor значение TestActor
438 Записывает в TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 42.f
439 Записывает в TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild->FloatProperty значение 21.f
```

<a id="sym-884133"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 444 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71002(UWorld* World)
```

Лямбда AST · строки 444–447

```
443 Захват лямбды — [&]
445 Записывает в TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 420.f
446 Записывает в TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild->FloatProperty значение 210.f
```

<a id="sym-884134"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 451 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71102()
```

Лямбда AST · строки 451–454

```
450 Захват лямбды — [&]
452 Вызывает TestEqual(TEXT("Subobject property restored"), TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 42.f)
453 Вызывает TestEqual(TEXT("Nested subobject property restored"), TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild->FloatProperty, 21.f)
```

<a id="sym-884135"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 460 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71202(UWorld* World)
```

Лямбда AST · строки 460–466

```
459 Захват лямбды — [&]
461 Записывает в TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
462 Записывает в ActorSerializer->TestActor значение TestActor
463 Записывает в SubobjectSerializer->TestActor значение TestActor
465 Записывает в TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild->FloatProperty значение 21.f
```

<a id="sym-884136"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 470 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71302(UWorld* World)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — [&]
471 Записывает в TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild->FloatProperty значение 210.f
```

<a id="sym-884137"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 476 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreNestedCustomSubobject::RunTest::__anon410545e71402()
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [&]
477 Вызывает TestEqual(TEXT("Nested subobject property restored when outer had no changed properties"), TestActor->InstancedOnlySubobject_DefaultSubobject->NestedChild->FloatProperty, 21.f)
```

<a id="sym-884138"></a>

## UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 496 · function

```
bool UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest(const FString & Parameters)
```

AST · строки 496–532

```
498 Объявляет — ASnapshotTestActor* ChangedPropertiesActor = nullptr;
499 Объявляет — ASnapshotTestActor* NulledActor = nullptr;
501 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ChangedPropertiesActor = ASnapshotTestActor::Spawn(World, "ChangedPropertiesActor"); NulledActor = ASnapshotTestActor::Spawn(World, "NulledActor"); ChangedPropertiesActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 42.f; ChangedPropertiesActor->NakedSubobject_DefaultSubobject->FloatProperty = 21.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ChangedPropertiesActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 420.f; ChangedPropertiesActor->NakedSubobject_DefaultSubobject->FloatProperty = 210.f; NulledActor->InstancedOnlySubobject_DefaultSubobject = nullptr; NulledActor->NakedSubobject_DefaultSubobject = nullptr; }) .ApplySnapshot() .RunTest([&]() { TestEqual(TEXT("Unsupported instanced property not restored"), ChangedPropertiesActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 420.f); TestEqual(TEXT("Unsupported naked property not restored"), ChangedPropertiesActor->NakedSubobject_DefaultSubobject->FloatProperty, 210.f); TestTrue(TEXT("Unsupported instanced property stays null"), NulledActor->InstancedOnlySubobject_DefaultSubobject == nullptr); TestTrue(TEXT("Unsupported naked property stays null"), NulledActor->NakedSubobject_DefaultSubobject == nullptr); })
531 Возвращает true
```

<a id="sym-884139"></a>

## UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest::__anon410545e71502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 503 · function

```
UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest::__anon410545e71502(UWorld* World)
```

Лямбда AST · строки 503–509

```
502 Захват лямбды — [&]
504 Записывает в ChangedPropertiesActor значение ASnapshotTestActor::Spawn(World, "ChangedPropertiesActor")
505 Записывает в NulledActor значение ASnapshotTestActor::Spawn(World, "NulledActor")
507 Записывает в ChangedPropertiesActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 42.f
508 Записывает в ChangedPropertiesActor->NakedSubobject_DefaultSubobject->FloatProperty значение 21.f
```

<a id="sym-884140"></a>

## UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest::__anon410545e71602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 513 · function

```
UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest::__anon410545e71602(UWorld* World)
```

Лямбда AST · строки 513–519

```
512 Захват лямбды — [&]
514 Записывает в ChangedPropertiesActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 420.f
515 Записывает в ChangedPropertiesActor->NakedSubobject_DefaultSubobject->FloatProperty значение 210.f
517 Записывает в NulledActor->InstancedOnlySubobject_DefaultSubobject значение nullptr
518 Записывает в NulledActor->NakedSubobject_DefaultSubobject значение nullptr
```

<a id="sym-884141"></a>

## UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest::__anon410545e71702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 523 · function

```
UE::LevelSnapshots::Private::Tests::FNonEditableObjectPropertyNotRestoredByDefault::RunTest::__anon410545e71702()
```

Лямбда AST · строки 523–529

```
522 Захват лямбды — [&]
524 Вызывает TestEqual(TEXT("Unsupported instanced property not restored"), ChangedPropertiesActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 420.f)
525 Вызывает TestEqual(TEXT("Unsupported naked property not restored"), ChangedPropertiesActor->NakedSubobject_DefaultSubobject->FloatProperty, 210.f)
527 Вызывает TestTrue(TEXT("Unsupported instanced property stays null"), NulledActor->InstancedOnlySubobject_DefaultSubobject == nullptr)
528 Вызывает TestTrue(TEXT("Unsupported naked property stays null"), NulledActor->NakedSubobject_DefaultSubobject == nullptr)
```

<a id="sym-884142"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 538 · function

```
bool UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest(const FString & Parameters)
```

AST · строки 538–655

```
541 Объявляет — const TCustomObjectSerializerContext<FInstancedOnlySubobjectCustomObjectSerializer> Stub = FInstancedOnlySubobjectCustomObjectSerializer::Make();
545 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor = ASnapshotTestActor::Spawn(World, "TestActor"); Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 42.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 420.f; }) .FilterProperties(Stub.GetCustomSerializer()->TestActor, [&](const FPropertySelectionMap& PropertySelectionMap) { // Custom subobject properties UClass* SubobjectClass = USubobject::StaticClass(); const FProperty* ChangedSubobjectProperty = SubobjectClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, FloatProperty)); const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject).GetPropertySelection(); const bool bSubobjectHasExpectedNumChangedProperties = SelectedSubobjectProperties && SelectedSubobjectProperties->GetSelectedLeafProperties().Num() == 1; TestTrue(TEXT("Subobject has changed properties"), bSubobjectHasExpectedNumChangedProperties); TestTrue(TEXT("Changed property on subobject contained"), bSubobjectHasExpectedNumChangedProperties && SelectedSubobjectProperties->IsPropertySelected(nullptr, ChangedSubobjectProperty)); // Actor properties const FPropertySelection* SelectedActorProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor).GetPropertySelection(); TestTrue(TEXT("Unchanged actor in selection map when subobject was changed"), SelectedActorProperties != nullptr); })
579 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor = ASnapshotTestActor::Spawn(World, "TestActor"); }) .TakeSnapshot() .FilterProperties(Stub.GetCustomSerializer()->TestActor, [&](const FPropertySelectionMap& PropertySelectionMap) { // Custom subobject properties const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject).GetPropertySelection(); TestTrue(TEXT("Unchanged subobject not in selection map"), SelectedSubobjectProperties == nullptr || SelectedSubobjectProperties->IsEmpty()); // Actor properties const FPropertySelection* SelectedActorProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor).GetPropertySelection(); TestTrue(TEXT("Unchanged actor not in selection map when subobject was not changed"), SelectedActorProperties == nullptr || SelectedActorProperties->IsEmpty()); })
604 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor = ASnapshotTestActor::Spawn(World, "TestActor"); Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 42.f; Stub.GetCustomSerializer()->TestActor->IntProperty = 42; Stub.GetCustomSerializer()->TestActor->TestComponent->IntProperty = 42; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 420.f; Stub.GetCustomSerializer()->TestActor->IntProperty = 420; Stub.GetCustomSerializer()->TestActor->TestComponent->IntProperty = 420; }) .FilterProperties(Stub.GetCustomSerializer()->TestActor, [&](const FPropertySelectionMap& PropertySelectionMap) { // Custom subobject properties UClass* SubobjectClass = USubobject::StaticClass(); const FProperty* ChangedSubobjectProperty = SubobjectClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, FloatProperty)); const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject).GetPropertySelection(); const bool bSubobjectHasExpectedNumChangedProperties = SelectedSubobjectProperties && SelectedSubobjectProperties->GetSelectedLeafProperties().Num() == 1; TestTrue(TEXT("Subobject has changed properties"), bSubobjectHasExpectedNumChangedProperties); TestTrue(TEXT("Changed property on subobject contained"), bSubobjectHasExpectedNumChangedProperties && SelectedSubobjectProperties->IsPropertySelected(nullptr, ChangedSubobjectProperty)); // Actor properties UClass* TestActorClass = ASnapshotTestActor::StaticClass(); const FProperty* ChangedActorProperty = TestActorClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, IntProperty)); const FPropertySelection* SelectedActorProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor).GetPropertySelection(); const bool bActorHasExpectedNumChangedProperties = SelectedActorProperties && SelectedActorProperties->GetSelectedLeafProperties().Num(); TestTrue(TEXT("Actor has changed properties"), bActorHasExpectedNumChangedProperties); TestTrue(TEXT("Changed property on actor contained"), bActorHasExpectedNumChangedProperties && SelectedActorProperties->IsPropertySelected(nullptr, ChangedActorProperty)); // Normal subobject properties, e.g. component UClass* TestComponentClass = USnapshotTestComponent::StaticClass(); const FProperty* ChangedComponentProperty = TestComponentClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USnapshotTestComponent, IntProperty)); const FPropertySelection* SelectedComponentProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->TestComponent).GetPropertySelection(); const bool bComponentHasExpectedNumChangedProperties = SelectedComponentProperties && SelectedComponentProperties->GetSelectedLeafProperties().Num(); TestTrue(TEXT("Component has changed properties"), bComponentHasExpectedNumChangedProperties); TestTrue(TEXT("Changed property on component contained"), bComponentHasExpectedNumChangedProperties && SelectedComponentProperties->IsPropertySelected(nullptr, ChangedComponentProperty)); })
654 Возвращает true
```

<a id="sym-884143"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 547 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71802(UWorld* World)
```

Лямбда AST · строки 547–551

```
546 Захват лямбды — [&]
548 Записывает в Stub.GetCustomSerializer()->TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
550 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 42.f
```

<a id="sym-884144"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 555 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71902(UWorld* World)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [&]
556 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 420.f
```

<a id="sym-884145"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 560 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71a02(const FPropertySelectionMap& PropertySelectionMap)
```

Лямбда AST · строки 560–574

```
559 Захват лямбды — [&]
562 Объявляет — UClass* SubobjectClass = USubobject::StaticClass();
563 Объявляет — const FProperty* ChangedSubobjectProperty = SubobjectClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, FloatProperty));
565 Объявляет — const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject).GetPropertySelection();
566 Объявляет — const bool bSubobjectHasExpectedNumChangedProperties = SelectedSubobjectProperties && SelectedSubobjectProperties->GetSelectedLeafProperties().Num() == 1;
567 Вызывает TestTrue(TEXT("Subobject has changed properties"), bSubobjectHasExpectedNumChangedProperties)
568 Вызывает TestTrue(TEXT("Changed property on subobject contained"), bSubobjectHasExpectedNumChangedProperties && SelectedSubobjectProperties->IsPropertySelected(nullptr, ChangedSubobjectProperty))
572 Объявляет — const FPropertySelection* SelectedActorProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor).GetPropertySelection();
573 Вызывает TestTrue(TEXT("Unchanged actor in selection map when subobject was changed"), SelectedActorProperties != nullptr)
```

<a id="sym-884146"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 581 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71b02(UWorld* World)
```

Лямбда AST · строки 581–583

```
580 Захват лямбды — [&]
582 Записывает в Stub.GetCustomSerializer()->TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
```

<a id="sym-884147"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 586 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71c02(const FPropertySelectionMap& PropertySelectionMap)
```

Лямбда AST · строки 586–595

```
585 Захват лямбды — [&]
588 Объявляет — const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject).GetPropertySelection();
589 Вызывает TestTrue(TEXT("Unchanged subobject not in selection map"), SelectedSubobjectProperties == nullptr || SelectedSubobjectProperties->IsEmpty())
593 Объявляет — const FPropertySelection* SelectedActorProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor).GetPropertySelection();
594 Вызывает TestTrue(TEXT("Unchanged actor not in selection map when subobject was not changed"), SelectedActorProperties == nullptr || SelectedActorProperties->IsEmpty())
```

<a id="sym-884148"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 606 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71d02(UWorld* World)
```

Лямбда AST · строки 606–612

```
605 Захват лямбды — [&]
607 Записывает в Stub.GetCustomSerializer()->TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
609 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 42.f
610 Записывает в Stub.GetCustomSerializer()->TestActor->IntProperty значение 42
611 Записывает в Stub.GetCustomSerializer()->TestActor->TestComponent->IntProperty значение 42
```

<a id="sym-884149"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 616 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71e02(UWorld* World)
```

Лямбда AST · строки 616–620

```
615 Захват лямбды — [&]
617 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 420.f
618 Записывает в Stub.GetCustomSerializer()->TestActor->IntProperty значение 420
619 Записывает в Stub.GetCustomSerializer()->TestActor->TestComponent->IntProperty значение 420
```

<a id="sym-884150"></a>

## UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 623 · function

```
UE::LevelSnapshots::Private::Tests::FFilterForPropertiesOnSubobjects::RunTest::__anon410545e71f02(const FPropertySelectionMap& PropertySelectionMap)
```

Лямбда AST · строки 623–652

```
622 Захват лямбды — [&]
625 Объявляет — UClass* SubobjectClass = USubobject::StaticClass();
626 Объявляет — const FProperty* ChangedSubobjectProperty = SubobjectClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, FloatProperty));
628 Объявляет — const FPropertySelection* SelectedSubobjectProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject).GetPropertySelection();
629 Объявляет — const bool bSubobjectHasExpectedNumChangedProperties = SelectedSubobjectProperties && SelectedSubobjectProperties->GetSelectedLeafProperties().Num() == 1;
630 Вызывает TestTrue(TEXT("Subobject has changed properties"), bSubobjectHasExpectedNumChangedProperties)
631 Вызывает TestTrue(TEXT("Changed property on subobject contained"), bSubobjectHasExpectedNumChangedProperties && SelectedSubobjectProperties->IsPropertySelected(nullptr, ChangedSubobjectProperty))
635 Объявляет — UClass* TestActorClass = ASnapshotTestActor::StaticClass();
636 Объявляет — const FProperty* ChangedActorProperty = TestActorClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, IntProperty));
638 Объявляет — const FPropertySelection* SelectedActorProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor).GetPropertySelection();
639 Объявляет — const bool bActorHasExpectedNumChangedProperties = SelectedActorProperties && SelectedActorProperties->GetSelectedLeafProperties().Num();
640 Вызывает TestTrue(TEXT("Actor has changed properties"), bActorHasExpectedNumChangedProperties)
641 Вызывает TestTrue(TEXT("Changed property on actor contained"), bActorHasExpectedNumChangedProperties && SelectedActorProperties->IsPropertySelected(nullptr, ChangedActorProperty))
645 Объявляет — UClass* TestComponentClass = USnapshotTestComponent::StaticClass();
646 Объявляет — const FProperty* ChangedComponentProperty = TestComponentClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USnapshotTestComponent, IntProperty));
648 Объявляет — const FPropertySelection* SelectedComponentProperties = PropertySelectionMap.GetObjectSelection(Stub.GetCustomSerializer()->TestActor->TestComponent).GetPropertySelection();
649 Объявляет — const bool bComponentHasExpectedNumChangedProperties = SelectedComponentProperties && SelectedComponentProperties->GetSelectedLeafProperties().Num();
650 Вызывает TestTrue(TEXT("Component has changed properties"), bComponentHasExpectedNumChangedProperties)
651 Вызывает TestTrue(TEXT("Changed property on component contained"), bComponentHasExpectedNumChangedProperties && SelectedComponentProperties->IsPropertySelected(nullptr, ChangedComponentProperty))
```

<a id="sym-884151"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 661 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 661–765

```
663 Операция — class FStub : public ICustomObjectSnapshotSerializer { public: virtual void OnTakeSnapshot(UObject* EditorObject, ICustomSnapshotSerializationData& DataStorage) override { if (TestActor->NonReflectedSubobject) { DataStorage.AddSubobjectSnapshot(TestActor->NonReflectedSubobject.Get()); } } virtual UObject* FindOrRecreateSubobjectInSnapshotWorld(UObject* SnapshotObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { if (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject)) { SnapshotActor->AllocateNonReflectedSubobject(); return SnapshotActor->NonReflectedSubobject.Get(); } checkNoEntry(); return nullptr; } virtual UObject* FindOrRecreateSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { if (ASnapshotTestActor* EditorActor = Cast<ASnapshotTestActor>(EditorObject)) { EditorActor->AllocateNonReflectedSubobject(); return EditorActor->NonReflectedSubobject.Get(); } checkNoEntry(); return nullptr; } virtual UObject* FindSubobjectInEditorWorld(UObject* EditorObject, const ISnapshotSubobjectMetaData& ObjectData, const ICustomSnapshotSerializationData& DataStorage) override { if (ASnapshotTestActor* EditorActor = Cast<ASnapshotTestActor>(EditorObject)) { return EditorActor->NonReflectedSubobject.Get(); } checkNoEntry(); return nullptr; } ASnapshotTestActor* TestActor; }
714 Объявляет — TSharedRef<FStub> Stub = MakeShared<FStub>();
715 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
716 Вызывает Module.RegisterCustomObjectSerializer(ASnapshotTestActor::StaticClass(), Stub)
717 Вызывает DisallowSubobjectProperties()
718 Операция — ON_SCOPE_EXIT { Module.UnregisterCustomObjectSerializer(ASnapshotTestActor::StaticClass())
721 Вызывает ReallowSubobjectProperties()
```

<a id="sym-884152"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 667 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 667–673

```
669 Если (TestActor->NonReflectedSubobject)
671   Вызывает DataStorage.AddSubobjectSnapshot(TestActor->NonReflectedSubobject.Get())
```

<a id="sym-884153"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 675 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 675–685

```
677 Если (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject))
679   Вызывает SnapshotActor->AllocateNonReflectedSubobject()
680   Возвращает SnapshotActor->NonReflectedSubobject.Get()
683 Вызывает checkNoEntry()
684 Возвращает nullptr
```

<a id="sym-884154"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 687 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 687–697

```
689 Если (ASnapshotTestActor* EditorActor = Cast<ASnapshotTestActor>(EditorObject))
691   Вызывает EditorActor->AllocateNonReflectedSubobject()
692   Возвращает EditorActor->NonReflectedSubobject.Get()
695 Вызывает checkNoEntry()
696 Возвращает nullptr
```

<a id="sym-884155"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 699 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::FStub::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 699–708

```
701 Если (ASnapshotTestActor* EditorActor = Cast<ASnapshotTestActor>(EditorObject))
703   Возвращает EditorActor->NonReflectedSubobject.Get()
706 Вызывает checkNoEntry()
707 Возвращает nullptr
```

<a id="sym-884156"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 727 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72002(UWorld* World)
```

Лямбда AST · строки 727–733

```
726 Захват лямбды — [&]
728 Записывает в Stub->TestActor значение ASnapshotTestActor::Spawn(World, "TestActor")
729 Записывает в Stub->TestActor->IntProperty значение 21
730 Вызывает Stub->TestActor->AllocateNonReflectedSubobject()
731 Записывает в Stub->TestActor->NonReflectedSubobject->FloatProperty значение 42.f
732 Записывает в Stub->TestActor->NonReflectedSubobject->IntProperty значение 21
```

<a id="sym-884157"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 737 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72102(UWorld* World)
```

Лямбда AST · строки 737–741

```
736 Захват лямбды — [&]
738 Вызывает Stub->TestActor->DestroyNonReflectedSubobject()
740 Записывает в Stub->TestActor->IntProperty значение 42
```

<a id="sym-884158"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 743 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72202(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 743–748

```
742 Захват лямбды — [&]
744 Объявляет — const UE::LevelSnapshots::FRestorableObjectSelection ObjectSelection = SelectionMap.GetObjectSelection(Stub->TestActor);
745 Вызывает TestTrue(TEXT("No changed actor properties"), ObjectSelection.GetPropertySelection() && ObjectSelection.GetPropertySelection()->GetSelectedProperties().Num() == 1 && ObjectSelection.GetPropertySelection()->HasCustomSerializedSubobjects())
746 Вызывает TestTrue(TEXT("No component selection"), ObjectSelection.GetComponentSelection() == nullptr)
747 Вызывает TestTrue(TEXT("Needs to restore custom subobject"), ObjectSelection.GetCustomSubobjectSelection() && ObjectSelection.GetCustomSubobjectSelection()->CustomSnapshotSubobjectsToRestore.Num() == 1)
```

<a id="sym-884159"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 752 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectsMissingFromEditorWorld::RunTest::__anon410545e72302()
```

Лямбда AST · строки 752–762

```
751 Захват лямбды — [&]
753 Если (IsValid(Stub->TestActor->NonReflectedSubobject.Get()))
755   Вызывает TestEqual(TEXT("Custom float restored"), Stub->TestActor->NonReflectedSubobject->FloatProperty, 42.f)
756   Вызывает TestEqual(TEXT("Custom float restored"), Stub->TestActor->NonReflectedSubobject->IntProperty, 21)
758 Иначе
760   Вызывает AddError(TEXT("Custom subobject was not restored"))
```

<a id="sym-884160"></a>

## UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 771 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest(const FString & Parameters)
```

AST · строки 771–807

```
774 Объявляет — const TCustomObjectSerializerContext<FInstancedOnlySubobjectCustomObjectSerializer> Stub = FInstancedOnlySubobjectCustomObjectSerializer::Make();
777 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor = ASnapshotTestActor::Spawn(World, "RecreatedActor"); Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 12345.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 5.f; World->DestroyActor(Stub.GetCustomSerializer()->TestActor); Stub.GetCustomSerializer()->TestActor = nullptr; }) .ApplySnapshot() .ModifyWorld([&](UWorld* World) { const TActorIterator<ASnapshotTestActor> ActorIterator(World); if (!ActorIterator) { AddError(TEXT("Actor not restored")); return; } const ASnapshotTestActor* RestoredActor = *ActorIterator; TestEqual(TEXT("Default Subobject was restored"), RestoredActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 12345.f); })
806 Возвращает true
```

<a id="sym-884161"></a>

## UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest::__anon410545e72402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 779 · function

```
UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest::__anon410545e72402(UWorld* World)
```

Лямбда AST · строки 779–782

```
778 Захват лямбды — [&]
780 Записывает в Stub.GetCustomSerializer()->TestActor значение ASnapshotTestActor::Spawn(World, "RecreatedActor")
781 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 12345.f
```

<a id="sym-884162"></a>

## UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest::__anon410545e72502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 786 · function

```
UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest::__anon410545e72502(UWorld* World)
```

Лямбда AST · строки 786–790

```
785 Захват лямбды — [&]
787 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 5.f
788 Вызывает World->DestroyActor(Stub.GetCustomSerializer()->TestActor)
789 Записывает в Stub.GetCustomSerializer()->TestActor значение nullptr
```

<a id="sym-884163"></a>

## UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest::__anon410545e72602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 794 · function

```
UE::LevelSnapshots::Private::Tests::FRestoresCustomSubobjectWhenActorRecreated::RunTest::__anon410545e72602(UWorld* World)
```

Лямбда AST · строки 794–804

```
793 Захват лямбды — [&]
795 Объявляет — const TActorIterator<ASnapshotTestActor> ActorIterator(World);
796 Если (!ActorIterator)
798   Вызывает AddError(TEXT("Actor not restored"))
799   Завершает вызов без значения
802 Объявляет — const ASnapshotTestActor* RestoredActor = *ActorIterator;
803 Вызывает TestEqual(TEXT("Default Subobject was restored"), RestoredActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 12345.f)
```

<a id="sym-884164"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 811 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest(const FString & Parameters)
```

AST · строки 811–838

```
814 Объявляет — const TCustomObjectSerializerContext<FInstancedOnlySubobjectCustomObjectSerializer> Stub = FInstancedOnlySubobjectCustomObjectSerializer::Make();
817 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor = ASnapshotTestActor::Spawn(World, "RecreatedActor"); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty = 5.f; }) .ApplySnapshot() .ModifyWorld([&](UWorld* World) { TestEqual(TEXT("Restore property that was equal to archetype value at time of taking snapshot"), Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 0.f); })
837 Возвращает true
```

<a id="sym-884165"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest::__anon410545e72702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 819 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest::__anon410545e72702(UWorld* World)
```

Лямбда AST · строки 819–821

```
818 Захват лямбды — [&]
820 Записывает в Stub.GetCustomSerializer()->TestActor значение ASnapshotTestActor::Spawn(World, "RecreatedActor")
```

<a id="sym-884166"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest::__anon410545e72802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 825 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest::__anon410545e72802(UWorld* World)
```

Лямбда AST · строки 825–827

```
824 Захват лямбды — [&]
826 Записывает в Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty значение 5.f
```

<a id="sym-884167"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest::__anon410545e72902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/CustomObjectSerializationTests.cpp, строка 831 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCustomSubobjectPropertiesEqualToArchetypeValue::RunTest::__anon410545e72902(UWorld* World)
```

Лямбда AST · строки 831–835

```
830 Захват лямбды — [&]
832 Вызывает TestEqual(TEXT("Restore property that was equal to archetype value at time of taking snapshot"), Stub.GetCustomSerializer()->TestActor->InstancedOnlySubobject_DefaultSubobject->FloatProperty, 0.f)
```

<a id="sym-884168"></a>

## UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/HashTests.cpp, строка 15 · function

```
bool UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest(const FString & Parameters)
```

AST · строки 15–49

```
17 Объявляет — ASnapshotTestActor* SwapElementWithNull = nullptr;
18 Объявляет — USubobject* First = nullptr;
19 Объявляет — USubobject* Third = nullptr;
21 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { SwapElementWithNull = ASnapshotTestActor::Spawn(World, "SwapElementWithNull"); First = NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("First")); Third = NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("Third")); SwapElementWithNull->ObjectArray.Add(First); SwapElementWithNull->ObjectArray.Add(nullptr); SwapElementWithNull->ObjectArray.Add(Third); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { SwapElementWithNull->ObjectArray[0] = nullptr; SwapElementWithNull->ObjectArray[1] = First; }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("SwapElementWithNull[0]"), SwapElementWithNull->ObjectArray[0] && SwapElementWithNull->ObjectArray[0] == First); TestTrue(TEXT("SwapElementWithNull[1]"), SwapElementWithNull->ObjectArray[1] == nullptr); TestTrue(TEXT("SwapElementWithNull[2]"), SwapElementWithNull->ObjectArray[2] && SwapElementWithNull->ObjectArray[2] == Third); })
48 Возвращает true
```

<a id="sym-884169"></a>

## UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest::__anon203d8d3b0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/HashTests.cpp, строка 23 · function

```
UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest::__anon203d8d3b0102(UWorld* World)
```

Лямбда AST · строки 23–32

```
22 Захват лямбды — [&]
24 Записывает в SwapElementWithNull значение ASnapshotTestActor::Spawn(World, "SwapElementWithNull")
26 Записывает в First значение NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("First"))
27 Записывает в Third значение NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("Third"))
29 Вызывает SwapElementWithNull->ObjectArray.Add(First)
30 Вызывает SwapElementWithNull->ObjectArray.Add(nullptr)
31 Вызывает SwapElementWithNull->ObjectArray.Add(Third)
```

<a id="sym-884170"></a>

## UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest::__anon203d8d3b0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/HashTests.cpp, строка 35 · function

```
UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest::__anon203d8d3b0202(UWorld* World)
```

Лямбда AST · строки 35–39

```
34 Захват лямбды — [&]
36 Записывает в SwapElementWithNull->ObjectArray[0] значение nullptr
37 Записывает в SwapElementWithNull->ObjectArray[1] значение First
```

<a id="sym-884171"></a>

## UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest::__anon203d8d3b0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/HashTests.cpp, строка 42 · function

```
UE::LevelSnapshots::Private::Tests::FHashSubobjectArray::RunTest::__anon203d8d3b0302()
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [&]
43 Вызывает TestTrue(TEXT("SwapElementWithNull[0]"), SwapElementWithNull->ObjectArray[0] && SwapElementWithNull->ObjectArray[0] == First)
44 Вызывает TestTrue(TEXT("SwapElementWithNull[1]"), SwapElementWithNull->ObjectArray[1] == nullptr)
45 Вызывает TestTrue(TEXT("SwapElementWithNull[2]"), SwapElementWithNull->ObjectArray[2] && SwapElementWithNull->ObjectArray[2] == Third)
```

<a id="sym-884172"></a>

## UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 21 · function

```
bool UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest(const FString & Parameters)
```

AST · строки 21–42

```
23 Объявляет — AActorWithReferencesInCDO* Actor = nullptr;
25 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = World->SpawnActor<AActorWithReferencesInCDO>(); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->SetAllPropertiesTo(Actor->CylinderMesh); }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("Object properties restored correctly"), Actor->DoAllPropertiesPointTo(Actor->CubeMesh)); })
41 Возвращает true
```

<a id="sym-884173"></a>

## UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest::__anon4f7ce1d80102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 27 · function

```
UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest::__anon4f7ce1d80102(UWorld* World)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [&]
28 Записывает в Actor значение World->SpawnActor<AActorWithReferencesInCDO>()
```

<a id="sym-884174"></a>

## UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest::__anon4f7ce1d80202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 32 · function

```
UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest::__anon4f7ce1d80202(UWorld* World)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&]
33 Вызывает Actor->SetAllPropertiesTo(Actor->CylinderMesh)
```

<a id="sym-884175"></a>

## UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest::__anon4f7ce1d80302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 37 · function

```
UE::LevelSnapshots::Private::Tests::FContainersWithObjectReferencesInCDO::RunTest::__anon4f7ce1d80302()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&]
38 Вызывает TestTrue(TEXT("Object properties restored correctly"), Actor->DoAllPropertiesPointTo(Actor->CubeMesh))
```

<a id="sym-884176"></a>

## UE::LevelSnapshots::Private::Tests::RestoreCollision::AreCollisionResponsesEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 46 · function

```
bool UE::LevelSnapshots::Private::Tests::RestoreCollision::AreCollisionResponsesEqual(ASnapshotTestActor * Instance,ECollisionResponse Response,int32 NumChannels)
```

AST · строки 46–57

```
48 Объявляет — const FCollisionResponse& Responses = Instance->StaticMeshComponent->BodyInstance.GetCollisionResponse();
49 Цикл — for (int32 i = 0; i < NumChannels; ++i)
51   Если (Responses.GetResponse(static_cast<ECollisionChannel>(i)) != Response)
53     Возвращает false
56 Возвращает true
```

<a id="sym-884177"></a>

## UE::LevelSnapshots::Private::Tests::RestoreCollision::WereAllCollisionResponsesRestored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 58 · function

```
bool UE::LevelSnapshots::Private::Tests::RestoreCollision::WereAllCollisionResponsesRestored(ASnapshotTestActor * Instance,ECollisionResponse Response)
```

Возвращает результат AreCollisionResponsesEqual с аргументами Instance, Response, 32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает AreCollisionResponsesEqual(Instance, Response, 32)
```

<a id="sym-884178"></a>

## UE::LevelSnapshots::Private::Tests::RestoreCollision::WereCollisionProfileResponsesRestored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 63 · function

```
bool UE::LevelSnapshots::Private::Tests::RestoreCollision::WereCollisionProfileResponsesRestored(ASnapshotTestActor * Instance,ECollisionResponse Response)
```

AST · строки 63–66

```
65 Возвращает AreCollisionResponsesEqual(Instance, Response, static_cast<int32>(ECollisionChannel::ECC_EngineTraceChannel1))
```

<a id="sym-884179"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 76 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest(const FString & Parameters)
```

AST · строки 76–142

```
78 Объявляет — ASnapshotTestActor* CustomBlockAllToOverlapAll = nullptr;
79 Объявляет — ASnapshotTestActor* DefaultWithChangedIgnoredProperties = nullptr;
80 Объявляет — ASnapshotTestActor* DefaultToCustom = nullptr;
81 Объявляет — ASnapshotTestActor* CustomToDefault = nullptr;
82 Объявляет — ASnapshotTestActor* ChangeCollisionProfile = nullptr;
84 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { CustomBlockAllToOverlapAll = ASnapshotTestActor::Spawn(World, "CustomBlockAllToOverlapAll"); DefaultWithChangedIgnoredProperties = ASnapshotTestActor::Spawn(World, "DefaultWithChangedIgnoredProperties"); DefaultToCustom = ASnapshotTestActor::Spawn(World, "DefaultToCustom"); CustomToDefault = ASnapshotTestActor::Spawn(World, "CustomToDefault"); ChangeCollisionProfile = ASnapshotTestActor::Spawn(World, "ChangeCollisionProfile"); CustomBlockAllToOverlapAll->StaticMeshComponent->bUseDefaultCollision = false; CustomBlockAllToOverlapAll->StaticMeshComponent->SetCollisionResponseToAllChannels(ECR_Block); DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetCollisionEnabled(ECollisionEnabled::NoCollision); DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetObjectType(ECC_WorldStatic); DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetResponseToAllChannels(ECR_Ignore); DefaultWithChangedIgnoredProperties->StaticMeshComponent->bUseDefaultCollision = true; DefaultToCustom->StaticMeshComponent->bUseDefaultCollision = true; CustomToDefault->StaticMeshComponent->bUseDefaultCollision = false; CustomToDefault->StaticMeshComponent->SetCollisionResponseToAllChannels(ECR_Ignore); ChangeCollisionProfile->StaticMeshComponent->SetCollisionProfileName(FName("OverlapAll")); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { CustomBlockAllToOverlapAll->StaticMeshComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Overlap); DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetCollisionEnabled(ECollisionEnabled::PhysicsOnly); DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetObjectType(ECC_WorldDynamic); DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetResponseToAllChannels(ECR_Overlap); DefaultToCustom->StaticMeshComponent->SetCollisionProfileName(FName("OverlapAll")); CustomToDefault->StaticMeshComponent->bUseDefaultCollision = true; ChangeCollisionProfile->StaticMeshComponent->SetCollisionProfileName(FName("BlockAll")); }) .FilterProperties(DefaultWithChangedIgnoredProperties, [&](const FPropertySelectionMap& SelectionMap) { TestTrue(TEXT("Collision properties ignored when default collision is used"), !SelectionMap.HasChanges(DefaultWithChangedIgnoredProperties)); }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("CustomBlockAllToOverlapAll: SetResponseToAllChannels restored"), RestoreCollision::WereAllCollisionResponsesRestored(CustomBlockAllToOverlapAll, ECR_Block)); TestTrue(TEXT("Default collision restored"), DefaultToCustom->StaticMeshComponent->bUseDefaultCollision); TestTrue(TEXT("CustomToDefault: SetResponseToAllChannels restored"), RestoreCollision::WereAllCollisionResponsesRestored(CustomToDefault, ECR_Ignore)); TestEqual(TEXT("Profile name restored"), ChangeCollisionProfile->StaticMeshComponent->GetCollisionProfileName(), FName("OverlapAll")); TestTrue(TEXT("Collision profile responses restored"), RestoreCollision::WereCollisionProfileResponsesRestored(ChangeCollisionProfile, ECR_Overlap)); })
141 Возвращает true
```

<a id="sym-884180"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 86 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80402(UWorld* World)
```

Лямбда AST · строки 86–107

```
85 Захват лямбды — [&]
87 Записывает в CustomBlockAllToOverlapAll значение ASnapshotTestActor::Spawn(World, "CustomBlockAllToOverlapAll")
88 Записывает в DefaultWithChangedIgnoredProperties значение ASnapshotTestActor::Spawn(World, "DefaultWithChangedIgnoredProperties")
89 Записывает в DefaultToCustom значение ASnapshotTestActor::Spawn(World, "DefaultToCustom")
90 Записывает в CustomToDefault значение ASnapshotTestActor::Spawn(World, "CustomToDefault")
91 Записывает в ChangeCollisionProfile значение ASnapshotTestActor::Spawn(World, "ChangeCollisionProfile")
93 Записывает в CustomBlockAllToOverlapAll->StaticMeshComponent->bUseDefaultCollision значение false
94 Вызывает CustomBlockAllToOverlapAll->StaticMeshComponent->SetCollisionResponseToAllChannels(ECR_Block)
96 Вызывает DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetCollisionEnabled(ECollisionEnabled::NoCollision)
97 Вызывает DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetObjectType(ECC_WorldStatic)
98 Вызывает DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetResponseToAllChannels(ECR_Ignore)
99 Записывает в DefaultWithChangedIgnoredProperties->StaticMeshComponent->bUseDefaultCollision значение true
101 Записывает в DefaultToCustom->StaticMeshComponent->bUseDefaultCollision значение true
103 Записывает в CustomToDefault->StaticMeshComponent->bUseDefaultCollision значение false
104 Вызывает CustomToDefault->StaticMeshComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
106 Вызывает ChangeCollisionProfile->StaticMeshComponent->SetCollisionProfileName(FName("OverlapAll"))
```

<a id="sym-884181"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 110 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80502(UWorld* World)
```

Лямбда AST · строки 110–122

```
109 Захват лямбды — [&]
111 Вызывает CustomBlockAllToOverlapAll->StaticMeshComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Overlap)
113 Вызывает DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetCollisionEnabled(ECollisionEnabled::PhysicsOnly)
114 Вызывает DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetObjectType(ECC_WorldDynamic)
115 Вызывает DefaultWithChangedIgnoredProperties->StaticMeshComponent->BodyInstance.SetResponseToAllChannels(ECR_Overlap)
117 Вызывает DefaultToCustom->StaticMeshComponent->SetCollisionProfileName(FName("OverlapAll"))
119 Записывает в CustomToDefault->StaticMeshComponent->bUseDefaultCollision значение true
121 Вызывает ChangeCollisionProfile->StaticMeshComponent->SetCollisionProfileName(FName("BlockAll"))
```

<a id="sym-884182"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 125 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80602(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [&]
126 Вызывает TestTrue(TEXT("Collision properties ignored when default collision is used"), !SelectionMap.HasChanges(DefaultWithChangedIgnoredProperties))
```

<a id="sym-884183"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 130 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreCollision::RunTest::__anon4f7ce1d80702()
```

Лямбда AST · строки 130–139

```
129 Захват лямбды — [&]
131 Вызывает TestTrue(TEXT("CustomBlockAllToOverlapAll: SetResponseToAllChannels restored"), RestoreCollision::WereAllCollisionResponsesRestored(CustomBlockAllToOverlapAll, ECR_Block))
133 Вызывает TestTrue(TEXT("Default collision restored"), DefaultToCustom->StaticMeshComponent->bUseDefaultCollision)
135 Вызывает TestTrue(TEXT("CustomToDefault: SetResponseToAllChannels restored"), RestoreCollision::WereAllCollisionResponsesRestored(CustomToDefault, ECR_Ignore))
137 Вызывает TestEqual(TEXT("Profile name restored"), ChangeCollisionProfile->StaticMeshComponent->GetCollisionProfileName(), FName("OverlapAll"))
138 Вызывает TestTrue(TEXT("Collision profile responses restored"), RestoreCollision::WereCollisionProfileResponsesRestored(ChangeCollisionProfile, ECR_Overlap))
```

<a id="sym-884184"></a>

## UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 148 · function

```
bool UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest(const FString & Parameters)
```

AST · строки 148–179

```
150 Объявляет — ASnapshotTestActor* Root = nullptr;
151 Объявляет — ASnapshotTestActor* Child = nullptr;
153 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Root = ASnapshotTestActor::Spawn(World, "Root"); Child = ASnapshotTestActor::Spawn(World, "Child"); Child->AttachToActor(Root, FAttachmentTransformRules::KeepRelativeTransform); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Child->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform); Root->AttachToActor(Child, FAttachmentTransformRules::KeepRelativeTransform); }) // If the issue remains, ApplySnapshot will now cause a stack overflow crash .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("Root: attach component"), Root->GetRootComponent()->GetAttachParent() == nullptr); TestTrue(TEXT("Root: attach actor"), Root->GetAttachParentActor() == nullptr); TestTrue(TEXT("Child: attach component"), Child->GetRootComponent()->GetAttachParent() == Root->GetRootComponent()); TestTrue(TEXT("Child: attach actor"), Child->GetAttachParentActor() == Root); })
178 Возвращает true
```

<a id="sym-884185"></a>

## UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest::__anon4f7ce1d80802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 155 · function

```
UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest::__anon4f7ce1d80802(UWorld* World)
```

Лямбда AST · строки 155–160

```
154 Захват лямбды — [&]
156 Записывает в Root значение ASnapshotTestActor::Spawn(World, "Root")
157 Записывает в Child значение ASnapshotTestActor::Spawn(World, "Child")
159 Вызывает Child->AttachToActor(Root, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-884186"></a>

## UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest::__anon4f7ce1d80902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 163 · function

```
UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest::__anon4f7ce1d80902(UWorld* World)
```

Лямбда AST · строки 163–166

```
162 Захват лямбды — [&]
164 Вызывает Child->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
165 Вызывает Root->AttachToActor(Child, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-884187"></a>

## UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest::__anon4f7ce1d80a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 170 · function

```
UE::LevelSnapshots::Private::Tests::FUpdateAttachChildrenInfiniteLoop::RunTest::__anon4f7ce1d80a02()
```

Лямбда AST · строки 170–176

```
169 Захват лямбды — [&]
171 Вызывает TestTrue(TEXT("Root: attach component"), Root->GetRootComponent()->GetAttachParent() == nullptr)
172 Вызывает TestTrue(TEXT("Root: attach actor"), Root->GetAttachParentActor() == nullptr)
174 Вызывает TestTrue(TEXT("Child: attach component"), Child->GetRootComponent()->GetAttachParent() == Root->GetRootComponent())
175 Вызывает TestTrue(TEXT("Child: attach actor"), Child->GetAttachParentActor() == Root)
```

<a id="sym-884188"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 185 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest(const FString & Parameters)
```

AST · строки 185–211

```
187 Объявляет — AActor* Actor = nullptr;
188 Объявляет — USceneComponent* InstancedComponent = nullptr;
190 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = World->SpawnActor<AActor>(); InstancedComponent = NewObject<USceneComponent>(Actor, USceneComponent::StaticClass(), "InstancedComponent"); Actor->AddInstanceComponent(InstancedComponent); Actor->SetRootComponent(InstancedComponent); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { InstancedComponent->DestroyComponent(); }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("RootComponent"), Actor->GetRootComponent() != nullptr && Actor->GetRootComponent()->GetFName().IsEqual("InstancedComponent")); })
210 Возвращает true
```

<a id="sym-884189"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest::__anon4f7ce1d80b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 192 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest::__anon4f7ce1d80b02(UWorld* World)
```

Лямбда AST · строки 192–198

```
191 Захват лямбды — [&]
193 Записывает в Actor значение World->SpawnActor<AActor>()
195 Записывает в InstancedComponent значение NewObject<USceneComponent>(Actor, USceneComponent::StaticClass(), "InstancedComponent")
196 Вызывает Actor->AddInstanceComponent(InstancedComponent)
197 Вызывает Actor->SetRootComponent(InstancedComponent)
```

<a id="sym-884190"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest::__anon4f7ce1d80c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 201 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest::__anon4f7ce1d80c02(UWorld* World)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [&]
202 Вызывает InstancedComponent->DestroyComponent()
```

<a id="sym-884191"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest::__anon4f7ce1d80d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 206 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreRootComponent::RunTest::__anon4f7ce1d80d02()
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&]
207 Вызывает TestTrue(TEXT("RootComponent"), Actor->GetRootComponent() != nullptr && Actor->GetRootComponent()->GetFName().IsEqual("InstancedComponent"))
```

<a id="sym-884192"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 217 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest(const FString & Parameters)
```

AST · строки 217–253

```
219 Объявляет — AActor* KeepActor = nullptr;
220 Объявляет — AActor* RemovedActor = nullptr;
221 Объявляет — const FString KeepActorLabel = TEXT("KeepActor");
222 Объявляет — const FString RemovedActorLabel = TEXT("RemovedActor");
224 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { KeepActor = World->SpawnActor<AActor>(); RemovedActor = World->SpawnActor<AActor>();; KeepActor->SetActorLabel(KeepActorLabel); RemovedActor->SetActorLabel(RemovedActorLabel); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { KeepActor->SetActorLabel(TEXT("NewName")); RemovedActor->Destroy(); }) .ApplySnapshot() .ModifyWorld([&](UWorld* World) { TestEqual(TEXT("Modified actor label is restored"), KeepActor->GetActorLabel(), KeepActorLabel); bool bRemovedActorHasCorrectLabel = false; for (TActorIterator<AActor> ActorIt(World); ActorIt && !bRemovedActorHasCorrectLabel; ++ActorIt) { bRemovedActorHasCorrectLabel = ActorIt->GetActorLabel() == RemovedActorLabel; } TestTrue(TEXT("Removed actor label is restored"), bRemovedActorHasCorrectLabel); })
252 Возвращает true
```

<a id="sym-884193"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest::__anon4f7ce1d80e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 226 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest::__anon4f7ce1d80e02(UWorld* World)
```

Лямбда AST · строки 226–232

```
225 Захват лямбды — [&]
227 Записывает в KeepActor значение World->SpawnActor<AActor>()
228 Записывает в RemovedActor значение World->SpawnActor<AActor>()
228 Операция — ;
230 Вызывает KeepActor->SetActorLabel(KeepActorLabel)
231 Вызывает RemovedActor->SetActorLabel(RemovedActorLabel)
```

<a id="sym-884194"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest::__anon4f7ce1d80f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 235 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest::__anon4f7ce1d80f02(UWorld* World)
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — [&]
236 Вызывает KeepActor->SetActorLabel(TEXT("NewName"))
237 Вызывает RemovedActor->Destroy()
```

<a id="sym-884195"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest::__anon4f7ce1d81002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 241 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreActorLabel::RunTest::__anon4f7ce1d81002(UWorld* World)
```

Лямбда AST · строки 241–250

```
240 Захват лямбды — [&]
242 Вызывает TestEqual(TEXT("Modified actor label is restored"), KeepActor->GetActorLabel(), KeepActorLabel)
244 Объявляет — bool bRemovedActorHasCorrectLabel = false;
245 Цикл — for (TActorIterator<AActor> ActorIt(World); ActorIt && !bRemovedActorHasCorrectLabel; ++ActorIt)
247   Записывает в bRemovedActorHasCorrectLabel значение ActorIt->GetActorLabel() == RemovedActorLabel
249 Вызывает TestTrue(TEXT("Removed actor label is restored"), bRemovedActorHasCorrectLabel)
```

<a id="sym-884196"></a>

## UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 258 · function

```
bool UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest(const FString & Parameters)
```

AST · строки 258–280

```
260 Объявляет — int32 NumActorsBeforeModify;
261 Вызывает FSnapshotTestRunner() .TakeSnapshot() .ModifyWorld([&](UWorld* World) { NumActorsBeforeModify = Algo::CountIf(World->PersistentLevel->Actors, [](AActor* Actor){ return Actor != nullptr; }); ASnapshotTestActor* NotDeletableActor = ASnapshotTestActor::Spawn(World); ASnapshotTestActor* NotUserManagedActor = ASnapshotTestActor::Spawn(World); NotDeletableActor->DeleteSelectedActorMode = ASnapshotTestActor::ECanDeleteMode::No; NotUserManagedActor->bIsUserManaged = false; }) .ApplySnapshot() .ModifyWorld([&](UWorld* World) { const int32 NumActorsAfterRestore = Algo::CountIf(World->PersistentLevel->Actors, [](AActor* Actor){ return Actor != nullptr; }); TestEqual(TEXT("CanDeleteSelectedActor & IsUserManaged"), NumActorsAfterRestore, NumActorsBeforeModify); })
279 Возвращает true
```

<a id="sym-884197"></a>

## UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 264 · function

```
UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81102(UWorld* World)
```

Лямбда AST · строки 264–271

```
263 Захват лямбды — [&]
265 Записывает в NumActorsBeforeModify значение Algo::CountIf(World->PersistentLevel->Actors, [](AActor* Actor){ return Actor != nullptr; })
267 Объявляет — ASnapshotTestActor* NotDeletableActor = ASnapshotTestActor::Spawn(World);
268 Объявляет — ASnapshotTestActor* NotUserManagedActor = ASnapshotTestActor::Spawn(World);
269 Записывает в NotDeletableActor->DeleteSelectedActorMode значение ASnapshotTestActor::ECanDeleteMode::No
270 Записывает в NotUserManagedActor->bIsUserManaged значение false
```

<a id="sym-884198"></a>

## UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81102::__anon4f7ce1d81202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 265 · function

```
UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81102::__anon4f7ce1d81202(AActor* Actor)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Возвращает Actor != nullptr
```

<a id="sym-884199"></a>

## UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 274 · function

```
UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81302(UWorld* World)
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [&]
275 Объявляет — const int32 NumActorsAfterRestore = Algo::CountIf(World->PersistentLevel->Actors, [](AActor* Actor){ return Actor != nullptr; });
276 Вызывает TestEqual(TEXT("CanDeleteSelectedActor & IsUserManaged"), NumActorsAfterRestore, NumActorsBeforeModify)
```

<a id="sym-884200"></a>

## UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81302::__anon4f7ce1d81402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 275 · function

```
UE::LevelSnapshots::Private::Tests::FUserManagedActors::RunTest::__anon4f7ce1d81302::__anon4f7ce1d81402(AActor* Actor)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — []
275 Возвращает Actor != nullptr
```

<a id="sym-884201"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 293 · function

```
bool UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest(const FString & Parameters)
```

AST · строки 293–344

```
295 Объявляет — ASnapshotTestActor* Actor = nullptr;
296 Объявляет — USubobject* Subobject1 = nullptr;
297 Объявляет — USubobject* Subobject2 = nullptr;
298 Объявляет — USubobject* Subobject3 = nullptr;
299 Объявляет — const FName SubobjectName1 = TEXT("Subobject1");
300 Объявляет — const FName SubobjectName2 = TEXT("Subobject2");
301 Объявляет — const FName SubobjectName3 = TEXT("Subobject3");
303 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World); Subobject1 = NewObject<USubobject>(Actor, SubobjectName1); Subobject2 = NewObject<USubobject>(Actor, SubobjectName2); Subobject3 = NewObject<USubobject>(Actor, SubobjectName3); Subobject1->IntProperty = 1; Subobject2->IntProperty = 2; Subobject3->IntProperty = 3; Actor->EditableInstancedSubobjectMap_OptionalSubobject.Add(SubobjectName1, Subobject1); Actor->EditableInstancedSubobjectMap_OptionalSubobject.Add(SubobjectName2, Subobject2); Actor->EditableInstancedSubobjectMap_OptionalSubobject.Add(SubobjectName3, Subobject3); }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobjectMap_OptionalSubobject.Remove(SubobjectName2); }) .ApplySnapshot() .ModifyWorld([&](UWorld* World) { const TObjectPtr<USubobject>* Restored1 = Actor->EditableInstancedSubobjectMap_OptionalSubobject.Find(SubobjectName1); const TObjectPtr<USubobject>* Restored2 = Actor->EditableInstancedSubobjectMap_OptionalSubobject.Find(SubobjectName2); const TObjectPtr<USubobject>* Restored3 = Actor->EditableInstancedSubobjectMap_OptionalSubobject.Find(SubobjectName3); if (!Restored1 || !Restored2 || !Restored3 || !*Restored1 || !*Restored2 || !*Restored3) { AddError(TEXT("Not all objects where restored")); } else { TestEqual(TEXT("1"), Restored1->Get()->IntProperty, 1); TestEqual(TEXT("2"), Restored2->Get()->IntProperty, 2); TestEqual(TEXT("3"), Restored3->Get()->IntProperty, 3); } })
343 Возвращает true
```

<a id="sym-884202"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest::__anon4f7ce1d81502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 305 · function

```
UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest::__anon4f7ce1d81502(UWorld* World)
```

Лямбда AST · строки 305–318

```
304 Захват лямбды — [&]
306 Записывает в Actor значение ASnapshotTestActor::Spawn(World)
307 Записывает в Subobject1 значение NewObject<USubobject>(Actor, SubobjectName1)
308 Записывает в Subobject2 значение NewObject<USubobject>(Actor, SubobjectName2)
309 Записывает в Subobject3 значение NewObject<USubobject>(Actor, SubobjectName3)
311 Записывает в Subobject1->IntProperty значение 1
312 Записывает в Subobject2->IntProperty значение 2
313 Записывает в Subobject3->IntProperty значение 3
315 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject.Add(SubobjectName1, Subobject1)
316 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject.Add(SubobjectName2, Subobject2)
317 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject.Add(SubobjectName3, Subobject3)
```

<a id="sym-884203"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest::__anon4f7ce1d81602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 321 · function

```
UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest::__anon4f7ce1d81602(UWorld* World)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [&]
322 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject.Remove(SubobjectName2)
```

<a id="sym-884204"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest::__anon4f7ce1d81702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/RegressionTests.cpp, строка 326 · function

```
UE::LevelSnapshots::Private::Tests::FInstancedSubobjectRemovedFromTMap::RunTest::__anon4f7ce1d81702(UWorld* World)
```

Лямбда AST · строки 326–341

```
325 Захват лямбды — [&]
327 Объявляет — const TObjectPtr<USubobject>* Restored1 = Actor->EditableInstancedSubobjectMap_OptionalSubobject.Find(SubobjectName1);
328 Объявляет — const TObjectPtr<USubobject>* Restored2 = Actor->EditableInstancedSubobjectMap_OptionalSubobject.Find(SubobjectName2);
329 Объявляет — const TObjectPtr<USubobject>* Restored3 = Actor->EditableInstancedSubobjectMap_OptionalSubobject.Find(SubobjectName3);
331 Если (!Restored1 || !Restored2 || !Restored3 || !*Restored1 || !*Restored2 || !*Restored3)
333   Вызывает AddError(TEXT("Not all objects where restored"))
335 Иначе
337   Вызывает TestEqual(TEXT("1"), Restored1->Get()->IntProperty, 1)
338   Вызывает TestEqual(TEXT("2"), Restored2->Get()->IntProperty, 2)
339   Вызывает TestEqual(TEXT("3"), Restored3->Get()->IntProperty, 3)
```

<a id="sym-884205"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 18 · function

```
bool UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest(const FString & Parameters)
```

AST · строки 18–461

```
20 Операция — struct Local { static void SubobjectsStay_RestoreAllChangedProperties(FAutomationTestBase& Test) { ASnapshotTestActor* Actor = nullptr; FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 1; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 2; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 3; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 4; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 5; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 6; }) .TakeSnapshot() .ModifyWorld([&](UWorld*) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 20; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 30; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 40; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 50; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 60; }) // Are only the expected properties in the selection set? .FilterProperties(Actor, [&](const FPropertySelectionMap& SelectionMap) { Test.TestEqual(TEXT("Selection map contains only actor and subobjects"), SelectionMap.GetKeyCount(), 7); const UE::LevelSnapshots::FRestorableObjectSelection ActorSelection = SelectionMap.GetObjectSelection(Actor); if (const FPropertySelection* ActorProperties = ActorSelection.GetPropertySelection()) { Test.TestEqual(TEXT("Only subobject properties are selected"), ActorProperties->GetSelectedProperties().Num(), 6); const FProperty* EditableInstancedSubobject = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject)); const FProperty* EditOnlySubobject = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobject_OptionalSubobject)); const FProperty* EditableInstancedSubobjectArray = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)); const FProperty* EditOnlySubobjectArray = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)); const FProperty* EditableInstancedSubobjectMap = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)); const FProperty* EditOnlySubobjectMap = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)); Test.TestTrue(TEXT("EditableInstancedSubobject property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobject)); Test.TestTrue(TEXT("EditOnlySubobject property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobject)); Test.TestTrue(TEXT("EditableInstancedSubobjectArray property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobjectArray)); Test.TestTrue(TEXT("EditOnlySubobjectArray property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobjectArray)); Test.TestTrue(TEXT("EditableInstancedSubobjectMap property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobjectMap)); Test.TestTrue(TEXT("EditOnlySubobjectMap property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobjectMap)); } else { Test.AddError(TEXT("Missing actor property selection")); } // Does every changed subobject show up with the changed property? const FProperty* IntProperty = USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)); const TArray<UE::LevelSnapshots::FRestorableObjectSelection> ChangedSubobjects = { SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobject_DefaultSubobject), SelectionMap.GetObjectSelection(Actor->EditOnlySubobject_OptionalSubobject), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectArray_OptionalSubobject[0]), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectMap_OptionalSubobject["First"]) }; for (const UE::LevelSnapshots::FRestorableObjectSelection& ObjectSelection : ChangedSubobjects) { if (const FPropertySelection* PropertySelection = ObjectSelection.GetPropertySelection()) { Test.TestTrue(TEXT("Contains int property"), PropertySelection->IsPropertySelected(nullptr, IntProperty)); Test.TestEqual(TEXT("No other properties selected"), PropertySelection->GetSelectedProperties().Num(), 1); } else { Test.AddError(TEXT("Missing subobject property selection")); } } // Special case for subobjects: for collections, unchanged subobjects must show up with an empty set (see SnapshotUtil::Object::ResolveObjectDependencyForEditorWorld) const TArray<UE::LevelSnapshots::FRestorableObjectSelection> UnchangedSubobjects = { SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectArray_OptionalSubobject[1]), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]) }; for (const UE::LevelSnapshots::FRestorableObjectSelection& ObjectSelection : UnchangedSubobjects) { if (const FPropertySelection* PropertySelection = ObjectSelection.GetPropertySelection()) { Test.TestTrue(TEXT("Unchanged subobject contains no properties"), PropertySelection->IsEmpty()); } } }) // Were the subobjects correctly restored? .ApplySnapshot() .RunTest([&]() { Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6); }); } static void SubobjectsStay_RestoreOnlyIntProperties(FAutomationTestBase& Test) { ASnapshotTestActor* Actor = nullptr; FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 1; Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty = 1.f; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 2; Actor->EditOnlySubobject_OptionalSubobject->FloatProperty = 2.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 3; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 3.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty = 3; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty = 3.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 4; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 4.f; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty = 4; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty = 4.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 5; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 5.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty = 5; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty = 5.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 6; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 6.f; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty = 6; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty = 6.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty = 10.f; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 20; Actor->EditOnlySubobject_OptionalSubobject->FloatProperty = 20.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 30; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 30.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty = 30; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty = 30.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 40; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 40.f; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty = 40; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty = 40.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 50; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 50.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty = 50; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty = 50.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 60; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 60.f; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty = 60; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty = 60.f; }) // Only restore IntProperty. Leave FloatProperty modified. .ApplySnapshot([&]() { FPropertySelectionMap SelectionMap; SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobject_DefaultSubobject, { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobject_OptionalSubobject, { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor, { { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobject_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)) } }); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[1]); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]); return SelectionMap; }) // Were only IntProperties restored? .RunTest([&]() { Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty, 10.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->FloatProperty, 20.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty, 30.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty, 30); Test.TestEqual(TEXT("Resolved: skipped float on unselected object FloatProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty, 30.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty, 40.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty, 40); Test.TestEqual(TEXT("Resolved: skipped float on unselected object FloatProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty, 40.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty, 50.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty, 50); Test.TestEqual(TEXT("Resolved: skipped float on unselected object on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty, 50.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty, 60.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty, 60); Test.TestEqual(TEXT("Resolved: skipped float on unselected object on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty, 60.f); }); } static void DestroySubobjects_RestoreAllProperties(FAutomationTestBase& Test) { ASnapshotTestActor* Actor = nullptr; UObject* EditableInstancedSubobject_Destroyed = nullptr; UObject* EditOnlySubobject_Destroyed = nullptr; UObject* EditableInstancedSubobjectArray_Destroyed = nullptr; UObject* EditOnlySubobjectArray_Destroyed = nullptr; UObject* EditableInstancedSubobjectMap_Destroyed = nullptr; UObject* EditOnlySubobjectMap_Destroyed = nullptr; FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 1; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 2; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 3; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 4; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 5; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 6; }) .TakeSnapshot() // "Destroy" subobjects but keep them allocated... .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 20; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 30; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 40; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 50; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 60; Actor->EditableInstancedSubobject_DefaultSubobject->MarkAsGarbage(); Actor->EditOnlySubobject_OptionalSubobject->MarkAsGarbage(); Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->MarkAsGarbage(); Actor->EditOnlySubobjectArray_OptionalSubobject[0]->MarkAsGarbage(); Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->MarkAsGarbage(); Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->MarkAsGarbage(); EditableInstancedSubobject_Destroyed = Actor->EditableInstancedSubobject_DefaultSubobject; EditOnlySubobject_Destroyed = Actor->EditOnlySubobject_OptionalSubobject; EditableInstancedSubobjectArray_Destroyed = Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]; EditOnlySubobjectArray_Destroyed = Actor->EditOnlySubobjectArray_OptionalSubobject[0]; EditableInstancedSubobjectMap_Destroyed = Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]; EditOnlySubobjectMap_Destroyed = Actor->EditOnlySubobjectMap_OptionalSubobject["First"]; Actor->EditableInstancedSubobject_DefaultSubobject = nullptr; Actor->EditOnlySubobject_OptionalSubobject = nullptr; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] = nullptr; Actor->EditOnlySubobjectArray_OptionalSubobject[0] = nullptr; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] = nullptr; Actor->EditOnlySubobjectMap_OptionalSubobject["First"] = nullptr; }) .ApplySnapshot() // .RunTest([&]() { const bool bRestoredAllObjects = Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditOnlySubobject_OptionalSubobject && Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] && Actor->EditOnlySubobjectArray_OptionalSubobject[0] && Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] && Actor->EditOnlySubobjectMap_OptionalSubobject["First"]; const bool bAllocatedNewInstances = EditableInstancedSubobject_Destroyed != Actor->EditableInstancedSubobject_DefaultSubobject && EditOnlySubobject_Destroyed != Actor->EditOnlySubobject_OptionalSubobject && EditableInstancedSubobjectArray_Destroyed && Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] && EditOnlySubobjectArray_Destroyed != Actor->EditOnlySubobjectArray_OptionalSubobject[0] && EditableInstancedSubobjectMap_Destroyed != Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] && EditOnlySubobjectMap_Destroyed != Actor->EditOnlySubobjectMap_OptionalSubobject["First"]; Test.TestTrue(TEXT("All nulled references were restored"), bRestoredAllObjects); Test.TestTrue(TEXT("Allocated new object instances"), bAllocatedNewInstances); if (!bRestoredAllObjects) { return; } Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6); }); } static void SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties(FAutomationTestBase& Test) { ASnapshotTestActor* Actor = nullptr; FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 1; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 2; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 3; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 4; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 10; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 20; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 30; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 40; Actor->EditableInstancedSubobjectArray_OptionalSubobject.Empty(); Actor->EditOnlySubobjectArray_OptionalSubobject.Empty(); Actor->EditableInstancedSubobjectMap_OptionalSubobject.Empty(); Actor->EditOnlySubobjectMap_OptionalSubobject.Empty(); }) .ApplySnapshot() .RunTest([&]() { const bool bRestoredAllContainers = Actor->EditableInstancedSubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditOnlySubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditableInstancedSubobjectMap_OptionalSubobject.Contains("First") && Actor->EditOnlySubobjectMap_OptionalSubobject.Contains("First"); Test.TestTrue(TEXT("All containers were restored (restore all)"), bRestoredAllContainers); if (!bRestoredAllContainers) { return; } Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 1); Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 2); Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 3); Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 4); }); } static void SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties(FAutomationTestBase& Test) { ASnapshotTestActor* Actor = nullptr; FPropertySelectionMap SelectionMap; FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->ObjectReference = Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 1; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 1.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 2; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 2.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 3; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 3.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 4; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 4.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 10; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 10.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 20; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 20.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 30; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 30.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 40; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 40.f; SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor, { { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)) } }); Actor->EditableInstancedSubobjectArray_OptionalSubobject.Empty(); Actor->EditOnlySubobjectArray_OptionalSubobject.Empty(); Actor->EditableInstancedSubobjectMap_OptionalSubobject.Empty(); Actor->EditOnlySubobjectMap_OptionalSubobject.Empty(); }) .ApplySnapshot([&]() { return SelectionMap; }) .RunTest([&]() { const bool bRestoredAllContainers = Actor->EditableInstancedSubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditOnlySubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditableInstancedSubobjectMap_OptionalSubobject.Contains("First") && Actor->EditOnlySubobjectMap_OptionalSubobject.Contains("First"); Test.TestTrue(TEXT("All containers were restored (restore only ints)"), bRestoredAllContainers); if (!bRestoredAllContainers) { return; } Test.TestTrue(TEXT("Resized container: ObjectReference == EditableInstancedSubobjectArray[0]"), Actor->ObjectReference == Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 1); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty, 10.f); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 2); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty, 20.f); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 3); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty, 30.f); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 4); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty, 40.f); }); } }
450 Вызывает Local::SubobjectsStay_RestoreAllChangedProperties(*this)
451 Вызывает Local::SubobjectsStay_RestoreOnlyIntProperties(*this)
454 Вызывает Local::DestroySubobjects_RestoreAllProperties(*this)
457 Вызывает Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties(*this)
458 Вызывает Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties(*this)
460 Возвращает true
```

<a id="sym-884206"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 22 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties(FAutomationTestBase & Test)
```

AST · строки 22–127

```
24 Объявляет — ASnapshotTestActor* Actor = nullptr;
25 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 1; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 2; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 3; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 4; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 5; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 6; }) .TakeSnapshot() .ModifyWorld([&](UWorld*) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 20; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 30; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 40; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 50; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 60; }) // Are only the expected properties in the selection set? .FilterProperties(Actor, [&](const FPropertySelectionMap& SelectionMap) { Test.TestEqual(TEXT("Selection map contains only actor and subobjects"), SelectionMap.GetKeyCount(), 7); const UE::LevelSnapshots::FRestorableObjectSelection ActorSelection = SelectionMap.GetObjectSelection(Actor); if (const FPropertySelection* ActorProperties = ActorSelection.GetPropertySelection()) { Test.TestEqual(TEXT("Only subobject properties are selected"), ActorProperties->GetSelectedProperties().Num(), 6); const FProperty* EditableInstancedSubobject = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject)); const FProperty* EditOnlySubobject = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobject_OptionalSubobject)); const FProperty* EditableInstancedSubobjectArray = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)); const FProperty* EditOnlySubobjectArray = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)); const FProperty* EditableInstancedSubobjectMap = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)); const FProperty* EditOnlySubobjectMap = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)); Test.TestTrue(TEXT("EditableInstancedSubobject property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobject)); Test.TestTrue(TEXT("EditOnlySubobject property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobject)); Test.TestTrue(TEXT("EditableInstancedSubobjectArray property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobjectArray)); Test.TestTrue(TEXT("EditOnlySubobjectArray property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobjectArray)); Test.TestTrue(TEXT("EditableInstancedSubobjectMap property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobjectMap)); Test.TestTrue(TEXT("EditOnlySubobjectMap property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobjectMap)); } else { Test.AddError(TEXT("Missing actor property selection")); } // Does every changed subobject show up with the changed property? const FProperty* IntProperty = USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)); const TArray<UE::LevelSnapshots::FRestorableObjectSelection> ChangedSubobjects = { SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobject_DefaultSubobject), SelectionMap.GetObjectSelection(Actor->EditOnlySubobject_OptionalSubobject), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectArray_OptionalSubobject[0]), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectMap_OptionalSubobject["First"]) }; for (const UE::LevelSnapshots::FRestorableObjectSelection& ObjectSelection : ChangedSubobjects) { if (const FPropertySelection* PropertySelection = ObjectSelection.GetPropertySelection()) { Test.TestTrue(TEXT("Contains int property"), PropertySelection->IsPropertySelected(nullptr, IntProperty)); Test.TestEqual(TEXT("No other properties selected"), PropertySelection->GetSelectedProperties().Num(), 1); } else { Test.AddError(TEXT("Missing subobject property selection")); } } // Special case for subobjects: for collections, unchanged subobjects must show up with an empty set (see SnapshotUtil::Object::ResolveObjectDependencyForEditorWorld) const TArray<UE::LevelSnapshots::FRestorableObjectSelection> UnchangedSubobjects = { SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectArray_OptionalSubobject[1]), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]) }; for (const UE::LevelSnapshots::FRestorableObjectSelection& ObjectSelection : UnchangedSubobjects) { if (const FPropertySelection* PropertySelection = ObjectSelection.GetPropertySelection()) { Test.TestTrue(TEXT("Unchanged subobject contains no properties"), PropertySelection->IsEmpty()); } } }) // Were the subobjects correctly restored? .ApplySnapshot() .RunTest([&]() { Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5); Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6); })
```

<a id="sym-884207"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 27 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80102(UWorld* World)
```

Лямбда AST · строки 27–37

```
26 Захват лямбды — [&]
28 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
29 Вызывает Actor->AllocateSubobjects()
31 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 1
32 Записывает в Actor->EditOnlySubobject_OptionalSubobject->IntProperty значение 2
33 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 3
34 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 4
35 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 5
36 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 6
```

<a id="sym-884208"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 40 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80202(UWorld*)
```

Лямбда AST · строки 40–47

```
39 Захват лямбды — [&]
41 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 10
42 Записывает в Actor->EditOnlySubobject_OptionalSubobject->IntProperty значение 20
43 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 30
44 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 40
45 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 50
46 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 60
```

<a id="sym-884209"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 51 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80302(const FPropertySelectionMap& SelectionMap)
```

Лямбда AST · строки 51–114

```
50 Захват лямбды — [&]
52 Вызывает Test.TestEqual(TEXT("Selection map contains only actor and subobjects"), SelectionMap.GetKeyCount(), 7)
53 Объявляет — const UE::LevelSnapshots::FRestorableObjectSelection ActorSelection = SelectionMap.GetObjectSelection(Actor);
54 Если (const FPropertySelection* ActorProperties = ActorSelection.GetPropertySelection())
56   Вызывает Test.TestEqual(TEXT("Only subobject properties are selected"), ActorProperties->GetSelectedProperties().Num(), 6)
58   Объявляет — const FProperty* EditableInstancedSubobject = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject));
59   Объявляет — const FProperty* EditOnlySubobject = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobject_OptionalSubobject));
60   Объявляет — const FProperty* EditableInstancedSubobjectArray = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject));
61   Объявляет — const FProperty* EditOnlySubobjectArray = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject));
62   Объявляет — const FProperty* EditableInstancedSubobjectMap = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject));
63   Объявляет — const FProperty* EditOnlySubobjectMap = ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject));
65   Вызывает Test.TestTrue(TEXT("EditableInstancedSubobject property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobject))
66   Вызывает Test.TestTrue(TEXT("EditOnlySubobject property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobject))
67   Вызывает Test.TestTrue(TEXT("EditableInstancedSubobjectArray property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobjectArray))
68   Вызывает Test.TestTrue(TEXT("EditOnlySubobjectArray property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobjectArray))
69   Вызывает Test.TestTrue(TEXT("EditableInstancedSubobjectMap property contained"), ActorProperties->IsPropertySelected(nullptr, EditableInstancedSubobjectMap))
70   Вызывает Test.TestTrue(TEXT("EditOnlySubobjectMap property contained"), ActorProperties->IsPropertySelected(nullptr, EditOnlySubobjectMap))
72 Иначе
74   Вызывает Test.AddError(TEXT("Missing actor property selection"))
78 Объявляет — const FProperty* IntProperty = USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty));
79 Объявляет — const TArray<UE::LevelSnapshots::FRestorableObjectSelection> ChangedSubobjects = { SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobject_DefaultSubobject), SelectionMap.GetObjectSelection(Actor->EditOnlySubobject_OptionalSubobject), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectArray_OptionalSubobject[0]), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectMap_OptionalSubobject["First"]) };
87 Перебор — for (const UE::LevelSnapshots::FRestorableObjectSelection& ObjectSelection : ChangedSubobjects)
89   Если (const FPropertySelection* PropertySelection = ObjectSelection.GetPropertySelection())
91     Вызывает Test.TestTrue(TEXT("Contains int property"), PropertySelection->IsPropertySelected(nullptr, IntProperty))
92     Вызывает Test.TestEqual(TEXT("No other properties selected"), PropertySelection->GetSelectedProperties().Num(), 1)
94   Иначе
96     Вызывает Test.AddError(TEXT("Missing subobject property selection"))
101 Объявляет — const TArray<UE::LevelSnapshots::FRestorableObjectSelection> UnchangedSubobjects = { SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectArray_OptionalSubobject[1]), SelectionMap.GetObjectSelection(Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]), SelectionMap.GetObjectSelection(Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]) };
107 Перебор — for (const UE::LevelSnapshots::FRestorableObjectSelection& ObjectSelection : UnchangedSubobjects)
109   Если (const FPropertySelection* PropertySelection = ObjectSelection.GetPropertySelection())
111     Вызывает Test.TestTrue(TEXT("Unchanged subobject contains no properties"), PropertySelection->IsEmpty())
```

<a id="sym-884210"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 119 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreAllChangedProperties::__anonfc3120d80402()
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [&]
120 Вызывает Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1)
121 Вызывает Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2)
122 Вызывает Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3)
123 Вызывает Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4)
124 Вызывает Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5)
125 Вызывает Test.TestEqual(TEXT("Resolved UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6)
```

<a id="sym-884211"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 129 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties(FAutomationTestBase & Test)
```

AST · строки 129–244

```
131 Объявляет — ASnapshotTestActor* Actor = nullptr;
133 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 1; Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty = 1.f; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 2; Actor->EditOnlySubobject_OptionalSubobject->FloatProperty = 2.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 3; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 3.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty = 3; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty = 3.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 4; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 4.f; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty = 4; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty = 4.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 5; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 5.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty = 5; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty = 5.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 6; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 6.f; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty = 6; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty = 6.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty = 10.f; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 20; Actor->EditOnlySubobject_OptionalSubobject->FloatProperty = 20.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 30; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 30.f; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty = 30; Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty = 30.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 40; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 40.f; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty = 40; Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty = 40.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 50; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 50.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty = 50; Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty = 50.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 60; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 60.f; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty = 60; Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty = 60.f; }) // Only restore IntProperty. Leave FloatProperty modified. .ApplySnapshot([&]() { FPropertySelectionMap SelectionMap; SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobject_DefaultSubobject, { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobject_OptionalSubobject, { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor, { { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobject_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)) } }); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[1]); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]); SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]); return SelectionMap; }) // Were only IntProperties restored? .RunTest([&]() { Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty, 10.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->FloatProperty, 20.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty, 30.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty, 30); Test.TestEqual(TEXT("Resolved: skipped float on unselected object FloatProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty, 30.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty, 40.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty, 40); Test.TestEqual(TEXT("Resolved: skipped float on unselected object FloatProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty, 40.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty, 50.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty, 50); Test.TestEqual(TEXT("Resolved: skipped float on unselected object on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty, 50.f); Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6); Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty, 60.f); Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty, 60); Test.TestEqual(TEXT("Resolved: skipped float on unselected object on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty, 60.f); })
```

<a id="sym-884212"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 135 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80502(UWorld* World)
```

Лямбда AST · строки 135–159

```
134 Захват лямбды — [&]
136 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
137 Вызывает Actor->AllocateSubobjects()
139 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 1
140 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty значение 1.f
141 Записывает в Actor->EditOnlySubobject_OptionalSubobject->IntProperty значение 2
142 Записывает в Actor->EditOnlySubobject_OptionalSubobject->FloatProperty значение 2.f
143 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 3
144 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty значение 3.f
145 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty значение 3
146 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty значение 3.f
147 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 4
148 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty значение 4.f
149 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty значение 4
150 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty значение 4.f
151 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 5
152 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty значение 5.f
153 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty значение 5
154 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty значение 5.f
155 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 6
156 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty значение 6.f
157 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty значение 6
158 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty значение 6.f
```

<a id="sym-884213"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 162 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80602(UWorld* World)
```

Лямбда AST · строки 162–183

```
161 Захват лямбды — [&]
163 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 10
164 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty значение 10.f
165 Записывает в Actor->EditOnlySubobject_OptionalSubobject->IntProperty значение 20
166 Записывает в Actor->EditOnlySubobject_OptionalSubobject->FloatProperty значение 20.f
167 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 30
168 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty значение 30.f
169 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty значение 30
170 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty значение 30.f
171 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 40
172 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty значение 40.f
173 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty значение 40
174 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty значение 40.f
175 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 50
176 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty значение 50.f
177 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty значение 50
178 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty значение 50.f
179 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 60
180 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty значение 60.f
181 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty значение 60
182 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty значение 60.f
```

<a id="sym-884214"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 187 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80702()
```

Лямбда AST · строки 187–213

```
186 Захват лямбды — [&]
188 Объявляет — FPropertySelectionMap SelectionMap;
190 Вызывает SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobject_DefaultSubobject, { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
191 Вызывает SelectionMap.AddObjectProperties(Actor->EditOnlySubobject_OptionalSubobject, { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
192 Вызывает SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
193 Вызывает SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
194 Вызывает SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
195 Вызывает SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
196 Вызывает SelectionMap.AddObjectProperties(Actor, { { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobject_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)) } })
207 Вызывает SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[1])
208 Вызывает SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[1])
209 Вызывает SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"])
210 Вызывает SelectionMap.MarkSubobjectForRestoringReferencesButSkipProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["Second"])
212 Возвращает SelectionMap
```

<a id="sym-884215"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 217 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsStay_RestoreOnlyIntProperties::__anonfc3120d80802()
```

Лямбда AST · строки 217–243

```
216 Захват лямбды — [&]
218 Вызывает Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1)
219 Вызывает Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->FloatProperty, 10.f)
221 Вызывает Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2)
222 Вызывает Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->FloatProperty, 20.f)
224 Вызывает Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3)
225 Вызывает Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty, 30.f)
226 Вызывает Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->IntProperty, 30)
227 Вызывает Test.TestEqual(TEXT("Resolved: skipped float on unselected object FloatProperty on UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[1]->FloatProperty, 30.f)
229 Вызывает Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4)
230 Вызывает Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty, 40.f)
231 Вызывает Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[1]->IntProperty, 40)
232 Вызывает Test.TestEqual(TEXT("Resolved: skipped float on unselected object FloatProperty on UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[1]->FloatProperty, 40.f)
234 Вызывает Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5)
235 Вызывает Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty, 50.f)
236 Вызывает Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->IntProperty, 50)
237 Вызывает Test.TestEqual(TEXT("Resolved: skipped float on unselected object on UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["Second"]->FloatProperty, 50.f)
239 Вызывает Test.TestEqual(TEXT("Resolved: restored IntProperty on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6)
240 Вызывает Test.TestEqual(TEXT("Resolved: skipped FloatProperty on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty, 60.f)
241 Вызывает Test.TestEqual(TEXT("Resolved: skipped int on unselected object on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->IntProperty, 60)
242 Вызывает Test.TestEqual(TEXT("Resolved: skipped float on unselected object on UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["Second"]->FloatProperty, 60.f)
```

<a id="sym-884216"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 246 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties(FAutomationTestBase & Test)
```

AST · строки 246–323

```
248 Объявляет — ASnapshotTestActor* Actor = nullptr;
249 Объявляет — UObject* EditableInstancedSubobject_Destroyed = nullptr;
250 Объявляет — UObject* EditOnlySubobject_Destroyed = nullptr;
251 Объявляет — UObject* EditableInstancedSubobjectArray_Destroyed = nullptr;
252 Объявляет — UObject* EditOnlySubobjectArray_Destroyed = nullptr;
253 Объявляет — UObject* EditableInstancedSubobjectMap_Destroyed = nullptr;
254 Объявляет — UObject* EditOnlySubobjectMap_Destroyed = nullptr;
256 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 1; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 2; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 3; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 4; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 5; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 6; }) .TakeSnapshot() // "Destroy" subobjects but keep them allocated... .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditOnlySubobject_OptionalSubobject->IntProperty = 20; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 30; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 40; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 50; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 60; Actor->EditableInstancedSubobject_DefaultSubobject->MarkAsGarbage(); Actor->EditOnlySubobject_OptionalSubobject->MarkAsGarbage(); Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->MarkAsGarbage(); Actor->EditOnlySubobjectArray_OptionalSubobject[0]->MarkAsGarbage(); Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->MarkAsGarbage(); Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->MarkAsGarbage(); EditableInstancedSubobject_Destroyed = Actor->EditableInstancedSubobject_DefaultSubobject; EditOnlySubobject_Destroyed = Actor->EditOnlySubobject_OptionalSubobject; EditableInstancedSubobjectArray_Destroyed = Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]; EditOnlySubobjectArray_Destroyed = Actor->EditOnlySubobjectArray_OptionalSubobject[0]; EditableInstancedSubobjectMap_Destroyed = Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]; EditOnlySubobjectMap_Destroyed = Actor->EditOnlySubobjectMap_OptionalSubobject["First"]; Actor->EditableInstancedSubobject_DefaultSubobject = nullptr; Actor->EditOnlySubobject_OptionalSubobject = nullptr; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] = nullptr; Actor->EditOnlySubobjectArray_OptionalSubobject[0] = nullptr; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] = nullptr; Actor->EditOnlySubobjectMap_OptionalSubobject["First"] = nullptr; }) .ApplySnapshot() // .RunTest([&]() { const bool bRestoredAllObjects = Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditOnlySubobject_OptionalSubobject && Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] && Actor->EditOnlySubobjectArray_OptionalSubobject[0] && Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] && Actor->EditOnlySubobjectMap_OptionalSubobject["First"]; const bool bAllocatedNewInstances = EditableInstancedSubobject_Destroyed != Actor->EditableInstancedSubobject_DefaultSubobject && EditOnlySubobject_Destroyed != Actor->EditOnlySubobject_OptionalSubobject && EditableInstancedSubobjectArray_Destroyed && Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] && EditOnlySubobjectArray_Destroyed != Actor->EditOnlySubobjectArray_OptionalSubobject[0] && EditableInstancedSubobjectMap_Destroyed != Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] && EditOnlySubobjectMap_Destroyed != Actor->EditOnlySubobjectMap_OptionalSubobject["First"]; Test.TestTrue(TEXT("All nulled references were restored"), bRestoredAllObjects); Test.TestTrue(TEXT("Allocated new object instances"), bAllocatedNewInstances); if (!bRestoredAllObjects) { return; } Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5); Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6); })
```

<a id="sym-884217"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties::__anonfc3120d80902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 258 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties::__anonfc3120d80902(UWorld* World)
```

Лямбда AST · строки 258–268

```
257 Захват лямбды — [&]
259 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
260 Вызывает Actor->AllocateSubobjects()
262 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 1
263 Записывает в Actor->EditOnlySubobject_OptionalSubobject->IntProperty значение 2
264 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 3
265 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 4
266 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 5
267 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 6
```

<a id="sym-884218"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties::__anonfc3120d80a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 273 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties::__anonfc3120d80a02(UWorld* World)
```

Лямбда AST · строки 273–301

```
272 Захват лямбды — [&]
274 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 10
275 Записывает в Actor->EditOnlySubobject_OptionalSubobject->IntProperty значение 20
276 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 30
277 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 40
278 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 50
279 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 60
281 Вызывает Actor->EditableInstancedSubobject_DefaultSubobject->MarkAsGarbage()
282 Вызывает Actor->EditOnlySubobject_OptionalSubobject->MarkAsGarbage()
283 Вызывает Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->MarkAsGarbage()
284 Вызывает Actor->EditOnlySubobjectArray_OptionalSubobject[0]->MarkAsGarbage()
285 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->MarkAsGarbage()
286 Вызывает Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->MarkAsGarbage()
288 Записывает в EditableInstancedSubobject_Destroyed значение Actor->EditableInstancedSubobject_DefaultSubobject
289 Записывает в EditOnlySubobject_Destroyed значение Actor->EditOnlySubobject_OptionalSubobject
290 Записывает в EditableInstancedSubobjectArray_Destroyed значение Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]
291 Записывает в EditOnlySubobjectArray_Destroyed значение Actor->EditOnlySubobjectArray_OptionalSubobject[0]
292 Записывает в EditableInstancedSubobjectMap_Destroyed значение Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]
293 Записывает в EditOnlySubobjectMap_Destroyed значение Actor->EditOnlySubobjectMap_OptionalSubobject["First"]
295 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject значение nullptr
296 Записывает в Actor->EditOnlySubobject_OptionalSubobject значение nullptr
297 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] значение nullptr
298 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0] значение nullptr
299 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] значение nullptr
300 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"] значение nullptr
```

<a id="sym-884219"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties::__anonfc3120d80b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 306 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::DestroySubobjects_RestoreAllProperties::__anonfc3120d80b02()
```

Лямбда AST · строки 306–322

```
305 Захват лямбды — [&]
307 Объявляет — const bool bRestoredAllObjects = Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditOnlySubobject_OptionalSubobject && Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] && Actor->EditOnlySubobjectArray_OptionalSubobject[0] && Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] && Actor->EditOnlySubobjectMap_OptionalSubobject["First"];
308 Объявляет — const bool bAllocatedNewInstances = EditableInstancedSubobject_Destroyed != Actor->EditableInstancedSubobject_DefaultSubobject && EditOnlySubobject_Destroyed != Actor->EditOnlySubobject_OptionalSubobject && EditableInstancedSubobjectArray_Destroyed && Actor->EditableInstancedSubobjectArray_OptionalSubobject[0] && EditOnlySubobjectArray_Destroyed != Actor->EditOnlySubobjectArray_OptionalSubobject[0] && EditableInstancedSubobjectMap_Destroyed != Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"] && EditOnlySubobjectMap_Destroyed != Actor->EditOnlySubobjectMap_OptionalSubobject["First"];
309 Вызывает Test.TestTrue(TEXT("All nulled references were restored"), bRestoredAllObjects)
310 Вызывает Test.TestTrue(TEXT("Allocated new object instances"), bAllocatedNewInstances)
311 Если (!bRestoredAllObjects)
313   Завершает вызов без значения
316 Вызывает Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) UObject*"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1)
317 Вызывает Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) UObject*"), Actor->EditOnlySubobject_OptionalSubobject->IntProperty, 2)
318 Вызывает Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 3)
319 Вызывает Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 4)
320 Вызывает Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 5)
321 Вызывает Test.TestEqual(TEXT("Recreated UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 6)
```

<a id="sym-884220"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 325 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties(FAutomationTestBase & Test)
```

AST · строки 325–368

```
327 Объявляет — ASnapshotTestActor* Actor = nullptr;
329 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 1; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 2; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 3; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 4; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 10; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 20; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 30; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 40; Actor->EditableInstancedSubobjectArray_OptionalSubobject.Empty(); Actor->EditOnlySubobjectArray_OptionalSubobject.Empty(); Actor->EditableInstancedSubobjectMap_OptionalSubobject.Empty(); Actor->EditOnlySubobjectMap_OptionalSubobject.Empty(); }) .ApplySnapshot() .RunTest([&]() { const bool bRestoredAllContainers = Actor->EditableInstancedSubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditOnlySubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditableInstancedSubobjectMap_OptionalSubobject.Contains("First") && Actor->EditOnlySubobjectMap_OptionalSubobject.Contains("First"); Test.TestTrue(TEXT("All containers were restored (restore all)"), bRestoredAllContainers); if (!bRestoredAllContainers) { return; } Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 1); Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 2); Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 3); Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 4); })
```

<a id="sym-884221"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties::__anonfc3120d80c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 331 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties::__anonfc3120d80c02(UWorld* World)
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — [&]
332 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
333 Вызывает Actor->AllocateSubobjects()
335 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 1
336 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 2
337 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 3
338 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 4
```

<a id="sym-884222"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties::__anonfc3120d80d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 342 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties::__anonfc3120d80d02(UWorld* World)
```

Лямбда AST · строки 342–352

```
341 Захват лямбды — [&]
343 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 10
344 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 20
345 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 30
346 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 40
348 Вызывает Actor->EditableInstancedSubobjectArray_OptionalSubobject.Empty()
349 Вызывает Actor->EditOnlySubobjectArray_OptionalSubobject.Empty()
350 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject.Empty()
351 Вызывает Actor->EditOnlySubobjectMap_OptionalSubobject.Empty()
```

<a id="sym-884223"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties::__anonfc3120d80e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 355 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreAllChangedProperties::__anonfc3120d80e02()
```

Лямбда AST · строки 355–367

```
354 Захват лямбды — [&]
356 Объявляет — const bool bRestoredAllContainers = Actor->EditableInstancedSubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditOnlySubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditableInstancedSubobjectMap_OptionalSubobject.Contains("First") && Actor->EditOnlySubobjectMap_OptionalSubobject.Contains("First");
357 Вызывает Test.TestTrue(TEXT("All containers were restored (restore all)"), bRestoredAllContainers)
358 Если (!bRestoredAllContainers)
360   Завершает вызов без значения
363 Вызывает Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 1)
364 Вызывает Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 2)
365 Вызывает Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 3)
366 Вызывает Test.TestEqual(TEXT("Resized container UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 4)
```

<a id="sym-884224"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 370 · function

```
void UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties(FAutomationTestBase & Test)
```

AST · строки 370–445

```
372 Объявляет — ASnapshotTestActor* Actor = nullptr;
373 Объявляет — FPropertySelectionMap SelectionMap;
375 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->ObjectReference = Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 1; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 1.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 2; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 2.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 3; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 3.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 4; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 4.f; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty = 10; Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty = 10.f; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty = 20; Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty = 20.f; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty = 30; Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty = 30.f; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty = 40; Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty = 40.f; SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) }); SelectionMap.AddObjectProperties(Actor, { { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)) } }); Actor->EditableInstancedSubobjectArray_OptionalSubobject.Empty(); Actor->EditOnlySubobjectArray_OptionalSubobject.Empty(); Actor->EditableInstancedSubobjectMap_OptionalSubobject.Empty(); Actor->EditOnlySubobjectMap_OptionalSubobject.Empty(); }) .ApplySnapshot([&]() { return SelectionMap; }) .RunTest([&]() { const bool bRestoredAllContainers = Actor->EditableInstancedSubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditOnlySubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditableInstancedSubobjectMap_OptionalSubobject.Contains("First") && Actor->EditOnlySubobjectMap_OptionalSubobject.Contains("First"); Test.TestTrue(TEXT("All containers were restored (restore only ints)"), bRestoredAllContainers); if (!bRestoredAllContainers) { return; } Test.TestTrue(TEXT("Resized container: ObjectReference == EditableInstancedSubobjectArray[0]"), Actor->ObjectReference == Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 1); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty, 10.f); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 2); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty, 20.f); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 3); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty, 30.f); Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 4); Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty, 40.f); })
```

<a id="sym-884225"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d80f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 377 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d80f02(UWorld* World)
```

Лямбда AST · строки 377–390

```
376 Захват лямбды — [&]
378 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
379 Вызывает Actor->AllocateSubobjects()
381 Записывает в Actor->ObjectReference значение Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]
382 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 1
383 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty значение 1.f
384 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 2
385 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty значение 2.f
386 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 3
387 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty значение 3.f
388 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 4
389 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty значение 4.f
```

<a id="sym-884226"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d81002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 393 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d81002(UWorld* World)
```

Лямбда AST · строки 393–421

```
392 Захват лямбды — [&]
394 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 10
395 Записывает в Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty значение 10.f
396 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty значение 20
397 Записывает в Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty значение 20.f
398 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty значение 30
399 Записывает в Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty значение 30.f
400 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty значение 40
401 Записывает в Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty значение 40.f
403 Вызывает SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
404 Вызывает SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectArray_OptionalSubobject[0], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
405 Вызывает SelectionMap.AddObjectProperties(Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
406 Вызывает SelectionMap.AddObjectProperties(Actor->EditOnlySubobjectMap_OptionalSubobject["First"], { USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, IntProperty)) })
407 Вызывает SelectionMap.AddObjectProperties(Actor, { { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectArray_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobjectMap_OptionalSubobject)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditOnlySubobjectMap_OptionalSubobject)) } })
417 Вызывает Actor->EditableInstancedSubobjectArray_OptionalSubobject.Empty()
418 Вызывает Actor->EditOnlySubobjectArray_OptionalSubobject.Empty()
419 Вызывает Actor->EditableInstancedSubobjectMap_OptionalSubobject.Empty()
420 Вызывает Actor->EditOnlySubobjectMap_OptionalSubobject.Empty()
```

<a id="sym-884227"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d81102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 423 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d81102()
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&]
424 Возвращает SelectionMap
```

<a id="sym-884228"></a>

## UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d81202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 427 · function

```
UE::LevelSnapshots::Private::Tests::FRestoreSubobjectProperties::RunTest::Local::SubobjectsUnreferencedButRemainAlive_RestoreOnlyIntProperties::__anonfc3120d81202()
```

Лямбда AST · строки 427–444

```
426 Захват лямбды — [&]
428 Объявляет — const bool bRestoredAllContainers = Actor->EditableInstancedSubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditOnlySubobjectArray_OptionalSubobject.Num() == 2 && Actor->EditableInstancedSubobjectMap_OptionalSubobject.Contains("First") && Actor->EditOnlySubobjectMap_OptionalSubobject.Contains("First");
429 Вызывает Test.TestTrue(TEXT("All containers were restored (restore only ints)"), bRestoredAllContainers)
430 Если (!bRestoredAllContainers)
432   Завершает вызов без значения
435 Вызывает Test.TestTrue(TEXT("Resized container: ObjectReference == EditableInstancedSubobjectArray[0]"), Actor->ObjectReference == Actor->EditableInstancedSubobjectArray_OptionalSubobject[0])
436 Вызывает Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 1)
437 Вызывает Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere, Instanced) TArray<UObject*>"), Actor->EditableInstancedSubobjectArray_OptionalSubobject[0]->FloatProperty, 10.f)
438 Вызывает Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->IntProperty, 2)
439 Вызывает Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere) TArray<UObject*>"), Actor->EditOnlySubobjectArray_OptionalSubobject[0]->FloatProperty, 20.f)
440 Вызывает Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->IntProperty, 3)
441 Вызывает Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere, Instanced) TMap<FName,UObject*>"), Actor->EditableInstancedSubobjectMap_OptionalSubobject["First"]->FloatProperty, 30.f)
442 Вызывает Test.TestEqual(TEXT("Resized container: restored IntProperty UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->IntProperty, 4)
443 Вызывает Test.TestEqual(TEXT("Resized container: skipped FloatProperty UPROPERTY(EditAnywhere) TMap<FName,UObject*>"), Actor->EditOnlySubobjectMap_OptionalSubobject["First"]->FloatProperty, 40.f)
```

<a id="sym-884229"></a>

## UE::LevelSnapshots::Private::Tests::FDynamicMaterialInstanceDiffCorrectly::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 469 · function

```
bool UE::LevelSnapshots::Private::Tests::FDynamicMaterialInstanceDiffCorrectly::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–473

```
472 Возвращает true
```

<a id="sym-884230"></a>

## UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 479 · function

```
bool UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest(const FString & Parameters)
```

AST · строки 479–509

```
481 Объявляет — ASnapshotTestActor* Actor = nullptr;
482 Объявляет — USubobject* Subobject = nullptr;
484 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Subobject = Actor->EditableInstancedSubobject_DefaultSubobject; Subobject->IntProperty = 1; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 10; Actor->EditableInstancedSubobject_DefaultSubobject->MarkAsGarbage(); Actor->EditableInstancedSubobject_DefaultSubobject = nullptr; }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("Subobject reference is valid"), Actor->EditableInstancedSubobject_DefaultSubobject != nullptr); TestTrue(TEXT("New subobject was allocated"), Subobject != Actor->EditableInstancedSubobject_DefaultSubobject); TestEqual(TEXT("Subobject values restored correctly"), Actor->EditableInstancedSubobject_DefaultSubobject != nullptr && Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1); })
508 Возвращает true
```

<a id="sym-884231"></a>

## UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest::__anonfc3120d81302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 486 · function

```
UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest::__anonfc3120d81302(UWorld* World)
```

Лямбда AST · строки 486–492

```
485 Захват лямбды — [&]
487 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
488 Вызывает Actor->AllocateSubobjects()
490 Записывает в Subobject значение Actor->EditableInstancedSubobject_DefaultSubobject
491 Записывает в Subobject->IntProperty значение 1
```

<a id="sym-884232"></a>

## UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest::__anonfc3120d81402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 495 · function

```
UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest::__anonfc3120d81402(UWorld* World)
```

Лямбда AST · строки 495–499

```
494 Захват лямбды — [&]
496 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 10
497 Вызывает Actor->EditableInstancedSubobject_DefaultSubobject->MarkAsGarbage()
498 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject значение nullptr
```

<a id="sym-884233"></a>

## UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest::__anonfc3120d81502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 502 · function

```
UE::LevelSnapshots::Private::Tests::FPendingKillSubobjectIsReplacedWithNewInstance::RunTest::__anonfc3120d81502()
```

Лямбда AST · строки 502–506

```
501 Захват лямбды — [&]
503 Вызывает TestTrue(TEXT("Subobject reference is valid"), Actor->EditableInstancedSubobject_DefaultSubobject != nullptr)
504 Вызывает TestTrue(TEXT("New subobject was allocated"), Subobject != Actor->EditableInstancedSubobject_DefaultSubobject)
505 Вызывает TestEqual(TEXT("Subobject values restored correctly"), Actor->EditableInstancedSubobject_DefaultSubobject != nullptr && Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty, 1)
```

<a id="sym-884234"></a>

## UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 515 · function

```
bool UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest(const FString & Parameters)
```

AST · строки 515–552

```
517 Объявляет — ASnapshotTestActor* Actor = nullptr;
519 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { Actor = ASnapshotTestActor::Spawn(World, "TestActor"); Actor->AllocateSubobjects(); Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 21; Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild->IntProperty = 42; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty = 210; Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild->IntProperty = 420; Actor->EditableInstancedSubobject_DefaultSubobject->UneditableNestedChild = nullptr; Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild = nullptr; Actor->EditableInstancedSubobject_DefaultSubobject = nullptr;; }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("Root subobject recreated"), Actor->EditableInstancedSubobject_DefaultSubobject != nullptr); TestTrue(TEXT("Nested editable subobject recreated"), Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild); TestTrue(TEXT("Nested uneditable subobject not recreated"), Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditableInstancedSubobject_DefaultSubobject->UneditableNestedChild == nullptr); if (Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild) { TestTrue(TEXT("Root subobject values restored"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty == 21); TestTrue(TEXT("Root subobject values restored"), Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild->IntProperty == 42); } })
551 Возвращает true
```

<a id="sym-884235"></a>

## UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest::__anonfc3120d81602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 521 · function

```
UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest::__anonfc3120d81602(UWorld* World)
```

Лямбда AST · строки 521–527

```
520 Захват лямбды — [&]
522 Записывает в Actor значение ASnapshotTestActor::Spawn(World, "TestActor")
523 Вызывает Actor->AllocateSubobjects()
525 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 21
526 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild->IntProperty значение 42
```

<a id="sym-884236"></a>

## UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest::__anonfc3120d81702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 530 · function

```
UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest::__anonfc3120d81702(UWorld* World)
```

Лямбда AST · строки 530–537

```
529 Захват лямбды — [&]
531 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 210
532 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild->IntProperty значение 420
534 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->UneditableNestedChild значение nullptr
535 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild значение nullptr
536 Записывает в Actor->EditableInstancedSubobject_DefaultSubobject значение nullptr
536 Операция — ;
```

<a id="sym-884237"></a>

## UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest::__anonfc3120d81802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 540 · function

```
UE::LevelSnapshots::Private::Tests::FNestedSubobjectOuters::RunTest::__anonfc3120d81802()
```

Лямбда AST · строки 540–549

```
539 Захват лямбды — [&]
541 Вызывает TestTrue(TEXT("Root subobject recreated"), Actor->EditableInstancedSubobject_DefaultSubobject != nullptr)
542 Вызывает TestTrue(TEXT("Nested editable subobject recreated"), Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild)
543 Вызывает TestTrue(TEXT("Nested uneditable subobject not recreated"), Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditableInstancedSubobject_DefaultSubobject->UneditableNestedChild == nullptr)
544 Если (Actor->EditableInstancedSubobject_DefaultSubobject && Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild)
546   Вызывает TestTrue(TEXT("Root subobject values restored"), Actor->EditableInstancedSubobject_DefaultSubobject->IntProperty == 21)
547   Вызывает TestTrue(TEXT("Root subobject values restored"), Actor->EditableInstancedSubobject_DefaultSubobject->NestedChild->IntProperty == 42)
```

<a id="sym-884238"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 558 · function

```
bool UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest(const FString & Parameters)
```

AST · строки 558–623

```
560 Операция — struct Local { static void RunCircularSubobjectTest(FAutomationTestBase& Test, TFunction<void(UObject* Subobject)> SubobjectModifierFunction) { ASnapshotTestActor* ActorA = nullptr; ASnapshotTestActor* ActorB = nullptr; FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ActorA = ASnapshotTestActor::Spawn(World, "ActorA"); ActorA->AllocateSubobjects(); ActorB = ASnapshotTestActor::Spawn(World, "ActorB"); ActorB->AllocateSubobjects(); ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty = 21; ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty = 42; ActorA->ObjectReference = ActorB->EditableInstancedSubobject_DefaultSubobject; ActorB->ObjectReference = ActorA->EditableInstancedSubobject_DefaultSubobject; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty = 210; ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty = 420; SubobjectModifierFunction(ActorA->EditableInstancedSubobject_DefaultSubobject); SubobjectModifierFunction(ActorB->EditableInstancedSubobject_DefaultSubobject); SubobjectModifierFunction(ActorA->ObjectReference); SubobjectModifierFunction(ActorB->ObjectReference); ActorA->EditableInstancedSubobject_DefaultSubobject = nullptr; ActorB->EditableInstancedSubobject_DefaultSubobject = nullptr; ActorA->ObjectReference = nullptr; ActorB->ObjectReference = nullptr; }) .ApplySnapshot() .RunTest([&]() { const bool bInstancedPropertiesWereRestored = ActorA->EditableInstancedSubobject_DefaultSubobject && ActorB->EditableInstancedSubobject_DefaultSubobject; Test.TestTrue(TEXT("Subobject properties restored"), bInstancedPropertiesWereRestored); if (!bInstancedPropertiesWereRestored) { return; } Test.TestEqual(TEXT("ActorA restored"), ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty, 21); Test.TestEqual(TEXT("ActorB restored"), ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty, 42); Test.TestTrue(TEXT("ActorA points to ActorB's subobject"), ActorA->ObjectReference == ActorB->EditableInstancedSubobject_DefaultSubobject); Test.TestTrue(TEXT("ActorB points to ActorA's subobject"), ActorB->ObjectReference == ActorA->EditableInstancedSubobject_DefaultSubobject); }); } }
616 Вызывает Local::RunCircularSubobjectTest(*this, [](UObject* Subobject){})
617 Вызывает Local::RunCircularSubobjectTest(*this, [](UObject* Subobject) { Subobject->MarkAsGarbage(); })
622 Возвращает true
```

<a id="sym-884239"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 562 · function

```
void UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest(FAutomationTestBase & Test,TFunction<void (UObject * Subobject)> SubobjectModifierFunction)
```

AST · строки 562–613

```
564 Объявляет — ASnapshotTestActor* ActorA = nullptr;
565 Объявляет — ASnapshotTestActor* ActorB = nullptr;
567 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ActorA = ASnapshotTestActor::Spawn(World, "ActorA"); ActorA->AllocateSubobjects(); ActorB = ASnapshotTestActor::Spawn(World, "ActorB"); ActorB->AllocateSubobjects(); ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty = 21; ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty = 42; ActorA->ObjectReference = ActorB->EditableInstancedSubobject_DefaultSubobject; ActorB->ObjectReference = ActorA->EditableInstancedSubobject_DefaultSubobject; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty = 210; ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty = 420; SubobjectModifierFunction(ActorA->EditableInstancedSubobject_DefaultSubobject); SubobjectModifierFunction(ActorB->EditableInstancedSubobject_DefaultSubobject); SubobjectModifierFunction(ActorA->ObjectReference); SubobjectModifierFunction(ActorB->ObjectReference); ActorA->EditableInstancedSubobject_DefaultSubobject = nullptr; ActorB->EditableInstancedSubobject_DefaultSubobject = nullptr; ActorA->ObjectReference = nullptr; ActorB->ObjectReference = nullptr; }) .ApplySnapshot() .RunTest([&]() { const bool bInstancedPropertiesWereRestored = ActorA->EditableInstancedSubobject_DefaultSubobject && ActorB->EditableInstancedSubobject_DefaultSubobject; Test.TestTrue(TEXT("Subobject properties restored"), bInstancedPropertiesWereRestored); if (!bInstancedPropertiesWereRestored) { return; } Test.TestEqual(TEXT("ActorA restored"), ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty, 21); Test.TestEqual(TEXT("ActorB restored"), ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty, 42); Test.TestTrue(TEXT("ActorA points to ActorB's subobject"), ActorA->ObjectReference == ActorB->EditableInstancedSubobject_DefaultSubobject); Test.TestTrue(TEXT("ActorB points to ActorA's subobject"), ActorB->ObjectReference == ActorA->EditableInstancedSubobject_DefaultSubobject); })
```

<a id="sym-884240"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest::__anonfc3120d81902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 569 · function

```
UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest::__anonfc3120d81902(UWorld* World)
```

Лямбда AST · строки 569–580

```
568 Захват лямбды — [&]
570 Записывает в ActorA значение ASnapshotTestActor::Spawn(World, "ActorA")
571 Вызывает ActorA->AllocateSubobjects()
572 Записывает в ActorB значение ASnapshotTestActor::Spawn(World, "ActorB")
573 Вызывает ActorB->AllocateSubobjects()
575 Записывает в ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 21
576 Записывает в ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 42
578 Записывает в ActorA->ObjectReference значение ActorB->EditableInstancedSubobject_DefaultSubobject
579 Записывает в ActorB->ObjectReference значение ActorA->EditableInstancedSubobject_DefaultSubobject
```

<a id="sym-884241"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest::__anonfc3120d81a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 583 · function

```
UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest::__anonfc3120d81a02(UWorld* World)
```

Лямбда AST · строки 583–596

```
582 Захват лямбды — [&]
584 Записывает в ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 210
585 Записывает в ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 420
587 Вызывает SubobjectModifierFunction(ActorA->EditableInstancedSubobject_DefaultSubobject)
588 Вызывает SubobjectModifierFunction(ActorB->EditableInstancedSubobject_DefaultSubobject)
589 Вызывает SubobjectModifierFunction(ActorA->ObjectReference)
590 Вызывает SubobjectModifierFunction(ActorB->ObjectReference)
592 Записывает в ActorA->EditableInstancedSubobject_DefaultSubobject значение nullptr
593 Записывает в ActorB->EditableInstancedSubobject_DefaultSubobject значение nullptr
594 Записывает в ActorA->ObjectReference значение nullptr
595 Записывает в ActorB->ObjectReference значение nullptr
```

<a id="sym-884242"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest::__anonfc3120d81b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 599 · function

```
UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::Local::RunCircularSubobjectTest::__anonfc3120d81b02()
```

Лямбда AST · строки 599–612

```
598 Захват лямбды — [&]
600 Объявляет — const bool bInstancedPropertiesWereRestored = ActorA->EditableInstancedSubobject_DefaultSubobject && ActorB->EditableInstancedSubobject_DefaultSubobject;
601 Вызывает Test.TestTrue(TEXT("Subobject properties restored"), bInstancedPropertiesWereRestored)
602 Если (!bInstancedPropertiesWereRestored)
604   Завершает вызов без значения
607 Вызывает Test.TestEqual(TEXT("ActorA restored"), ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty, 21)
608 Вызывает Test.TestEqual(TEXT("ActorB restored"), ActorB->EditableInstancedSubobject_DefaultSubobject->IntProperty, 42)
610 Вызывает Test.TestTrue(TEXT("ActorA points to ActorB's subobject"), ActorA->ObjectReference == ActorB->EditableInstancedSubobject_DefaultSubobject)
611 Вызывает Test.TestTrue(TEXT("ActorB points to ActorA's subobject"), ActorB->ObjectReference == ActorA->EditableInstancedSubobject_DefaultSubobject)
```

<a id="sym-884243"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::__anonfc3120d81c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 616 · function

```
UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::__anonfc3120d81c02(UObject* Subobject)
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — []
616 Пустое тело функции.
```

<a id="sym-884244"></a>

## UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::__anonfc3120d81d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 618 · function

```
UE::LevelSnapshots::Private::Tests::FCircularSubobjectDependency::RunTest::__anonfc3120d81d02(UObject* Subobject)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — []
619 Вызывает Subobject->MarkAsGarbage()
```

<a id="sym-884245"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 636 · function

```
bool UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest(const FString & Parameters)
```

AST · строки 636–689

```
638 Объявляет — ASnapshotTestActor* ActorA = nullptr;
639 Объявляет — ASnapshotTestActor* ActorB = nullptr;
642 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ActorA = ASnapshotTestActor::Spawn(World, "ActorA"); ActorB = ASnapshotTestActor::Spawn(World, "ActorB"); ActorA->ObjectReference = ActorB->TestComponent; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ActorA->ObjectReference = nullptr; World->DestroyActor(ActorB); }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("ObjectReference was restored"), ActorA->ObjectReference != nullptr && !ActorA->ObjectReference->IsIn(ActorA)); })
663 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ActorA = ASnapshotTestActor::Spawn(World, "ActorA"); ActorB = ASnapshotTestActor::Spawn(World, "ActorB"); ActorA->ObjectReference = ActorB->TestComponent; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { ActorA->ObjectReference = nullptr; World->DestroyActor(ActorB); }) .ApplySnapshot([]() { UConstantFilter* ContantFilter = NewObject<UConstantFilter>(); ContantFilter->IsDeletedActorValidResult = EFilterResult::Exclude; return ContantFilter; }) .RunTest([&]() { TestTrue(TEXT("ObjectReference was not set to dead component"), ActorA->ObjectReference == nullptr); })
688 Возвращает true
```

<a id="sym-884246"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d81e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 644 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d81e02(UWorld* World)
```

Лямбда AST · строки 644–649

```
643 Захват лямбды — [&]
645 Записывает в ActorA значение ASnapshotTestActor::Spawn(World, "ActorA")
646 Записывает в ActorB значение ASnapshotTestActor::Spawn(World, "ActorB")
648 Записывает в ActorA->ObjectReference значение ActorB->TestComponent
```

<a id="sym-884247"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d81f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 652 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d81f02(UWorld* World)
```

Лямбда AST · строки 652–655

```
651 Захват лямбды — [&]
653 Записывает в ActorA->ObjectReference значение nullptr
654 Вызывает World->DestroyActor(ActorB)
```

<a id="sym-884248"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 658 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82002()
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — [&]
659 Вызывает TestTrue(TEXT("ObjectReference was restored"), ActorA->ObjectReference != nullptr && !ActorA->ObjectReference->IsIn(ActorA))
```

<a id="sym-884249"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 665 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82102(UWorld* World)
```

Лямбда AST · строки 665–670

```
664 Захват лямбды — [&]
666 Записывает в ActorA значение ASnapshotTestActor::Spawn(World, "ActorA")
667 Записывает в ActorB значение ASnapshotTestActor::Spawn(World, "ActorB")
669 Записывает в ActorA->ObjectReference значение ActorB->TestComponent
```

<a id="sym-884250"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 673 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82202(UWorld* World)
```

Лямбда AST · строки 673–676

```
672 Захват лямбды — [&]
674 Записывает в ActorA->ObjectReference значение nullptr
675 Вызывает World->DestroyActor(ActorB)
```

<a id="sym-884251"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 678 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82302()
```

Лямбда AST · строки 678–682

```
677 Захват лямбды — []
679 Объявляет — UConstantFilter* ContantFilter = NewObject<UConstantFilter>();
680 Записывает в ContantFilter->IsDeletedActorValidResult значение EFilterResult::Exclude
681 Возвращает ContantFilter
```

<a id="sym-884252"></a>

## UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 684 · function

```
UE::LevelSnapshots::Private::Tests::FSkipDeadComponentReferences::RunTest::__anonfc3120d82402()
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [&]
685 Вызывает TestTrue(TEXT("ObjectReference was not set to dead component"), ActorA->ObjectReference == nullptr)
```

<a id="sym-884253"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 703 · function

```
bool UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 703–843

```
705 Операция — class FDisableSubobjectClassSupport : public ISnapshotRestorabilityOverrider { public: virtual ERestorabilityOverride IsComponentDesirableForCapture(const UActorComponent* Component) override { return Component->GetClass() != USnapshotTestComponent::StaticClass() ? ERestorabilityOverride::DoNotCare : ERestorabilityOverride::Disallow; } }
714 Объявляет — TSharedRef<FDisableSubobjectClassSupport> Support = MakeShared<FDisableSubobjectClassSupport>();
715 Вызывает ILevelSnapshotsModule::Get().RegisterRestorabilityOverrider(Support)
716 Вызывает ILevelSnapshotsModule::Get().AddSkippedSubobjectClasses({ USubobject::StaticClass() })
717 Операция — ON_SCOPE_EXIT { ILevelSnapshotsModule::Get().UnregisterRestorabilityOverrider(Support)
720 Вызывает ILevelSnapshotsModule::Get().RemoveSkippedSubobjectClasses({ USubobject::StaticClass() })
```

<a id="sym-884254"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::FDisableSubobjectClassSupport::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 708 · function

```
ERestorabilityOverride UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::FDisableSubobjectClassSupport::IsComponentDesirableForCapture(const UActorComponent * Component)
```

AST · строки 708–711

```
710 Возвращает Component->GetClass() != USnapshotTestComponent::StaticClass() ? ERestorabilityOverride::DoNotCare : ERestorabilityOverride::Disallow
```

<a id="sym-884255"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 728 · function

```
UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82502(UWorld* World)
```

Лямбда AST · строки 728–739

```
727 Захват лямбды — [&]
729 Записывает в ActorA значение ASnapshotTestActor::Spawn(World, "ActorA")
730 Вызывает ActorA->AllocateSubobjects()
731 Записывает в ActorB значение ASnapshotTestActor::Spawn(World, "ActorB")
732 Вызывает ActorB->AllocateSubobjects()
734 Записывает в ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 21
735 Записывает в ActorA->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 42
736 Записывает в ActorA->TestComponent->IntProperty значение 84
738 Вызывает ActorB->AddObjectReference(ActorB->EditOnlySubobject_OptionalSubobject, "MapKey")
```

<a id="sym-884256"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 742 · function

```
UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82602(UWorld* World)
```

Лямбда AST · строки 742–751

```
741 Захват лямбды — [&]
743 Записывает в ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty значение 210
744 Записывает в ActorA->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty значение 420
745 Записывает в ActorA->TestComponent->IntProperty значение 840
747 Вызывает ActorB->ClearObjectReferences()
748 Записывает в ActorB->EditableInstancedSubobject_DefaultSubobject значение nullptr
749 Записывает в ActorB->EditableInstancedSubobjectArray_OptionalSubobject[0] значение nullptr
750 Записывает в ActorB->TestComponent значение nullptr
```

<a id="sym-884257"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 754 · function

```
UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82702(const FPropertySelectionMap& PropertySelection)
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [&]
755 Вызывает TestEqual(TEXT("Actor A has no diffed properties"), PropertySelection.GetKeyCount(), 0)
```

<a id="sym-884258"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 762 · function

```
UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82802(const FPropertySelectionMap& PropertySelection)
```

Лямбда AST · строки 762–806

```
761 Захват лямбды — [&]
763 Вызывает TestEqual(TEXT("Actor B only has soft references as diffed properties"), PropertySelection.GetKeyCount(), 1)
765 Объявляет — const FPropertySelection* ActorSelection = PropertySelection.GetObjectSelection(ActorB).GetPropertySelection();
766 Если (!ActorSelection)
768   Вызывает AddError(TEXT("Missing property selection for ActorB"))
769   Завершает вызов без значения
773 Объявляет — TArray<FProperty*> SoftObjectProperties = { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftPath)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftPathArray)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftPathSet)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftPathMap)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftObjectPtr)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftObjectPtrArray)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftObjectPtrSet)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, SoftObjectPtrMap)), };
783 Перебор — for (FProperty* Property : SoftObjectProperties)
785   Вызывает TestTrue(TEXT("Soft object property"), ActorSelection->IsPropertySelected(nullptr, Property))
789 Объявляет — TArray<FProperty*> EmptySnapshotCollections = { ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, ObjectArray)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, ObjectSet)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, ObjectMap)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, WeakObjectPtrArray)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, WeakObjectPtrSet)), ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, WeakObjectPtrMap)), };
797 Перебор — for (FProperty* Property : EmptySnapshotCollections)
799   Вызывает TestTrue(TEXT("Empty snapshot collection"), ActorSelection->IsPropertySelected(nullptr, Property))
803 Объявляет — const int32 ExpectedNumProperties = SoftObjectProperties.Num() + 4 + EmptySnapshotCollections.Num();
804 Объявляет — const TArray<FLevelSnapshotPropertyChain>& SelectedProperties = ActorSelection->GetSelectedProperties();
805 Вызывает TestEqual(TEXT("ActorB only has soft object paths in selection set"), SelectedProperties.Num(), ExpectedNumProperties)
```

<a id="sym-884259"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 812 · function

```
UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82902(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 812–826

```
811 Захват лямбды — [&]
813 Объявляет — const TOptional<TNonNullPtr<AActor>> OptionalActorB_Snapshot = Snapshot->GetDeserializedActor(ActorB);
814 Если (!ensure(OptionalActorB_Snapshot))
816   Завершает вызов без значения
819 Объявляет — ASnapshotTestActor* ActorB_Snapshot = Cast<ASnapshotTestActor>(OptionalActorB_Snapshot->Get());
820 Вызывает TestTrue(TEXT("ObjectArray contains null"), ActorB_Snapshot->ObjectArray.Num() == 1 && ActorB_Snapshot->ObjectArray[0] == nullptr)
821 Вызывает TestTrue(TEXT("ObjectSet contains null"), ActorB_Snapshot->ObjectSet.Num() == 1 && *ActorB_Snapshot->ObjectSet.FindArbitraryElement() == nullptr)
822 Вызывает TestTrue(TEXT("ObjectMap contains null"), ActorB_Snapshot->ObjectMap.Num() == 1 && ActorB_Snapshot->ObjectMap.Find("MapKey") && ActorB_Snapshot->ObjectMap["MapKey"] == nullptr)
823 Вызывает TestTrue(TEXT("WeakObjectPtrArray contains null"), ActorB_Snapshot->WeakObjectPtrArray.Num() == 1 && ActorB_Snapshot->WeakObjectPtrArray[0] == nullptr)
824 Вызывает TestTrue(TEXT("WeakObjectPtrSet contains null"), ActorB_Snapshot->WeakObjectPtrSet.Num() == 1 && *ActorB_Snapshot->WeakObjectPtrSet.FindArbitraryElement() == nullptr)
825 Вызывает TestTrue(TEXT("WeakObjectPtrMap contains null"), ActorB_Snapshot->WeakObjectPtrMap.Num() == 1 && ActorB_Snapshot->WeakObjectPtrMap.Find("MapKey") && ActorB_Snapshot->WeakObjectPtrMap["MapKey"] == nullptr)
```

<a id="sym-884260"></a>

## UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 831 · function

```
UE::LevelSnapshots::Private::Tests::FSkippedSubobjectsDoNotDiff::RunTest::__anonfc3120d82a02()
```

Лямбда AST · строки 831–840

```
830 Захват лямбды — [&]
832 Вызывает TestEqual(TEXT("Simple reference property not restored"), ActorA->EditableInstancedSubobject_DefaultSubobject->IntProperty, 210)
833 Вызывает TestEqual(TEXT("Array reference property not restored"), ActorA->EditableInstancedSubobjectArray_OptionalSubobject[0]->IntProperty, 420)
834 Вызывает TestEqual(TEXT("Component reference property not restored"), ActorA->TestComponent->IntProperty, 840)
836 Вызывает TestTrue(TEXT("All object references stay null"), !ActorB->HasAnyValidHardObjectReference())
837 Вызывает TestTrue(TEXT("Simple reference property stays null"), ActorB->EditableInstancedSubobject_DefaultSubobject == nullptr)
838 Вызывает TestTrue(TEXT("Array reference property stays null"), ActorB->EditableInstancedSubobjectArray_OptionalSubobject[0] == nullptr)
839 Вызывает TestTrue(TEXT("Component reference property stays null"), ActorB->TestComponent == nullptr)
```

<a id="sym-884261"></a>

## UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 851 · function

```
bool UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest(const FString & Parameters)
```

AST · строки 851–935

```
853 Объявляет — ASnapshotTestActor* SwapElementOrder = nullptr;
854 Объявляет — ASnapshotTestActor* SwapElementWithNull = nullptr;
855 Объявляет — ASnapshotTestActor* ReplaceElementWithNull = nullptr;
857 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { FActorSpawnParameters SwapElementOrderParams; SwapElementOrder = ASnapshotTestActor::Spawn(World, "SwapElementOrder"); SwapElementWithNull = ASnapshotTestActor::Spawn(World, "SwapElementWithNull"); ReplaceElementWithNull = ASnapshotTestActor::Spawn(World, "ReplaceElementWithNull"); { USubobject* First = NewObject<USubobject>(SwapElementOrder, USubobject::StaticClass(), TEXT("First")); USubobject* Second = NewObject<USubobject>(SwapElementOrder, USubobject::StaticClass(), TEXT("Second")); First->IntProperty = 1; Second->IntProperty = 2; SwapElementOrder->ObjectArray.Add(First); SwapElementOrder->ObjectArray.Add(Second); SwapElementOrder->ObjectMap.Add("First", First); SwapElementOrder->ObjectMap.Add("Second", Second); } { USubobject* First = NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("First")); USubobject* Third = NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("Third")); First->IntProperty = 10; Third->IntProperty = 30; SwapElementWithNull->ObjectArray.Add(First); SwapElementWithNull->ObjectArray.Add(nullptr); SwapElementWithNull->ObjectArray.Add(Third); } { USubobject* First = NewObject<USubobject>(ReplaceElementWithNull, USubobject::StaticClass(), TEXT("First")); USubobject* Second = NewObject<USubobject>(ReplaceElementWithNull, USubobject::StaticClass(), TEXT("Second")); USubobject* Third = NewObject<USubobject>(ReplaceElementWithNull, USubobject::StaticClass(), TEXT("Third")); First->IntProperty = 100; Second->IntProperty = 200; Third->IntProperty = 300; ReplaceElementWithNull->ObjectArray.Add(First); ReplaceElementWithNull->ObjectArray.Add(Second); ReplaceElementWithNull->ObjectArray.Add(Third); } }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { SwapElementOrder->ObjectMap["Second"] = SwapElementOrder->ObjectArray[0]; SwapElementOrder->ObjectMap["First"] = SwapElementOrder->ObjectArray[1]; UObject* Temp = SwapElementOrder->ObjectArray[0]; SwapElementOrder->ObjectArray[0] = SwapElementOrder->ObjectArray[1]; SwapElementOrder->ObjectArray[1] = Temp; SwapElementWithNull->ObjectArray[1] = SwapElementWithNull->ObjectArray[0]; SwapElementWithNull->ObjectArray[0] = nullptr; ReplaceElementWithNull->ObjectArray[1] = nullptr; }) .ApplySnapshot() .RunTest([&]() { TestTrue(TEXT("SwapElementOrder[0]"), SwapElementOrder->ObjectArray[0]->GetName() == TEXT("First")); TestTrue(TEXT("SwapElementOrder[1]"), SwapElementOrder->ObjectArray[1]->GetName() == TEXT("Second")); TestTrue(TEXT("SwapElementOrder[First]"), SwapElementOrder->ObjectMap["First"]->GetName() == TEXT("First")); TestTrue(TEXT("SwapElementOrder[Second]"), SwapElementOrder->ObjectMap["Second"]->GetName() == TEXT("Second")); TestTrue(TEXT("SwapElementWithNull[0]"), SwapElementWithNull->ObjectArray[0] && SwapElementWithNull->ObjectArray[0]->GetName() == TEXT("First")); TestTrue(TEXT("SwapElementWithNull[1]"), SwapElementWithNull->ObjectArray[1] == nullptr); TestTrue(TEXT("SwapElementWithNull[2]"), SwapElementWithNull->ObjectArray[2] && SwapElementWithNull->ObjectArray[2]->GetName() == TEXT("Third")); TestTrue(TEXT("ReplaceElementWithNull[0]"), ReplaceElementWithNull->ObjectArray[0] && ReplaceElementWithNull->ObjectArray[0]->GetName() == TEXT("First")); TestTrue(TEXT("ReplaceElementWithNull[1]"), ReplaceElementWithNull->ObjectArray[1] && ReplaceElementWithNull->ObjectArray[1]->GetName() == TEXT("Second")); TestTrue(TEXT("ReplaceElementWithNull[2]"), ReplaceElementWithNull->ObjectArray[2] && ReplaceElementWithNull->ObjectArray[2]->GetName() == TEXT("Third")); })
934 Возвращает true
```

<a id="sym-884262"></a>

## UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest::__anonfc3120d82b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 859 · function

```
UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest::__anonfc3120d82b02(UWorld* World)
```

Лямбда AST · строки 859–902

```
858 Захват лямбды — [&]
860 Объявляет — FActorSpawnParameters SwapElementOrderParams;
863 Записывает в SwapElementOrder значение ASnapshotTestActor::Spawn(World, "SwapElementOrder")
864 Записывает в SwapElementWithNull значение ASnapshotTestActor::Spawn(World, "SwapElementWithNull")
865 Записывает в ReplaceElementWithNull значение ASnapshotTestActor::Spawn(World, "ReplaceElementWithNull")
868 Объявляет — USubobject* First = NewObject<USubobject>(SwapElementOrder, USubobject::StaticClass(), TEXT("First"));
869 Объявляет — USubobject* Second = NewObject<USubobject>(SwapElementOrder, USubobject::StaticClass(), TEXT("Second"));
870 Записывает в First->IntProperty значение 1
871 Записывает в Second->IntProperty значение 2
873 Вызывает SwapElementOrder->ObjectArray.Add(First)
874 Вызывает SwapElementOrder->ObjectArray.Add(Second)
875 Вызывает SwapElementOrder->ObjectMap.Add("First", First)
876 Вызывает SwapElementOrder->ObjectMap.Add("Second", Second)
880 Объявляет — USubobject* First = NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("First"));
881 Объявляет — USubobject* Third = NewObject<USubobject>(SwapElementWithNull, USubobject::StaticClass(), TEXT("Third"));
882 Записывает в First->IntProperty значение 10
883 Записывает в Third->IntProperty значение 30
885 Вызывает SwapElementWithNull->ObjectArray.Add(First)
886 Вызывает SwapElementWithNull->ObjectArray.Add(nullptr)
887 Вызывает SwapElementWithNull->ObjectArray.Add(Third)
891 Объявляет — USubobject* First = NewObject<USubobject>(ReplaceElementWithNull, USubobject::StaticClass(), TEXT("First"));
892 Объявляет — USubobject* Second = NewObject<USubobject>(ReplaceElementWithNull, USubobject::StaticClass(), TEXT("Second"));
893 Объявляет — USubobject* Third = NewObject<USubobject>(ReplaceElementWithNull, USubobject::StaticClass(), TEXT("Third"));
894 Записывает в First->IntProperty значение 100
895 Записывает в Second->IntProperty значение 200
896 Записывает в Third->IntProperty значение 300
898 Вызывает ReplaceElementWithNull->ObjectArray.Add(First)
899 Вызывает ReplaceElementWithNull->ObjectArray.Add(Second)
900 Вызывает ReplaceElementWithNull->ObjectArray.Add(Third)
```

<a id="sym-884263"></a>

## UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest::__anonfc3120d82c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 905 · function

```
UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest::__anonfc3120d82c02(UWorld* World)
```

Лямбда AST · строки 905–916

```
904 Захват лямбды — [&]
906 Записывает в SwapElementOrder->ObjectMap["Second"] значение SwapElementOrder->ObjectArray[0]
907 Записывает в SwapElementOrder->ObjectMap["First"] значение SwapElementOrder->ObjectArray[1]
908 Объявляет — UObject* Temp = SwapElementOrder->ObjectArray[0];
909 Записывает в SwapElementOrder->ObjectArray[0] значение SwapElementOrder->ObjectArray[1]
910 Записывает в SwapElementOrder->ObjectArray[1] значение Temp
912 Записывает в SwapElementWithNull->ObjectArray[1] значение SwapElementWithNull->ObjectArray[0]
913 Записывает в SwapElementWithNull->ObjectArray[0] значение nullptr
915 Записывает в ReplaceElementWithNull->ObjectArray[1] значение nullptr
```

<a id="sym-884264"></a>

## UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest::__anonfc3120d82d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 919 · function

```
UE::LevelSnapshots::Private::Tests::FReorderSubobjectCollections::RunTest::__anonfc3120d82d02()
```

Лямбда AST · строки 919–932

```
918 Захват лямбды — [&]
920 Вызывает TestTrue(TEXT("SwapElementOrder[0]"), SwapElementOrder->ObjectArray[0]->GetName() == TEXT("First"))
921 Вызывает TestTrue(TEXT("SwapElementOrder[1]"), SwapElementOrder->ObjectArray[1]->GetName() == TEXT("Second"))
922 Вызывает TestTrue(TEXT("SwapElementOrder[First]"), SwapElementOrder->ObjectMap["First"]->GetName() == TEXT("First"))
923 Вызывает TestTrue(TEXT("SwapElementOrder[Second]"), SwapElementOrder->ObjectMap["Second"]->GetName() == TEXT("Second"))
925 Вызывает TestTrue(TEXT("SwapElementWithNull[0]"), SwapElementWithNull->ObjectArray[0] && SwapElementWithNull->ObjectArray[0]->GetName() == TEXT("First"))
926 Вызывает TestTrue(TEXT("SwapElementWithNull[1]"), SwapElementWithNull->ObjectArray[1] == nullptr)
927 Вызывает TestTrue(TEXT("SwapElementWithNull[2]"), SwapElementWithNull->ObjectArray[2] && SwapElementWithNull->ObjectArray[2]->GetName() == TEXT("Third"))
929 Вызывает TestTrue(TEXT("ReplaceElementWithNull[0]"), ReplaceElementWithNull->ObjectArray[0] && ReplaceElementWithNull->ObjectArray[0]->GetName() == TEXT("First"))
930 Вызывает TestTrue(TEXT("ReplaceElementWithNull[1]"), ReplaceElementWithNull->ObjectArray[1] && ReplaceElementWithNull->ObjectArray[1]->GetName() == TEXT("Second"))
931 Вызывает TestTrue(TEXT("ReplaceElementWithNull[2]"), ReplaceElementWithNull->ObjectArray[2] && ReplaceElementWithNull->ObjectArray[2]->GetName() == TEXT("Third"))
```

<a id="sym-884265"></a>

## UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 941 · function

```
bool UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest(const FString & Parameters)
```

AST · строки 941–1043

```
943 Объявляет — ASnapshotTestActor* ReferenceExternalSubobjects = nullptr;
944 Объявляет — ASnapshotTestActor* ReferencedObject = nullptr;
946 Объявляет — USubobject* DestroyedReferencedSubobject = nullptr;
947 Объявляет — USubobject* DestroyedUnreferencedSubobject = nullptr;
949 Вызывает FSnapshotTestRunner() .ModifyWorld([&](UWorld* World) { ReferenceExternalSubobjects = ASnapshotTestActor::Spawn(World, "ReferenceExternalSubobjects"); ReferenceExternalSubobjects->AllocateSubobjects(); ReferencedObject = ASnapshotTestActor::Spawn(World, "ReferencedObject"); ReferencedObject->AllocateSubobjects(); DestroyedReferencedSubobject = NewObject<USubobject>(ReferencedObject, USubobject::StaticClass(), TEXT("DestroyedReferencedSubobject")); DestroyedReferencedSubobject->FloatProperty = 42.f; DestroyedUnreferencedSubobject = NewObject<USubobject>(ReferencedObject, USubobject::StaticClass(), TEXT("DestroyedUnreferencedSubobject")); DestroyedUnreferencedSubobject->FloatProperty = 21.f; ReferenceExternalSubobjects->ObjectArray.Add(ReferencedObject->EditableInstancedSubobject_DefaultSubobject); ReferenceExternalSubobjects->ObjectArray.Add(ReferencedObject->EditOnlySubobject_OptionalSubobject); ReferenceExternalSubobjects->ObjectArray.Add(DestroyedReferencedSubobject); ReferenceExternalSubobjects->ObjectArray.Add(DestroyedUnreferencedSubobject); ReferenceExternalSubobjects->ObjectSet.Add(ReferencedObject->EditableInstancedSubobject_DefaultSubobject); ReferenceExternalSubobjects->ObjectSet.Add(ReferencedObject->EditOnlySubobject_OptionalSubobject); ReferenceExternalSubobjects->ObjectMap.Add("EditableInstancedSubobject", ReferencedObject->EditableInstancedSubobject_DefaultSubobject); ReferenceExternalSubobjects->ObjectMap.Add("EditOnlySubobject", ReferencedObject->EditOnlySubobject_OptionalSubobject); ReferenceExternalSubobjects->ObjectMap.Add("DestroyedReferencedSubobject", DestroyedReferencedSubobject); ReferenceExternalSubobjects->ObjectMap.Add("DestroyedUnreferencedSubobject", DestroyedUnreferencedSubobject); ReferenceExternalSubobjects->TestComponent = ReferencedObject->TestComponent; ReferencedObject->ObjectReference = DestroyedReferencedSubobject; }) .TakeSnapshot() .ModifyWorld([&](UWorld* World) { DestroyedReferencedSubobject->MarkAsGarbage(); DestroyedUnreferencedSubobject->MarkAsGarbage(); ReferenceExternalSubobjects->ObjectArray.Empty(); ReferenceExternalSubobjects->ObjectSet.Empty(); ReferenceExternalSubobjects->ObjectMap.Empty(); ReferenceExternalSubobjects->TestComponent = ReferenceExternalSubobjects->FindComponentByClass<USnapshotTestComponent>(); }) .ApplySnapshot() .RunTest([&]() { if (ensure(ReferenceExternalSubobjects->ObjectArray.Num() == 4)) { const bool bIsDestroyedReferencedSubobjectValid = ReferenceExternalSubobjects->ObjectArray[2] && ReferenceExternalSubobjects->ObjectArray[2]->GetOuter() == ReferencedObject && ReferenceExternalSubobjects->ObjectArray[2]->GetName() == TEXT("DestroyedReferencedSubobject") && Cast<USubobject>(ReferenceExternalSubobjects->ObjectArray[2])->FloatProperty == 42.f; const bool bDestroyedUnreferencedSubobjectValid = ReferenceExternalSubobjects->ObjectArray[3] && ReferenceExternalSubobjects->ObjectArray[3]->GetOuter() == ReferencedObject && ReferenceExternalSubobjects->ObjectArray[3]->GetName() == TEXT("DestroyedUnreferencedSubobject") && Cast<USubobject>(ReferenceExternalSubobjects->ObjectArray[3])->FloatProperty == 21.f;; TestTrue(TEXT("Array: EditableInstancedSubobject"), ReferenceExternalSubobjects->ObjectArray[0] == ReferencedObject->EditableInstancedSubobject_DefaultSubobject); TestTrue(TEXT("Array: EditOnlySubobject"), ReferenceExternalSubobjects->ObjectArray[1] == ReferencedObject->EditOnlySubobject_OptionalSubobject); TestTrue(TEXT("Array: DestroyedReferencedSubobject"), bIsDestroyedReferencedSubobjectValid); TestTrue(TEXT("Array: DestroyedUnreferencedSubobject"), bDestroyedUnreferencedSubobjectValid); } if (ensure(ReferenceExternalSubobjects->ObjectSet.Num() == 2)) { TestTrue(TEXT("Set: EditableInstancedSubobject"), ReferenceExternalSubobjects->ObjectSet.Contains(ReferencedObject->EditableInstancedSubobject_DefaultSubobject)); TestTrue(TEXT("Set: EditOnlySubobject"), ReferenceExternalSubobjects->ObjectArray.Contains(ReferencedObject->EditOnlySubobject_OptionalSubobject)); } if (ensure(ReferenceExternalSubobjects->ObjectMap.Num() == 4)) { UObject* EditableInstancedSubobject = ReferenceExternalSubobjects->ObjectMap.Find("EditableInstancedSubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("EditableInstancedSubobject") : nullptr; UObject* EditOnlySubobject = ReferenceExternalSubobjects->ObjectMap.Find("EditOnlySubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("EditOnlySubobject") : nullptr; UObject* DestroyedReferencedSubobject = ReferenceExternalSubobjects->ObjectMap.Find("DestroyedReferencedSubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("DestroyedReferencedSubobject") : nullptr; UObject* DestroyedUnreferencedSubobject = ReferenceExternalSubobjects->ObjectMap.Find("DestroyedUnreferencedSubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("DestroyedUnreferencedSubobject") : nullptr; const bool bIsDestroyedReferencedSubobjectValid = DestroyedReferencedSubobject && DestroyedReferencedSubobject->GetOuter() == ReferencedObject && DestroyedReferencedSubobject->GetName() == TEXT("DestroyedReferencedSubobject") && Cast<USubobject>(DestroyedReferencedSubobject)->FloatProperty == 42.f; const bool bIsDestroyedUnreferencedSubobjectValid = DestroyedUnreferencedSubobject && DestroyedUnreferencedSubobject->GetOuter() == ReferencedObject && DestroyedUnreferencedSubobject->GetName() == TEXT("DestroyedUnreferencedSubobject") && Cast<USubobject>(DestroyedUnreferencedSubobject)->FloatProperty == 21.f; TestTrue(TEXT("Map: EditableInstancedSubobject"), EditableInstancedSubobject == ReferencedObject->EditableInstancedSubobject_DefaultSubobject); TestTrue(TEXT("Map: EditOnlySubobject"), EditOnlySubobject == ReferencedObject->EditOnlySubobject_OptionalSubobject); TestTrue(TEXT("Map: DestroyedReferencedSubobject"), bIsDestroyedReferencedSubobjectValid); TestTrue(TEXT("Map: DestroyedUnreferencedSubobject"), bIsDestroyedUnreferencedSubobjectValid); } TestTrue(TEXT("Component reference was restored"), ReferenceExternalSubobjects->TestComponent == ReferencedObject->TestComponent); })
1042 Возвращает true
```

<a id="sym-884266"></a>

## UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest::__anonfc3120d82e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 951 · function

```
UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest::__anonfc3120d82e02(UWorld* World)
```

Лямбда AST · строки 951–979

```
950 Захват лямбды — [&]
952 Записывает в ReferenceExternalSubobjects значение ASnapshotTestActor::Spawn(World, "ReferenceExternalSubobjects")
953 Вызывает ReferenceExternalSubobjects->AllocateSubobjects()
955 Записывает в ReferencedObject значение ASnapshotTestActor::Spawn(World, "ReferencedObject")
956 Вызывает ReferencedObject->AllocateSubobjects()
957 Записывает в DestroyedReferencedSubobject значение NewObject<USubobject>(ReferencedObject, USubobject::StaticClass(), TEXT("DestroyedReferencedSubobject"))
958 Записывает в DestroyedReferencedSubobject->FloatProperty значение 42.f
959 Записывает в DestroyedUnreferencedSubobject значение NewObject<USubobject>(ReferencedObject, USubobject::StaticClass(), TEXT("DestroyedUnreferencedSubobject"))
960 Записывает в DestroyedUnreferencedSubobject->FloatProperty значение 21.f
962 Вызывает ReferenceExternalSubobjects->ObjectArray.Add(ReferencedObject->EditableInstancedSubobject_DefaultSubobject)
963 Вызывает ReferenceExternalSubobjects->ObjectArray.Add(ReferencedObject->EditOnlySubobject_OptionalSubobject)
964 Вызывает ReferenceExternalSubobjects->ObjectArray.Add(DestroyedReferencedSubobject)
965 Вызывает ReferenceExternalSubobjects->ObjectArray.Add(DestroyedUnreferencedSubobject)
967 Вызывает ReferenceExternalSubobjects->ObjectSet.Add(ReferencedObject->EditableInstancedSubobject_DefaultSubobject)
968 Вызывает ReferenceExternalSubobjects->ObjectSet.Add(ReferencedObject->EditOnlySubobject_OptionalSubobject)
970 Вызывает ReferenceExternalSubobjects->ObjectMap.Add("EditableInstancedSubobject", ReferencedObject->EditableInstancedSubobject_DefaultSubobject)
971 Вызывает ReferenceExternalSubobjects->ObjectMap.Add("EditOnlySubobject", ReferencedObject->EditOnlySubobject_OptionalSubobject)
972 Вызывает ReferenceExternalSubobjects->ObjectMap.Add("DestroyedReferencedSubobject", DestroyedReferencedSubobject)
973 Вызывает ReferenceExternalSubobjects->ObjectMap.Add("DestroyedUnreferencedSubobject", DestroyedUnreferencedSubobject)
975 Записывает в ReferenceExternalSubobjects->TestComponent значение ReferencedObject->TestComponent
978 Записывает в ReferencedObject->ObjectReference значение DestroyedReferencedSubobject
```

<a id="sym-884267"></a>

## UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest::__anonfc3120d82f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 982 · function

```
UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest::__anonfc3120d82f02(UWorld* World)
```

Лямбда AST · строки 982–990

```
981 Захват лямбды — [&]
983 Вызывает DestroyedReferencedSubobject->MarkAsGarbage()
984 Вызывает DestroyedUnreferencedSubobject->MarkAsGarbage()
986 Вызывает ReferenceExternalSubobjects->ObjectArray.Empty()
987 Вызывает ReferenceExternalSubobjects->ObjectSet.Empty()
988 Вызывает ReferenceExternalSubobjects->ObjectMap.Empty()
989 Записывает в ReferenceExternalSubobjects->TestComponent значение ReferenceExternalSubobjects->FindComponentByClass<USnapshotTestComponent>()
```

<a id="sym-884268"></a>

## UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest::__anonfc3120d83002

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/SubobjectTests.cpp, строка 993 · function

```
UE::LevelSnapshots::Private::Tests::FReferenceSubobjectsFromOtherActors::RunTest::__anonfc3120d83002()
```

Лямбда AST · строки 993–1040

```
992 Захват лямбды — [&]
994 Если (ensure(ReferenceExternalSubobjects->ObjectArray.Num() == 4))
996   Объявляет — const bool bIsDestroyedReferencedSubobjectValid = ReferenceExternalSubobjects->ObjectArray[2] && ReferenceExternalSubobjects->ObjectArray[2]->GetOuter() == ReferencedObject && ReferenceExternalSubobjects->ObjectArray[2]->GetName() == TEXT("DestroyedReferencedSubobject") && Cast<USubobject>(ReferenceExternalSubobjects->ObjectArray[2])->FloatProperty == 42.f;
1000   Объявляет — const bool bDestroyedUnreferencedSubobjectValid = ReferenceExternalSubobjects->ObjectArray[3] && ReferenceExternalSubobjects->ObjectArray[3]->GetOuter() == ReferencedObject && ReferenceExternalSubobjects->ObjectArray[3]->GetName() == TEXT("DestroyedUnreferencedSubobject") && Cast<USubobject>(ReferenceExternalSubobjects->ObjectArray[3])->FloatProperty == 21.f;
1003   Операция — ;
1005   Вызывает TestTrue(TEXT("Array: EditableInstancedSubobject"), ReferenceExternalSubobjects->ObjectArray[0] == ReferencedObject->EditableInstancedSubobject_DefaultSubobject)
1006   Вызывает TestTrue(TEXT("Array: EditOnlySubobject"), ReferenceExternalSubobjects->ObjectArray[1] == ReferencedObject->EditOnlySubobject_OptionalSubobject)
1007   Вызывает TestTrue(TEXT("Array: DestroyedReferencedSubobject"), bIsDestroyedReferencedSubobjectValid)
1008   Вызывает TestTrue(TEXT("Array: DestroyedUnreferencedSubobject"), bDestroyedUnreferencedSubobjectValid)
1011 Если (ensure(ReferenceExternalSubobjects->ObjectSet.Num() == 2))
1013   Вызывает TestTrue(TEXT("Set: EditableInstancedSubobject"), ReferenceExternalSubobjects->ObjectSet.Contains(ReferencedObject->EditableInstancedSubobject_DefaultSubobject))
1014   Вызывает TestTrue(TEXT("Set: EditOnlySubobject"), ReferenceExternalSubobjects->ObjectArray.Contains(ReferencedObject->EditOnlySubobject_OptionalSubobject))
1017 Если (ensure(ReferenceExternalSubobjects->ObjectMap.Num() == 4))
1019   Объявляет — UObject* EditableInstancedSubobject = ReferenceExternalSubobjects->ObjectMap.Find("EditableInstancedSubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("EditableInstancedSubobject") : nullptr;
1020   Объявляет — UObject* EditOnlySubobject = ReferenceExternalSubobjects->ObjectMap.Find("EditOnlySubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("EditOnlySubobject") : nullptr;
1021   Объявляет — UObject* DestroyedReferencedSubobject = ReferenceExternalSubobjects->ObjectMap.Find("DestroyedReferencedSubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("DestroyedReferencedSubobject") : nullptr;
1022   Объявляет — UObject* DestroyedUnreferencedSubobject = ReferenceExternalSubobjects->ObjectMap.Find("DestroyedUnreferencedSubobject") ? *ReferenceExternalSubobjects->ObjectMap.Find("DestroyedUnreferencedSubobject") : nullptr;
1024   Объявляет — const bool bIsDestroyedReferencedSubobjectValid = DestroyedReferencedSubobject && DestroyedReferencedSubobject->GetOuter() == ReferencedObject && DestroyedReferencedSubobject->GetName() == TEXT("DestroyedReferencedSubobject") && Cast<USubobject>(DestroyedReferencedSubobject)->FloatProperty == 42.f;
1028   Объявляет — const bool bIsDestroyedUnreferencedSubobjectValid = DestroyedUnreferencedSubobject && DestroyedUnreferencedSubobject->GetOuter() == ReferencedObject && DestroyedUnreferencedSubobject->GetName() == TEXT("DestroyedUnreferencedSubobject") && Cast<USubobject>(DestroyedUnreferencedSubobject)->FloatProperty == 21.f;
1033   Вызывает TestTrue(TEXT("Map: EditableInstancedSubobject"), EditableInstancedSubobject == ReferencedObject->EditableInstancedSubobject_DefaultSubobject)
1034   Вызывает TestTrue(TEXT("Map: EditOnlySubobject"), EditOnlySubobject == ReferencedObject->EditOnlySubobject_OptionalSubobject)
1035   Вызывает TestTrue(TEXT("Map: DestroyedReferencedSubobject"), bIsDestroyedReferencedSubobjectValid)
1036   Вызывает TestTrue(TEXT("Map: DestroyedUnreferencedSubobject"), bIsDestroyedUnreferencedSubobjectValid)
1039 Вызывает TestTrue(TEXT("Component reference was restored"), ReferenceExternalSubobjects->TestComponent == ReferencedObject->TestComponent)
```

<a id="sym-884269"></a>

## AActorWithReferencesInCDO::AActorWithReferencesInCDO

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.cpp, строка 7 · function

```
AActorWithReferencesInCDO::AActorWithReferencesInCDO()
```

AST · строки 7–21

```
9 Объявляет — ConstructorHelpers::FObjectFinder<UStaticMesh> CubeFinder(TEXT("StaticMesh'/Engine/BasicShapes/Cube.Cube'"), LOAD_Quiet | LOAD_NoWarn);
10 Если (CubeFinder.Succeeded())
12   Записывает в CubeMesh значение CubeFinder.Object
14 Объявляет — ConstructorHelpers::FObjectFinder<UStaticMesh> CylinderFinder(TEXT("StaticMesh'/Engine/BasicShapes/Cylinder.Cylinder'"), LOAD_Quiet | LOAD_NoWarn);
15 Если (CylinderFinder.Succeeded())
17   Записывает в CylinderMesh значение CylinderFinder.Object
20 Вызывает SetAllPropertiesTo(CubeMesh)
```

<a id="sym-884270"></a>

## AActorWithReferencesInCDO::SetAllPropertiesTo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.cpp, строка 23 · function

```
void AActorWithReferencesInCDO::SetAllPropertiesTo(UObject * Object)
```

AST · строки 23–34

```
25 Вызывает Array.Empty()
26 Вызывает Set.Empty()
27 Вызывает IntKeyMap.Empty()
28 Вызывает IntValueMap.Empty()
30 Вызывает Array.Add(Object)
31 Вызывает Set.Add(Object)
32 Вызывает IntKeyMap.Add(42, Object)
33 Вызывает IntValueMap.Add(Object, 42)
```

<a id="sym-884271"></a>

## AActorWithReferencesInCDO::DoAllPropertiesPointTo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.cpp, строка 36 · function

```
bool AActorWithReferencesInCDO::DoAllPropertiesPointTo(UObject * TestReference)
```

AST · строки 36–46

```
38 Возвращает Array.Num() == 1 && Set.Num() == 1 && IntKeyMap.Num() == 1 && IntValueMap.Num() == 1 && Array[0].Object == TestReference && Set.Contains(TestReference) && IntKeyMap.Contains(42) && IntKeyMap.Find(42)->Object == TestReference && IntValueMap.Contains(TestReference) && *IntValueMap.Find(TestReference) == 42
```

<a id="sym-884272"></a>

## GetTypeHash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.h, строка 20 · function

```
uint32 GetTypeHash(const FExternalReferenceDummy & Struct)
```

AST · строки 20–23

```
22 Возвращает ::PointerHash(Struct.Object)
```

<a id="sym-884273"></a>

## operator ==

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.h, строка 25 · function

```
bool operator ==(const FExternalReferenceDummy & Lhs,const FExternalReferenceDummy & RHS)
```

Результат определяет оператор == для левого операнда Lhs.Object и правого операнда RHS.Object.

AST · строки 25–28

```
27 Возвращает Lhs.Object == RHS.Object
```

<a id="sym-884274"></a>

## FExternalReferenceDummy::FExternalReferenceDummy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.h, строка 30 · function

```
FExternalReferenceDummy::FExternalReferenceDummy(UObject * Object=nullptr)
```

AST · строки 30–33

```
31 Инициализирует — : Object(Object)
33 Пустое тело функции.
```

<a id="sym-884275"></a>

## AActorWithReferencesInCDO::AActorWithReferencesInCDO

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.h, строка 42 · prototype

```
AActorWithReferencesInCDO::AActorWithReferencesInCDO()
```

[Разбор связанной реализации](symbols-0885.md#sym-884269)

<a id="sym-884276"></a>

## AActorWithReferencesInCDO::SetAllPropertiesTo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.h, строка 44 · prototype

```
void AActorWithReferencesInCDO::SetAllPropertiesTo(UObject * Object)
```

[Разбор связанной реализации](symbols-0885.md#sym-884270)

<a id="sym-884277"></a>

## AActorWithReferencesInCDO::DoAllPropertiesPointTo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/ActorWithReferencesInCDO.h, строка 45 · prototype

```
bool AActorWithReferencesInCDO::DoAllPropertiesPointTo(UObject * TestReference)
```

[Разбор связанной реализации](symbols-0885.md#sym-884271)

<a id="sym-884278"></a>

## USubobject::USubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 8 · function

```
USubobject::USubobject()
```

AST · строки 8–12

```
10 Записывает в NestedChild значение CreateDefaultSubobject<USubSubobject>(TEXT("NestedChild"))
11 Записывает в UneditableNestedChild значение CreateDefaultSubobject<USubSubobject>(TEXT("UneditableNestedChild"))
11 Операция — ;
```

<a id="sym-884279"></a>

## USnapshotTestComponent::USnapshotTestComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 14 · function

```
USnapshotTestComponent::USnapshotTestComponent()
```

AST · строки 14–17

```
16 Записывает в Subobject значение CreateDefaultSubobject<USubobject>(TEXT("Subobject"))
```

<a id="sym-884280"></a>

## ASnapshotTestActor::Spawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 19 · function

```
ASnapshotTestActor * ASnapshotTestActor::Spawn(UWorld * World,FName Name)
```

AST · строки 19–35

```
21 Объявляет — FActorSpawnParameters Params;
22 Записывает в Params.Name значение Name
23 Записывает в Params.bNoFail значение true
24 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
25 Записывает в Params.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
26 Объявляет — ASnapshotTestActor* Result = World->SpawnActor<ASnapshotTestActor>(Params);
32 Вызывает Result->SetActorLabel(Name.ToString())
34 Возвращает Result
```

<a id="sym-884281"></a>

## ASnapshotTestActor::ASnapshotTestActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 37 · function

```
ASnapshotTestActor::ASnapshotTestActor()
```

AST · строки 37–73

```
39 Объявляет — ConstructorHelpers::FObjectFinder<UMaterialInterface> GradientLinearMaterialFinder(TEXT("Material'/Engine/MaterialTemplates/Gradients/Gradient_Linear.Gradient_Linear'"), LOAD_Quiet | LOAD_NoWarn);
40 Если (GradientLinearMaterialFinder.Succeeded())
42   Записывает в GradientLinearMaterial значение GradientLinearMaterialFinder.Object
45 Объявляет — ConstructorHelpers::FObjectFinder<UMaterialInterface> GradientRadialMaterialFinder(TEXT("Material'/Engine/MaterialTemplates/Gradients/Gradient_Radial.Gradient_Radial'"), LOAD_Quiet | LOAD_NoWarn);
46 Если (GradientRadialMaterialFinder.Succeeded())
48   Записывает в GradientRadialMaterial значение GradientRadialMaterialFinder.Object
51 Объявляет — ConstructorHelpers::FObjectFinder<UStaticMesh> CubeFinder(TEXT("StaticMesh'/Engine/BasicShapes/Cube.Cube'"), LOAD_Quiet | LOAD_NoWarn);
52 Если (CubeFinder.Succeeded())
54   Записывает в CubeMesh значение CubeFinder.Object
56 Объявляет — ConstructorHelpers::FObjectFinder<UStaticMesh> CylinderFinder(TEXT("StaticMesh'/Engine/BasicShapes/Cylinder.Cylinder'"), LOAD_Quiet | LOAD_NoWarn);
57 Если (CylinderFinder.Succeeded())
59   Записывает в CylinderMesh значение CylinderFinder.Object
62 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("StaticMeshComponent"))
63 Вызывает StaticMeshComponent->SetupAttachment(RootComponent)
64 Вызывает StaticMeshComponent->SetStaticMesh(CubeMesh)
66 Записывает в InstancedMeshComponent значение CreateDefaultSubobject<UInstancedStaticMeshComponent>(TEXT("InstancedMeshComponent"))
67 Вызывает InstancedMeshComponent->SetupAttachment(RootComponent)
69 Записывает в PointLightComponent значение CreateDefaultSubobject<UPointLightComponent>(TEXT("PointLightComponent"))
70 Вызывает PointLightComponent->SetupAttachment(InstancedMeshComponent)
72 Записывает в TestComponent значение CreateDefaultSubobject<USnapshotTestComponent>(TEXT("TestComponent"))
```

<a id="sym-884282"></a>

## ASnapshotTestActor::HasAnyValidHardObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 75 · function

```
bool ASnapshotTestActor::HasAnyValidHardObjectReference() const
```

AST · строки 75–87

```
77 Объявляет — const bool bHasSingleReference = !ObjectReference || !WeakObjectPtr.IsValid();
79 Объявляет — const bool bAnyCollectionHasReference = ObjectArray.Num() != 0 || ObjectSet.Num() != 0 || WeakObjectPtrArray.Num() != 0 || WeakObjectPtrSet.Num() != 0 || ObjectMap.Num() != 0 || WeakObjectPtrMap.Num() != 0;
86 Возвращает !bHasSingleReference && !bAnyCollectionHasReference
```

<a id="sym-884283"></a>

## ASnapshotTestActor::HasObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 89 · function

```
bool ASnapshotTestActor::HasObjectReference(UObject * Object,bool bOnlyCheckCollections,FName MapKey) const
```

AST · строки 89–108

```
91 Объявляет — const bool bReferencesEqual = (bOnlyCheckCollections || (ObjectReference == Object && SoftPath == Object && SoftObjectPtr == Object && WeakObjectPtr == Object));
94 Объявляет — const bool bCollectionsEqual = ObjectArray.Contains(Object) && ObjectSet.Contains(Object) && SoftPathArray.Contains(Object) && SoftPathSet.Contains(Object) && SoftObjectPtrArray.Contains(Object) && SoftObjectPtrSet.Contains(Object) && WeakObjectPtrArray.Contains(Object) && WeakObjectPtrSet.Contains(Object) && ObjectMap.Find(MapKey) && *ObjectMap.Find(MapKey) == Object && SoftPathMap.Find(MapKey) && *SoftPathMap.Find(MapKey) == Object && SoftObjectPtrMap.Find(MapKey) && *SoftObjectPtrMap.Find(MapKey) == Object && WeakObjectPtrMap.Find(MapKey) && *WeakObjectPtrMap.Find(MapKey) == Object;
107 Возвращает bReferencesEqual && bCollectionsEqual
```

<a id="sym-884284"></a>

## ASnapshotTestActor::SetObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 110 · function

```
void ASnapshotTestActor::SetObjectReference(UObject * Object,FName MapKey)
```

AST · строки 110–114

```
112 Вызывает ClearObjectReferences()
113 Вызывает AddObjectReference(Object, MapKey)
```

<a id="sym-884285"></a>

## ASnapshotTestActor::AddObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 116 · function

```
void ASnapshotTestActor::AddObjectReference(UObject * Object,FName MapKey)
```

AST · строки 116–137

```
118 Записывает в ObjectReference значение Object
119 Вызывает ObjectArray.Add(Object)
120 Вызывает ObjectSet.Add(Object)
121 Вызывает ObjectMap.Add(MapKey, Object)
123 Записывает в SoftPath значение Object
124 Вызывает SoftPathArray.Add(Object)
125 Вызывает SoftPathSet.Add(Object)
126 Вызывает SoftPathMap.Add(MapKey, Object)
128 Записывает в SoftObjectPtr значение Object
129 Вызывает SoftObjectPtrArray.Add(Object)
130 Вызывает SoftObjectPtrSet.Add(Object)
131 Вызывает SoftObjectPtrMap.Add(MapKey, Object)
133 Записывает в WeakObjectPtr значение Object
134 Вызывает WeakObjectPtrArray.Add(Object)
135 Вызывает WeakObjectPtrSet.Add(Object)
136 Вызывает WeakObjectPtrMap.Add(MapKey, Object)
```

<a id="sym-884286"></a>

## ASnapshotTestActor::ClearObjectReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 139 · function

```
void ASnapshotTestActor::ClearObjectReferences()
```

AST · строки 139–160

```
141 Записывает в ObjectReference значение nullptr
142 Вызывает ObjectArray.Reset()
143 Вызывает ObjectSet.Reset()
144 Вызывает ObjectMap.Reset()
146 Записывает в SoftPath значение nullptr
147 Вызывает SoftPathArray.Reset()
148 Вызывает SoftPathSet.Reset()
149 Вызывает SoftPathMap.Reset()
151 Записывает в SoftObjectPtr значение nullptr
152 Вызывает SoftObjectPtrArray.Reset()
153 Вызывает SoftObjectPtrSet.Reset()
154 Вызывает SoftObjectPtrMap.Reset()
156 Записывает в WeakObjectPtr значение nullptr
157 Вызывает WeakObjectPtrArray.Reset()
158 Вызывает WeakObjectPtrSet.Reset()
159 Вызывает WeakObjectPtrMap.Reset()
```

<a id="sym-884287"></a>

## ASnapshotTestActor::AllocateSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 162 · function

```
void ASnapshotTestActor::AllocateSubobjects()
```

AST · строки 162–177

```
164 Записывает в EditOnlySubobject_OptionalSubobject значение NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditOnlySubobject"))
166 Вызывает EditableInstancedSubobjectArray_OptionalSubobject.Add(NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditableInstancedSubobjectArray_1")))
167 Вызывает EditableInstancedSubobjectArray_OptionalSubobject.Add(NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditableInstancedSubobjectArray_2")))
169 Вызывает EditableInstancedSubobjectMap_OptionalSubobject.Add("First", NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditableInstancedSubobjectMap_1")))
170 Вызывает EditableInstancedSubobjectMap_OptionalSubobject.Add("Second", NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditableInstancedSubobjectMap_2")))
172 Вызывает EditOnlySubobjectArray_OptionalSubobject.Add(NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditOnlySubobjectArray_1")))
173 Вызывает EditOnlySubobjectArray_OptionalSubobject.Add(NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditOnlySubobjectArray_2")))
175 Вызывает EditOnlySubobjectMap_OptionalSubobject.Add("First", NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditOnlySubobjectMap_1")))
176 Вызывает EditOnlySubobjectMap_OptionalSubobject.Add("Second", NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditOnlySubobjectMap_2")))
```

<a id="sym-884288"></a>

## ASnapshotTestActor::AllocateNonReflectedSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 179 · function

```
void ASnapshotTestActor::AllocateNonReflectedSubobject()
```

AST · строки 179–185

```
181 Если (!NonReflectedSubobject)
183   Вызывает NonReflectedSubobject.Reset(NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("NonReflectedSubobject")))
```

<a id="sym-884289"></a>

## ASnapshotTestActor::DestroyNonReflectedSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 187 · function

```
void ASnapshotTestActor::DestroyNonReflectedSubobject()
```

Передаёт управление NonReflectedSubobject.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает NonReflectedSubobject.Reset()
```

<a id="sym-884290"></a>

## ASnapshotTestActor::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.cpp, строка 192 · function

```
void ASnapshotTestActor::PostInitProperties()
```

AST · строки 192–199

```
194 Вызывает Super::PostInitProperties()
196 Записывает в EditableInstancedSubobject_DefaultSubobject значение NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("EditableInstancedSubobject"))
197 Записывает в InstancedOnlySubobject_DefaultSubobject значение NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("InstancedSubobject"))
198 Записывает в NakedSubobject_DefaultSubobject значение NewObject<USubobject>(this, USubobject::StaticClass(), TEXT("NakedSubobject"))
```

<a id="sym-884291"></a>

## USubobject::USubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 34 · prototype

```
USubobject::USubobject()
```

[Разбор связанной реализации](symbols-0885.md#sym-884278)

<a id="sym-884292"></a>

## USnapshotTestComponent::USnapshotTestComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 59 · prototype

```
USnapshotTestComponent::USnapshotTestComponent()
```

[Разбор связанной реализации](symbols-0885.md#sym-884279)

<a id="sym-884293"></a>

## ASnapshotTestActor::Spawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 77 · prototype

```
ASnapshotTestActor * ASnapshotTestActor::Spawn(UWorld * World,FName Name=TEXT ("TestActor"))
```

[Разбор связанной реализации](symbols-0885.md#sym-884280)

<a id="sym-884294"></a>

## ASnapshotTestActor::ASnapshotTestActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 79 · prototype

```
ASnapshotTestActor::ASnapshotTestActor()
```

[Разбор связанной реализации](symbols-0885.md#sym-884281)

<a id="sym-884295"></a>

## ASnapshotTestActor::HasAnyValidHardObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 81 · prototype

```
bool ASnapshotTestActor::HasAnyValidHardObjectReference() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884282)

<a id="sym-884296"></a>

## ASnapshotTestActor::HasObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 82 · prototype

```
bool ASnapshotTestActor::HasObjectReference(UObject * Object,bool bOnlyCheckCollections=false,FName MapKey=NAME_Name) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884283)

<a id="sym-884297"></a>

## ASnapshotTestActor::SetObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 84 · prototype

```
void ASnapshotTestActor::SetObjectReference(UObject * Object,FName MapKey=NAME_Name)
```

[Разбор связанной реализации](symbols-0885.md#sym-884284)

<a id="sym-884298"></a>

## ASnapshotTestActor::AddObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 85 · prototype

```
void ASnapshotTestActor::AddObjectReference(UObject * Object,FName MapKey=NAME_Name)
```

[Разбор связанной реализации](symbols-0885.md#sym-884285)

<a id="sym-884299"></a>

## ASnapshotTestActor::ClearObjectReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 86 · prototype

```
void ASnapshotTestActor::ClearObjectReferences()
```

[Разбор связанной реализации](symbols-0885.md#sym-884286)

<a id="sym-884300"></a>

## ASnapshotTestActor::AllocateSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 88 · prototype

```
void ASnapshotTestActor::AllocateSubobjects()
```

[Разбор связанной реализации](symbols-0885.md#sym-884287)

<a id="sym-884301"></a>

## ASnapshotTestActor::AllocateNonReflectedSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 90 · prototype

```
void ASnapshotTestActor::AllocateNonReflectedSubobject()
```

[Разбор связанной реализации](symbols-0885.md#sym-884288)

<a id="sym-884302"></a>

## ASnapshotTestActor::DestroyNonReflectedSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 91 · prototype

```
void ASnapshotTestActor::DestroyNonReflectedSubobject()
```

[Разбор связанной реализации](symbols-0885.md#sym-884289)

<a id="sym-884303"></a>

## ASnapshotTestActor::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 94 · prototype

```
void ASnapshotTestActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0885.md#sym-884290)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884304"></a>

## ASnapshotTestActor::CanDeleteSelectedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 106 · function

```
bool ASnapshotTestActor::CanDeleteSelectedActor(FText & OutReason) const
```

AST · строки 106–115

```
108 Выбор ветви — switch (DeleteSelectedActorMode)
110   Ветка ECanDeleteMode::Yes
110     Возвращает true
111   Ветка ECanDeleteMode::No
111     Возвращает false
112   Ветка default
113     Возвращает Super::CanDeleteSelectedActor(OutReason)
```

<a id="sym-884305"></a>

## ASnapshotTestActor::IsUserManaged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Types/SnapshotTestActor.h, строка 116 · function

```
bool ASnapshotTestActor::IsUserManaged() const
```

AST · строки 116–116

```
116 Возвращает bIsUserManaged
```

<a id="sym-884306"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::Make

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 11 · function

```
TCustomObjectSerializerContext<FInstancedOnlySubobjectCustomObjectSerializer> UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::Make()
```

AST · строки 11–14

```
13 Возвращает TCustomObjectSerializerContext<FInstancedOnlySubobjectCustomObjectSerializer>()
```

<a id="sym-884307"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 16 · function

```
void UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

Передаёт управление DataStorage.AddSubobjectSnapshot с аргументами TestActor->InstancedOnlySubobject_DefaultSubobject. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает DataStorage.AddSubobjectSnapshot(TestActor->InstancedOnlySubobject_DefaultSubobject)
```

<a id="sym-884308"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 21 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 21–31

```
23 Если (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(SnapshotObject))
25   Вызывает check(SnapshotActor->InstancedOnlySubobject_DefaultSubobject)
26   Возвращает SnapshotActor->InstancedOnlySubobject_DefaultSubobject
29 Вызывает checkNoEntry()
30 Возвращает nullptr
```

<a id="sym-884309"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 33 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 33–43

```
35 Если (ASnapshotTestActor* SnapshotActor =Cast<ASnapshotTestActor>(EditorObject))
37   Вызывает check(SnapshotActor->InstancedOnlySubobject_DefaultSubobject)
38   Возвращает SnapshotActor->InstancedOnlySubobject_DefaultSubobject
41 Вызывает checkNoEntry()
42 Возвращает nullptr
```

<a id="sym-884310"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 45 · function

```
UObject * UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 45–55

```
47 Если (ASnapshotTestActor* SnapshotActor = Cast<ASnapshotTestActor>(EditorObject))
49   Вызывает check(SnapshotActor->InstancedOnlySubobject_DefaultSubobject)
50   Возвращает SnapshotActor->InstancedOnlySubobject_DefaultSubobject
53 Вызывает checkNoEntry()
54 Возвращает nullptr
```

<a id="sym-884311"></a>

## UE::LevelSnapshots::Private::Tests::GetSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 57 · function

```
TSet<const FProperty * > UE::LevelSnapshots::Private::Tests::GetSubobjectProperties()
```

AST · строки 57–67

```
59 Объявляет — TSet<const FProperty*> Properties;
61 Вызывает Properties.Add(ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, EditableInstancedSubobject_DefaultSubobject)))
62 Вызывает Properties.Add(ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, InstancedOnlySubobject_DefaultSubobject)))
63 Вызывает Properties.Add(ASnapshotTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ASnapshotTestActor, NakedSubobject_DefaultSubobject)))
64 Вызывает Properties.Add(USubobject::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USubobject, NestedChild)))
66 Возвращает Properties
```

<a id="sym-884312"></a>

## UE::LevelSnapshots::Private::Tests::DisallowSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 69 · function

```
void UE::LevelSnapshots::Private::Tests::DisallowSubobjectProperties()
```

AST · строки 69–73

```
71 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<Private::FLevelSnapshotsModule>("LevelSnapshots");
72 Вызывает Module.AddExplicitlyUnsupportedProperties(GetSubobjectProperties())
```

<a id="sym-884313"></a>

## UE::LevelSnapshots::Private::Tests::ReallowSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.cpp, строка 75 · function

```
void UE::LevelSnapshots::Private::Tests::ReallowSubobjectProperties()
```

AST · строки 75–79

```
77 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
78 Вызывает Module.RemoveExplicitlyUnsupportedProperties(GetSubobjectProperties())
```

<a id="sym-884314"></a>

## UE::LevelSnapshots::Private::Tests::GetSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 14 · prototype

```
TSet<const FProperty * > UE::LevelSnapshots::Private::Tests::GetSubobjectProperties()
```

[Разбор связанной реализации](symbols-0885.md#sym-884311)

<a id="sym-884315"></a>

## UE::LevelSnapshots::Private::Tests::DisallowSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 15 · prototype

```
void UE::LevelSnapshots::Private::Tests::DisallowSubobjectProperties()
```

[Разбор связанной реализации](symbols-0885.md#sym-884312)

<a id="sym-884316"></a>

## UE::LevelSnapshots::Private::Tests::ReallowSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 16 · prototype

```
void UE::LevelSnapshots::Private::Tests::ReallowSubobjectProperties()
```

[Разбор связанной реализации](symbols-0885.md#sym-884313)

<a id="sym-884317"></a>

## UE::LevelSnapshots::Private::Tests::TCustomObjectSerializerContext::TCustomObjectSerializerContext

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 25 · function

```
UE::LevelSnapshots::Private::Tests::TCustomObjectSerializerContext::TCustomObjectSerializerContext(T &&...Arg)
```

AST · строки 25–31

```
26 Инициализирует — : CustomSerializer(MakeShared<TSerializerType>(Forward<T>(Arg)...))
28 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
29 Вызывает Module.RegisterCustomObjectSerializer(ASnapshotTestActor::StaticClass(), CustomSerializer)
30 Вызывает DisallowSubobjectProperties()
```

<a id="sym-884318"></a>

## UE::LevelSnapshots::Private::Tests::TCustomObjectSerializerContext::~TCustomObjectSerializerContext

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 33 · function

```
UE::LevelSnapshots::Private::Tests::TCustomObjectSerializerContext::~TCustomObjectSerializerContext()
```

AST · строки 33–38

```
35 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
36 Вызывает Module.UnregisterCustomObjectSerializer(ASnapshotTestActor::StaticClass())
37 Вызывает ReallowSubobjectProperties()
```

<a id="sym-884319"></a>

## UE::LevelSnapshots::Private::Tests::TCustomObjectSerializerContext::GetCustomSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 40 · function

```
TSharedRef<TSerializerType> UE::LevelSnapshots::Private::Tests::TCustomObjectSerializerContext::GetCustomSerializer() const
```

AST · строки 40–40

```
40 Возвращает CustomSerializer
```

<a id="sym-884320"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::Make

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 47 · prototype

```
TCustomObjectSerializerContext<FInstancedOnlySubobjectCustomObjectSerializer> UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::Make()
```

[Разбор связанной реализации](symbols-0885.md#sym-884306)

<a id="sym-884321"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 49 · prototype

```
void UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

[Разбор связанной реализации](symbols-0885.md#sym-884307)

<a id="sym-884322"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 50 · prototype

```
UObject * UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

[Разбор связанной реализации](symbols-0885.md#sym-884308)

<a id="sym-884323"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 51 · prototype

```
UObject * UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

[Разбор связанной реализации](symbols-0885.md#sym-884309)

<a id="sym-884324"></a>

## UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/CustomSubobjectTestUtil.h, строка 52 · prototype

```
UObject * UE::LevelSnapshots::Private::Tests::FInstancedOnlySubobjectCustomObjectSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

[Разбор связанной реализации](symbols-0885.md#sym-884310)

<a id="sym-884325"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 14 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner(ETestFlags Flags)
```

Границы Ctags · строки 14–30

```
17 Записывает в TestWorld значение MakeShared<FPreviewScene>( FPreviewScene::ConstructionValues() .SetEditor(true) )
23 Если (EnumHasAnyFlags(Flags, ETestFlags::NonTransientWorld))
25   Объявляет — UPackage* Package = CreatePackage(*FString::Printf(TEXT("/Temp/LevelSnapshots/Test%s"), *FGuid::NewGuid().ToString(EGuidFormats::Base36Encoded)));
27   Вызывает Package->AddToRoot()
28   Вызывает TestWorld->GetWorld()->Rename(nullptr, Package)
```

<a id="sym-884326"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 32 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner(UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner && Other)
```

Границы Ctags · строки 32–39

```
34 Записывает в TestWorld значение Other.TestWorld
35 Записывает в Snapshots значение Other.Snapshots
36 Записывает в Flags значение Other.Flags
38 Вызывает Other.Snapshots.Empty()
```

<a id="sym-884327"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::~FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 41 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::~FSnapshotTestRunner()
```

Границы Ctags · строки 41–64

```
43 Если (EnumHasAnyFlags(Flags, ETestFlags::NonTransientWorld))
45   Объявляет — UPackage* Package = TestWorld->GetWorld()->GetPackage();
46   Вызывает Package->RemoveFromRoot()
48   Вызывает Package->SetFlags(RF_Transient)
51 Цикл — for (auto SnapshotIt = Snapshots.CreateIterator(); SnapshotIt; ++SnapshotIt)
53   Вызывает SnapshotIt->Value->ConditionalBeginDestroy()
54   Вызывает SnapshotIt->Value->RemoveFromRoot()
56   Вызывает SnapshotIt->Value->ClearFlags(RF_Standalone)
59 Если (EnumHasAnyFlags(Flags, ETestFlags::NonTransientWorld))
62   Вызывает CollectGarbage(RF_Standalone)
```

<a id="sym-884328"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ModifyWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 66 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ModifyWorld(TFunction<void (UWorld *)> Callback)
```

Границы Ctags · строки 66–70

```
68 Вызывает Callback(TestWorld->GetWorld())
69 Возвращает *this
```

<a id="sym-884329"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::TakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 72 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::TakeSnapshot(FName SnapshotId)
```

Границы Ctags · строки 72–91

```
74 Если (ULevelSnapshot** ExistingSnapshot = Snapshots.Find(SnapshotId))
76   Вызывает (*ExistingSnapshot)->SnapshotWorld(TestWorld->GetWorld())
78 Иначе
80   Объявляет — ULevelSnapshot* NewSnapshot = ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot(TestWorld->GetWorld(), SnapshotId);
82   Вызывает NewSnapshot->AddToRoot()
84   Вызывает Snapshots.Add( SnapshotId, NewSnapshot )
90 Возвращает *this
```

<a id="sym-884330"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 93 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshot(TFunction<void (ULevelSnapshot *)> Callback,FName SnapshotId)
```

Границы Ctags · строки 93–105

```
95 Если (ULevelSnapshot** ExistingSnapshot = Snapshots.Find(SnapshotId))
97   Вызывает Callback(*ExistingSnapshot)
99 Иначе
101   Вызывает checkNoEntry()
104 Возвращает *this
```

<a id="sym-884331"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshotAndWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 107 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshotAndWorld(TFunction<void (ULevelSnapshot *,UWorld *)> Callback,FName SnapshotId)
```

Границы Ctags · строки 107–113

```
109 Возвращает AccessSnapshot([this, &Callback](ULevelSnapshot* Snapshot) { Callback(Snapshot, TestWorld->GetWorld()); }, SnapshotId)
```

<a id="sym-884332"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshotAndWorld::__anon3c9974db0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 110 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshotAndWorld::__anon3c9974db0102(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this, &Callback]
111 Вызывает Callback(Snapshot, TestWorld->GetWorld())
```

<a id="sym-884333"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 115 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(TFunction<ULevelSnapshotFilter * ()> Callback,FName SnapshotId)
```

Границы Ctags · строки 115–118

```
117 Возвращает ApplySnapshot(Callback(), SnapshotId)
```

<a id="sym-884334"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 120 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(ULevelSnapshotFilter * Filter,FName SnapshotId)
```

Границы Ctags · строки 120–132

```
122 Если (ULevelSnapshot** ExistingSnapshot = Snapshots.Find(SnapshotId))
124   Вызывает ULevelSnapshotsFunctionLibrary::ApplySnapshotToWorld(TestWorld->GetWorld(), *ExistingSnapshot, Filter)
126 Иначе
128   Вызывает checkNoEntry()
131 Возвращает *this
```

<a id="sym-884335"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 134 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(TFunction<FPropertySelectionMap ()> Callback,FName SnapshotId)
```

Границы Ctags · строки 134–137

```
136 Возвращает ApplySnapshot(Callback(), SnapshotId)
```

<a id="sym-884336"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 139 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(const FPropertySelectionMap & SelectionSet,FName SnapshotId)
```

Границы Ctags · строки 139–151

```
141 Если (ULevelSnapshot** ExistingSnapshot = Snapshots.Find(SnapshotId))
143   Вызывает (*ExistingSnapshot)->ApplySnapshotToWorld(TestWorld->GetWorld(), SelectionSet)
145 Иначе
147   Вызывает checkNoEntry()
150 Возвращает *this
```

<a id="sym-884337"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FilterProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 153 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FilterProperties(AActor * OriginalActor,TFunction<void (const FPropertySelectionMap &)> Callback,const ULevelSnapshotFilter * Filter,FName SnapshotId)
```

Границы Ctags · строки 153–166

```
155 Возвращает AccessSnapshot([OriginalActor, &Callback, Filter](ULevelSnapshot* Snapshot) { const FSoftObjectPath PathToOriginalActor(OriginalActor); const TOptional<TNonNullPtr<AActor>> SnapshotCounterpart = Snapshot->GetDeserializedActor(PathToOriginalActor); if (ensure(SnapshotCounterpart)) { FPropertySelectionMap SelectedProperties; ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties(Snapshot, SelectedProperties, OriginalActor, SnapshotCounterpart.GetValue(), Filter); Callback(SelectedProperties); } }, SnapshotId)
```

<a id="sym-884338"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FilterProperties::__anon3c9974db0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 156 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FilterProperties::__anon3c9974db0202(ULevelSnapshot* Snapshot)
```

Лямбда AST · строки 156–165

```
155 Захват лямбды — [OriginalActor, &Callback, Filter]
157 Объявляет — const FSoftObjectPath PathToOriginalActor(OriginalActor);
158 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotCounterpart = Snapshot->GetDeserializedActor(PathToOriginalActor);
159 Если (ensure(SnapshotCounterpart))
161   Объявляет — FPropertySelectionMap SelectedProperties;
162   Вызывает ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties(Snapshot, SelectedProperties, OriginalActor, SnapshotCounterpart.GetValue(), Filter)
163   Вызывает Callback(SelectedProperties)
```

<a id="sym-884339"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.cpp, строка 168 · function

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::RunTest(TFunction<void ()> Callback)
```

Границы Ctags · строки 168–172

```
170 Вызывает Callback()
171 Возвращает *this
```

<a id="sym-884340"></a>

## UE::LevelSnapshots::Private::Tests::ENUM_CLASS_FLAGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 22 · prototype

```
UE::LevelSnapshots::Private::Tests::ENUM_CLASS_FLAGS(ETestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-884341"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 33 · prototype

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner(ETestFlags Flags=ETestFlags::None)
```

[Разбор связанной реализации](symbols-0885.md#sym-884325)

<a id="sym-884342"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 34 · prototype

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner(const FSnapshotTestRunner &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-884343"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 35 · prototype

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FSnapshotTestRunner(FSnapshotTestRunner && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-884344"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::~FSnapshotTestRunner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 36 · prototype

```
UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::~FSnapshotTestRunner()
```

[Разбор связанной реализации](symbols-0885.md#sym-884327)

<a id="sym-884345"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ModifyWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 38 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ModifyWorld(TFunction<void (UWorld *)> Callback)
```

[Разбор связанной реализации](symbols-0885.md#sym-884328)

<a id="sym-884346"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::TakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 40 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::TakeSnapshot(FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884329)

<a id="sym-884347"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 41 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshot(TFunction<void (ULevelSnapshot *)> Callback,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884330)

<a id="sym-884348"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshotAndWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 42 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::AccessSnapshotAndWorld(TFunction<void (ULevelSnapshot *,UWorld *)> Callback,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884331)

<a id="sym-884349"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 44 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(TFunction<ULevelSnapshotFilter * ()> Callback,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884333)

<a id="sym-884350"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 45 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(ULevelSnapshotFilter * Filter=nullptr,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884334)

<a id="sym-884351"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 47 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(TFunction<FPropertySelectionMap ()> Callback,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884335)

<a id="sym-884352"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 48 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::ApplySnapshot(const FPropertySelectionMap & SelectionSet,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884336)

<a id="sym-884353"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FilterProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 50 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::FilterProperties(AActor * OriginalActor,TFunction<void (const FPropertySelectionMap &)> Callback,const ULevelSnapshotFilter * Filter=nullptr,FName SnapshotId=DefaultSnapshotId)
```

[Разбор связанной реализации](symbols-0885.md#sym-884337)

<a id="sym-884354"></a>

## UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::RunTest

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/SnapshotTestRunner.h, строка 53 · prototype

```
FSnapshotTestRunner & UE::LevelSnapshots::Private::Tests::FSnapshotTestRunner::RunTest(TFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-0885.md#sym-884339)

Комментарий исходника

```
Just calls Callback. Existing for better readability in tests.
```

<a id="sym-884355"></a>

## UE::LevelSnapshots::Private::Tests::Spawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/TestUtil.cpp, строка 7 · function

```
AActor * UE::LevelSnapshots::Private::Tests::Spawn(UWorld * World,FName Name,UClass * Class)
```

Границы Ctags · строки 7–14

```
9 Объявляет — FActorSpawnParameters Params;
10 Записывает в Params.Name значение Name
11 Записывает в Params.bNoFail значение true
12 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
13 Возвращает World->SpawnActor(Class, {}, {}, Params)
```

<a id="sym-884356"></a>

## UE::LevelSnapshots::Private::Tests::Spawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/TestUtil.h, строка 12 · function

```
T * UE::LevelSnapshots::Private::Tests::Spawn(UWorld * World,FName Name)
```

AST · строки 12–15

```
14 Возвращает Cast<T>(Tests::Spawn(World, Name, T::StaticClass()))
```

<a id="sym-884357"></a>

## UE::LevelSnapshots::Private::Tests::Spawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Tests/Util/TestUtil.h, строка 17 · prototype

```
AActor * UE::LevelSnapshots::Private::Tests::Spawn(UWorld * World,FName Name,UClass * Class)
```

[Разбор связанной реализации](symbols-0885.md#sym-884355)

<a id="sym-884358"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::FPropertyIterator

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.cpp, строка 7 · function

```
UE::LevelSnapshots::Private::FPropertyIterator::FPropertyIterator(UStruct * RootStruct,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback,EPropertyFlags SkipFlags)
```

Передаёт управление IterateProperties с аргументами RootStruct, PropertyCallback, StructCallback. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 7–11

```
10 Вызывает IterateProperties(RootStruct, PropertyCallback, StructCallback)
```

<a id="sym-884359"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::IterateProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.cpp, строка 13 · function

```
void UE::LevelSnapshots::Private::FPropertyIterator::IterateProperties(UStruct * Struct,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback)
```

Границы Ctags · строки 13–36

```
15 Если (VisitedSet.Contains(Struct))
17   Завершает вызов без значения
19 Вызывает VisitedSet.Add(Struct)
21 Вызывает StructCallback(Struct)
22 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct); PropertyIt; ++PropertyIt)
24   Если (PropertyIt->HasAnyPropertyFlags(SkipFlags))
26     Переходит к следующей итерации — continue;
29   Вызывает PropertyCallback(*PropertyIt)
31   Если (!HandleStructProperty(*PropertyIt, PropertyCallback, StructCallback))
33     Вызывает HandleCollectionProperties(*PropertyIt, PropertyCallback, StructCallback)
```

<a id="sym-884360"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::HandleStructProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.cpp, строка 38 · function

```
bool UE::LevelSnapshots::Private::FPropertyIterator::HandleStructProperty(FProperty * Property,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback)
```

Границы Ctags · строки 38–46

```
40 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
42   Вызывает IterateProperties(StructProperty->Struct, PropertyCallback, StructCallback)
43   Возвращает true
45 Возвращает false
```

<a id="sym-884361"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::HandleCollectionProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.cpp, строка 48 · function

```
void UE::LevelSnapshots::Private::FPropertyIterator::HandleCollectionProperties(FProperty * Property,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback)
```

Границы Ctags · строки 48–63

```
50 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
52   Вызывает HandleStructProperty(ArrayProperty->Inner, PropertyCallback, StructCallback)
54 Иначе
54   Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
56     Вызывает HandleStructProperty(SetProperty->ElementProp, PropertyCallback, StructCallback)
58   Иначе
58     Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
60       Вызывает HandleStructProperty(MapProperty->KeyProp, PropertyCallback, StructCallback)
61       Вызывает HandleStructProperty(MapProperty->ValueProp, PropertyCallback, StructCallback)
```

<a id="sym-884362"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::FPropertyIterator

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.h, строка 19 · prototype

```
UE::LevelSnapshots::Private::FPropertyIterator::FPropertyIterator(UStruct * RootStruct,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback,EPropertyFlags SkipFlags=CPF_Transient|CPF_Deprecated)
```

[Разбор связанной реализации](symbols-0885.md#sym-884358)

<a id="sym-884363"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::IterateProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.h, строка 23 · prototype

```
void UE::LevelSnapshots::Private::FPropertyIterator::IterateProperties(UStruct * Struct,TFunctionRef<void (FProperty *)> Callback,TFunctionRef<void (UStruct *)> StructCallback)
```

[Разбор связанной реализации](symbols-0885.md#sym-884359)

<a id="sym-884364"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::HandleStructProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.h, строка 24 · prototype

```
bool UE::LevelSnapshots::Private::FPropertyIterator::HandleStructProperty(FProperty * Property,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback)
```

[Разбор связанной реализации](symbols-0885.md#sym-884360)

<a id="sym-884365"></a>

## UE::LevelSnapshots::Private::FPropertyIterator::HandleCollectionProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/PropertyIterator.h, строка 25 · prototype

```
void UE::LevelSnapshots::Private::FPropertyIterator::HandleCollectionProperties(FProperty * Property,TFunctionRef<void (FProperty *)> PropertyCallback,TFunctionRef<void (UStruct *)> StructCallback)
```

[Разбор связанной реализации](symbols-0885.md#sym-884361)

<a id="sym-884366"></a>

## UE::LevelSnapshots::Private::ExtractPathWithoutSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 12 · function

```
FSoftObjectPath UE::LevelSnapshots::Private::ExtractPathWithoutSubobjects(const FSoftObjectPath & ObjectPath)
```

AST · строки 12–20

```
14 Объявляет — int32 ColonIndex = INDEX_NONE;
15 Объявляет — const FString Path = ObjectPath.ToString();
16 Вызывает Path.FindChar(':', ColonIndex)
17 Возвращает ColonIndex == INDEX_NONE ? Path : Path.Left(ColonIndex)
```

<a id="sym-884367"></a>

## UE::LevelSnapshots::Private::ExtractLastSubobjectName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 22 · function

```
FString UE::LevelSnapshots::Private::ExtractLastSubobjectName(const FSoftObjectPath & ObjectPath)
```

AST · строки 22–32

```
24 Объявляет — const FString& SubPathString = ObjectPath.GetSubPathString();
25 Объявляет — const int32 LastDotIndex = SubPathString.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
26 Если (LastDotIndex == INDEX_NONE)
28   Возвращает SubPathString
31 Возвращает SubPathString.RightChop(LastDotIndex + 1)
```

<a id="sym-884368"></a>

## UE::LevelSnapshots::Private::ExtractActorFromPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 34 · function

```
TOptional<FSoftObjectPath> UE::LevelSnapshots::Private::ExtractActorFromPath(const FSoftObjectPath & OriginalObjectPath,bool & bIsPathToActorSubobject)
```

AST · строки 34–57

```
36 Объявляет — const static FString PersistentLevelString("PersistentLevel.");
37 Объявляет — const int32 PersistentLevelStringLength = PersistentLevelString.Len();
39 Объявляет — const FString& SubPathString = OriginalObjectPath.GetSubPathString();
40 Объявляет — const int32 IndexOfPersistentLevelInfo = SubPathString.Find(PersistentLevelString, ESearchCase::CaseSensitive);
41 Если (IndexOfPersistentLevelInfo == INDEX_NONE)
43   Возвращает {}
47 Объявляет — const int32 DotAfterActorNameIndex = SubPathString.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, IndexOfPersistentLevelInfo + PersistentLevelStringLength);
48 Объявляет — const bool bPathIsToActor = DotAfterActorNameIndex == INDEX_NONE;
50 Записывает в bIsPathToActorSubobject значение !bPathIsToActor
51 Возвращает bPathIsToActor ? // Example /Game/MapName.MapName:PersistentLevel.StaticMeshActor_42 OriginalObjectPath : // Converts /Game/MapName.MapName:PersistentLevel.StaticMeshActor_42.StaticMeshComponent to /Game/MapName.MapName:PersistentLevel.StaticMeshActor_42 FSoftObjectPath(OriginalObjectPath.GetAssetPath(), SubPathString.Left(DotAfterActorNameIndex))
```

<a id="sym-884369"></a>

## UE::LevelSnapshots::Private::IsPathToWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 59 · function

```
bool UE::LevelSnapshots::Private::IsPathToWorldObject(const FSoftObjectPath & OriginalObjectPath)
```

AST · строки 59–63

```
61 Объявляет — bool bDummy;
62 Возвращает ExtractActorFromPath(OriginalObjectPath, bDummy).IsSet()
```

<a id="sym-884370"></a>

## UE::LevelSnapshots::Private::FindDotAfterActorName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 65 · function

```
TOptional<int32> UE::LevelSnapshots::Private::FindDotAfterActorName(const FSoftObjectPath & OriginalObjectPath)
```

AST · строки 65–80

```
67 Объявляет — const static FString PersistentLevelString("PersistentLevel.");
68 Объявляет — const int32 PersistentLevelStringLength = PersistentLevelString.Len();
70 Объявляет — const FString& SubPathString = OriginalObjectPath.GetSubPathString();
71 Объявляет — const int32 IndexOfPersistentLevelInfo = SubPathString.Find(PersistentLevelString, ESearchCase::CaseSensitive);
72 Если (IndexOfPersistentLevelInfo == INDEX_NONE)
74   Возвращает {}
78 Объявляет — const int32 DotAfterActorNameIndex = SubPathString.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, IndexOfPersistentLevelInfo + PersistentLevelStringLength);
79 Возвращает DotAfterActorNameIndex != INDEX_NONE ? DotAfterActorNameIndex : TOptional<int32>()
```

<a id="sym-884371"></a>

## UE::LevelSnapshots::Private::FindSavedActorDataUsingObjectPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 82 · function

```
TOptional<TNonNullPtr<FActorSnapshotData>> UE::LevelSnapshots::Private::FindSavedActorDataUsingObjectPath(TMap<FSoftObjectPath,FActorSnapshotData> & ActorData,const FSoftObjectPath & OriginalObjectPath,bool & bIsPathToActorSubobject)
```

AST · строки 82–93

```
84 Объявляет — const TOptional<FSoftObjectPath> PathToActor = UE::LevelSnapshots::Private::ExtractActorFromPath(OriginalObjectPath, bIsPathToActorSubobject);
85 Если (!PathToActor.IsSet())
87   Возвращает {}
90 Объявляет — FActorSnapshotData* Result = ActorData.Find(*PathToActor);
91 Вызывает UE_CLOGF(Result == nullptr, LogLevelSnapshots, Warning, "Path %ls looks like an actor path but no data was saved for it. Maybe it was a reference to an auto-generated actor, e.g. a brush or volume present in all worlds by default?", *OriginalObjectPath.ToString())
92 Возвращает Result ? TOptional<TNonNullPtr<FActorSnapshotData>>(Result) : TOptional<TNonNullPtr<FActorSnapshotData>>()
```

<a id="sym-884372"></a>

## UE::LevelSnapshots::Private::SetActorInPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.cpp, строка 95 · function

```
FSoftObjectPath UE::LevelSnapshots::Private::SetActorInPath(AActor * NewActor,const FSoftObjectPath & OriginalObjectPath)
```

AST · строки 95–112

```
97 Объявляет — const static FString PersistentLevelString("PersistentLevel.");
98 Объявляет — const int32 PersistentLevelStringLength = PersistentLevelString.Len();
99 Объявляет — const FString& SubPathString = OriginalObjectPath.GetSubPathString();
100 Объявляет — const int32 IndexOfPersistentLevelInfo = SubPathString.Find(PersistentLevelString, ESearchCase::CaseSensitive);
101 Если (IndexOfPersistentLevelInfo == INDEX_NONE)
103   Возвращает {}
106 Объявляет — const int32 DotAfterActorNameIndex = SubPathString.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, IndexOfPersistentLevelInfo + PersistentLevelStringLength);
108 Объявляет — const FSoftObjectPath PathToNewActor(NewActor);
110 Объявляет — const FString PathAfterOriginalActor = SubPathString.Right(SubPathString.Len() - DotAfterActorNameIndex);
111 Возвращает FSoftObjectPath(PathToNewActor.GetAssetPath(), PathToNewActor.GetSubPathString() + PathAfterOriginalActor)
```

<a id="sym-884373"></a>

## UE::LevelSnapshots::Private::ExtractPathWithoutSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 14 · prototype

```
FSoftObjectPath UE::LevelSnapshots::Private::ExtractPathWithoutSubobjects(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0885.md#sym-884366)

Комментарий исходника

```
Given e.g. "/Game/MapName.MapName:PersistentLevel.StaticMeshActor_42.SomeComponent" returns everything before the colon, i.e. "/Game/MapName.MapName"
```

<a id="sym-884374"></a>

## UE::LevelSnapshots::Private::ExtractLastSubobjectName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 17 · prototype

```
FString UE::LevelSnapshots::Private::ExtractLastSubobjectName(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0885.md#sym-884367)

Комментарий исходника

```
Finds the last subobject name in the path
```

<a id="sym-884375"></a>

## UE::LevelSnapshots::Private::ExtractActorFromPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 20 · prototype

```
TOptional<FSoftObjectPath> UE::LevelSnapshots::Private::ExtractActorFromPath(const FSoftObjectPath & OriginalObjectPath,bool & bIsPathToActorSubobject)
```

[Разбор связанной реализации](symbols-0885.md#sym-884368)

Комментарий исходника

```
If path contains an actor, return subobject path to that actor.
```

<a id="sym-884376"></a>

## UE::LevelSnapshots::Private::IsPathToWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 23 · prototype

```
bool UE::LevelSnapshots::Private::IsPathToWorldObject(const FSoftObjectPath & OriginalObjectPath)
```

[Разбор связанной реализации](symbols-0885.md#sym-884369)

Комментарий исходника

```
Checks whether this is a soft object path to an object in an editor world
```

<a id="sym-884377"></a>

## UE::LevelSnapshots::Private::FindDotAfterActorName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 26 · prototype

```
TOptional<int32> UE::LevelSnapshots::Private::FindDotAfterActorName(const FSoftObjectPath & OriginalObjectPath)
```

[Разбор связанной реализации](symbols-0885.md#sym-884370)

Комментарий исходника

```
Given a path such as "/Game/MapName.MapName:PersistentLevel.StaticMeshActor_42.SomeComponent" returns the index of "S" in "SomeComponent"
```

<a id="sym-884378"></a>

## UE::LevelSnapshots::Private::FindSavedActorDataUsingObjectPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 32 · prototype

```
TOptional<TNonNullPtr<FActorSnapshotData>> UE::LevelSnapshots::Private::FindSavedActorDataUsingObjectPath(TMap<FSoftObjectPath,FActorSnapshotData> & ActorData,const FSoftObjectPath & OriginalObjectPath,bool & bIsPathToActorSubobject)
```

[Разбор связанной реализации](symbols-0885.md#sym-884371)

Комментарий исходника

```
If Path contains a path to an actor, returns that actor.
Example: /Game/MapName.MapName:PersistentLevel.StaticMeshActor_42.StaticMeshComponent returns StaticMeshActor_42's data
```

<a id="sym-884379"></a>

## UE::LevelSnapshots::Private::SetActorInPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SoftObjectPathUtil.h, строка 39 · prototype

```
FSoftObjectPath UE::LevelSnapshots::Private::SetActorInPath(AActor * NewActor,const FSoftObjectPath & OriginalObjectPath)
```

[Разбор связанной реализации](symbols-0885.md#sym-884372)

Комментарий исходника

```
Takes an existing path to an actor's subobjects and replaces the actor bit with the path to another actor.

E.g. /Game/MapName.MapName:PersistentLevel.StaticMeshActor_42.StaticMeshComponent could become /Game/MapName.MapName:PersistentLevel.SomeOtherActor.StaticMeshComponent
```

<a id="sym-884380"></a>

## FConditionalSortedScopedLog::FFormatLog::operator ()

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 9 · function

```
void FConditionalSortedScopedLog::FFormatLog::operator ()(FOutputDevice & OutputDevice,const FString & DisplayUnitsString,const FString & Title,const TArray<FLoggedItem> & SortedItems)
```

Границы Ctags · строки 9–20

```
11 Если (!Title.IsEmpty())
13   Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("%s"), *Title)
16 Перебор — for (const FLoggedItem& Item : SortedItems)
18   Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT( "\t%s - %6.3f %s" ), *Item.Value, Item.Key, *DisplayUnitsString)
```

<a id="sym-884381"></a>

## __anon20d83e000111::CreateCSVRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 24 · function

```
FString __anon20d83e000111::CreateCSVRow(const FString & String)
```

AST · строки 24–27

```
26 Возвращает FString::Printf(TEXT("\"%s\""), *String)
```

<a id="sym-884382"></a>

## __anon20d83e000111::CreateCSVRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 29 · function

```
FString __anon20d83e000111::CreateCSVRow(const FString & String,double Time,const FString & DisplayUnitsString)
```

AST · строки 29–32

```
31 Возвращает FString::Printf(TEXT("\"%32s\",\"%6.3f%s\""), *String, Time, *DisplayUnitsString)
```

<a id="sym-884383"></a>

## FConditionalSortedScopedLog::FFormatCSV::operator ()

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 35 · function

```
void FConditionalSortedScopedLog::FFormatCSV::operator ()(FOutputDevice & OutputDevice,const FString & DisplayUnitsString,const FString & Title,const TArray<FLoggedItem> & SortedItems)
```

Границы Ctags · строки 35–63

```
37 Объявляет — FString Result;
39 Если (!Title.IsEmpty())
41   Обновляет Result операцией += с CreateCSVRow(Title)
43   Если (SortedItems.Num())
45     Обновляет Result операцией += с "\n"
49 Объявляет — const int32 Num = SortedItems.Num();
50 Цикл — for (int32 i = 0; i < Num - 1; ++i)
52   Объявляет — const FLoggedItem& Item = SortedItems[i];
53   Обновляет Result операцией += с CreateCSVRow(Item.Value, Item.Key, DisplayUnitsString) + "\n"
56 Если (Num)
58   Объявляет — const FLoggedItem& LastItem = SortedItems[Num - 1];
59   Обновляет Result операцией += с CreateCSVRow(LastItem.Value, LastItem.Key, DisplayUnitsString)
62 Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("%s"), *Result)
```

<a id="sym-884384"></a>

## FConditionalSortedScopedLog::FConditionalSortedScopedLog

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 65 · function

```
FConditionalSortedScopedLog::FConditionalSortedScopedLog(bool bCondition,FString Title,FLogFormatter Formatter,FOutputDevice * OutputDevice,bool bLargeTimesFirst,bool bLogTotalTime,EScopeLogTimeUnits Units)
```

AST · строки 65–73

```
66 Инициализирует — : bCondition(bCondition) , LogTitle(Title) , bLargeTimesFirst(bLargeTimesFirst) , StartTime(bLogTotalTime ? FPlatformTime::Seconds() : 0.f) , Units(Units) , Formatter(Formatter) , Output(OutputDevice)
73 Пустое тело функции.
```

<a id="sym-884385"></a>

## FConditionalSortedScopedLog::~FConditionalSortedScopedLog

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 75 · function

```
FConditionalSortedScopedLog::~FConditionalSortedScopedLog()
```

AST · строки 75–96

```
77 Если (bCondition)
79   Если (bLargeTimesFirst)
81     Вызывает LoggedItems.Sort(TGreater<FLoggedItem>())
83   Иначе
85     Вызывает LoggedItems.Sort(TLess<FLoggedItem>())
88   Объявляет — const bool bLogTotalTime = StartTime != 0.0;
89   Если (bLogTotalTime)
91     Вызывает AddCustomMeasuredLogItem(TEXT("Total Time"), FPlatformTime::Seconds() - StartTime)
94   Вызывает Formatter(Output ? *Output : *GLog, GetDisplayUnitsString(), LogTitle, LoggedItems)
```

<a id="sym-884386"></a>

## FConditionalSortedScopedLog::AddScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 98 · function

```
FScopedLogItem FConditionalSortedScopedLog::AddScopedLogItem(FString Name,bool bItemLogCondition)
```

Возвращает результат FScopedLogItem с аргументами *this, bItemLogCondition, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FScopedLogItem(*this, bItemLogCondition, Name)
```

<a id="sym-884387"></a>

## FConditionalSortedScopedLog::AddCustomMeasuredLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 103 · function

```
void FConditionalSortedScopedLog::AddCustomMeasuredLogItem(FString Name,double Time)
```

AST · строки 103–106

```
105 Вызывает LoggedItems.Add(FLoggedItem(GetDisplayScopedTime(Time), Name))
```

<a id="sym-884388"></a>

## FConditionalSortedScopedLog::GetDisplayScopedTime

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 108 · function

```
double FConditionalSortedScopedLog::GetDisplayScopedTime(double InScopedTime) const
```

AST · строки 108–117

```
110 Выбор ветви — switch(Units)
112   Ветка EScopeLogTimeUnits::Seconds
112     Возвращает InScopedTime
113   Ветка EScopeLogTimeUnits::Milliseconds
114   Ветка default
115     Возвращает InScopedTime * 1000.0f
```

<a id="sym-884389"></a>

## FConditionalSortedScopedLog::GetDisplayUnitsString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 119 · function

```
FString FConditionalSortedScopedLog::GetDisplayUnitsString() const
```

AST · строки 119–128

```
121 Выбор ветви — switch (Units)
123   Ветка EScopeLogTimeUnits::Seconds
123     Возвращает TEXT("s")
124   Ветка EScopeLogTimeUnits::Milliseconds
125   Ветка default
126     Возвращает TEXT("ms")
```

<a id="sym-884390"></a>

## FScopedLogItem::FScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 130 · function

```
FScopedLogItem::FScopedLogItem(FConditionalSortedScopedLog & Container,bool bCondition,FString InName)
```

AST · строки 130–135

```
131 Инициализирует — : Container(Container) , bCondition(bCondition) , StartTime(bCondition ? FPlatformTime::Seconds() : 0.0) , Name(InName)
135 Пустое тело функции.
```

<a id="sym-884391"></a>

## FScopedLogItem::~FScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.cpp, строка 137 · function

```
FScopedLogItem::~FScopedLogItem()
```

AST · строки 137–144

```
139 Если (bCondition && Container.bCondition)
141   Объявляет — const double ScopedTime = FPlatformTime::Seconds() - StartTime;
142   Вызывает Container.AddCustomMeasuredLogItem(Name, ScopedTime)
```

<a id="sym-884392"></a>

## FConditionalSortedScopedLog::FFormatLog::operator ()

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 43 · prototype

```
void FConditionalSortedScopedLog::FFormatLog::operator ()(FOutputDevice & OutputDevice,const FString & DisplayUnitsString,const FString & Title,const TArray<FLoggedItem> & SortedItems)
```

[Разбор связанной реализации](symbols-0885.md#sym-884380)

<a id="sym-884393"></a>

## FConditionalSortedScopedLog::FFormatCSV::operator ()

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 48 · prototype

```
void FConditionalSortedScopedLog::FFormatCSV::operator ()(FOutputDevice & OutputDevice,const FString & DisplayUnitsString,const FString & Title,const TArray<FLoggedItem> & SortedItems)
```

[Разбор связанной реализации](symbols-0885.md#sym-884383)

<a id="sym-884394"></a>

## FConditionalSortedScopedLog::FConditionalSortedScopedLog

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 66 · prototype

```
FConditionalSortedScopedLog::FConditionalSortedScopedLog(bool bCondition,FString Title=FString (),FLogFormatter Formatter=FFormatLog (),FOutputDevice * OutputDevice=GLog,bool bLargeTimesFirst=true,bool bLogTotalTime=true,EScopeLogTimeUnits Units=EScopeLogTimeUnits::Milliseconds)
```

[Разбор связанной реализации](symbols-0885.md#sym-884384)

Комментарий исходника

```
@param bCondition Determines whether anything will be printed or not. Typical use case: this condition depends on a console variable.
@param Title This will be printed before the sorted list of items
@param bLargeTimesFirst Whether to sort descending or ascending
@param bLogTotalTime Whether to log the total time taken when this log is destroyed
@param Units Whether to use seconds or milliseconds when printing time information
@param Formatter Receives the final data and logs it. Useful for logging in a special format, such as
@param OutputDevice Where to print to
```

<a id="sym-884395"></a>

## FConditionalSortedScopedLog::~FConditionalSortedScopedLog

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 74 · prototype

```
FConditionalSortedScopedLog::~FConditionalSortedScopedLog()
```

[Разбор связанной реализации](symbols-0885.md#sym-884385)

<a id="sym-884396"></a>

## FConditionalSortedScopedLog::AddScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 78 · prototype

```
FScopedLogItem FConditionalSortedScopedLog::AddScopedLogItem(FString Name,bool bItemLogCondition=true)
```

[Разбор связанной реализации](symbols-0885.md#sym-884386)

Комментарий исходника

```
Adds a log item. When it goes out of scope, its time is automatically added to LoggedItems.
```

<a id="sym-884397"></a>

## FConditionalSortedScopedLog::AddCustomMeasuredLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 80 · function

```
void FConditionalSortedScopedLog::AddCustomMeasuredLogItem(bool bLogCondition,FString Name,double Time)
```

AST · строки 80–80

```
80 Если (bLogCondition)
80   Вызывает AddCustomMeasuredLogItem(Name, Time)
```

<a id="sym-884398"></a>

## FConditionalSortedScopedLog::AddCustomMeasuredLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 82 · prototype

```
void FConditionalSortedScopedLog::AddCustomMeasuredLogItem(FString Name,double Time)
```

[Разбор связанной реализации](symbols-0885.md#sym-884387)

Комментарий исходника

```
Adds a time you measured yourself
```

<a id="sym-884399"></a>

## FConditionalSortedScopedLog::GetDisplayScopedTime

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 86 · prototype

```
double FConditionalSortedScopedLog::GetDisplayScopedTime(double InScopedTime) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884388)

<a id="sym-884400"></a>

## FConditionalSortedScopedLog::GetDisplayUnitsString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 87 · prototype

```
FString FConditionalSortedScopedLog::GetDisplayUnitsString() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884389)

<a id="sym-884401"></a>

## FScopedLogItem::FScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 107 · prototype

```
FScopedLogItem::FScopedLogItem(FConditionalSortedScopedLog & Container,bool bCondition,FString InName)
```

[Разбор связанной реализации](symbols-0885.md#sym-884390)

<a id="sym-884402"></a>

## FScopedLogItem::~FScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 108 · prototype

```
FScopedLogItem::~FScopedLogItem()
```

[Разбор связанной реализации](symbols-0885.md#sym-884391)

<a id="sym-884403"></a>

## FScopedLogItem::FScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 110 · prototype

```
FScopedLogItem::FScopedLogItem(const FScopedLogItem &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-884404"></a>

## FScopedLogItem::FScopedLogItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 111 · prototype

```
FScopedLogItem::FScopedLogItem(FScopedLogItem &&)
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884405"></a>

## FScopedLogItem::operator =

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 112 · prototype

```
FScopedLogItem & FScopedLogItem::operator =(const FScopedLogItem &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-884406"></a>

## FScopedLogItem::operator =

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 113 · prototype

```
FScopedLogItem & FScopedLogItem::operator =(FScopedLogItem &&)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-884407"></a>

## FSortedScopedLog::FSortedScopedLog

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Util/SortedScopedLog.h, строка 128 · function

```
FSortedScopedLog::FSortedScopedLog(FString Name=FString (),FLogFormatter Formatter=FFormatLog (),FOutputDevice * OutputDevice=GLog,bool bLargeTimesFirst=true,bool bLogTotalTime=true,EScopeLogTimeUnits Units=EScopeLogTimeUnits::Milliseconds)
```

AST · строки 128–136

```
135 Инициализирует — : FConditionalSortedScopedLog(true, Name, Formatter, OutputDevice, bLargeTimesFirst, bLogTotalTime, Units)
136 Пустое тело функции.
```

<a id="sym-884408"></a>

## FActorSnapshotData::GetClassDataIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/ActorSnapshotData.h, строка 60 · function

```
UE::LevelSnapshots::FClassDataIndex FActorSnapshotData::GetClassDataIndex() const
```

AST · строки 60–60

```
60 Возвращает ClassIndex
```

<a id="sym-884409"></a>

## FClassSnapshotData::GetClassFlags

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/ClassSnapshotData.h, строка 44 · function

```
EObjectFlags FClassSnapshotData::GetClassFlags() const
```

AST · строки 44–44

```
44 Возвращает static_cast<EObjectFlags>(ClassFlags)
```

<a id="sym-884410"></a>

## FActorSnapshotHash::HasCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/Hashing/ActorSnapshotHash.h, строка 48 · function

```
bool FActorSnapshotHash::HasCrc32() const
```

Результат определяет оператор > для левого операнда MicroSecondsForCrc и правого операнда 0.0.

AST · строки 48–48

```
48 Возвращает MicroSecondsForCrc > 0.0
```

<a id="sym-884411"></a>

## FActorSnapshotHash::HasMD5

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/Hashing/ActorSnapshotHash.h, строка 49 · function

```
bool FActorSnapshotHash::HasMD5() const
```

AST · строки 49–54

```
51 Возвращает MicroSecondsForMD5 > 0.0 // Data saved before 5.2 can have 0.0 > MicroSecondsForMD5 but invalid MD5 because Serialize was not implemented correctly (see FSnapshotCustomVersion::FixActorHashSerialize) && MD5.IsValid()
```

<a id="sym-884412"></a>

## FActorSnapshotHash::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/Hashing/ActorSnapshotHash.h, строка 56 · prototype

```
bool FActorSnapshotHash::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0884.md#sym-883319)

<a id="sym-884413"></a>

## ULevelSnapshot::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 31 · prototype

```
ULevelSnapshot::DECLARE_DELEGATE_OneParam(FActorPathConsumer,const FSoftObjectPath &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorPathConsumer,const FSoftObjectPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-884414"></a>

## ULevelSnapshot::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 32 · prototype

```
ULevelSnapshot::DECLARE_DELEGATE_OneParam(FActorConsumer,AActor *)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorConsumer,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-884415"></a>

## ULevelSnapshot::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 33 · prototype

```
ULevelSnapshot::DECLARE_MULTICAST_DELEGATE(FSnapshotEvent)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FSnapshotEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-884416"></a>

## ULevelSnapshot::SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 36 · prototype

```
bool ULevelSnapshot::SnapshotWorld(UWorld * TargetWorld)
```

[Разбор связанной реализации](symbols-0884.md#sym-883359)

Комментарий исходника

```
Captures the current state of the given world.
```

<a id="sym-884417"></a>

## ULevelSnapshot::ApplySnapshotToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 39 · prototype

```
void ULevelSnapshot::ApplySnapshotToWorld(UWorld * TargetWorld,const FPropertySelectionMap & SelectionSet)
```

[Разбор связанной реализации](symbols-0884.md#sym-883356)

Комментарий исходника

```
Applies this snapshot to the given world. We assume the world matches. SelectionSet specifies which properties to roll back.
```

<a id="sym-884418"></a>

## ULevelSnapshot::HasChangedSinceSnapshotWasTaken

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 49 · prototype

```
bool ULevelSnapshot::HasChangedSinceSnapshotWasTaken(AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883360)

Комментарий исходника

```
Checks whether the given actor has changes to the snapshot version. First compares hashes and then proceeds comparing
property values.

In most cases, this function is faster than HasOriginalChangedPropertiesSinceSnapshotWasTaken because it tries to
slow calls to GetDeserializedActor by comparing hashes first.
```

<a id="sym-884419"></a>

## ULevelSnapshot::HasOriginalChangedPropertiesSinceSnapshotWasTaken

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 57 · prototype

```
bool ULevelSnapshot::HasOriginalChangedPropertiesSinceSnapshotWasTaken(AActor * SnapshotActor,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883362)

Комментарий исходника

```
Checks whether the original actor has any properties that changed since the snapshot was taken by comparing properties.

Use this function instead of HasChangedSinceSnapshotWasTaken if you've already called GetDeserializedActor. Otherwise
HasChangedSinceSnapshotWasTaken should be faster in most cases.
```

<a id="sym-884420"></a>

## ULevelSnapshot::GetActorLabel

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 60 · prototype

```
FString ULevelSnapshot::GetActorLabel(const FSoftObjectPath & OriginalActorPath) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883363)

Комментарий исходника

```
Gets the display label of the path of the actor. This is useful for the LS UI to display actor names, especially of removed actors.
```

<a id="sym-884421"></a>

## ULevelSnapshot::GetDeserializedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 63 · prototype

```
TOptional<TNonNullPtr<AActor>> ULevelSnapshot::GetDeserializedActor(const FSoftObjectPath & OriginalActorPath)
```

[Разбор связанной реализации](symbols-0884.md#sym-883364)

Комментарий исходника

```
Given an actor path in the world, gets the equivalent actor from the snapshot.
```

<a id="sym-884422"></a>

## ULevelSnapshot::GetActorClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 66 · prototype

```
TOptional<TNonNullPtr<UClass>> ULevelSnapshot::GetActorClass(const FSoftObjectPath & OriginalActorPath)
```

[Разбор связанной реализации](symbols-0884.md#sym-883365)

Комментарий исходника

```
Given an actor path in the world, gets its class from the snapshot.
```

<a id="sym-884423"></a>

## ULevelSnapshot::GetNumSavedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 69 · prototype

```
int32 ULevelSnapshot::GetNumSavedActors() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883366)

Комментарий исходника

```
Gets the number of actors saved by this snapshot.
```

<a id="sym-884424"></a>

## ULevelSnapshot::DiffWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 79 · prototype

```
void ULevelSnapshot::DiffWorld(UWorld * World,FActorPathConsumer HandleMatchedActor,FActorPathConsumer HandleRemovedActor,FActorConsumer HandleAddedActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883368)

Комментарий исходника

```
Compares this snapshot to the world and calls the appropriate callbacks:
@param World to check in
@param HandleMatchedActor Actor exists both in world and snapshot. Receives the original actor path.
@param HandleRemovedActor Actor exists in snapshot but not in world. Receives the original actor path.
@param HandleAddedActor Actor exists in world but not in snapshot. Receives reference to world actor.
```

<a id="sym-884425"></a>

## ULevelSnapshot::DiffWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 80 · prototype

```
void ULevelSnapshot::DiffWorld(UWorld * World,FActorConsumer HandleMatchedActor,FActorPathConsumer HandleRemovedActor,FActorConsumer HandleAddedActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883370)

<a id="sym-884426"></a>

## ULevelSnapshot::SetSnapshotName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 85 · prototype

```
void ULevelSnapshot::SetSnapshotName(const FName & InSnapshotName)
```

[Разбор связанной реализации](symbols-0884.md#sym-883374)

Комментарий исходника

```
Sets the name of this snapshot.
```

<a id="sym-884427"></a>

## ULevelSnapshot::SetSnapshotDescription

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 87 · prototype

```
void ULevelSnapshot::SetSnapshotDescription(const FString & InSnapshotDescription)
```

[Разбор связанной реализации](symbols-0884.md#sym-883375)

<a id="sym-884428"></a>

## ULevelSnapshot::GetMapPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 90 · function

```
FSoftObjectPath ULevelSnapshot::GetMapPath() const
```

AST · строки 90–90

```
90 Возвращает MapPath
```

<a id="sym-884429"></a>

## ULevelSnapshot::GetCaptureTime

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 92 · function

```
FDateTime ULevelSnapshot::GetCaptureTime() const
```

AST · строки 92–92

```
92 Возвращает CaptureTime
```

<a id="sym-884430"></a>

## ULevelSnapshot::GetSnapshotName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 94 · function

```
FName ULevelSnapshot::GetSnapshotName() const
```

AST · строки 94–94

```
94 Возвращает SnapshotName
```

<a id="sym-884431"></a>

## ULevelSnapshot::GetSnapshotDescription

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 96 · function

```
FString ULevelSnapshot::GetSnapshotDescription() const
```

AST · строки 96–96

```
96 Возвращает SnapshotDescription
```

<a id="sym-884432"></a>

## ULevelSnapshot::GetSerializedData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 98 · function

```
const FWorldSnapshotData & ULevelSnapshot::GetSerializedData() const
```

Границы Ctags · строки 98–98

```
98 Возвращает SerializedData
```

<a id="sym-884433"></a>

## ULevelSnapshot::GetCache

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 99 · function

```
const FSnapshotDataCache & ULevelSnapshot::GetCache() const
```

Границы Ctags · строки 99–99

```
99 Возвращает Cache
```

<a id="sym-884434"></a>

## ULevelSnapshot::OnPreApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 101 · function

```
FSnapshotEvent & ULevelSnapshot::OnPreApplySnapshot()
```

Границы Ctags · строки 101–101

```
101 Возвращает OnPreApplySnapshotDelegate
```

<a id="sym-884435"></a>

## ULevelSnapshot::OnPostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 102 · function

```
FSnapshotEvent & ULevelSnapshot::OnPostApplySnapshot()
```

Границы Ctags · строки 102–102

```
102 Возвращает OnPostApplySnapshotDelegate
```

<a id="sym-884436"></a>

## ULevelSnapshot::EnableDiffCacheSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 113 · function

```
void ULevelSnapshot::EnableDiffCacheSupport()
```

Выполняет присваивание bIsDiffCacheEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в bIsDiffCacheEnabled значение true
```

<a id="sym-884437"></a>

## ULevelSnapshot::ResetDiffCacheToUninitialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 116 · prototype

```
void ULevelSnapshot::ResetDiffCacheToUninitialized(TArrayView<AActor * > ModifiedActors)
```

[Разбор связанной реализации](symbols-0884.md#sym-883391)

Комментарий исходника

```
Clears the diff state of the actor. Designed to be called by the transaction system (or manually in non-editor builds if EnableDiffCacheSupport has been called).
```

<a id="sym-884438"></a>

## ULevelSnapshot::ResetDiffCacheToUninitialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 117 · prototype

```
void ULevelSnapshot::ResetDiffCacheToUninitialized(UObject * ModifiedObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883392)

<a id="sym-884439"></a>

## ULevelSnapshot::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 120 · prototype

```
void ULevelSnapshot::BeginDestroy()
```

[Разбор связанной реализации](symbols-0884.md#sym-883376)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884440"></a>

## ULevelSnapshot::GenerateDebugLogInfo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 125 · prototype

```
FString ULevelSnapshot::GenerateDebugLogInfo() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883377)

<a id="sym-884441"></a>

## ULevelSnapshot::EnsureWorldInitialised

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 127 · prototype

```
void ULevelSnapshot::EnsureWorldInitialised()
```

[Разбор связанной реализации](symbols-0884.md#sym-883380)

<a id="sym-884442"></a>

## ULevelSnapshot::DestroyWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 128 · prototype

```
void ULevelSnapshot::DestroyWorld()
```

[Разбор связанной реализации](symbols-0884.md#sym-883387)

<a id="sym-884443"></a>

## ULevelSnapshot::CleanUpWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 129 · prototype

```
void ULevelSnapshot::CleanUpWorld()
```

[Разбор связанной реализации](symbols-0884.md#sym-883388)

<a id="sym-884444"></a>

## ULevelSnapshot::ClearCache

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 130 · prototype

```
void ULevelSnapshot::ClearCache()
```

[Разбор связанной реализации](symbols-0884.md#sym-883389)

<a id="sym-884445"></a>

## ULevelSnapshot::RecreateSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/LevelSnapshot.h, строка 132 · prototype

```
void ULevelSnapshot::RecreateSnapshotWorld()
```

[Разбор связанной реализации](symbols-0884.md#sym-883390)

<a id="sym-884446"></a>

## FObjectSnapshotData::GetObjectFlags

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/ObjectSnapshotData.h, строка 21 · function

```
EObjectFlags FObjectSnapshotData::GetObjectFlags() const
```

AST · строки 21–21

```
21 Возвращает static_cast<EObjectFlags>(ObjectFlags)
```

<a id="sym-884447"></a>

## UE::LevelSnapshots::FSnapshotCustomVersion::FSnapshotCustomVersion

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotCustomVersion.h, строка 70 · prototype

```
UE::LevelSnapshots::FSnapshotCustomVersion::FSnapshotCustomVersion()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-884448"></a>

## FSnapshotDataCache::InitFor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotDataCache.h, строка 87 · function

```
void FSnapshotDataCache::InitFor(const FWorldSnapshotData & SnapshotData)
```

AST · строки 87–92

```
89 Объявляет — const int32 Size = SnapshotData.ClassData.Num();
90 Вызывает ArchetypeObjects.SetNum(Size)
91 Вызывает FallbackArchetypeData.SetNum(Size)
```

<a id="sym-884449"></a>

## FSnapshotDataCache::Reset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotDataCache.h, строка 94 · function

```
void FSnapshotDataCache::Reset()
```

AST · строки 94–100

```
96 Вызывает ActorCache.Reset()
97 Вызывает SubobjectCache.Reset()
98 Вызывает ArchetypeObjects.Reset()
99 Вызывает FallbackArchetypeData.Reset()
```

<a id="sym-884450"></a>

## FSnapshotFileVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 19 · prototype

```
void FSnapshotFileVersionInfo::Initialize()
```

[Разбор связанной реализации](symbols-0884.md#sym-883393)

Комментарий исходника

```
Initialize this version info from the compiled in data
```

<a id="sym-884451"></a>

## FSnapshotFileVersionInfo::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 21 · prototype

```
FString FSnapshotFileVersionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883394)

<a id="sym-884452"></a>

## FSnapshotEngineVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 43 · prototype

```
void FSnapshotEngineVersionInfo::Initialize(const FEngineVersion & InVersion)
```

[Разбор связанной реализации](symbols-0884.md#sym-883395)

Комментарий исходника

```
Initialize this version info from the given version
```

<a id="sym-884453"></a>

## FSnapshotEngineVersionInfo::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 45 · prototype

```
FString FSnapshotEngineVersionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883396)

<a id="sym-884454"></a>

## FSnapshotCustomVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 71 · prototype

```
void FSnapshotCustomVersionInfo::Initialize(const FCustomVersion & InVersion)
```

[Разбор связанной реализации](symbols-0884.md#sym-883397)

Комментарий исходника

```
Initialize this version info from the given version
```

<a id="sym-884455"></a>

## operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 73 · function

```
FArchive & operator <<(FArchive & Archive,FSnapshotCustomVersionInfo & VersionInfo)
```

Границы Ctags · строки 73–77

```
75 Операция — Archive << VersionInfo.FriendlyName
76 Возвращает Archive
```

<a id="sym-884456"></a>

## FSnapshotVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 99 · prototype

```
void FSnapshotVersionInfo::Initialize(bool bWithoutSnapshotVersion=false)
```

[Разбор связанной реализации](symbols-0884.md#sym-883398)

Комментарий исходника

```
Initialize this version info from the compiled in data
```

<a id="sym-884457"></a>

## FSnapshotVersionInfo::IsInitialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 100 · prototype

```
bool FSnapshotVersionInfo::IsInitialized() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883399)

<a id="sym-884458"></a>

## FSnapshotVersionInfo::ApplyToArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 102 · prototype

```
void FSnapshotVersionInfo::ApplyToArchive(FArchive & Archive) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883400)

<a id="sym-884459"></a>

## FSnapshotVersionInfo::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 104 · prototype

```
FString FSnapshotVersionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883401)

<a id="sym-884460"></a>

## FSnapshotVersionInfo::GetSnapshotCustomVersion

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SnapshotVersion.h, строка 107 · prototype

```
int32 FSnapshotVersionInfo::GetSnapshotCustomVersion() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883402)

Комментарий исходника

```
@return The saved version for this plugin or -1 if none is available.
```

<a id="sym-884461"></a>

## FSubobjectSnapshotData::MakeSkippedSubobjectData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SubobjectSnapshotData.h, строка 16 · function

```
FSubobjectSnapshotData FSubobjectSnapshotData::MakeSkippedSubobjectData()
```

AST · строки 16–21

```
18 Объявляет — FSubobjectSnapshotData Result;
19 Записывает в Result.bWasSkippedClass значение true
20 Возвращает Result
```

<a id="sym-884462"></a>

## FSubobjectSnapshotData::GetClassDataIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/SubobjectSnapshotData.h, строка 39 · function

```
UE::LevelSnapshots::FClassDataIndex FSubobjectSnapshotData::GetClassDataIndex() const
```

AST · строки 39–39

```
39 Возвращает ClassIndex
```

<a id="sym-884463"></a>

## FWorldSnapshotData::ForEachOriginalActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/WorldSnapshotData.h, строка 28 · prototype

```
void FWorldSnapshotData::ForEachOriginalActor(TFunctionRef<void (const FSoftObjectPath & ActorPath,const FActorSnapshotData & SavedData)> HandleOriginalActorPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-884464"></a>

## FWorldSnapshotData::HasMatchingSavedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/WorldSnapshotData.h, строка 29 · prototype

```
bool FWorldSnapshotData::HasMatchingSavedActor(const FSoftObjectPath & OriginalObjectPath) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883476)

<a id="sym-884465"></a>

## FWorldSnapshotData::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/WorldSnapshotData.h, строка 32 · prototype

```
bool FWorldSnapshotData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0884.md#sym-883484)

Комментарий исходника

```
~ Begin TStructOpsTypeTraits Interface
```

<a id="sym-884466"></a>

## FWorldSnapshotData::PostSerialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Data/WorldSnapshotData.h, строка 33 · prototype

```
void FWorldSnapshotData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0884.md#sym-883485)

<a id="sym-884467"></a>

## FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 23 · prototype

```
FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884468"></a>

## FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 24 · prototype

```
FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain(const FProperty * RootProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-883582)

<a id="sym-884469"></a>

## FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 25 · prototype

```
FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain(const FArchiveSerializedPropertyChain * ChainToLeaf,const FProperty * LeafProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-883583)

<a id="sym-884470"></a>

## FLevelSnapshotPropertyChain::MakeAppended

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 27 · prototype

```
FLevelSnapshotPropertyChain FLevelSnapshotPropertyChain::MakeAppended(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883584)

<a id="sym-884471"></a>

## FLevelSnapshotPropertyChain::AppendInline

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 28 · prototype

```
void FLevelSnapshotPropertyChain::AppendInline(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883585)

<a id="sym-884472"></a>

## FLevelSnapshotPropertyChain::FindPathToProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 31 · prototype

```
TOptional<FLevelSnapshotPropertyChain> FLevelSnapshotPropertyChain::FindPathToProperty(const FProperty * InLeafProperty,const UStruct * InStructToSearch,const bool bIncludeLeafPropertyInChain=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883586)

Комментарий исходника

```
Returns an FLevelSnapshotPropertyChain given a leaf property and a UScriptStruct or UClass.
```

<a id="sym-884473"></a>

## FLevelSnapshotPropertyChain::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 34 · prototype

```
FString FLevelSnapshotPropertyChain::ToString() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883588)

<a id="sym-884474"></a>

## FLevelSnapshotPropertyChain::EqualsSerializedProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 42 · prototype

```
bool FLevelSnapshotPropertyChain::EqualsSerializedProperty(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883589)

Комментарий исходника

```
Checks whether a given property being serialized corresponds to this chain.

@param ContainerChain The chain of properties to the most nested owning struct: See FArchive::GetSerializedPropertyChain.
@param LeafProperty The leaf property in the struct
```

<a id="sym-884475"></a>

## FLevelSnapshotPropertyChain::IsEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 44 · prototype

```
bool FLevelSnapshotPropertyChain::IsEmpty() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883590)

<a id="sym-884476"></a>

## FLevelSnapshotPropertyChain::operator ==

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 45 · prototype

```
bool FLevelSnapshotPropertyChain::operator ==(const FLevelSnapshotPropertyChain & InPropertyChain) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883591)

<a id="sym-884477"></a>

## FPropertySelection::FPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 51 · prototype

```
FPropertySelection::FPropertySelection()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884478"></a>

## FPropertySelection::FPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 52 · prototype

```
FPropertySelection::FPropertySelection(const FProperty * SingleProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-883592)

<a id="sym-884479"></a>

## FPropertySelection::FPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 54 · prototype

```
FPropertySelection::FPropertySelection(const TSet<const FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883593)

Комментарий исходника

```
Note: all properties must be root properties (i.e. not within structs or collections). Check yourself, this is not checked.
```

<a id="sym-884480"></a>

## FPropertySelection::ShouldSerializeProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 68 · prototype

```
bool FPropertySelection::ShouldSerializeProperty(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883594)

Комментарий исходника

```
Checks whether the given property should be serialized. It should be serialized if:
- IsPropertySelected() returns true on the property
- The property is inside of a collection for which IsPropertySelected() returns true
- The property is not part of a struct for which IsPropertySelected() returns true; this happens when a struct implements a custom serializer and pushes other structs.

As performance optimisation, we assume this function is called by FArchive::ShouldSkipProperty,
i.e. ShouldSerializeProperty would return true on the elements of ContainerChain.

@param ContainerChain The chain of properties to the most nested owning struct: See FArchive::GetSerializedPropertyChain.
@param LeafProperty The leaf property in the struct
```

<a id="sym-884481"></a>

## FPropertySelection::IsPropertySelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 75 · prototype

```
bool FPropertySelection::IsPropertySelected(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883595)

Комментарий исходника

```
Checks whether the given property is in this selection. When serializing, you probably want to be using ShouldSerializeProperty.

@param ContainerChain The chain of properties to the most nested owning struct: See FArchive::GetSerializedPropertyChain.
@param LeafProperty The leaf property in the struct
```

<a id="sym-884482"></a>

## FPropertySelection::IsEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 77 · prototype

```
bool FPropertySelection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883596)

<a id="sym-884483"></a>

## FPropertySelection::SetHasCustomSerializedSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 79 · function

```
void FPropertySelection::SetHasCustomSerializedSubobjects(bool bValue)
```

Выполняет присваивание bHasCustomSerializedSubobjects из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bHasCustomSerializedSubobjects значение bValue
```

<a id="sym-884484"></a>

## FPropertySelection::HasCustomSerializedSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 80 · function

```
bool FPropertySelection::HasCustomSerializedSubobjects() const
```

AST · строки 80–80

```
80 Возвращает bHasCustomSerializedSubobjects
```

<a id="sym-884485"></a>

## FPropertySelection::AddProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 82 · prototype

```
void FPropertySelection::AddProperty(const FLevelSnapshotPropertyChain & SelectedProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-883597)

<a id="sym-884486"></a>

## FPropertySelection::RemoveProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 83 · prototype

```
void FPropertySelection::RemoveProperty(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-883598)

<a id="sym-884487"></a>

## FPropertySelection::RemoveProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 85 · prototype

```
void FPropertySelection::RemoveProperty(FArchiveSerializedPropertyChain * ContainerChain)
```

[Разбор связанной реализации](symbols-0884.md#sym-883599)

<a id="sym-884488"></a>

## FPropertySelection::GetSelectedLeafProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 88 · prototype

```
const TArray<TFieldPath<FProperty>> & FPropertySelection::GetSelectedLeafProperties() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883600)

Комментарий исходника

```
Gets a flat list of all selected properties. The result contains no information what nested struct a property came from.
```

<a id="sym-884489"></a>

## FPropertySelection::GetSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 90 · prototype

```
const TArray<FLevelSnapshotPropertyChain> & FPropertySelection::GetSelectedProperties() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883601)

<a id="sym-884490"></a>

## FPropertySelection::FindPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelection.h, строка 94 · prototype

```
int32 FPropertySelection::FindPropertyChain(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883602)

<a id="sym-884491"></a>

## FPropertySelectionMap::AddDeletedActorToRespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 24 · prototype

```
void FPropertySelectionMap::AddDeletedActorToRespawn(const FSoftObjectPath & Original)
```

[Разбор связанной реализации](symbols-0884.md#sym-883603)

Комментарий исходника

```
Respawn the actor from the data in the snapshot.
```

<a id="sym-884492"></a>

## FPropertySelectionMap::RemoveDeletedActorToRespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 25 · prototype

```
void FPropertySelectionMap::RemoveDeletedActorToRespawn(const FSoftObjectPath & Original)
```

[Разбор связанной реализации](symbols-0884.md#sym-883604)

<a id="sym-884493"></a>

## FPropertySelectionMap::AddNewActorToDespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 28 · prototype

```
void FPropertySelectionMap::AddNewActorToDespawn(AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883605)

Комментарий исходника

```
Destroy the given actors when a snapshot is applied.
```

<a id="sym-884494"></a>

## FPropertySelectionMap::RemoveNewActorToDespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 29 · prototype

```
void FPropertySelectionMap::RemoveNewActorToDespawn(AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883606)

<a id="sym-884495"></a>

## FPropertySelectionMap::AddObjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 34 · prototype

```
bool FPropertySelectionMap::AddObjectProperties(UObject * WorldObject,const FPropertySelection & SelectedProperties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883607)

Комментарий исходника

```
Binds properties to an object which are supposed to be rolled back.
```

<a id="sym-884496"></a>

## FPropertySelectionMap::RemoveObjectPropertiesFromMap

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 35 · prototype

```
void FPropertySelectionMap::RemoveObjectPropertiesFromMap(UObject * WorldObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883610)

<a id="sym-884497"></a>

## FPropertySelectionMap::MarkSubobjectForRestoringReferencesButSkipProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 49 · prototype

```
void FPropertySelectionMap::MarkSubobjectForRestoringReferencesButSkipProperties(UObject * WorldSubbject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883608)

Комментарий исходника

```
Tracks a subobject so we only restore references pointing to it but not serialize its properties.

When applying a snapshot to world and resolving subobjects, it is unclear whether a resolved references is either
	1. a reference to a preexisting, valid subobject: for it we use only restored selected properties.
	2. a reference to an old, deleted subobject which still exists in memory: for it we restore all properties.

See SnapshotUtil::Object::ResolveObjectDependencyForEditorWorld for more info.
```

<a id="sym-884498"></a>

## FPropertySelectionMap::IsSubobjectMarkedForReferenceRestorationOnly

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 50 · prototype

```
bool FPropertySelectionMap::IsSubobjectMarkedForReferenceRestorationOnly(const FSoftObjectPath & WorldSubobjectPath) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883609)

<a id="sym-884499"></a>

## FPropertySelectionMap::AddComponentSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 53 · prototype

```
void FPropertySelectionMap::AddComponentSelection(AActor * EditorWorldActor,const UE::LevelSnapshots::FAddedAndRemovedComponentInfo & ComponentSelection)
```

[Разбор связанной реализации](symbols-0884.md#sym-883611)

<a id="sym-884500"></a>

## FPropertySelectionMap::RemoveComponentSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 54 · prototype

```
void FPropertySelectionMap::RemoveComponentSelection(AActor * EditorWorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883612)

<a id="sym-884501"></a>

## FPropertySelectionMap::AddCustomEditorSubobjectToRecreate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 59 · prototype

```
void FPropertySelectionMap::AddCustomEditorSubobjectToRecreate(UObject * EditorWorldOwner,UObject * SnapshotSubobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883613)

Комментарий исходника

```
Recreate a Custom subobject that exists in snapshot world but is missing from editor world. Used for subobjects discovered via ICustomObjectSnapshotSerializer
```

<a id="sym-884502"></a>

## FPropertySelectionMap::RemoveCustomEditorSubobjectToRecreate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 60 · prototype

```
void FPropertySelectionMap::RemoveCustomEditorSubobjectToRecreate(UObject * EditorWorldOwner,UObject * SnapshotSubobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883614)

<a id="sym-884503"></a>

## FPropertySelectionMap::GetObjectSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 64 · prototype

```
UE::LevelSnapshots::FRestorableObjectSelection FPropertySelectionMap::GetObjectSelection(const FSoftObjectPath & EditorWorldObject) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883615)

<a id="sym-884504"></a>

## FPropertySelectionMap::GetKeys

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 65 · prototype

```
TArray<FSoftObjectPath> FPropertySelectionMap::GetKeys() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883616)

<a id="sym-884505"></a>

## FPropertySelectionMap::ForEachModifiedObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 66 · prototype

```
void FPropertySelectionMap::ForEachModifiedObject(TFunctionRef<void (const FSoftObjectPath &)> Callback) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883617)

<a id="sym-884506"></a>

## FPropertySelectionMap::HasAnyModifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 67 · prototype

```
bool FPropertySelectionMap::HasAnyModifiedActors() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883620)

<a id="sym-884507"></a>

## FPropertySelectionMap::HasChanges

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 69 · prototype

```
bool FPropertySelectionMap::HasChanges(AActor * EditorWorldActor) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883621)

<a id="sym-884508"></a>

## FPropertySelectionMap::HasChanges

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 70 · prototype

```
bool FPropertySelectionMap::HasChanges(UActorComponent * EditorWorldComponent) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883622)

<a id="sym-884509"></a>

## FPropertySelectionMap::HasChanges

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 71 · prototype

```
bool FPropertySelectionMap::HasChanges(UObject * EditorWorldObject) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883623)

<a id="sym-884510"></a>

## FPropertySelectionMap::GetKeyCount

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 73 · function

```
int32 FPropertySelectionMap::GetKeyCount() const
```

Возвращает результат EditorWorldObjectToSelectedProperties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает EditorWorldObjectToSelectedProperties.Num()
```

<a id="sym-884511"></a>

## FPropertySelectionMap::GetDeletedActorsToRespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 74 · function

```
const TSet<FSoftObjectPath> & FPropertySelectionMap::GetDeletedActorsToRespawn() const
```

Границы Ctags · строки 74–74

```
74 Возвращает DeletedActorsToRespawn
```

<a id="sym-884512"></a>

## FPropertySelectionMap::GetNewActorsToDespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 75 · function

```
const TSet<TWeakObjectPtr<AActor>> & FPropertySelectionMap::GetNewActorsToDespawn() const
```

Границы Ctags · строки 75–75

```
75 Возвращает NewActorsToDespawn
```

<a id="sym-884513"></a>

## FPropertySelectionMap::Empty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 77 · prototype

```
void FPropertySelectionMap::Empty(bool bCanShrink=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883624)

<a id="sym-884514"></a>

## FPropertySelectionMap::GetDirectSubobjectsWithProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/PropertySelectionMap.h, строка 80 · prototype

```
TArray<UObject * > FPropertySelectionMap::GetDirectSubobjectsWithProperties(UObject * Root) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883625)

Комментарий исходника

```
Gets the direct subobjects of root that have selected properties. You can recursively call this function with the element of the result array.
```

<a id="sym-884515"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::FRestorableObjectSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/RestorableObjectSelection.h, строка 25 · function

```
UE::LevelSnapshots::FRestorableObjectSelection::FRestorableObjectSelection(const FSoftObjectPath & ObjectPath,const FPropertySelectionMap & Owner)
```

AST · строки 25–29

```
26 Инициализирует — : ObjectPath(ObjectPath), Owner(Owner)
29 Пустое тело функции.
```

<a id="sym-884516"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::GetPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/RestorableObjectSelection.h, строка 33 · prototype

```
const FPropertySelection * UE::LevelSnapshots::FRestorableObjectSelection::GetPropertySelection() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883626)

<a id="sym-884517"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::GetComponentSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/RestorableObjectSelection.h, строка 34 · prototype

```
const FAddedAndRemovedComponentInfo * UE::LevelSnapshots::FRestorableObjectSelection::GetComponentSelection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-884518"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::GetCustomSubobjectSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Filtering/RestorableObjectSelection.h, строка 35 · prototype

```
const FCustomSubobjectRestorationInfo * UE::LevelSnapshots::FRestorableObjectSelection::GetCustomSubobjectSelection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-884519"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 37 · function

```
ILevelSnapshotsModule & UE::LevelSnapshots::ILevelSnapshotsModule::Get()
```

Границы Ctags · строки 37–40

```
39 Возвращает FModuleManager::Get().GetModuleChecked<ILevelSnapshotsModule>("LevelSnapshots")
```

<a id="sym-884520"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::IsAvailable

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 42 · function

```
bool UE::LevelSnapshots::ILevelSnapshotsModule::IsAvailable()
```

AST · строки 42–45

```
44 Возвращает FModuleManager::Get().IsModuleLoaded("LevelSnapshots")
```

<a id="sym-884521"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 48 · prototype

```
UE::LevelSnapshots::ILevelSnapshotsModule::DECLARE_EVENT_OneParam(ILevelSnapshotsModule,FPreTakeSnapshotEvent,const FPreTakeSnapshotEventData &)
```

Явное объявление · строки 48–48

```
Объявляет событие. Аргументы объявления — (ILevelSnapshotsModule,FPreTakeSnapshotEvent,const FPreTakeSnapshotEventData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884522"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::OnPreTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 50 · function

```
FPreTakeSnapshotEvent & UE::LevelSnapshots::ILevelSnapshotsModule::OnPreTakeSnapshot()
```

Границы Ctags · строки 50–50

```
50 Возвращает PreTakeSnapshot
```

<a id="sym-884523"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 52 · prototype

```
UE::LevelSnapshots::ILevelSnapshotsModule::DECLARE_EVENT_OneParam(ILevelSnapshotsModule,FPostTakeSnapshotEvent,const FPostTakeSnapshotEventData &)
```

Явное объявление · строки 52–52

```
Объявляет событие. Аргументы объявления — (ILevelSnapshotsModule,FPostTakeSnapshotEvent,const FPostTakeSnapshotEventData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884524"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::OnPostTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 54 · function

```
FPostTakeSnapshotEvent & UE::LevelSnapshots::ILevelSnapshotsModule::OnPostTakeSnapshot()
```

Границы Ctags · строки 54–54

```
54 Возвращает PostTakeSnapshot
```

<a id="sym-884525"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 57 · prototype

```
UE::LevelSnapshots::ILevelSnapshotsModule::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanTakeSnapshot,const FPreTakeSnapshotEventData &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanTakeSnapshot,const FPreTakeSnapshotEventData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-884526"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::AddCanTakeSnapshotDelegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 59 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::AddCanTakeSnapshotDelegate(FName DelegateName,FCanTakeSnapshot Delegate)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884527"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RemoveCanTakeSnapshotDelegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 62 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RemoveCanTakeSnapshotDelegate(FName DelegateName)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884528"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::CanTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 65 · prototype

```
bool UE::LevelSnapshots::ILevelSnapshotsModule::CanTakeSnapshot(const FPreTakeSnapshotEventData & Event) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884529"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::AddSkippedSubobjectClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 69 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::AddSkippedSubobjectClasses(const TSet<UClass * > & Classes)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884530"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RemoveSkippedSubobjectClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 70 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RemoveSkippedSubobjectClasses(const TSet<UClass * > & Classes)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884531"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 74 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterRestorabilityOverrider(TSharedRef<ISnapshotRestorabilityOverrider> Overrider)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884532"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 76 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterRestorabilityOverrider(const TSharedRef<ISnapshotRestorabilityOverrider> & Overrider)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884533"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 80 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterPropertyComparer(UClass * Class,TSharedRef<IPropertyComparer> Comparer)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884534"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 81 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterPropertyComparer(UClass * Class,const TSharedRef<IPropertyComparer> & Comparer)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884535"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterCustomObjectSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 92 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterCustomObjectSerializer(UClass * Class,TSharedRef<ICustomObjectSnapshotSerializer> CustomSerializer,bool bIncludeBlueprintChildClasses=true)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884536"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterCustomObjectSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 93 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterCustomObjectSerializer(UClass * Class)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884537"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterGlobalActorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 97 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterGlobalActorFilter(TSharedRef<IActorSnapshotFilter> Filter)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884538"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterGlobalActorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 98 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterGlobalActorFilter(const TSharedRef<IActorSnapshotFilter> & Filter)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884539"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterSnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 102 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterSnapshotLoader(TSharedRef<ISnapshotLoader> Loader)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884540"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterSnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 103 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterSnapshotLoader(const TSharedRef<ISnapshotLoader> & Loader)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884541"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 107 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterRestorationListener(TSharedRef<IRestorationListener> Listener)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884542"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 108 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterRestorationListener(const TSharedRef<IRestorationListener> & Listener)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884543"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterTakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 112 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterTakeSnapshotListener(TSharedRef<ITakeSnapshotListener> Extender)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884544"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterTakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 113 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterTakeSnapshotListener(const TSharedRef<ITakeSnapshotListener> & Listener)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884545"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RegisterSnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 117 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RegisterSnapshotFilterExtender(TSharedRef<ISnapshotFilterExtender> Extender)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884546"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterSnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 118 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::UnregisterSnapshotFilterExtender(const TSharedRef<ISnapshotFilterExtender> & Listener)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884547"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::AddExplicitilySupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 125 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::AddExplicitilySupportedProperties(const TSet<const FProperty * > & Properties)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884548"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RemoveAdditionallySupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 126 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RemoveAdditionallySupportedProperties(const TSet<const FProperty * > & Properties)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884549"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::AddExplicitlyUnsupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 132 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::AddExplicitlyUnsupportedProperties(const TSet<const FProperty * > & Properties)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884550"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RemoveExplicitlyUnsupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 133 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RemoveExplicitlyUnsupportedProperties(const TSet<const FProperty * > & Properties)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884551"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::AddSkippedClassDefault

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 149 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::AddSkippedClassDefault(const UClass * Class)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884552"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::RemoveSkippedClassDefault

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 150 · prototype

```
void UE::LevelSnapshots::ILevelSnapshotsModule::RemoveSkippedClassDefault(const UClass * Class)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884553"></a>

## UE::LevelSnapshots::ILevelSnapshotsModule::ShouldSkipClassDefaultSerialization

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/ILevelSnapshotsModule.h, строка 151 · prototype

```
bool UE::LevelSnapshots::ILevelSnapshotsModule::ShouldSkipClassDefaultSerialization(const UClass * Class) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884554"></a>

## ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 47 · prototype

```
ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPreTakeSnapshotEvent,const FPreTakeSnapshotEventData_Blueprint &,EventData)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreTakeSnapshotEvent,const FPreTakeSnapshotEventData_Blueprint &,EventData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-884555"></a>

## ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 52 · prototype

```
ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPostTakeSnapshotEvent,const FPostTakeSnapshotEventData_Blueprint &,EventData)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostTakeSnapshotEvent,const FPostTakeSnapshotEventData_Blueprint &,EventData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-884556"></a>

## ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 57 · prototype

```
ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPreApplySnapshotEvent,const FPreApplySnapshotEventData_Blueprint &,EventData)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreApplySnapshotEvent,const FPreApplySnapshotEventData_Blueprint &,EventData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-884557"></a>

## ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 62 · prototype

```
ULevelSnapshotsEngineSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPostApplySnapshotEvent,const FPostApplySnapshotEventData_Blueprint &,EventData)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostApplySnapshotEvent,const FPostApplySnapshotEventData_Blueprint &,EventData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-884558"></a>

## ULevelSnapshotsEngineSubsystem::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 68 · prototype

```
void ULevelSnapshotsEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0884.md#sym-883649)

Комментарий исходника

```
~ Begin USubsystem Interface
```

<a id="sym-884559"></a>

## ULevelSnapshotsEngineSubsystem::Deinitialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 69 · prototype

```
void ULevelSnapshotsEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0884.md#sym-883650)

<a id="sym-884560"></a>

## ULevelSnapshotsEngineSubsystem::HandleOnPreTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 77 · prototype

```
void ULevelSnapshotsEngineSubsystem::HandleOnPreTakeSnapshot(const UE::LevelSnapshots::FPreTakeSnapshotEventData & EventData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883651)

<a id="sym-884561"></a>

## ULevelSnapshotsEngineSubsystem::HandleOnPostTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsEngineSubsystem.h, строка 78 · prototype

```
void ULevelSnapshotsEngineSubsystem::HandleOnPostTakeSnapshot(const UE::LevelSnapshots::FPostTakeSnapshotEventData & EventData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883652)

<a id="sym-884562"></a>

## ULevelSnapshotsFilteringLibrary::DiffAndFilterSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFilteringLibrary.h, строка 24 · prototype

```
FPropertySelectionMap ULevelSnapshotsFilteringLibrary::DiffAndFilterSnapshot(UWorld * InWorld,ULevelSnapshot * InSnapshot,const ULevelSnapshotFilter * Filter=nullptr)
```

[Разбор связанной реализации](symbols-0884.md#sym-883653)

Комментарий исходника

```
Diffs the snapshot with the given world and returns the changes that pass the filter.
```

<a id="sym-884563"></a>

## ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFilteringLibrary.h, строка 30 · prototype

```
void ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties(ULevelSnapshot * Snapshot,FPropertySelectionMap & MapToAddTo,AActor * WorldActor,AActor * DeserializedSnapshotActor,const ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883654)

Комментарий исходника

```
Goes through the properties of the actors and their components calling IsPropertyValid on them.
This function does not recursively check object references, e.g. 'Instanced' uproperties. These properties are currently unsupported by the snapshot framework.
```

<a id="sym-884564"></a>

## ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFunctionLibrary.h, строка 19 · prototype

```
ULevelSnapshot * ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot(const UObject * WorldContextObject,const FName NewSnapshotName="NewLevelSnapshot",const FString Description="")
```

[Разбор связанной реализации](symbols-0884.md#sym-883655)

<a id="sym-884565"></a>

## ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot_Internal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFunctionLibrary.h, строка 21 · prototype

```
ULevelSnapshot * ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot_Internal(const UObject * WorldContextObject,const FName NewSnapshotName="NewLevelSnapshot",UPackage * InPackage=nullptr,const FString Description="")
```

[Разбор связанной реализации](symbols-0884.md#sym-883656)

<a id="sym-884566"></a>

## ULevelSnapshotsFunctionLibrary::ApplySnapshotToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFunctionLibrary.h, строка 25 · prototype

```
void ULevelSnapshotsFunctionLibrary::ApplySnapshotToWorld(const UObject * WorldContextObject,ULevelSnapshot * Snapshot,ULevelSnapshotFilter * OptionalFilter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883657)

Комментарий исходника

```
Applies the snapshot to the world. If no filter is specified, the entire snapshot is applied.
```

<a id="sym-884567"></a>

## ULevelSnapshotsFunctionLibrary::ApplyFilterToFindSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFunctionLibrary.h, строка 32 · prototype

```
void ULevelSnapshotsFunctionLibrary::ApplyFilterToFindSelectedProperties(ULevelSnapshot * Snapshot,FPropertySelectionMap & MapToAddTo,AActor * WorldActor,AActor * DeserializedSnapshotActor,const ULevelSnapshotFilter * Filter,bool bAllowUnchangedProperties=false,bool bAllowNonEditableProperties=false)
```

[Разбор связанной реализации](symbols-0884.md#sym-883658)

Комментарий исходника

```
Goes through the properties of the actors and their components calling IsPropertyValid on them.
This function does not recursively check object references, e.g. 'Instanced' uproperties. These properties are currently unsupported by the snapshot framework.
```

<a id="sym-884568"></a>

## ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsFunctionLibrary.h, строка 51 · prototype

```
void ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair(ULevelSnapshot * Snapshot,UObject * SnapshotRootObject,UObject * WorldRootObject,TFunctionRef<void (UObject * SnapshotSubobject,UObject * EditorWorldSubobject)> HandleCustomSubobjectPair,TFunctionRef<void (UObject * UnmatchedSnapshotSubobject)> HandleUnmatchedSnapshotSubobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883659)

Комментарий исходника

```
Recursively gets all subobjects which should be serialized using an ICustomObjectSnapshotSerializer implementation from an external module.

@param Snapshot The snapshot in which to look
@param SnapshotRootObject Snapshot version of the object to look in. Either an actor, component, or a custom serialized subobject.
@param WorldRootObject Editor version of the object to look in. Either an actor, component, or a custom serialized subobject.
@param HandleCustomSubobjectPair Called when two custom subobjects are matched
@param HandleUnmatchedSnapshotSubobject Called when a custom snapshot subobject exists but no corresponding editor subobject exists
```

<a id="sym-884569"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/LevelSnapshotsLog.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogLevelSnapshots,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-884570"></a>

## UE::LevelSnapshots::GetParentProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 17 · prototype

```
FProperty * UE::LevelSnapshots::GetParentProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883792)

<a id="sym-884571"></a>

## UE::LevelSnapshots::IsPropertyContainer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 20 · prototype

```
bool UE::LevelSnapshots::IsPropertyContainer(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883793)

Комментарий исходника

```
Returns true if the property is a struct, map, array, set, etc
```

<a id="sym-884572"></a>

## UE::LevelSnapshots::IsPropertyCollection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 22 · prototype

```
bool UE::LevelSnapshots::IsPropertyCollection(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883794)

Комментарий исходника

```
Returns true if the property is a set, array, map, etc but NOT a struct
```

<a id="sym-884573"></a>

## UE::LevelSnapshots::IsPropertyInContainer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 25 · prototype

```
bool UE::LevelSnapshots::IsPropertyInContainer(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883795)

Комментарий исходника

```
Is the property an element of a struct, set, array, map, etc
```

<a id="sym-884574"></a>

## UE::LevelSnapshots::IsPropertyInCollection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 27 · prototype

```
bool UE::LevelSnapshots::IsPropertyInCollection(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883796)

Комментарий исходника

```
Is the property an element of a set, array, map, etc
```

<a id="sym-884575"></a>

## UE::LevelSnapshots::IsPropertyInStruct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 29 · prototype

```
bool UE::LevelSnapshots::IsPropertyInStruct(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883797)

<a id="sym-884576"></a>

## UE::LevelSnapshots::IsPropertyInMap

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 31 · prototype

```
bool UE::LevelSnapshots::IsPropertyInMap(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883798)

<a id="sym-884577"></a>

## UE::LevelSnapshots::IsPropertyComponentOrSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 34 · prototype

```
bool UE::LevelSnapshots::IsPropertyComponentOrSubobject(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883799)

Комментарий исходника

```
A quick property flag check. Assumes the property flags are properly set/deserialized
```

<a id="sym-884578"></a>

## UE::LevelSnapshots::UpdateDecimalComparisionPrecision

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 36 · prototype

```
void UE::LevelSnapshots::UpdateDecimalComparisionPrecision(float FloatPrecision,double DoublePrecision)
```

[Разбор связанной реализации](symbols-0884.md#sym-883800)

<a id="sym-884579"></a>

## UE::LevelSnapshots::AreNumericPropertiesNearlyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/PropertyInfoHelpers.h, строка 37 · prototype

```
bool UE::LevelSnapshots::AreNumericPropertiesNearlyEqual(const FNumericProperty * Property,const void * ValuePtrA,const void * ValuePtrB)
```

[Разбор связанной реализации](symbols-0884.md#sym-883801)

<a id="sym-884580"></a>

## UE::LevelSnapshots::FClassRestorationSkipper::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/ClassRestorationSkipper.h, строка 16 · function

```
UE::LevelSnapshots::FClassRestorationSkipper::DECLARE_DELEGATE_RetVal(const FSkippedClassList &,FGetSkippedClassList)
```

Границы Ctags · строки 16–23

```
22 Вызывает check(SkippedClassListCallback.IsBound())
```

<a id="sym-884581"></a>

## UE::LevelSnapshots::FClassRestorationSkipper::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/ClassRestorationSkipper.h, строка 26 · prototype

```
ERestorabilityOverride UE::LevelSnapshots::FClassRestorationSkipper::IsActorDesirableForCapture(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883936)

Комментарий исходника

```
~ Begin ISnapshotRestorabilityOverrider Interface
```

<a id="sym-884582"></a>

## UE::LevelSnapshots::FClassRestorationSkipper::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/ClassRestorationSkipper.h, строка 27 · prototype

```
ERestorabilityOverride UE::LevelSnapshots::FClassRestorationSkipper::IsComponentDesirableForCapture(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0884.md#sym-883937)

<a id="sym-884583"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::FFilterResultData::FFilterResultData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 69 · prototype

```
UE::LevelSnapshots::IActorSnapshotFilter::FFilterResultData::FFilterResultData()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884584"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::FFilterResultData::FFilterResultData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 70 · function

```
UE::LevelSnapshots::IActorSnapshotFilter::FFilterResultData::FFilterResultData(EFilterResult Result,FText ExclusionReason=FText::GetEmpty ())
```

AST · строки 70–70

```
70 Инициализирует — : InclusionResult(Result), ExclusionReason(MoveTemp(ExclusionReason))
70 Пустое тело функции.
```

<a id="sym-884585"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::CanModifyMatchedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 74 · function

```
FFilterResultData UE::LevelSnapshots::IActorSnapshotFilter::CanModifyMatchedActor(const FCanModifyMatchedActorParams & Params)
```

AST · строки 74–74

```
74 Возвращает EFilterResult::DoNotCare
```

<a id="sym-884586"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::CanRecreateMissingActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 77 · function

```
FFilterResultData UE::LevelSnapshots::IActorSnapshotFilter::CanRecreateMissingActor(const FCanRecreateActorParams & Params)
```

AST с фрагментами · строки 77–82

```
79 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CanRecreateActor(Params);
81 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-884587"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::CanDeleteNewActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 85 · function

```
FFilterResultData UE::LevelSnapshots::IActorSnapshotFilter::CanDeleteNewActor(const AActor * EditorActor)
```

AST с фрагментами · строки 85–90

```
87 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CanDeleteActor(EditorActor);
89 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-884588"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::CanRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 95 · function

```
EFilterResult UE::LevelSnapshots::IActorSnapshotFilter::CanRecreateActor(const FCanRecreateActorParams & Params)
```

AST · строки 95–95

```
95 Возвращает EFilterResult::DoNotCare
```

<a id="sym-884589"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::CanDeleteActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 99 · function

```
EFilterResult UE::LevelSnapshots::IActorSnapshotFilter::CanDeleteActor(const AActor * EditorActor)
```

AST · строки 99–99

```
99 Возвращает EFilterResult::DoNotCare
```

<a id="sym-884590"></a>

## UE::LevelSnapshots::IActorSnapshotFilter::~IActorSnapshotFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IActorSnapshotFilter.h, строка 102 · prototype

```
UE::LevelSnapshots::IActorSnapshotFilter::~IActorSnapshotFilter()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884591"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 41 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-884592"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 57 · function

```
UObject * UE::LevelSnapshots::ICustomObjectSnapshotSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 57–58

```
58 Вызывает checkf(false, TEXT("If you register subobjects in OnTakeSnapshot, you must implement this function."))
58 Возвращает nullptr
```

<a id="sym-884593"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 72 · function

```
UObject * UE::LevelSnapshots::ICustomObjectSnapshotSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 72–73

```
73 Вызывает checkf(false, TEXT("If you register subobjects in OnTakeSnapshot, you must implement this function."))
73 Возвращает nullptr
```

<a id="sym-884594"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 84 · function

```
UObject * UE::LevelSnapshots::ICustomObjectSnapshotSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 84–85

```
85 Вызывает checkf(false, TEXT("If you register subobjects in OnTakeSnapshot, you must implement this function."))
85 Возвращает nullptr
```

<a id="sym-884595"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::OnPostSerializeSnapshotSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 90 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::OnPostSerializeSnapshotSubobject(UObject * Subobject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-884596"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::OnPostSerializeEditorSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 93 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::OnPostSerializeEditorSubobject(UObject * Subobject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-884597"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PreApplyToSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 98 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PreApplyToSnapshotObject(UObject * Object,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-884598"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PostApplyToSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 101 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PostApplyToSnapshotObject(UObject * Object,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-884599"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PreApplyToEditorObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 106 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PreApplyToEditorObject(UObject * Object,const ICustomSnapshotSerializationData & DataStorage,const FPropertySelectionMap & SelectionMap)
```

Передаёт управление PreApplyToSnapshotObject с аргументами Object, DataStorage. Сам вызов записан как отдельная инструкция.

AST · строки 106–110

```
109 Вызывает PreApplyToSnapshotObject(Object, DataStorage)
```

<a id="sym-884600"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PostApplyToEditorObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 113 · function

```
void UE::LevelSnapshots::ICustomObjectSnapshotSerializer::PostApplyToEditorObject(UObject * Object,const ICustomSnapshotSerializationData & DataStorage,const FPropertySelectionMap & SelectionMap)
```

Передаёт управление PostApplyToSnapshotObject с аргументами Object, DataStorage. Сам вызов записан как отдельная инструкция.

AST · строки 113–117

```
116 Вызывает PostApplyToSnapshotObject(Object, DataStorage)
```

<a id="sym-884601"></a>

## UE::LevelSnapshots::ICustomObjectSnapshotSerializer::~ICustomObjectSnapshotSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ICustomObjectSnapshotSerializer.h, строка 120 · prototype

```
UE::LevelSnapshots::ICustomObjectSnapshotSerializer::~ICustomObjectSnapshotSerializer()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884602"></a>

## UE::LevelSnapshots::IPropertyComparer::~IPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IPropertyComparer.h, строка 34 · prototype

```
UE::LevelSnapshots::IPropertyComparer::~IPropertyComparer()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884603"></a>

## UE::LevelSnapshots::IPropertyComparer::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IPropertyComparer.h, строка 41 · function

```
EPropertyComparison UE::LevelSnapshots::IPropertyComparer::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

AST · строки 41–41

```
41 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-884604"></a>

## UE::LevelSnapshots::FRestorationListenerBaseParams::FRestorationListenerBaseParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 24 · function

```
UE::LevelSnapshots::FRestorationListenerBaseParams::FRestorationListenerBaseParams(const FPropertySelectionMap & SelectedProperties)
```

AST · строки 24–26

```
25 Инициализирует — : SelectedProperties(SelectedProperties)
26 Пустое тело функции.
```

<a id="sym-884605"></a>

## UE::LevelSnapshots::FApplySnapshotSharedParams::FApplySnapshotSharedParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 32 · function

```
UE::LevelSnapshots::FApplySnapshotSharedParams::FApplySnapshotSharedParams(ULevelSnapshot & LevelSnapshot,const FPropertySelectionMap & SelectedProperties)
```

AST · строки 32–35

```
33 Инициализирует — : FRestorationListenerBaseParams(SelectedProperties) , LevelSnapshot(LevelSnapshot)
35 Пустое тело функции.
```

<a id="sym-884606"></a>

## UE::LevelSnapshots::FPreRemoveActorParams::FPreRemoveActorParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 44 · function

```
UE::LevelSnapshots::FPreRemoveActorParams::FPreRemoveActorParams(const FPropertySelectionMap & SelectedProperties,AActor * ActorToRemove)
```

AST · строки 44–47

```
45 Инициализирует — : FRestorationListenerBaseParams(SelectedProperties), ActorToRemove(ActorToRemove)
47 Пустое тело функции.
```

<a id="sym-884607"></a>

## UE::LevelSnapshots::FApplySnapshotPropertiesParams::FApplySnapshotPropertiesParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 65 · function

```
UE::LevelSnapshots::FApplySnapshotPropertiesParams::FApplySnapshotPropertiesParams(UObject * Object,const FPropertySelectionMap & SelectedProperties,TOptional<const FPropertySelection * > PropertySelection,bool bWasRecreated)
```

AST · строки 65–70

```
66 Инициализирует — : Object(Object), SelectedProperties(SelectedProperties), PropertySelection(PropertySelection), bWasRecreated(bWasRecreated)
70 Пустое тело функции.
```

<a id="sym-884608"></a>

## UE::LevelSnapshots::FApplySnapshotToActorParams::FApplySnapshotToActorParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 84 · function

```
UE::LevelSnapshots::FApplySnapshotToActorParams::FApplySnapshotToActorParams(AActor * Actor,const FPropertySelectionMap & SelectedProperties,bool bWasRecreated)
```

AST · строки 84–88

```
85 Инициализирует — : Actor(Actor), SelectedProperties(SelectedProperties), bWasRecreated(bWasRecreated)
88 Пустое тело функции.
```

<a id="sym-884609"></a>

## UE::LevelSnapshots::FPreRecreateComponentParams::FPreRecreateComponentParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 102 · function

```
UE::LevelSnapshots::FPreRecreateComponentParams::FPreRecreateComponentParams(AActor * Owner,FName ComponentName,UClass * ComponentClass,EComponentCreationMethod CreationMethod)
```

AST · строки 102–107

```
103 Инициализирует — : Owner(Owner), ComponentName(ComponentName), ComponentClass(ComponentClass), CreationMethod(CreationMethod)
107 Пустое тело функции.
```

<a id="sym-884610"></a>

## UE::LevelSnapshots::FPostRemoveComponentParams::FPostRemoveComponentParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 123 · function

```
UE::LevelSnapshots::FPostRemoveComponentParams::FPostRemoveComponentParams(AActor * Owner,FName ComponentName,TWeakObjectPtr<UActorComponent> DestroyedComponent)
```

AST · строки 123–128

```
124 Инициализирует — : Owner(Owner), ComponentName(ComponentName), DestroyedComponent(DestroyedComponent)
128 Пустое тело функции.
```

<a id="sym-884611"></a>

## UE::LevelSnapshots::IRestorationListener::PreApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 145 · function

```
void UE::LevelSnapshots::IRestorationListener::PreApplySnapshot(const FPreApplySnapshotParams & Params)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-884612"></a>

## UE::LevelSnapshots::IRestorationListener::PostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 148 · function

```
void UE::LevelSnapshots::IRestorationListener::PostApplySnapshot(const FPostApplySnapshotParams & Params)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-884613"></a>

## UE::LevelSnapshots::IRestorationListener::PreApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 161 · function

```
void UE::LevelSnapshots::IRestorationListener::PreApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-884614"></a>

## UE::LevelSnapshots::IRestorationListener::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 169 · function

```
void UE::LevelSnapshots::IRestorationListener::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-884615"></a>

## UE::LevelSnapshots::IRestorationListener::PreApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 177 · function

```
void UE::LevelSnapshots::IRestorationListener::PreApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-884616"></a>

## UE::LevelSnapshots::IRestorationListener::PostApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 183 · function

```
void UE::LevelSnapshots::IRestorationListener::PostApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-884617"></a>

## UE::LevelSnapshots::IRestorationListener::PreRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 191 · function

```
void UE::LevelSnapshots::IRestorationListener::PreRecreateActor(UWorld * World,TSubclassOf<AActor> ActorClass,FActorSpawnParameters & InOutSpawnParameters)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-884618"></a>

## UE::LevelSnapshots::IRestorationListener::PostRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 194 · function

```
void UE::LevelSnapshots::IRestorationListener::PostRecreateActor(AActor * RecreatedActor)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-884619"></a>

## UE::LevelSnapshots::IRestorationListener::PreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 198 · function

```
void UE::LevelSnapshots::IRestorationListener::PreRemoveActor(AActor * ActorToRemove)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-884620"></a>

## UE::LevelSnapshots::IRestorationListener::PreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 201 · function

```
void UE::LevelSnapshots::IRestorationListener::PreRemoveActor(const FPreRemoveActorParams & Params)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-884621"></a>

## UE::LevelSnapshots::IRestorationListener::PostRemoveActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 204 · function

```
void UE::LevelSnapshots::IRestorationListener::PostRemoveActors(const FPostRemoveActorsParams & Params)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-884622"></a>

## UE::LevelSnapshots::IRestorationListener::PreRecreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 213 · function

```
void UE::LevelSnapshots::IRestorationListener::PreRecreateComponent(const FPreRecreateComponentParams & Params)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-884623"></a>

## UE::LevelSnapshots::IRestorationListener::PostRecreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 220 · function

```
void UE::LevelSnapshots::IRestorationListener::PostRecreateComponent(UActorComponent * RecreatedComponent)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-884624"></a>

## UE::LevelSnapshots::IRestorationListener::PreRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 228 · function

```
void UE::LevelSnapshots::IRestorationListener::PreRemoveComponent(UActorComponent * ComponentToRemove)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-884625"></a>

## UE::LevelSnapshots::IRestorationListener::PostRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 233 · function

```
void UE::LevelSnapshots::IRestorationListener::PostRemoveComponent(const FPostRemoveComponentParams & Params)
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-884626"></a>

## UE::LevelSnapshots::IRestorationListener::~IRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/IRestorationListener.h, строка 237 · prototype

```
UE::LevelSnapshots::IRestorationListener::~IRestorationListener()
```

Явное объявление · строки 237–237

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884627"></a>

## UE::LevelSnapshots::FPostApplyFiltersParams::FPostApplyFiltersParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotFilterExtender.h, строка 32 · function

```
UE::LevelSnapshots::FPostApplyFiltersParams::FPostApplyFiltersParams(const FPropertySelection & SelectedProperties,UObject * SnapshotObject,UObject * EditorObject)
```

AST · строки 32–36

```
33 Инициализирует — : SelectedProperties(SelectedProperties) , SnapshotObject(SnapshotObject) , EditorObject(EditorObject)
36 Пустое тело функции.
```

<a id="sym-884628"></a>

## UE::LevelSnapshots::FPostApplyFiltersResult::Combine

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotFilterExtender.h, строка 46 · function

```
void UE::LevelSnapshots::FPostApplyFiltersResult::Combine(FPostApplyFiltersResult Result)
```

AST · строки 46–56

```
48 Перебор — for (FLevelSnapshotPropertyChain& ToFilter : Result.AdditionalPropertiesToFilter)
50   Вызывает AdditionalPropertiesToFilter.Emplace(MoveTemp(ToFilter))
52 Перебор — for (FLevelSnapshotPropertyChain& ForceShow : Result.AdditionalPropertiesToForcefullyShow)
54   Вызывает AdditionalPropertiesToForcefullyShow.Emplace(MoveTemp(ForceShow))
```

<a id="sym-884629"></a>

## UE::LevelSnapshots::ISnapshotFilterExtender::PreApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotFilterExtender.h, строка 97 · function

```
void UE::LevelSnapshots::ISnapshotFilterExtender::PreApplyFilters(const FPreApplyFiltersParams & Params)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-884630"></a>

## UE::LevelSnapshots::ISnapshotFilterExtender::PostApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotFilterExtender.h, строка 100 · function

```
FPostApplyFiltersResult UE::LevelSnapshots::ISnapshotFilterExtender::PostApplyFilters(const FPostApplyFiltersParams & Params)
```

AST · строки 100–100

```
100 Возвращает {}
```

<a id="sym-884631"></a>

## UE::LevelSnapshots::ISnapshotFilterExtender::~ISnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotFilterExtender.h, строка 102 · prototype

```
UE::LevelSnapshots::ISnapshotFilterExtender::~ISnapshotFilterExtender()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884632"></a>

## UE::LevelSnapshots::FPostLoadSnapshotObjectParams::FPostLoadSnapshotObjectParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotLoader.h, строка 19 · function

```
UE::LevelSnapshots::FPostLoadSnapshotObjectParams::FPostLoadSnapshotObjectParams(UObject * SnapshotObject,const FWorldSnapshotData & SnapshotData)
```

AST · строки 19–22

```
20 Инициализирует — : SnapshotObject(SnapshotObject), SnapshotData(SnapshotData)
22 Пустое тело функции.
```

<a id="sym-884633"></a>

## UE::LevelSnapshots::ISnapshotLoader::PostLoadSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotLoader.h, строка 33 · function

```
void UE::LevelSnapshots::ISnapshotLoader::PostLoadSnapshotObject(const FPostLoadSnapshotObjectParams & Params)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-884634"></a>

## UE::LevelSnapshots::ISnapshotLoader::~ISnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotLoader.h, строка 35 · prototype

```
UE::LevelSnapshots::ISnapshotLoader::~ISnapshotLoader()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884635"></a>

## UE::LevelSnapshots::ISnapshotRestorabilityOverrider::~ISnapshotRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotRestorabilityOverrider.h, строка 37 · prototype

```
UE::LevelSnapshots::ISnapshotRestorabilityOverrider::~ISnapshotRestorabilityOverrider()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884636"></a>

## UE::LevelSnapshots::ISnapshotRestorabilityOverrider::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotRestorabilityOverrider.h, строка 40 · function

```
ERestorabilityOverride UE::LevelSnapshots::ISnapshotRestorabilityOverrider::IsActorDesirableForCapture(const AActor * Actor)
```

AST · строки 40–40

```
40 Возвращает ERestorabilityOverride::DoNotCare
```

<a id="sym-884637"></a>

## UE::LevelSnapshots::ISnapshotRestorabilityOverrider::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ISnapshotRestorabilityOverrider.h, строка 43 · function

```
ERestorabilityOverride UE::LevelSnapshots::ISnapshotRestorabilityOverrider::IsComponentDesirableForCapture(const UActorComponent * Component)
```

AST · строки 43–43

```
43 Возвращает ERestorabilityOverride::DoNotCare
```

<a id="sym-884638"></a>

## UE::LevelSnapshots::ITakeSnapshotListener::PreTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ITakeSnapshotListener.h, строка 31 · function

```
void UE::LevelSnapshots::ITakeSnapshotListener::PreTakeObjectSnapshot(const FPreTakeObjectSnapshotEvent & Params)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-884639"></a>

## UE::LevelSnapshots::ITakeSnapshotListener::PostTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ITakeSnapshotListener.h, строка 33 · function

```
void UE::LevelSnapshots::ITakeSnapshotListener::PostTakeObjectSnapshot(const FPostTakeObjectSnapshotEvent & Params)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-884640"></a>

## UE::LevelSnapshots::ITakeSnapshotListener::PreTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ITakeSnapshotListener.h, строка 36 · function

```
void UE::LevelSnapshots::ITakeSnapshotListener::PreTakeSnapshot(const FPreTakeSnapshotEventData & Params)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-884641"></a>

## UE::LevelSnapshots::ITakeSnapshotListener::PostTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ITakeSnapshotListener.h, строка 38 · function

```
void UE::LevelSnapshots::ITakeSnapshotListener::PostTakeSnapshot(const FPostTakeSnapshotEventData & Params)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-884642"></a>

## UE::LevelSnapshots::ITakeSnapshotListener::~ITakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Interfaces/ITakeSnapshotListener.h, строка 40 · prototype

```
UE::LevelSnapshots::ITakeSnapshotListener::~ITakeSnapshotListener()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884643"></a>

## UE::LevelSnapshots::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 12 · prototype

```
UE::LevelSnapshots::DECLARE_DELEGATE_OneParam(FObjectAnnotator,FArchive &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FObjectAnnotator,FArchive &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-884644"></a>

## UE::LevelSnapshots::ISnapshotSubobjectMetaData::GetOriginalPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 20 · prototype

```
FSoftObjectPath UE::LevelSnapshots::ISnapshotSubobjectMetaData::GetOriginalPath() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884645"></a>

## UE::LevelSnapshots::ISnapshotSubobjectMetaData::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 23 · prototype

```
void UE::LevelSnapshots::ISnapshotSubobjectMetaData::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884646"></a>

## UE::LevelSnapshots::ISnapshotSubobjectMetaData::ReadObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 25 · prototype

```
void UE::LevelSnapshots::ISnapshotSubobjectMetaData::ReadObjectAnnotation(const FObjectAnnotator & Reader) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884647"></a>

## UE::LevelSnapshots::ISnapshotSubobjectMetaData::~ISnapshotSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 27 · prototype

```
UE::LevelSnapshots::ISnapshotSubobjectMetaData::~ISnapshotSubobjectMetaData()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884648"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 38 · prototype

```
void UE::LevelSnapshots::ICustomSnapshotSerializationData::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884649"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::ReadObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 41 · prototype

```
void UE::LevelSnapshots::ICustomSnapshotSerializationData::ReadObjectAnnotation(const FObjectAnnotator & Reader) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884650"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::AddSubobjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 55 · prototype

```
int32 UE::LevelSnapshots::ICustomSnapshotSerializationData::AddSubobjectSnapshot(UObject * Subobject)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884651"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::GetSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 58 · prototype

```
TSharedPtr<ISnapshotSubobjectMetaData> UE::LevelSnapshots::ICustomSnapshotSerializationData::GetSubobjectMetaData(int32 Index)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884652"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::GetSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 60 · prototype

```
const TSharedPtr<ISnapshotSubobjectMetaData> UE::LevelSnapshots::ICustomSnapshotSerializationData::GetSubobjectMetaData(int32 Index) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884653"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::GetNumSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 63 · prototype

```
int32 UE::LevelSnapshots::ICustomSnapshotSerializationData::GetNumSubobjects() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-884654"></a>

## UE::LevelSnapshots::ICustomSnapshotSerializationData::~ICustomSnapshotSerializationData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/ObjectSnapshotSerializationData.h, строка 65 · prototype

```
UE::LevelSnapshots::ICustomSnapshotSerializationData::~ICustomSnapshotSerializationData()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-884655"></a>

## UE::LevelSnapshots::FPropertyComparisonParams::FPropertyComparisonParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/Params/PropertyComparisonParams.h, строка 39 · function

```
UE::LevelSnapshots::FPropertyComparisonParams::FPropertyComparisonParams(ULevelSnapshot * Snapshot,UClass * InspectedClass,const FProperty * LeafProperty,void * SnapshotContainer,void * WorldContainer,UObject * SnapshotObject,UObject * WorldObject,AActor * SnapshotActor,AActor * WorldActor)
```

AST · строки 39–49

```
40 Инициализирует — : Snapshot(Snapshot) , InspectedClass(InspectedClass) , LeafProperty(LeafProperty) , SnapshotContainer(SnapshotContainer) , WorldContainer(WorldContainer) , SnapshotObject(SnapshotObject) , WorldObject(WorldObject) , SnapshotActor(SnapshotActor) , WorldActor(WorldActor)
49 Пустое тело функции.
```

<a id="sym-884656"></a>

## UE::LevelSnapshots::Restorability::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 21 · prototype

```
bool UE::LevelSnapshots::Restorability::IsActorDesirableForCapture(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883989)

Комментарий исходника

```
Is this actor captured by the snapshot system?
```

<a id="sym-884657"></a>

## UE::LevelSnapshots::Restorability::IsActorRestorable

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 23 · prototype

```
bool UE::LevelSnapshots::Restorability::IsActorRestorable(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883990)

Комментарий исходника

```
Can this actor be restored? Stronger requirement than IsActorDesirableForCapture: we may capture the data but not support restoring it at the moment.
```

<a id="sym-884658"></a>

## UE::LevelSnapshots::Restorability::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 26 · prototype

```
bool UE::LevelSnapshots::Restorability::IsComponentDesirableForCapture(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0884.md#sym-883991)

Комментарий исходника

```
Is this component captured by the snapshot system?
```

<a id="sym-884659"></a>

## UE::LevelSnapshots::Restorability::IsSubobjectClassDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 29 · prototype

```
bool UE::LevelSnapshots::Restorability::IsSubobjectClassDesirableForCapture(const UClass * SubobjectClass)
```

[Разбор связанной реализации](symbols-0884.md#sym-883992)

Комментарий исходника

```
Is this subobject class captured by the snapshot system?
```

<a id="sym-884660"></a>

## UE::LevelSnapshots::Restorability::IsSubobjectDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 31 · prototype

```
bool UE::LevelSnapshots::Restorability::IsSubobjectDesirableForCapture(const UObject * Subobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883993)

Комментарий исходника

```
Is this subobject captured by the snapshot system?
```

<a id="sym-884661"></a>

## UE::LevelSnapshots::Restorability::IsPropertyDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 34 · prototype

```
bool UE::LevelSnapshots::Restorability::IsPropertyDesirableForCapture(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883994)

Комментарий исходника

```
Can the property be captured?
```

<a id="sym-884662"></a>

## UE::LevelSnapshots::Restorability::IsPropertyExplicitlyUnsupportedForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 36 · prototype

```
bool UE::LevelSnapshots::Restorability::IsPropertyExplicitlyUnsupportedForCapture(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883995)

Комментарий исходника

```
Is this property never captured by the snapshot system?
```

<a id="sym-884663"></a>

## UE::LevelSnapshots::Restorability::IsPropertyExplicitlySupportedForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 38 · prototype

```
bool UE::LevelSnapshots::Restorability::IsPropertyExplicitlySupportedForCapture(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883996)

Комментарий исходника

```
Is this property always captured by the snapshot system?
```

<a id="sym-884664"></a>

## UE::LevelSnapshots::Restorability::ShouldConsiderMatchedActorForRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 41 · prototype

```
bool UE::LevelSnapshots::Restorability::ShouldConsiderMatchedActorForRestoration(const FCanModifyMatchedActorParams & Params,FText * ExclusionReason=nullptr)
```

[Разбор связанной реализации](symbols-0884.md#sym-883997)

Комментарий исходника

```
The actor exists in the world and the snapshot. Should we show it in the list of modified actors?
```

<a id="sym-884665"></a>

## UE::LevelSnapshots::Restorability::ShouldConsiderRemovedActorForRecreation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 43 · prototype

```
bool UE::LevelSnapshots::Restorability::ShouldConsiderRemovedActorForRecreation(const FCanRecreateActorParams & Params,FText * ExclusionReason=nullptr)
```

[Разбор связанной реализации](symbols-0884.md#sym-883998)

Комментарий исходника

```
The actor was removed from the snapshot. Should we show it in the list of removed actors?
```

<a id="sym-884666"></a>

## UE::LevelSnapshots::Restorability::ShouldConsiderNewActorForRemoval

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 45 · prototype

```
bool UE::LevelSnapshots::Restorability::ShouldConsiderNewActorForRemoval(const AActor * Actor,FText * ExclusionReason=nullptr)
```

[Разбор связанной реализации](symbols-0884.md#sym-883999)

Комментарий исходника

```
The actor did not exist in the snapshot. Should we show it in the list of added actors?
```

<a id="sym-884667"></a>

## UE::LevelSnapshots::Restorability::IsRestorableProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Restorability/SnapshotRestorability.h, строка 48 · prototype

```
bool UE::LevelSnapshots::Restorability::IsRestorableProperty(const FProperty * LeafProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-884000)

Комментарий исходника

```
Is this property captured by the snapshot system?
```

<a id="sym-884668"></a>

## ULevelSnapshotsSettings::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Settings/LevelSnapshotsSettings.h, строка 16 · prototype

```
ULevelSnapshotsSettings * ULevelSnapshotsSettings::Get()
```

[Разбор связанной реализации](symbols-0884.md#sym-883890)

<a id="sym-884669"></a>

## ULevelSnapshotsSettings::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Settings/LevelSnapshotsSettings.h, строка 19 · prototype

```
void ULevelSnapshotsSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0884.md#sym-883891)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884670"></a>

## ULevelSnapshotsSettings::PostEditChangeProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Settings/LevelSnapshotsSettings.h, строка 21 · prototype

```
void ULevelSnapshotsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0884.md#sym-883892)

<a id="sym-884671"></a>

## UE::LevelSnapshots::Compression::CastCompressionLevel

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Settings/SnapshotCompressionSettings.h, строка 45 · function

```
FOodleDataCompression::ECompressionLevel UE::LevelSnapshots::Compression::CastCompressionLevel(ESnapshotCompressionLevel Value)
```

Границы Ctags · строки 45–45

```
45 Возвращает static_cast<FOodleDataCompression::ECompressionLevel>(Value)
```

<a id="sym-884672"></a>

## UE::LevelSnapshots::Compression::CastCompressor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Public/Settings/SnapshotCompressionSettings.h, строка 46 · function

```
FOodleDataCompression::ECompressor UE::LevelSnapshots::Compression::CastCompressor(ESnapshotCompressor Value)
```

Границы Ctags · строки 46–46

```
46 Возвращает static_cast<FOodleDataCompression::ECompressor>(Value)
```

<a id="sym-884673"></a>

## UAssetDefinition_LevelSnapshot::GetAssetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 16 · function

```
FText UAssetDefinition_LevelSnapshot::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LevelSnapshot_AssetName", "Level Snapshot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("LevelSnapshot_AssetName", "Level Snapshot")
```

<a id="sym-884674"></a>

## UAssetDefinition_LevelSnapshot::GetAssetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LevelSnapshot::GetAssetClass() const
```

Возвращает результат ULevelSnapshot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ULevelSnapshot::StaticClass()
```

<a id="sym-884675"></a>

## UAssetDefinition_LevelSnapshot::GetAssetColor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 26 · function

```
FLinearColor UAssetDefinition_LevelSnapshot::GetAssetColor() const
```

Возвращает результат FColor с аргументами 238, 181, 235, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FColor(238, 181, 235, 255)
```

<a id="sym-884676"></a>

## UAssetDefinition_LevelSnapshot::GetAssetCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 31 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelSnapshot::GetAssetCategories() const
```

AST · строки 31–39

```
33 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("LevelSnapshot_AssetCategory", "Virtual Production")), LOCTEXT("LevelSnapshot_CategorySection", "Level Snapshots"), ECategoryMenuType::Section) };
38 Возвращает Categories
```

<a id="sym-884677"></a>

## UAssetDefinition_LevelSnapshot::OpenAssets

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 41 · function

```
EAssetCommandResult UAssetDefinition_LevelSnapshot::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 41–51

```
43 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
44 Если (Objects.Num() && Objects[0])
46   Объявляет — FLevelSnapshotsEditorModule& Module = FLevelSnapshotsEditorModule::Get();
47   Вызывает Module.OpenLevelSnapshotsDialogWithAssetSelected(FAssetData(Objects[0]))
50 Возвращает EAssetCommandResult::Handled
```

<a id="sym-884678"></a>

## MenuExtension_LevelSnapshotAsset::ExecuteUpdateSnapshotData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 58 · function

```
void MenuExtension_LevelSnapshotAsset::ExecuteUpdateSnapshotData(const FToolMenuContext & InContext)
```

AST · строки 58–78

```
60 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
62   Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
64     Если (Asset.GetClass() == ULevelSnapshot::StaticClass())
66       Если (ULevelSnapshot* LevelSnapshot = Cast<ULevelSnapshot>(Asset.GetAsset()))
68         Если (UWorld* World = ULevelSnapshotsEditorData::GetEditorWorld())
70           Вызывает LevelSnapshot->SnapshotWorld(World)
71           Вызывает ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(LevelSnapshot)
72           Вызывает LevelSnapshot->MarkPackageDirty()
```

<a id="sym-884679"></a>

## MenuExtension_LevelSnapshotAsset::CanExecuteUpdateSnapshotData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 80 · function

```
bool MenuExtension_LevelSnapshotAsset::CanExecuteUpdateSnapshotData(const FToolMenuContext & InContext)
```

AST · строки 80–83

```
82 Возвращает UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InContext) == 1
```

<a id="sym-884680"></a>

## MenuExtension_LevelSnapshotAsset::ExecuteCaptureThumbnails

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 85 · function

```
void MenuExtension_LevelSnapshotAsset::ExecuteCaptureThumbnails(const FToolMenuContext & InContext)
```

AST · строки 85–101

```
87 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
89   Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
91     Если (Asset.GetClass() == ULevelSnapshot::StaticClass())
93       Если (ULevelSnapshot* LevelSnapshot = Cast<ULevelSnapshot>(Asset.GetAsset()))
95         Вызывает ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(LevelSnapshot)
96         Вызывает LevelSnapshot->MarkPackageDirty()
```

<a id="sym-884681"></a>

## MenuExtension_LevelSnapshotAsset::ExecuteOpenSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 103 · function

```
void MenuExtension_LevelSnapshotAsset::ExecuteOpenSnapshot(const FToolMenuContext & InContext)
```

AST · строки 103–115

```
105 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
106 Если (Context && Context->SelectedAssets.Num() == 1)
108   Объявляет — const FAssetData& Asset = Context->SelectedAssets[0];
109   Если (Asset.GetClass() == ULevelSnapshot::StaticClass())
111     Объявляет — FLevelSnapshotsEditorModule& Module = FLevelSnapshotsEditorModule::Get();
112     Вызывает Module.OpenLevelSnapshotsDialogWithAssetSelected(Asset)
```

<a id="sym-884682"></a>

## MenuExtension_LevelSnapshotAsset::CanExecuteOpenSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 117 · function

```
bool MenuExtension_LevelSnapshotAsset::CanExecuteOpenSnapshot(const FToolMenuContext & InContext)
```

AST · строки 117–120

```
119 Возвращает UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InContext) == 1
```

<a id="sym-884683"></a>

## MenuExtension_LevelSnapshotAsset::__anon1bd3b1d10102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 122 · function

```
MenuExtension_LevelSnapshotAsset::__anon1bd3b1d10102
```

Лямбда AST · строки 122–161

```
122 Захват лямбды — []
123 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULevelSnapshot::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { InSection.AddMenuEntry("LevelSnapshot_UpdateSnapshotDataAction", LOCTEXT("LevelSnapshot_UpdateSnapshotDataLabel", "Update Snapshot Data"), LOCTEXT("LevelSnapshot_UpdateSnapshotDataToolTip", "Record a snapshot of the current map to this snapshot asset and update the thumbnail. Equivalent to 'Take Snapshot'. Select only one Level Snapshot asset at a time."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateSnapshotData), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteUpdateSnapshotData), FToolMenuGetActionCheckState() )); InSection.AddMenuEntry("LevelSnapshot_CaptureThumbnailsAction", LOCTEXT("LevelSnapshot_CaptureThumbnailsLabel", "Capture Thumbnails"), LOCTEXT("LevelSnapshot_CaptureThumbnailsToolTip", "Capture and update thumbnails only for the selected snapshot assets."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteCaptureThumbnails))); InSection.AddMenuEntry("LevelSnapshot_OpenSnapshotAction", LOCTEXT("LevelSnapshot_OpenSnapshotLabel", "Open Snapshot in Editor"), LOCTEXT("LevelSnapshot_OpenSnapshotToolTip", "Open this snapshot in the Level Snapshots Editor. Select only one Level Snapshot asset at a time."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteOpenSnapshot), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteOpenSnapshot), FToolMenuGetActionCheckState() )); } })); }))
```

<a id="sym-884684"></a>

## MenuExtension_LevelSnapshotAsset::__anon1bd3b1d10102::__anon1bd3b1d10202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 124 · function

```
MenuExtension_LevelSnapshotAsset::__anon1bd3b1d10102::__anon1bd3b1d10202()
```

Лямбда AST · строки 124–160

```
123 Захват лямбды — []
125 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
126 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(ULevelSnapshot::StaticClass());
128 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
129 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { InSection.AddMenuEntry("LevelSnapshot_UpdateSnapshotDataAction", LOCTEXT("LevelSnapshot_UpdateSnapshotDataLabel", "Update Snapshot Data"), LOCTEXT("LevelSnapshot_UpdateSnapshotDataToolTip", "Record a snapshot of the current map to this snapshot asset and update the thumbnail. Equivalent to 'Take Snapshot'. Select only one Level Snapshot asset at a time."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateSnapshotData), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteUpdateSnapshotData), FToolMenuGetActionCheckState() )); InSection.AddMenuEntry("LevelSnapshot_CaptureThumbnailsAction", LOCTEXT("LevelSnapshot_CaptureThumbnailsLabel", "Capture Thumbnails"), LOCTEXT("LevelSnapshot_CaptureThumbnailsToolTip", "Capture and update thumbnails only for the selected snapshot assets."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteCaptureThumbnails))); InSection.AddMenuEntry("LevelSnapshot_OpenSnapshotAction", LOCTEXT("LevelSnapshot_OpenSnapshotLabel", "Open Snapshot in Editor"), LOCTEXT("LevelSnapshot_OpenSnapshotToolTip", "Open this snapshot in the Level Snapshots Editor. Select only one Level Snapshot asset at a time."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteOpenSnapshot), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteOpenSnapshot), FToolMenuGetActionCheckState() )); } }))
```

<a id="sym-884685"></a>

## MenuExtension_LevelSnapshotAsset::__anon1bd3b1d10102::__anon1bd3b1d10202::__anon1bd3b1d10302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.cpp, строка 130 · function

```
MenuExtension_LevelSnapshotAsset::__anon1bd3b1d10102::__anon1bd3b1d10202::__anon1bd3b1d10302(FToolMenuSection& InSection)
```

Лямбда AST · строки 130–159

```
129 Захват лямбды — []
131 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
133   Вызывает InSection.AddMenuEntry("LevelSnapshot_UpdateSnapshotDataAction", LOCTEXT("LevelSnapshot_UpdateSnapshotDataLabel", "Update Snapshot Data"), LOCTEXT("LevelSnapshot_UpdateSnapshotDataToolTip", "Record a snapshot of the current map to this snapshot asset and update the thumbnail. Equivalent to 'Take Snapshot'. Select only one Level Snapshot asset at a time."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateSnapshotData), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteUpdateSnapshotData), FToolMenuGetActionCheckState() ))
143   Вызывает InSection.AddMenuEntry("LevelSnapshot_CaptureThumbnailsAction", LOCTEXT("LevelSnapshot_CaptureThumbnailsLabel", "Capture Thumbnails"), LOCTEXT("LevelSnapshot_CaptureThumbnailsToolTip", "Capture and update thumbnails only for the selected snapshot assets."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteCaptureThumbnails)))
149   Вызывает InSection.AddMenuEntry("LevelSnapshot_OpenSnapshotAction", LOCTEXT("LevelSnapshot_OpenSnapshotLabel", "Open Snapshot in Editor"), LOCTEXT("LevelSnapshot_OpenSnapshotToolTip", "Open this snapshot in the Level Snapshots Editor. Select only one Level Snapshot asset at a time."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteOpenSnapshot), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteOpenSnapshot), FToolMenuGetActionCheckState() ))
```

<a id="sym-884686"></a>

## UAssetDefinition_LevelSnapshot::GetAssetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.h, строка 15 · prototype

```
FText UAssetDefinition_LevelSnapshot::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884673)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-884687"></a>

## UAssetDefinition_LevelSnapshot::GetAssetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_LevelSnapshot::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884674)

<a id="sym-884688"></a>

## UAssetDefinition_LevelSnapshot::GetAssetColor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_LevelSnapshot::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884675)

<a id="sym-884689"></a>

## UAssetDefinition_LevelSnapshot::GetAssetCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelSnapshot::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884676)

<a id="sym-884690"></a>

## UAssetDefinition_LevelSnapshot::OpenAssets

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshot.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_LevelSnapshot::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884677)

<a id="sym-884691"></a>

## UAssetDefinition_LevelSnapshotFilter::GetAssetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.cpp, строка 10 · function

```
FText UAssetDefinition_LevelSnapshotFilter::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LevelSnapshotFilter_AssetName", "Level Snapshot Filter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("LevelSnapshotFilter_AssetName", "Level Snapshot Filter")
```

<a id="sym-884692"></a>

## UAssetDefinition_LevelSnapshotFilter::GetAssetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LevelSnapshotFilter::GetAssetClass() const
```

Возвращает результат ULevelSnapshotBlueprintFilter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает ULevelSnapshotBlueprintFilter::StaticClass()
```

<a id="sym-884693"></a>

## UAssetDefinition_LevelSnapshotFilter::GetAssetCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.cpp, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelSnapshotFilter::GetAssetCategories() const
```

AST · строки 20–28

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("LevelSnapshotFilter_AssetCategory", "Virtual Production")), LOCTEXT("LevelSnapshotFilter_CategorySection", "Level Snapshots"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-884694"></a>

## UAssetDefinition_LevelSnapshotFilter::GetFactoryForBlueprintType

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.cpp, строка 30 · function

```
UFactory * UAssetDefinition_LevelSnapshotFilter::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 30–35

```
32 Объявляет — ULevelSnapshotBlueprintFilterFactory* BlueprintFactory = NewObject<ULevelSnapshotBlueprintFilterFactory>();
33 Записывает в BlueprintFactory->ParentClass значение TSubclassOf<ULevelSnapshotBlueprintFilter>(*InBlueprint->GeneratedClass)
34 Возвращает BlueprintFactory
```

<a id="sym-884695"></a>

## UAssetDefinition_LevelSnapshotFilter::GetAssetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.h, строка 16 · prototype

```
FText UAssetDefinition_LevelSnapshotFilter::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884691)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-884696"></a>

## UAssetDefinition_LevelSnapshotFilter::GetAssetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_LevelSnapshotFilter::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884692)

<a id="sym-884697"></a>

## UAssetDefinition_LevelSnapshotFilter::GetAssetCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LevelSnapshotFilter::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884693)

<a id="sym-884698"></a>

## UAssetDefinition_LevelSnapshotFilter::GetFactoryForBlueprintType

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/AssetDefinition/AssetDefinition_LevelSnapshotFilter.h, строка 19 · prototype

```
UFactory * UAssetDefinition_LevelSnapshotFilter::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884694)

<a id="sym-884699"></a>

## __anoncf5cc9ac0111::ShowNegationBehaviourAndName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Customizations/NegatableFilterDetailsCustomization.cpp, строка 14 · function

```
void __anoncf5cc9ac0111::ShowNegationBehaviourAndName(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 14–18

```
17 Объявляет — IDetailCategoryBuilder& FilterCategory = DetailBuilder.EditCategory("Filter");
```

<a id="sym-884700"></a>

## __anoncf5cc9ac0111::ShowChildFilterProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Customizations/NegatableFilterDetailsCustomization.cpp, строка 20 · function

```
void __anoncf5cc9ac0111::ShowChildFilterProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–52

```
22 Объявляет — TArray< TWeakObjectPtr<UObject> > WeakSelectedObjects;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized(WeakSelectedObjects)
25 Объявляет — TArray<UObject*> SelectedObjects;
26 Вызывает Algo::Transform(WeakSelectedObjects, SelectedObjects, [&SelectedObjects](TWeakObjectPtr<UObject> Obj) { return ExactCast<UNegatableFilter>(Obj.Get())->GetChildFilter(); })
29 Объявляет — const bool bNoneAreNull = Algo::AllOf(SelectedObjects, [](UObject* ChildFilter) { return ChildFilter != nullptr; });
30 Если (!bNoneAreNull || !ensure(SelectedObjects.Num() != 0))
32   Завершает вызов без значения
35 Цикл — for (TFieldIterator<FProperty> PropIt(SelectedObjects[0]->GetClass()); PropIt; ++PropIt)
37   Объявляет — const FProperty* TestProperty = *PropIt;
39   Объявляет — const bool bCanEverBeEdited = TestProperty->HasAnyPropertyFlags(CPF_Edit);
40   Объявляет — const bool bIsBlueprintEditable = !TestProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance);
41   Если (bCanEverBeEdited && bIsBlueprintEditable)
43     Объявляет — const FName CategoryName(*TestProperty->GetMetaData(TEXT("Category")));
44     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName);
46     Если (IDetailPropertyRow* ExternalRow = Category.AddExternalObjectProperty(SelectedObjects, TestProperty->GetFName()))
48       Вызывает ExternalRow->Visibility(EVisibility::Visible)
```

<a id="sym-884701"></a>

## __anoncf5cc9ac0111::ShowChildFilterProperties::__anoncf5cc9ac0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Customizations/NegatableFilterDetailsCustomization.cpp, строка 26 · function

```
__anoncf5cc9ac0111::ShowChildFilterProperties::__anoncf5cc9ac0202(TWeakObjectPtr<UObject> Obj)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [&SelectedObjects]
26 Возвращает ExactCast<UNegatableFilter>(Obj.Get())->GetChildFilter()
```

<a id="sym-884702"></a>

## __anoncf5cc9ac0111::ShowChildFilterProperties::__anoncf5cc9ac0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Customizations/NegatableFilterDetailsCustomization.cpp, строка 29 · function

```
__anoncf5cc9ac0111::ShowChildFilterProperties::__anoncf5cc9ac0302(UObject* ChildFilter)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает ChildFilter != nullptr
```

<a id="sym-884703"></a>

## FNegatableFilterDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Customizations/NegatableFilterDetailsCustomization.cpp, строка 55 · function

```
void FNegatableFilterDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–59

```
57 Вызывает ShowNegationBehaviourAndName(DetailBuilder)
58 Вызывает ShowChildFilterProperties(DetailBuilder)
```

<a id="sym-884704"></a>

## FNegatableFilterDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Customizations/NegatableFilterDetailsCustomization.h, строка 15 · prototype

```
void FNegatableFilterDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0885.md#sym-884703)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-884705"></a>

## FFavoriteFilterDragDrop::FFavoriteFilterDragDrop

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 18 · function

```
FFavoriteFilterDragDrop::FFavoriteFilterDragDrop(const TSubclassOf<ULevelSnapshotFilter> & InClassToInstantiate,ULevelSnapshotsEditorData * InSelectedFilterSetter)
```

AST · строки 18–28

```
19 Инициализирует — : ClassToInstantiate(InClassToInstantiate), SelectedFilterSetter(InSelectedFilterSetter)
23 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
24 Объявляет — const bool bShowImmediately = false;
25 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), bShowImmediately)
27 Вызывает ShowCannotDropFilter()
```

<a id="sym-884706"></a>

## FFavoriteFilterDragDrop::OnEnterRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 30 · function

```
void FFavoriteFilterDragDrop::OnEnterRow(const TSharedRef<SLevelSnapshotsEditorFilterRow> & EnteredRow)
```

Передаёт управление ShowCanDropFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ShowCanDropFilter()
```

<a id="sym-884707"></a>

## FFavoriteFilterDragDrop::OnLeaveRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 35 · function

```
void FFavoriteFilterDragDrop::OnLeaveRow(const TSharedRef<SLevelSnapshotsEditorFilterRow> & LeftRow)
```

Передаёт управление ShowCannotDropFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ShowCannotDropFilter()
```

<a id="sym-884708"></a>

## FFavoriteFilterDragDrop::OnDropOnRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 40 · function

```
bool FFavoriteFilterDragDrop::OnDropOnRow(const TSharedRef<SLevelSnapshotsEditorFilterRow> & DroppedOnRow)
```

AST · строки 40–51

```
42 Объявляет — const TWeakObjectPtr<UConjunctionFilter> AndCondition = DroppedOnRow->GetManagedFilter();
43 Если (!ensure(AndCondition.IsValid()))
45   Возвращает false
48 Объявляет — UNegatableFilter* CreatedFilter = AndCondition->CreateChild(ClassToInstantiate);
49 Вызывает SelectedFilterSetter->SetEditedFilter(CreatedFilter)
50 Возвращает true
```

<a id="sym-884709"></a>

## FFavoriteFilterDragDrop::ShowCannotDropFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 53 · function

```
void FFavoriteFilterDragDrop::ShowCannotDropFilter()
```

AST · строки 53–57

```
55 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
56 Вызывает ShowFeedbackMessage(StatusSymbol, LOCTEXT("CannotDropFilter", "Drop onto a filter group to create filter"))
```

<a id="sym-884710"></a>

## FFavoriteFilterDragDrop::ShowCanDropFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 59 · function

```
void FFavoriteFilterDragDrop::ShowCanDropFilter()
```

AST · строки 59–63

```
61 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
62 Вызывает ShowFeedbackMessage(StatusSymbol, LOCTEXT("CanDropFilter", "Create new filter"))
```

<a id="sym-884711"></a>

## FFavoriteFilterDragDrop::ShowFeedbackMessage

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.cpp, строка 65 · function

```
void FFavoriteFilterDragDrop::ShowFeedbackMessage(const FSlateBrush * Icon,const FText & Message)
```

AST · строки 65–106

```
67 Если (!Message.IsEmpty())
69   Вызывает CursorDecoratorWindow->ShowWindow()
70   Вызывает CursorDecoratorWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(Icon) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .MaxWidth(500) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt(480.0f) .Text(Message) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] )
101 Иначе
103   Вызывает CursorDecoratorWindow->HideWindow()
104   Вызывает CursorDecoratorWindow->SetContent(SNullWidget::NullWidget)
```

<a id="sym-884712"></a>

## FFavoriteFilterDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 19 · prototype

```
FFavoriteFilterDragDrop::DRAG_DROP_OPERATOR_TYPE(FFavoriteFilterDragDrop,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-884713"></a>

## FFavoriteFilterDragDrop::FFavoriteFilterDragDrop

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 21 · prototype

```
FFavoriteFilterDragDrop::FFavoriteFilterDragDrop(const TSubclassOf<ULevelSnapshotFilter> & InClassToInstantiate,ULevelSnapshotsEditorData * InSelectedFilterSetter)
```

[Разбор связанной реализации](symbols-0885.md#sym-884705)

<a id="sym-884714"></a>

## FFavoriteFilterDragDrop::OnEnterRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 23 · prototype

```
void FFavoriteFilterDragDrop::OnEnterRow(const TSharedRef<SLevelSnapshotsEditorFilterRow> & EnteredRow)
```

[Разбор связанной реализации](symbols-0885.md#sym-884706)

<a id="sym-884715"></a>

## FFavoriteFilterDragDrop::OnLeaveRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 24 · prototype

```
void FFavoriteFilterDragDrop::OnLeaveRow(const TSharedRef<SLevelSnapshotsEditorFilterRow> & LeftRow)
```

[Разбор связанной реализации](symbols-0885.md#sym-884707)

<a id="sym-884716"></a>

## FFavoriteFilterDragDrop::OnDropOnRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 25 · prototype

```
bool FFavoriteFilterDragDrop::OnDropOnRow(const TSharedRef<SLevelSnapshotsEditorFilterRow> & DroppedOnRow)
```

[Разбор связанной реализации](symbols-0885.md#sym-884708)

<a id="sym-884717"></a>

## FFavoriteFilterDragDrop::ShowCannotDropFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 29 · prototype

```
void FFavoriteFilterDragDrop::ShowCannotDropFilter()
```

[Разбор связанной реализации](symbols-0885.md#sym-884709)

<a id="sym-884718"></a>

## FFavoriteFilterDragDrop::ShowCanDropFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 30 · prototype

```
void FFavoriteFilterDragDrop::ShowCanDropFilter()
```

[Разбор связанной реализации](symbols-0885.md#sym-884710)

<a id="sym-884719"></a>

## FFavoriteFilterDragDrop::ShowFeedbackMessage

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/DragDrop/FavoriteFilterDragDrop.h, строка 31 · prototype

```
void FFavoriteFilterDragDrop::ShowFeedbackMessage(const FSlateBrush * Icon,const FText & Message)
```

[Разбор связанной реализации](symbols-0885.md#sym-884711)

<a id="sym-884720"></a>

## __anona9a40f7b0111::IsCommonClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 19 · function

```
bool __anona9a40f7b0111::IsCommonClass(const TSubclassOf<ULevelSnapshotFilter> & ClassToCheck)
```

AST · строки 19–22

```
21 Возвращает ClassToCheck->FindMetaData(UClassMetaDataDefinitions::CommonSnapshotFilter) != nullptr
```

<a id="sym-884721"></a>

## __anona9a40f7b0111::IsBlueprintClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 23 · function

```
bool __anona9a40f7b0111::IsBlueprintClass(const TSubclassOf<ULevelSnapshotFilter> & ClassToCheck)
```

Возвращает результат ClassToCheck->IsInBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает ClassToCheck->IsInBlueprint()
```

<a id="sym-884722"></a>

## __anona9a40f7b0111::FindNativeFilterClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 28 · function

```
TArray<TSubclassOf<ULevelSnapshotFilter>> __anona9a40f7b0111::FindNativeFilterClasses(const bool bOnlyCommon)
```

AST · строки 28–64

```
30 Объявляет — TArray<TSubclassOf<ULevelSnapshotFilter>> Result;
31 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
33   Объявляет — UClass* ClassToCheck = *ClassIt;
34   Если (!ClassToCheck->IsChildOf(ULevelSnapshotFilter::StaticClass()))
36     Переходит к следующей итерации — continue;
39   Объявляет — const bool bIsClassInstantiatable = ClassToCheck->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract) || FKismetEditorUtilities::IsClassABlueprintSkeleton(ClassToCheck);
40   Если (bIsClassInstantiatable)
42     Переходит к следующей итерации — continue;
45   Если (IsBlueprintClass(ClassToCheck))
47     Переходит к следующей итерации — continue;
50   Если (bOnlyCommon && !IsCommonClass(ClassToCheck))
52     Переходит к следующей итерации — continue;
54   Объявляет — const bool bIsInternalOnlyFilter = ClassToCheck->FindMetaData(UClassMetaDataDefinitions::InternalSnapshotFilter) != nullptr;
55   Если (bIsInternalOnlyFilter)
57     Переходит к следующей итерации — continue;
61   Вызывает Result.Add(ClassToCheck)
63 Возвращает Result
```

<a id="sym-884723"></a>

## __anona9a40f7b0111::IsBlueprintFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 66 · function

```
bool __anona9a40f7b0111::IsBlueprintFilter(const FAssetData & BlueprintClassData)
```

AST · строки 66–79

```
68 Объявляет — UClass* BlueprintFilterClass = ULevelSnapshotBlueprintFilter::StaticClass();
70 Объявляет — const FString NativeParentClassPath = BlueprintClassData.GetTagValueRef<FString>(FBlueprintTags::NativeParentClassPath);
71 Объявляет — const FSoftClassPath ClassPath(NativeParentClassPath);
73 Объявляет — UClass* NativeParentClass = ClassPath.ResolveClass();
74 Объявляет — const bool bInheritsFromBlueprintFilter = NativeParentClass // Class may have been removed, or renamed and not correctly redirected && (NativeParentClass == BlueprintFilterClass || NativeParentClass->IsChildOf(BlueprintFilterClass));
78 Возвращает bInheritsFromBlueprintFilter
```

<a id="sym-884724"></a>

## __anona9a40f7b0111::FindBlueprintFilterClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 81 · function

```
TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>> __anona9a40f7b0111::FindBlueprintFilterClasses()
```

AST · строки 81–107

```
83 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
84 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
86 Объявляет — TArray<FAssetData> BlueprintList;
87 Вызывает AssetRegistry.GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), BlueprintList)
90 Объявляет — TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>> Result;
91 Перебор — for (const FAssetData& BlueprintClassData : BlueprintList)
93   Если (!IsBlueprintFilter(BlueprintClassData))
95     Переходит к следующей итерации — continue;
99   Объявляет — UBlueprint* BlueprintAsset = Cast<UBlueprint>(BlueprintClassData.GetAsset());
100   Объявляет — UClass* LoadedClass = BlueprintAsset->GeneratedClass;
101   Если (ensure(LoadedClass && BlueprintAsset->ParentClass))
103     Вызывает Result.Add(LoadedClass)
106 Возвращает Result
```

<a id="sym-884725"></a>

## UFavoriteFilterContainer::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 110 · function

```
void UFavoriteFilterContainer::PostInitProperties()
```

AST · строки 110–122

```
112 Вызывает Super::PostInitProperties()
114 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
115 Если (ensure(AssetRegistry))
117   Записывает в OnAssetDeleted значение AssetRegistry->OnAssetRemoved().AddLambda([this](const FAssetData& AssetData) { CleanseFavorites(); })
```

<a id="sym-884726"></a>

## UFavoriteFilterContainer::PostInitProperties::__anona9a40f7b0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 118 · function

```
UFavoriteFilterContainer::PostInitProperties::__anona9a40f7b0202(const FAssetData& AssetData)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this]
119 Вызывает CleanseFavorites()
```

<a id="sym-884727"></a>

## UFavoriteFilterContainer::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 124 · function

```
void UFavoriteFilterContainer::BeginDestroy()
```

AST · строки 124–133

```
126 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
127 Если (AssetRegistry)
129   Вызывает AssetRegistry->OnAssetRemoved().Remove(OnAssetDeleted)
132 Вызывает Super::BeginDestroy()
```

<a id="sym-884728"></a>

## UFavoriteFilterContainer::AddToFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 135 · function

```
void UFavoriteFilterContainer::AddToFavorites(const TSubclassOf<ULevelSnapshotFilter> & NewFavoriteClass)
```

AST · строки 135–150

```
137 Если (!ensure(NewFavoriteClass))
139   Завершает вызов без значения
142 Объявляет — const int32 NewIndex = Favorites.AddUnique(NewFavoriteClass);
143 Объявляет — const bool bWasNew = NewIndex != INDEX_NONE;
144 Если (ensure(bWasNew))
146   Вызывает OnFavoritesChanged.Broadcast()
149 Вызывает CleanseFavorites()
```

<a id="sym-884729"></a>

## UFavoriteFilterContainer::RemoveFromFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 152 · function

```
void UFavoriteFilterContainer::RemoveFromFavorites(const TSubclassOf<ULevelSnapshotFilter> & NoLongerFavoriteClass)
```

AST · строки 152–177

```
154 Если (!ensure(NoLongerFavoriteClass))
156   Завершает вызов без значения
159 Объявляет — const bool bIsBlueprint = IsBlueprintClass(NoLongerFavoriteClass);
160 Если (bIsBlueprint && bIncludeAllBlueprintClasses)
162   Записывает в bIncludeAllBlueprintClasses значение false
164 Если (!bIsBlueprint && bIncludeAllNativeClasses)
166   Записывает в bIncludeAllNativeClasses значение false
169 Объявляет — const int32 NumberItemsRemoved = Favorites.RemoveSingle(NoLongerFavoriteClass);
170 Объявляет — const bool bWasItemRemoved = NumberItemsRemoved != INDEX_NONE;
171 Если (ensure(bWasItemRemoved))
173   Вызывает OnFavoritesChanged.Broadcast()
176 Вызывает CleanseFavorites()
```

<a id="sym-884730"></a>

## UFavoriteFilterContainer::ClearFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 179 · function

```
void UFavoriteFilterContainer::ClearFavorites()
```

AST · строки 179–183

```
181 Вызывает Favorites.Empty()
182 Вызывает OnFavoritesChanged.Broadcast()
```

<a id="sym-884731"></a>

## UFavoriteFilterContainer::ShouldIncludeAllClassesInCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 185 · function

```
bool UFavoriteFilterContainer::ShouldIncludeAllClassesInCategory(FName CategoryName) const
```

AST · строки 185–196

```
187 Если (CategoryName == NativeClassesCategoryName)
189   Возвращает bIncludeAllNativeClasses
191 Если (CategoryName == BlueprintClassesCategoryName)
193   Возвращает bIncludeAllBlueprintClasses
195 Возвращает false
```

<a id="sym-884732"></a>

## UFavoriteFilterContainer::SetShouldIncludeAllClassesInCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 198 · function

```
void UFavoriteFilterContainer::SetShouldIncludeAllClassesInCategory(FName CategoryName,bool bShouldIncludeAll)
```

AST · строки 198–208

```
200 Если (CategoryName == NativeClassesCategoryName)
202   Вызывает SetIncludeAllNativeClasses(bShouldIncludeAll)
204 Если (CategoryName == BlueprintClassesCategoryName)
206   Вызывает SetIncludeAllBlueprintClasses(bShouldIncludeAll)
```

<a id="sym-884733"></a>

## UFavoriteFilterContainer::GetFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 210 · function

```
const TArray<TSubclassOf<ULevelSnapshotFilter>> & UFavoriteFilterContainer::GetFavorites() const
```

Границы Ctags · строки 210–213

```
212 Возвращает Favorites
```

<a id="sym-884734"></a>

## UFavoriteFilterContainer::GetCommonFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 215 · function

```
TArray<TSubclassOf<ULevelSnapshotFilter>> UFavoriteFilterContainer::GetCommonFilters() const
```

AST · строки 215–220

```
218 Объявляет — static TArray<TSubclassOf<ULevelSnapshotFilter>> CachedResult = FindNativeFilterClasses(true);
219 Возвращает CachedResult
```

<a id="sym-884735"></a>

## UFavoriteFilterContainer::GetAllAvailableFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 222 · function

```
TArray<TSubclassOf<ULevelSnapshotFilter>> UFavoriteFilterContainer::GetAllAvailableFilters() const
```

AST · строки 222–238

```
224 Объявляет — TArray<TSubclassOf<ULevelSnapshotFilter>> Result;
225 Объявляет — TArray<TSubclassOf<ULevelSnapshotFilter>> NativeFilters = GetAvailableNativeFilters();
226 Объявляет — TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>> BlueprintFilters = GetAvailableBlueprintFilters();
228 Перебор — for (const TSubclassOf<ULevelSnapshotFilter>& FilterClass : NativeFilters)
230   Вызывает Result.Add(FilterClass)
232 Перебор — for (const TSubclassOf<ULevelSnapshotBlueprintFilter>& FilterClass : BlueprintFilters)
234   Вызывает Result.Add(FilterClass)
237 Возвращает Result
```

<a id="sym-884736"></a>

## UFavoriteFilterContainer::GetCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 240 · function

```
TArray<FName> UFavoriteFilterContainer::GetCategories() const
```

AST · строки 240–255

```
242 Объявляет — TArray<FName> ReturnValue;
244 Если (GetAvailableNativeFilters().Num() > 0)
246   Вызывает ReturnValue.Add(NativeClassesCategoryName)
249 Если (GetAvailableBlueprintFilters().Num() > 0)
251   Вызывает ReturnValue.Add(BlueprintClassesCategoryName)
254 Возвращает ReturnValue
```

<a id="sym-884737"></a>

## UFavoriteFilterContainer::CategoryNameToText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 257 · function

```
FText UFavoriteFilterContainer::CategoryNameToText(FName CategoryName) const
```

Возвращает результат FText::FromName с аргументами CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FText::FromName(CategoryName)
```

<a id="sym-884738"></a>

## UFavoriteFilterContainer::GetFiltersInCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 262 · function

```
TArray<TSubclassOf<ULevelSnapshotFilter>> UFavoriteFilterContainer::GetFiltersInCategory(FName CategoryName) const
```

AST · строки 262–276

```
264 Если (CategoryName == NativeClassesCategoryName)
266   Возвращает GetAvailableNativeFilters()
268 Если (CategoryName == BlueprintClassesCategoryName)
270   Объявляет — TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>> BlueprintFilters = GetAvailableBlueprintFilters();
271   Объявляет — TArray<TSubclassOf<ULevelSnapshotFilter>> Result;
272   Вызывает Algo::Transform(BlueprintFilters, Result, [](const TSubclassOf<ULevelSnapshotBlueprintFilter>& Filter) { return Filter; })
273   Возвращает Result
275 Возвращает {}
```

<a id="sym-884739"></a>

## UFavoriteFilterContainer::GetFiltersInCategory::__anona9a40f7b0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 272 · function

```
UFavoriteFilterContainer::GetFiltersInCategory::__anona9a40f7b0302(const TSubclassOf<ULevelSnapshotBlueprintFilter>& Filter)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — []
272 Возвращает Filter
```

<a id="sym-884740"></a>

## UFavoriteFilterContainer::CleanseFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 278 · function

```
void UFavoriteFilterContainer::CleanseFavorites()
```

AST · строки 278–294

```
280 Объявляет — const int32 NumBeforeRemoval = Favorites.Num();
281 Цикл — for (int32 i = 0; i < Favorites.Num(); ++i)
283   Если (Favorites[i] == nullptr)
285     Вызывает Favorites.RemoveAt(i)
286     Операция — --i
290 Если (NumBeforeRemoval != Favorites.Num())
292   Вызывает OnFavoritesChanged.Broadcast()
```

<a id="sym-884741"></a>

## UFavoriteFilterContainer::SetIncludeAllNativeClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 296 · function

```
void UFavoriteFilterContainer::SetIncludeAllNativeClasses(bool bShouldIncludeNative)
```

AST · строки 296–318

```
298 Если (bShouldIncludeNative == bIncludeAllNativeClasses)
300   Завершает вызов без значения
302 Записывает в bIncludeAllNativeClasses значение bShouldIncludeNative
304 Объявляет — const TArray<TSubclassOf<ULevelSnapshotFilter>>& NativeClasses = GetAvailableNativeFilters();
305 Перебор — for (const TSubclassOf<ULevelSnapshotFilter>& Filter : NativeClasses)
307   Если (bShouldIncludeNative)
309     Вызывает Favorites.AddUnique(Filter)
311   Иначе
313     Вызывает Favorites.RemoveSingle(Filter)
317 Вызывает OnFavoritesChanged.Broadcast()
```

<a id="sym-884742"></a>

## UFavoriteFilterContainer::SetIncludeAllBlueprintClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 320 · function

```
void UFavoriteFilterContainer::SetIncludeAllBlueprintClasses(bool bShouldIncludeBlueprint)
```

AST · строки 320–342

```
322 Если (bShouldIncludeBlueprint == bIncludeAllBlueprintClasses)
324   Завершает вызов без значения
326 Записывает в bIncludeAllBlueprintClasses значение bShouldIncludeBlueprint
328 Объявляет — const TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>>& BlueprintClasses = GetAvailableBlueprintFilters();
329 Перебор — for (const TSubclassOf<ULevelSnapshotBlueprintFilter>& Filter : BlueprintClasses)
331   Если (bShouldIncludeBlueprint)
333     Вызывает Favorites.AddUnique(Filter)
335   Иначе
337     Вызывает Favorites.RemoveSingle(Filter)
341 Вызывает OnFavoritesChanged.Broadcast()
```

<a id="sym-884743"></a>

## UFavoriteFilterContainer::ShouldIncludeAllNativeClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 344 · function

```
bool UFavoriteFilterContainer::ShouldIncludeAllNativeClasses() const
```

AST · строки 344–347

```
346 Возвращает bIncludeAllNativeClasses
```

<a id="sym-884744"></a>

## UFavoriteFilterContainer::ShouldIncludeAllBlueprintClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 349 · function

```
bool UFavoriteFilterContainer::ShouldIncludeAllBlueprintClasses() const
```

AST · строки 349–352

```
351 Возвращает bIncludeAllBlueprintClasses
```

<a id="sym-884745"></a>

## UFavoriteFilterContainer::GetAvailableNativeFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 354 · function

```
const TArray<TSubclassOf<ULevelSnapshotFilter>> & UFavoriteFilterContainer::GetAvailableNativeFilters() const
```

Границы Ctags · строки 354–359

```
357 Объявляет — static TArray<TSubclassOf<ULevelSnapshotFilter>> CachedResult = FindNativeFilterClasses(false);
358 Возвращает CachedResult
```

<a id="sym-884746"></a>

## UFavoriteFilterContainer::GetAvailableBlueprintFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.cpp, строка 361 · function

```
TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>> UFavoriteFilterContainer::GetAvailableBlueprintFilters() const
```

Возвращает результат FindBlueprintFilterClasses без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–365

```
364 Возвращает FindBlueprintFilterClasses()
```

<a id="sym-884747"></a>

## UFavoriteFilterContainer::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 22 · prototype

```
void UFavoriteFilterContainer::PostInitProperties()
```

[Разбор связанной реализации](symbols-0885.md#sym-884725)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884748"></a>

## UFavoriteFilterContainer::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 23 · prototype

```
void UFavoriteFilterContainer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0885.md#sym-884727)

<a id="sym-884749"></a>

## UFavoriteFilterContainer::AddToFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 26 · prototype

```
void UFavoriteFilterContainer::AddToFavorites(const TSubclassOf<ULevelSnapshotFilter> & NewFavoriteClass)
```

[Разбор связанной реализации](symbols-0885.md#sym-884728)

<a id="sym-884750"></a>

## UFavoriteFilterContainer::RemoveFromFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 27 · prototype

```
void UFavoriteFilterContainer::RemoveFromFavorites(const TSubclassOf<ULevelSnapshotFilter> & NoLongerFavoriteClass)
```

[Разбор связанной реализации](symbols-0885.md#sym-884729)

<a id="sym-884751"></a>

## UFavoriteFilterContainer::ClearFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 28 · prototype

```
void UFavoriteFilterContainer::ClearFavorites()
```

[Разбор связанной реализации](symbols-0885.md#sym-884730)

<a id="sym-884752"></a>

## UFavoriteFilterContainer::ShouldIncludeAllClassesInCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 30 · prototype

```
bool UFavoriteFilterContainer::ShouldIncludeAllClassesInCategory(FName CategoryName) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884731)

<a id="sym-884753"></a>

## UFavoriteFilterContainer::SetShouldIncludeAllClassesInCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 31 · prototype

```
void UFavoriteFilterContainer::SetShouldIncludeAllClassesInCategory(FName CategoryName,bool bShouldIncludeAll)
```

[Разбор связанной реализации](symbols-0885.md#sym-884732)

<a id="sym-884754"></a>

## UFavoriteFilterContainer::GetFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 33 · prototype

```
const TArray<TSubclassOf<ULevelSnapshotFilter>> & UFavoriteFilterContainer::GetFavorites() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884733)

<a id="sym-884755"></a>

## UFavoriteFilterContainer::GetCommonFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 35 · prototype

```
TArray<TSubclassOf<ULevelSnapshotFilter>> UFavoriteFilterContainer::GetCommonFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884734)

Комментарий исходника

```
Gets filters with the CommonSnapshotFilter uclass meta tag.
```

<a id="sym-884756"></a>

## UFavoriteFilterContainer::GetAllAvailableFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 37 · prototype

```
TArray<TSubclassOf<ULevelSnapshotFilter>> UFavoriteFilterContainer::GetAllAvailableFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884735)

Комментарий исходника

```
Gets all valid filter subclasses
```

<a id="sym-884757"></a>

## UFavoriteFilterContainer::GetCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 39 · prototype

```
TArray<FName> UFavoriteFilterContainer::GetCategories() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884736)

<a id="sym-884758"></a>

## UFavoriteFilterContainer::CategoryNameToText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 40 · prototype

```
FText UFavoriteFilterContainer::CategoryNameToText(FName CategoryName) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884737)

<a id="sym-884759"></a>

## UFavoriteFilterContainer::GetFiltersInCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 41 · prototype

```
TArray<TSubclassOf<ULevelSnapshotFilter>> UFavoriteFilterContainer::GetFiltersInCategory(FName CategoryName) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884738)

<a id="sym-884760"></a>

## UFavoriteFilterContainer::DECLARE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 43 · prototype

```
UFavoriteFilterContainer::DECLARE_EVENT(UFavoriteFilterContainer,FOnFavoritesModified)
```

Явное объявление · строки 43–43

```
Объявляет событие. Аргументы объявления — (UFavoriteFilterContainer,FOnFavoritesModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-884761"></a>

## UFavoriteFilterContainer::CleanseFavorites

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 48 · prototype

```
void UFavoriteFilterContainer::CleanseFavorites()
```

[Разбор связанной реализации](symbols-0885.md#sym-884740)

<a id="sym-884762"></a>

## UFavoriteFilterContainer::SetIncludeAllNativeClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 50 · prototype

```
void UFavoriteFilterContainer::SetIncludeAllNativeClasses(bool bShouldIncludeNative)
```

[Разбор связанной реализации](symbols-0885.md#sym-884741)

<a id="sym-884763"></a>

## UFavoriteFilterContainer::SetIncludeAllBlueprintClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 51 · prototype

```
void UFavoriteFilterContainer::SetIncludeAllBlueprintClasses(bool bShouldIncludeBlueprint)
```

[Разбор связанной реализации](symbols-0885.md#sym-884742)

<a id="sym-884764"></a>

## UFavoriteFilterContainer::ShouldIncludeAllNativeClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 52 · prototype

```
bool UFavoriteFilterContainer::ShouldIncludeAllNativeClasses() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884743)

<a id="sym-884765"></a>

## UFavoriteFilterContainer::ShouldIncludeAllBlueprintClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 53 · prototype

```
bool UFavoriteFilterContainer::ShouldIncludeAllBlueprintClasses() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884744)

<a id="sym-884766"></a>

## UFavoriteFilterContainer::GetAvailableNativeFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 56 · prototype

```
const TArray<TSubclassOf<ULevelSnapshotFilter>> & UFavoriteFilterContainer::GetAvailableNativeFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884745)

Комментарий исходника

```
Gets C++ filters without CommonSnapshotFilter tag.
```

<a id="sym-884767"></a>

## UFavoriteFilterContainer::GetAvailableBlueprintFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FavoriteFilterContainer.h, строка 58 · prototype

```
TArray<TSubclassOf<ULevelSnapshotBlueprintFilter>> UFavoriteFilterContainer::GetAvailableBlueprintFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884746)

Комментарий исходника

```
Gets Blueprint filters without CommonSnapshotFilter tag; they cannot have this tag btw.
```

<a id="sym-884768"></a>

## FFilterListData::UpdateFilteredList

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.cpp, строка 16 · function

```
void FFilterListData::UpdateFilteredList(UWorld * World,ULevelSnapshot * FromSnapshot,ULevelSnapshotFilter * FilterToApply)
```

AST · строки 16–27

```
18 Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(UpdateFilteredList)
21 Объявляет — const int32 ExpectedAmountOfWork = FromSnapshot->GetNumSavedActors();
22 Объявляет — FScopedSlowTask DiffDeserializedActors(ExpectedAmountOfWork, LOCTEXT("DiffingActorsKey", "Diffing actors"));
23 Вызывает DiffDeserializedActors.MakeDialogDelayed(1.f)
25 Записывает в RelatedSnapshot значение FromSnapshot
26 Записывает в SelectionMap значение ULevelSnapshotsFilteringLibrary::DiffAndFilterSnapshot(World, FromSnapshot, FilterToApply)
```

<a id="sym-884769"></a>

## FFilterListData::GetSnapshotCounterpartFor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.cpp, строка 29 · function

```
TWeakObjectPtr<AActor> FFilterListData::GetSnapshotCounterpartFor(const AActor * WorldActor) const
```

AST · строки 29–34

```
31 Объявляет — const TOptional<TNonNullPtr<AActor>> DeserializedActor = RelatedSnapshot->GetDeserializedActor(WorldActor);
32 Возвращает ensureAlwaysMsgf(DeserializedActor, TEXT("Deserialized actor does no exist. Either the snapshots's container world was deleted or the snapshot has no counterpart for this actor")) ? DeserializedActor->Get() : nullptr
```

<a id="sym-884770"></a>

## FFilterListData::ForEachModifiedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.cpp, строка 36 · function

```
void FFilterListData::ForEachModifiedActor(TFunctionRef<void (AActor *)> Callback) const
```

AST · строки 36–51

```
38 Объявляет — TSet<AActor*> AlreadyVisited;
39 Вызывает SelectionMap.ForEachModifiedObject([&AlreadyVisited, Callback](const FSoftObjectPath& ModifiedObject) { UObject* Resolved = ModifiedObject.ResolveObject(); AActor* Actor = Cast<AActor>(Resolved); Actor = Actor ? Actor : Resolved->GetTypedOuter<AActor>(); if (Actor && !AlreadyVisited.Contains(Actor)) { AlreadyVisited.Add(Actor); Callback(Actor); } })
```

<a id="sym-884771"></a>

## FFilterListData::ForEachModifiedActor::__anon7c0be8ce0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.cpp, строка 40 · function

```
FFilterListData::ForEachModifiedActor::__anon7c0be8ce0102(const FSoftObjectPath& ModifiedObject)
```

Лямбда AST · строки 40–50

```
39 Захват лямбды — [&AlreadyVisited, Callback]
41 Объявляет — UObject* Resolved = ModifiedObject.ResolveObject();
42 Объявляет — AActor* Actor = Cast<AActor>(Resolved);
43 Записывает в Actor значение Actor ? Actor : Resolved->GetTypedOuter<AActor>()
45 Если (Actor && !AlreadyVisited.Contains(Actor))
47   Вызывает AlreadyVisited.Add(Actor)
48   Вызывает Callback(Actor)
```

<a id="sym-884772"></a>

## FFilterListData::HasAnyModifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.cpp, строка 53 · function

```
bool FFilterListData::HasAnyModifiedActors() const
```

Возвращает результат SelectionMap.HasAnyModifiedActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SelectionMap.HasAnyModifiedActors()
```

<a id="sym-884773"></a>

## FFilterListData::UpdateFilteredList

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 16 · prototype

```
void FFilterListData::UpdateFilteredList(UWorld * World,ULevelSnapshot * FromSnapshot,ULevelSnapshotFilter * FilterToApply)
```

[Разбор связанной реализации](symbols-0885.md#sym-884768)

<a id="sym-884774"></a>

## FFilterListData::GetSnapshotCounterpartFor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 19 · prototype

```
TWeakObjectPtr<AActor> FFilterListData::GetSnapshotCounterpartFor(const AActor * WorldActor) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884769)

Комментарий исходника

```
If WorldActor is modified, returns the deserialized actor. If WorldActor is not modified, returns itself.
```

<a id="sym-884775"></a>

## FFilterListData::ForEachModifiedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 21 · prototype

```
void FFilterListData::ForEachModifiedActor(TFunctionRef<void (AActor *)> Callback) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884770)

<a id="sym-884776"></a>

## FFilterListData::HasAnyModifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 22 · prototype

```
bool FFilterListData::HasAnyModifiedActors() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884772)

<a id="sym-884777"></a>

## FFilterListData::GetModifiedEditorObjectsSelectedProperties_AllowedByFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 24 · function

```
const FPropertySelectionMap & FFilterListData::GetModifiedEditorObjectsSelectedProperties_AllowedByFilter() const
```

Границы Ctags · строки 24–24

```
24 Возвращает SelectionMap
```

<a id="sym-884778"></a>

## FFilterListData::GetRemovedOriginalActorPaths_AllowedByFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 25 · function

```
const TSet<FSoftObjectPath> & FFilterListData::GetRemovedOriginalActorPaths_AllowedByFilter() const
```

Возвращает результат SelectionMap.GetDeletedActorsToRespawn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–25

```
25 Возвращает SelectionMap.GetDeletedActorsToRespawn()
```

<a id="sym-884779"></a>

## FFilterListData::GetAddedWorldActors_AllowedByFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterListData.h, строка 26 · function

```
const TSet<TWeakObjectPtr<AActor>> & FFilterListData::GetAddedWorldActors_AllowedByFilter() const
```

Возвращает результат SelectionMap.GetNewActorsToDespawn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает SelectionMap.GetNewActorsToDespawn()
```

<a id="sym-884780"></a>

## UFilterLoader::OverwriteExisting

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 14 · function

```
void UFilterLoader::OverwriteExisting()
```

AST · строки 14–67

```
16 Объявляет — const TOptional<FAssetData> AssetData = GetAssetLastSavedOrLoaded();
17 Если (!ensure(AssetData.IsSet()))
19   Завершает вызов без значения
23 Объявляет — UObject* AssetDuplicatedAtCorrectPath = [this, &AssetData]() { const FString NewPackageName = *AssetData->PackageName.ToString(); UPackage* DuplicatedPackage = CreatePackage(*NewPackageName); UObject* DuplicatedAsset = StaticDuplicateObject(AssetBeingEdited, DuplicatedPackage, *AssetData->AssetName.ToString()); if (DuplicatedAsset != nullptr) { // update duplicated asset & notify asset registry if (AssetBeingEdited->HasAnyFlags(RF_Transient)) { DuplicatedAsset->ClearFlags(RF_Transient); DuplicatedAsset->SetFlags(RF_Public | RF_Standalone); } if (AssetBeingEdited->GetOutermost()->HasAnyPackageFlags(PKG_DisallowExport)) { DuplicatedPackage->SetPackageFlags(PKG_DisallowExport); } DuplicatedAsset->MarkPackageDirty(); FAssetRegistryModule::AssetCreated(DuplicatedAsset); // update last save directory const FString PackageFilename = FPackageName::LongPackageNameToFilename(NewPackageName); const FString PackagePath = FPaths::GetPath(PackageFilename); FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, PackagePath); } return DuplicatedAsset; }();
54 Если (!ensure(AssetDuplicatedAtCorrectPath))
56   Завершает вызов без значения
59 Объявляет — TArray<UObject*> SavedAssets;
60 Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ AssetDuplicatedAtCorrectPath->GetOutermost() }, true, false)
62 Объявляет — ULevelSnapshotsFilterPreset* Filter = Cast<ULevelSnapshotsFilterPreset>(AssetDuplicatedAtCorrectPath);
63 Если (ensure(Filter))
65   Вызывает OnSaveOrLoadAssetOnDisk(Filter)
```

<a id="sym-884781"></a>

## UFilterLoader::OverwriteExisting::__anon627df46f0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 24 · function

```
UFilterLoader::OverwriteExisting::__anon627df46f0102()
```

Лямбда AST · строки 24–53

```
23 Захват лямбды — [this, &AssetData]
25 Объявляет — const FString NewPackageName = *AssetData->PackageName.ToString();
26 Объявляет — UPackage* DuplicatedPackage = CreatePackage(*NewPackageName);
27 Объявляет — UObject* DuplicatedAsset = StaticDuplicateObject(AssetBeingEdited, DuplicatedPackage, *AssetData->AssetName.ToString());
29 Если (DuplicatedAsset != nullptr)
32   Если (AssetBeingEdited->HasAnyFlags(RF_Transient))
34     Вызывает DuplicatedAsset->ClearFlags(RF_Transient)
35     Вызывает DuplicatedAsset->SetFlags(RF_Public | RF_Standalone)
38   Если (AssetBeingEdited->GetOutermost()->HasAnyPackageFlags(PKG_DisallowExport))
40     Вызывает DuplicatedPackage->SetPackageFlags(PKG_DisallowExport)
43   Вызывает DuplicatedAsset->MarkPackageDirty()
44   Вызывает FAssetRegistryModule::AssetCreated(DuplicatedAsset)
47   Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(NewPackageName);
48   Объявляет — const FString PackagePath = FPaths::GetPath(PackageFilename);
50   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, PackagePath)
52 Возвращает DuplicatedAsset
```

<a id="sym-884782"></a>

## UFilterLoader::SaveAs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 69 · function

```
void UFilterLoader::SaveAs()
```

AST · строки 69–81

```
71 Объявляет — TArray<UObject*> SavedAssets;
72 Вызывает FEditorFileUtils::SaveAssetsAs({ AssetBeingEdited }, SavedAssets)
75 Объявляет — const bool bSavedSuccessfully = SavedAssets.Num() == 1;
76 Если (bSavedSuccessfully)
78   Объявляет — UObject* SavedAssetOnDisk = SavedAssets[0];
79   Вызывает OnSaveOrLoadAssetOnDisk(Cast<ULevelSnapshotsFilterPreset>(SavedAssetOnDisk))
```

<a id="sym-884783"></a>

## UFilterLoader::LoadAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 83 · function

```
void UFilterLoader::LoadAsset(const FAssetData & PickedAsset)
```

AST · строки 83–98

```
85 Объявляет — UObject* LoadedAsset = PickedAsset.GetAsset();
86 Если (!ensure(LoadedAsset) || !ensure(Cast<ULevelSnapshotsFilterPreset>(LoadedAsset)))
88   Завершает вызов без значения
91 Объявляет — ULevelSnapshotsFilterPreset* Filter = Cast<ULevelSnapshotsFilterPreset>(LoadedAsset);
92 Если (ensure(Filter))
94   Объявляет — FScopedTransaction Transaction(FText::FromString("Load filter preset"));
95   Вызывает Modify()
96   Вызывает OnSaveOrLoadAssetOnDisk(Filter)
```

<a id="sym-884784"></a>

## UFilterLoader::GetAssetLastSavedOrLoaded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 100 · function

```
TOptional<FAssetData> UFilterLoader::GetAssetLastSavedOrLoaded() const
```

AST · строки 100–104

```
102 Объявляет — UObject* Result = AssetLastSavedOrLoaded.TryLoad();
103 Возвращает Result ? FAssetData(Result) : TOptional<FAssetData>()
```

<a id="sym-884785"></a>

## UFilterLoader::PostTransacted

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 106 · function

```
void UFilterLoader::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 106–114

```
108 Вызывает Super::PostTransacted(TransactionEvent)
110 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
112   Вызывает OnFilterChanged.Broadcast(AssetBeingEdited)
```

<a id="sym-884786"></a>

## UFilterLoader::SetAssetBeingEdited

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 116 · function

```
void UFilterLoader::SetAssetBeingEdited(ULevelSnapshotsFilterPreset * NewAssetBeingEdited)
```

Выполняет присваивание AssetBeingEdited из NewAssetBeingEdited. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в AssetBeingEdited значение NewAssetBeingEdited
```

<a id="sym-884787"></a>

## UFilterLoader::OnSaveOrLoadAssetOnDisk

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 121 · function

```
void UFilterLoader::OnSaveOrLoadAssetOnDisk(ULevelSnapshotsFilterPreset * AssetOnDisk)
```

AST · строки 121–132

```
123 Вызывает SetAssetLastSavedOrLoaded(AssetOnDisk)
126 Объявляет — ULevelSnapshotsFilterPreset* DuplicatedFilter = DuplicateObject<ULevelSnapshotsFilterPreset>(AssetOnDisk, GetOutermost());
128 Вызывает DuplicatedFilter->SetFlags(RF_Transient)
130 Вызывает SetAssetBeingEdited(DuplicatedFilter)
131 Вызывает OnFilterChanged.Broadcast(DuplicatedFilter)
```

<a id="sym-884788"></a>

## UFilterLoader::SetAssetLastSavedOrLoaded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.cpp, строка 134 · function

```
void UFilterLoader::SetAssetLastSavedOrLoaded(ULevelSnapshotsFilterPreset * NewSavedAsset)
```

AST · строки 134–138

```
136 Записывает в AssetLastSavedOrLoaded значение NewSavedAsset
137 Вызывает OnFilterWasSavedOrLoaded.Broadcast()
```

<a id="sym-884789"></a>

## UFilterLoader::OverwriteExisting

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 21 · prototype

```
void UFilterLoader::OverwriteExisting()
```

[Разбор связанной реализации](symbols-0885.md#sym-884780)

<a id="sym-884790"></a>

## UFilterLoader::SaveAs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 22 · prototype

```
void UFilterLoader::SaveAs()
```

[Разбор связанной реализации](symbols-0885.md#sym-884782)

<a id="sym-884791"></a>

## UFilterLoader::LoadAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 23 · prototype

```
void UFilterLoader::LoadAsset(const FAssetData & PickedAsset)
```

[Разбор связанной реализации](symbols-0885.md#sym-884783)

<a id="sym-884792"></a>

## UFilterLoader::GetAssetLastSavedOrLoaded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 25 · prototype

```
TOptional<FAssetData> UFilterLoader::GetAssetLastSavedOrLoaded() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884784)

<a id="sym-884793"></a>

## UFilterLoader::PostTransacted

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 28 · prototype

```
void UFilterLoader::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0885.md#sym-884785)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884794"></a>

## UFilterLoader::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 31 · prototype

```
UFilterLoader::DECLARE_EVENT_OneParam(UFilterLoader,FOnLoadedFilters,ULevelSnapshotsFilterPreset *)
```

Явное объявление · строки 31–31

```
Объявляет событие. Аргументы объявления — (UFilterLoader,FOnLoadedFilters,ULevelSnapshotsFilterPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884795"></a>

## UFilterLoader::DECLARE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 35 · prototype

```
UFilterLoader::DECLARE_EVENT(UFilterLoader,FOnFilterWasSavedOrLoaded)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (UFilterLoader,FOnFilterWasSavedOrLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-884796"></a>

## UFilterLoader::SetAssetBeingEdited

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 42 · prototype

```
void UFilterLoader::SetAssetBeingEdited(ULevelSnapshotsFilterPreset * NewAssetBeingEdited)
```

[Разбор связанной реализации](symbols-0885.md#sym-884786)

<a id="sym-884797"></a>

## UFilterLoader::OnSaveOrLoadAssetOnDisk

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 44 · prototype

```
void UFilterLoader::OnSaveOrLoadAssetOnDisk(ULevelSnapshotsFilterPreset * AssetOnDisk)
```

[Разбор связанной реализации](symbols-0885.md#sym-884787)

<a id="sym-884798"></a>

## UFilterLoader::SetAssetLastSavedOrLoaded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilterLoader.h, строка 45 · prototype

```
void UFilterLoader::SetAssetLastSavedOrLoaded(ULevelSnapshotsFilterPreset * NewAsset)
```

[Разбор связанной реализации](symbols-0885.md#sym-884788)

<a id="sym-884799"></a>

## UFilteredResults::CleanReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 12 · function

```
void UFilteredResults::CleanReferences()
```

AST · строки 12–16

```
14 Записывает в FilteredData значение FFilterListData()
15 Вызывает PropertiesToRollback.Empty()
```

<a id="sym-884800"></a>

## UFilteredResults::SetActiveLevelSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 18 · function

```
void UFilteredResults::SetActiveLevelSnapshot(ULevelSnapshot * InActiveLevelSnapshot)
```

AST · строки 18–22

```
20 Записывает в UserSelectedSnapshot значение InActiveLevelSnapshot
21 Вызывает CleanReferences()
```

<a id="sym-884801"></a>

## UFilteredResults::SetUserFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 24 · function

```
void UFilteredResults::SetUserFilters(ULevelSnapshotFilter * InUserFilters)
```

Выполняет присваивание UserFilters из InUserFilters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в UserFilters значение InUserFilters
```

<a id="sym-884802"></a>

## UFilteredResults::UpdateFilteredResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 29 · function

```
void UFilteredResults::UpdateFilteredResults(UWorld * SelectedWorld)
```

AST · строки 29–39

```
31 Если (!ensure(UserSelectedSnapshot.IsValid()) || !ensure(UserFilters.IsValid()) || !ensure(SelectedWorld))
33   Завершает вызов без значения
37 Вызывает PropertiesToRollback.Empty(false)
38 Вызывает FilteredData.UpdateFilteredList(SelectedWorld, UserSelectedSnapshot.Get(), UserFilters.Get())
```

<a id="sym-884803"></a>

## UFilteredResults::SetPropertiesToRollback

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 41 · function

```
void UFilteredResults::SetPropertiesToRollback(const FPropertySelectionMap & InSelectionSet)
```

Выполняет присваивание PropertiesToRollback из InSelectionSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в PropertiesToRollback значение InSelectionSet
```

<a id="sym-884804"></a>

## UFilteredResults::GetPropertiesToRollback

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 46 · function

```
const FPropertySelectionMap & UFilteredResults::GetPropertiesToRollback() const
```

Границы Ctags · строки 46–49

```
48 Возвращает PropertiesToRollback
```

<a id="sym-884805"></a>

## UFilteredResults::GetFilteredData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 51 · function

```
FFilterListData & UFilteredResults::GetFilteredData()
```

Границы Ctags · строки 51–54

```
53 Возвращает FilteredData
```

<a id="sym-884806"></a>

## UFilteredResults::GetUserFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.cpp, строка 56 · function

```
TWeakObjectPtr<ULevelSnapshotFilter> UFilteredResults::GetUserFilters() const
```

AST · строки 56–59

```
58 Возвращает UserFilters
```

<a id="sym-884807"></a>

## UFilteredResults::CleanReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 23 · prototype

```
void UFilteredResults::CleanReferences()
```

[Разбор связанной реализации](symbols-0885.md#sym-884799)

<a id="sym-884808"></a>

## UFilteredResults::SetActiveLevelSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 25 · prototype

```
void UFilteredResults::SetActiveLevelSnapshot(ULevelSnapshot * InActiveLevelSnapshot)
```

[Разбор связанной реализации](symbols-0885.md#sym-884800)

<a id="sym-884809"></a>

## UFilteredResults::SetUserFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 26 · prototype

```
void UFilteredResults::SetUserFilters(ULevelSnapshotFilter * InUserFilters)
```

[Разбор связанной реализации](symbols-0885.md#sym-884801)

<a id="sym-884810"></a>

## UFilteredResults::UpdateFilteredResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 29 · prototype

```
void UFilteredResults::UpdateFilteredResults(UWorld * SelectedWorld)
```

[Разбор связанной реализации](symbols-0885.md#sym-884802)

Комментарий исходника

```
Extracts DeserializedActorsAndDesiredPaths and FilterResults is modified.
```

<a id="sym-884811"></a>

## UFilteredResults::SetPropertiesToRollback

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 31 · prototype

```
void UFilteredResults::SetPropertiesToRollback(const FPropertySelectionMap & InSelectionSet)
```

[Разбор связанной реализации](symbols-0885.md#sym-884803)

<a id="sym-884812"></a>

## UFilteredResults::GetPropertiesToRollback

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 32 · prototype

```
const FPropertySelectionMap & UFilteredResults::GetPropertiesToRollback() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884804)

<a id="sym-884813"></a>

## UFilteredResults::GetFilteredData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 34 · prototype

```
FFilterListData & UFilteredResults::GetFilteredData()
```

[Разбор связанной реализации](symbols-0885.md#sym-884805)

<a id="sym-884814"></a>

## UFilteredResults::GetUserFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/FilteredResults.h, строка 35 · prototype

```
TWeakObjectPtr<ULevelSnapshotFilter> UFilteredResults::GetUserFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884806)

<a id="sym-884815"></a>

## __anoneae9470a0111::AndChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 13 · function

```
EFilterResult::Type __anoneae9470a0111::AndChain(const TArray<UNegatableFilter * > & Children,ConjunctionFilterCallback FilterCallback)
```

AST · строки 13–32

```
15 Объявляет — bool bAtLeastOneFilterSaidInclude = false;
17 Перебор — for (UNegatableFilter* ChildFilter : Children)
19   Объявляет — const EFilterResult::Type ChildFilterResult = FilterCallback(ChildFilter);
22   Объявляет — const bool bShortCircuitAndChain = !EFilterResult::CanInclude(ChildFilterResult);
23   Если (bShortCircuitAndChain)
25     Возвращает EFilterResult::Exclude
28   Обновляет bAtLeastOneFilterSaidInclude операцией |= с EFilterResult::ShouldInclude(ChildFilterResult)
31 Возвращает bAtLeastOneFilterSaidInclude ? EFilterResult::Include : EFilterResult::DoNotCare
```

<a id="sym-884816"></a>

## __anoneae9470a0111::ExecuteAndChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 34 · function

```
EFilterResult::Type __anoneae9470a0111::ExecuteAndChain(bool bIgnoreFilter,const TArray<UNegatableFilter * > & Children,ConjunctionFilterCallback FilterCallback)
```

AST · строки 34–42

```
36 Если (bIgnoreFilter || Children.Num() == 0)
38   Возвращает EFilterResult::DoNotCare
41 Возвращает AndChain(Children, FilterCallback)
```

<a id="sym-884817"></a>

## UConjunctionFilter::GetChildrenMemberName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 45 · function

```
FName UConjunctionFilter::GetChildrenMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UConjunctionFilter, Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GET_MEMBER_NAME_CHECKED(UConjunctionFilter, Children)
```

<a id="sym-884818"></a>

## UConjunctionFilter::MarkTransactional

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 50 · function

```
void UConjunctionFilter::MarkTransactional()
```

AST · строки 50–59

```
52 Вызывает SetFlags(RF_Transactional)
54 Перебор — for (UNegatableFilter* Child : Children)
56   Вызывает Child->SetFlags(RF_Transactional)
57   Вызывает Child->GetChildFilter()->SetFlags(RF_Transactional)
```

<a id="sym-884819"></a>

## UConjunctionFilter::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 61 · function

```
UNegatableFilter * UConjunctionFilter::CreateChild(const TSubclassOf<ULevelSnapshotFilter> & FilterClass)
```

AST · строки 61–78

```
63 Если (!ensure(FilterClass.Get()))
65   Возвращает nullptr
68 Объявляет — FScopedTransaction Transaction(FText::FromString("Add filter to row"));
69 Вызывает Modify()
71 Объявляет — ULevelSnapshotFilter* FilterImplementation = NewObject<ULevelSnapshotFilter>(this, FilterClass.Get(), NAME_None, RF_Transactional);
72 Объявляет — UNegatableFilter* Child = UNegatableFilter::CreateNegatableFilter(FilterImplementation, this);
74 Вызывает Children.Add(Child)
75 Вызывает OnChildAdded.Broadcast(Child)
77 Возвращает Child
```

<a id="sym-884820"></a>

## UConjunctionFilter::RemoveChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 80 · function

```
void UConjunctionFilter::RemoveChild(UNegatableFilter * Child)
```

AST · строки 80–97

```
82 Если (!ensure(Child))
84   Завершает вызов без значения
87 Объявляет — FScopedTransaction Transaction(FText::FromString("Remove filter from row"));
88 Вызывает Modify()
90 Объявляет — const bool bRemovedChild = Children.RemoveSingle(Child) != 0;
91 Вызывает check(bRemovedChild)
92 Если (bRemovedChild)
94   Вызывает Child->OnRemoved()
95   Вызывает OnChildRemoved.Broadcast(Child)
```

<a id="sym-884821"></a>

## UConjunctionFilter::GetChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 99 · function

```
const TArray<UNegatableFilter * > & UConjunctionFilter::GetChildren() const
```

Границы Ctags · строки 99–102

```
101 Возвращает Children
```

<a id="sym-884822"></a>

## UConjunctionFilter::SetIsIgnored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 104 · function

```
void UConjunctionFilter::SetIsIgnored(bool Value)
```

AST · строки 104–113

```
106 Если (Value != bIgnoreFilter)
108   Объявляет — FScopedTransaction Transaction(FText::FromString("Change ignore row"));
109   Вызывает Modify()
111   Записывает в bIgnoreFilter значение Value
```

<a id="sym-884823"></a>

## UConjunctionFilter::OnRemoved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 115 · function

```
void UConjunctionFilter::OnRemoved()
```

AST · строки 115–121

```
117 Перебор — for (UNegatableFilter* Child : Children)
119   Вызывает Child->OnRemoved()
```

<a id="sym-884824"></a>

## UConjunctionFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 123 · function

```
EFilterResult::Type UConjunctionFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 123–129

```
125 Возвращает ExecuteAndChain(bIgnoreFilter, Children, [&Params](UNegatableFilter* Child) { return Child->IsActorValid(Params); })
```

<a id="sym-884825"></a>

## UConjunctionFilter::IsActorValid::__anoneae9470a0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 126 · function

```
UConjunctionFilter::IsActorValid::__anoneae9470a0202(UNegatableFilter* Child)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [&Params]
127 Возвращает Child->IsActorValid(Params)
```

<a id="sym-884826"></a>

## UConjunctionFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 131 · function

```
EFilterResult::Type UConjunctionFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 131–137

```
133 Возвращает ExecuteAndChain(bIgnoreFilter, Children, [&Params](UNegatableFilter* Child) { return Child->IsPropertyValid(Params); })
```

<a id="sym-884827"></a>

## UConjunctionFilter::IsPropertyValid::__anoneae9470a0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 134 · function

```
UConjunctionFilter::IsPropertyValid::__anoneae9470a0302(UNegatableFilter* Child)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [&Params]
135 Возвращает Child->IsPropertyValid(Params)
```

<a id="sym-884828"></a>

## UConjunctionFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 139 · function

```
EFilterResult::Type UConjunctionFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 139–145

```
141 Возвращает ExecuteAndChain(bIgnoreFilter, Children, [&Params](UNegatableFilter* Child) { return Child->IsDeletedActorValid(Params); })
```

<a id="sym-884829"></a>

## UConjunctionFilter::IsDeletedActorValid::__anoneae9470a0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 142 · function

```
UConjunctionFilter::IsDeletedActorValid::__anoneae9470a0402(UNegatableFilter* Child)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&Params]
143 Возвращает Child->IsDeletedActorValid(Params)
```

<a id="sym-884830"></a>

## UConjunctionFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 147 · function

```
EFilterResult::Type UConjunctionFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 147–153

```
149 Возвращает ExecuteAndChain(bIgnoreFilter, Children, [&Params](UNegatableFilter* Child) { return Child->IsAddedActorValid(Params); })
```

<a id="sym-884831"></a>

## UConjunctionFilter::IsAddedActorValid::__anoneae9470a0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.cpp, строка 150 · function

```
UConjunctionFilter::IsAddedActorValid::__anoneae9470a0502(UNegatableFilter* Child)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&Params]
151 Возвращает Child->IsAddedActorValid(Params)
```

<a id="sym-884832"></a>

## UConjunctionFilter::GetChildrenMemberName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 21 · prototype

```
FName UConjunctionFilter::GetChildrenMemberName()
```

[Разбор связанной реализации](symbols-0885.md#sym-884817)

<a id="sym-884833"></a>

## UConjunctionFilter::MarkTransactional

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 23 · prototype

```
void UConjunctionFilter::MarkTransactional()
```

[Разбор связанной реализации](symbols-0885.md#sym-884818)

<a id="sym-884834"></a>

## UConjunctionFilter::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 28 · prototype

```
UNegatableFilter * UConjunctionFilter::CreateChild(const TSubclassOf<ULevelSnapshotFilter> & FilterClass)
```

[Разбор связанной реализации](symbols-0885.md#sym-884819)

Комментарий исходника

```
Creates a new instance of FilterClass and places it in a new negatable filter.
The resulting negatable filter is added as child.
```

<a id="sym-884835"></a>

## UConjunctionFilter::RemoveChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 30 · prototype

```
void UConjunctionFilter::RemoveChild(UNegatableFilter * Child)
```

[Разбор связанной реализации](symbols-0885.md#sym-884820)

Комментарий исходника

```
Removes filter created by CreateChild.
```

<a id="sym-884836"></a>

## UConjunctionFilter::GetChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 31 · prototype

```
const TArray<UNegatableFilter * > & UConjunctionFilter::GetChildren() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884821)

<a id="sym-884837"></a>

## UConjunctionFilter::SetIsIgnored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 33 · prototype

```
void UConjunctionFilter::SetIsIgnored(bool Value)
```

[Разбор связанной реализации](symbols-0885.md#sym-884822)

<a id="sym-884838"></a>

## UConjunctionFilter::IsIgnored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 34 · function

```
bool UConjunctionFilter::IsIgnored() const
```

AST · строки 34–34

```
34 Возвращает bIgnoreFilter
```

<a id="sym-884839"></a>

## UConjunctionFilter::OnRemoved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 36 · prototype

```
void UConjunctionFilter::OnRemoved()
```

[Разбор связанной реализации](symbols-0885.md#sym-884823)

<a id="sym-884840"></a>

## UConjunctionFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 40 · prototype

```
EFilterResult::Type UConjunctionFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884824)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-884841"></a>

## UConjunctionFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 41 · prototype

```
EFilterResult::Type UConjunctionFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884826)

<a id="sym-884842"></a>

## UConjunctionFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 42 · prototype

```
EFilterResult::Type UConjunctionFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884828)

<a id="sym-884843"></a>

## UConjunctionFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 43 · prototype

```
EFilterResult::Type UConjunctionFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884830)

<a id="sym-884844"></a>

## UConjunctionFilter::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/ConjunctionFilter.h, строка 46 · prototype

```
UConjunctionFilter::DECLARE_EVENT_OneParam(UConjunctionFilter,FOnChildModified,UNegatableFilter *)
```

Явное объявление · строки 46–46

```
Объявляет событие. Аргументы объявления — (UConjunctionFilter,FOnChildModified,UNegatableFilter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884845"></a>

## __anonb2b65b4e0111::AreAllChildrenEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 13 · function

```
bool __anonb2b65b4e0111::AreAllChildrenEmpty(const TArray<UConjunctionFilter * > & AndFilters)
```

AST · строки 13–29

```
15 Если (AndFilters.Num() == 0)
17   Возвращает true
20 Перебор — for (UConjunctionFilter* Child : AndFilters)
22   Объявляет — const bool bIsEmpty = Child->GetChildren().Num() == 0;
23   Если (!bIsEmpty)
25     Возвращает false
28 Возвращает true
```

<a id="sym-884846"></a>

## __anonb2b65b4e0111::ExecuteOrChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 32 · function

```
EFilterResult::Type __anonb2b65b4e0111::ExecuteOrChain(const TArray<UConjunctionFilter * > & Children,FilterCallback && FilterCallback)
```

AST · строки 32–59

```
34 Если (AreAllChildrenEmpty(Children))
39   Возвращает EFilterResult::Include
42 Объявляет — bool bNoFilterSaidExclude = true;
44 Перебор — for (UConjunctionFilter* ChildFilter : Children)
46   Объявляет — const TEnumAsByte<EFilterResult::Type> ChildResult = FilterCallback(ChildFilter);
49   Объявляет — const bool bShortCircuitOrChain = EFilterResult::ShouldInclude(ChildResult);
50   Если (bShortCircuitOrChain)
52     Возвращает EFilterResult::Include
55   Обновляет bNoFilterSaidExclude операцией &= с EFilterResult::CanInclude(ChildResult)
58 Возвращает bNoFilterSaidExclude ? EFilterResult::DoNotCare : EFilterResult::Exclude
```

<a id="sym-884847"></a>

## ULevelSnapshotsFilterPreset::MarkTransactional

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 62 · function

```
void ULevelSnapshotsFilterPreset::MarkTransactional()
```

AST · строки 62–93

```
64 Вызывает SetFlags(RF_Transactional)
65 Перебор — for (UConjunctionFilter* Child : Children)
67   Вызывает Child->MarkTransactional()
70 Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddLambda([this](UObject* ModifiedObject, const FTransactionObjectEvent& TransactionInfo) { if (!ModifiedObject || bHasJustCreatedNewChild) { return; } const bool bChangedChildArray = ModifiedObject == this && TransactionInfo.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(ULevelSnapshotsFilterPreset, Children)); if (bChangedChildArray) { OnFilterModified.Broadcast(EFilterChangeType::RowChildFilterAddedOrRemoved); return; } const bool bChangedChildInstance = ModifiedObject != this && ModifiedObject->IsIn(this); const bool bConjunctionWasAddedOrRemoved = TransactionInfo.HasPendingKillChange(); if (bChangedChildInstance && !bConjunctionWasAddedOrRemoved) { const bool bConjunctionChildrenWereChanged = TransactionInfo.GetChangedProperties().Contains(UConjunctionFilter::GetChildrenMemberName()); const bool bModifiedFilterHierarchy = Cast<UConjunctionFilter>(ModifiedObject) && (bConjunctionWasAddedOrRemoved || bConjunctionChildrenWereChanged); OnFilterModified.Broadcast(bModifiedFilterHierarchy ? EFilterChangeType::RowChildFilterAddedOrRemoved : EFilterChangeType::FilterPropertyModified); } })
```

<a id="sym-884848"></a>

## ULevelSnapshotsFilterPreset::MarkTransactional::__anonb2b65b4e0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 71 · function

```
ULevelSnapshotsFilterPreset::MarkTransactional::__anonb2b65b4e0202(UObject* ModifiedObject, const FTransactionObjectEvent& TransactionInfo)
```

Лямбда AST · строки 71–92

```
70 Захват лямбды — [this]
72 Если (!ModifiedObject || bHasJustCreatedNewChild)
74   Завершает вызов без значения
77 Объявляет — const bool bChangedChildArray = ModifiedObject == this && TransactionInfo.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(ULevelSnapshotsFilterPreset, Children));
78 Если (bChangedChildArray)
80   Вызывает OnFilterModified.Broadcast(EFilterChangeType::RowChildFilterAddedOrRemoved)
81   Завершает вызов без значения
84 Объявляет — const bool bChangedChildInstance = ModifiedObject != this && ModifiedObject->IsIn(this);
85 Объявляет — const bool bConjunctionWasAddedOrRemoved = TransactionInfo.HasPendingKillChange();
86 Если (bChangedChildInstance && !bConjunctionWasAddedOrRemoved)
88   Объявляет — const bool bConjunctionChildrenWereChanged = TransactionInfo.GetChangedProperties().Contains(UConjunctionFilter::GetChildrenMemberName());
89   Объявляет — const bool bModifiedFilterHierarchy = Cast<UConjunctionFilter>(ModifiedObject) && (bConjunctionWasAddedOrRemoved || bConjunctionChildrenWereChanged);
90   Вызывает OnFilterModified.Broadcast(bModifiedFilterHierarchy ? EFilterChangeType::RowChildFilterAddedOrRemoved : EFilterChangeType::FilterPropertyModified)
```

<a id="sym-884849"></a>

## ULevelSnapshotsFilterPreset::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 95 · function

```
UConjunctionFilter * ULevelSnapshotsFilterPreset::CreateChild()
```

AST · строки 95–113

```
97 Объявляет — UConjunctionFilter* Child;
99 Объявляет — FScopedTransaction Transaction(FText::FromString("Add filter row"));
100 Вызывает Modify()
102 Записывает в Child значение NewObject<UConjunctionFilter>(this, UConjunctionFilter::StaticClass(), NAME_None, RF_Transactional)
103 Вызывает Children.Add(Child)
105 Вызывает OnFilterModified.Broadcast(EFilterChangeType::BlankRowAdded)
107 Записывает в bHasJustCreatedNewChild значение true
109 Записывает в bHasJustCreatedNewChild значение false
112 Возвращает Child
```

<a id="sym-884850"></a>

## ULevelSnapshotsFilterPreset::RemoveConjunction

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 115 · function

```
void ULevelSnapshotsFilterPreset::RemoveConjunction(UConjunctionFilter * Child)
```

AST · строки 115–126

```
117 Объявляет — FScopedTransaction Transaction(FText::FromString("Remove filter row"));
118 Вызывает Modify()
120 Объявляет — const bool bRemovedChild = Children.RemoveSingle(Child) != 0;
121 Если (ensure(bRemovedChild))
123   Вызывает Child->OnRemoved()
124   Вызывает OnFilterModified.Broadcast(EFilterChangeType::RowRemoved)
```

<a id="sym-884851"></a>

## ULevelSnapshotsFilterPreset::GetChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 128 · function

```
const TArray<UConjunctionFilter * > & ULevelSnapshotsFilterPreset::GetChildren() const
```

Границы Ctags · строки 128–131

```
130 Возвращает Children
```

<a id="sym-884852"></a>

## ULevelSnapshotsFilterPreset::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 133 · function

```
void ULevelSnapshotsFilterPreset::BeginDestroy()
```

AST · строки 133–142

```
135 Если (OnObjectTransactedHandle.IsValid())
137   Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnObjectTransactedHandle)
138   Вызывает OnObjectTransactedHandle.Reset()
141 Вызывает Super::BeginDestroy()
```

<a id="sym-884853"></a>

## ULevelSnapshotsFilterPreset::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 144 · function

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 144–150

```
146 Возвращает ExecuteOrChain(Children, [&Params](UConjunctionFilter* Child) { return Child->IsActorValid(Params); })
```

<a id="sym-884854"></a>

## ULevelSnapshotsFilterPreset::IsActorValid::__anonb2b65b4e0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 147 · function

```
ULevelSnapshotsFilterPreset::IsActorValid::__anonb2b65b4e0302(UConjunctionFilter* Child)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [&Params]
148 Возвращает Child->IsActorValid(Params)
```

<a id="sym-884855"></a>

## ULevelSnapshotsFilterPreset::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 152 · function

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 152–158

```
154 Возвращает ExecuteOrChain(Children, [&Params](UConjunctionFilter* Child) { return Child->IsPropertyValid(Params); })
```

<a id="sym-884856"></a>

## ULevelSnapshotsFilterPreset::IsPropertyValid::__anonb2b65b4e0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 155 · function

```
ULevelSnapshotsFilterPreset::IsPropertyValid::__anonb2b65b4e0402(UConjunctionFilter* Child)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [&Params]
156 Возвращает Child->IsPropertyValid(Params)
```

<a id="sym-884857"></a>

## ULevelSnapshotsFilterPreset::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 160 · function

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 160–166

```
162 Возвращает ExecuteOrChain(Children, [&Params](UConjunctionFilter* Child) { return Child->IsDeletedActorValid(Params); })
```

<a id="sym-884858"></a>

## ULevelSnapshotsFilterPreset::IsDeletedActorValid::__anonb2b65b4e0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 163 · function

```
ULevelSnapshotsFilterPreset::IsDeletedActorValid::__anonb2b65b4e0502(UConjunctionFilter* Child)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&Params]
164 Возвращает Child->IsDeletedActorValid(Params)
```

<a id="sym-884859"></a>

## ULevelSnapshotsFilterPreset::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 168 · function

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 168–174

```
170 Возвращает ExecuteOrChain(Children, [&Params](UConjunctionFilter* Child) { return Child->IsAddedActorValid(Params); })
```

<a id="sym-884860"></a>

## ULevelSnapshotsFilterPreset::IsAddedActorValid::__anonb2b65b4e0602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.cpp, строка 171 · function

```
ULevelSnapshotsFilterPreset::IsAddedActorValid::__anonb2b65b4e0602(UConjunctionFilter* Child)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [&Params]
172 Возвращает Child->IsAddedActorValid(Params)
```

<a id="sym-884861"></a>

## ULevelSnapshotsFilterPreset::MarkTransactional

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 36 · prototype

```
void ULevelSnapshotsFilterPreset::MarkTransactional()
```

[Разбор связанной реализации](symbols-0885.md#sym-884847)

<a id="sym-884862"></a>

## ULevelSnapshotsFilterPreset::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 39 · prototype

```
UConjunctionFilter * ULevelSnapshotsFilterPreset::CreateChild()
```

[Разбор связанной реализации](symbols-0885.md#sym-884849)

Комментарий исходника

```
Creates a new AND-filter and adds it to the list of children.
```

<a id="sym-884863"></a>

## ULevelSnapshotsFilterPreset::RemoveConjunction

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 41 · prototype

```
void ULevelSnapshotsFilterPreset::RemoveConjunction(UConjunctionFilter * Child)
```

[Разбор связанной реализации](symbols-0885.md#sym-884850)

Комментарий исходника

```
Removes a filter previously created by CreateChild.
```

<a id="sym-884864"></a>

## ULevelSnapshotsFilterPreset::GetChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 42 · prototype

```
const TArray<UConjunctionFilter * > & ULevelSnapshotsFilterPreset::GetChildren() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884851)

<a id="sym-884865"></a>

## ULevelSnapshotsFilterPreset::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 45 · prototype

```
void ULevelSnapshotsFilterPreset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0885.md#sym-884852)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884866"></a>

## ULevelSnapshotsFilterPreset::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 49 · prototype

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884853)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-884867"></a>

## ULevelSnapshotsFilterPreset::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 50 · prototype

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884855)

<a id="sym-884868"></a>

## ULevelSnapshotsFilterPreset::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 51 · prototype

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884857)

<a id="sym-884869"></a>

## ULevelSnapshotsFilterPreset::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 52 · prototype

```
EFilterResult::Type ULevelSnapshotsFilterPreset::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884859)

<a id="sym-884870"></a>

## ULevelSnapshotsFilterPreset::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/LevelSnapshotsFilterPreset.h, строка 62 · prototype

```
ULevelSnapshotsFilterPreset::DECLARE_MULTICAST_DELEGATE_OneParam(FModifyFilter,EFilterChangeType)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FModifyFilter,EFilterChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-884871"></a>

## __anon7093a2a30111::ApplyFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 8 · function

```
EFilterResult::Type __anon7093a2a30111::ApplyFilter(bool bIgnoreFilter,EFilterBehavior NegationBehaviour,TFunction<EFilterResult::Type ()> ApplyFilter)
```

AST · строки 8–18

```
10 Если (bIgnoreFilter)
12   Возвращает EFilterResult::DoNotCare
15 Объявляет — const EFilterResult::Type Result = ApplyFilter();
16 Объявляет — const bool bShouldNegate = NegationBehaviour == EFilterBehavior::Negate;
17 Возвращает bShouldNegate ? EFilterResult::Negate(Result) : Result
```

<a id="sym-884872"></a>

## UNegatableFilter::CreateNegatableFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 21 · function

```
UNegatableFilter * UNegatableFilter::CreateNegatableFilter(ULevelSnapshotFilter * ChildFilter,const TOptional<UObject * > & Outer)
```

AST · строки 21–32

```
23 Если (!ensure(ChildFilter))
25   Возвращает nullptr
28 Объявляет — UObject* NewFilterOuter = Outer.Get(ChildFilter->GetOuter());
29 Объявляет — UNegatableFilter* Result = NewObject<UNegatableFilter>(NewFilterOuter, StaticClass(), NAME_None, RF_Transactional);
30 Записывает в Result->ChildFilter значение ChildFilter
31 Возвращает Result
```

<a id="sym-884873"></a>

## UNegatableFilter::SetFilterBehaviour

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 34 · function

```
void UNegatableFilter::SetFilterBehaviour(EFilterBehavior NewFilterBehavior)
```

AST · строки 34–43

```
36 Если (NewFilterBehavior != FilterBehavior)
38   Объявляет — FScopedTransaction Transaction(FText::FromString("Change negation behavior"));
39   Вызывает Modify()
41   Записывает в FilterBehavior значение NewFilterBehavior
```

<a id="sym-884874"></a>

## UNegatableFilter::SetIsIgnored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 45 · function

```
void UNegatableFilter::SetIsIgnored(bool Value)
```

AST · строки 45–54

```
47 Если (Value != bIgnoreFilter)
49   Объявляет — FScopedTransaction Transaction(FText::FromString("Change ignore filter"));
50   Вызывает Modify()
52   Записывает в bIgnoreFilter значение Value
```

<a id="sym-884875"></a>

## UNegatableFilter::OnRemoved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 56 · function

```
void UNegatableFilter::OnRemoved()
```

Передаёт управление OnFilterDestroyed.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает OnFilterDestroyed.Broadcast(this)
```

<a id="sym-884876"></a>

## UNegatableFilter::GetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 61 · function

```
FText UNegatableFilter::GetDisplayName() const
```

AST · строки 61–71

```
64 Если (!ChildFilter)
66   Возвращает FText::FromString(TEXT("Missing Filter Class"))
69 Объявляет — const bool bHasName = Name.Len() != 0;
70 Возвращает bHasName ? FText::FromString(Name) : ChildFilter->GetClass()->GetDisplayNameText()
```

<a id="sym-884877"></a>

## UNegatableFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 73 · function

```
EFilterResult::Type UNegatableFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 73–80

```
75 Возвращает ApplyFilter(bIgnoreFilter, FilterBehavior, [this, &Params]() { // Child filter is nullptr when user deletes filter class and force deletes return ChildFilter ? ChildFilter->IsActorValid(Params) : EFilterResult::DoNotCare; })
```

<a id="sym-884878"></a>

## UNegatableFilter::IsActorValid::__anon7093a2a30202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 76 · function

```
UNegatableFilter::IsActorValid::__anon7093a2a30202()
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this, &Params]
78 Возвращает ChildFilter ? ChildFilter->IsActorValid(Params) : EFilterResult::DoNotCare
```

<a id="sym-884879"></a>

## UNegatableFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 82 · function

```
EFilterResult::Type UNegatableFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 82–89

```
84 Возвращает ApplyFilter(bIgnoreFilter, FilterBehavior, [this, &Params]() { // Child filter is nullptr when user deletes filter class and force deletes return ChildFilter ? ChildFilter->IsPropertyValid(Params) : EFilterResult::DoNotCare; })
```

<a id="sym-884880"></a>

## UNegatableFilter::IsPropertyValid::__anon7093a2a30302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 85 · function

```
UNegatableFilter::IsPropertyValid::__anon7093a2a30302()
```

Лямбда AST · строки 85–88

```
84 Захват лямбды — [this, &Params]
87 Возвращает ChildFilter ? ChildFilter->IsPropertyValid(Params) : EFilterResult::DoNotCare
```

<a id="sym-884881"></a>

## UNegatableFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 91 · function

```
EFilterResult::Type UNegatableFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 91–98

```
93 Возвращает ApplyFilter(bIgnoreFilter, FilterBehavior, [this, &Params]() { // Child filter is nullptr when user deletes filter class and force deletes return ChildFilter ? ChildFilter->IsDeletedActorValid(Params) : EFilterResult::DoNotCare; })
```

<a id="sym-884882"></a>

## UNegatableFilter::IsDeletedActorValid::__anon7093a2a30402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 94 · function

```
UNegatableFilter::IsDeletedActorValid::__anon7093a2a30402()
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [this, &Params]
96 Возвращает ChildFilter ? ChildFilter->IsDeletedActorValid(Params) : EFilterResult::DoNotCare
```

<a id="sym-884883"></a>

## UNegatableFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 100 · function

```
EFilterResult::Type UNegatableFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 100–107

```
102 Возвращает ApplyFilter(bIgnoreFilter, FilterBehavior, [this, &Params]() { // Child filter is nullptr when user deletes filter class and force deletes return ChildFilter ? ChildFilter->IsAddedActorValid(Params) : EFilterResult::DoNotCare; })
```

<a id="sym-884884"></a>

## UNegatableFilter::IsAddedActorValid::__anon7093a2a30502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.cpp, строка 103 · function

```
UNegatableFilter::IsAddedActorValid::__anon7093a2a30502()
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [this, &Params]
105 Возвращает ChildFilter ? ChildFilter->IsAddedActorValid(Params) : EFilterResult::DoNotCare
```

<a id="sym-884885"></a>

## UNegatableFilter::CreateNegatableFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 28 · prototype

```
UNegatableFilter * UNegatableFilter::CreateNegatableFilter(ULevelSnapshotFilter * ChildFilter,const TOptional<UObject * > & Outer=TOptional<UObject * > ())
```

[Разбор связанной реализации](symbols-0885.md#sym-884872)

Комментарий исходника

```
Wraps the given filter with a negation. Defaults to ChildFilter's outer.
```

<a id="sym-884886"></a>

## UNegatableFilter::SetFilterBehaviour

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 30 · prototype

```
void UNegatableFilter::SetFilterBehaviour(EFilterBehavior NewFilterBehavior)
```

[Разбор связанной реализации](symbols-0885.md#sym-884873)

<a id="sym-884887"></a>

## UNegatableFilter::GetFilterBehavior

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 31 · function

```
EFilterBehavior UNegatableFilter::GetFilterBehavior() const
```

AST · строки 31–31

```
31 Возвращает FilterBehavior
```

<a id="sym-884888"></a>

## UNegatableFilter::SetIsIgnored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 33 · prototype

```
void UNegatableFilter::SetIsIgnored(bool Value)
```

[Разбор связанной реализации](symbols-0885.md#sym-884874)

<a id="sym-884889"></a>

## UNegatableFilter::IsIgnored

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 34 · function

```
bool UNegatableFilter::IsIgnored() const
```

AST · строки 34–34

```
34 Возвращает bIgnoreFilter
```

<a id="sym-884890"></a>

## UNegatableFilter::OnRemoved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 36 · prototype

```
void UNegatableFilter::OnRemoved()
```

[Разбор связанной реализации](symbols-0885.md#sym-884875)

<a id="sym-884891"></a>

## UNegatableFilter::GetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 38 · prototype

```
FText UNegatableFilter::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884876)

<a id="sym-884892"></a>

## UNegatableFilter::GetChildFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 39 · function

```
ULevelSnapshotFilter * UNegatableFilter::GetChildFilter() const
```

AST · строки 39–39

```
39 Возвращает ChildFilter
```

<a id="sym-884893"></a>

## UNegatableFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 42 · prototype

```
EFilterResult::Type UNegatableFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884877)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-884894"></a>

## UNegatableFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 43 · prototype

```
EFilterResult::Type UNegatableFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884879)

<a id="sym-884895"></a>

## UNegatableFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 44 · prototype

```
EFilterResult::Type UNegatableFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884881)

<a id="sym-884896"></a>

## UNegatableFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 45 · prototype

```
EFilterResult::Type UNegatableFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884883)

<a id="sym-884897"></a>

## UNegatableFilter::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/Filters/NegatableFilter.h, строка 48 · prototype

```
UNegatableFilter::DECLARE_EVENT_OneParam(UNegatableFilter,FFilterDestroyed,UNegatableFilter *)
```

Явное объявление · строки 48–48

```
Объявляет событие. Аргументы объявления — (UNegatableFilter,FFilterDestroyed,UNegatableFilter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884898"></a>

## ULevelSnapshotsEditorData::ULevelSnapshotsEditorData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 14 · function

```
ULevelSnapshotsEditorData::ULevelSnapshotsEditorData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–55

```
16 Записывает в FavoriteFilters значение ObjectInitializer.CreateDefaultSubobject<UFavoriteFilterContainer>( this, TEXT("FavoriteFilters") )
20 Записывает в UserDefinedFilters значение ObjectInitializer.CreateDefaultSubobject<ULevelSnapshotsFilterPreset>( this, TEXT("UserDefinedFilters") )
25 Записывает в TrackedFilterModifiedHandle значение UserDefinedFilters->OnFilterModified.AddUObject(this, &ULevelSnapshotsEditorData::HandleFilterChange)
27 Записывает в FilterLoader значение ObjectInitializer.CreateDefaultSubobject<UFilterLoader>( this, TEXT("FilterLoader") )
31 Вызывает FilterLoader->SetFlags(RF_Transactional)
32 Вызывает FilterLoader->SetAssetBeingEdited(UserDefinedFilters)
33 Вызывает FilterLoader->OnFilterChanged.AddLambda([this](ULevelSnapshotsFilterPreset* NewFilterToEdit) { Modify(); ULevelSnapshotsFilterPreset* OldFilter = UserDefinedFilters; UserDefinedFilters = NewFilterToEdit; UserDefinedFilters->MarkTransactional(); UserDefinedFilters->OnFilterModified.AddUObject(this, &ULevelSnapshotsEditorData::HandleFilterChange); FilterResults->Modify(); FilterResults->SetUserFilters(UserDefinedFilters); OnUserDefinedFiltersChanged.Broadcast(NewFilterToEdit, OldFilter); OldFilter->OnFilterModified.Remove(TrackedFilterModifiedHandle); SetIsFilterDirty(true); })
50 Записывает в FilterResults значение ObjectInitializer.CreateDefaultSubobject<UFilteredResults>( this, TEXT("FilterResults") )
54 Вызывает FilterResults->SetUserFilters(UserDefinedFilters)
```

<a id="sym-884899"></a>

## ULevelSnapshotsEditorData::ULevelSnapshotsEditorData::__anon263d7d0e0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 34 · function

```
ULevelSnapshotsEditorData::ULevelSnapshotsEditorData::__anon263d7d0e0102(ULevelSnapshotsFilterPreset* NewFilterToEdit)
```

Лямбда AST · строки 34–48

```
33 Захват лямбды — [this]
35 Вызывает Modify()
36 Объявляет — ULevelSnapshotsFilterPreset* OldFilter = UserDefinedFilters;
37 Записывает в UserDefinedFilters значение NewFilterToEdit
38 Вызывает UserDefinedFilters->MarkTransactional()
39 Вызывает UserDefinedFilters->OnFilterModified.AddUObject(this, &ULevelSnapshotsEditorData::HandleFilterChange)
41 Вызывает FilterResults->Modify()
42 Вызывает FilterResults->SetUserFilters(UserDefinedFilters)
43 Вызывает OnUserDefinedFiltersChanged.Broadcast(NewFilterToEdit, OldFilter)
45 Вызывает OldFilter->OnFilterModified.Remove(TrackedFilterModifiedHandle)
47 Вызывает SetIsFilterDirty(true)
```

<a id="sym-884900"></a>

## ULevelSnapshotsEditorData::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 57 · function

```
void ULevelSnapshotsEditorData::PostInitProperties()
```

AST · строки 57–72

```
59 Вызывает Super::PostInitProperties()
62 Если (!HasAnyFlags(RF_ClassDefaultObject))
64   Вызывает UserDefinedFilters->MarkTransactional()
65   Записывает в OnObjectsEdited значение FCoreUObjectDelegates::OnObjectModified.AddUObject(this, &ULevelSnapshotsEditorData::HandleWorldActorsEdited)
67   Записывает в OnWorldCleanup значение FWorldDelegates::OnWorldCleanup.AddLambda([this](UWorld* World, bool bSessionEnded, bool bCleanupResources) { ClearActiveSnapshot(); })
```

<a id="sym-884901"></a>

## ULevelSnapshotsEditorData::PostInitProperties::__anon263d7d0e0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 68 · function

```
ULevelSnapshotsEditorData::PostInitProperties::__anon263d7d0e0202(UWorld* World, bool bSessionEnded, bool bCleanupResources)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Вызывает ClearActiveSnapshot()
```

<a id="sym-884902"></a>

## ULevelSnapshotsEditorData::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 74 · function

```
void ULevelSnapshotsEditorData::BeginDestroy()
```

AST · строки 74–89

```
76 Вызывает Super::BeginDestroy()
78 Если (!HasAnyFlags(RF_ClassDefaultObject))
80   Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanup)
81   Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectsEdited)
83   Вызывает OnWorldCleanup.Reset()
84   Вызывает OnObjectsEdited.Reset()
87 Вызывает check(!OnWorldCleanup.IsValid())
88 Вызывает check(!OnObjectsEdited.IsValid())
```

<a id="sym-884903"></a>

## ULevelSnapshotsEditorData::CleanupAfterEditorClose

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 91 · function

```
void ULevelSnapshotsEditorData::CleanupAfterEditorClose()
```

AST · строки 91–101

```
93 Вызывает OnActiveSnapshotChanged.Clear()
94 Вызывает OnEditedFilterChanged.Clear()
95 Вызывает OnUserDefinedFiltersChanged.Clear()
97 Записывает в ActiveSnapshot значение nullptr
98 Записывает в EditedFilter значение nullptr
100 Вызывает FilterResults->CleanReferences()
```

<a id="sym-884904"></a>

## ULevelSnapshotsEditorData::SetActiveSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 103 · function

```
void ULevelSnapshotsEditorData::SetActiveSnapshot(ULevelSnapshot * NewActiveSnapshot)
```

AST · строки 103–127

```
105 Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(SetActiveSnapshot)
107 Если (bIsApplyingSnapshot)
109   Завершает вызов без значения
112 Если (ActiveSnapshot)
114   Вызывает ActiveSnapshot->OnPreApplySnapshot().RemoveAll(this)
115   Вызывает ActiveSnapshot->OnPostApplySnapshot().RemoveAll(this)
118 Записывает в ActiveSnapshot значение NewActiveSnapshot
119 Если (ActiveSnapshot)
121   Вызывает ActiveSnapshot->OnPreApplySnapshot().AddUObject(this, &ULevelSnapshotsEditorData::OnPreApplySnapshot)
122   Вызывает ActiveSnapshot->OnPostApplySnapshot().AddUObject(this, &ULevelSnapshotsEditorData::OnPostApplySnapshot)
125 Вызывает FilterResults->SetActiveLevelSnapshot(NewActiveSnapshot)
126 Вызывает OnActiveSnapshotChanged.Broadcast(GetActiveSnapshot())
```

<a id="sym-884905"></a>

## ULevelSnapshotsEditorData::GetEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 129 · function

```
UWorld * ULevelSnapshotsEditorData::GetEditorWorld()
```

AST · строки 129–141

```
132 Объявляет — const bool bIsEngineInitialised = GEditor && GEditor->GetWorldContexts().Num() > 0;
133 Если (bIsEngineInitialised)
135   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
137     Возвращает World
140 Возвращает nullptr
```

<a id="sym-884906"></a>

## ULevelSnapshotsEditorData::SetEditedFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 143 · function

```
void ULevelSnapshotsEditorData::SetEditedFilter(UNegatableFilter * InFilter)
```

AST · строки 143–150

```
145 Если (EditedFilter != InFilter)
147   Записывает в EditedFilter значение InFilter
148   Вызывает OnEditedFilterChanged.Broadcast(GetEditedFilter())
```

<a id="sym-884907"></a>

## ULevelSnapshotsEditorData::GetFavoriteFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 152 · function

```
UFavoriteFilterContainer * ULevelSnapshotsEditorData::GetFavoriteFilters() const
```

AST · строки 152–155

```
154 Возвращает FavoriteFilters
```

<a id="sym-884908"></a>

## ULevelSnapshotsEditorData::GetUserDefinedFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 157 · function

```
ULevelSnapshotsFilterPreset * ULevelSnapshotsEditorData::GetUserDefinedFilters() const
```

AST · строки 157–160

```
159 Возвращает UserDefinedFilters
```

<a id="sym-884909"></a>

## ULevelSnapshotsEditorData::GetFilterLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 162 · function

```
UFilterLoader * ULevelSnapshotsEditorData::GetFilterLoader() const
```

AST · строки 162–165

```
164 Возвращает FilterLoader
```

<a id="sym-884910"></a>

## ULevelSnapshotsEditorData::GetFilterResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 167 · function

```
UFilteredResults * ULevelSnapshotsEditorData::GetFilterResults() const
```

AST · строки 167–170

```
169 Возвращает FilterResults
```

<a id="sym-884911"></a>

## ULevelSnapshotsEditorData::HandleFilterChange

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 172 · function

```
void ULevelSnapshotsEditorData::HandleFilterChange(EFilterChangeType FilterChangeType)
```

AST · строки 172–179

```
175 Если (FilterChangeType != EFilterChangeType::BlankRowAdded)
177   Вызывает SetIsFilterDirty(true)
```

<a id="sym-884912"></a>

## ULevelSnapshotsEditorData::IsFilterDirty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 181 · function

```
bool ULevelSnapshotsEditorData::IsFilterDirty() const
```

AST · строки 181–184

```
183 Возвращает bIsFilterDirty
```

<a id="sym-884913"></a>

## ULevelSnapshotsEditorData::SetIsFilterDirty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 186 · function

```
void ULevelSnapshotsEditorData::SetIsFilterDirty(const bool bNewDirtyState)
```

Выполняет присваивание bIsFilterDirty из bNewDirtyState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в bIsFilterDirty значение bNewDirtyState
```

<a id="sym-884914"></a>

## __anon263d7d0e0311::IsInAnyLevelOf

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 193 · function

```
bool __anon263d7d0e0311::IsInAnyLevelOf(UWorld * OwningWorld,UObject * ObjectToTest)
```

AST · строки 193–209

```
195 Если (ObjectToTest->IsIn(OwningWorld))
197   Возвращает true
200 Перебор — for (ULevel* Level : OwningWorld->GetLevels())
202   Если (ObjectToTest->IsIn(Level))
204     Возвращает true
208 Возвращает false
```

<a id="sym-884915"></a>

## ULevelSnapshotsEditorData::HandleWorldActorsEdited

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.cpp, строка 212 · function

```
void ULevelSnapshotsEditorData::HandleWorldActorsEdited(UObject * Object)
```

AST · строки 212–221

```
214 Если (UWorld* World = GetEditorWorld())
216   Если (Object && IsInAnyLevelOf(World, Object))
218     Вызывает SetIsFilterDirty(true)
```

<a id="sym-884916"></a>

## ULevelSnapshotsEditorData::ULevelSnapshotsEditorData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 26 · prototype

```
ULevelSnapshotsEditorData::ULevelSnapshotsEditorData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0885.md#sym-884898)

<a id="sym-884917"></a>

## ULevelSnapshotsEditorData::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 29 · prototype

```
void ULevelSnapshotsEditorData::PostInitProperties()
```

[Разбор связанной реализации](symbols-0885.md#sym-884900)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-884918"></a>

## ULevelSnapshotsEditorData::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 30 · prototype

```
void ULevelSnapshotsEditorData::BeginDestroy()
```

[Разбор связанной реализации](symbols-0885.md#sym-884902)

<a id="sym-884919"></a>

## ULevelSnapshotsEditorData::CleanupAfterEditorClose

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 34 · prototype

```
void ULevelSnapshotsEditorData::CleanupAfterEditorClose()
```

[Разбор связанной реализации](symbols-0885.md#sym-884903)

Комментарий исходника

```
Called when the editor is about to be closed. Clears all pending subscriptions to avoid any memory leaks.
```

<a id="sym-884920"></a>

## ULevelSnapshotsEditorData::SetActiveSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 40 · prototype

```
void ULevelSnapshotsEditorData::SetActiveSnapshot(ULevelSnapshot * NewActiveSnapshot)
```

[Разбор связанной реализации](symbols-0885.md#sym-884904)

Комментарий исходника

```
@param NewActiveSnapshot Can be nullptr
```

<a id="sym-884921"></a>

## ULevelSnapshotsEditorData::ClearActiveSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 41 · function

```
void ULevelSnapshotsEditorData::ClearActiveSnapshot()
```

Передаёт управление SetActiveSnapshot с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает SetActiveSnapshot(nullptr)
```

<a id="sym-884922"></a>

## ULevelSnapshotsEditorData::GetActiveSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 42 · function

```
ULevelSnapshot * ULevelSnapshotsEditorData::GetActiveSnapshot() const
```

AST · строки 42–42

```
42 Возвращает ActiveSnapshot
```

<a id="sym-884923"></a>

## ULevelSnapshotsEditorData::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 44 · prototype

```
ULevelSnapshotsEditorData::DECLARE_EVENT_OneParam(ULevelSnapshotsEditorData,FOnActiveSnapshotChanged,ULevelSnapshot *)
```

Явное объявление · строки 44–44

```
Объявляет событие. Аргументы объявления — (ULevelSnapshotsEditorData,FOnActiveSnapshotChanged,ULevelSnapshot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884924"></a>

## ULevelSnapshotsEditorData::GetEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 50 · prototype

```
UWorld * ULevelSnapshotsEditorData::GetEditorWorld()
```

[Разбор связанной реализации](symbols-0885.md#sym-884905)

<a id="sym-884925"></a>

## ULevelSnapshotsEditorData::SetEditedFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 56 · prototype

```
void ULevelSnapshotsEditorData::SetEditedFilter(UNegatableFilter * InFilter)
```

[Разбор связанной реализации](symbols-0885.md#sym-884906)

<a id="sym-884926"></a>

## ULevelSnapshotsEditorData::GetEditedFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 57 · function

```
UNegatableFilter * ULevelSnapshotsEditorData::GetEditedFilter() const
```

AST · строки 57–57

```
57 Возвращает EditedFilter
```

<a id="sym-884927"></a>

## ULevelSnapshotsEditorData::IsEditingFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 58 · function

```
bool ULevelSnapshotsEditorData::IsEditingFilter(UNegatableFilter * Filter) const
```

AST · строки 58–58

```
58 Возвращает Filter == GetEditedFilter()
```

<a id="sym-884928"></a>

## ULevelSnapshotsEditorData::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 60 · prototype

```
ULevelSnapshotsEditorData::DECLARE_EVENT_OneParam(ULevelSnapshotsEditorData,FOnEditedFilterChanged,UNegatableFilter *)
```

Явное объявление · строки 60–60

```
Объявляет событие. Аргументы объявления — (ULevelSnapshotsEditorData,FOnEditedFilterChanged,UNegatableFilter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-884929"></a>

## ULevelSnapshotsEditorData::DECLARE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 63 · prototype

```
ULevelSnapshotsEditorData::DECLARE_EVENT(ULevelSnapshotsEditorData,FOnRefreshResults)
```

Явное объявление · строки 63–63

```
Объявляет событие. Аргументы объявления — (ULevelSnapshotsEditorData,FOnRefreshResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-884930"></a>

## ULevelSnapshotsEditorData::DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 69 · prototype

```
ULevelSnapshotsEditorData::DECLARE_EVENT_TwoParams(ULevelSnapshotsEditorData,FUserDefinedFiltersChanged,ULevelSnapshotsFilterPreset *,ULevelSnapshotsFilterPreset *)
```

Явное объявление · строки 69–69

```
Объявляет событие. Аргументы объявления — (ULevelSnapshotsEditorData,FUserDefinedFiltersChanged,ULevelSnapshotsFilterPreset *,ULevelSnapshotsFilterPreset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-884931"></a>

## ULevelSnapshotsEditorData::GetFavoriteFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 76 · prototype

```
UFavoriteFilterContainer * ULevelSnapshotsEditorData::GetFavoriteFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884907)

<a id="sym-884932"></a>

## ULevelSnapshotsEditorData::GetUserDefinedFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 77 · prototype

```
ULevelSnapshotsFilterPreset * ULevelSnapshotsEditorData::GetUserDefinedFilters() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884908)

<a id="sym-884933"></a>

## ULevelSnapshotsEditorData::GetFilterLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 78 · prototype

```
UFilterLoader * ULevelSnapshotsEditorData::GetFilterLoader() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884909)

<a id="sym-884934"></a>

## ULevelSnapshotsEditorData::GetFilterResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 79 · prototype

```
UFilteredResults * ULevelSnapshotsEditorData::GetFilterResults() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884910)

<a id="sym-884935"></a>

## ULevelSnapshotsEditorData::HandleFilterChange

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 81 · prototype

```
void ULevelSnapshotsEditorData::HandleFilterChange(EFilterChangeType FilterChangeType)
```

[Разбор связанной реализации](symbols-0885.md#sym-884911)

<a id="sym-884936"></a>

## ULevelSnapshotsEditorData::IsFilterDirty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 82 · prototype

```
bool ULevelSnapshotsEditorData::IsFilterDirty() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884912)

<a id="sym-884937"></a>

## ULevelSnapshotsEditorData::SetIsFilterDirty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 83 · prototype

```
void ULevelSnapshotsEditorData::SetIsFilterDirty(const bool bNewDirtyState)
```

[Разбор связанной реализации](symbols-0885.md#sym-884913)

<a id="sym-884938"></a>

## ULevelSnapshotsEditorData::HandleWorldActorsEdited

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 85 · prototype

```
void ULevelSnapshotsEditorData::HandleWorldActorsEdited(UObject * Object)
```

[Разбор связанной реализации](symbols-0885.md#sym-884915)

<a id="sym-884939"></a>

## ULevelSnapshotsEditorData::OnPreApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 121 · function

```
void ULevelSnapshotsEditorData::OnPreApplySnapshot()
```

Выполняет присваивание bIsApplyingSnapshot из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в bIsApplyingSnapshot значение true
```

<a id="sym-884940"></a>

## ULevelSnapshotsEditorData::OnPostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Data/LevelSnapshotsEditorData.h, строка 122 · function

```
void ULevelSnapshotsEditorData::OnPostApplySnapshot()
```

Выполняет присваивание bIsApplyingSnapshot из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в bIsApplyingSnapshot значение false
```

<a id="sym-884941"></a>

## ULevelSnapshotEditorFactory::ULevelSnapshotEditorFactory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.cpp, строка 12 · function

```
ULevelSnapshotEditorFactory::ULevelSnapshotEditorFactory()
```

AST · строки 12–21

```
14 Записывает в SupportedClass значение ULevelSnapshot::StaticClass()
17 Записывает в bCreateNew значение true
20 Записывает в bEditAfterNew значение true
```

<a id="sym-884942"></a>

## ULevelSnapshotEditorFactory::FactoryCreateNew

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.cpp, строка 23 · function

```
UObject * ULevelSnapshotEditorFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<ULevelSnapshot>(InParent, InClass, InName, Flags)
```

<a id="sym-884943"></a>

## ULevelSnapshotEditorFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.cpp, строка 29 · function

```
bool ULevelSnapshotEditorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-884944"></a>

## ULevelSnapshotEditorFactory::GetMenuCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.cpp, строка 33 · function

```
uint32 ULevelSnapshotEditorFactory::GetMenuCategories() const
```

AST · строки 33–37

```
35 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
36 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-884945"></a>

## ULevelSnapshotEditorFactory::ULevelSnapshotEditorFactory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.h, строка 16 · prototype

```
ULevelSnapshotEditorFactory::ULevelSnapshotEditorFactory()
```

[Разбор связанной реализации](symbols-0885.md#sym-884941)

<a id="sym-884946"></a>

## ULevelSnapshotEditorFactory::FactoryCreateNew

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.h, строка 18 · prototype

```
UObject * ULevelSnapshotEditorFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0885.md#sym-884942)

<a id="sym-884947"></a>

## ULevelSnapshotEditorFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.h, строка 19 · prototype

```
bool ULevelSnapshotEditorFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884943)

<a id="sym-884948"></a>

## ULevelSnapshotEditorFactory::GetMenuCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotEditorFactory.h, строка 20 · prototype

```
uint32 ULevelSnapshotEditorFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884944)

<a id="sym-884949"></a>

## ULevelSnapshotBlueprintFilterFactory::ULevelSnapshotBlueprintFilterFactory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.cpp, строка 11 · function

```
ULevelSnapshotBlueprintFilterFactory::ULevelSnapshotBlueprintFilterFactory()
```

AST · строки 11–18

```
13 Записывает в SupportedClass значение UBlueprint::StaticClass()
14 Записывает в ParentClass значение ULevelSnapshotBlueprintFilter::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-884950"></a>

## ULevelSnapshotBlueprintFilterFactory::GetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.cpp, строка 20 · function

```
FText ULevelSnapshotBlueprintFilterFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Level Snapshot Filter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("DisplayName", "Level Snapshot Filter")
```

<a id="sym-884951"></a>

## ULevelSnapshotBlueprintFilterFactory::FactoryCreateNew

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.cpp, строка 25 · function

```
UObject * ULevelSnapshotBlueprintFilterFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–34

```
27 Объявляет — UBlueprint* FilterBlueprint = nullptr;
28 Если (ensure(SupportedClass == Class))
30   Вызывает ensure(0 != (RF_Public & Flags))
31   Записывает в FilterBlueprint значение FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None)
33 Возвращает FilterBlueprint
```

<a id="sym-884952"></a>

## ULevelSnapshotBlueprintFilterFactory::GetMenuCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.cpp, строка 36 · function

```
uint32 ULevelSnapshotBlueprintFilterFactory::GetMenuCategories() const
```

AST · строки 36–40

```
38 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
39 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-884953"></a>

## ULevelSnapshotBlueprintFilterFactory::GetAssetMenuPathsForCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.cpp, строка 42 · function

```
TArray<FAssetCategoryPath> ULevelSnapshotBlueprintFilterFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

AST · строки 42–50

```
44 Если (SupportedClass == UBlueprint::StaticClass() && ParentClass)
46   Возвращает GetAssetMenuPaths(ParentClass, InCategory)
49 Возвращает Super::GetAssetMenuPathsForCategory(InCategory)
```

<a id="sym-884954"></a>

## ULevelSnapshotBlueprintFilterFactory::ULevelSnapshotBlueprintFilterFactory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.h, строка 15 · prototype

```
ULevelSnapshotBlueprintFilterFactory::ULevelSnapshotBlueprintFilterFactory()
```

[Разбор связанной реализации](symbols-0885.md#sym-884949)

<a id="sym-884955"></a>

## ULevelSnapshotBlueprintFilterFactory::GetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.h, строка 22 · prototype

```
FText ULevelSnapshotBlueprintFilterFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884950)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-884956"></a>

## ULevelSnapshotBlueprintFilterFactory::FactoryCreateNew

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.h, строка 23 · prototype

```
UObject * ULevelSnapshotBlueprintFilterFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0885.md#sym-884951)

<a id="sym-884957"></a>

## ULevelSnapshotBlueprintFilterFactory::GetMenuCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.h, строка 24 · prototype

```
uint32 ULevelSnapshotBlueprintFilterFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884952)

<a id="sym-884958"></a>

## ULevelSnapshotBlueprintFilterFactory::GetAssetMenuPathsForCategory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Factories/LevelSnapshotFilterFactory.h, строка 25 · prototype

```
TArray<FAssetCategoryPath> ULevelSnapshotBlueprintFilterFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

[Разбор связанной реализации](symbols-0885.md#sym-884953)

<a id="sym-884959"></a>

## FLevelSnapshotsEditorCommands::RegisterCommands

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorCommands.cpp, строка 9 · function

```
void FLevelSnapshotsEditorCommands::RegisterCommands()
```

AST · строки 9–46

```
11 Вызывает UI_COMMAND(Apply, "Apply", "Apply snapshot to the world", EUserInterfaceActionType::Button, FInputChord())
12 Вызывает UI_COMMAND(UpdateResults, "UpdateResults", "Uses filters on selected snapshot and updates the results tab", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), UseCreationFormToggle, FName("UseCreationFormToggle"), NSLOCTEXT("LevelSnapshots", "UseCreationForm", "Use Creation Form"), NSLOCTEXT("LevelSnapshots", "UseCreationFormTooltip", "Use Creation Form"), FSlateIcon(), EUserInterfaceActionType::ToggleButton, FInputChord() )
25 Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), OpenLevelSnapshotsEditorToolbarButton, FName("OpenLevelSnapshotsEditorToolbarButton"), NSLOCTEXT("LevelSnapshots", "OpenLevelSnapshotsEditorToolbarButton", "Open Level Snapshots Editor"), NSLOCTEXT("LevelSnapshots", "OpenLevelSnapshotsEditorTooltip", "Open Level Snapshots Editor"), FSlateIcon(), EUserInterfaceActionType::Button, FInputChord() )
36 Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), LevelSnapshotsSettings, FName("LevelSnapshotsSettings"), NSLOCTEXT("LevelSnapshots", "LevelSnapshotsSettings", "Level Snapshots Settings"), NSLOCTEXT("LevelSnapshots", "LevelSnapshotsSettingsTooltip", "Open Level Snapshots Settings"), FSlateIcon(), EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-884960"></a>

## FLevelSnapshotsEditorCommands::FLevelSnapshotsEditorCommands

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorCommands.h, строка 14 · function

```
FLevelSnapshotsEditorCommands::FLevelSnapshotsEditorCommands()
```

AST · строки 14–17

```
15 Инициализирует — : TCommands<FLevelSnapshotsEditorCommands>(TEXT("LevelSnapshotsEditor"), NSLOCTEXT("Contexts", "LevelSnapshotsEditor", "Level Snapshots Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-884961"></a>

## FLevelSnapshotsEditorCommands::RegisterCommands

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorCommands.h, строка 19 · prototype

```
void FLevelSnapshotsEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0885.md#sym-884959)

<a id="sym-884962"></a>

## ULevelSnapshotsEditorFunctionLibrary::TakeLevelSnapshotAndSaveToDisk

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorFunctionLibrary.cpp, строка 14 · function

```
ULevelSnapshot * ULevelSnapshotsEditorFunctionLibrary::TakeLevelSnapshotAndSaveToDisk(const UObject * WorldContextObject,const FString & FileName,const FString & FolderPath,const FString & Description,const bool bShouldCreateUniqueFileName)
```

AST · строки 14–29

```
16 Объявляет — UWorld* TargetWorld = nullptr;
17 Если (WorldContextObject)
19   Записывает в TargetWorld значение WorldContextObject->GetWorld()
22 Если (!TargetWorld)
24   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Snapshot taken with no valid World set")
25   Возвращает nullptr
28 Возвращает SnapshotEditor::TakeLevelSnapshotAndSaveToDisk(TargetWorld, FileName, FolderPath, Description, bShouldCreateUniqueFileName, false)
```

<a id="sym-884963"></a>

## ULevelSnapshotsEditorFunctionLibrary::TakeAndSaveLevelSnapshotEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorFunctionLibrary.cpp, строка 31 · function

```
void ULevelSnapshotsEditorFunctionLibrary::TakeAndSaveLevelSnapshotEditorWorld(const FString & FileName,const FString & FolderPath,const FString & Description)
```

AST · строки 31–42

```
33 Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr;
34 Если (EditorWorld)
36   Вызывает TakeLevelSnapshotAndSaveToDisk(EditorWorld, FileName, FolderPath, Description)
38 Иначе
40   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Could not find valid Editor World.")
```

<a id="sym-884964"></a>

## ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorFunctionLibrary.cpp, строка 44 · function

```
void ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(ULevelSnapshot * Snapshot)
```

Передаёт управление SnapshotEditor::GenerateThumbnailForSnapshotAsset с аргументами Snapshot. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает SnapshotEditor::GenerateThumbnailForSnapshotAsset(Snapshot)
```

<a id="sym-884965"></a>

## FLevelSnapshotsEditorModule::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 33 · function

```
FLevelSnapshotsEditorModule & FLevelSnapshotsEditorModule::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::GetModuleChecked<FLevelSnapshotsEditorModule>("LevelSnapshotsEditor")
```

<a id="sym-884966"></a>

## FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 38 · function

```
void FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings()
```

AST · строки 38–41

```
40 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Level Snapshots")
```

<a id="sym-884967"></a>

## FLevelSnapshotsEditorModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 43 · function

```
void FLevelSnapshotsEditorModule::StartupModule()
```

AST · строки 43–65

```
45 Вызывает FLevelSnapshotsEditorStyle::Initialize()
46 Вызывает FLevelSnapshotsEditorCommands::Register()
48 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
49 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
51 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { RegisterTabSpawner(); RegisterEditorToolbar(); ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings"); { DataMangementSettingsSectionPtr = SettingsModule.RegisterSettings("Project", "Plugins", "Level Snapshots Editor", NSLOCTEXT("LevelSnapshots", "LevelSnapshotsEditorSettingsCategoryDisplayName", "Level Snapshots Editor"), NSLOCTEXT("LevelSnapshots", "LevelSnapshotsEditorSettingsDescription", "Configure the Level Snapshots Editor settings"), GetMutableDefault<ULevelSnapshotsEditorSettings>() ); } })
```

<a id="sym-884968"></a>

## FLevelSnapshotsEditorModule::StartupModule::__anon4c211a710102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 52 · function

```
FLevelSnapshotsEditorModule::StartupModule::__anon4c211a710102()
```

Лямбда AST · строки 52–64

```
51 Захват лямбды — [this]
53 Вызывает RegisterTabSpawner()
54 Вызывает RegisterEditorToolbar()
56 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
58 Записывает в DataMangementSettingsSectionPtr значение SettingsModule.RegisterSettings("Project", "Plugins", "Level Snapshots Editor", NSLOCTEXT("LevelSnapshots", "LevelSnapshotsEditorSettingsCategoryDisplayName", "Level Snapshots Editor"), NSLOCTEXT("LevelSnapshots", "LevelSnapshotsEditorSettingsDescription", "Configure the Level Snapshots Editor settings"), GetMutableDefault<ULevelSnapshotsEditorSettings>() )
```

<a id="sym-884969"></a>

## FLevelSnapshotsEditorModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 67 · function

```
void FLevelSnapshotsEditorModule::ShutdownModule()
```

AST · строки 67–89

```
69 Вызывает UToolMenus::UnregisterOwner(this)
70 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
72 Вызывает FLevelSnapshotsEditorStyle::Shutdown()
74 Если (UObjectInitialized())
76   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
77   Вызывает PropertyModule.UnregisterCustomClassLayout(UNegatableFilter::StaticClass()->GetFName())
79   Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "LevelSnapshots")
82 Вызывает UnregisterTabSpawner()
83 Вызывает FLevelSnapshotsEditorCommands::Unregister()
85 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
87 Вызывает SettingsModule.UnregisterSettings("Project", "Plugins", "Level Snapshots Editor")
```

<a id="sym-884970"></a>

## FLevelSnapshotsEditorModule::RegisterTabSpawner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 91 · function

```
void FLevelSnapshotsEditorModule::RegisterTabSpawner()
```

AST · строки 91–101

```
93 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(LevelSnapshotsEditor::LevelSnapshotsTabName, FOnSpawnTab::CreateRaw(this, &FLevelSnapshotsEditorModule::SpawnLevelSnapshotsTab)) .SetDisplayName(NSLOCTEXT("LevelSnapshots", "LevelSnapshotsTabTitle", "Level Snapshots")) .SetTooltipText(NSLOCTEXT("LevelSnapshots", "LevelSnapshotsTooltipText", "Open the Level Snapshots tab")) .SetIcon(FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton", "LevelSnapshots.ToolbarButton.Small") );
98 Вызывает FGlobalTabmanager::Get()->RegisterDefaultTabWindowSize(LevelSnapshotsEditor::LevelSnapshotsTabName, FVector2D(1240, 600))
100 Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory())
```

<a id="sym-884971"></a>

## FLevelSnapshotsEditorModule::UnregisterTabSpawner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 103 · function

```
void FLevelSnapshotsEditorModule::UnregisterTabSpawner()
```

AST · строки 103–107

```
105 Вызывает FGlobalTabmanager::Get()->UnregisterDefaultTabWindowSize(LevelSnapshotsEditor::LevelSnapshotsTabName)
106 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(LevelSnapshotsEditor::LevelSnapshotsTabName)
```

<a id="sym-884972"></a>

## FLevelSnapshotsEditorModule::SpawnLevelSnapshotsTab

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 109 · function

```
TSharedRef<SDockTab> FLevelSnapshotsEditorModule::SpawnLevelSnapshotsTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 109–119

```
111 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(NomadTab);
114 Объявляет — TSharedRef<SLevelSnapshotsEditor> SnapshotsEditor = SNew(SLevelSnapshotsEditor, AllocateTransientPreset(), DockTab, SpawnTabArgs.GetOwnerWindow());
115 Записывает в WeakSnapshotEditor значение SnapshotsEditor
116 Вызывает DockTab->SetContent(SnapshotsEditor)
118 Возвращает DockTab
```

<a id="sym-884973"></a>

## FLevelSnapshotsEditorModule::AllocateTransientPreset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 121 · function

```
ULevelSnapshotsEditorData * FLevelSnapshotsEditorModule::AllocateTransientPreset()
```

AST · строки 121–138

```
123 Объявляет — ULevelSnapshotsEditorData* ExistingPreset = FindObject<ULevelSnapshotsEditorData>(nullptr, TEXT("/Temp/LevelSnapshots/PendingSnapshots.PendingSnapshots"));
124 Если (ExistingPreset)
126   Возвращает ExistingPreset
130 Вызывает UE_CLOGF(GUndo != nullptr || (GEditor && GEditor->IsTransactionActive()), LogLevelSnapshots, Error, "We shouldn't be transacting right now. Investigate.")
131 Объявляет — TGuardValue<ITransaction*> ClearUndo(GUndo, nullptr);
133 Объявляет — UPackage* NewPackage = CreatePackage(TEXT("/Temp/LevelSnapshots/PendingSnapshots"));
134 Вызывает NewPackage->SetFlags(RF_Transient)
135 Вызывает NewPackage->AddToRoot()
137 Возвращает NewObject<ULevelSnapshotsEditorData>(NewPackage, TEXT("PendingSnapshots"), RF_Transient | RF_Transactional | RF_Standalone)
```

<a id="sym-884974"></a>

## FLevelSnapshotsEditorModule::OpenLevelSnapshotsDialogWithAssetSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 140 · function

```
void FLevelSnapshotsEditorModule::OpenLevelSnapshotsDialogWithAssetSelected(const FAssetData & InAssetData)
```

AST · строки 140–147

```
142 Вызывает OpenSnapshotsEditor()
143 Если (WeakSnapshotEditor.IsValid())
145   Вызывает WeakSnapshotEditor.Pin()->OpenLevelSnapshotsDialogWithAssetSelected(InAssetData)
```

<a id="sym-884975"></a>

## FLevelSnapshotsEditorModule::OpenSnapshotsEditor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 149 · function

```
void FLevelSnapshotsEditorModule::OpenSnapshotsEditor()
```

AST · строки 149–152

```
151 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(LevelSnapshotsEditor::LevelSnapshotsTabName)
```

<a id="sym-884976"></a>

## FLevelSnapshotsEditorModule::RegisterEditorToolbar

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 154 · function

```
void FLevelSnapshotsEditorModule::RegisterEditorToolbar()
```

AST · строки 154–188

```
156 Если (IsRunningGame())
158   Завершает вызов без значения
161 Вызывает MapEditorToolbarActions()
163 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
164 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("LevelSnapshots");
166 Объявляет — FToolMenuEntry LevelSnapshotsButtonEntry = FToolMenuEntry::InitToolBarButton( "TakeSnapshotAction", FUIAction(FExecuteAction::CreateStatic(&SnapshotEditor::TakeSnapshotWithOptionalForm), FCanExecuteAction::CreateLambda([this](){ return true; })), NSLOCTEXT("LevelSnapshots", "LevelSnapshots", "Level Snapshots"), // Set Text under image NSLOCTEXT("LevelSnapshots", "LevelSnapshotsToolbarButtonTooltip", "Take snapshot with optional form"), // Set tooltip FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton", "LevelSnapshots.ToolbarButton.Small") // Set image );
174 Вызывает LevelSnapshotsButtonEntry.SetCommandList(EditorToolbarButtonCommandList)
176 Объявляет — FToolMenuEntry LevelSnapshotsComboEntry = FToolMenuEntry::InitComboButton( "LevelSnapshotsMenu", FUIAction(), FOnGetContent::CreateRaw(this, &FLevelSnapshotsEditorModule::FillEditorToolbarComboButtonMenuOptions, EditorToolbarButtonCommandList), NSLOCTEXT("LevelSnapshots", "LevelSnapshotsOptions_Label", "Level Snapshots Options"), // Set text seen when the Level Editor Toolbar is truncated and the flyout is clicked NSLOCTEXT("LevelSnapshots", "LevelSnapshotsToolbarComboButtonTooltip", "Open Level Snapshots Options"), // Set tooltip FSlateIcon(), true //bInSimpleComboBox );
186 Вызывает Section.AddEntry(LevelSnapshotsButtonEntry)
187 Вызывает Section.AddEntry(LevelSnapshotsComboEntry)
```

<a id="sym-884977"></a>

## FLevelSnapshotsEditorModule::RegisterEditorToolbar::__anon4c211a710202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 169 · function

```
FLevelSnapshotsEditorModule::RegisterEditorToolbar::__anon4c211a710202()
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает true
```

<a id="sym-884978"></a>

## FLevelSnapshotsEditorModule::MapEditorToolbarActions

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 190 · function

```
void FLevelSnapshotsEditorModule::MapEditorToolbarActions()
```

AST · строки 190–212

```
192 Записывает в EditorToolbarButtonCommandList значение MakeShared<FUICommandList>()
194 Вызывает EditorToolbarButtonCommandList->MapAction( FLevelSnapshotsEditorCommands::Get().UseCreationFormToggle, FUIAction( FExecuteAction::CreateStatic(&FLevelSnapshotsEditorModule::ToggleUseCreationForm), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FLevelSnapshotsEditorModule::GetUseCreationForm) ) )
203 Вызывает EditorToolbarButtonCommandList->MapAction( FLevelSnapshotsEditorCommands::Get().OpenLevelSnapshotsEditorToolbarButton, FExecuteAction::CreateRaw(this, &FLevelSnapshotsEditorModule::OpenSnapshotsEditor) )
208 Вызывает EditorToolbarButtonCommandList->MapAction( FLevelSnapshotsEditorCommands::Get().LevelSnapshotsSettings, FExecuteAction::CreateStatic(&FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings) )
```

<a id="sym-884979"></a>

## FLevelSnapshotsEditorModule::FillEditorToolbarComboButtonMenuOptions

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.cpp, строка 214 · function

```
TSharedRef<SWidget> FLevelSnapshotsEditorModule::FillEditorToolbarComboButtonMenuOptions(TSharedPtr<class FUICommandList> Commands)
```

AST · строки 214–229

```
217 Объявляет — FMenuBuilder MenuBuilder(true, Commands);
220 Вызывает MenuBuilder.BeginSection("Creation", NSLOCTEXT("LevelSnapshots", "Creation", "Creation"))
221 Вызывает MenuBuilder.AddMenuEntry(FLevelSnapshotsEditorCommands::Get().UseCreationFormToggle)
222 Вызывает MenuBuilder.EndSection()
223 Вызывает MenuBuilder.AddMenuSeparator()
224 Вызывает MenuBuilder.AddMenuEntry(FLevelSnapshotsEditorCommands::Get().OpenLevelSnapshotsEditorToolbarButton)
225 Вызывает MenuBuilder.AddMenuEntry(FLevelSnapshotsEditorCommands::Get().LevelSnapshotsSettings)
228 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-884980"></a>

## FLevelSnapshotsEditorModule::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 23 · prototype

```
FLevelSnapshotsEditorModule & FLevelSnapshotsEditorModule::Get()
```

[Разбор связанной реализации](symbols-0885.md#sym-884965)

<a id="sym-884981"></a>

## FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 24 · prototype

```
void FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings()
```

[Разбор связанной реализации](symbols-0885.md#sym-884966)

<a id="sym-884982"></a>

## FLevelSnapshotsEditorModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 27 · prototype

```
void FLevelSnapshotsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0885.md#sym-884967)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-884983"></a>

## FLevelSnapshotsEditorModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 28 · prototype

```
void FLevelSnapshotsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0885.md#sym-884969)

<a id="sym-884984"></a>

## FLevelSnapshotsEditorModule::GetUseCreationForm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 31 · function

```
bool FLevelSnapshotsEditorModule::GetUseCreationForm()
```

AST · строки 31–31

```
31 Возвращает ULevelSnapshotsEditorSettings::Get()->bUseCreationForm
```

<a id="sym-884985"></a>

## FLevelSnapshotsEditorModule::SetUseCreationForm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 32 · function

```
void FLevelSnapshotsEditorModule::SetUseCreationForm(bool bInUseCreationForm)
```

AST · строки 32–32

```
32 Записывает в ULevelSnapshotsEditorSettings::Get()->bUseCreationForm значение bInUseCreationForm
```

<a id="sym-884986"></a>

## FLevelSnapshotsEditorModule::ToggleUseCreationForm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 33 · function

```
void FLevelSnapshotsEditorModule::ToggleUseCreationForm()
```

AST · строки 33–33

```
33 Вызывает SetUseCreationForm(!GetUseCreationForm())
```

<a id="sym-884987"></a>

## FLevelSnapshotsEditorModule::OpenLevelSnapshotsDialogWithAssetSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 35 · prototype

```
void FLevelSnapshotsEditorModule::OpenLevelSnapshotsDialogWithAssetSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0885.md#sym-884974)

<a id="sym-884988"></a>

## FLevelSnapshotsEditorModule::OpenSnapshotsEditor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 36 · prototype

```
void FLevelSnapshotsEditorModule::OpenSnapshotsEditor()
```

[Разбор связанной реализации](symbols-0885.md#sym-884975)

<a id="sym-884989"></a>

## FLevelSnapshotsEditorModule::RegisterTabSpawner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 40 · prototype

```
void FLevelSnapshotsEditorModule::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0885.md#sym-884970)

<a id="sym-884990"></a>

## FLevelSnapshotsEditorModule::UnregisterTabSpawner

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 41 · prototype

```
void FLevelSnapshotsEditorModule::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0885.md#sym-884971)

<a id="sym-884991"></a>

## FLevelSnapshotsEditorModule::SpawnLevelSnapshotsTab

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 43 · prototype

```
TSharedRef<SDockTab> FLevelSnapshotsEditorModule::SpawnLevelSnapshotsTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0885.md#sym-884972)

<a id="sym-884992"></a>

## FLevelSnapshotsEditorModule::AllocateTransientPreset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 44 · prototype

```
ULevelSnapshotsEditorData * FLevelSnapshotsEditorModule::AllocateTransientPreset()
```

[Разбор связанной реализации](symbols-0885.md#sym-884973)

<a id="sym-884993"></a>

## FLevelSnapshotsEditorModule::RegisterEditorToolbar

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 46 · prototype

```
void FLevelSnapshotsEditorModule::RegisterEditorToolbar()
```

[Разбор связанной реализации](symbols-0885.md#sym-884976)

<a id="sym-884994"></a>

## FLevelSnapshotsEditorModule::MapEditorToolbarActions

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 47 · prototype

```
void FLevelSnapshotsEditorModule::MapEditorToolbarActions()
```

[Разбор связанной реализации](symbols-0885.md#sym-884978)

<a id="sym-884995"></a>

## FLevelSnapshotsEditorModule::FillEditorToolbarComboButtonMenuOptions

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorModule.h, строка 48 · prototype

```
TSharedRef<SWidget> FLevelSnapshotsEditorModule::FillEditorToolbarComboButtonMenuOptions(TSharedPtr<class FUICommandList> Commands)
```

[Разбор связанной реализации](symbols-0885.md#sym-884979)

<a id="sym-884996"></a>

## ULevelSnapshotsEditorSettings::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 11 · function

```
ULevelSnapshotsEditorSettings * ULevelSnapshotsEditorSettings::Get()
```

AST · строки 11–14

```
13 Возвращает GetMutableDefault<ULevelSnapshotsEditorSettings>()
```

<a id="sym-884997"></a>

## ULevelSnapshotsEditorSettings::ULevelSnapshotsEditorSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 16 · function

```
ULevelSnapshotsEditorSettings::ULevelSnapshotsEditorSettings()
```

AST · строки 16–28

```
18 Объявляет — float DPIScale = 1.0f;
19 Если (FSlateApplicationBase::IsInitialized())
21   Объявляет — const FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
22   Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WorkAreaRect.Left, WorkAreaRect.Top)
25 Объявляет — const FVector2D DefaultClientSize = FVector2D(400.f, 400.f);
26 Записывает в PreferredCreationFormWindowWidth значение DefaultClientSize.X * DPIScale
27 Записывает в PreferredCreationFormWindowHeight значение DefaultClientSize.Y * DPIScale
```

<a id="sym-884998"></a>

## ULevelSnapshotsEditorSettings::GetLastCreationWindowSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 30 · function

```
FVector2D ULevelSnapshotsEditorSettings::GetLastCreationWindowSize() const
```

Возвращает результат FVector2D с аргументами PreferredCreationFormWindowWidth, PreferredCreationFormWindowHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FVector2D(PreferredCreationFormWindowWidth, PreferredCreationFormWindowHeight)
```

<a id="sym-884999"></a>

## ULevelSnapshotsEditorSettings::SetLastCreationWindowSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 35 · function

```
void ULevelSnapshotsEditorSettings::SetLastCreationWindowSize(const FVector2D InLastSize)
```

AST · строки 35–39

```
37 Записывает в PreferredCreationFormWindowWidth значение InLastSize.X
38 Записывает в PreferredCreationFormWindowHeight значение InLastSize.Y
```

<a id="sym-885000"></a>

## ULevelSnapshotsEditorSettings::SanitizePathInline

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 41 · function

```
void ULevelSnapshotsEditorSettings::SanitizePathInline(FString & InPath,const bool bSkipForwardSlash)
```

AST · строки 41–57

```
43 Объявляет — FString IllegalChars = FPaths::GetInvalidFileSystemChars().ReplaceEscapedCharWithChar() + " .";
46 Если (bSkipForwardSlash && IllegalChars.Contains("/"))
48   Вызывает IllegalChars.ReplaceInline(TEXT("/"), TEXT(""))
51 Цикл — for (int32 CharIndex = 0; CharIndex < IllegalChars.Len(); CharIndex++)
53   Объявляет — FString Char = FString().AppendChar(IllegalChars[CharIndex]);
55   Вызывает InPath.ReplaceInline(*Char, TEXT(""))
```

