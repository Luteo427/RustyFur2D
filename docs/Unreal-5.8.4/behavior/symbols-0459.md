# Записи 458001–459000

[По модулям](README.md) · [Предыдущий том](symbols-0458.md) · [Следующий том](symbols-0460.md)

<a id="sym-458001"></a>

## FMediaPlateCustomization::GetLetterboxAspectRatio

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 157 · prototype

```
float FMediaPlateCustomization::GetLetterboxAspectRatio() const
```

[Разбор связанной реализации](symbols-0458.md#sym-457961)

Комментарий исходника

```
Call this to get the aspect ratio.
```

<a id="sym-458002"></a>

## FMediaPlateCustomization::SetMeshHorizontalRange

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 162 · prototype

```
void FMediaPlateCustomization::SetMeshHorizontalRange(float HorizontalRange)
```

[Разбор связанной реализации](symbols-0458.md#sym-457962)

Комментарий исходника

```
Call this to set the horizontal range of the mesh.
```

<a id="sym-458003"></a>

## FMediaPlateCustomization::GetMeshHorizontalRange

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 167 · prototype

```
TOptional<float> FMediaPlateCustomization::GetMeshHorizontalRange() const
```

[Разбор связанной реализации](symbols-0458.md#sym-457963)

Комментарий исходника

```
Call this to get the horizontal range of the mesh.
```

<a id="sym-458004"></a>

## FMediaPlateCustomization::SetMeshVerticalRange

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 172 · prototype

```
void FMediaPlateCustomization::SetMeshVerticalRange(float VerticalRange)
```

[Разбор связанной реализации](symbols-0458.md#sym-457964)

Комментарий исходника

```
Call this to set the vertical range of the mesh.
```

<a id="sym-458005"></a>

## FMediaPlateCustomization::GetMeshVerticalRange

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 177 · prototype

```
TOptional<float> FMediaPlateCustomization::GetMeshVerticalRange() const
```

[Разбор связанной реализации](symbols-0458.md#sym-457965)

Комментарий исходника

```
Call this to get the vertical range of the mesh.
```

<a id="sym-458006"></a>

## FMediaPlateCustomization::SetMeshRange

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 182 · prototype

```
void FMediaPlateCustomization::SetMeshRange(FVector2D Range)
```

[Разбор связанной реализации](symbols-0458.md#sym-457966)

Комментарий исходника

```
Call this to set the range of the mesh.
```

<a id="sym-458007"></a>

## FMediaPlateCustomization::GetStaticMeshPath

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 187 · prototype

```
FString FMediaPlateCustomization::GetStaticMeshPath() const
```

[Разбор связанной реализации](symbols-0458.md#sym-457967)

Комментарий исходника

```
Gets the object path for the static mesh.
```

<a id="sym-458008"></a>

## FMediaPlateCustomization::OnStaticMeshChanged

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 192 · prototype

```
void FMediaPlateCustomization::OnStaticMeshChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0458.md#sym-457968)

Комментарий исходника

```
Called when the static mesh changes.
```

<a id="sym-458009"></a>

## FMediaPlateCustomization::IsButtonEventAllowedForAnyPlate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 197 · prototype

```
bool FMediaPlateCustomization::IsButtonEventAllowedForAnyPlate(EMediaPlateEventState InState) const
```

[Разбор связанной реализации](symbols-0458.md#sym-457969)

Комментарий исходника

```
Determines if the event state switch is allowed in at least one selected components.
```

<a id="sym-458010"></a>

## FMediaPlateCustomization::OnButtonEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 202 · prototype

```
void FMediaPlateCustomization::OnButtonEvent(EMediaPlateEventState InState)
```

[Разбор связанной реализации](symbols-0458.md#sym-457971)

Комментарий исходника

```
Changes the state of selected media plates and broadcasts the event to the remote endpoints.
```

<a id="sym-458011"></a>

## FMediaPlateCustomization::OnOpenMediaPlate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 207 · prototype

```
FReply FMediaPlateCustomization::OnOpenMediaPlate()
```

[Разбор связанной реализации](symbols-0458.md#sym-457973)

Комментарий исходника

```
Called when the open media plate button is pressed.
```

<a id="sym-458012"></a>

## FMediaPlateCustomization::StopMediaPlates

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 212 · prototype

```
void FMediaPlateCustomization::StopMediaPlates()
```

[Разбор связанной реализации](symbols-0458.md#sym-457974)

Комментарий исходника

```
Call this to stop all playback.
```

<a id="sym-458013"></a>

## FMediaPlateCustomization::GetMediaPlayers

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 214 · prototype

```
TArray<TWeakObjectPtr<UMediaPlayer>> FMediaPlateCustomization::GetMediaPlayers() const
```

[Разбор связанной реализации](symbols-0458.md#sym-457975)

<a id="sym-458014"></a>

## FMediaPlateCustomization::IsTrueForAllPlayers

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomization.h, строка 219 · prototype

```
bool FMediaPlateCustomization::IsTrueForAllPlayers(TFunctionRef<bool (const UMediaPlayer *)> InPredicate) const
```

[Разбор связанной реализации](symbols-0458.md#sym-457976)

Комментарий исходника

```
Evaluates if the given predicate is true for all players.
```

<a id="sym-458015"></a>

## FMediaPlateCustomizationMesh::SetCustomMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 18 · function

```
void FMediaPlateCustomizationMesh::SetCustomMesh(UMediaPlateComponent * MediaPlate,UStaticMesh * StaticMesh)
```

AST · строки 18–38

```
22 Объявляет — UStaticMeshComponent* StaticMeshComponent = nullptr;
23 Если (MediaPlate != nullptr)
25   Объявляет — AActor* Owner = MediaPlate->GetOwner();
26   Объявляет — AMediaPlate* MediaPlateActor = Cast<AMediaPlate>(Owner);
27   Если (MediaPlateActor != nullptr)
29     Записывает в StaticMeshComponent значение MediaPlateActor->StaticMeshComponent
33 Если (StaticMeshComponent != nullptr)
36   Вызывает SetMesh(StaticMeshComponent, StaticMesh)
```

<a id="sym-458016"></a>

## FMediaPlateCustomizationMesh::SetPlaneMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 40 · function

```
void FMediaPlateCustomizationMesh::SetPlaneMesh(UMediaPlateComponent * MediaPlate)
```

AST · строки 40–48

```
43 Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/MediaPlate/SM_MediaPlateScreen")));
47 Вызывает SetCustomMesh(MediaPlate, Mesh)
```

<a id="sym-458017"></a>

## FMediaPlateCustomizationMesh::SetSphereMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 50 · function

```
void FMediaPlateCustomizationMesh::SetSphereMesh(UMediaPlateComponent * MediaPlate)
```

AST · строки 50–104

```
53 Объявляет — UStaticMeshComponent* StaticMeshComponent = nullptr;
54 Если (MediaPlate != nullptr)
56   Объявляет — AActor* Owner = MediaPlate->GetOwner();
57   Объявляет — AMediaPlate* MediaPlateActor = Cast<AMediaPlate>(Owner);
58   Если (MediaPlateActor != nullptr)
60     Записывает в StaticMeshComponent значение MediaPlateActor->StaticMeshComponent
64 Если (StaticMeshComponent != nullptr)
67   Объявляет — FString AssetPath = GetAssetPath(MediaPlate);
68   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, *AssetPath));
70   Если (StaticMesh == nullptr)
73     Объявляет — FDynamicMesh3 NewMesh;
74     Вызывает GenerateSphereMesh(&NewMesh, MediaPlate)
77     Записывает в StaticMesh значение CreateStaticMeshAsset(&NewMesh, AssetPath)
78     Если (StaticMesh != nullptr)
80       Вызывает MeshRefCount.Add(StaticMesh, 1)
83   Иначе
86     Объявляет — int32* CountPtr = MeshRefCount.Find(StaticMesh);
87     Если (CountPtr != nullptr)
90       Объявляет — UPackage* MeshPackage = StaticMesh->GetPackage();
91       Если (MeshPackage != nullptr)
93         Вызывает MeshPackage->ClearFlags(RF_Transient)
97       Операция — (*CountPtr)++
102   Вызывает SetMesh(StaticMeshComponent, StaticMesh)
```

<a id="sym-458018"></a>

## FMediaPlateCustomizationMesh::SetMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 106 · function

```
void FMediaPlateCustomizationMesh::SetMesh(UStaticMeshComponent * StaticMeshComponent,UStaticMesh * Mesh)
```

AST · строки 106–145

```
108 Если (StaticMeshComponent != nullptr)
110   Объявляет — FProperty* StaticMeshProperty = FindFieldChecked<FProperty>(UStaticMeshComponent::StaticClass(), "StaticMesh");
111   Вызывает StaticMeshComponent->PreEditChange(StaticMeshProperty)
114   Объявляет — TObjectPtr<UStaticMesh> OldMesh = StaticMeshComponent->GetStaticMesh();
115   Если (OldMesh != nullptr)
118     Объявляет — int32* CountPtr = MeshRefCount.Find(OldMesh);
119     Если (CountPtr != nullptr)
122       Операция — (*CountPtr)--
123       Если (*CountPtr <= 0)
126         Вызывает OldMesh->GetPackage()->SetFlags(RF_Transient)
132   Вызывает StaticMeshComponent->SetStaticMesh(Mesh)
133   Вызывает StaticMeshComponent->SetRelativeScale3D(FVector::OneVector)
136   Объявляет — FPropertyChangedEvent PropertyEvent(StaticMeshProperty);
137   Вызывает StaticMeshComponent->PostEditChangeProperty(PropertyEvent)
140   Если (GCurrentLevelEditingViewportClient != nullptr)
142     Вызывает GCurrentLevelEditingViewportClient->Invalidate()
```

<a id="sym-458019"></a>

## FMediaPlateCustomizationMesh::GenerateSphereMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 147 · function

```
void FMediaPlateCustomizationMesh::GenerateSphereMesh(FDynamicMesh3 * OutMesh,UMediaPlateComponent * MediaPlate)
```

AST · строки 147–160

```
150 Объявляет — FMediaPlateSphereGenerator SphereGen;
151 Записывает в SphereGen.Radius значение 50.0f
152 Записывает в SphereGen.ThetaRange значение FMath::DegreesToRadians(MediaPlate->GetMeshRange().X)
153 Записывает в SphereGen.PhiRange значение FMath::DegreesToRadians(MediaPlate->GetMeshRange().Y)
154 Записывает в SphereGen.NumTheta значение 64
155 Записывает в SphereGen.NumPhi значение 64
156 Записывает в SphereGen.bPolygroupPerQuad значение false
157 Вызывает SphereGen.Generate()
159 Вызывает OutMesh->Copy(&SphereGen)
```

<a id="sym-458020"></a>

## FMediaPlateCustomizationMesh::CreateStaticMeshAsset

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 162 · function

```
UStaticMesh * FMediaPlateCustomizationMesh::CreateStaticMeshAsset(FDynamicMesh3 * Mesh,const FString & AssetPath)
```

AST · строки 162–192

```
164 Объявляет — UStaticMesh* NewStaticMesh = nullptr;
166 Объявляет — UE::AssetUtils::FStaticMeshAssetOptions AssetOptions;
168 Записывает в AssetOptions.NewAssetPath значение AssetPath
169 Записывает в AssetOptions.NumSourceModels значение 1
171 Записывает в AssetOptions.bEnableRecomputeNormals значение false
172 Записывает в AssetOptions.bEnableRecomputeTangents значение false
173 Записывает в AssetOptions.bGenerateNaniteEnabledMesh значение false
174 Записывает в AssetOptions.NaniteSettings.FallbackPercentTriangles значение 1.0
176 Записывает в AssetOptions.bCreatePhysicsBody значение true
176 Операция — ;
177 Записывает в AssetOptions.CollisionType значение ECollisionTraceFlag::CTF_UseComplexAsSimple
179 Вызывает AssetOptions.SourceMeshes.DynamicMeshes.Add(Mesh)
181 Объявляет — UE::AssetUtils::FStaticMeshResults ResultData;
182 Объявляет — UE::AssetUtils::ECreateStaticMeshResult AssetResult = UE::AssetUtils::CreateStaticMeshAsset(AssetOptions, ResultData);
184 Если (AssetResult == UE::AssetUtils::ECreateStaticMeshResult::Ok)
186   Записывает в NewStaticMesh значение ResultData.StaticMesh
187   Вызывает NewStaticMesh->MarkPackageDirty()
188   Вызывает FAssetRegistryModule::AssetCreated(NewStaticMesh)
191 Возвращает NewStaticMesh
```

<a id="sym-458021"></a>

## FMediaPlateCustomizationMesh::GetAssetPath

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.cpp, строка 194 · function

```
FString FMediaPlateCustomizationMesh::GetAssetPath(UMediaPlateComponent * MediaPlate)
```

AST · строки 194–205

```
197 Объявляет — FString ID_X = FString::SanitizeFloat(MediaPlate->GetMeshRange().X);
198 Вызывает ID_X.ReplaceCharInline(TCHAR('.'), TCHAR('_'))
199 Объявляет — FString ID_Y = FString::SanitizeFloat(MediaPlate->GetMeshRange().Y);
200 Вызывает ID_Y.ReplaceCharInline(TCHAR('.'), TCHAR('_'))
202 Объявляет — FString AssetPath = FString::Printf(TEXT("/Game/_MediaPlate/Sphere_%s_%s"), *ID_X, *ID_Y);
204 Возвращает AssetPath
```

<a id="sym-458022"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 7 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-458023"></a>

## FMediaPlateCustomizationMesh::SetCustomMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 22 · prototype

```
void FMediaPlateCustomizationMesh::SetCustomMesh(UMediaPlateComponent * MediaPlate,UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0459.md#sym-458015)

Комментарий исходника

```
Call this to use a custom mesh on a media plate.
```

<a id="sym-458024"></a>

## FMediaPlateCustomizationMesh::SetPlaneMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 27 · prototype

```
void FMediaPlateCustomizationMesh::SetPlaneMesh(UMediaPlateComponent * MediaPlate)
```

[Разбор связанной реализации](symbols-0459.md#sym-458016)

Комментарий исходника

```
Call this to use a plane mesh on a media plate.
```

<a id="sym-458025"></a>

## FMediaPlateCustomizationMesh::SetSphereMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 32 · prototype

```
void FMediaPlateCustomizationMesh::SetSphereMesh(UMediaPlateComponent * MediaPlate)
```

[Разбор связанной реализации](symbols-0459.md#sym-458017)

Комментарий исходника

```
Call this to use a sphere mesh on a media plate.
```

<a id="sym-458026"></a>

## FMediaPlateCustomizationMesh::SetMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 39 · prototype

```
void FMediaPlateCustomizationMesh::SetMesh(UStaticMeshComponent * StaticMeshComponent,UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-0459.md#sym-458018)

Комментарий исходника

```
Generic function to set a mesh on a StaticMeshComponent.
```

<a id="sym-458027"></a>

## FMediaPlateCustomizationMesh::GenerateSphereMesh

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 44 · prototype

```
void FMediaPlateCustomizationMesh::GenerateSphereMesh(FDynamicMesh3 * OutMesh,UMediaPlateComponent * MediaPlate)
```

[Разбор связанной реализации](symbols-0459.md#sym-458019)

Комментарий исходника

```
Creates a sphere mesh.
```

<a id="sym-458028"></a>

## FMediaPlateCustomizationMesh::CreateStaticMeshAsset

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 49 · prototype

```
UStaticMesh * FMediaPlateCustomizationMesh::CreateStaticMeshAsset(FDynamicMesh3 * Mesh,const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0459.md#sym-458020)

Комментарий исходника

```
Call this to create a static mesh asset for a mesh.
```

<a id="sym-458029"></a>

## FMediaPlateCustomizationMesh::GetAssetPath

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateCustomizationMesh.h, строка 54 · prototype

```
FString FMediaPlateCustomizationMesh::GetAssetPath(UMediaPlateComponent * MediaPlate)
```

[Разбор связанной реализации](symbols-0459.md#sym-458021)

Комментарий исходника

```
Gets the path for the mesh asset.
```

<a id="sym-458030"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaPlateEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-458031"></a>

## FMediaPlateEditorModule::StartupModule

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 34 · function

```
void FMediaPlateEditorModule::StartupModule()
```

AST · строки 34–65

```
36 Вызывает FMediaPlateEditorStyle::Get()
38 Вызывает RegisterPlacementModeItems()
39 Вызывает RegisterSectionMappings()
42 Записывает в MediaPlateName значение UMediaPlateComponent::StaticClass()->GetFName()
43 Записывает в MediaPlateResourceName значение FMediaPlateResource::StaticStruct()->GetFName()
45 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
46 Вызывает PropertyModule.RegisterCustomClassLayout(MediaPlateName, FOnGetDetailCustomizationInstance::CreateStatic(&FMediaPlateCustomization::MakeInstance))
49 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(MediaPlateResourceName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMediaPlateResourceCustomization::MakeInstance))
52 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
53 Записывает в TrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMediaPlateTrackEditor>()
55 Вызывает RegisterContextMenuExtender()
58 Вызывает FMaterialList::OnAddMaterialItemViewExtraBottomWidget.AddLambda([](const TSharedRef<FMaterialItemView>& InMaterialItemView, UActorComponent* InCurrentComponent, IDetailLayoutBuilder& InDetailBuilder, TArray<TSharedPtr<SWidget>>& OutExtensions) { LLM_SCOPE_BYNAME("MediaPlate/MediaPlateEditor"); OutExtensions.Add(SNew(SMediaPlateEditorMaterial, InMaterialItemView, InCurrentComponent)); })
64 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMediaPlateEditorModule::OnPostEngineInit)
```

<a id="sym-458032"></a>

## FMediaPlateEditorModule::StartupModule::__anon2f646af40102

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 59 · function

```
FMediaPlateEditorModule::StartupModule::__anon2f646af40102(const TSharedRef<FMaterialItemView>& InMaterialItemView, UActorComponent* InCurrentComponent, IDetailLayoutBuilder& InDetailBuilder, TArray<TSharedPtr<SWidget>>& OutExtensions)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — []
60 Вызывает LLM_SCOPE_BYNAME("MediaPlate/MediaPlateEditor")
61 Вызывает OutExtensions.Add(SNew(SMediaPlateEditorMaterial, InMaterialItemView, InCurrentComponent))
```

<a id="sym-458033"></a>

## FMediaPlateEditorModule::ShutdownModule

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 67 · function

```
void FMediaPlateEditorModule::ShutdownModule()
```

AST · строки 67–95

```
69 Вызывает FMaterialList::OnAddMaterialItemViewExtraBottomWidget.RemoveAll(this)
71 Вызывает UnregisterContextMenuExtender()
73 Если (GEditor != nullptr)
75   Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
76   Если (EditorAssetSubsystem != nullptr)
78     Вызывает EditorAssetSubsystem->GetOnExtractAssetFromFile().RemoveAll(this)
81   Вызывает GEditor->OnLevelActorAdded().RemoveAll(this)
84 Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
85 Если (SequencerModulePtr)
87   Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorBindingHandle)
89 Вызывает UnregisterPlacementModeItems()
92 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
93 Вызывает PropertyModule.UnregisterCustomClassLayout(MediaPlateName)
94 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(MediaPlateResourceName)
```

<a id="sym-458034"></a>

## FMediaPlateEditorModule::Tick

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 97 · function

```
void FMediaPlateEditorModule::Tick(float DeltaTime)
```

AST · строки 97–135

```
99 Объявляет — bool bIsMediaPlatePlaying = false;
102 Цикл — for (int Index = 0; Index < ActiveMediaPlates.Num(); ++Index)
105   Объявляет — TWeakObjectPtr<UMediaPlateComponent>& PlatePtr = ActiveMediaPlates[Index];
106   Объявляет — TObjectPtr<UMediaPlateComponent> MediaPlate = PlatePtr.Get();
107   Объявляет — bool bIsMediaPlateToBeRemoved = true;
108   Если (MediaPlate != nullptr)
111     Объявляет — TObjectPtr<UMediaSoundComponent> SoundComponent = MediaPlate->SoundComponent;
112     Если (SoundComponent != nullptr)
114       Вызывает SoundComponent->UpdatePlayer()
117     Записывает в bIsMediaPlateToBeRemoved значение false
119     Если (MediaPlate->IsMediaPlatePlaying())
121       Записывает в bIsMediaPlatePlaying значение true
126   Если (bIsMediaPlateToBeRemoved)
128     Вызывает ActiveMediaPlates.RemoveAtSwap(Index)
129     Операция — --Index
134 Вызывает ForceRealTimeViewports(bIsMediaPlatePlaying)
```

<a id="sym-458035"></a>

## FMediaPlateEditorModule::MediaPlateStartedPlayback

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 137 · function

```
void FMediaPlateEditorModule::MediaPlateStartedPlayback(TObjectPtr<UMediaPlateComponent> MediaPlate)
```

AST · строки 137–143

```
139 Если (MediaPlate != nullptr)
141   Вызывает ActiveMediaPlates.AddUnique(MediaPlate)
```

<a id="sym-458036"></a>

## FMediaPlateEditorModule::RemoveMediaSourceFromDragDropCache

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 145 · function

```
bool FMediaPlateEditorModule::RemoveMediaSourceFromDragDropCache(UMediaSource * MediaSource)
```

AST · строки 145–154

```
147 Объявляет — const FString* Key = MapFileToMediaSource.FindKey(MediaSource);
148 Объявляет — bool bIsInCache = Key != nullptr;
149 Если (bIsInCache)
151   Вызывает MapFileToMediaSource.Remove(*Key)
153 Возвращает bIsInCache
```

<a id="sym-458037"></a>

## FMediaPlateEditorModule::OnGetMediaPlateMaterialAssetPaths

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 156 · function

```
FMediaPlateEditorModule::FOnGetMediaPlateMaterialAssetPaths & FMediaPlateEditorModule::OnGetMediaPlateMaterialAssetPaths()
```

Границы Ctags · строки 156–159

```
158 Возвращает OnGetMediaPlateMaterialAssetPathsDelegate
```

<a id="sym-458038"></a>

## FMediaPlateEditorModule::GetMediaCategoryRegisteredInfo

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 161 · function

```
const FPlacementCategoryInfo * FMediaPlateEditorModule::GetMediaCategoryRegisteredInfo() const
```

AST · строки 161–192

```
163 Объявляет — const IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
164 Объявляет — const FName PlacementModeCategoryHandle = TEXT("MediaPlate");
166 Если (const FPlacementCategoryInfo* RegisteredInfo = PlacementModeModule.GetRegisteredPlacementCategory(PlacementModeCategoryHandle))
169   Возвращает RegisteredInfo
172 Объявляет — const ISlateStyle* Style = &FMediaPlateEditorStyle::Get().Get();
173 Если (Style != nullptr)
175   Объявляет — FPlacementCategoryInfo Info( LOCTEXT("MediaPlateCategoryName", "Media Plate"), FSlateIcon(Style->GetStyleSetName(), "ClassIcon.MediaPlate"), PlacementModeCategoryHandle, TEXT("MediaPlate"), 26 // Determines where the category shows up in the list with respect to the others. );
183   Записывает в Info.ShortDisplayName значение LOCTEXT("MediaPlateShortCategoryName", "Media")
184   Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
186   Возвращает PlacementModeModule.GetRegisteredPlacementCategory(PlacementModeCategoryHandle)
188 Иначе
190   Возвращает nullptr
```

<a id="sym-458039"></a>

## FMediaPlateEditorModule::RegisterPlacementModeItems

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 194 · function

```
void FMediaPlateEditorModule::RegisterPlacementModeItems()
```

AST · строки 194–234

```
196 Объявляет — auto RegisterPlaceActors = [this]() -> void { if (!GEditor) { return; } const FPlacementCategoryInfo* Info = GetMediaCategoryRegisteredInfo(); if (!Info) { UE_LOGF(LogMediaPlateEditor, Warning, "Could not find or create Media Place Actor Category"); return; } // Register the Checkerboard PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *AMediaPlate::StaticClass(), FAssetData(AMediaPlate::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), LOCTEXT("PlacementMode", "MediaPlate") ))); };
223 Если (FApp::CanEverRender())
225   Если (GEngine && GEngine->IsInitialized())
227     Вызывает RegisterPlaceActors()
229   Иначе
231     Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterPlaceActors)
```

<a id="sym-458040"></a>

## FMediaPlateEditorModule::RegisterPlacementModeItems::__anon2f646af40202

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 197 · function

```
void FMediaPlateEditorModule::RegisterPlacementModeItems::__anon2f646af40202()
```

Лямбда AST · строки 197–221

```
196 Захват лямбды — [this]
198 Если (!GEditor)
200   Завершает вызов без значения
203 Объявляет — const FPlacementCategoryInfo* Info = GetMediaCategoryRegisteredInfo();
205 Если (!Info)
207   Вызывает UE_LOGF(LogMediaPlateEditor, Warning, "Could not find or create Media Place Actor Category")
208   Завершает вызов без значения
212 Вызывает PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *AMediaPlate::StaticClass(), FAssetData(AMediaPlate::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), LOCTEXT("PlacementMode", "MediaPlate") )))
```

<a id="sym-458041"></a>

## FMediaPlateEditorModule::RegisterSectionMappings

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 236 · function

```
void FMediaPlateEditorModule::RegisterSectionMappings()
```

AST · строки 236–244

```
238 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
241 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("Object", "General", LOCTEXT("General", "General"));
242 Вызывает Section->AddCategory("Control")
243 Вызывает Section->AddCategory("MediaPlate")
```

<a id="sym-458042"></a>

## FMediaPlateEditorModule::UnregisterPlacementModeItems

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 246 · function

```
void FMediaPlateEditorModule::UnregisterPlacementModeItems()
```

AST · строки 246–262

```
248 Если (IPlacementModeModule::IsAvailable())
250   Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
252   Перебор — for (TOptional<FPlacementModeID>& PlaceActor : PlaceActors)
254     Если (PlaceActor.IsSet())
256       Вызывает PlacementModeModule.UnregisterPlaceableItem(*PlaceActor)
261 Вызывает PlaceActors.Empty()
```

<a id="sym-458043"></a>

## FMediaPlateEditorModule::OnPostEngineInit

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 264 · function

```
void FMediaPlateEditorModule::OnPostEngineInit()
```

AST · строки 264–276

```
266 Если (GEditor)
268   Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
269   Если (EditorAssetSubsystem != nullptr)
271     Вызывает EditorAssetSubsystem->GetOnExtractAssetFromFile().AddRaw(this, &FMediaPlateEditorModule::ExtractAssetDataFromFiles)
274   Вызывает GEditor->OnLevelActorAdded().AddRaw(this, &FMediaPlateEditorModule::OnLevelActorAdded)
```

<a id="sym-458044"></a>

## FMediaPlateEditorModule::ExtractAssetDataFromFiles

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 278 · function

```
void FMediaPlateEditorModule::ExtractAssetDataFromFiles(const TArray<FString> & Files,TArray<FAssetData> & AssetDataArray)
```

AST · строки 278–308

```
281 Если (Files.Num() > 0)
284   Объявляет — UMediaSource* MediaSource = nullptr;
285   Объявляет — TWeakObjectPtr<UMediaSource>* ExistingMediaSourcePtr = MapFileToMediaSource.Find(Files[0]);
286   Если (ExistingMediaSourcePtr != nullptr)
288     Записывает в MediaSource значение ExistingMediaSourcePtr->Get()
292   Если (MediaSource == nullptr)
294     Записывает в MediaSource значение UMediaSource::SpawnMediaSourceForString(Files[0], GetTransientPackage())
295     Если (MediaSource != nullptr)
297       Вызывает MapFileToMediaSource.Emplace(Files[0], MediaSource)
302   Если (MediaSource != nullptr)
304     Объявляет — FAssetData AssetData(MediaSource);
305     Вызывает AssetDataArray.Add(AssetData)
```

<a id="sym-458045"></a>

## FMediaPlateEditorModule::ForceRealTimeViewports

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 310 · function

```
void FMediaPlateEditorModule::ForceRealTimeViewports(const bool bEnable)
```

AST · строки 310–340

```
312 Если (bIsRealTimeViewportsEnabled != bEnable)
314   Записывает в bIsRealTimeViewportsEnabled значение bEnable
317   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
318   Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
319   Если (LevelEditor.IsValid())
321     Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
322     Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
324       Если (ViewportWindow.IsValid())
326         Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
327         Объявляет — const FText SystemDisplayName = LOCTEXT("RealtimeOverrideMessage", "Media Plate");
328         Если (bEnable)
330           Вызывает Viewport.AddRealtimeOverride(bEnable, SystemDisplayName)
332         Иначе
334           Вызывает Viewport.RemoveRealtimeOverride(SystemDisplayName, false)
```

<a id="sym-458046"></a>

## FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 342 · function

```
TSharedRef<FExtender> FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

AST · строки 342–393

```
344 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
346 Если (SelectedActors.Num() == 1)
348   Объявляет — AMediaPlate* MediaPlateActor = Cast<AMediaPlate>(SelectedActors[0]);
349   Если (IsValid(MediaPlateActor))
351     Вызывает Extender->AddMenuExtension("ActorTypeTools", EExtensionHook::After, CommandList, FMenuExtensionDelegate::CreateLambda([MediaPlateActor](FMenuBuilder& MenuBuilder, AActor* SelectedActor) { const ISlateStyle* Style = &FMediaPlateEditorStyle::Get().Get(); check(Style); FUIAction Action_CopyMediaTextureReference( FExecuteAction::CreateLambda([](AMediaPlate* InMediaPlateActor) { if (!IsValid(InMediaPlateActor)) { return; } if (UMediaPlateComponent* MediaPlateComponent = InMediaPlateActor->MediaPlateComponent) { if (const UMediaTexture* MediaTexture = MediaPlateComponent->GetMediaTexture(0)) { FPlatformApplicationMisc::ClipboardCopy(*FAssetData(MediaTexture).GetExportTextName()); } } } , MediaPlateActor) ); MenuBuilder.BeginSection("MediaPlate", LOCTEXT("MediaPlateHeading", "Media Plate")); MenuBuilder.AddMenuEntry( LOCTEXT("CopyMediaTextureReference", "Copy Media Texture Reference"), LOCTEXT("CopyMediaTextureReference_Tooltip", "Copy Embedded Media Texture Reference to Clipboard."), FSlateIcon(Style->GetStyleSetName(), "ClassIcon.MediaPlate"), Action_CopyMediaTextureReference ); MenuBuilder.EndSection(); }, MediaPlateActor ) )
392 Возвращает Extender.ToSharedRef()
```

<a id="sym-458047"></a>

## FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate::__anon2f646af40302

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 353 · function

```
FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate::__anon2f646af40302(FMenuBuilder& MenuBuilder, AActor* SelectedActor)
```

Лямбда AST · строки 353–385

```
352 Захват лямбды — [MediaPlateActor]
354 Объявляет — const ISlateStyle* Style = &FMediaPlateEditorStyle::Get().Get();
355 Вызывает check(Style)
357 Объявляет — FUIAction Action_CopyMediaTextureReference( FExecuteAction::CreateLambda([](AMediaPlate* InMediaPlateActor) { if (!IsValid(InMediaPlateActor)) { return; } if (UMediaPlateComponent* MediaPlateComponent = InMediaPlateActor->MediaPlateComponent) { if (const UMediaTexture* MediaTexture = MediaPlateComponent->GetMediaTexture(0)) { FPlatformApplicationMisc::ClipboardCopy(*FAssetData(MediaTexture).GetExportTextName()); } } } , MediaPlateActor) );
376 Вызывает MenuBuilder.BeginSection("MediaPlate", LOCTEXT("MediaPlateHeading", "Media Plate"))
377 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyMediaTextureReference", "Copy Media Texture Reference"), LOCTEXT("CopyMediaTextureReference_Tooltip", "Copy Embedded Media Texture Reference to Clipboard."), FSlateIcon(Style->GetStyleSetName(), "ClassIcon.MediaPlate"), Action_CopyMediaTextureReference )
384 Вызывает MenuBuilder.EndSection()
```

<a id="sym-458048"></a>

## FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate::__anon2f646af40302::__anon2f646af40402

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 359 · function

```
FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate::__anon2f646af40302::__anon2f646af40402(AMediaPlate* InMediaPlateActor)
```

Лямбда AST · строки 359–372

```
358 Захват лямбды — []
360 Если (!IsValid(InMediaPlateActor))
362   Завершает вызов без значения
365 Если (UMediaPlateComponent* MediaPlateComponent = InMediaPlateActor->MediaPlateComponent)
367   Если (const UMediaTexture* MediaTexture = MediaPlateComponent->GetMediaTexture(0))
369     Вызывает FPlatformApplicationMisc::ClipboardCopy(*FAssetData(MediaTexture).GetExportTextName())
```

<a id="sym-458049"></a>

## FMediaPlateEditorModule::RegisterContextMenuExtender

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 395 · function

```
void FMediaPlateEditorModule::RegisterContextMenuExtender()
```

AST · строки 395–404

```
398 Записывает в LevelViewportContextMenuRemoteControlExtender значение FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate)
400 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
401 Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors>& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
402 Вызывает MenuExtenders.Add(LevelViewportContextMenuRemoteControlExtender)
403 Записывает в MenuExtenderDelegateHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-458050"></a>

## FMediaPlateEditorModule::UnregisterContextMenuExtender

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 406 · function

```
void FMediaPlateEditorModule::UnregisterContextMenuExtender()
```

AST · строки 406–417

```
408 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
410   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
411   Вызывает LevelEditorModule.GetAllLevelViewportContextMenuExtenders().RemoveAll( [&](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate) { return Delegate.GetHandle() == MenuExtenderDelegateHandle; })
```

<a id="sym-458051"></a>

## FMediaPlateEditorModule::UnregisterContextMenuExtender::__anon2f646af40502

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 413 · function

```
FMediaPlateEditorModule::UnregisterContextMenuExtender::__anon2f646af40502(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate)
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [&]
414 Возвращает Delegate.GetHandle() == MenuExtenderDelegateHandle
```

<a id="sym-458052"></a>

## FMediaPlateEditorModule::OnLevelActorAdded

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorModule.cpp, строка 419 · function

```
void FMediaPlateEditorModule::OnLevelActorAdded(AActor * InActor)
```

AST · строки 419–430

```
421 Если (!InActor || InActor->HasAnyFlags(RF_Transient))
423   Завершает вызов без значения
426 Если (FEngineAnalytics::IsAvailable() && InActor->GetClass() == AMediaPlate::StaticClass())
428   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MediaPlate.AddMediaPlateActorToLevel"))
```

<a id="sym-458053"></a>

## FMediaPlateEditorStyle::FMediaPlateEditorStyle

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorStyle.cpp, строка 20 · function

```
FMediaPlateEditorStyle::FMediaPlateEditorStyle()
```

AST · строки 20–94

```
21 Инициализирует — : FSlateStyleSet("MediaPlateEditorStyle")
23 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
24 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
25 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
26 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
27 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
28 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
30 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("MediaPlate")))
32   Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
35 Вызывает Set("ClassIcon.MediaPlate", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaPlate"), Icon16x16))
36 Вызывает Set("ClassThumbnail.MediaPlate", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaPlate"), Icon64x64))
37 Вызывает Set("ClassIcon.MediaPlateComponent", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaPlate"), Icon16x16))
38 Вызывает Set("ClassThumbnail.MediaPlateComponent", new IMAGE_BRUSH_SVG(TEXT("Icons/MediaPlate"), Icon64x64))
40 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/MediaPlayerEditor/Content"))
43 Вызывает Set("MediaPlayerEditor.SourceButton", new IMAGE_BRUSH("btn_source_12x", Icon12x12))
44 Вызывает Set("MediaPlayerEditor.GoButton", new IMAGE_BRUSH("btn_go_12x", Icon12x12))
45 Вызывает Set("MediaPlayerEditor.ReloadButton", new IMAGE_BRUSH("btn_reload_12x", Icon12x12))
46 Вызывает Set("MediaPlayerEditor.SettingsButton", new IMAGE_BRUSH("btn_settings_16x", Icon12x12))
49 Вызывает Set("MediaPlateEditor.DragDropBorder", new BOX_BRUSH("border_dragdrop", 0.5f))
50 Вызывает Set("MediaPlateEditor.MediaSourceOpened", new IMAGE_BRUSH("mediasource_opened", Icon8x8))
53 Вызывает Set("MediaPlateEditor.Tabs.Info", new IMAGE_BRUSH("tab_info_16x", Icon16x16))
54 Вызывает Set("MediaPlateEditor.Tabs.Media", new IMAGE_BRUSH("tab_media_16x", Icon16x16))
55 Вызывает Set("MediaPlateEditor.Tabs.Player", new IMAGE_BRUSH("tab_player_16x", Icon16x16))
56 Вызывает Set("MediaPlateEditor.Tabs.Playlist", new IMAGE_BRUSH("tab_playlist_16x", Icon16x16))
57 Вызывает Set("MediaPlateEditor.Tabs.Stats", new IMAGE_BRUSH("tab_stats_16x", Icon16x16))
60 Вызывает Set("MediaPlateEditor.CloseMedia", new IMAGE_BRUSH("icon_eject_40x", Icon40x40))
61 Вызывает Set("MediaPlateEditor.CloseMedia.Small", new IMAGE_BRUSH("icon_eject_40x", Icon20x20))
62 Вызывает Set("MediaPlateEditor.ForwardMedia", new IMAGE_BRUSH("icon_forward_40x", Icon40x40))
63 Вызывает Set("MediaPlateEditor.ForwardMedia.Small", new IMAGE_BRUSH("icon_forward_40x", Icon20x20))
64 Вызывает Set("MediaPlateEditor.NextMedia", new IMAGE_BRUSH("icon_step_40x", Icon40x40))
65 Вызывает Set("MediaPlateEditor.NextMedia.Small", new IMAGE_BRUSH("icon_step_40x", Icon20x20))
66 Вызывает Set("MediaPlateEditor.OpenMedia", new IMAGE_BRUSH("icon_open_40x", Icon40x40))
67 Вызывает Set("MediaPlateEditor.OpenMedia.Small", new IMAGE_BRUSH("icon_open_40x", Icon20x20))
68 Вызывает Set("MediaPlateEditor.PauseMedia", new IMAGE_BRUSH("icon_pause_40x", Icon40x40))
69 Вызывает Set("MediaPlateEditor.PauseMedia.Small", new IMAGE_BRUSH("icon_pause_40x", Icon20x20))
70 Вызывает Set("MediaPlateEditor.PlayMedia", new IMAGE_BRUSH("icon_play_40x", Icon40x40))
71 Вызывает Set("MediaPlateEditor.PlayMedia.Small", new IMAGE_BRUSH("icon_play_40x", Icon20x20))
72 Вызывает Set("MediaPlateEditor.PreviousMedia", new IMAGE_BRUSH("icon_step_back_40x", Icon40x40))
73 Вызывает Set("MediaPlateEditor.PreviousMedia.Small", new IMAGE_BRUSH("icon_step_back_40x", Icon20x20))
74 Вызывает Set("MediaPlateEditor.ReverseMedia", new IMAGE_BRUSH("icon_reverse_40x", Icon40x40))
75 Вызывает Set("MediaPlateEditor.ReverseMedia.Small", new IMAGE_BRUSH("icon_reverse_40x", Icon20x20))
76 Вызывает Set("MediaPlateEditor.RewindMedia", new IMAGE_BRUSH("icon_rewind_40x", Icon40x40))
77 Вызывает Set("MediaPlateEditor.RewindMedia.Small", new IMAGE_BRUSH("icon_rewind_40x", Icon20x20))
78 Вызывает Set("MediaPlateEditor.StopMedia", new IMAGE_BRUSH("icon_stop_40x", Icon40x40))
79 Вызывает Set("MediaPlateEditor.StopMedia.Small", new IMAGE_BRUSH("icon_stop_40x", Icon20x20))
82 Вызывает Set("MediaPlayerEditor.Scrubber", FSliderStyle() .SetNormalBarImage(FSlateColorBrush(FColor::White)) .SetDisabledBarImage(FSlateColorBrush(FLinearColor::Gray)) .SetNormalThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetHoveredThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetDisabledThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetBarThickness(2.0f) )
91 Вызывает Set("MediaPlateEditor.ViewportFont", DEFAULT_FONT("Regular", 18))
93 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-458054"></a>

## FMediaPlateEditorStyle::~FMediaPlateEditorStyle

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorStyle.cpp, строка 96 · function

```
FMediaPlateEditorStyle::~FMediaPlateEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-458055"></a>

## FMediaPlateEditorStyle::FMediaPlateEditorStyle

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorStyle.h, строка 14 · prototype

```
FMediaPlateEditorStyle::FMediaPlateEditorStyle()
```

[Разбор связанной реализации](symbols-0459.md#sym-458053)

Комментарий исходника

```
Default constructor.
```

<a id="sym-458056"></a>

## FMediaPlateEditorStyle::~FMediaPlateEditorStyle

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorStyle.h, строка 17 · prototype

```
FMediaPlateEditorStyle::~FMediaPlateEditorStyle()
```

[Разбор связанной реализации](symbols-0459.md#sym-458054)

Комментарий исходника

```
Destructor.
```

<a id="sym-458057"></a>

## FMediaPlateEditorStyle::Get

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateEditorStyle.h, строка 19 · function

```
TSharedRef<FMediaPlateEditorStyle> FMediaPlateEditorStyle::Get()
```

AST · строки 19–26

```
21 Если (!Singleton.IsValid())
23   Записывает в Singleton значение MakeShareable(new FMediaPlateEditorStyle)
25 Возвращает Singleton.ToSharedRef()
```

<a id="sym-458058"></a>

## FMediaPlateResourceCustomization::MakeInstance

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FMediaPlateResourceCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FMediaPlateResourceCustomization>()
```

<a id="sym-458059"></a>

## FMediaPlateResourceCustomization::CustomizeHeader

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 23 · function

```
void FMediaPlateResourceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 23–145

```
25 Объявляет — const TAttribute<EVisibility> MediaSourceFileVisibility(this, &FMediaPlateResourceCustomization::GetFileSelectorVisibility);
26 Объявляет — const TAttribute<EVisibility> MediaSourceAssetVisibility(this, &FMediaPlateResourceCustomization::GetAssetSelectorVisibility);
27 Объявляет — const TAttribute<EVisibility> MediaSourcePlaylistVisibility(this, &FMediaPlateResourceCustomization::GetPlaylistSelectorVisibility);
28 Объявляет — const TAttribute<EVisibility> MultipleValuesVisibility(this, &FMediaPlateResourceCustomization::GetMultipleValuesVisibility);
30 Записывает в MediaPlateResourcePropertyHandle значение InStructPropertyHandle
31 Записывает в ResourceTypePropertyHandle значение MediaPlateResourcePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaPlateResource, Type))
32 Записывает в ExternalMediaPathPropertyHandle значение MediaPlateResourcePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaPlateResource, ExternalMediaPath))
33 Записывает в MediaAssetPropertyHandle значение MediaPlateResourcePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaPlateResource, MediaAsset))
34 Записывает в SourcePlaylistPropertyHandle значение MediaPlateResourcePropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMediaPlateResource, SourcePlaylist))
36 Объявляет — void* StructRawData;
38 Объявляет — const FPropertyAccess::Result AccessResult = MediaPlateResourcePropertyHandle->GetValueData(StructRawData);
40 Объявляет — TSharedPtr<SWidget> ValueWidgetContent;
42 Если (AccessResult == FPropertyAccess::Success || AccessResult == FPropertyAccess::MultipleValues)
44   Записывает в ValueWidgetContent значение SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .MinHeight(22) .MaxHeight(22) [ SNew(SSegmentedControl<TOptional<EMediaPlateResourceType>>) .Value(this, &FMediaPlateResourceCustomization::GetAssetType) .OnValueChanged(this, &FMediaPlateResourceCustomization::OnAssetTypeChanged) + SSegmentedControl<TOptional<EMediaPlateResourceType>>::Slot(EMediaPlateResourceType::External) .Text(LOCTEXT("File", "File")) .ToolTip(LOCTEXT("File_ToolTip", "Select this if you want to use a file path to a media file on disk.")) + SSegmentedControl<TOptional<EMediaPlateResourceType>>::Slot(EMediaPlateResourceType::Asset) .Text(LOCTEXT("Asset", "Asset")) .ToolTip(LOCTEXT("Asset_ToolTip", "Select this if you want to use a Media Source asset.")) + SSegmentedControl<TOptional<EMediaPlateResourceType>>::Slot(EMediaPlateResourceType::Playlist) .Text(LOCTEXT("Playlist", "Playlist")) .ToolTip(LOCTEXT("Playlist_ToolTip", "Select this if you want to use a Media Playlist asset.")) ] + SVerticalBox::Slot() [ SNew(SBox) .Visibility(MediaSourceAssetVisibility) .HAlign(HAlign_Fill) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaSource::StaticClass()) .AllowCreate(true) .PropertyHandle(MediaAssetPropertyHandle) ] ] + SVerticalBox::Slot() [ SNew(SBox) .Visibility(MediaSourceFileVisibility) .HAlign(HAlign_Fill) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory(this, &FMediaPlateResourceCustomization::GetMediaBrowseDirectory) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &FMediaPlateResourceCustomization::GetMediaPath) .FileTypeFilter(TEXT("All files (*.*)|*.*")) .OnPathPicked(this, &FMediaPlateResourceCustomization::OnMediaPathPicked) ] ] + SVerticalBox::Slot() [ SNew(SBox) .Visibility(MediaSourcePlaylistVisibility) .HAlign(HAlign_Fill) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaPlaylist::StaticClass()) .AllowCreate(true) .PropertyHandle(SourcePlaylistPropertyHandle) ] ] + SVerticalBox::Slot() [ SNew(SBox) .Visibility(MultipleValuesVisibility) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0, 4) [ SNew(STextBlock) .Text(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("MultipleValues_ToolTip", "Multiple Values can't be displayed.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
128 Иначе
130   Записывает в ValueWidgetContent значение SNew(STextBlock) .Text(LOCTEXT("AccessError", "Error accessing property")) .ToolTipText(LOCTEXT("AccessError_ToolTip", "Error occurred while accessing Media Player Resource property.")) .Font(IDetailLayoutBuilder::GetDetailFont())
137 Операция — InHeaderRow.NameContent() [ MediaPlateResourcePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ ValueWidgetContent.ToSharedRef() ]
```

<a id="sym-458060"></a>

## FMediaPlateResourceCustomization::CustomizeChildren

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 147 · function

```
void FMediaPlateResourceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-458061"></a>

## FMediaPlateResourceCustomization::GetAssetType

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 151 · function

```
TOptional<EMediaPlateResourceType> FMediaPlateResourceCustomization::GetAssetType() const
```

AST · строки 151–163

```
153 Если (ResourceTypePropertyHandle)
155   Операция — using UnderlyingType = std::underlying_type_t<EMediaPlateResourceType>;
156   Объявляет — UnderlyingType ResourceType;
157   Если (ResourceTypePropertyHandle->GetValue(ResourceType) == FPropertyAccess::Success)
159     Возвращает static_cast<EMediaPlateResourceType>(ResourceType)
162 Возвращает TOptional<EMediaPlateResourceType>()
```

<a id="sym-458062"></a>

## FMediaPlateResourceCustomization::OnAssetTypeChanged

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 165 · function

```
void FMediaPlateResourceCustomization::OnAssetTypeChanged(TOptional<EMediaPlateResourceType> InMediaSourceType)
```

AST · строки 165–172

```
167 Если (ResourceTypePropertyHandle && InMediaSourceType.IsSet())
169   Операция — using UnderType = std::underlying_type_t<EMediaPlateResourceType>;
170   Вызывает ResourceTypePropertyHandle->SetValue(*reinterpret_cast<UnderType*>(&InMediaSourceType))
```

<a id="sym-458063"></a>

## FMediaPlateResourceCustomization::GetMediaPath

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 174 · function

```
FString FMediaPlateResourceCustomization::GetMediaPath() const
```

AST · строки 174–190

```
176 Если (ExternalMediaPathPropertyHandle)
178   Объявляет — FString Path;
179   Объявляет — const FPropertyAccess::Result AccessResult = ExternalMediaPathPropertyHandle->GetValue(Path);
180   Если (AccessResult == FPropertyAccess::Success)
182     Возвращает Path
184   Если (AccessResult == FPropertyAccess::MultipleValues)
186     Возвращает TEXT("(Multiple values)")
189 Возвращает FString()
```

<a id="sym-458064"></a>

## UE::MediaPlateResourceCustomization::Private::GetPossibleBasePaths

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 197 · function

```
const TArray<FString> & UE::MediaPlateResourceCustomization::Private::GetPossibleBasePaths()
```

Границы Ctags · строки 197–205

```
199 Объявляет — static const TArray<FString> PossibleBasePaths { FPaths::ProjectContentDir(), FPaths::ProjectDir() };
204 Возвращает PossibleBasePaths
```

<a id="sym-458065"></a>

## UE::MediaPlateResourceCustomization::Private::EnsureStartWithDotSlash

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 207 · function

```
FString UE::MediaPlateResourceCustomization::Private::EnsureStartWithDotSlash(const FString & InPath)
```

AST · строки 207–215

```
210 Если (!InPath.StartsWith(TEXT("./")) && !InPath.StartsWith(TEXT("{")))
212   Возвращает FPaths::Combine(TEXT("."), InPath)
214 Возвращает InPath
```

<a id="sym-458066"></a>

## UE::MediaPlateResourceCustomization::Private::TryConvertAbsoluteToRelative

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 218 · function

```
bool UE::MediaPlateResourceCustomization::Private::TryConvertAbsoluteToRelative(FString & InAbsolutePath)
```

AST · строки 218–232

```
220 Объявляет — FString ConvertedPath = InAbsolutePath;
222 Перебор — for (const FString& BasePath : GetPossibleBasePaths())
224   Объявляет — const FString FullBasePath = FPaths::ConvertRelativePathToFull(BasePath);
225   Если (FPaths::IsUnderDirectory(ConvertedPath, FullBasePath) && FPaths::MakePathRelativeTo(ConvertedPath, *FullBasePath))
227     Записывает в InAbsolutePath значение EnsureStartWithDotSlash(ConvertedPath)
228     Возвращает true
231 Возвращает false
```

<a id="sym-458067"></a>

## UE::MediaPlateResourceCustomization::Private::SanitizePickedPath

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 241 · function

```
FString UE::MediaPlateResourceCustomization::Private::SanitizePickedPath(const FString & InPickedPath)
```

AST · строки 241–281

```
243 Если (InPickedPath.IsEmpty())
245   Возвращает InPickedPath
248 Объявляет — FString NormalizedPath = InPickedPath.TrimStartAndEnd().Replace(TEXT("\""), TEXT(""));
249 Вызывает FPaths::NormalizeDirectoryName(NormalizedPath)
251 Если (FPaths::IsRelative(NormalizedPath))
254   Объявляет — FString FullMediaPath = FPaths::ConvertRelativePathToFull(NormalizedPath);
255   Если (FPaths::FileExists(FullMediaPath))
258     Вызывает TryConvertAbsoluteToRelative(FullMediaPath)
259     Возвращает FullMediaPath
263   Перебор — for (const FString& BasePath : GetPossibleBasePaths())
265     Объявляет — const FString FullBasePath = FPaths::ConvertRelativePathToFull(BasePath);
266     Объявляет — FString CombinedMediaPath = FPaths::Combine(FullBasePath, NormalizedPath);
268     Если (FPaths::FileExists(CombinedMediaPath) && FPaths::MakePathRelativeTo(CombinedMediaPath, *FullBasePath))
270       Возвращает EnsureStartWithDotSlash(CombinedMediaPath)
275   Возвращает EnsureStartWithDotSlash(NormalizedPath)
279 Вызывает TryConvertAbsoluteToRelative(NormalizedPath)
280 Возвращает NormalizedPath
```

<a id="sym-458068"></a>

## FMediaPlateResourceCustomization::GetMediaBrowseDirectory

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 284 · function

```
FString FMediaPlateResourceCustomization::GetMediaBrowseDirectory() const
```

AST · строки 284–311

```
286 Объявляет — const FString MediaPath = GetMediaPath();
287 Если (!MediaPath.IsEmpty())
289   Объявляет — const FString MediaDirectory = FPaths::GetPath(MediaPath);
291   Если (FPaths::DirectoryExists(MediaDirectory))
293     Возвращает MediaDirectory
296   Если (FPaths::IsRelative(MediaDirectory))
298     Перебор — for (const FString& BasePath : UE::MediaPlateResourceCustomization::Private::GetPossibleBasePaths())
300       Объявляет — FString ExpandedDirectory = FPaths::ConvertRelativePathToFull(FPaths::Combine(BasePath, MediaDirectory));
301       Если (FPaths::DirectoryExists(ExpandedDirectory))
303         Возвращает ExpandedDirectory
310 Возвращает FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)
```

<a id="sym-458069"></a>

## FMediaPlateResourceCustomization::OnMediaPathPicked

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 313 · function

```
void FMediaPlateResourceCustomization::OnMediaPathPicked(const FString & InPickedPath)
```

AST · строки 313–321

```
315 Если (ExternalMediaPathPropertyHandle)
317   Объявляет — const FString SanitizedMediaPath = UE::MediaPlateResourceCustomization::Private::SanitizePickedPath(InPickedPath);
318   Вызывает ExternalMediaPathPropertyHandle->SetValue(SanitizedMediaPath)
319   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InPickedPath))
```

<a id="sym-458070"></a>

## FMediaPlateResourceCustomization::GetAssetSelectorVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 323 · function

```
EVisibility FMediaPlateResourceCustomization::GetAssetSelectorVisibility() const
```

AST · строки 323–326

```
325 Возвращает GetAssetType() == EMediaPlateResourceType::Asset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-458071"></a>

## FMediaPlateResourceCustomization::GetFileSelectorVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 328 · function

```
EVisibility FMediaPlateResourceCustomization::GetFileSelectorVisibility() const
```

AST · строки 328–331

```
330 Возвращает GetAssetType() == EMediaPlateResourceType::External ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-458072"></a>

## FMediaPlateResourceCustomization::GetPlaylistSelectorVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 333 · function

```
EVisibility FMediaPlateResourceCustomization::GetPlaylistSelectorVisibility() const
```

AST · строки 333–336

```
335 Возвращает GetAssetType() == EMediaPlateResourceType::Playlist ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-458073"></a>

## FMediaPlateResourceCustomization::GetMultipleValuesVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.cpp, строка 338 · function

```
EVisibility FMediaPlateResourceCustomization::GetMultipleValuesVisibility() const
```

AST · строки 338–341

```
340 Возвращает GetAssetType().IsSet() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-458074"></a>

## FMediaPlateResourceCustomization::MakeInstance

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMediaPlateResourceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0459.md#sym-458058)

<a id="sym-458075"></a>

## FMediaPlateResourceCustomization::CustomizeHeader

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 18 · prototype

```
void FMediaPlateResourceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0459.md#sym-458059)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-458076"></a>

## FMediaPlateResourceCustomization::CustomizeChildren

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 22 · prototype

```
void FMediaPlateResourceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0459.md#sym-458060)

<a id="sym-458077"></a>

## FMediaPlateResourceCustomization::GetAssetType

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 28 · prototype

```
TOptional<EMediaPlateResourceType> FMediaPlateResourceCustomization::GetAssetType() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458061)

<a id="sym-458078"></a>

## FMediaPlateResourceCustomization::GetMediaPath

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 30 · prototype

```
FString FMediaPlateResourceCustomization::GetMediaPath() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458063)

<a id="sym-458079"></a>

## FMediaPlateResourceCustomization::GetMediaBrowseDirectory

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 31 · prototype

```
FString FMediaPlateResourceCustomization::GetMediaBrowseDirectory() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458068)

<a id="sym-458080"></a>

## FMediaPlateResourceCustomization::OnAssetTypeChanged

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 33 · prototype

```
void FMediaPlateResourceCustomization::OnAssetTypeChanged(TOptional<EMediaPlateResourceType> InResourceType)
```

[Разбор связанной реализации](symbols-0459.md#sym-458062)

<a id="sym-458081"></a>

## FMediaPlateResourceCustomization::OnMediaPathPicked

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 34 · prototype

```
void FMediaPlateResourceCustomization::OnMediaPathPicked(const FString & InPickedPath)
```

[Разбор связанной реализации](symbols-0459.md#sym-458069)

<a id="sym-458082"></a>

## FMediaPlateResourceCustomization::GetAssetSelectorVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 36 · prototype

```
EVisibility FMediaPlateResourceCustomization::GetAssetSelectorVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458070)

<a id="sym-458083"></a>

## FMediaPlateResourceCustomization::GetFileSelectorVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 37 · prototype

```
EVisibility FMediaPlateResourceCustomization::GetFileSelectorVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458071)

<a id="sym-458084"></a>

## FMediaPlateResourceCustomization::GetPlaylistSelectorVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 38 · prototype

```
EVisibility FMediaPlateResourceCustomization::GetPlaylistSelectorVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458072)

<a id="sym-458085"></a>

## FMediaPlateResourceCustomization::GetMultipleValuesVisibility

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateResourceCustomization.h, строка 39 · prototype

```
EVisibility FMediaPlateResourceCustomization::GetMultipleValuesVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458073)

<a id="sym-458086"></a>

## FMediaPlateSphereGenerator::SphericalToCartesian

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 34 · function

```
FVector3d FMediaPlateSphereGenerator::SphericalToCartesian(double r,double theta,double phi)
```

AST · строки 34–42

```
36 Объявляет — double Sphi = sin(phi);
37 Объявляет — double Cphi = cos(phi);
38 Объявляет — double Ctheta = cos(theta);
39 Объявляет — double Stheta = sin(theta);
41 Возвращает FVector3d(r * Ctheta * Sphi, r * Stheta * Sphi, r * Cphi)
```

<a id="sym-458087"></a>

## FMediaPlateSphereGenerator::GenerateVertices

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 44 · function

```
void FMediaPlateSphereGenerator::GenerateVertices()
```

AST · строки 44–92

```
46 Объявляет — auto SetVertex = [this](int32 VtxIdx, FVector3d Pos, FVector3f Normal ) { Vertices[VtxIdx] = Pos; Normals[VtxIdx] = Normal; NormalParentVertex[VtxIdx] = VtxIdx; };
54 Объявляет — int32 ThetaDivide = bIsClosed ? NumTheta : NumTheta -1;
55 Объявляет — const double Dphi = PhiRange / double(NumPhi - 1);
56 Объявляет — const double Dtheta = ThetaRange / double(ThetaDivide);
58 Объявляет — int32 p,t;
59 Объявляет — double Phi, Theta;
60 Объявляет — int32 VtxIdx = 0;
63 Объявляет — int32 pStart = 1;
64 Объявляет — int32 pEnd = NumPhi - 1;
65 Объявляет — double PhiStart = Dphi;
68 Если (bHasPoles == false)
70   Операция — pStart--
71   Операция — pEnd++
72   Записывает в PhiStart значение (FMathd::Pi - PhiRange) * 0.5
75 Цикл — for (p = pStart, Phi = PhiStart; p < pEnd; ++p, Phi += Dphi) // NB: this skips the poles.
77   Цикл — for (t = 0, Theta = 0; t < NumTheta; ++t, ++VtxIdx, Theta += Dtheta)
79     Объявляет — FVector3d Normal = SphericalToCartesian(1., Theta, Phi);
80     Вызывает SetVertex(VtxIdx, Normal * Radius, FVector3f(-Normal))
84 Если (bHasPoles)
87   Вызывает SetVertex(VtxIdx++, FVector3d::UnitZ() * Radius, -FVector3f::UnitZ())
89   Вызывает SetVertex(VtxIdx++, -FVector3d::UnitZ() * Radius, FVector3f::UnitZ())
```

<a id="sym-458088"></a>

## FMediaPlateSphereGenerator::GenerateVertices::__anon55bbbfda0102

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 48 · function

```
FMediaPlateSphereGenerator::GenerateVertices::__anon55bbbfda0102(int32 VtxIdx, FVector3d Pos, FVector3f Normal )
```

Лямбда AST · строки 48–52

```
46 Захват лямбды — [this]
49 Записывает в Vertices[VtxIdx] значение Pos
50 Записывает в Normals[VtxIdx] значение Normal
51 Записывает в NormalParentVertex[VtxIdx] значение VtxIdx
```

<a id="sym-458089"></a>

## FMediaPlateSphereGenerator::GenerateUVVertices

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 94 · function

```
void FMediaPlateSphereGenerator::GenerateUVVertices()
```

AST · строки 94–143

```
97 Объявляет — int32 ThetaDivide = bIsClosed ? NumTheta : NumTheta - 1;
98 Объявляет — const float DUVphi = 1.0f / float(NumPhi - 1);
99 Объявляет — const float DUVtheta = 1.0f / float(ThetaDivide);
101 Объявляет — int32 UVIdx = 0;
102 Объявляет — int32 p,t;
103 Объявляет — float UVPhi, UVTheta;
104 Объявляет — float UVPhiStart = DUVphi;
105 Объявляет — int32 pStart = 1;
106 Объявляет — int32 pEnd = NumPhi - 1;
109 Если (bHasPoles == false)
111   Записывает в UVPhiStart значение 0.0f
112   Операция — pStart--
113   Операция — pEnd++
116 Цикл — for ( p = pStart, UVPhi = UVPhiStart; p < pEnd; ++p, UVPhi += DUVphi)
118   Цикл — for (t = 0, UVTheta = 0; t < NumTheta; ++t, ++UVIdx, UVTheta += DUVtheta)
120     Записывает в UVs[UVIdx] значение FVector2f(UVTheta, UVPhi)
121     Записывает в UVParentVertex[UVIdx] значение (p - 1) * NumTheta + t
123   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, UVPhi)
124   Записывает в UVParentVertex[UVIdx] значение (p - 1) * NumTheta
125   Операция — ++UVIdx
128 Если (bHasPoles)
130   Объявляет — int32 NorthPoleVtxIdx = (NumPhi - 2) * NumTheta;
131   Цикл — for (t = 0, UVTheta = DUVtheta; t < NumTheta; ++t, ++UVIdx, UVTheta += DUVtheta)
133     Записывает в UVs[UVIdx] значение FVector2f(UVTheta, 0.0)
134     Записывает в UVParentVertex[UVIdx] значение NorthPoleVtxIdx
136   Объявляет — int32 SouthPoleVtxIdx = NorthPoleVtxIdx + 1;
137   Цикл — for (t = 0, UVTheta = DUVtheta; t < NumTheta; ++t, ++UVIdx, UVTheta += DUVtheta)
139     Записывает в UVs[UVIdx] значение FVector2f(UVTheta, 1.0)
140     Записывает в UVParentVertex[UVIdx] значение SouthPoleVtxIdx
```

<a id="sym-458090"></a>

## FMediaPlateSphereGenerator::OutputTriangle

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 146 · function

```
void FMediaPlateSphereGenerator::OutputTriangle(int TriIdx,int PolyIdx,CornerIndices Corners,CornerIndices UVCorners)
```

AST · строки 146–152

```
148 Вызывает SetTriangle(TriIdx, Corners.Z, Corners.Y, Corners.X)
149 Вызывает SetTrianglePolygon(TriIdx, PolyIdx)
150 Вызывает SetTriangleUVs(TriIdx, UVCorners.Z, UVCorners.Y, UVCorners.X)
151 Вызывает SetTriangleNormals(TriIdx, Corners.Z, Corners.Y, Corners.X)
```

<a id="sym-458091"></a>

## FMediaPlateSphereGenerator::OutputEquatorialTriangles

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 154 · function

```
void FMediaPlateSphereGenerator::OutputEquatorialTriangles()
```

AST · строки 154–206

```
156 Объявляет — int32 TriIdx = 0, PolyIdx = 0;
159 Объявляет — int32 Corners[4] = { 0, 1, NumTheta + 1, NumTheta};
160 Объявляет — int32 UVCorners[4] = { 0, 1, NumTheta + 2, NumTheta + 1};
161 Объявляет — int32 pStart = 1;
162 Объявляет — int32 pEnd = NumPhi - 2;
165 Если (bHasPoles == false)
167   Операция — pStart--
168   Операция — pEnd++
171 Цикл — for (int32 p = pStart; p < pEnd; ++p)
173   Цикл — for (int32 t = 0; t < NumTheta - 1; ++t)
176     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[0], Corners[1], Corners[2]}, {UVCorners[0], UVCorners[1], UVCorners[2]})
179     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[2], Corners[3], Corners[0]}, {UVCorners[2], UVCorners[3], UVCorners[0]})
182     Перебор — for (auto& i : Corners)
182       Операция — ++i
183     Перебор — for (auto& i : UVCorners)
183       Операция — ++i
184     Если (bPolygroupPerQuad)
186       Операция — PolyIdx++
190   Если (bIsClosed)
192     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[0], Corners[1] - NumTheta, Corners[2] - NumTheta}, {UVCorners[0] , UVCorners[1], UVCorners[2]})
195     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[2] - NumTheta, Corners[3], Corners[0]}, {UVCorners[2], UVCorners[3], UVCorners[0]})
199   Перебор — for (auto& i : Corners)
199     Операция — ++i
200   Перебор — for (auto& i : UVCorners)
200     Обновляет i операцией += с 2
201   Если (bPolygroupPerQuad)
203     Операция — PolyIdx++
```

<a id="sym-458092"></a>

## FMediaPlateSphereGenerator::OutputPolarTriangles

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 208 · function

```
void FMediaPlateSphereGenerator::OutputPolarTriangles()
```

AST · строки 208–252

```
210 Объявляет — const int32 NumEquatorialVtx = (NumPhi - 2) * NumTheta;
211 Объявляет — const int32 NumEquatorialUVVtx = (NumPhi - 2) * (NumTheta + 1);
212 Объявляет — const int32 NorthPoleVtxIdx = NumEquatorialVtx;
213 Объявляет — const int32 SouthPoleVtxIdx = NumEquatorialVtx + 1;
214 Объявляет — int32 PolyIdx = NumTheta * (NumPhi - 3);
216 Если (bIsClosed == false)
218   Обновляет PolyIdx операцией -= с (NumPhi - 3)
220 Объявляет — int32 TriIdx = PolyIdx * 2;
221 Если (bPolygroupPerQuad == false)
223   Записывает в PolyIdx значение 0
227 Объявляет — int32 NumTris = bIsClosed ? NumTheta : NumTheta - 1;
228 Цикл — for (int32 t = 0; t < NumTris; ++t)
230   Вызывает OutputTriangle(TriIdx++, PolyIdx, {t, NorthPoleVtxIdx, (t + 1) % NumTheta}, {t, NumEquatorialUVVtx + t, t + 1})
233   Если (bPolygroupPerQuad)
235     Операция — PolyIdx++
240 Объявляет — const int32 Offset = NumEquatorialVtx - NumTheta;
241 Объявляет — const int32 OffsetUV = NumEquatorialUVVtx - (NumTheta + 1);
242 Цикл — for (int32 t = 0; t < NumTris; ++t)
244   Вызывает OutputTriangle(TriIdx++, PolyIdx, {t + Offset, ((t + 1) % NumTheta) + Offset, SouthPoleVtxIdx}, {t + OffsetUV, t + 1 + OffsetUV , NumEquatorialUVVtx + NumTheta + t})
247   Если (bPolygroupPerQuad)
249     Операция — PolyIdx++
```

<a id="sym-458093"></a>

## FMediaPlateSphereGenerator::Generate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/MediaPlateSphereGenerator.h, строка 255 · function

```
FMediaPlateSphereGenerator & FMediaPlateSphereGenerator::Generate()
```

Границы Ctags · строки 255–293

```
258 Записывает в bIsClosed значение ThetaRange >= FMath::DegreesToRadians(359.9f)
259 Если (bIsClosed)
261   Записывает в ThetaRange значение FMathd::TwoPi
265 Записывает в bHasPoles значение PhiRange >= FMath::DegreesToRadians(179.9f)
266 Если (bHasPoles)
268   Записывает в PhiRange значение FMathd::Pi
272 Записывает в NumPhi значение FMath::Max(NumPhi, 3)
273 Записывает в NumTheta значение FMath::Max(NumTheta, 3)
274 Объявляет — int32 NumVertices = (NumPhi - 2) * NumTheta + 2;
275 Объявляет — int32 NumUVs = (NumPhi - 2) * (NumTheta + 1) + (2 * NumTheta);
276 Объявляет — int32 NumTris = (NumPhi - 2) * (bIsClosed ? NumTheta : (NumTheta - 1)) * 2;
277 Если (bHasPoles == false)
279   Записывает в NumVertices значение NumPhi * NumTheta
280   Записывает в NumUVs значение NumPhi * (NumTheta + 1)
281   Записывает в NumTris значение (NumPhi - 1) * (bIsClosed ? NumTheta : (NumTheta - 1)) * 2
283 Вызывает SetBufferSizes(NumVertices, NumTris, NumUVs, NumVertices)
285 Вызывает GenerateVertices()
286 Вызывает GenerateUVVertices()
287 Вызывает OutputEquatorialTriangles()
288 Если (bHasPoles)
290   Вызывает OutputPolarTriangles()
292 Возвращает *this
```

<a id="sym-458094"></a>

## FMediaPlateTrackEditor::GetAnimatedPropertyTypes

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 28 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMediaPlateTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 28–31

```
30 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromObjectType(UMediaTexture::StaticClass()) })
```

<a id="sym-458095"></a>

## FMediaPlateTrackEditor::FMediaPlateTrackEditor

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 36 · function

```
FMediaPlateTrackEditor::FMediaPlateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 36–42

```
37 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
39 Записывает в OnActorAddedToSequencerHandle значение InSequencer->OnActorAddedToSequencer().AddRaw(this, &FMediaPlateTrackEditor::HandleActorAdded)
40 Вызывает FMediaTrackEditor::OnBuildOutlinerEditWidget.AddRaw(this, &FMediaPlateTrackEditor::OnBuildOutlinerEditWidget)
```

<a id="sym-458096"></a>

## FMediaPlateTrackEditor::~FMediaPlateTrackEditor

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 44 · function

```
FMediaPlateTrackEditor::~FMediaPlateTrackEditor()
```

Передаёт управление FMediaTrackEditor::OnBuildOutlinerEditWidget.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает FMediaTrackEditor::OnBuildOutlinerEditWidget.RemoveAll(this)
```

<a id="sym-458097"></a>

## FMediaPlateTrackEditor::GetDisplayName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 49 · function

```
FText FMediaPlateTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlateTrackEditor_DisplayName", "Media Plate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("MediaPlateTrackEditor_DisplayName", "Media Plate")
```

<a id="sym-458098"></a>

## FMediaPlateTrackEditor::BuildObjectBindingContextMenu

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 54 · function

```
void FMediaPlateTrackEditor::BuildObjectBindingContextMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 54–69

```
56 Если ((ObjectClass != nullptr) && (ObjectClass->IsChildOf(AMediaPlate::StaticClass())))
58   Вызывает MenuBuilder.BeginSection("Media Plate", LOCTEXT("MediaPlate", "Media Plate"))
60   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Import", "Import"), LOCTEXT("ImportTooltip", "Import tracks from the Media Plate object."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FMediaPlateTrackEditor::ImportObjectBinding, ObjectBindings)))
67   Вызывает MenuBuilder.EndSection()
```

<a id="sym-458099"></a>

## FMediaPlateTrackEditor::BuildObjectBindingTrackMenu

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 71 · function

```
void FMediaPlateTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 71–87

```
74 Если (ObjectClass != nullptr)
76   Если (ObjectClass->IsChildOf(AMediaPlate::StaticClass()))
78     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTrack", "Media"), LOCTEXT("AddAttachedTooltip", "Adds a media track attached to the object.\nOnly one track per binding is supported. Add Media Sections instead."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryExecute, ObjectBindings), FCanExecuteAction::CreateRaw(this, &FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryCanExecute, ObjectBindings)))
```

<a id="sym-458100"></a>

## FMediaPlateTrackEditor::SupportsType

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 89 · function

```
bool FMediaPlateTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-458101"></a>

## FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryCanExecute

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 94 · function

```
bool FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryCanExecute(TArray<FGuid> InObjectBindingID)
```

AST · строки 94–120

```
96 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
97 Объявляет — const UMovieSceneSequence* Sequence = SequencerPtr ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
98 Объявляет — const UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
100 Если (!MovieScene)
102   Возвращает false
106 Перебор — for (const FGuid& ObjectBindingID : InObjectBindingID)
108   Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBindingID))
110     Перебор — for (const UMovieSceneTrack* Track : Binding->GetTracks())
112       Если (Track && Track->IsA<UMovieSceneMediaTrack>())
114         Возвращает false
119 Возвращает true
```

<a id="sym-458102"></a>

## FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryExecute

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 122 · function

```
void FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryExecute(TArray<FGuid> InObjectBindingIDs)
```

AST · строки 122–156

```
124 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
126 Если (FocusedMovieScene == nullptr)
128   Завершает вызов без значения
131 Если (FocusedMovieScene->IsReadOnly())
133   Завершает вызов без значения
136 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddMediaTrack_Transaction", "Add Media Track"));
137 Вызывает FocusedMovieScene->Modify()
140 Перебор — for (FGuid InObjectBindingID : InObjectBindingIDs)
142   Если (InObjectBindingID.IsValid())
145     Если (UMovieSceneMediaTrack* NewObjectTrack = FocusedMovieScene->AddTrack<UMovieSceneMediaTrack>(InObjectBindingID))
147       Вызывает NewObjectTrack->SetDisplayName(LOCTEXT("MediaTrackName", "Media"))
149       Если (GetSequencer().IsValid())
151         Вызывает GetSequencer()->OnAddTrack(NewObjectTrack, InObjectBindingID)
```

<a id="sym-458103"></a>

## FMediaPlateTrackEditor::HandleActorAdded

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 158 · function

```
void FMediaPlateTrackEditor::HandleActorAdded(AActor * Actor,FGuid TargetObjectGuid)
```

AST · строки 158–172

```
160 Если (Actor)
162   Если (FEngineAnalytics::IsAvailable() && Actor->GetClass() == AMediaPlate::StaticClass())
164     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MediaPlate.AddMediaPlateActorToSequencer"))
167   Если (UMediaPlateComponent* MediaPlateComponent = Actor->FindComponentByClass<UMediaPlateComponent>())
169     Вызывает AddTrackForComponent(MediaPlateComponent, TargetObjectGuid)
```

<a id="sym-458104"></a>

## FMediaPlateTrackEditor::AddTrackForComponent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 174 · function

```
void FMediaPlateTrackEditor::AddTrackForComponent(UMediaPlateComponent * Component,FGuid TargetObjectGuid)
```

AST · строки 174–258

```
176 Объявляет — FMovieSceneObjectBindingID TargetObjectBindingID = UE::MovieScene::FRelativeObjectBindingID(TargetObjectGuid);
180 Объявляет — UObject* Object = Component->GetOwner();
181 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
182 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
185 Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieSceneMediaTrack::StaticClass());
186 Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
187 Если (Track != nullptr)
189   Объявляет — UMovieSceneMediaTrack* MediaTrack = Cast<UMovieSceneMediaTrack>(Track);
190   Вызывает MediaTrack->SetDisplayName(LOCTEXT("MediaTrackName", "Media"))
193   Объявляет — UMediaPlaylist* Playlist = Component->GetMediaPlaylist();
194   Если (Playlist != nullptr)
196     Цикл — for (int32 Index = 0; Index < Playlist->Num(); ++Index)
198       Объявляет — UMediaSource* MediaSource = Playlist->Get(Index);
199       Если (MediaSource != nullptr)
201         Объявляет — UMovieSceneSection* Section = MediaTrack->AddNewMediaSourceProxy( MediaSource, TargetObjectBindingID, Index, FFrameNumber(0));
203         Если (Section != nullptr)
206           Объявляет — UMovieSceneMediaSection* MediaSection = Cast<UMovieSceneMediaSection>(Section);
207           Если (MediaSection != nullptr)
209             Записывает в MediaSection->bHasMediaPlayerProxy значение true
218 Вызывает Component->Close()
221 Объявляет — auto AskForDisable = [](const FText& InMessage, FDialogResponseInfo& InResponseInfo) { // We are using the current transaction id to establish a context for our response info. const FGuid CurrentContextId = GUndo ? GUndo->GetContext().TransactionId : FGuid(); // See if we need to ask again or can reuse previous answer. if (!InResponseInfo.ContextId.IsValid() || InResponseInfo.ContextId != CurrentContextId || !InResponseInfo.bAll) { const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAll, InMessage); InResponseInfo.ContextId = CurrentContextId; InResponseInfo.bAll = Reply == EAppReturnType::YesAll || Reply == EAppReturnType::NoAll; InResponseInfo.bApply = Reply == EAppReturnType::Yes || Reply == EAppReturnType::YesAll; } return InResponseInfo.bApply; };
238 Если (Component->bAutoPlay)
241   Если (AskForDisable(LOCTEXT("Prompt_DisableAutoplay", "Would you like to disable autoplay on the MediaPlate actor (recommended)?"), LastAutoPlayDisableResponse))
243     Вызывает Component->Modify()
244     Записывает в Component->bAutoPlay значение false
249 Если (Component->bEnableAudio)
252   Если (AskForDisable(LOCTEXT("Prompt_DisableAudio", "Would you like to disable audio on the MediaPlate actor (recommended)?"), LastAudioDisableResponse))
254     Вызывает Component->Modify()
255     Вызывает Component->SetEnableAudio(false)
```

<a id="sym-458105"></a>

## FMediaPlateTrackEditor::AddTrackForComponent::__anond9bcf41d0102

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 222 · function

```
FMediaPlateTrackEditor::AddTrackForComponent::__anond9bcf41d0102(const FText& InMessage, FDialogResponseInfo& InResponseInfo)
```

Лямбда AST · строки 222–235

```
221 Захват лямбды — []
224 Объявляет — const FGuid CurrentContextId = GUndo ? GUndo->GetContext().TransactionId : FGuid();
227 Если (!InResponseInfo.ContextId.IsValid() || InResponseInfo.ContextId != CurrentContextId || !InResponseInfo.bAll)
229   Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAll, InMessage);
230   Записывает в InResponseInfo.ContextId значение CurrentContextId
231   Записывает в InResponseInfo.bAll значение Reply == EAppReturnType::YesAll || Reply == EAppReturnType::NoAll
232   Записывает в InResponseInfo.bApply значение Reply == EAppReturnType::Yes || Reply == EAppReturnType::YesAll
234 Возвращает InResponseInfo.bApply
```

<a id="sym-458106"></a>

## FMediaPlateTrackEditor::OnRelease

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 260 · function

```
void FMediaPlateTrackEditor::OnRelease()
```

AST · строки 260–271

```
262 Если (GetSequencer().IsValid())
264   Если (OnActorAddedToSequencerHandle.IsValid())
266     Вызывает GetSequencer()->OnActorAddedToSequencer().Remove(OnActorAddedToSequencerHandle)
270 Вызывает FMovieSceneTrackEditor::OnRelease()
```

<a id="sym-458107"></a>

## FMediaPlateTrackEditor::ImportObjectBinding

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 273 · function

```
void FMediaPlateTrackEditor::ImportObjectBinding(const TArray<FGuid> ObjectBindings)
```

AST · строки 273–291

```
276 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
277 Перебор — for (const FGuid ObjectBinding : ObjectBindings)
279   Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding) : nullptr;
280   Объявляет — AActor* Actor = Cast<AActor>(BoundObject);
281   Если (Actor != nullptr)
284     Если (UMediaPlateComponent* MediaPlateComponent = Actor->FindComponentByClass<UMediaPlateComponent>())
287       Вызывает AddTrackForComponent(MediaPlateComponent, ObjectBinding)
```

<a id="sym-458108"></a>

## FMediaPlateTrackEditor::OnBuildOutlinerEditWidget

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 293 · function

```
void FMediaPlateTrackEditor::OnBuildOutlinerEditWidget(FMenuBuilder & MenuBuilder)
```

AST · строки 293–335

```
296 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MediaPlate", "Media Plate"), LOCTEXT("MediaPlateTooltip", "Add media from a media plate."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { // Actor picker options. FSceneOutlinerInitializationOptions InitOptions; InitOptions.bShowHeaderRow = false; InitOptions.bShowSearchBox = true; InitOptions.bShowCreateNewFolder = false; InitOptions.bFocusSearchBoxWhenOpened = true; InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0)); InitOptions.Filters->AddFilterPredicate<FActorTreeItem>( FActorTreeItem::FFilterPredicate::CreateLambda([](const AActor* Actor) { return Actor && Actor->IsA<AMediaPlate>(); } )); TSharedPtr<ISequencer> SequencerPtr = GetSequencer(); const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; // Create actor picker. FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner"); TSharedRef<SBox> Picker = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked::CreateLambda([this](AActor* Actor) { AddMediaPlateToSequencer(Actor); })) ]; MenuBuilder.AddWidget(Picker, FText::GetEmpty(), true); }))
```

<a id="sym-458109"></a>

## FMediaPlateTrackEditor::OnBuildOutlinerEditWidget::__anond9bcf41d0202

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 300 · function

```
FMediaPlateTrackEditor::OnBuildOutlinerEditWidget::__anond9bcf41d0202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 300–334

```
299 Захват лямбды — [this]
302 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
303 Записывает в InitOptions.bShowHeaderRow значение false
304 Записывает в InitOptions.bShowSearchBox значение true
305 Записывает в InitOptions.bShowCreateNewFolder значение false
306 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
307 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
308 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>( FActorTreeItem::FFilterPredicate::CreateLambda([](const AActor* Actor) { return Actor && Actor->IsA<AMediaPlate>(); } ))
315 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
316 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
317 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
320 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
322 Объявляет — TSharedRef<SBox> Picker = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked::CreateLambda([this](AActor* Actor) { AddMediaPlateToSequencer(Actor); })) ];
333 Вызывает MenuBuilder.AddWidget(Picker, FText::GetEmpty(), true)
```

<a id="sym-458110"></a>

## FMediaPlateTrackEditor::OnBuildOutlinerEditWidget::__anond9bcf41d0202::__anond9bcf41d0302

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 310 · function

```
FMediaPlateTrackEditor::OnBuildOutlinerEditWidget::__anond9bcf41d0202::__anond9bcf41d0302(const AActor* Actor)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — []
311 Возвращает Actor && Actor->IsA<AMediaPlate>()
```

<a id="sym-458111"></a>

## FMediaPlateTrackEditor::OnBuildOutlinerEditWidget::__anond9bcf41d0202::__anond9bcf41d0402

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 328 · function

```
FMediaPlateTrackEditor::OnBuildOutlinerEditWidget::__anond9bcf41d0202::__anond9bcf41d0402(AActor* Actor)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [this]
329 Вызывает AddMediaPlateToSequencer(Actor)
```

<a id="sym-458112"></a>

## FMediaPlateTrackEditor::AddMediaPlateToSequencer

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.cpp, строка 337 · function

```
void FMediaPlateTrackEditor::AddMediaPlateToSequencer(AActor * Actor)
```

AST · строки 337–349

```
339 Если (Actor != nullptr)
341   Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
342   Если (SequencerPtr.IsValid())
344     Объявляет — TArray<TWeakObjectPtr<AActor>> ActorArray;
345     Вызывает ActorArray.Add(Actor)
346     Вызывает SequencerPtr->AddActors(ActorArray)
```

<a id="sym-458113"></a>

## FMediaPlateTrackEditor::CreateTrackEditor

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 28 · function

```
TSharedRef<ISequencerTrackEditor> FMediaPlateTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FMediaPlateTrackEditor>(OwningSequencer)
```

<a id="sym-458114"></a>

## FMediaPlateTrackEditor::GetAnimatedPropertyTypes

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 38 · prototype

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMediaPlateTrackEditor::GetAnimatedPropertyTypes()
```

[Разбор связанной реализации](symbols-0459.md#sym-458094)

Комментарий исходника

```
Get the list of all property types that this track editor animates.

@return List of animated properties.
```

<a id="sym-458115"></a>

## FMediaPlateTrackEditor::FMediaPlateTrackEditor

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 47 · prototype

```
FMediaPlateTrackEditor::FMediaPlateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0459.md#sym-458095)

Комментарий исходника

```
Create and initialize a new instance.

@param InSequencer The sequencer object that owns this track editor.
```

<a id="sym-458116"></a>

## FMediaPlateTrackEditor::~FMediaPlateTrackEditor

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 50 · prototype

```
FMediaPlateTrackEditor::~FMediaPlateTrackEditor()
```

[Разбор связанной реализации](symbols-0459.md#sym-458096)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-458117"></a>

## FMediaPlateTrackEditor::GetDisplayName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 55 · prototype

```
FText FMediaPlateTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458097)

Комментарий исходника

```
~ FMovieSceneTrackEditor interface
```

<a id="sym-458118"></a>

## FMediaPlateTrackEditor::BuildObjectBindingContextMenu

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 56 · prototype

```
void FMediaPlateTrackEditor::BuildObjectBindingContextMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0459.md#sym-458098)

<a id="sym-458119"></a>

## FMediaPlateTrackEditor::BuildObjectBindingTrackMenu

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 57 · prototype

```
void FMediaPlateTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0459.md#sym-458099)

<a id="sym-458120"></a>

## FMediaPlateTrackEditor::SupportsType

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 58 · prototype

```
bool FMediaPlateTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458100)

<a id="sym-458121"></a>

## FMediaPlateTrackEditor::OnRelease

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 60 · prototype

```
void FMediaPlateTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-0459.md#sym-458106)

Комментарий исходника

```
~ ISequencerTrackEditor interface
```

<a id="sym-458122"></a>

## FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryCanExecute

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 66 · prototype

```
bool FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryCanExecute(TArray<FGuid> InObjectBindingID)
```

[Разбор связанной реализации](symbols-0459.md#sym-458101)

Комментарий исходника

```
Callback for enabling the action to add a media track to an object binding.
```

<a id="sym-458123"></a>

## FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryExecute

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 70 · prototype

```
void FMediaPlateTrackEditor::HandleAddMediaTrackToObjectBindingMenuEntryExecute(TArray<FGuid> InObjectBindingID)
```

[Разбор связанной реализации](symbols-0459.md#sym-458102)

Комментарий исходника

```
Callback for adding a media track to an object binding.
```

<a id="sym-458124"></a>

## FMediaPlateTrackEditor::HandleActorAdded

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 74 · prototype

```
void FMediaPlateTrackEditor::HandleActorAdded(AActor * Actor,FGuid TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0459.md#sym-458103)

Комментарий исходника

```
Callback when an actor is added.
```

<a id="sym-458125"></a>

## FMediaPlateTrackEditor::AddTrackForComponent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 78 · prototype

```
void FMediaPlateTrackEditor::AddTrackForComponent(UMediaPlateComponent * Component,FGuid TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0459.md#sym-458104)

Комментарий исходника

```
Adds a track for this component.
```

<a id="sym-458126"></a>

## FMediaPlateTrackEditor::ImportObjectBinding

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 83 · prototype

```
void FMediaPlateTrackEditor::ImportObjectBinding(const TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-0459.md#sym-458107)

Комментарий исходника

```
Adds tracks from an object binding.
```

<a id="sym-458127"></a>

## FMediaPlateTrackEditor::OnBuildOutlinerEditWidget

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 90 · prototype

```
void FMediaPlateTrackEditor::OnBuildOutlinerEditWidget(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458108)

Комментарий исходника

```
Adds media plates to the MediaTrackEditor widget.

@param MenuBuilder		Menu to add to.
```

<a id="sym-458128"></a>

## FMediaPlateTrackEditor::AddMediaPlateToSequencer

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Sequencer/MediaPlateTrackEditor.h, строка 97 · prototype

```
void FMediaPlateTrackEditor::AddMediaPlateToSequencer(AActor * Actor)
```

[Разбор связанной реализации](symbols-0459.md#sym-458112)

Комментарий исходника

```
Adds a media plate to a Sequencer track.

@param Actor			Media plate actor to add.
```

<a id="sym-458129"></a>

## FMediaPlateEditorToolkit::FMediaPlateEditorToolkit

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 41 · function

```
FMediaPlateEditorToolkit::FMediaPlateEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 41–45

```
42 Инициализирует — : MediaPlate(nullptr) , Style(InStyle)
44 Пустое тело функции.
```

<a id="sym-458130"></a>

## FMediaPlateEditorToolkit::~FMediaPlateEditorToolkit

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 47 · function

```
FMediaPlateEditorToolkit::~FMediaPlateEditorToolkit()
```

AST · строки 47–61

```
49 Вызывает FReimportManager::Instance()->OnPreReimport().RemoveAll(this)
50 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
52 Если (GEngine)
54   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
57 Если (GEditor)
59   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-458131"></a>

## FMediaPlateEditorToolkit::Initialize

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 66 · function

```
void FMediaPlateEditorToolkit::Initialize(UMediaPlateComponent * InMediaPlate,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 66–158

```
68 Записывает в MediaPlate значение InMediaPlate
70 Если (MediaPlate == nullptr)
72   Завершает вызов без значения
76 Вызывает MediaPlate->SetFlags(RF_Transactional)
78 Если (GEditor)
80   Вызывает GEditor->RegisterForUndo(this)
83 Вызывает BindCommands()
86 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("Standalone_MediaPlateEditor_v1.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.7f) ->Split ( // viewer FTabManager::NewStack() ->AddTab(MediaPlateEditorToolkit::ViewerTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.6f) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.4f) ->Split ( // Media details tab. FTabManager::NewStack() ->AddTab(MediaPlateEditorToolkit::MediaDetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.2f) ) ->Split ( // Details tab. FTabManager::NewStack() ->AddTab(MediaPlateEditorToolkit::DetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.8f) ) ) ) ->Split ( // Details tab. FTabManager::NewStack() ->AddTab(MediaPlateEditorToolkit::PlaylistTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.3f) ) );
134 Вызывает FAssetEditorToolkit::InitAssetEditor( InMode, InToolkitHost, MediaPlateEditorToolkit::AppIdentifier, Layout, true, true, InMediaPlate )
144 Вызывает ExtendToolBar()
145 Вызывает RegenerateMenusAndToolbars()
148 Объявляет — FMediaPlateEditorModule* EditorModule = FModuleManager::LoadModulePtr<FMediaPlateEditorModule>("MediaPlateEditor");
149 Если (EditorModule != nullptr)
151   Вызывает EditorModule->MediaPlateStartedPlayback(MediaPlate)
154 Если (GEngine)
156   Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &FMediaPlateEditorToolkit::OnActorDeleted)
```

<a id="sym-458132"></a>

## FMediaPlateEditorToolkit::ToggleChannelMask

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 163 · function

```
void FMediaPlateEditorToolkit::ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannelToToggle)
```

AST · строки 163–182

```
165 Если (!Viewer.IsValid())
167   Завершает вызов без значения
170 Объявляет — using namespace MediaPlayerEditor::MediaImage;
172 Объявляет — const ETextureChannelMask CurrentMask = Viewer->GetChannelMask();
174 Если (EnumHasAllFlags(CurrentMask, InChannelToToggle))
176   Вызывает Viewer->SetChannelMask(CurrentMask & ~InChannelToToggle)
178 Иначе
180   Вызывает Viewer->SetChannelMask(CurrentMask | InChannelToToggle)
```

<a id="sym-458133"></a>

## FMediaPlateEditorToolkit::GetDocumentationLink

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 184 · function

```
FString FMediaPlateEditorToolkit::GetDocumentationLink() const
```

AST · строки 184–187

```
186 Возвращает FString(TEXT("WorkingWithMedia/IntegratingMedia/MediaFramework"))
```

<a id="sym-458134"></a>

## FMediaPlateEditorToolkit::OnClose

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 189 · function

```
void FMediaPlateEditorToolkit::OnClose()
```

Передаёт управление HandleMediaPlateEvent с аргументами EMediaPlateEventState::Close. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает HandleMediaPlateEvent(EMediaPlateEventState::Close)
```

<a id="sym-458135"></a>

## FMediaPlateEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 194 · function

```
void FMediaPlateEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 194–224

```
196 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MediaPlateEditor", "Media Plate Editor"))
197 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
199 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
202 Вызывает InTabManager->RegisterTabSpawner(MediaPlateEditorToolkit::DetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaPlateEditorToolkit::HandleTabManagerSpawnTab, MediaPlateEditorToolkit::DetailsTabId)) .SetDisplayName(LOCTEXT("DetailsTabName", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
208 Вызывает InTabManager->RegisterTabSpawner(MediaPlateEditorToolkit::MediaDetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaPlateEditorToolkit::HandleTabManagerSpawnTab, MediaPlateEditorToolkit::MediaDetailsTabId)) .SetDisplayName(LOCTEXT("MediaDetailsTabName", "Media Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
214 Вызывает InTabManager->RegisterTabSpawner(MediaPlateEditorToolkit::PlaylistTabId, FOnSpawnTab::CreateSP(this, &FMediaPlateEditorToolkit::HandleTabManagerSpawnTab, MediaPlateEditorToolkit::PlaylistTabId)) .SetDisplayName(LOCTEXT("PlaylistTabName", "Playlist")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
220 Вызывает InTabManager->RegisterTabSpawner(MediaPlateEditorToolkit::ViewerTabId, FOnSpawnTab::CreateSP(this, &FMediaPlateEditorToolkit::HandleTabManagerSpawnTab, MediaPlateEditorToolkit::ViewerTabId)) .SetDisplayName(LOCTEXT("PlayerTabName", "Player")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlateEditor.Tabs.Player"))
```

<a id="sym-458136"></a>

## FMediaPlateEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 226 · function

```
void FMediaPlateEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 226–234

```
228 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
230 Вызывает InTabManager->UnregisterTabSpawner(MediaPlateEditorToolkit::ViewerTabId)
231 Вызывает InTabManager->UnregisterTabSpawner(MediaPlateEditorToolkit::PlaylistTabId)
232 Вызывает InTabManager->UnregisterTabSpawner(MediaPlateEditorToolkit::MediaDetailsTabId)
233 Вызывает InTabManager->UnregisterTabSpawner(MediaPlateEditorToolkit::DetailsTabId)
```

<a id="sym-458137"></a>

## FMediaPlateEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 239 · function

```
FText FMediaPlateEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Media Plate Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("AppLabel", "Media Plate Editor")
```

<a id="sym-458138"></a>

## FMediaPlateEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 244 · function

```
FName FMediaPlateEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MediaPlateEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FName("MediaPlateEditor")
```

<a id="sym-458139"></a>

## FMediaPlateEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 249 · function

```
FLinearColor FMediaPlateEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-458140"></a>

## FMediaPlateEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 254 · function

```
FString FMediaPlateEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 254–257

```
256 Возвращает LOCTEXT("WorldCentricTabPrefix", "MediaPlate ").ToString()
```

<a id="sym-458141"></a>

## FMediaPlateEditorToolkit::AddReferencedObjects

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 262 · function

```
void FMediaPlateEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами MediaPlate. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает Collector.AddReferencedObject(MediaPlate)
```

<a id="sym-458142"></a>

## FMediaPlateEditorToolkit::PostUndo

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 270 · function

```
void FMediaPlateEditorToolkit::PostUndo(bool bSuccess)
```

AST · строки 270–273

```
271 Пустое тело функции.
```

<a id="sym-458143"></a>

## FMediaPlateEditorToolkit::PostRedo

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 275 · function

```
void FMediaPlateEditorToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает PostUndo(bSuccess)
```

<a id="sym-458144"></a>

## FMediaPlateEditorToolkit::BindCommands

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 283 · function

```
void FMediaPlateEditorToolkit::BindCommands()
```

AST · строки 283–404

```
285 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::GetExternal();
287 Вызывает ToolkitCommands->MapAction( Commands.CloseMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Close ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Close ) )
293 Вызывает ToolkitCommands->MapAction( Commands.ForwardMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Forward ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Forward ) )
299 Вызывает ToolkitCommands->MapAction( Commands.NextMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Next ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Next ) )
305 Вызывает ToolkitCommands->MapAction( Commands.OpenMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Open ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Open ) )
311 Вызывает ToolkitCommands->MapAction( Commands.PauseMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Pause ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Pause ) )
317 Вызывает ToolkitCommands->MapAction( Commands.PlayMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Play ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Play ) )
323 Вызывает ToolkitCommands->MapAction( Commands.PlayReverseMedia, FExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::PlayReverse), FCanExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::PlayReverse) )
329 Вызывает ToolkitCommands->MapAction( Commands.PreviousMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Previous ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Previous ) )
335 Вызывает ToolkitCommands->MapAction( Commands.ReverseMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Reverse ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Reverse ) )
341 Вызывает ToolkitCommands->MapAction( Commands.RewindMedia, FExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::Rewind), FCanExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::Rewind) )
347 Вызывает ToolkitCommands->MapAction( Commands.JumpToEndMedia, FExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::JumpToEnd), FCanExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::JumpToEnd) )
353 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayPauseMedia, FExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayPauseEvent ), FCanExecuteAction::CreateSP( this, &FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayPauseEvent ) )
359 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayReversePauseMedia, FExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayReversePauseEvent), FCanExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayReversePauseEvent) )
365 Вызывает ToolkitCommands->MapAction( Commands.StepForwardMedia, FExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::StepForward), FCanExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::StepForward) )
371 Вызывает ToolkitCommands->MapAction( Commands.StepBackwardMedia, FExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::HandleMediaPlateEvent, EMediaPlateEventState::StepBackward), FCanExecuteAction::CreateSP(this, &FMediaPlateEditorToolkit::CanHandleMediaPlateEvent, EMediaPlateEventState::StepBackward) )
377 Вызывает ToolkitCommands->MapAction( Commands.ToggledRedTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red); }) )
384 Вызывает ToolkitCommands->MapAction( Commands.ToggledGreenTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green); }) )
391 Вызывает ToolkitCommands->MapAction( Commands.ToggledBlueTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue); }) )
398 Вызывает ToolkitCommands->MapAction( Commands.ToggledAlphaTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha); }) )
```

<a id="sym-458145"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0102

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 379 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0102
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [this]
379 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red)
```

<a id="sym-458146"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0202

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 380 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0202
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [this]
380 Возвращает Viewer.IsValid()
```

<a id="sym-458147"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0302

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 381 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0302
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — [this]
381 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red)
```

<a id="sym-458148"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0402

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 386 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0402
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this]
386 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green)
```

<a id="sym-458149"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0502

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 387 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0502
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — [this]
387 Возвращает Viewer.IsValid()
```

<a id="sym-458150"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0602

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 388 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0602
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [this]
388 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green)
```

<a id="sym-458151"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0702

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 393 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0702
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — [this]
393 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue)
```

<a id="sym-458152"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0802

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 394 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0802
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [this]
394 Возвращает Viewer.IsValid()
```

<a id="sym-458153"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0902

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 395 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0902
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — [this]
395 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue)
```

<a id="sym-458154"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0a02

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 400 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0a02
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [this]
400 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha)
```

<a id="sym-458155"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0b02

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 401 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0b02
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — [this]
401 Возвращает Viewer.IsValid()
```

<a id="sym-458156"></a>

## FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0c02

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 402 · function

```
FMediaPlateEditorToolkit::BindCommands::__anon3c62761c0c02
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [this]
402 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha)
```

<a id="sym-458157"></a>

## FMediaPlateEditorToolkit::ExtendToolBar

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 407 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMediaPlateEditorToolkit::ExtendToolBar()
```

AST · строки 407–433

```
409 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
411 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda( [this](FToolBarBuilder& ToolbarBuilder) { using namespace MediaPlayerEditor::MediaImage; ToolbarBuilder.BeginSection("TextureControls"); { ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Red, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Green, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Blue, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Alpha, ToolkitCommands)); } ToolbarBuilder.EndSection(); } ) )
432 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-458158"></a>

## FMediaPlateEditorToolkit::ExtendToolBar::__anon3c62761c0d02

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 417 · function

```
FMediaPlateEditorToolkit::ExtendToolBar::__anon3c62761c0d02(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 417–428

```
416 Захват лямбды — [this]
418 Объявляет — using namespace MediaPlayerEditor::MediaImage;
420 Вызывает ToolbarBuilder.BeginSection("TextureControls")
422 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Red, ToolkitCommands))
423 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Green, ToolkitCommands))
424 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Blue, ToolkitCommands))
425 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Alpha, ToolkitCommands))
427 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-458159"></a>

## FMediaPlateEditorToolkit::GetForwardRate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 436 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION float FMediaPlateEditorToolkit::GetForwardRate() const
```

AST · строки 436–447

```
438 Объявляет — TObjectPtr<UMediaPlayer> MediaPlayer = MediaPlate->GetMediaPlayer();
439 Объявляет — float Rate = MediaPlayer->GetRate();
441 Если (Rate < 1.0f)
443   Записывает в Rate значение 1.0f
446 Возвращает 2.0f * Rate
```

<a id="sym-458160"></a>

## FMediaPlateEditorToolkit::GetReverseRate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 449 · function

```
float FMediaPlateEditorToolkit::GetReverseRate() const
```

AST · строки 449–460

```
451 Объявляет — TObjectPtr<UMediaPlayer> MediaPlayer = MediaPlate->GetMediaPlayer();
452 Объявляет — float Rate = MediaPlayer->GetRate();
454 Если (Rate > -1.0f)
456   Возвращает -1.0f
459 Возвращает 2.0f * Rate
```

<a id="sym-458161"></a>

## FMediaPlateEditorToolkit::CanHandleMediaPlateEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 465 · function

```
bool FMediaPlateEditorToolkit::CanHandleMediaPlateEvent(EMediaPlateEventState InState)
```

AST · строки 465–483

```
467 Если (MediaPlate)
469   Выбор ветви — switch (InState)
471     Ветка EMediaPlateEventState::Next
472       Возвращает (MediaPlate->GetMediaPlaylist() != nullptr) && (MediaPlate->GetMediaPlaylist()->Num() > 1)
474     Ветка EMediaPlateEventState::Previous
475       Возвращает (MediaPlate->GetMediaPlaylist() != nullptr) && (MediaPlate->GetMediaPlaylist()->Num() > 1) && (MediaPlate->PlaylistIndex > 0)
478     Ветка default
479       Возвращает FMediaPlateCustomization::IsMediaPlateEventAllowedForPlayer(InState, MediaPlate->GetMediaPlayer())
482 Возвращает false
```

<a id="sym-458162"></a>

## FMediaPlateEditorToolkit::HandleMediaPlateEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 485 · function

```
void FMediaPlateEditorToolkit::HandleMediaPlateEvent(EMediaPlateEventState InState)
```

AST · строки 485–489

```
487 Объявляет — const TArray<TWeakObjectPtr<UMediaPlateComponent>, TInlineAllocator<1>> MediaPlates = {MediaPlate};
488 Вызывает FMediaPlateCustomization::HandleMediaPlateEvent(MediaPlates, InState)
```

<a id="sym-458163"></a>

## FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayPauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 491 · function

```
bool FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayPauseEvent()
```

AST · строки 491–509

```
493 Если (UMediaPlayer* MediaPlayer = MediaPlate->GetMediaPlayer())
495   Если (MediaPlayer->IsReady())
497     Если (MediaPlayer->IsPlaying() && MediaPlayer->GetRate() > 0)
499       Возвращает CanHandleMediaPlateEvent(EMediaPlateEventState::Pause)
501     Иначе
503       Возвращает CanHandleMediaPlateEvent(EMediaPlateEventState::Play)
508 Возвращает false
```

<a id="sym-458164"></a>

## FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayPauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 511 · function

```
void FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayPauseEvent()
```

AST · строки 511–527

```
513 Если (UMediaPlayer* MediaPlayer = MediaPlate->GetMediaPlayer())
515   Если (MediaPlayer->IsReady())
517     Если (MediaPlayer->IsPlaying() && MediaPlayer->GetRate() > 0)
519       Вызывает HandleMediaPlateEvent(EMediaPlateEventState::Pause)
521     Иначе
523       Вызывает HandleMediaPlateEvent(EMediaPlateEventState::Play)
```

<a id="sym-458165"></a>

## FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayReversePauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 529 · function

```
bool FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayReversePauseEvent()
```

AST · строки 529–547

```
531 Если (UMediaPlayer* MediaPlayer = MediaPlate->GetMediaPlayer())
533   Если (MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true))
535     Если (MediaPlayer->IsPlaying() && MediaPlayer->GetRate() < 0)
537       Возвращает CanHandleMediaPlateEvent(EMediaPlateEventState::Pause)
539     Иначе
541       Возвращает CanHandleMediaPlateEvent(EMediaPlateEventState::PlayReverse)
546 Возвращает false
```

<a id="sym-458166"></a>

## FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayReversePauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 549 · function

```
void FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayReversePauseEvent()
```

AST · строки 549–565

```
551 Если (UMediaPlayer* MediaPlayer = MediaPlate->GetMediaPlayer())
553   Если (MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true))
555     Если (MediaPlayer->IsPlaying() && MediaPlayer->GetRate() < 0)
557       Вызывает HandleMediaPlateEvent(EMediaPlateEventState::Pause)
559     Иначе
561       Вызывает HandleMediaPlateEvent(EMediaPlateEventState::PlayReverse)
```

<a id="sym-458167"></a>

## FMediaPlateEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 567 · function

```
TSharedRef<SDockTab> FMediaPlateEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 567–599

```
569 Объявляет — UMediaPlayer* MediaPlayer = MediaPlate->GetMediaPlayer();
570 Объявляет — UMediaTexture* MediaTexture = MediaPlate->GetMediaTexture();
571 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
573 Если (TabIdentifier == MediaPlateEditorToolkit::DetailsTabId)
575   Записывает в TabWidget значение SNew(SMediaPlateEditorDetails, *MediaPlate, Style)
577 Иначе
577   Если (TabIdentifier == MediaPlateEditorToolkit::MediaDetailsTabId)
579     Записывает в TabWidget значение SNew(SMediaPlateEditorMediaDetails, *MediaPlate)
581   Иначе
581     Если (TabIdentifier == MediaPlateEditorToolkit::PlaylistTabId)
583       Записывает в TabWidget значение SNew(SMediaPlateEditorPlaylist, *MediaPlate, Style)
585     Иначе
585       Если (TabIdentifier == MediaPlateEditorToolkit::ViewerTabId)
587         Если (MediaPlayer != nullptr)
589           Записывает в TabWidget значение SAssignNew(Viewer, SMediaPlayerEditorViewer, *MediaPlayer, MediaTexture, Style, false) .Commands(ToolkitCommands)
594 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-458168"></a>

## FMediaPlateEditorToolkit::OnActorDeleted

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 601 · function

```
void FMediaPlateEditorToolkit::OnActorDeleted(AActor * Actor)
```

AST · строки 601–608

```
604 Если (MediaPlate && MediaPlate->GetOwner() == Actor)
606   Вызывает CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
```

<a id="sym-458169"></a>

## FMediaPlateEditorToolkit::IsChannelMasked

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.cpp, строка 610 · function

```
bool FMediaPlateEditorToolkit::IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel) const
```

AST · строки 610–618

```
612 Если (Viewer.IsValid())
614   Возвращает EnumHasAllFlags(Viewer->GetChannelMask(), InChannel)
617 Возвращает true
```

<a id="sym-458170"></a>

## FMediaPlateEditorToolkit::FMediaPlateEditorToolkit

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 31 · prototype

```
FMediaPlateEditorToolkit::FMediaPlateEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458129)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-458171"></a>

## FMediaPlateEditorToolkit::~FMediaPlateEditorToolkit

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 34 · prototype

```
FMediaPlateEditorToolkit::~FMediaPlateEditorToolkit()
```

[Разбор связанной реализации](symbols-0459.md#sym-458130)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-458172"></a>

## FMediaPlateEditorToolkit::Initialize

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 42 · prototype

```
void FMediaPlateEditorToolkit::Initialize(UMediaPlateComponent * InMediaPlate,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0459.md#sym-458131)

Комментарий исходника

```
Initializes the editor tool kit.

@param InMediaPlate The media plate asset to edit.
@param InMode The mode to create the toolkit in.
@param InToolkitHost The toolkit host.
```

<a id="sym-458173"></a>

## FMediaPlateEditorToolkit::IsChannelMasked

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 47 · prototype

```
bool FMediaPlateEditorToolkit::IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458169)

Комментарий исходника

```
Returns true if all the given channel mask is enabled.
```

<a id="sym-458174"></a>

## FMediaPlateEditorToolkit::ToggleChannelMask

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 52 · prototype

```
void FMediaPlateEditorToolkit::ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannelToToggle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458132)

Комментарий исходника

```
Toggles the given mask in the channel mask.
```

<a id="sym-458175"></a>

## FMediaPlateEditorToolkit::GetDocumentationLink

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 55 · prototype

```
FString FMediaPlateEditorToolkit::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458133)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-458176"></a>

## FMediaPlateEditorToolkit::OnClose

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 56 · prototype

```
void FMediaPlateEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0459.md#sym-458134)

<a id="sym-458177"></a>

## FMediaPlateEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 57 · prototype

```
void FMediaPlateEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458135)

<a id="sym-458178"></a>

## FMediaPlateEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 58 · prototype

```
void FMediaPlateEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458136)

<a id="sym-458179"></a>

## FMediaPlateEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 61 · prototype

```
FText FMediaPlateEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458137)

Комментарий исходника

```
~ IToolkit interface
```

<a id="sym-458180"></a>

## FMediaPlateEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 62 · prototype

```
FName FMediaPlateEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458138)

<a id="sym-458181"></a>

## FMediaPlateEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 63 · prototype

```
FLinearColor FMediaPlateEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458139)

<a id="sym-458182"></a>

## FMediaPlateEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 64 · prototype

```
FString FMediaPlateEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458140)

<a id="sym-458183"></a>

## FMediaPlateEditorToolkit::AddReferencedObjects

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 67 · prototype

```
void FMediaPlateEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0459.md#sym-458141)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-458184"></a>

## FMediaPlateEditorToolkit::GetReferencerName

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 68 · function

```
FString FMediaPlateEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaPlateEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("FMediaPlateEditorToolkit")
```

<a id="sym-458185"></a>

## FMediaPlateEditorToolkit::PostUndo

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 76 · prototype

```
void FMediaPlateEditorToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0459.md#sym-458142)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-458186"></a>

## FMediaPlateEditorToolkit::PostRedo

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 77 · prototype

```
void FMediaPlateEditorToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0459.md#sym-458143)

<a id="sym-458187"></a>

## FMediaPlateEditorToolkit::BindCommands

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 80 · prototype

```
void FMediaPlateEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0459.md#sym-458144)

Комментарий исходника

```
Binds the UI commands to delegates.
```

<a id="sym-458188"></a>

## FMediaPlateEditorToolkit::ExtendToolBar

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 83 · prototype

```
void FMediaPlateEditorToolkit::ExtendToolBar()
```

Комментарий исходника

```
Builds the toolbar widget for the media player editor.
```

<a id="sym-458189"></a>

## FMediaPlateEditorToolkit::GetForwardRate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 90 · prototype

```
float FMediaPlateEditorToolkit::GetForwardRate() const
```

Комментарий исходника

```
Gets the playback rate for fast forward.

@return Forward playback rate.
```

<a id="sym-458190"></a>

## FMediaPlateEditorToolkit::GetReverseRate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 97 · prototype

```
float FMediaPlateEditorToolkit::GetReverseRate() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458160)

Комментарий исходника

```
Gets the playback rate for reverse.

@return Reverse playback rate.
```

<a id="sym-458191"></a>

## FMediaPlateEditorToolkit::CanHandleMediaPlateEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 110 · prototype

```
bool FMediaPlateEditorToolkit::CanHandleMediaPlateEvent(EMediaPlateEventState InState)
```

[Разбор связанной реализации](symbols-0459.md#sym-458161)

Комментарий исходника

```
Callback to validate playback button events.
```

<a id="sym-458192"></a>

## FMediaPlateEditorToolkit::HandleMediaPlateEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 113 · prototype

```
void FMediaPlateEditorToolkit::HandleMediaPlateEvent(EMediaPlateEventState InState)
```

[Разбор связанной реализации](symbols-0459.md#sym-458162)

Комментарий исходника

```
Callback to handle playback button events.
```

<a id="sym-458193"></a>

## FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayPauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 116 · prototype

```
bool FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayPauseEvent()
```

[Разбор связанной реализации](symbols-0459.md#sym-458163)

Комментарий исходника

```
Callback specifically to validate the toggle between play and pause.
```

<a id="sym-458194"></a>

## FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayPauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 119 · prototype

```
void FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayPauseEvent()
```

[Разбор связанной реализации](symbols-0459.md#sym-458164)

Комментарий исходника

```
Callback specifically for toggle play/pause which then triggers a play or pause event.
```

<a id="sym-458195"></a>

## FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayReversePauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 122 · prototype

```
bool FMediaPlateEditorToolkit::CanHandleMediaPlateTogglePlayReversePauseEvent()
```

[Разбор связанной реализации](symbols-0459.md#sym-458165)

Комментарий исходника

```
Callback specifically to validate the toggle between reverse play and pause.
```

<a id="sym-458196"></a>

## FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayReversePauseEvent

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 125 · prototype

```
void FMediaPlateEditorToolkit::HandleMediaPlateTogglePlayReversePauseEvent()
```

[Разбор связанной реализации](symbols-0459.md#sym-458166)

Комментарий исходника

```
Callback specifically for toggle play/pause which then triggers a reverse play or pause event.
```

<a id="sym-458197"></a>

## FMediaPlateEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 128 · prototype

```
TSharedRef<SDockTab> FMediaPlateEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-0459.md#sym-458167)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-458198"></a>

## FMediaPlateEditorToolkit::OnActorDeleted

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Toolkits/MediaPlateEditorToolkit.h, строка 130 · prototype

```
void FMediaPlateEditorToolkit::OnActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0459.md#sym-458168)

<a id="sym-458199"></a>

## SMediaPlateEditorDetails::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorDetails.cpp, строка 14 · function

```
void SMediaPlateEditorDetails::Construct(const FArguments & InArgs,UMediaPlateComponent & InMediaPlate,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 14–37

```
16 Записывает в MediaPlate значение &InMediaPlate
19 Объявляет — FDetailsViewArgs DetailsViewArgs;
21 Записывает в DetailsViewArgs.bAllowSearch значение true
22 Записывает в DetailsViewArgs.bHideSelectionTip значение true
23 Записывает в DetailsViewArgs.bLockable значение false
24 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
25 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
26 Записывает в DetailsViewArgs.bShowOptions значение true
27 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
30 Объявляет — TSharedPtr<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
31 Вызывает DetailsView->SetObject(MediaPlate)
33 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-458200"></a>

## SMediaPlateEditorDetails::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorDetails.h, строка 20 · function

```
SMediaPlateEditorDetails::SLATE_BEGIN_ARGS(SMediaPlateEditorDetails)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-458201"></a>

## SMediaPlateEditorDetails::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorDetails.h, строка 32 · prototype

```
void SMediaPlateEditorDetails::Construct(const FArguments & InArgs,UMediaPlateComponent & InMediaPlate,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458199)

Комментарий исходника

```
Construct this widget.

@param InArgs		The declaration data for this widget.
@param InMediaPlate	The MediaPlate to show the details for.
@param InStyleSet	The style set to use.
```

<a id="sym-458202"></a>

## SMediaPlateEditorMaterial::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.cpp, строка 24 · function

```
void SMediaPlateEditorMaterial::Construct(const FArguments & InArgs,const TSharedRef<FMaterialItemView> & InMaterialItemView,UActorComponent * InCurrentComponent)
```

AST · строки 24–67

```
26 Объявляет — TSharedRef<SVerticalBox> ResultWidget = SNew(SVerticalBox);
29 Если (InCurrentComponent != nullptr)
31   Записывает в MediaPlate значение InCurrentComponent->GetOwner<AMediaPlate>()
32   Если (MediaPlate != nullptr)
35     Операция — ResultWidget->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("BrowseMaterial", "Browse To Material")) .ToolTipText(LOCTEXT("BrowsetMaterialTooltip", "Browse to the material asset in the Content Browser.")) .OnClicked(this, &SMediaPlateEditorMaterial::OnBrowseMaterial) ]
46     Операция — ResultWidget->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &SMediaPlateEditorMaterial::OnGetMaterials) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("SelectMaterialButton", "Select Media Plate Material")) .ToolTipText(LOCTEXT("SelectMaterialTooltip", "Select a material to use from the recommended Media Plate materials.")) ] ]
63 Операция — ChildSlot [ ResultWidget ]
```

<a id="sym-458203"></a>

## SMediaPlateEditorMaterial::OnBrowseMaterial

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.cpp, строка 69 · function

```
FReply SMediaPlateEditorMaterial::OnBrowseMaterial() const
```

AST · строки 69–91

```
71 Если (MediaPlate != nullptr)
73   Объявляет — UMaterialInterface* Material = MediaPlate->GetCurrentMaterial();
74   Если (Material != nullptr)
76     Объявляет — UMaterial* BaseMaterial = Material->GetMaterial();
77     Если (BaseMaterial != nullptr)
79       Объявляет — TArray<UObject*> ObjectsToSync;
80       Вызывает ObjectsToSync.Add(BaseMaterial)
82       Если (GEditor)
84         Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
90 Возвращает FReply::Handled()
```

<a id="sym-458204"></a>

## SMediaPlateEditorMaterial::OnGetMaterials

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.cpp, строка 93 · function

```
TSharedRef<SWidget> SMediaPlateEditorMaterial::OnGetMaterials()
```

AST · строки 93–127

```
95 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
98 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
100 Объявляет — TArray<FName> AssetPaths;
102 Если (FMediaPlateEditorModule* EditorModule = FModuleManager::LoadModulePtr<FMediaPlateEditorModule>("MediaPlateEditor"))
104   Вызывает EditorModule->OnGetMediaPlateMaterialAssetPaths().Broadcast(AssetPaths)
108 Вызывает AssetPaths.AddUnique(FName("/MediaPlate"))
110 Объявляет — TArray<FAssetData> Assets;
111 Вызывает AssetRegistry.GetAssetsByPaths(AssetPaths, Assets, /*bRecursive*/ true)
114 Вызывает Algo::Sort(Assets, [](const FAssetData& InAssetA, const FAssetData& InAssetB) { return InAssetA.AssetName.LexicalLess(InAssetB.AssetName); })
117 Перебор — for (const FAssetData& AssetData : Assets)
119   Если (AssetData.IsInstanceOf(UMaterial::StaticClass()))
121     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateSP(this, &SMediaPlateEditorMaterial::OnSelectMaterial, AssetData));
122     Вызывает MenuBuilder.AddMenuEntry(FText::FromName(AssetData.AssetName), FText(), FSlateIcon(), Action)
126 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-458205"></a>

## SMediaPlateEditorMaterial::OnGetMaterials::__anonf90bb1960102

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.cpp, строка 115 · function

```
SMediaPlateEditorMaterial::OnGetMaterials::__anonf90bb1960102(const FAssetData& InAssetA, const FAssetData& InAssetB)
```

Лямбда AST · строки 115–115

```
114 Захват лямбды — []
115 Возвращает InAssetA.AssetName.LexicalLess(InAssetB.AssetName)
```

<a id="sym-458206"></a>

## SMediaPlateEditorMaterial::OnSelectMaterial

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.cpp, строка 129 · function

```
void SMediaPlateEditorMaterial::OnSelectMaterial(FAssetData AssetData) const
```

AST · строки 129–144

```
131 Если (MediaPlate != nullptr)
133   Объявляет — UObject* AssetObject = AssetData.GetAsset();
134   Если (AssetObject != nullptr)
136     Объявляет — UMaterial* Material = Cast<UMaterial>(AssetObject);
137     Если (Material != nullptr)
139       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectMaterialTransaction", "Media Plate Select Material"));
140       Вызывает MediaPlate->ApplyMaterial(Material)
```

<a id="sym-458207"></a>

## SMediaPlateEditorMaterial::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.h, строка 17 · function

```
SMediaPlateEditorMaterial::SLATE_BEGIN_ARGS(SMediaPlateEditorMaterial)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-458208"></a>

## SMediaPlateEditorMaterial::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.h, строка 29 · prototype

```
void SMediaPlateEditorMaterial::Construct(const FArguments & InArgs,const TSharedRef<FMaterialItemView> & InMaterialItemView,UActorComponent * InCurrentComponent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458202)

Комментарий исходника

```
Construct this widget.

@param InArgs				The declaration data for this widget.
@param InMaterialItemView	Material view.
@param InCurrentComponent	component that is using the material.
```

<a id="sym-458209"></a>

## SMediaPlateEditorMaterial::OnBrowseMaterial

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.h, строка 35 · prototype

```
FReply SMediaPlateEditorMaterial::OnBrowseMaterial() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458203)

Комментарий исходника

```
Callback for when we browse a material.
```

<a id="sym-458210"></a>

## SMediaPlateEditorMaterial::OnGetMaterials

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.h, строка 40 · prototype

```
TSharedRef<SWidget> SMediaPlateEditorMaterial::OnGetMaterials()
```

[Разбор связанной реализации](symbols-0459.md#sym-458204)

Комментарий исходника

```
Callback to get a list of media plate materials.
```

<a id="sym-458211"></a>

## SMediaPlateEditorMaterial::OnSelectMaterial

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMaterial.h, строка 45 · prototype

```
void SMediaPlateEditorMaterial::OnSelectMaterial(FAssetData AssetData) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458206)

Комментарий исходника

```
Callback for when we select a material.
```

<a id="sym-458212"></a>

## SMediaPlateEditorMediaDetails::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.cpp, строка 15 · function

```
void SMediaPlateEditorMediaDetails::Construct(const FArguments & InArgs,UMediaPlateComponent & InMediaPlate)
```

AST · строки 15–21

```
18 Записывает в MediaPlate значение &InMediaPlate
20 Вызывает SMediaPlayerEditorMediaDetails::Construct(SMediaPlayerEditorMediaDetails::FArguments(), nullptr, nullptr, TEXT("SmallText"))
```

<a id="sym-458213"></a>

## SMediaPlateEditorMediaDetails::GetMediaPlayer

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.cpp, строка 23 · function

```
UMediaPlayer * SMediaPlateEditorMediaDetails::GetMediaPlayer() const
```

AST · строки 23–30

```
25 Если (UMediaPlateComponent* MediaPlateComponent = MediaPlate.Get())
27   Возвращает MediaPlateComponent->GetMediaPlayer()
29 Возвращает nullptr
```

<a id="sym-458214"></a>

## SMediaPlateEditorMediaDetails::GetMediaTexture

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.cpp, строка 32 · function

```
UMediaTexture * SMediaPlateEditorMediaDetails::GetMediaTexture() const
```

AST · строки 32–39

```
34 Если (UMediaPlateComponent* MediaPlateComponent = MediaPlate.Get())
36   Возвращает MediaPlateComponent->GetMediaTexture()
38 Возвращает nullptr
```

<a id="sym-458215"></a>

## SMediaPlateEditorMediaDetails::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.h, строка 21 · function

```
SMediaPlateEditorMediaDetails::SLATE_BEGIN_ARGS(SMediaPlateEditorMediaDetails)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-458216"></a>

## SMediaPlateEditorMediaDetails::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.h, строка 32 · prototype

```
void SMediaPlateEditorMediaDetails::Construct(const FArguments & InArgs,UMediaPlateComponent & InMediaPlate)
```

[Разбор связанной реализации](symbols-0459.md#sym-458212)

Комментарий исходника

```
Construct this widget.

@param InArgs		The declaration data for this widget.
@param InMediaPlate	The MediaPlate to show the details for.
```

<a id="sym-458217"></a>

## SMediaPlateEditorMediaDetails::GetMediaPlayer

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.h, строка 36 · prototype

```
UMediaPlayer * SMediaPlateEditorMediaDetails::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458213)

Комментарий исходника

```
~ Begin SMediaPlayerEditorMediaDetails
```

<a id="sym-458218"></a>

## SMediaPlateEditorMediaDetails::GetMediaTexture

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorMediaDetails.h, строка 37 · prototype

```
UMediaTexture * SMediaPlateEditorMediaDetails::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458214)

<a id="sym-458219"></a>

## SMediaPlateEditorPlaylist::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorPlaylist.cpp, строка 9 · function

```
void SMediaPlateEditorPlaylist::Construct(const FArguments & InArgs,UMediaPlateComponent & InMediaPlate,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 9–14

```
11 Записывает в MediaPlate значение &InMediaPlate
13 Вызывает SMediaPlaylistEditorTracks::Construct(SMediaPlaylistEditorTracks::FArguments(), MediaPlate->GetMediaPlaylist(), InStyle)
```

<a id="sym-458220"></a>

## SMediaPlateEditorPlaylist::Tick

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorPlaylist.cpp, строка 16 · function

```
void SMediaPlateEditorPlaylist::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 16–32

```
19 Вызывает SMediaPlaylistEditorTracks::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
21 Если (MediaPlate != nullptr)
24   Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
25   Если (MediaPlaylist != MediaPlate->GetMediaPlaylist())
28     Записывает в MediaPlaylistPtr значение MediaPlate->GetMediaPlaylist()
29     Вызывает RefreshPlaylist()
```

<a id="sym-458221"></a>

## SMediaPlateEditorPlaylist::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorPlaylist.h, строка 17 · function

```
SMediaPlateEditorPlaylist::SLATE_BEGIN_ARGS(SMediaPlateEditorPlaylist)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-458222"></a>

## SMediaPlateEditorPlaylist::Construct

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorPlaylist.h, строка 29 · prototype

```
void SMediaPlateEditorPlaylist::Construct(const FArguments & InArgs,UMediaPlateComponent & InMediaPlate,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458219)

Комментарий исходника

```
Construct this widget.

@param InArgs		The declaration data for this widget.
@param InMediaPlate	The MediaPlate to show the details for.
@param InStyleSet	The style set to use.
```

<a id="sym-458223"></a>

## SMediaPlateEditorPlaylist::Tick

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Private/Widgets/SMediaPlateEditorPlaylist.h, строка 32 · prototype

```
void SMediaPlateEditorPlaylist::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458220)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-458224"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaPlateEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for this module.
```

<a id="sym-458225"></a>

## FMediaPlateEditorModule::StartupModule

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 29 · prototype

```
void FMediaPlateEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0459.md#sym-458031)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-458226"></a>

## FMediaPlateEditorModule::ShutdownModule

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 30 · prototype

```
void FMediaPlateEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0459.md#sym-458033)

<a id="sym-458227"></a>

## FMediaPlateEditorModule::Tick

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 33 · prototype

```
void FMediaPlateEditorModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458034)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-458228"></a>

## FMediaPlateEditorModule::GetStatId

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 34 · function

```
TStatId FMediaPlateEditorModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMediaPlateEditorModule, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMediaPlateEditorModule, STATGROUP_Tickables)
```

<a id="sym-458229"></a>

## FMediaPlateEditorModule::MediaPlateStartedPlayback

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 39 · prototype

```
void FMediaPlateEditorModule::MediaPlateStartedPlayback(TObjectPtr<UMediaPlateComponent> MediaPlate)
```

[Разбор связанной реализации](symbols-0459.md#sym-458035)

Комментарий исходника

```
Call this when a media plate starts playing so we can track it.
```

<a id="sym-458230"></a>

## FMediaPlateEditorModule::RemoveMediaSourceFromDragDropCache

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 49 · prototype

```
bool FMediaPlateEditorModule::RemoveMediaSourceFromDragDropCache(UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0459.md#sym-458036)

Комментарий исходника

```
Call this if you want to check if your media source is a drag and drop media source.
If it is, then this will remove it from this module
and you can then change the outer (as it will be transient.)

@param MediaSource	Media source to check.
@return				True if it is a drag and drop media source.
```

<a id="sym-458231"></a>

## FMediaPlateEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 55 · prototype

```
FMediaPlateEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGetMediaPlateMaterialAssetPaths,TArray<FName> &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGetMediaPlateMaterialAssetPaths,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-458232"></a>

## FMediaPlateEditorModule::OnGetMediaPlateMaterialAssetPaths

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 56 · prototype

```
FOnGetMediaPlateMaterialAssetPaths & FMediaPlateEditorModule::OnGetMediaPlateMaterialAssetPaths()
```

[Разбор связанной реализации](symbols-0459.md#sym-458037)

<a id="sym-458233"></a>

## FMediaPlateEditorModule::GetMediaCategoryRegisteredInfo

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 89 · prototype

```
const FPlacementCategoryInfo * FMediaPlateEditorModule::GetMediaCategoryRegisteredInfo() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458038)

Комментарий исходника

```
Gathers the Info on the Media Plate Place Actors Category.
```

<a id="sym-458234"></a>

## FMediaPlateEditorModule::RegisterPlacementModeItems

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 94 · prototype

```
void FMediaPlateEditorModule::RegisterPlacementModeItems()
```

[Разбор связанной реализации](symbols-0459.md#sym-458039)

Комментарий исходника

```
Register items to show up in the Place Actors panel.
```

<a id="sym-458235"></a>

## FMediaPlateEditorModule::RegisterSectionMappings

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 99 · prototype

```
void FMediaPlateEditorModule::RegisterSectionMappings()
```

[Разбор связанной реализации](symbols-0459.md#sym-458041)

Комментарий исходника

```
Register which categories belong to which section.
```

<a id="sym-458236"></a>

## FMediaPlateEditorModule::UnregisterPlacementModeItems

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 104 · prototype

```
void FMediaPlateEditorModule::UnregisterPlacementModeItems()
```

[Разбор связанной реализации](symbols-0459.md#sym-458042)

Комментарий исходника

```
Unregister items in Place Actors panel.
```

<a id="sym-458237"></a>

## FMediaPlateEditorModule::OnPostEngineInit

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 109 · prototype

```
void FMediaPlateEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0459.md#sym-458043)

Комментарий исходника

```
Called after the engine has initialized.
```

<a id="sym-458238"></a>

## FMediaPlateEditorModule::ExtractAssetDataFromFiles

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 117 · prototype

```
void FMediaPlateEditorModule::ExtractAssetDataFromFiles(const TArray<FString> & Files,TArray<FAssetData> & AssetDataArray)
```

[Разбор связанной реализации](symbols-0459.md#sym-458044)

Комментарий исходника

```
Extracts an asset for a file if it can.

@param Files				Files to get the asset from.
@param AssetDataArray	Will add the asset here if it gets one.
```

<a id="sym-458239"></a>

## FMediaPlateEditorModule::ForceRealTimeViewports

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 122 · prototype

```
void FMediaPlateEditorModule::ForceRealTimeViewports(const bool bEnable)
```

[Разбор связанной реализации](symbols-0459.md#sym-458045)

Комментарий исходника

```
Enables real time viewports so media plates can update in the editor.
```

<a id="sym-458240"></a>

## FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 127 · prototype

```
TSharedRef<FExtender> FMediaPlateEditorModule::ExtendLevelViewportContextMenuForMediaPlate(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0459.md#sym-458046)

Комментарий исходника

```
Handle adding the menu extender for the actors.
```

<a id="sym-458241"></a>

## FMediaPlateEditorModule::RegisterContextMenuExtender

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 132 · prototype

```
void FMediaPlateEditorModule::RegisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0459.md#sym-458049)

Комментарий исходника

```
Create all required callbacks for context menu's widget and button creation.
```

<a id="sym-458242"></a>

## FMediaPlateEditorModule::UnregisterContextMenuExtender

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 137 · prototype

```
void FMediaPlateEditorModule::UnregisterContextMenuExtender()
```

[Разбор связанной реализации](symbols-0459.md#sym-458050)

Комментарий исходника

```
Release context menu related resources such as handles.
```

<a id="sym-458243"></a>

## FMediaPlateEditorModule::OnLevelActorAdded

Plugins/Media/MediaPlate/Source/MediaPlateEditor/Public/MediaPlateEditorModule.h, строка 142 · prototype

```
void FMediaPlateEditorModule::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-0459.md#sym-458052)

Комментарий исходника

```
Called when an Actor has been added to a Level
```

<a id="sym-458244"></a>

## UE::MediaPlayerEditor::FViewportTileVisibilityProvider::SetDisplaySizePx

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Internal/Providers/ViewportTileVisibilityProvider.h, строка 31 · prototype

```
UE_API void UE::MediaPlayerEditor::FViewportTileVisibilityProvider::SetDisplaySizePx(FIntPoint InSizePx)
```

[Разбор связанной реализации](symbols-0459.md#sym-458432)

Комментарий исходника

```
Update the on-screen pixel size of the widget hosting this provider. Game-thread only.
```

<a id="sym-458245"></a>

## UE::MediaPlayerEditor::FViewportTileVisibilityProvider::GatherVisibleTiles

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Internal/Providers/ViewportTileVisibilityProvider.h, строка 34 · prototype

```
UE_API void UE::MediaPlayerEditor::FViewportTileVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458433)

Комментарий исходника

```
~ Begin IMediaTileVisibilityProvider
```

<a id="sym-458246"></a>

## UE::MediaPlayerEditor::FViewportTileVisibilityProvider::IsAlive

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Internal/Providers/ViewportTileVisibilityProvider.h, строка 37 · prototype

```
UE_API bool UE::MediaPlayerEditor::FViewportTileVisibilityProvider::IsAlive() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458434)

<a id="sym-458247"></a>

## UAssetDefinition_FileMediaSource::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_FileMediaSource.h, строка 14 · function

```
FText UAssetDefinition_FileMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_FileMediaSource", "File Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_FileMediaSource", "File Media Source")
```

<a id="sym-458248"></a>

## UAssetDefinition_FileMediaSource::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_FileMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FileMediaSource::GetAssetClass() const
```

Возвращает результат UFileMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UFileMediaSource::StaticClass()
```

<a id="sym-458249"></a>

## UAssetDefinition_FileMediaSource::GetAssetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_FileMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FileMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_FileMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-458250"></a>

## UAssetDefinition_MediaPlayer::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlayer.cpp, строка 10 · function

```
EAssetCommandResult UAssetDefinition_MediaPlayer::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 10–34

```
12 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
16 Объявляет — const TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
17 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
19   Объявляет — UMediaPlayer* MediaPlayer = Cast<UMediaPlayer>(*ObjIt);
20   Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
22   Если (MediaPlayer != nullptr && MediaPlayerEditorModule != nullptr)
24     Объявляет — TSharedPtr<ISlateStyle> MediaPlayerStyle = MediaPlayerEditorModule->GetStyle();
25     Если (MediaPlayerStyle.IsValid())
27       Объявляет — const TSharedRef<FMediaPlayerEditorToolkit> EditorToolkit = MakeShareable(new FMediaPlayerEditorToolkit(MediaPlayerStyle.ToSharedRef()));
28       Вызывает EditorToolkit->Initialize(MediaPlayer, Mode, OpenArgs.ToolkitHost)
33 Возвращает EAssetCommandResult::Handled
```

<a id="sym-458251"></a>

## UAssetDefinition_MediaPlayer::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlayer.h, строка 14 · function

```
FText UAssetDefinition_MediaPlayer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_MediaPlayer", "Media Player". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaPlayer", "Media Player")
```

<a id="sym-458252"></a>

## UAssetDefinition_MediaPlayer::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlayer.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MediaPlayer::GetAssetClass() const
```

Возвращает результат UMediaPlayer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UMediaPlayer::StaticClass()
```

<a id="sym-458253"></a>

## UAssetDefinition_MediaPlayer::GetAssetColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlayer.h, строка 16 · function

```
FLinearColor UAssetDefinition_MediaPlayer::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает FColor::Red
```

<a id="sym-458254"></a>

## UAssetDefinition_MediaPlayer::GetAssetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlayer.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaPlayer::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaPlayerSubMenu", "Basic"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-458255"></a>

## UAssetDefinition_MediaPlayer::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlayer.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_MediaPlayer::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458250)

<a id="sym-458256"></a>

## UAssetDefinition_MediaPlaylist::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlaylist.cpp, строка 10 · function

```
EAssetCommandResult UAssetDefinition_MediaPlaylist::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 10–34

```
12 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
16 Объявляет — const TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
17 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
19   Объявляет — UMediaPlaylist* MediaPlaylist = Cast<UMediaPlaylist>(*ObjIt);
20   Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
22   Если (MediaPlaylist != nullptr && MediaPlayerEditorModule != nullptr)
24     Объявляет — TSharedPtr<ISlateStyle> MediaPlayerStyle = MediaPlayerEditorModule->GetStyle();
25     Если (MediaPlayerStyle.IsValid())
27       Объявляет — const TSharedRef<FMediaPlaylistEditorToolkit> EditorToolkit = MakeShareable(new FMediaPlaylistEditorToolkit(MediaPlayerStyle.ToSharedRef()));
28       Вызывает EditorToolkit->Initialize(MediaPlaylist, Mode, OpenArgs.ToolkitHost)
33 Возвращает EAssetCommandResult::Handled
```

<a id="sym-458257"></a>

## UAssetDefinition_MediaPlaylist::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlaylist.h, строка 14 · function

```
FText UAssetDefinition_MediaPlaylist::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_MediaPlaylist", "Media Playlist". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaPlaylist", "Media Playlist")
```

<a id="sym-458258"></a>

## UAssetDefinition_MediaPlaylist::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlaylist.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MediaPlaylist::GetAssetClass() const
```

Возвращает результат UMediaPlaylist::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UMediaPlaylist::StaticClass()
```

<a id="sym-458259"></a>

## UAssetDefinition_MediaPlaylist::GetAssetColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlaylist.h, строка 16 · function

```
FLinearColor UAssetDefinition_MediaPlaylist::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает FColor::Yellow
```

<a id="sym-458260"></a>

## UAssetDefinition_MediaPlaylist::GetAssetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlaylist.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaPlaylist::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaPlaylistSubMenu", "Basic"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-458261"></a>

## UAssetDefinition_MediaPlaylist::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaPlaylist.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_MediaPlaylist::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458256)

<a id="sym-458262"></a>

## UAssetDefinition_MediaSource::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaSource.cpp, строка 10 · function

```
EAssetCommandResult UAssetDefinition_MediaSource::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 10–37

```
12 Объявляет — EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
16 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
17 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
19   Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(*ObjIt);
21   Если (MediaSource != nullptr)
23     Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
24     Если (MediaPlayerEditorModule != nullptr)
26       Объявляет — TSharedPtr<ISlateStyle> MediaSourceStyle = MediaPlayerEditorModule->GetStyle();
27       Если (MediaSourceStyle.IsValid())
29         Объявляет — TSharedRef<FMediaSourceEditorToolkit> EditorToolkit = MakeShareable(new FMediaSourceEditorToolkit(MediaSourceStyle.ToSharedRef()));
30         Вызывает EditorToolkit->Initialize(MediaSource, Mode, OpenArgs.ToolkitHost)
36 Возвращает EAssetCommandResult::Handled
```

<a id="sym-458263"></a>

## UAssetDefinition_MediaTexture::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaTexture.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_MediaTexture::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 15–32

```
17 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
19 Объявляет — const TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
20 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
22   Объявляет — UTexture* Texture = Cast<UTexture>(*ObjIt);
24   Если (Texture != nullptr)
26     Объявляет — ITextureEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<ITextureEditorModule>("TextureEditor");
27     Вызывает TextureEditorModule->CreateTextureEditor(Mode, OpenArgs.ToolkitHost, Texture)
31 Возвращает EAssetCommandResult::Handled
```

<a id="sym-458264"></a>

## UAssetDefinition_MediaTexture::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaTexture.h, строка 14 · function

```
FText UAssetDefinition_MediaTexture::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_MediaTexture", "Media Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaTexture", "Media Texture")
```

<a id="sym-458265"></a>

## UAssetDefinition_MediaTexture::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaTexture.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MediaTexture::GetAssetClass() const
```

Возвращает результат UMediaTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UMediaTexture::StaticClass()
```

<a id="sym-458266"></a>

## UAssetDefinition_MediaTexture::GetAssetColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaTexture.h, строка 16 · function

```
FLinearColor UAssetDefinition_MediaTexture::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает FColor::Red
```

<a id="sym-458267"></a>

## UAssetDefinition_MediaTexture::GetAssetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaTexture.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MediaTexture::GetAssetCategories() const
```

AST · строки 17–25

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaTextureSubMenuMedia", "Basic"), ECategoryMenuType::Section), FAssetCategoryPath(EAssetCategoryPaths::Texture, NSLOCTEXT("AssetDefinition", "AssetDefinition_MediaTextureSubMenuTexture", "Other"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-458268"></a>

## UAssetDefinition_MediaTexture::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_MediaTexture.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_MediaTexture::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458263)

<a id="sym-458269"></a>

## UAssetDefinition_PlatformMediaSource::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_PlatformMediaSource.h, строка 14 · function

```
FText UAssetDefinition_PlatformMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_PlatformMediaSource", "Platform Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_PlatformMediaSource", "Platform Media Source")
```

<a id="sym-458270"></a>

## UAssetDefinition_PlatformMediaSource::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_PlatformMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PlatformMediaSource::GetAssetClass() const
```

Возвращает результат UPlatformMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UPlatformMediaSource::StaticClass()
```

<a id="sym-458271"></a>

## UAssetDefinition_PlatformMediaSource::GetAssetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_PlatformMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PlatformMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_PlatformMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-458272"></a>

## UAssetDefinition_StreamMediaSource::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_StreamMediaSource.h, строка 14 · function

```
FText UAssetDefinition_StreamMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_StreamMediaSource", "Stream Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_StreamMediaSource", "Stream Media Source")
```

<a id="sym-458273"></a>

## UAssetDefinition_StreamMediaSource::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_StreamMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_StreamMediaSource::GetAssetClass() const
```

Возвращает результат UStreamMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UStreamMediaSource::StaticClass()
```

<a id="sym-458274"></a>

## UAssetDefinition_StreamMediaSource::GetAssetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetDefinition/AssetDefinition_StreamMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StreamMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_StreamMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-458275"></a>

## FMediaSourceActions::CanFilter

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 16 · function

```
bool FMediaSourceActions::CanFilter()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-458276"></a>

## FMediaSourceActions::GetAssetDescription

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 22 · function

```
FText FMediaSourceActions::GetAssetDescription(const struct FAssetData & AssetData) const
```

AST · строки 22–38

```
24 Объявляет — FString Url = AssetData.GetTagValueRef<FString>("Url");
25 Если (Url.IsEmpty())
27   Возвращает LOCTEXT("AssetTypeActions_MediaSourceMissing", "Warning: Missing settings detected!")
30 Объявляет — FString Validate = AssetData.GetTagValueRef<FString>("Validate");
31 Объявляет — bool bIsValidated = Validate.IsEmpty() || (Validate == TEXT("True"));
32 Если (!bIsValidated)
34   Возвращает LOCTEXT("AssetTypeActions_MediaSourceInvalid", "Warning: Invalid settings detected!")
37 Возвращает FText::GetEmpty()
```

<a id="sym-458277"></a>

## FMediaSourceActions::GetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 41 · function

```
uint32 FMediaSourceActions::GetCategories()
```

AST · строки 41–44

```
43 Возвращает EAssetTypeCategories::Media
```

<a id="sym-458278"></a>

## FMediaSourceActions::GetName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 47 · function

```
FText FMediaSourceActions::GetName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FText::GetEmpty()
```

<a id="sym-458279"></a>

## FMediaSourceActions::GetSupportedClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 53 · function

```
UClass * FMediaSourceActions::GetSupportedClass() const
```

Возвращает результат UMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает UMediaSource::StaticClass()
```

<a id="sym-458280"></a>

## FMediaSourceActions::GetTypeColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 59 · function

```
FColor FMediaSourceActions::GetTypeColor() const
```

AST · строки 59–62

```
61 Возвращает FColor::White
```

<a id="sym-458281"></a>

## FMediaSourceActions::GetThumbnailOverlay

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 65 · function

```
TSharedPtr<class SWidget> FMediaSourceActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–78

```
67 Возвращает nullptr
```

<a id="sym-458282"></a>

## FMediaSourceActions::OpenAssetEditor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/AssetTools/MediaSourceActions.cpp, строка 81 · function

```
void FMediaSourceActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 81–103

```
83 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
87 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
89   Объявляет — auto MediaSource = Cast<UMediaSource>(*ObjIt);
91   Если (MediaSource != nullptr)
93     Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
94     Если (MediaPlayerEditorModule != nullptr)
96       Объявляет — TSharedPtr<ISlateStyle> Style = MediaPlayerEditorModule->GetStyle();
98       Объявляет — TSharedRef<FMediaSourceEditorToolkit> EditorToolkit = MakeShareable(new FMediaSourceEditorToolkit(Style.ToSharedRef()));
99       Вызывает EditorToolkit->Initialize(MediaSource, Mode, EditWithinLevelEditor)
```

<a id="sym-458283"></a>

## FBaseMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 35 · function

```
void FBaseMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 35–55

```
38 Объявляет — IDetailCategoryBuilder& OverridesCategory = DetailBuilder.EditCategory("Platforms");
41 Записывает в PlatformPlayerNamesProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBaseMediaSource, PlatformPlayerNames))
43 Объявляет — IDetailPropertyRow& PlayerNamesRow = OverridesCategory.AddProperty(PlatformPlayerNamesProperty);
45 Операция — PlayerNamesRow .ShowPropertyButtons(false) .CustomWidget() .WholeRowContent() .MaxDesiredWidth(0.0f) [ MakePlatformPlayerNamesValueWidget() ]
```

<a id="sym-458284"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayersMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 61 · function

```
TSharedRef<SWidget> FBaseMediaSourceCustomization::MakePlatformPlayersMenu(const FString & IniPlatformName,const TArray<IMediaPlayerFactory * > & PlayerFactories)
```

AST · строки 61–109

```
63 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
65 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoPlayer", "Automatic"), LOCTEXT("AutoPlayerTooltip", "Select a player automatically based on the media source"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, IniPlatformName] { SetPlatformPlayerNamesValue(IniPlatformName, NAME_None); }), FCanExecuteAction() ), NAME_None, EUserInterfaceActionType::Button )
77 Вызывает MenuBuilder.AddMenuSeparator()
79 Если (PlayerFactories.Num() == 0)
81   Объявляет — TSharedRef<SWidget> NoPlayersAvailableWidget = SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoPlayerPluginsInstalled", "No media player plug-ins installed"));
85   Вызывает MenuBuilder.AddWidget(NoPlayersAvailableWidget, FText::GetEmpty(), true, false)
87 Иначе
89   Перебор — for (IMediaPlayerFactory* Factory : PlayerFactories)
91     Объявляет — const bool SupportsPlatform = Factory->GetSupportedPlatforms().Contains(*IniPlatformName);
92     Объявляет — const FName PlayerName = Factory->GetPlayerName();
94     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("PlayerNameFormat", "{0} ({1})"), Factory->GetDisplayName(), FText::FromName(PlayerName)), FText::FromString(FString::Join(Factory->GetSupportedPlatforms(), TEXT(", "))), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, IniPlatformName, PlayerName] { SetPlatformPlayerNamesValue(IniPlatformName, PlayerName); }), FCanExecuteAction::CreateLambda([=] { return SupportsPlatform; }) ), NAME_None, EUserInterfaceActionType::Button )
108 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-458285"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayersMenu::__anonc6808b060102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 70 · function

```
FBaseMediaSourceCustomization::MakePlatformPlayersMenu::__anonc6808b060102
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this, IniPlatformName]
70 Вызывает SetPlatformPlayerNamesValue(IniPlatformName, NAME_None)
```

<a id="sym-458286"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayersMenu::__anonc6808b060202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 99 · function

```
FBaseMediaSourceCustomization::MakePlatformPlayersMenu::__anonc6808b060202
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this, IniPlatformName, PlayerName]
99 Вызывает SetPlatformPlayerNamesValue(IniPlatformName, PlayerName)
```

<a id="sym-458287"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayersMenu::__anonc6808b060302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 100 · function

```
FBaseMediaSourceCustomization::MakePlatformPlayersMenu::__anonc6808b060302
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [=]
100 Возвращает SupportsPlatform
```

<a id="sym-458288"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayerNamesValueWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 112 · function

```
TSharedRef<SWidget> FBaseMediaSourceCustomization::MakePlatformPlayerNamesValueWidget()
```

AST · строки 112–178

```
115 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
117 Если (MediaModule == nullptr)
119   Возвращает SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoPlayersAvailableLabel", "No players available"))
124 Объявляет — TArray<IMediaPlayerFactory*> PlayerFactories = MediaModule->GetPlayerFactories();
126 Вызывает PlayerFactories.Sort([](IMediaPlayerFactory& A, IMediaPlayerFactory& B) -> bool { return (A.GetDisplayName().CompareTo(B.GetDisplayName()) < 0); })
132 Объявляет — const TArray<const FDataDrivenPlatformInfo*>& PlatformInfos = FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly);
135 Объявляет — TSharedRef<SGridPanel> PlatformPanel = SNew(SGridPanel);
137 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < PlatformInfos.Num(); ++PlatformIndex)
139   Объявляет — const FDataDrivenPlatformInfo* const Platform = PlatformInfos[PlatformIndex];
142   Операция — PlatformPanel->AddSlot(0, PlatformIndex) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(Platform->GetIconStyleName(EPlatformIconSize::Normal))) ]
150   Операция — PlatformPanel->AddSlot(1, PlatformIndex) .Padding(4.0f, 0.0f, 16.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(Platform->IniPlatformName)) ]
159   Операция — PlatformPanel->AddSlot(2, PlatformIndex) .VAlign(VAlign_Center) [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBaseMediaSourceCustomization::HandlePlatformPlayersComboButtonText, Platform->IniPlatformName.ToString()) .ToolTipText(LOCTEXT("PlatformPlayerComboButtonToolTipText", "Choose desired player for this platform")) ] .ContentPadding(FMargin(6.0f, 2.0f)) .MenuContent() [ MakePlatformPlayersMenu(Platform->IniPlatformName.ToString(), PlayerFactories) ] ]
177 Возвращает PlatformPanel
```

<a id="sym-458289"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayerNamesValueWidget::__anonc6808b060402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 126 · function

```
bool FBaseMediaSourceCustomization::MakePlatformPlayerNamesValueWidget::__anonc6808b060402(IMediaPlayerFactory& A, IMediaPlayerFactory& B)
```

Лямбда AST · строки 126–128

```
126 Захват лямбды — []
127 Возвращает (A.GetDisplayName().CompareTo(B.GetDisplayName()) < 0)
```

<a id="sym-458290"></a>

## FBaseMediaSourceCustomization::SetPlatformPlayerNamesValue

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 181 · function

```
void FBaseMediaSourceCustomization::SetPlatformPlayerNamesValue(FString PlatformName,FName PlayerName)
```

AST · строки 181–198

```
183 Объявляет — TArray<UObject*> OuterObjects;
185 Вызывает PlatformPlayerNamesProperty->GetOuterObjects(OuterObjects)
188 Перебор — for (auto Object : OuterObjects)
190   Объявляет — FName& OldPlayerName = Cast<UBaseMediaSource>(Object)->PlatformPlayerNames.FindOrAdd(PlatformName);
190   Операция — ;
192   Если (OldPlayerName != PlayerName)
194     Вызывает Object->Modify(true)
195     Записывает в OldPlayerName значение PlayerName
```

<a id="sym-458291"></a>

## FBaseMediaSourceCustomization::HandlePlatformPlayersComboButtonText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.cpp, строка 204 · function

```
FText FBaseMediaSourceCustomization::HandlePlatformPlayersComboButtonText(FString PlatformName) const
```

AST · строки 204–233

```
206 Объявляет — TArray<UObject*> OuterObjects;
208 Вызывает PlatformPlayerNamesProperty->GetOuterObjects(OuterObjects)
211 Если ((OuterObjects.Num() == 0) || (OuterObjects[0] == nullptr))
213   Возвращает FText::GetEmpty()
216 Объявляет — FName PlayerName = Cast<UBaseMediaSource>(OuterObjects[0])->PlatformPlayerNames.FindRef(PlatformName);
218 Цикл — for (int32 ObjectIndex = 1; ObjectIndex < OuterObjects.Num(); ++ObjectIndex)
220   Если ((OuterObjects[ObjectIndex] != nullptr) && (Cast<UBaseMediaSource>(OuterObjects[ObjectIndex])->PlatformPlayerNames.FindRef(PlatformName) != PlayerName))
223     Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
227 Если (PlayerName == NAME_None)
229   Возвращает LOCTEXT("AutomaticLabel", "Automatic")
232 Возвращает FText::FromName(PlayerName)
```

<a id="sym-458292"></a>

## FBaseMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.h, строка 23 · prototype

```
void FBaseMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458283)

<a id="sym-458293"></a>

## FBaseMediaSourceCustomization::MakeInstance

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.h, строка 32 · function

```
TSharedRef<IDetailCustomization> FBaseMediaSourceCustomization::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShareable(new FBaseMediaSourceCustomization())
```

<a id="sym-458294"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayersMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.h, строка 46 · prototype

```
TSharedRef<SWidget> FBaseMediaSourceCustomization::MakePlatformPlayersMenu(const FString & IniPlatformName,const TArray<IMediaPlayerFactory * > & PlayerFactories)
```

[Разбор связанной реализации](symbols-0459.md#sym-458284)

Комментарий исходника

```
Create a player selection menu widget for the specified platform.

@param IniPlatformName The INI name of the platform to create the menu for.
@param PlayerFactories The available player factories.
@return The menu widget.
```

<a id="sym-458295"></a>

## FBaseMediaSourceCustomization::MakePlatformPlayerNamesValueWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.h, строка 53 · prototype

```
TSharedRef<SWidget> FBaseMediaSourceCustomization::MakePlatformPlayerNamesValueWidget()
```

[Разбор связанной реализации](symbols-0459.md#sym-458288)

Комментарий исходника

```
Makes a widget for the DefaultPlayers property value.

@return The widget.
```

<a id="sym-458296"></a>

## FBaseMediaSourceCustomization::SetPlatformPlayerNamesValue

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.h, строка 60 · prototype

```
void FBaseMediaSourceCustomization::SetPlatformPlayerNamesValue(FString PlatformName,FName PlayerName)
```

[Разбор связанной реализации](symbols-0459.md#sym-458290)

Комментарий исходника

```
Set the value of the PlatformPlayerNames property.

@param PlayerName The name of the player to set.
```

<a id="sym-458297"></a>

## FBaseMediaSourceCustomization::HandlePlatformPlayersComboButtonText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/BaseMediaSourceCustomization.h, строка 65 · prototype

```
FText FBaseMediaSourceCustomization::HandlePlatformPlayersComboButtonText(FString PlatformName) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458291)

Комментарий исходника

```
Callback for getting the text content of a platform player override combo button.
```

<a id="sym-458298"></a>

## FFileMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 27 · function

```
void FFileMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–82

```
30 Объявляет — IDetailCategoryBuilder& FileCategory = DetailBuilder.EditCategory("File");
33 Записывает в FilePathProperty значение DetailBuilder.GetProperty("FilePath")
35 Объявляет — IDetailPropertyRow& FilePathRow = FileCategory.AddProperty(FilePathProperty);
37 Операция — FilePathRow .ShowPropertyButtons(false) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FilePathPropertyName", "File Path")) .ToolTipText(FilePathProperty->GetToolTipText()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(LOCTEXT("FilePathWarning", "The selected media file will not get packaged, because its path points to a file outside the project's /Content/Movies/ directory.")) .Visibility(this, &FFileMediaSourceCustomization::HandleFilePathWarningIconVisibility) ] ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FilePathBrowseButtonToolTip", "Choose a file from this computer")) .BrowseDirectory(this, &FFileMediaSourceCustomization::HandleFilePathBrowseDirectory) .FilePath(this, &FFileMediaSourceCustomization::HandleFilePathPickerFilePath) .FileTypeFilter(this, &FFileMediaSourceCustomization::HandleFilePathPickerFileTypeFilter) .OnPathPicked(this, &FFileMediaSourceCustomization::HandleFilePathPickerPathPicked) .ToolTipText(LOCTEXT("FilePathToolTip", "The path to a media file on this computer")) ]
```

<a id="sym-458299"></a>

## FFileMediaSourceCustomization::GetResolvedFilePath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 85 · function

```
FString FFileMediaSourceCustomization::GetResolvedFilePath() const
```

AST · строки 85–98

```
87 Объявляет — TArray<UObject*> OuterObjects;
88 Вызывает FilePathProperty->GetOuterObjects(OuterObjects)
89 Перебор — for (UObject* OuterObject : OuterObjects)
91   Если (const UFileMediaSource* Source = Cast<UFileMediaSource>(OuterObject))
94     Возвращает Source->GetFullPath()
97 Возвращает FString()
```

<a id="sym-458300"></a>

## FFileMediaSourceCustomization::HandleFilePathBrowseDirectory

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 103 · function

```
FString FFileMediaSourceCustomization::HandleFilePathBrowseDirectory() const
```

AST · строки 103–107

```
105 Объявляет — const FString MediaPath = GetResolvedFilePath();
106 Возвращает MediaPath.IsEmpty() ? (FPaths::ProjectContentDir() / TEXT("Movies")) : FPaths::GetPath(MediaPath)
```

<a id="sym-458301"></a>

## FFileMediaSourceCustomization::HandleFilePathPickerFilePath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 109 · function

```
FString FFileMediaSourceCustomization::HandleFilePathPickerFilePath() const
```

AST · строки 109–115

```
111 Объявляет — FString FilePath;
112 Вызывает FilePathProperty->GetValue(FilePath)
114 Возвращает FilePath
```

<a id="sym-458302"></a>

## FFileMediaSourceCustomization::HandleFilePathPickerFileTypeFilter

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 118 · function

```
FString FFileMediaSourceCustomization::HandleFilePathPickerFileTypeFilter() const
```

AST · строки 118–154

```
120 Объявляет — FString Filter = TEXT("All files (*.*)|*.*");
122 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
124 Если (MediaModule == nullptr)
126   Возвращает Filter
153 Возвращает Filter
```

<a id="sym-458303"></a>

## UE::FileMediaSourceCustomization::Private::GetPossibleBasePaths

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 161 · function

```
const TArray<FString> & UE::FileMediaSourceCustomization::Private::GetPossibleBasePaths()
```

Границы Ctags · строки 161–169

```
163 Объявляет — static const TArray<FString> PossibleBasePaths { FPaths::ProjectContentDir(), FPaths::ProjectDir() };
168 Возвращает PossibleBasePaths
```

<a id="sym-458304"></a>

## UE::FileMediaSourceCustomization::Private::EnsureStartWithDotSlash

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 171 · function

```
FString UE::FileMediaSourceCustomization::Private::EnsureStartWithDotSlash(const FString & InPath)
```

AST · строки 171–178

```
173 Если (!InPath.StartsWith(TEXT("./")))
175   Возвращает FPaths::Combine(TEXT("."), InPath)
177 Возвращает InPath
```

<a id="sym-458305"></a>

## UE::FileMediaSourceCustomization::Private::TryConvertAbsoluteToRelative

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 181 · function

```
bool UE::FileMediaSourceCustomization::Private::TryConvertAbsoluteToRelative(FString & InAbsolutePath)
```

AST · строки 181–195

```
183 Объявляет — FString ConvertedPath = InAbsolutePath;
185 Перебор — for (const FString& BasePath : GetPossibleBasePaths())
187   Объявляет — const FString FullBasePath = FPaths::ConvertRelativePathToFull(BasePath);
188   Если (FPaths::IsUnderDirectory(ConvertedPath, FullBasePath) && FPaths::MakePathRelativeTo(ConvertedPath, *FullBasePath))
190     Записывает в InAbsolutePath значение EnsureStartWithDotSlash(ConvertedPath)
191     Возвращает true
194 Возвращает false
```

<a id="sym-458306"></a>

## UE::FileMediaSourceCustomization::Private::SanitizePickedPath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 204 · function

```
FString UE::FileMediaSourceCustomization::Private::SanitizePickedPath(const FString & InPickedPath)
```

AST · строки 204–244

```
206 Если (InPickedPath.IsEmpty())
208   Возвращает InPickedPath
211 Объявляет — FString NormalizedPath = InPickedPath.TrimStartAndEnd().Replace(TEXT("\""), TEXT(""));
212 Вызывает FPaths::NormalizeDirectoryName(NormalizedPath)
214 Если (FPaths::IsRelative(NormalizedPath))
217   Объявляет — FString FullMediaPath = FPaths::ConvertRelativePathToFull(NormalizedPath);
218   Если (FPaths::FileExists(FullMediaPath))
221     Вызывает TryConvertAbsoluteToRelative(FullMediaPath)
222     Возвращает FullMediaPath
226   Перебор — for (const FString& BasePath : GetPossibleBasePaths())
228     Объявляет — const FString FullBasePath = FPaths::ConvertRelativePathToFull(BasePath);
229     Объявляет — FString CombinedMediaPath = FPaths::Combine(FullBasePath, NormalizedPath);
231     Если (FPaths::FileExists(CombinedMediaPath) && FPaths::MakePathRelativeTo(CombinedMediaPath, *FullBasePath))
233       Возвращает EnsureStartWithDotSlash(CombinedMediaPath)
238   Возвращает EnsureStartWithDotSlash(NormalizedPath)
242 Вызывает TryConvertAbsoluteToRelative(NormalizedPath)
243 Возвращает NormalizedPath
```

<a id="sym-458307"></a>

## FFileMediaSourceCustomization::HandleFilePathPickerPathPicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 247 · function

```
void FFileMediaSourceCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

AST · строки 247–254

```
249 Если (FilePathProperty)
251   Объявляет — const FString SanitizedMediaPath = UE::FileMediaSourceCustomization::Private::SanitizePickedPath(PickedPath);
252   Вызывает FilePathProperty->SetValue(SanitizedMediaPath)
```

<a id="sym-458308"></a>

## FFileMediaSourceCustomization::HandleFilePathWarningIconVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.cpp, строка 256 · function

```
EVisibility FFileMediaSourceCustomization::HandleFilePathWarningIconVisibility() const
```

AST · строки 256–279

```
258 Объявляет — const FString FilePath = GetResolvedFilePath();
260 Если (FilePath.IsEmpty())
262   Возвращает EVisibility::Hidden
265 Объявляет — const FString FullMoviesPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() / TEXT("Movies"));
266 Если (FPaths::IsUnderDirectory(FilePath, FullMoviesPath))
268   Если (FPaths::FileExists(FilePath))
270     Возвращает EVisibility::Hidden
274   Возвращает EVisibility::Visible
278 Возвращает EVisibility::Visible
```

<a id="sym-458309"></a>

## FFileMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 22 · prototype

```
void FFileMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458298)

<a id="sym-458310"></a>

## FFileMediaSourceCustomization::MakeInstance

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 31 · function

```
TSharedRef<IDetailCustomization> FFileMediaSourceCustomization::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает MakeShareable(new FFileMediaSourceCustomization())
```

<a id="sym-458311"></a>

## FFileMediaSourceCustomization::GetResolvedFilePath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 38 · prototype

```
FString FFileMediaSourceCustomization::GetResolvedFilePath() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458299)

Комментарий исходника

```
Returns the fully resolved path of the selected media file.
```

<a id="sym-458312"></a>

## FFileMediaSourceCustomization::HandleFilePathBrowseDirectory

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 41 · prototype

```
FString FFileMediaSourceCustomization::HandleFilePathBrowseDirectory() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458300)

Комментарий исходника

```
Callback for getting the browse directory.
```

<a id="sym-458313"></a>

## FFileMediaSourceCustomization::HandleFilePathPickerFilePath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 44 · prototype

```
FString FFileMediaSourceCustomization::HandleFilePathPickerFilePath() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458301)

Комментарий исходника

```
Callback for getting the selected path in the URL picker widget.
```

<a id="sym-458314"></a>

## FFileMediaSourceCustomization::HandleFilePathPickerFileTypeFilter

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 47 · prototype

```
FString FFileMediaSourceCustomization::HandleFilePathPickerFileTypeFilter() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458302)

Комментарий исходника

```
Callback for getting the file type filter for the URL picker.
```

<a id="sym-458315"></a>

## FFileMediaSourceCustomization::HandleFilePathPickerPathPicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 50 · prototype

```
void FFileMediaSourceCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-0459.md#sym-458307)

Комментарий исходника

```
Callback for picking a path in the URL picker.
```

<a id="sym-458316"></a>

## FFileMediaSourceCustomization::HandleFilePathWarningIconVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/FileMediaSourceCustomization.h, строка 53 · prototype

```
EVisibility FFileMediaSourceCustomization::HandleFilePathWarningIconVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458308)

Комментарий исходника

```
Callback for getting the visibility of warning icon for invalid URLs.
```

<a id="sym-458317"></a>

## FMediaTextureCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/MediaTextureCustomization.cpp, строка 15 · function

```
void FMediaTextureCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–25

```
18 Объявляет — IDetailCategoryBuilder& MediaTextureCategory = DetailBuilder.EditCategory("MediaTexture");
20 Вызывает MediaTextureCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UTexture, Filter), UTexture::StaticClass())
23 Вызывает DetailBuilder.HideCategory("Compression")
24 Вызывает DetailBuilder.HideCategory("Texture")
```

<a id="sym-458318"></a>

## FMediaTextureCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/MediaTextureCustomization.h, строка 24 · prototype

```
void FMediaTextureCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458317)

<a id="sym-458319"></a>

## FMediaTextureCustomization::MakeInstance

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/MediaTextureCustomization.h, строка 33 · function

```
TSharedRef<IDetailCustomization> FMediaTextureCustomization::MakeInstance()
```

AST · строки 33–36

```
35 Возвращает MakeShareable(new FMediaTextureCustomization())
```

<a id="sym-458320"></a>

## FPlatformMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.cpp, строка 30 · function

```
void FPlatformMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 30–54

```
33 Объявляет — IDetailCategoryBuilder& SourcesCategory = DetailBuilder.EditCategory("Sources");
36 Записывает в PlatformMediaSourcesProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPlatformMediaSource, PlatformMediaSources))
38 Объявляет — IDetailPropertyRow& PlatformMediaSourcesRow = SourcesCategory.AddProperty(PlatformMediaSourcesProperty);
40 Операция — PlatformMediaSourcesRow .ShowPropertyButtons(false) .CustomWidget() .NameContent() [ PlatformMediaSourcesProperty->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) [ MakePlatformMediaSourcesValueWidget() ]
```

<a id="sym-458321"></a>

## FPlatformMediaSourceCustomization::MakePlatformMediaSourcesValueWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.cpp, строка 60 · function

```
TSharedRef<SWidget> FPlatformMediaSourceCustomization::MakePlatformMediaSourcesValueWidget()
```

AST · строки 60–115

```
63 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
65 Если (MediaModule == nullptr)
67   Возвращает SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoPlayersAvailableLabel", "No players available"))
72 Объявляет — const TArray<IMediaPlayerFactory*>& PlayerFactories = MediaModule->GetPlayerFactories();
75 Объявляет — const TArray<const FDataDrivenPlatformInfo*>& PlatformInfos = FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly);
78 Объявляет — TSharedRef<SGridPanel> PlatformPanel = SNew(SGridPanel);
80 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < PlatformInfos.Num(); ++PlatformIndex)
82   Объявляет — const FDataDrivenPlatformInfo* const Platform = PlatformInfos[PlatformIndex];
85   Операция — PlatformPanel->AddSlot(0, PlatformIndex) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(Platform->GetIconStyleName(EPlatformIconSize::Normal))) ]
93   Операция — PlatformPanel->AddSlot(1, PlatformIndex) .Padding(4.0f, 0.0f, 16.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(Platform->IniPlatformName)) ]
102   Операция — PlatformPanel->AddSlot(2, PlatformIndex) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaSource::StaticClass()) .AllowClear(true) .ObjectPath(this, &FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxObjectPath, Platform->IniPlatformName.ToString()) .OnObjectChanged(this, &FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxChanged, Platform->IniPlatformName.ToString()) .OnShouldFilterAsset(this, &FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxShouldFilterAsset) ]
114 Возвращает PlatformPanel
```

<a id="sym-458322"></a>

## FPlatformMediaSourceCustomization::SetPlatformMediaSourcesValue

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.cpp, строка 118 · function

```
void FPlatformMediaSourceCustomization::SetPlatformMediaSourcesValue(FString PlatformName,UMediaSource * MediaSource)
```

AST · строки 118–135

```
120 Объявляет — TArray<UObject*> OuterObjects;
122 Вызывает PlatformMediaSourcesProperty->GetOuterObjects(OuterObjects)
125 Перебор — for (auto Object : OuterObjects)
127   Объявляет — TObjectPtr<UMediaSource>& OldMediaSource = Cast<UPlatformMediaSource>(Object)->PlatformMediaSources.FindOrAdd(PlatformName);
127   Операция — ;
129   Если (OldMediaSource != MediaSource)
131     Вызывает Object->Modify(true)
132     Записывает в OldMediaSource значение MediaSource
```

<a id="sym-458323"></a>

## FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.cpp, строка 141 · function

```
void FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxChanged(const FAssetData & AssetData,FString PlatformName)
```

AST · строки 141–163

```
143 Объявляет — TArray<UObject*> OuterObjects;
145 Вызывает PlatformMediaSourcesProperty->GetOuterObjects(OuterObjects)
148 Перебор — for (auto Object : OuterObjects)
150   Объявляет — UPlatformMediaSource* PlatformMediaSource = Cast<UPlatformMediaSource>(Object);
151   Если (PlatformMediaSource != nullptr)
153     Объявляет — TObjectPtr<UMediaSource>& OldMediaSource = PlatformMediaSource->PlatformMediaSources.FindOrAdd(PlatformName);
153     Операция — ;
155     Если (OldMediaSource != AssetData.GetAsset())
157       Вызывает Object->Modify(true)
158       Записывает в OldMediaSource значение Cast<UMediaSource>(AssetData.GetAsset())
159       Вызывает PlatformMediaSource->GenerateThumbnail()
```

<a id="sym-458324"></a>

## FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxObjectPath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.cpp, строка 166 · function

```
FString FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxObjectPath(FString PlatformName) const
```

AST · строки 166–194

```
168 Объявляет — TArray<UObject*> OuterObjects;
170 Вызывает PlatformMediaSourcesProperty->GetOuterObjects(OuterObjects)
173 Если (OuterObjects.Num() == 0)
175   Возвращает FString()
178 Объявляет — UMediaSource* MediaSource = Cast<UPlatformMediaSource>(OuterObjects[0])->PlatformMediaSources.FindRef(PlatformName);
180 Цикл — for (int32 ObjectIndex = 1; ObjectIndex < OuterObjects.Num(); ++ObjectIndex)
182   Если (Cast<UPlatformMediaSource>(OuterObjects[ObjectIndex])->PlatformMediaSources.FindRef(PlatformName) != MediaSource)
184     Возвращает FString()
188 Если (MediaSource == nullptr)
190   Возвращает FString()
193 Возвращает MediaSource->GetPathName()
```

<a id="sym-458325"></a>

## FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxShouldFilterAsset

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.cpp, строка 197 · function

```
bool FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 197–202

```
200 Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
201 Возвращает AssetClass->IsChildOf(UPlatformMediaSource::StaticClass())
```

<a id="sym-458326"></a>

## FPlatformMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 24 · prototype

```
void FPlatformMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458320)

<a id="sym-458327"></a>

## FPlatformMediaSourceCustomization::MakeInstance

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 33 · function

```
TSharedRef<IDetailCustomization> FPlatformMediaSourceCustomization::MakeInstance()
```

AST · строки 33–36

```
35 Возвращает MakeShareable(new FPlatformMediaSourceCustomization())
```

<a id="sym-458328"></a>

## FPlatformMediaSourceCustomization::MakePlatformMediaSourcesValueWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 45 · prototype

```
TSharedRef<SWidget> FPlatformMediaSourceCustomization::MakePlatformMediaSourcesValueWidget()
```

[Разбор связанной реализации](symbols-0459.md#sym-458321)

Комментарий исходника

```
Makes a widget for the DefaultPlayers property value.

@return The widget.
```

<a id="sym-458329"></a>

## FPlatformMediaSourceCustomization::SetPlatformMediaSourcesValue

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 52 · prototype

```
void FPlatformMediaSourceCustomization::SetPlatformMediaSourcesValue(FString PlatformName,UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0459.md#sym-458322)

Комментарий исходника

```
Set the value of the PlatformMediaSources property.

@param MediaSource The media source to set.
```

<a id="sym-458330"></a>

## FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 57 · prototype

```
void FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxChanged(const FAssetData & AssetData,FString PlatformName)
```

[Разбор связанной реализации](symbols-0459.md#sym-458323)

Комментарий исходника

```
Callback for when a per-platform media source property changed.
```

<a id="sym-458331"></a>

## FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxObjectPath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 60 · prototype

```
FString FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxObjectPath(FString PlatformName) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458324)

Комментарий исходника

```
Callback for getting the currently selected object in a per-platform media source property.
```

<a id="sym-458332"></a>

## FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxShouldFilterAsset

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/PlatformMediaSourceCustomization.h, строка 63 · prototype

```
bool FPlatformMediaSourceCustomization::HandleMediaSourceEntryBoxShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0459.md#sym-458325)

Комментарий исходника

```
Callback for filtering media source assets.
```

<a id="sym-458333"></a>

## FStreamMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 19 · function

```
void FStreamMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–82

```
22 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap) { int32 SortOrder = Pair.Value->GetSortOrder(); const FName CategoryName = Pair.Key; if (CategoryName != "Stream") { SortOrder += 10; } Pair.Value->SetSortOrder(SortOrder); } })
38 Записывает в StreamUrlHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UStreamMediaSource, StreamUrl))
39 Если (IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(StreamUrlHandle))
41   Объявляет — IMediaPlayerEditorModule* MediaPlayerEditorModule = FModuleManager::LoadModulePtr<IMediaPlayerEditorModule>("MediaPlayerEditor");
42   Объявляет — TSharedPtr<ISlateStyle> Style = MediaPlayerEditorModule->GetStyle();
44   Объявляет — TSharedPtr<SWidget> NameWidget;
45   Объявляет — TSharedPtr<SWidget> ValueWidget;
46   Объявляет — FDetailWidgetRow& CustomWidget = Row->CustomWidget();
48   Вызывает Row->GetDefaultWidgets(NameWidget, ValueWidget)
50   Операция — CustomWidget .NameContent() [ NameWidget.ToSharedRef() ]
56   Операция — CustomWidget.ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(600.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ValueWidget.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .OnGetMenuContent(this, &FStreamMediaSourceCustomization::GetDiscoverUrlMenu) .ButtonContent() [ SNew(SImage) .Image(Style->GetBrush("MediaPlayerEditor.DiscoverUrl")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-458334"></a>

## FStreamMediaSourceCustomization::CustomizeDetails::__anon72255a170102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 23 · function

```
FStreamMediaSourceCustomization::CustomizeDetails::__anon72255a170102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 23–36

```
22 Захват лямбды — []
24 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap)
26   Объявляет — int32 SortOrder = Pair.Value->GetSortOrder();
27   Объявляет — const FName CategoryName = Pair.Key;
29   Если (CategoryName != "Stream")
31     Обновляет SortOrder операцией += с 10
34   Вызывает Pair.Value->SetSortOrder(SortOrder)
```

<a id="sym-458335"></a>

## FStreamMediaSourceCustomization::GetDiscoverUrlMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 84 · function

```
TSharedRef<SWidget> FStreamMediaSourceCustomization::GetDiscoverUrlMenu()
```

AST · строки 84–110

```
86 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
87 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
89 Вызывает MenuBuilder.BeginSection("CaptureDevicesSection", LOCTEXT("CaptureDevicesSection", "Capture Devices"))
91 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AudioMenuLabel", "Audio"), LOCTEXT("AudioMenuTooltip", "Available audio capture devices"), FNewMenuDelegate::CreateSP(this, &FStreamMediaSourceCustomization::GetAudioCaptureDevicesSubmenu), false, FSlateIcon() )
99 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("VideoMenuLabel", "Video"), LOCTEXT("VideoMenuTooltip", "Available video capture devices"), FNewMenuDelegate::CreateSP(this, &FStreamMediaSourceCustomization::GetVideoCaptureDevicesSubmenu), false, FSlateIcon() )
107 Вызывает MenuBuilder.EndSection()
109 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-458336"></a>

## FStreamMediaSourceCustomization::GetAudioCaptureDevicesSubmenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 112 · function

```
void FStreamMediaSourceCustomization::GetAudioCaptureDevicesSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 112–117

```
114 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
115 Вызывает MediaCaptureSupport::EnumerateAudioCaptureDevices(DeviceInfos)
116 Вызывает MakeCaptureDeviceMenu(DeviceInfos, MenuBuilder)
```

<a id="sym-458337"></a>

## FStreamMediaSourceCustomization::GetVideoCaptureDevicesSubmenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 119 · function

```
void FStreamMediaSourceCustomization::GetVideoCaptureDevicesSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 119–124

```
121 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
122 Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(DeviceInfos)
123 Вызывает MakeCaptureDeviceMenu(DeviceInfos, MenuBuilder)
```

<a id="sym-458338"></a>

## FStreamMediaSourceCustomization::MakeCaptureDeviceMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 126 · function

```
void FStreamMediaSourceCustomization::MakeCaptureDeviceMenu(TArray<FMediaCaptureDeviceInfo> & DeviceInfos,FMenuBuilder & MenuBuilder)
```

AST · строки 126–139

```
128 Перебор — for (const auto& DeviceInfo : DeviceInfos)
130   Вызывает MenuBuilder.AddMenuEntry( DeviceInfo.DisplayName, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FStreamMediaSourceCustomization::SetStreamMediaSourceUrl, DeviceInfo.Url)), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-458339"></a>

## FStreamMediaSourceCustomization::SetStreamMediaSourceUrl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.cpp, строка 141 · function

```
void FStreamMediaSourceCustomization::SetStreamMediaSourceUrl(FString InUrl)
```

AST · строки 141–149

```
143 Если (!StreamUrlHandle.IsValid() || !StreamUrlHandle->IsValidHandle())
145   Завершает вызов без значения
148 Вызывает StreamUrlHandle->SetValue(InUrl)
```

<a id="sym-458340"></a>

## FStreamMediaSourceCustomization::MakeInstance

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FStreamMediaSourceCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShareable(new FStreamMediaSourceCustomization())
```

<a id="sym-458341"></a>

## FStreamMediaSourceCustomization::CustomizeDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 24 · prototype

```
void FStreamMediaSourceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458333)

<a id="sym-458342"></a>

## FStreamMediaSourceCustomization::GetDiscoverUrlMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 30 · prototype

```
TSharedRef<SWidget> FStreamMediaSourceCustomization::GetDiscoverUrlMenu()
```

[Разбор связанной реализации](symbols-0459.md#sym-458335)

Комментарий исходника

```
Creates the dropdown menu for the 'discover URL' combo button
```

<a id="sym-458343"></a>

## FStreamMediaSourceCustomization::GetAudioCaptureDevicesSubmenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 33 · prototype

```
void FStreamMediaSourceCustomization::GetAudioCaptureDevicesSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458336)

Комментарий исходника

```
Fills the menu builder with options for found audio source URLs
```

<a id="sym-458344"></a>

## FStreamMediaSourceCustomization::GetVideoCaptureDevicesSubmenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 36 · prototype

```
void FStreamMediaSourceCustomization::GetVideoCaptureDevicesSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458337)

Комментарий исходника

```
Fills the menu builder with options for found video source URLs
```

<a id="sym-458345"></a>

## FStreamMediaSourceCustomization::MakeCaptureDeviceMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 39 · prototype

```
void FStreamMediaSourceCustomization::MakeCaptureDeviceMenu(TArray<FMediaCaptureDeviceInfo> & DeviceInfos,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458338)

Комментарий исходника

```
Fills the menu builder with entries for all provided device infos
```

<a id="sym-458346"></a>

## FStreamMediaSourceCustomization::SetStreamMediaSourceUrl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Customizations/StreamMediaSourceCustomization.h, строка 42 · prototype

```
void FStreamMediaSourceCustomization::SetStreamMediaSourceUrl(FString InUrl)
```

[Разбор связанной реализации](symbols-0459.md#sym-458339)

Комментарий исходника

```
Raised when a user selects a URL entry in the 'discover URLs' dropdown, sets the stream URL to the selected URL
```

<a id="sym-458347"></a>

## UFileMediaSourceFactoryNew::UFileMediaSourceFactoryNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.cpp, строка 13 · function

```
UFileMediaSourceFactoryNew::UFileMediaSourceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-458348"></a>

## UFileMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.cpp, строка 25 · function

```
UObject * UFileMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–28

```
27 Возвращает NewObject<UFileMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-458349"></a>

## UFileMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.cpp, строка 31 · function

```
uint32 UFileMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 31–34

```
33 Возвращает EAssetTypeCategories::Media
```

<a id="sym-458350"></a>

## UFileMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.cpp, строка 37 · function

```
bool UFileMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-458351"></a>

## UFileMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.h, строка 23 · prototype

```
UObject * UFileMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0459.md#sym-458348)

<a id="sym-458352"></a>

## UFileMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.h, строка 24 · prototype

```
uint32 UFileMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458349)

<a id="sym-458353"></a>

## UFileMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/FileMediaSourceFactoryNew.h, строка 25 · prototype

```
bool UFileMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458350)

<a id="sym-458354"></a>

## SMediaPlayerFactoryDialog::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 43 · function

```
SMediaPlayerFactoryDialog::SLATE_BEGIN_ARGS(SMediaPlayerFactoryDialog)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-458355"></a>

## SMediaPlayerFactoryDialog::SLATE_END_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 44 · function

```
SMediaPlayerFactoryDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 44–125

```
49 Записывает в Options значение &InOptions
50 Записывает в Window значение InWindow
52 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("CreateAdditionalAssetsLabel", "Additional assets to create and link to the Media Player:")) ] + SVerticalBox::Slot() .Padding(0.0f, 6.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .IsChecked(Options->CreateVideoTexture ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckBoxState) { Options->CreateVideoTexture = (CheckBoxState == ECheckBoxState::Checked); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("CreateVideoTextureLabel", "Video output MediaTexture asset")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Lambda([this]() -> FReply { CloseDialog(true); return FReply::Handled(); }) .Text(LOCTEXT("OkButtonLabel", "OK")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked_Lambda([this]() -> FReply { CloseDialog(false); return FReply::Handled(); }) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) ] ] ] ]
```

<a id="sym-458356"></a>

## SMediaPlayerFactoryDialog::SLATE_END_ARGS::__anonc648a6a40102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 82 · function

```
SMediaPlayerFactoryDialog::SLATE_END_ARGS::__anonc648a6a40102(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [this]
83 Записывает в Options->CreateVideoTexture значение (CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-458357"></a>

## SMediaPlayerFactoryDialog::SLATE_END_ARGS::__anonc648a6a40202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 110 · function

```
FReply SMediaPlayerFactoryDialog::SLATE_END_ARGS::__anonc648a6a40202()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [this]
110 Вызывает CloseDialog(true)
110 Возвращает FReply::Handled()
```

<a id="sym-458358"></a>

## SMediaPlayerFactoryDialog::SLATE_END_ARGS::__anonc648a6a40302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 119 · function

```
FReply SMediaPlayerFactoryDialog::SLATE_END_ARGS::__anonc648a6a40302()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Вызывает CloseDialog(false)
119 Возвращает FReply::Handled()
```

<a id="sym-458359"></a>

## SMediaPlayerFactoryDialog::CloseDialog

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 129 · function

```
void SMediaPlayerFactoryDialog::CloseDialog(bool InOkClicked)
```

AST · строки 129–137

```
131 Записывает в Options->OkClicked значение InOkClicked
133 Если (Window.IsValid())
135   Вызывает Window.Pin()->RequestDestroyWindow()
```

<a id="sym-458360"></a>

## UMediaPlayerFactoryNew::UMediaPlayerFactoryNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 149 · function

```
UMediaPlayerFactoryNew::UMediaPlayerFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 149–155

```
150 Инициализирует — : Super(ObjectInitializer)
152 Записывает в SupportedClass значение UMediaPlayer::StaticClass()
153 Записывает в bCreateNew значение true
154 Записывает в bEditAfterNew значение true
```

<a id="sym-458361"></a>

## UMediaPlayerFactoryNew::ConfigureProperties

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 161 · function

```
bool UMediaPlayerFactoryNew::ConfigureProperties()
```

AST · строки 161–176

```
163 Записывает в Options.CreateVideoTexture значение false
164 Записывает в Options.OkClicked значение false
166 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CreateMediaPlayerDialogTitle", "Create Media Player")) .ClientSize(FVector2D(400, 160)) .SupportsMinimize(false) .SupportsMaximize(false);
172 Вызывает Window->SetContent(SNew(SMediaPlayerFactoryDialog, Options, Window))
173 Вызывает GEditor->EditorAddModalWindow(Window)
175 Возвращает Options.OkClicked
```

<a id="sym-458362"></a>

## UMediaPlayerFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 184 · function

```
UObject * UMediaPlayerFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 184–213

```
186 Объявляет — auto NewMediaPlayer = NewObject<UMediaPlayer>(InParent, InClass, InName, Flags);
188 Если ((NewMediaPlayer != nullptr) && Options.CreateVideoTexture)
190   Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
191   Объявляет — const FString ParentName = InParent->GetOutermost()->GetName();
193   Объявляет — FString OutAssetName;
194   Объявляет — FString OutPackageName;
196   Если (FEngineAnalytics::IsAvailable())
198     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.CreateNewMediaPlayer"))
201   Вызывает AssetTools.CreateUniqueAssetName(ParentName, TEXT("_Video"), OutPackageName, OutAssetName)
202   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(OutPackageName);
203   Объявляет — auto Factory = NewObject<UMediaTextureFactoryNew>();
204   Объявляет — auto VideoTexture = Cast<UMediaTexture>(AssetTools.CreateAsset(OutAssetName, PackagePath, UMediaTexture::StaticClass(), Factory));
206   Если (VideoTexture != nullptr)
208     Вызывает VideoTexture->SetDefaultMediaPlayer(NewMediaPlayer)
212 Возвращает NewMediaPlayer
```

<a id="sym-458363"></a>

## UMediaPlayerFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 216 · function

```
uint32 UMediaPlayerFactoryNew::GetMenuCategories() const
```

AST · строки 216–219

```
218 Возвращает EAssetTypeCategories::Media
```

<a id="sym-458364"></a>

## UMediaPlayerFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.cpp, строка 222 · function

```
bool UMediaPlayerFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 222–225

```
224 Возвращает true
```

<a id="sym-458365"></a>

## UMediaPlayerFactoryNew::ConfigureProperties

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.h, строка 33 · prototype

```
bool UMediaPlayerFactoryNew::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0459.md#sym-458361)

<a id="sym-458366"></a>

## UMediaPlayerFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.h, строка 34 · prototype

```
UObject * UMediaPlayerFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0459.md#sym-458362)

<a id="sym-458367"></a>

## UMediaPlayerFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.h, строка 35 · prototype

```
uint32 UMediaPlayerFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458363)

<a id="sym-458368"></a>

## UMediaPlayerFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlayerFactoryNew.h, строка 36 · prototype

```
bool UMediaPlayerFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458364)

<a id="sym-458369"></a>

## UMediaPlaylistFactoryNew::UMediaPlaylistFactoryNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.cpp, строка 13 · function

```
UMediaPlaylistFactoryNew::UMediaPlaylistFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UMediaPlaylist::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-458370"></a>

## UMediaPlaylistFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.cpp, строка 25 · function

```
UObject * UMediaPlaylistFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–28

```
27 Возвращает NewObject<UMediaPlaylist>(InParent, InClass, InName, Flags)
```

<a id="sym-458371"></a>

## UMediaPlaylistFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.cpp, строка 31 · function

```
uint32 UMediaPlaylistFactoryNew::GetMenuCategories() const
```

AST · строки 31–34

```
33 Возвращает EAssetTypeCategories::Media
```

<a id="sym-458372"></a>

## UMediaPlaylistFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.cpp, строка 37 · function

```
bool UMediaPlaylistFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-458373"></a>

## UMediaPlaylistFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.h, строка 23 · prototype

```
UObject * UMediaPlaylistFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0459.md#sym-458370)

<a id="sym-458374"></a>

## UMediaPlaylistFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.h, строка 24 · prototype

```
uint32 UMediaPlaylistFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458371)

<a id="sym-458375"></a>

## UMediaPlaylistFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaPlaylistFactoryNew.h, строка 25 · prototype

```
bool UMediaPlaylistFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458372)

<a id="sym-458376"></a>

## UMediaTextureFactoryNew::UMediaTextureFactoryNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.cpp, строка 14 · function

```
UMediaTextureFactoryNew::UMediaTextureFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UMediaTexture::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-458377"></a>

## UMediaTextureFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.cpp, строка 33 · function

```
UObject * UMediaTextureFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 33–48

```
35 Если (FEngineAnalytics::IsAvailable())
37   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.CreateNewMediaTexture"))
40 Объявляет — auto MediaTexture = NewObject<UMediaTexture>(InParent, InClass, InName, Flags);
42 Если (MediaTexture != nullptr)
44   Вызывает MediaTexture->UpdateResource()
47 Возвращает MediaTexture
```

<a id="sym-458378"></a>

## UMediaTextureFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.cpp, строка 51 · function

```
uint32 UMediaTextureFactoryNew::GetMenuCategories() const
```

AST · строки 51–54

```
53 Возвращает EAssetTypeCategories::Media | EAssetTypeCategories::Textures
```

<a id="sym-458379"></a>

## UMediaTextureFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.cpp, строка 57 · function

```
bool UMediaTextureFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-458380"></a>

## UMediaTextureFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.h, строка 23 · prototype

```
UObject * UMediaTextureFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0459.md#sym-458377)

<a id="sym-458381"></a>

## UMediaTextureFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.h, строка 24 · prototype

```
uint32 UMediaTextureFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458378)

<a id="sym-458382"></a>

## UMediaTextureFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/MediaTextureFactoryNew.h, строка 25 · prototype

```
bool UMediaTextureFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458379)

<a id="sym-458383"></a>

## UPlatformMediaSourceFactoryNew::UPlatformMediaSourceFactoryNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.cpp, строка 13 · function

```
UPlatformMediaSourceFactoryNew::UPlatformMediaSourceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UPlatformMediaSource::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-458384"></a>

## UPlatformMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.cpp, строка 25 · function

```
UObject * UPlatformMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–28

```
27 Возвращает NewObject<UPlatformMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-458385"></a>

## UPlatformMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.cpp, строка 31 · function

```
uint32 UPlatformMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 31–34

```
33 Возвращает EAssetTypeCategories::Media
```

<a id="sym-458386"></a>

## UPlatformMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.cpp, строка 37 · function

```
bool UPlatformMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-458387"></a>

## UPlatformMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.h, строка 23 · prototype

```
UObject * UPlatformMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0459.md#sym-458384)

<a id="sym-458388"></a>

## UPlatformMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.h, строка 24 · prototype

```
uint32 UPlatformMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458385)

<a id="sym-458389"></a>

## UPlatformMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/PlatformMediaSourceFactoryNew.h, строка 25 · prototype

```
bool UPlatformMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458386)

<a id="sym-458390"></a>

## UStreamMediaSourceFactoryNew::UStreamMediaSourceFactoryNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.cpp, строка 13 · function

```
UStreamMediaSourceFactoryNew::UStreamMediaSourceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UStreamMediaSource::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-458391"></a>

## UStreamMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.cpp, строка 25 · function

```
UObject * UStreamMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–28

```
27 Возвращает NewObject<UStreamMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-458392"></a>

## UStreamMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.cpp, строка 31 · function

```
uint32 UStreamMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 31–34

```
33 Возвращает EAssetTypeCategories::Media
```

<a id="sym-458393"></a>

## UStreamMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.cpp, строка 37 · function

```
bool UStreamMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-458394"></a>

## UStreamMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.h, строка 23 · prototype

```
UObject * UStreamMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0459.md#sym-458391)

<a id="sym-458395"></a>

## UStreamMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.h, строка 24 · prototype

```
uint32 UStreamMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458392)

<a id="sym-458396"></a>

## UStreamMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Factories/StreamMediaSourceFactoryNew.h, строка 25 · prototype

```
bool UStreamMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458393)

<a id="sym-458397"></a>

## UMediaPlayerEditorSettings::UMediaPlayerEditorSettings

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorClasses.cpp, строка 7 · function

```
UMediaPlayerEditorSettings::UMediaPlayerEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer) , ShowTextOverlays(true) , ViewportScale(EMediaPlayerEditorScale::Fit)
11 Пустое тело функции.
```

<a id="sym-458398"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaPlayerEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the MediaPlayerEditor module.
```

<a id="sym-458399"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaPlayerEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-458400"></a>

## FMediaPlayerEditorModule::GetMenuExtensibilityManager

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 65 · function

```
TSharedPtr<FExtensibilityManager> FMediaPlayerEditorModule::GetMenuExtensibilityManager()
```

AST · строки 65–68

```
67 Возвращает MenuExtensibilityManager
```

<a id="sym-458401"></a>

## FMediaPlayerEditorModule::GetToolBarExtensibilityManager

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 74 · function

```
TSharedPtr<FExtensibilityManager> FMediaPlayerEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 74–77

```
76 Возвращает ToolBarExtensibilityManager
```

<a id="sym-458402"></a>

## FMediaPlayerEditorModule::GetStyle

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 82 · function

```
TSharedPtr<ISlateStyle> FMediaPlayerEditorModule::GetStyle()
```

AST · строки 82–85

```
84 Возвращает Style
```

<a id="sym-458403"></a>

## FMediaPlayerEditorModule::CreateMediaPlayerSliderWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 87 · function

```
TSharedRef<IMediaPlayerSlider> FMediaPlayerEditorModule::CreateMediaPlayerSliderWidget(UMediaPlayer * InMediaPlayer,const FSliderStyle & InStyle)
```

AST · строки 87–91

```
89 Объявляет — TWeakObjectPtr<UMediaPlayer> MediaPlayerWeak = InMediaPlayer;
90 Возвращает CreateMediaPlayerSliderWidget(MakeArrayView(&MediaPlayerWeak, 1), InStyle)
```

<a id="sym-458404"></a>

## FMediaPlayerEditorModule::CreateMediaPlayerSliderWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 93 · function

```
TSharedRef<IMediaPlayerSlider> FMediaPlayerEditorModule::CreateMediaPlayerSliderWidget(const TArrayView<TWeakObjectPtr<UMediaPlayer>> InMediaPlayers,const FSliderStyle & InStyle)
```

AST · строки 93–97

```
95 Возвращает SNew(SMediaPlayerSlider, InMediaPlayers) .Style(&InStyle)
```

<a id="sym-458405"></a>

## FMediaPlayerEditorModule::StartupModule

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 101 · function

```
void FMediaPlayerEditorModule::StartupModule()
```

AST · строки 101–123

```
103 Записывает в BaseMediaSourceName значение UBaseMediaSource::StaticClass()->GetFName()
104 Записывает в FileMediaSourceName значение UFileMediaSource::StaticClass()->GetFName()
105 Записывает в StreamMediaSourceName значение UStreamMediaSource::StaticClass()->GetFName()
106 Записывает в MediaSoundComponentName значение UMediaSoundComponent::StaticClass()->GetFName()
107 Записывает в MediaTextureName значение UMediaTexture::StaticClass()->GetFName()
108 Записывает в PlatformMediaSourceName значение UPlatformMediaSource::StaticClass()->GetFName()
110 Записывает в Style значение MakeShareable(new FMediaPlayerEditorStyle())
112 Вызывает FMediaPlayerEditorCommands::Register()
114 Вызывает SMediaPlayerEditorMedia::RegisterMenus()
116 Вызывает RegisterAssetTools()
117 Вызывает RegisterCustomizations()
118 Вызывает RegisterEditorDelegates()
119 Вызывает RegisterMenuExtensions()
120 Вызывает RegisterThumbnailRenderers()
121 Вызывает RegisterVisualizers()
122 Вызывает ExtendContentMenu()
```

<a id="sym-458406"></a>

## FMediaPlayerEditorModule::ShutdownModule

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 125 · function

```
void FMediaPlayerEditorModule::ShutdownModule()
```

AST · строки 125–133

```
127 Вызывает UnregisterAssetTools()
128 Вызывает UnregisterCustomizations()
129 Вызывает UnregisterEditorDelegates()
130 Вызывает UnregisterMenuExtensions()
131 Вызывает UnregisterThumbnailRenderers()
132 Вызывает UnregisterVisualizers()
```

<a id="sym-458407"></a>

## FMediaPlayerEditorModule::RegisterAssetTools

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 138 · function

```
void FMediaPlayerEditorModule::RegisterAssetTools()
```

AST с фрагментами · строки 138–145

```
140 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
142 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RegisterAssetTypeAction(AssetTools, MakeShareable(new FMediaSourceActions()));
144 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-458408"></a>

## FMediaPlayerEditorModule::RegisterAssetTypeAction

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 153 · function

```
void FMediaPlayerEditorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 153–157

```
155 Вызывает AssetTools.RegisterAssetTypeActions(Action)
156 Вызывает RegisteredAssetTypeActions.Add(Action)
```

<a id="sym-458409"></a>

## FMediaPlayerEditorModule::UnregisterAssetTools

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 160 · function

```
void FMediaPlayerEditorModule::UnregisterAssetTools()
```

AST · строки 160–173

```
162 Объявляет — FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools");
164 Если (AssetToolsModule != nullptr)
166   Объявляет — IAssetTools& AssetTools = AssetToolsModule->Get();
168   Перебор — for (auto Action : RegisteredAssetTypeActions)
170     Вызывает AssetTools.UnregisterAssetTypeActions(Action)
```

<a id="sym-458410"></a>

## FMediaPlayerEditorModule::RegisterCustomizations

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 178 · function

```
void FMediaPlayerEditorModule::RegisterCustomizations()
```

AST · строки 178–188

```
180 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
182 Вызывает PropertyModule.RegisterCustomClassLayout(FileMediaSourceName, FOnGetDetailCustomizationInstance::CreateStatic(&FFileMediaSourceCustomization::MakeInstance))
183 Вызывает PropertyModule.RegisterCustomClassLayout(StreamMediaSourceName, FOnGetDetailCustomizationInstance::CreateStatic(&FStreamMediaSourceCustomization::MakeInstance))
184 Вызывает PropertyModule.RegisterCustomClassLayout(MediaTextureName, FOnGetDetailCustomizationInstance::CreateStatic(&FMediaTextureCustomization::MakeInstance))
185 Вызывает PropertyModule.RegisterCustomClassLayout(PlatformMediaSourceName, FOnGetDetailCustomizationInstance::CreateStatic(&FPlatformMediaSourceCustomization::MakeInstance))
186 Вызывает PropertyModule.RegisterCustomClassLayout(BaseMediaSourceName, FOnGetDetailCustomizationInstance::CreateStatic(&FBaseMediaSourceCustomization::MakeInstance))
```

<a id="sym-458411"></a>

## FMediaPlayerEditorModule::UnregisterCustomizations

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 191 · function

```
void FMediaPlayerEditorModule::UnregisterCustomizations()
```

AST · строки 191–201

```
193 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
195 Вызывает PropertyModule.UnregisterCustomClassLayout(BaseMediaSourceName)
196 Вызывает PropertyModule.UnregisterCustomClassLayout(FileMediaSourceName)
197 Вызывает PropertyModule.UnregisterCustomClassLayout(StreamMediaSourceName)
198 Вызывает PropertyModule.UnregisterCustomClassLayout(MediaTextureName)
199 Вызывает PropertyModule.UnregisterCustomClassLayout(PlatformMediaSourceName)
```

<a id="sym-458412"></a>

## FMediaPlayerEditorModule::RegisterEditorDelegates

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 206 · function

```
void FMediaPlayerEditorModule::RegisterEditorDelegates()
```

AST · строки 206–212

```
208 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FMediaPlayerEditorModule::HandleEditorBeginPIE)
209 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FMediaPlayerEditorModule::HandleEditorEndPIE)
210 Вызывает FEditorDelegates::PausePIE.AddRaw(this, &FMediaPlayerEditorModule::HandleEditorPausePIE)
211 Вызывает FEditorDelegates::ResumePIE.AddRaw(this, &FMediaPlayerEditorModule::HandleEditorResumePIE)
```

<a id="sym-458413"></a>

## FMediaPlayerEditorModule::UnregisterEditorDelegates

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 215 · function

```
void FMediaPlayerEditorModule::UnregisterEditorDelegates()
```

AST · строки 215–221

```
217 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
218 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
219 Вызывает FEditorDelegates::PausePIE.RemoveAll(this)
220 Вызывает FEditorDelegates::ResumePIE.RemoveAll(this)
```

<a id="sym-458414"></a>

## FMediaPlayerEditorModule::RegisterMenuExtensions

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 226 · function

```
void FMediaPlayerEditorModule::RegisterMenuExtensions()
```

AST · строки 226–230

```
228 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
229 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-458415"></a>

## FMediaPlayerEditorModule::UnregisterMenuExtensions

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 233 · function

```
void FMediaPlayerEditorModule::UnregisterMenuExtensions()
```

AST · строки 233–237

```
235 Вызывает MenuExtensibilityManager.Reset()
236 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-458416"></a>

## FMediaPlayerEditorModule::RegisterThumbnailRenderers

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 242 · function

```
void FMediaPlayerEditorModule::RegisterThumbnailRenderers()
```

AST · строки 242–254

```
244 Объявляет — IMediaAssetsModule* MediaAssetsModule = FModuleManager::LoadModulePtr<IMediaAssetsModule>("MediaAssets");
245 Если (MediaAssetsModule != nullptr)
247   Вызывает MediaAssetsModule->RegisterCreateMediaSourceRenderer( IMediaAssetsModule::FOnCreateMediaSourceRenderer::CreateRaw(this, &FMediaPlayerEditorModule::CreateMediaSourceRenderer))
252 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UMediaTexture::StaticClass(), UTextureThumbnailRenderer::StaticClass())
253 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UMediaSource::StaticClass(), UMediaSourceThumbnailRenderer::StaticClass())
```

<a id="sym-458417"></a>

## FMediaPlayerEditorModule::UnregisterThumbnailRenderers

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 257 · function

```
void FMediaPlayerEditorModule::UnregisterThumbnailRenderers()
```

AST · строки 257–270

```
259 Если (UObjectInitialized())
261   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UMediaSource::StaticClass())
262   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UMediaTexture::StaticClass())
264   Объявляет — IMediaAssetsModule* MediaAssetsModule = FModuleManager::GetModulePtr<IMediaAssetsModule>("MediaAssets");
265   Если (MediaAssetsModule != nullptr)
267     Вызывает MediaAssetsModule->UnregisterCreateMediaSourceRenderer()
```

<a id="sym-458418"></a>

## FMediaPlayerEditorModule::CreateMediaSourceRenderer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 273 · function

```
UObject * FMediaPlayerEditorModule::CreateMediaSourceRenderer()
```

AST · строки 273–276

```
275 Возвращает NewObject<UMediaSourceRenderer>(GetTransientPackage())
```

<a id="sym-458419"></a>

## FMediaPlayerEditorModule::RegisterVisualizers

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 281 · function

```
void FMediaPlayerEditorModule::RegisterVisualizers()
```

AST · строки 281–287

```
283 Если (GUnrealEd != nullptr)
285   Вызывает RegisterVisualizer(*GUnrealEd, MediaSoundComponentName, MakeShared<FMediaSoundComponentVisualizer>())
```

<a id="sym-458420"></a>

## FMediaPlayerEditorModule::RegisterVisualizer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 295 · function

```
void FMediaPlayerEditorModule::RegisterVisualizer(UUnrealEdEngine & UnrealEdEngine,const FName & ComponentClassName,const TSharedRef<FComponentVisualizer> & Visualizer)
```

AST · строки 295–299

```
297 Вызывает UnrealEdEngine.RegisterComponentVisualizer(ComponentClassName, Visualizer)
298 Вызывает Visualizer->OnRegister()
```

<a id="sym-458421"></a>

## FMediaPlayerEditorModule::UnregisterVisualizers

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 302 · function

```
void FMediaPlayerEditorModule::UnregisterVisualizers()
```

AST · строки 302–308

```
304 Если (GUnrealEd != nullptr)
306   Вызывает GUnrealEd->UnregisterComponentVisualizer(MediaSoundComponentName)
```

<a id="sym-458422"></a>

## FMediaPlayerEditorModule::ExtendContentMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 312 · function

```
void FMediaPlayerEditorModule::ExtendContentMenu()
```

AST · строки 312–339

```
314 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMediaSource::StaticClass());
316 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
317 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> Label = LOCTEXT("GenerateThumbnail", "Generate Thumbnail"); const TAttribute<FText> ToolTip = LOCTEXT("GenerateThumbnail_Tooltip", "Generate a thumbnail for this asset."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveThumbnail");; FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); for (UMediaSource* MediaSource : Context->LoadSelectedObjects<UMediaSource>()) { MediaSource->GenerateThumbnail(); MediaSource->MarkPackageDirty(); } }); InSection.AddMenuEntry("Media_GenerateThumbnail", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-458423"></a>

## FMediaPlayerEditorModule::ExtendContentMenu::__anon2eb8dd000102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 318 · function

```
FMediaPlayerEditorModule::ExtendContentMenu::__anon2eb8dd000102(FToolMenuSection& InSection)
```

Лямбда AST · строки 318–338

```
317 Захват лямбды — []
319 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
321   Объявляет — const TAttribute<FText> Label = LOCTEXT("GenerateThumbnail", "Generate Thumbnail");
322   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("GenerateThumbnail_Tooltip", "Generate a thumbnail for this asset.");
323   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveThumbnail");
323   Операция — ;
325   Объявляет — FToolUIAction UIAction;
326   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); for (UMediaSource* MediaSource : Context->LoadSelectedObjects<UMediaSource>()) { MediaSource->GenerateThumbnail(); MediaSource->MarkPackageDirty(); } })
336   Вызывает InSection.AddMenuEntry("Media_GenerateThumbnail", Label, ToolTip, Icon, UIAction)
```

<a id="sym-458424"></a>

## FMediaPlayerEditorModule::ExtendContentMenu::__anon2eb8dd000102::__anon2eb8dd000202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 327 · function

```
FMediaPlayerEditorModule::ExtendContentMenu::__anon2eb8dd000102::__anon2eb8dd000202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 327–335

```
326 Захват лямбды — []
328 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
330 Перебор — for (UMediaSource* MediaSource : Context->LoadSelectedObjects<UMediaSource>())
332   Вызывает MediaSource->GenerateThumbnail()
333   Вызывает MediaSource->MarkPackageDirty()
```

<a id="sym-458425"></a>

## FMediaPlayerEditorModule::HandleEditorBeginPIE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 341 · function

```
void FMediaPlayerEditorModule::HandleEditorBeginPIE(bool bIsSimulating)
```

AST · строки 341–351

```
343 Цикл — for (TObjectIterator<UMediaPlayer> It; It; ++It)
345   Объявляет — UMediaPlayer* Player = *It;
346   Если (Player->AffectedByPIEHandling)
348     Вызывает Player->Close()
```

<a id="sym-458426"></a>

## FMediaPlayerEditorModule::HandleEditorEndPIE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 353 · function

```
void FMediaPlayerEditorModule::HandleEditorEndPIE(bool bIsSimulating)
```

AST · строки 353–363

```
355 Цикл — for (TObjectIterator<UMediaPlayer> It; It; ++It)
357   Объявляет — UMediaPlayer* Player = *It;
358   Если (Player->AffectedByPIEHandling)
360     Вызывает (*It)->Close()
```

<a id="sym-458427"></a>

## FMediaPlayerEditorModule::HandleEditorPausePIE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 365 · function

```
void FMediaPlayerEditorModule::HandleEditorPausePIE(bool bIsSimulating)
```

AST · строки 365–375

```
367 Цикл — for (TObjectIterator<UMediaPlayer> It; It; ++It)
369   Объявляет — UMediaPlayer* Player = *It;
370   Если (Player->AffectedByPIEHandling)
372     Вызывает (*It)->PausePIE()
```

<a id="sym-458428"></a>

## FMediaPlayerEditorModule::HandleEditorResumePIE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 377 · function

```
void FMediaPlayerEditorModule::HandleEditorResumePIE(bool bIsSimulating)
```

AST · строки 377–387

```
379 Цикл — for (TObjectIterator<UMediaPlayer> It; It; ++It)
381   Объявляет — UMediaPlayer* Player = *It;
382   Если (Player->AffectedByPIEHandling)
384     Вызывает (*It)->ResumePIE()
```

<a id="sym-458429"></a>

## IMPLEMENT_MODULE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/MediaPlayerEditorModule.cpp, строка 413 · prototype

```
IMPLEMENT_MODULE(FMediaPlayerEditorModule,MediaPlayerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-458430"></a>

## FMediaPlayerEditorCommands::GetExternal

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Models/MediaPlayerEditorCommands.cpp, строка 8 · function

```
const FMediaPlayerEditorCommands & FMediaPlayerEditorCommands::GetExternal()
```

Границы Ctags · строки 8–16

```
10 Если (!IsRegistered())
12   Вызывает Register()
15 Возвращает Get()
```

<a id="sym-458431"></a>

## FMediaPlayerEditorCommands::RegisterCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Models/MediaPlayerEditorCommands.cpp, строка 18 · function

```
void FMediaPlayerEditorCommands::RegisterCommands()
```

AST · строки 18–126

```
20 Вызывает UI_COMMAND(CloseMedia, "Close", "Close the currently opened media", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
21 Вызывает UI_COMMAND(GenerateThumbnail, "Thumbnail", "Generate a thumbnail", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(OpenMedia, "Open", "Open the current media", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(PauseMedia, "Pause", "Pause media playback", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(PlayMedia, "Play", "Start media playback", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(PlayReverseMedia, "Play in Reverse", "Start media playback in reverse. Not widely supported.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(NextMedia, "Next", "Jump to next item in the play list", EUserInterfaceActionType::Button, FInputChord(EKeys::L, EModifierKey::Shift))
27 Вызывает UI_COMMAND(PreviousMedia, "Prev", "Jump to previous item in the play list", EUserInterfaceActionType::Button, FInputChord(EKeys::J, EModifierKey::Shift))
29 Вызывает UI_COMMAND( RewindMedia, "Rewind", "Rewind the media to the beginning", EUserInterfaceActionType::Button, FInputChord(EKeys::J, EModifierKey::Control) )
37 Вызывает UI_COMMAND( ReverseMedia, "Reverse", "Play media in reverse at ever increasing speed. Not widely supported.", EUserInterfaceActionType::Button, FInputChord(EKeys::J, EModifierKey::Alt) )
45 Вызывает UI_COMMAND( StepBackwardMedia, "Step Backward", "Step the media backward 1 frame if it is paused", EUserInterfaceActionType::Button, FInputChord(EKeys::J) )
53 Вызывает UI_COMMAND( TogglePlayPauseMedia, "Toggle Play/Pause", "Toggles between media play and pause", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::K), FInputChord(EKeys::SpaceBar) )
62 Вызывает UI_COMMAND( TogglePlayReversePauseMedia, "Toggle Reverse Play/Pause", "Toggles between media reverse play and pause. Not widely supported.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::K, EModifierKey::Control), FInputChord(EKeys::SpaceBar, EModifierKey::Control) )
71 Вызывает UI_COMMAND( ForwardMedia, "Fast Forward", "Play media forward at ever increasing speed", EUserInterfaceActionType::Button, FInputChord(EKeys::L, EModifierKey::Alt) )
79 Вызывает UI_COMMAND( StepForwardMedia, "Step Forward", "Step the media forward 1 frame if it is paused", EUserInterfaceActionType::Button, FInputChord(EKeys::L) )
87 Вызывает UI_COMMAND( JumpToEndMedia, "Jumo to End", "Jump to the end of the media. Will jump back to the start if looping is enabled.", EUserInterfaceActionType::Button, FInputChord(EKeys::L, EModifierKey::Control) )
95 Вызывает UI_COMMAND( ToggledRedTextureChannel, "R", "Toggles the red texture channel on and onn", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::R) )
103 Вызывает UI_COMMAND( ToggledGreenTextureChannel, "G", "Toggles the green texture channel on and onn", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G) )
111 Вызывает UI_COMMAND( ToggledBlueTextureChannel, "B", "Toggles the blue texture channel on and onn", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::B) )
119 Вызывает UI_COMMAND( ToggledAlphaTextureChannel, "A", "Toggles the alpha texture channel on and onn", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::A) )
```

<a id="sym-458432"></a>

## UE::MediaPlayerEditor::FViewportTileVisibilityProvider::SetDisplaySizePx

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Providers/ViewportTileVisibilityProvider.cpp, строка 11 · function

```
void UE::MediaPlayerEditor::FViewportTileVisibilityProvider::SetDisplaySizePx(FIntPoint InSizePx)
```

AST · строки 11–27

```
13 Объявляет — bool bChanged = false;
15 Объявляет — FScopeLock Lock(&Mutex);
16 Если (DisplaySizePx != InSizePx)
18   Записывает в DisplaySizePx значение InSizePx
19   Записывает в bChanged значение true
23 Если (bChanged)
25   Вызывает BroadcastOnInputsChanged()
```

<a id="sym-458433"></a>

## UE::MediaPlayerEditor::FViewportTileVisibilityProvider::GatherVisibleTiles

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Providers/ViewportTileVisibilityProvider.cpp, строка 29 · function

```
void UE::MediaPlayerEditor::FViewportTileVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

AST · строки 29–73

```
32 Если (InSequenceInfo.Dim.X <= 0 || InSequenceInfo.Dim.Y <= 0 || InSequenceInfo.NumMipLevels <= 0)
35   Завершает вызов без значения
38 Объявляет — FIntPoint LocalDisplaySizePx;
40 Объявляет — FScopeLock Lock(&Mutex);
41 Записывает в LocalDisplaySizePx значение DisplaySizePx
48 Если (LocalDisplaySizePx.X <= 0 || LocalDisplaySizePx.Y <= 0)
50   Завершает вызов без значения
53 Объявляет — const int32 MaxLevel = InSequenceInfo.NumMipLevels - 1;
54 Объявляет — const float RatioX = static_cast<float>(InSequenceInfo.Dim.X) / static_cast<float>(LocalDisplaySizePx.X);
55 Объявляет — const float RatioY = static_cast<float>(InSequenceInfo.Dim.Y) / static_cast<float>(LocalDisplaySizePx.Y);
59 Объявляет — const float Ratio = FMath::Min(RatioX, RatioY);
60 Объявляет — const float LOD = (Ratio > 1.0f) ? FMath::Log2(Ratio) : 0.0f;
61 Объявляет — const int32 FloorMip = FMath::Clamp(FMath::FloorToInt32(LOD), 0, MaxLevel);
62 Объявляет — const int32 CeilMip = FMath::Clamp(FMath::CeilToInt32(LOD), 0, MaxLevel);
64 Вызывает OutRequest.VisibleTiles.Add(FloorMip, FMediaTileSelection::CreateForTargetMipLevel(InSequenceInfo.Dim, InSequenceInfo.TilingDescription.TileSize, FloorMip, /*bDefaultVisibility=*/ true))
67 Если (CeilMip != FloorMip)
69   Вызывает OutRequest.VisibleTiles.Add(CeilMip, FMediaTileSelection::CreateForTargetMipLevel(InSequenceInfo.Dim, InSequenceInfo.TilingDescription.TileSize, CeilMip, /*bDefaultVisibility=*/ true))
```

<a id="sym-458434"></a>

## UE::MediaPlayerEditor::FViewportTileVisibilityProvider::IsAlive

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Providers/ViewportTileVisibilityProvider.cpp, строка 75 · function

```
bool UE::MediaPlayerEditor::FViewportTileVisibilityProvider::IsAlive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–81

```
80 Возвращает true
```

<a id="sym-458435"></a>

## UMediaPlayerEditorMediaContext::InitContext

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaPlayerEditorMediaContext.h, строка 21 · function

```
void UMediaPlayerEditorMediaContext::InitContext(UObject * InSelectedAsset,FName InStyleSetName=NAME_None)
```

AST · строки 21–25

```
23 Записывает в SelectedAsset значение InSelectedAsset
24 Записывает в StyleSetName значение InStyleSetName
```

<a id="sym-458436"></a>

## FMediaPlayerEditorStyle::FMediaPlayerEditorStyle

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaPlayerEditorStyle.cpp, строка 19 · function

```
FMediaPlayerEditorStyle::FMediaPlayerEditorStyle()
```

AST · строки 19–86

```
20 Инициализирует — : FSlateStyleSet("MediaPlayerEditorStyle")
22 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
23 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
24 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
25 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
26 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
28 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/MediaPlayerEditor/Content"))
29 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
32 Вызывает Set("MediaPlayerEditor.SourceButton", new IMAGE_BRUSH("btn_source_12x", Icon12x12))
33 Вызывает Set("MediaPlayerEditor.GoButton", new IMAGE_BRUSH("btn_go_12x", Icon12x12))
34 Вызывает Set("MediaPlayerEditor.ReloadButton", new IMAGE_BRUSH("btn_reload_12x", Icon12x12))
35 Вызывает Set("MediaPlayerEditor.SettingsButton", new IMAGE_BRUSH("btn_settings_16x", Icon12x12))
37 Вызывает Set<FButtonStyle>("MediaPlayerEditor.MediaControlButton", FButtonStyle() .SetNormal(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f), 3.f, Icon20x20)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(0.1f, 0.1f, 0.1f, 0.5f), 3.f, Icon20x20)) .SetNormalPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .SetPressedPadding(FMargin(2.f, 2.f, 2.f, 2.f)))
46 Вызывает Set("MediaPlayerEditor.DragDropBorder", new BOX_BRUSH("border_dragdrop", 0.5f))
47 Вызывает Set("MediaPlayerEditor.MediaSourceOpened", new IMAGE_BRUSH("mediasource_opened", Icon8x8))
48 Вызывает Set("MediaPlayerEditor.DiscoverUrl", new CORE_IMAGE_BRUSH_SVG( "Starship/EditorViewport/globe", Icon16x16 ))
51 Вызывает Set("MediaPlayerEditor.Tabs.Info", new IMAGE_BRUSH("tab_info_16x", Icon16x16))
52 Вызывает Set("MediaPlayerEditor.Tabs.Media", new IMAGE_BRUSH("tab_media_16x", Icon16x16))
53 Вызывает Set("MediaPlayerEditor.Tabs.Player", new IMAGE_BRUSH("tab_player_16x", Icon16x16))
54 Вызывает Set("MediaPlayerEditor.Tabs.Playlist", new IMAGE_BRUSH("tab_playlist_16x", Icon16x16))
55 Вызывает Set("MediaPlayerEditor.Tabs.Stats", new IMAGE_BRUSH("tab_stats_16x", Icon16x16))
58 Вызывает Set("MediaPlayerEditor.GenerateThumbnail", new CORE_IMAGE_BRUSH_SVG("Starship/AssetEditors/SaveThumbnail", Icon20x20))
60 Вызывает Set("MediaPlayerEditor.NextMedia", new CORE_IMAGE_BRUSH_SVG("Starship/Common/NextArrow", Icon20x20))
61 Вызывает Set("MediaPlayerEditor.PauseMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsPause", Icon20x20))
62 Вызывает Set("MediaPlayerEditor.PlayMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsPlayForward", Icon20x20))
63 Вызывает Set("MediaPlayerEditor.PlayReverseMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsPlayReverse", Icon20x20))
64 Вызывает Set("MediaPlayerEditor.PreviousMedia", new CORE_IMAGE_BRUSH_SVG("Starship/Common/PreviousArrow", Icon20x20))
66 Вызывает Set("MediaPlayerEditor.RewindMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsToFront", Icon20x20))
67 Вызывает Set("MediaPlayerEditor.JumpToEndMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsToEnd", Icon20x20))
68 Вызывает Set("MediaPlayerEditor.StepForwardMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsToNext", Icon20x20))
69 Вызывает Set("MediaPlayerEditor.StepBackwardMedia", new CORE_IMAGE_BRUSH_SVG("Sequencer/PlaybackControls/PlayControlsToPrevious", Icon20x20))
70 Вызывает Set("MediaPlayerEditor.CloseMedia", new CORE_IMAGE_BRUSH_SVG("Starship/MainToolbar/eject", Icon20x20))
71 Вызывает Set("MediaPlayerEditor.OpenMedia", new IMAGE_BRUSH_SVG("icon_open_20x", Icon20x20))
74 Вызывает Set("MediaPlayerEditor.Scrubber", FSliderStyle() .SetNormalBarImage(FSlateColorBrush(FColor::White)) .SetDisabledBarImage(FSlateColorBrush(FLinearColor::Gray)) .SetNormalThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetHoveredThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetDisabledThumbImage(IMAGE_BRUSH("scrubber", FVector2D(2.0f, 10.0f))) .SetBarThickness(2.0f) )
83 Вызывает Set("MediaPlayerEditor.ViewportFont", DEFAULT_FONT("Regular", 18))
85 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-458437"></a>

## FMediaPlayerEditorStyle::~FMediaPlayerEditorStyle

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaPlayerEditorStyle.cpp, строка 89 · function

```
FMediaPlayerEditorStyle::~FMediaPlayerEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-458438"></a>

## FMediaPlayerEditorStyle::FMediaPlayerEditorStyle

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaPlayerEditorStyle.h, строка 17 · prototype

```
FMediaPlayerEditorStyle::FMediaPlayerEditorStyle()
```

[Разбор связанной реализации](symbols-0459.md#sym-458436)

Комментарий исходника

```
Default constructor.
```

<a id="sym-458439"></a>

## FMediaPlayerEditorStyle::~FMediaPlayerEditorStyle

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaPlayerEditorStyle.h, строка 20 · prototype

```
FMediaPlayerEditorStyle::~FMediaPlayerEditorStyle()
```

[Разбор связанной реализации](symbols-0459.md#sym-458437)

Комментарий исходника

```
Destructor.
```

<a id="sym-458440"></a>

## UMediaSourceRenderer::Open

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.cpp, строка 12 · function

```
UMediaTexture * UMediaSourceRenderer::Open(UMediaSource * InMediaSource)
```

AST · строки 12–61

```
14 Если ((InMediaSource != nullptr) && (InMediaSource->Validate()))
17   Если (MediaPlayer == nullptr)
19     Записывает в MediaPlayer значение NewObject<UMediaPlayer>(GetTransientPackage())
20     Вызывает MediaPlayer->OnMediaOpened.AddDynamic(this, &UMediaSourceRenderer::OnMediaOpened)
21     Вызывает MediaPlayer->OnMediaOpenFailed.AddDynamic(this, &UMediaSourceRenderer::OnMediaOpenFailed)
23   Иначе
25     Вызывает MediaPlayer->Close()
29   Если (MediaTexture == nullptr)
31     Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage())
32     Записывает в MediaTexture->NewStyleOutput значение true
34   Записывает в MediaTexture->CurrentAspectRatio значение 0.0f
35   Вызывает MediaTexture->SetMediaPlayer(MediaPlayer.Get())
36   Вызывает MediaTexture->UpdateResource()
37   Записывает в MediaSource значение InMediaSource
40   Записывает в CurrentState значение EState::Opening
41   Записывает в WatchdogTimeRemaining значение 10.0f
43   Объявляет — FMediaPlayerOptions Options;
44   Записывает в Options.PlayOnOpen значение EMediaPlayerOptionBooleanOverride::Disabled
45   Записывает в Options.Loop значение EMediaPlayerOptionBooleanOverride::Disabled
47   Записывает в Options.SeekTimeType значение EMediaPlayerOptionSeekTimeType::Ignored
49   Записывает в Options.Tracks.Audio значение -1
51   Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheEnabled(), FVariant(true))
52   Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead(), FVariant(0.2f))
53   Объявляет — bool bIsPlaying = MediaPlayer->OpenSourceWithOptions(MediaSource, Options);
54   Если (bIsPlaying == false)
56     Вызывает Close()
60 Возвращает MediaTexture.Get()
```

<a id="sym-458441"></a>

## UMediaSourceRenderer::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.cpp, строка 63 · function

```
void UMediaSourceRenderer::Tick(float DeltaTime)
```

AST · строки 63–171

```
65 Если (MediaPlayer != nullptr)
70   Записывает в DeltaTime значение FMath::Min(DeltaTime, 0.1f)
74   Если (MediaTexture->CurrentAspectRatio != 0.0f)
77     Если (MediaSource != nullptr)
79       Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
80       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(MediaSource, EmptyPropertyChangedEvent)
83     Вызывает Close()
85   Иначе
87     Выбор ветви — switch(CurrentState)
89       Ветка EState::Closed
90       Ветка EState::Errored
92         Выходит из ближайшего цикла или switch — break;
94       Ветка EState::Opening
97         Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
99           Записывает в CurrentState значение EState::TimedOut
101         Выходит из ближайшего цикла или switch — break;
103       Ветка EState::Open
106         Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
108           Записывает в CurrentState значение EState::TimedOut
109           Завершает вызов без значения
114         Объявляет — const FTimespan MediaDuration = MediaPlayer->GetDuration();
115         Если (MediaDuration > FTimespan::Zero() && MediaDuration < FTimespan::MaxValue())
118           Если (MediaPlayer->GetNumTracks(EMediaPlayerTrack::Video) <= 0 || MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, 0) < 0)
120             Записывает в CurrentState значение EState::NotSupported
122           Иначе
126             Если (MediaPlayer->SupportsSeeking())
128               Объявляет — const float kSeekPosAsDurationScale = 0.3f;
130               Объявляет — FTimespan SeekTime = MediaDuration * kSeekPosAsDurationScale;
133               Если (MediaPlayer->SupportsPlaybackTimeRange())
135                 Объявляет — TRange<FTimespan> Range = MediaPlayer->GetPlaybackTimeRange(EMediaTimeRangeType::Current);
136                 Записывает в SeekTime значение Range.GetLowerBoundValue()
137                 Если (Range.GetUpperBoundValue() < FTimespan::MaxValue())
139                   Обновляет SeekTime операцией += с (Range.GetUpperBoundValue() - Range.GetLowerBoundValue()) * kSeekPosAsDurationScale
142               Вызывает MediaPlayer->Seek(SeekTime)
144             Вызывает MediaPlayer->Play()
145             Записывает в CurrentState значение EState::Playing
146             Записывает в WatchdogTimeRemaining значение 5.0f
149         Выходит из ближайшего цикла или switch — break;
151       Ветка EState::Playing
153         Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
155           Записывает в CurrentState значение EState::TimedOut
157         Выходит из ближайшего цикла или switch — break;
159       Ветка EState::TimedOut
160       Ветка EState::NotSupported
161       Ветка EState::Failed
164         Записывает в CurrentState значение EState::Errored
165         Вызывает Close()
166         Завершает вызов без значения
```

<a id="sym-458442"></a>

## UMediaSourceRenderer::OnMediaOpened

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.cpp, строка 173 · function

```
void UMediaSourceRenderer::OnMediaOpened(FString)
```

AST · строки 173–178

```
176 Записывает в WatchdogTimeRemaining значение 1.0f
177 Записывает в CurrentState значение EState::Open
```

<a id="sym-458443"></a>

## UMediaSourceRenderer::OnMediaOpenFailed

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.cpp, строка 180 · function

```
void UMediaSourceRenderer::OnMediaOpenFailed(FString)
```

Выполняет присваивание CurrentState из EState::Failed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в CurrentState значение EState::Failed
```

<a id="sym-458444"></a>

## UMediaSourceRenderer::Close

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.cpp, строка 185 · function

```
void UMediaSourceRenderer::Close()
```

AST · строки 185–198

```
187 Если (MediaTexture != nullptr)
189   Вызывает MediaTexture->SetMediaPlayer(nullptr)
191 Если (MediaPlayer != nullptr)
193   Вызывает MediaPlayer->Close()
194   Записывает в MediaPlayer значение nullptr
196 Записывает в CurrentState значение EState::Closed
197 Записывает в WatchdogTimeRemaining значение 0.0f
```

<a id="sym-458445"></a>

## UMediaSourceRenderer::Open

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.h, строка 25 · prototype

```
UMediaTexture * UMediaSourceRenderer::Open(UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0459.md#sym-458440)

Комментарий исходника

```
IMediaSourceRendererInterface interface
```

<a id="sym-458446"></a>

## UMediaSourceRenderer::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.h, строка 28 · prototype

```
void UMediaSourceRenderer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458441)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-458447"></a>

## UMediaSourceRenderer::GetStatId

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.h, строка 29 · function

```
TStatId UMediaSourceRenderer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMediaSourceRenderer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMediaSourceRenderer, STATGROUP_Tickables)
```

<a id="sym-458448"></a>

## UMediaSourceRenderer::Close

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.h, строка 36 · prototype

```
void UMediaSourceRenderer::Close()
```

[Разбор связанной реализации](symbols-0459.md#sym-458444)

Комментарий исходника

```
Cleans everything up.
The media textue will remain so it can be used/reused.
```

<a id="sym-458449"></a>

## UMediaSourceRenderer::OnMediaOpened

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.h, строка 64 · prototype

```
void UMediaSourceRenderer::OnMediaOpened(FString InURL)
```

[Разбор связанной реализации](symbols-0459.md#sym-458442)

<a id="sym-458450"></a>

## UMediaSourceRenderer::OnMediaOpenFailed

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceRenderer.h, строка 66 · prototype

```
void UMediaSourceRenderer::OnMediaOpenFailed(FString InURL)
```

[Разбор связанной реализации](symbols-0459.md#sym-458443)

<a id="sym-458451"></a>

## UMediaSourceThumbnailRenderer::CanVisualizeAsset

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.cpp, строка 10 · function

```
bool UMediaSourceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 10–14

```
13 Возвращает GetThumbnailTextureFromObject(Object) != nullptr
```

<a id="sym-458452"></a>

## UMediaSourceThumbnailRenderer::GetThumbnailSize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.cpp, строка 16 · function

```
void UMediaSourceThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 16–29

```
18 Объявляет — UTexture* ObjectTexture = GetThumbnailTextureFromObject(Object);
19 Если (ObjectTexture != nullptr)
21   Записывает в OutWidth значение static_cast<uint32>(Zoom * ObjectTexture->GetSurfaceWidth())
22   Записывает в OutHeight значение static_cast<uint32>(Zoom * ObjectTexture->GetSurfaceHeight())
24 Иначе
26   Записывает в OutWidth значение 0
27   Записывает в OutHeight значение 0
```

<a id="sym-458453"></a>

## UMediaSourceThumbnailRenderer::Draw

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.cpp, строка 31 · function

```
void UMediaSourceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 31–38

```
33 Объявляет — UTexture* ObjectTexture = GetThumbnailTextureFromObject(Object);
34 Если (ObjectTexture != nullptr)
36   Вызывает Super::Draw(ObjectTexture, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-458454"></a>

## UMediaSourceThumbnailRenderer::GetThumbnailTextureFromObject

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.cpp, строка 40 · function

```
UTexture * UMediaSourceThumbnailRenderer::GetThumbnailTextureFromObject(UObject * Object) const
```

AST · строки 40–50

```
42 Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(Object);
43 Если (MediaSource != nullptr)
45   Объявляет — UTexture* Texture = MediaSource->GetThumbnail();
46   Возвращает Texture
49 Возвращает nullptr
```

<a id="sym-458455"></a>

## UMediaSourceThumbnailRenderer::CanVisualizeAsset

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.h, строка 22 · prototype

```
bool UMediaSourceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0459.md#sym-458451)

Комментарий исходника

```
UThumbnailRenderer interface.
```

<a id="sym-458456"></a>

## UMediaSourceThumbnailRenderer::GetThumbnailSize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.h, строка 23 · prototype

```
void UMediaSourceThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458452)

<a id="sym-458457"></a>

## UMediaSourceThumbnailRenderer::Draw

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.h, строка 24 · prototype

```
void UMediaSourceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0459.md#sym-458453)

<a id="sym-458458"></a>

## UMediaSourceThumbnailRenderer::GetThumbnailTextureFromObject

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Shared/MediaSourceThumbnailRenderer.h, строка 31 · prototype

```
UTexture * UMediaSourceThumbnailRenderer::GetThumbnailTextureFromObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458454)

Комментарий исходника

```
Gets the thumnbail from the object if the object is a media source.
```

<a id="sym-458459"></a>

## FMediaPlayerEditorToolkit::FMediaPlayerEditorToolkit

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 32 · function

```
FMediaPlayerEditorToolkit::FMediaPlayerEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 32–34

```
33 Инициализирует — : FMediaPlayerEditorToolkitMediaPlayerBase(InStyle)
34 Пустое тело функции.
```

<a id="sym-458460"></a>

## FMediaPlayerEditorToolkit::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 36 · function

```
void FMediaPlayerEditorToolkit::Initialize(UMediaPlayer * InMediaPlayer,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 36–52

```
38 Записывает в MediaPlayer значение InMediaPlayer
40 Если (MediaPlayer == nullptr)
42   Завершает вызов без значения
46 Вызывает MediaPlayer->SetFlags(RF_Transactional)
48 Вызывает FMediaPlayerEditorToolkitMediaPlayerBase::Initialize(InMediaPlayer, MediaPlayerEditorToolkit::AppIdentifier, InMode, InToolkitHost)
```

<a id="sym-458461"></a>

## FMediaPlayerEditorToolkit::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 54 · function

```
TSharedRef<FTabManager::FLayout> FMediaPlayerEditorToolkit::CreateLayout()
```

AST · строки 54–106

```
56 Возвращает FTabManager::NewLayout("Standalone_MediaPlayerEditor_v11") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( // viewer FTabManager::NewStack() ->AddTab(MediaPlayerEditorToolkit::ViewerTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.6f) ) ->Split ( // media library FTabManager::NewStack() ->AddTab(MediaPlayerEditorToolkit::MediaTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.3f) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.33f) ->Split ( // playlist FTabManager::NewStack() ->AddTab(MediaPlayerEditorToolkit::PlaylistTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.5f) ) ->Split ( // details, info, stats FTabManager::NewStack() ->AddTab(MediaPlayerEditorToolkit::DetailsTabId, ETabState::OpenedTab) ->AddTab(MediaPlayerEditorToolkit::InfoTabId, ETabState::OpenedTab) ->AddTab(MediaPlayerEditorToolkit::StatsTabId, ETabState::ClosedTab) ->SetForegroundTab(MediaPlayerEditorToolkit::DetailsTabId) ->SetSizeCoefficient(0.5f) ) ) )
```

<a id="sym-458462"></a>

## FMediaPlayerEditorToolkit::OnClose

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 108 · function

```
void FMediaPlayerEditorToolkit::OnClose()
```

AST · строки 108–114

```
110 Если (MediaPlayer != nullptr)
112   Вызывает MediaPlayer->Close()
```

<a id="sym-458463"></a>

## FMediaPlayerEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 116 · function

```
void FMediaPlayerEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 116–152

```
118 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MediaPlayerEditor", "Media Player Editor"))
119 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
121 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
123 Вызывает InTabManager->RegisterTabSpawner(MediaPlayerEditorToolkit::DetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, MediaPlayerEditorToolkit::DetailsTabId)) .SetDisplayName(LOCTEXT("DetailsTabName", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
128 Вызывает InTabManager->RegisterTabSpawner(MediaPlayerEditorToolkit::InfoTabId, FOnSpawnTab::CreateSP(this, &FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, MediaPlayerEditorToolkit::InfoTabId)) .SetDisplayName(LOCTEXT("InfoTabName", "Info")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Info"))
133 Вызывает InTabManager->RegisterTabSpawner(MediaPlayerEditorToolkit::MediaTabId, FOnSpawnTab::CreateSP(this, &FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, MediaPlayerEditorToolkit::MediaTabId)) .SetDisplayName(LOCTEXT("MediaTabName", "Media Library")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Media"))
138 Вызывает InTabManager->RegisterTabSpawner(MediaPlayerEditorToolkit::ViewerTabId, FOnSpawnTab::CreateSP(this, &FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, MediaPlayerEditorToolkit::ViewerTabId)) .SetDisplayName(LOCTEXT("PlayerTabName", "Player")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Player"))
143 Вызывает InTabManager->RegisterTabSpawner(MediaPlayerEditorToolkit::PlaylistTabId, FOnSpawnTab::CreateSP(this, &FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, MediaPlayerEditorToolkit::PlaylistTabId)) .SetDisplayName(LOCTEXT("PlaylistTabName", "Playlist")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Playlist"))
148 Вызывает InTabManager->RegisterTabSpawner(MediaPlayerEditorToolkit::StatsTabId, FOnSpawnTab::CreateSP(this, &FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, MediaPlayerEditorToolkit::StatsTabId)) .SetDisplayName(LOCTEXT("StatsTabName", "Stats")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Stats"))
```

<a id="sym-458464"></a>

## FMediaPlayerEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 154 · function

```
void FMediaPlayerEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 154–164

```
156 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
158 Вызывает InTabManager->UnregisterTabSpawner(MediaPlayerEditorToolkit::ViewerTabId)
159 Вызывает InTabManager->UnregisterTabSpawner(MediaPlayerEditorToolkit::StatsTabId)
160 Вызывает InTabManager->UnregisterTabSpawner(MediaPlayerEditorToolkit::PlaylistTabId)
161 Вызывает InTabManager->UnregisterTabSpawner(MediaPlayerEditorToolkit::MediaTabId)
162 Вызывает InTabManager->UnregisterTabSpawner(MediaPlayerEditorToolkit::InfoTabId)
163 Вызывает InTabManager->UnregisterTabSpawner(MediaPlayerEditorToolkit::DetailsTabId)
```

<a id="sym-458465"></a>

## FMediaPlayerEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 166 · function

```
FText FMediaPlayerEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Media Player Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает LOCTEXT("AppLabel", "Media Player Editor")
```

<a id="sym-458466"></a>

## FMediaPlayerEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 171 · function

```
FName FMediaPlayerEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MediaPlayerEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FName("MediaPlayerEditor")
```

<a id="sym-458467"></a>

## FMediaPlayerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 176 · function

```
FString FMediaPlayerEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 176–179

```
178 Возвращает LOCTEXT("WorldCentricTabPrefix", "MediaPlayer ").ToString()
```

<a id="sym-458468"></a>

## FMediaPlayerEditorToolkit::ExtendToolBar

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 182 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMediaPlayerEditorToolkit::ExtendToolBar()
```

AST · строки 182–208

```
184 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShared<FExtender>();
186 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda( [this](FToolBarBuilder& ToolbarBuilder) { using namespace MediaPlayerEditor::MediaImage; ToolbarBuilder.BeginSection("TextureControls"); { ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Red, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Green, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Blue, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Alpha, ToolkitCommands)); } ToolbarBuilder.EndSection(); } ) )
207 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-458469"></a>

## FMediaPlayerEditorToolkit::ExtendToolBar::__anon58a14a480102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 192 · function

```
FMediaPlayerEditorToolkit::ExtendToolBar::__anon58a14a480102(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 192–203

```
191 Захват лямбды — [this]
193 Объявляет — using namespace MediaPlayerEditor::MediaImage;
195 Вызывает ToolbarBuilder.BeginSection("TextureControls")
197 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Red, ToolkitCommands))
198 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Green, ToolkitCommands))
199 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Blue, ToolkitCommands))
200 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Alpha, ToolkitCommands))
202 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-458470"></a>

## FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.cpp, строка 211 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 211–246

```
213 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
215 Если (TabIdentifier == MediaPlayerEditorToolkit::DetailsTabId)
217   Записывает в TabWidget значение SNew(SMediaPlayerEditorDetails, *MediaPlayer, Style)
219 Иначе
219   Если (TabIdentifier == MediaPlayerEditorToolkit::InfoTabId)
221     Записывает в TabWidget значение SNew(SMediaPlayerEditorInfo, *MediaPlayer, Style)
223   Иначе
223     Если (TabIdentifier == MediaPlayerEditorToolkit::MediaTabId)
225       Записывает в TabWidget значение SNew(SMediaPlayerEditorMedia, *MediaPlayer, Style)
227     Иначе
227       Если (TabIdentifier == MediaPlayerEditorToolkit::PlaylistTabId)
229         Записывает в TabWidget значение SNew(SMediaPlayerEditorPlaylist, *MediaPlayer, Style)
231       Иначе
231         Если (TabIdentifier == MediaPlayerEditorToolkit::StatsTabId)
233           Записывает в TabWidget значение SNew(SMediaPlayerEditorStats, *MediaPlayer, Style)
235         Иначе
235           Если (TabIdentifier == MediaPlayerEditorToolkit::ViewerTabId)
237             Записывает в TabWidget значение SAssignNew(Viewer, SMediaPlayerEditorViewer, *MediaPlayer, nullptr, Style, true) .Commands(ToolkitCommands)
241 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-458471"></a>

## FMediaPlayerEditorToolkit::FMediaPlayerEditorToolkit

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 23 · prototype

```
FMediaPlayerEditorToolkit::FMediaPlayerEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458459)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-458472"></a>

## FMediaPlayerEditorToolkit::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 32 · prototype

```
void FMediaPlayerEditorToolkit::Initialize(UMediaPlayer * InMediaPlayer,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0459.md#sym-458460)

Комментарий исходника

```
Initializes the editor tool kit.

@param InMediaPlayer The UMediaPlayer asset to edit.
@param InMode The mode to create the toolkit in.
@param InToolkitHost The toolkit host.
```

<a id="sym-458473"></a>

## FMediaPlayerEditorToolkit::OnClose

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 35 · prototype

```
void FMediaPlayerEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0459.md#sym-458462)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-458474"></a>

## FMediaPlayerEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 36 · prototype

```
void FMediaPlayerEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458463)

<a id="sym-458475"></a>

## FMediaPlayerEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 37 · prototype

```
void FMediaPlayerEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458464)

<a id="sym-458476"></a>

## FMediaPlayerEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 41 · prototype

```
FText FMediaPlayerEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458465)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-458477"></a>

## FMediaPlayerEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 42 · prototype

```
FName FMediaPlayerEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458466)

<a id="sym-458478"></a>

## FMediaPlayerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 43 · prototype

```
FString FMediaPlayerEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458467)

<a id="sym-458479"></a>

## FMediaPlayerEditorToolkit::GetReferencerName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 47 · function

```
FString FMediaPlayerEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaPlayerEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("FMediaPlayerEditorToolkit")
```

<a id="sym-458480"></a>

## FMediaPlayerEditorToolkit::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 55 · prototype

```
TSharedRef<FTabManager::FLayout> FMediaPlayerEditorToolkit::CreateLayout()
```

[Разбор связанной реализации](symbols-0459.md#sym-458461)

Комментарий исходника

```
~ Begin FMediaPlayerToolkitBase
```

<a id="sym-458481"></a>

## FMediaPlayerEditorToolkit::ExtendToolBar

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 56 · prototype

```
void FMediaPlayerEditorToolkit::ExtendToolBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-458482"></a>

## FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkit.h, строка 61 · prototype

```
TSharedRef<SDockTab> FMediaPlayerEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-458483"></a>

## FMediaPlayerEditorToolkitBase::FMediaPlayerEditorToolkitBase

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 8 · function

```
FMediaPlayerEditorToolkitBase::FMediaPlayerEditorToolkitBase(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 8–11

```
9 Инициализирует — : Style(InStyle)
10 Пустое тело функции.
```

<a id="sym-458484"></a>

## FMediaPlayerEditorToolkitBase::~FMediaPlayerEditorToolkitBase

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 13 · function

```
FMediaPlayerEditorToolkitBase::~FMediaPlayerEditorToolkitBase()
```

AST · строки 13–22

```
15 Вызывает FReimportManager::Instance()->OnPreReimport().RemoveAll(this)
16 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
18 Если (GEditor)
20   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-458485"></a>

## FMediaPlayerEditorToolkitBase::GetDocumentationLink

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 24 · function

```
FString FMediaPlayerEditorToolkitBase::GetDocumentationLink() const
```

AST · строки 24–27

```
26 Возвращает FString(TEXT("WorkingWithMedia/IntegratingMedia/MediaFramework"))
```

<a id="sym-458486"></a>

## FMediaPlayerEditorToolkitBase::GetWorldCentricTabColorScale

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 29 · function

```
FLinearColor FMediaPlayerEditorToolkitBase::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-458487"></a>

## FMediaPlayerEditorToolkitBase::PostUndo

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 34 · function

```
void FMediaPlayerEditorToolkitBase::PostUndo(bool bSuccess)
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-458488"></a>

## FMediaPlayerEditorToolkitBase::PostRedo

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 39 · function

```
void FMediaPlayerEditorToolkitBase::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает PostUndo(bSuccess)
```

<a id="sym-458489"></a>

## FMediaPlayerEditorToolkitBase::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.cpp, строка 44 · function

```
void FMediaPlayerEditorToolkitBase::Initialize(UObject * InAsset,FName InAppIdentifier,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 44–64

```
46 Вызывает GEditor->RegisterForUndo(this)
48 Вызывает BindCommands()
50 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = CreateLayout();
52 Вызывает FAssetEditorToolkit::InitAssetEditor( InMode, InToolkitHost, InAppIdentifier, Layout, /* bCreateDefaultStandaloneMenu */ true, /* bCreateDefaultToolbar */ true, InAsset )
62 Вызывает ExtendToolBar()
63 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-458490"></a>

## FMediaPlayerEditorToolkitBase::FMediaPlayerEditorToolkitBase

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 25 · prototype

```
FMediaPlayerEditorToolkitBase::FMediaPlayerEditorToolkitBase(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458483)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-458491"></a>

## FMediaPlayerEditorToolkitBase::~FMediaPlayerEditorToolkitBase

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 28 · prototype

```
FMediaPlayerEditorToolkitBase::~FMediaPlayerEditorToolkitBase()
```

[Разбор связанной реализации](symbols-0459.md#sym-458484)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-458492"></a>

## FMediaPlayerEditorToolkitBase::GetDocumentationLink

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 31 · prototype

```
FString FMediaPlayerEditorToolkitBase::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458485)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-458493"></a>

## FMediaPlayerEditorToolkitBase::GetWorldCentricTabColorScale

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 35 · prototype

```
FLinearColor FMediaPlayerEditorToolkitBase::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458486)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-458494"></a>

## FMediaPlayerEditorToolkitBase::PostUndo

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 39 · prototype

```
void FMediaPlayerEditorToolkitBase::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0459.md#sym-458487)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-458495"></a>

## FMediaPlayerEditorToolkitBase::PostRedo

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 40 · prototype

```
void FMediaPlayerEditorToolkitBase::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0459.md#sym-458488)

<a id="sym-458496"></a>

## FMediaPlayerEditorToolkitBase::BindCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 48 · function

```
void FMediaPlayerEditorToolkitBase::BindCommands()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-458497"></a>

## FMediaPlayerEditorToolkitBase::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 51 · prototype

```
TSharedRef<FTabManager::FLayout> FMediaPlayerEditorToolkitBase::CreateLayout()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458498"></a>

## FMediaPlayerEditorToolkitBase::ExtendToolBar

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 54 · function

```
void FMediaPlayerEditorToolkitBase::ExtendToolBar()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-458499"></a>

## FMediaPlayerEditorToolkitBase::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitBase.h, строка 64 · prototype

```
void FMediaPlayerEditorToolkitBase::Initialize(UObject * InAsset,FName InAppIdentifier,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0459.md#sym-458489)

Комментарий исходника

```
Initializes the editor tool kit.

@param InAsset The object this toolkit is editing.
@param InAppIdentifier The identifier for this specific toolkit.
@param InMode The mode to create the toolkit in.
@param InToolkitHost The toolkit host.
```

<a id="sym-458500"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::FMediaPlayerEditorToolkitMediaPlayerBase

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 14 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::FMediaPlayerEditorToolkitMediaPlayerBase(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 14–18

```
15 Инициализирует — : FMediaPlayerEditorToolkitBase(InStyle) , MediaPlayer(nullptr)
17 Пустое тело функции.
```

<a id="sym-458501"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 20 · function

```
MediaPlayerEditor::MediaImage::ETextureChannelMask FMediaPlayerEditorToolkitMediaPlayerBase::GetChannelMask() const
```

AST · строки 20–28

```
22 Если (Viewer.IsValid())
24   Возвращает Viewer->GetChannelMask()
27 Возвращает MediaPlayerEditor::MediaImage::ETextureChannelMask::RGBA
```

<a id="sym-458502"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::IsChannelMasked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 30 · function

```
bool FMediaPlayerEditorToolkitMediaPlayerBase::IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel) const
```

AST · строки 30–38

```
32 Если (Viewer.IsValid())
34   Возвращает Viewer->IsChannelMasked(InChannel)
37 Возвращает true
```

<a id="sym-458503"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::ToggleChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 40 · function

```
void FMediaPlayerEditorToolkitMediaPlayerBase::ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannelToToggle)
```

AST · строки 40–46

```
42 Если (Viewer.IsValid())
44   Вызывает Viewer->ToggleChannelMask(InChannelToToggle)
```

<a id="sym-458504"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 48 · function

```
void FMediaPlayerEditorToolkitMediaPlayerBase::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

AST · строки 48–54

```
50 Если (Viewer.IsValid())
52   Вызывает Viewer->SetChannelMask(InMask)
```

<a id="sym-458505"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::OnClose

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 56 · function

```
void FMediaPlayerEditorToolkitMediaPlayerBase::OnClose()
```

AST · строки 56–62

```
58 Если (MediaPlayer != nullptr)
60   Вызывает MediaPlayer->Close()
```

<a id="sym-458506"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::AddReferencedObjects

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 64 · function

```
void FMediaPlayerEditorToolkitMediaPlayerBase::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами MediaPlayer. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает InCollector.AddReferencedObject(MediaPlayer)
```

<a id="sym-458507"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::GetForwardRate

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 69 · function

```
float FMediaPlayerEditorToolkitMediaPlayerBase::GetForwardRate() const
```

AST · строки 69–79

```
71 Объявляет — float Rate = MediaPlayer->GetRate();
73 Если (Rate < 1.0f)
75   Записывает в Rate значение 1.0f
78 Возвращает 2 * Rate
```

<a id="sym-458508"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::GetReverseRate

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 81 · function

```
float FMediaPlayerEditorToolkitMediaPlayerBase::GetReverseRate() const
```

AST · строки 81–91

```
83 Объявляет — float Rate = MediaPlayer->GetRate();
85 Если (Rate > -1.0f)
87   Возвращает -1.0f
90 Возвращает 2 * Rate
```

<a id="sym-458509"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 93 · function

```
void FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands()
```

AST · строки 93–252

```
95 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
97 Вызывает ToolkitCommands->MapAction( Commands.CloseMedia, FExecuteAction::CreateLambda([this] { MediaPlayer->Close(); }), FCanExecuteAction::CreateLambda([this] { return !MediaPlayer->GetUrl().IsEmpty(); }) )
103 Вызывает ToolkitCommands->MapAction( Commands.ForwardMedia, FExecuteAction::CreateLambda([this] { MediaPlayer->SetRate(GetForwardRate()); }), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->SupportsRate(GetForwardRate(), false); }) )
109 Вызывает ToolkitCommands->MapAction( Commands.PlayReverseMedia, FExecuteAction::CreateLambda([this] { MediaPlayer->SetRate(-1.f); }), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true) && (!MediaPlayer->IsPlaying() || (MediaPlayer->GetRate() != -1.0f)); }) )
115 Вызывает ToolkitCommands->MapAction( Commands.NextMedia, FExecuteAction::CreateLambda([this]{ MediaPlayer->Next(); }), FCanExecuteAction::CreateLambda([this]{ return (MediaPlayer->GetPlaylistRef().Num() > 1); }) )
121 Вызывает ToolkitCommands->MapAction( Commands.PauseMedia, FExecuteAction::CreateLambda([this]{ MediaPlayer->Pause(); }), FCanExecuteAction::CreateLambda([this]{ return MediaPlayer->CanPause() && !MediaPlayer->IsPaused(); }) )
127 Вызывает ToolkitCommands->MapAction( Commands.PlayMedia, FExecuteAction::CreateLambda([this]{ MediaPlayer->Play(); }), FCanExecuteAction::CreateLambda([this]{ return MediaPlayer->IsReady() && (!MediaPlayer->IsPlaying() || (MediaPlayer->GetRate() != 1.0f)); }) )
133 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayPauseMedia, FExecuteAction::CreateLambda( [this] { if (MediaPlayer->IsPlaying()) { MediaPlayer->Pause(); } else { MediaPlayer->Play(); } }), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && (MediaPlayer->IsPlaying() || MediaPlayer->GetRate() != 1.f); }) )
150 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayReversePauseMedia, FExecuteAction::CreateLambda( [this] { if (MediaPlayer->IsPlaying()) { MediaPlayer->Pause(); } else { MediaPlayer->SetRate(-1.f); } }), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true) && (MediaPlayer->IsPlaying() || MediaPlayer->GetRate() != -1.f ); }) )
167 Вызывает ToolkitCommands->MapAction( Commands.PreviousMedia, FExecuteAction::CreateLambda([this]{ MediaPlayer->Previous(); }), FCanExecuteAction::CreateLambda([this]{ return (MediaPlayer->GetPlaylistRef().Num() > 1); }) )
173 Вызывает ToolkitCommands->MapAction( Commands.ReverseMedia, FExecuteAction::CreateLambda([this] { MediaPlayer->SetRate(GetReverseRate()); }), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->SupportsRate(GetReverseRate(), false); }) )
179 Вызывает ToolkitCommands->MapAction( Commands.RewindMedia, FExecuteAction::CreateLambda([this]{ MediaPlayer->Rewind(); }), FCanExecuteAction::CreateLambda([this]{ return MediaPlayer->IsReady() && MediaPlayer->SupportsSeeking() && MediaPlayer->GetTime() > FTimespan::Zero(); }) )
185 Вызывает ToolkitCommands->MapAction( Commands.JumpToEndMedia, FExecuteAction::CreateLambda([this] { MediaPlayer->Seek(MediaPlayer->GetDuration()); }), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->SupportsSeeking(); }) )
191 Объявляет — static const FTimespan TenSeconds = FTimespan::FromSeconds(10.f);
193 Вызывает ToolkitCommands->MapAction( Commands.StepBackwardMedia, FExecuteAction::CreateLambda([this] { // TODO: Convert to underlying media player command when framework support is added. const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE); if (!FMath::IsNearlyZero(FrameRate)) { MediaPlayer->Seek(MediaPlayer->GetTime() - FTimespan::FromSeconds(1.f / FrameRate)); } } ), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->IsPaused() && MediaPlayer->SupportsSeeking(); }) )
209 Вызывает ToolkitCommands->MapAction( Commands.StepForwardMedia, FExecuteAction::CreateLambda([this] { // TODO: Convert to underlying media player command when framework support is added. const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE); if (!FMath::IsNearlyZero(FrameRate)) { MediaPlayer->Seek(MediaPlayer->GetTime() + FTimespan::FromSeconds(1.f / FrameRate)); } } ), FCanExecuteAction::CreateLambda([this] { return MediaPlayer->IsReady() && MediaPlayer->IsPaused() && MediaPlayer->SupportsSeeking(); }) )
225 Вызывает ToolkitCommands->MapAction( Commands.ToggledRedTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red); }) )
232 Вызывает ToolkitCommands->MapAction( Commands.ToggledGreenTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green); }) )
239 Вызывает ToolkitCommands->MapAction( Commands.ToggledBlueTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue); }) )
246 Вызывает ToolkitCommands->MapAction( Commands.ToggledAlphaTextureChannel, FExecuteAction::CreateLambda([this] { ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha); }), FCanExecuteAction::CreateLambda([this] { return Viewer.IsValid(); }), FIsActionChecked::CreateLambda([this] { return IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha); }) )
```

<a id="sym-458510"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 99 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00102
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Вызывает MediaPlayer->Close()
```

<a id="sym-458511"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 100 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00202
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Возвращает !MediaPlayer->GetUrl().IsEmpty()
```

<a id="sym-458512"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 105 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00302
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Вызывает MediaPlayer->SetRate(GetForwardRate())
```

<a id="sym-458513"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 106 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00402
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsRate(GetForwardRate(), false)
```

<a id="sym-458514"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 111 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00502
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Вызывает MediaPlayer->SetRate(-1.f)
```

<a id="sym-458515"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 112 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00602
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true) && (!MediaPlayer->IsPlaying() || (MediaPlayer->GetRate() != -1.0f))
```

<a id="sym-458516"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 117 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00702
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Вызывает MediaPlayer->Next()
```

<a id="sym-458517"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 118 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00802
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Возвращает (MediaPlayer->GetPlaylistRef().Num() > 1)
```

<a id="sym-458518"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00902

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 123 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00902
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Вызывает MediaPlayer->Pause()
```

<a id="sym-458519"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00a02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 124 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00a02
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Возвращает MediaPlayer->CanPause() && !MediaPlayer->IsPaused()
```

<a id="sym-458520"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00b02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 129 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00b02
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Вызывает MediaPlayer->Play()
```

<a id="sym-458521"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00c02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 130 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00c02
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Возвращает MediaPlayer->IsReady() && (!MediaPlayer->IsPlaying() || (MediaPlayer->GetRate() != 1.0f))
```

<a id="sym-458522"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00d02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 137 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00d02
```

Лямбда AST · строки 137–146

```
136 Захват лямбды — [this]
138 Если (MediaPlayer->IsPlaying())
140   Вызывает MediaPlayer->Pause()
142 Иначе
144   Вызывает MediaPlayer->Play()
```

<a id="sym-458523"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00e02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 147 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00e02
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Возвращает MediaPlayer->IsReady() && (MediaPlayer->IsPlaying() || MediaPlayer->GetRate() != 1.f)
```

<a id="sym-458524"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00f02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 154 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d00f02
```

Лямбда AST · строки 154–163

```
153 Захват лямбды — [this]
155 Если (MediaPlayer->IsPlaying())
157   Вызывает MediaPlayer->Pause()
159 Иначе
161   Вызывает MediaPlayer->SetRate(-1.f)
```

<a id="sym-458525"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01002

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 164 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01002
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [this]
164 Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsRate(-1.f, /* Unthinned */ true) && (MediaPlayer->IsPlaying() || MediaPlayer->GetRate() != -1.f )
```

<a id="sym-458526"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 169 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01102
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Вызывает MediaPlayer->Previous()
```

<a id="sym-458527"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 170 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01202
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [this]
170 Возвращает (MediaPlayer->GetPlaylistRef().Num() > 1)
```

<a id="sym-458528"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 175 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01302
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Вызывает MediaPlayer->SetRate(GetReverseRate())
```

<a id="sym-458529"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 176 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01402
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsRate(GetReverseRate(), false)
```

<a id="sym-458530"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 181 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01502
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Вызывает MediaPlayer->Rewind()
```

<a id="sym-458531"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 182 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01602
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [this]
182 Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsSeeking() && MediaPlayer->GetTime() > FTimespan::Zero()
```

<a id="sym-458532"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 187 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01702
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [this]
187 Вызывает MediaPlayer->Seek(MediaPlayer->GetDuration())
```

<a id="sym-458533"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 188 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01802
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [this]
188 Возвращает MediaPlayer->IsReady() && MediaPlayer->SupportsSeeking()
```

<a id="sym-458534"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01902

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 196 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01902
```

Лямбда AST · строки 196–204

```
195 Захват лямбды — [this]
198 Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
200 Если (!FMath::IsNearlyZero(FrameRate))
202   Вызывает MediaPlayer->Seek(MediaPlayer->GetTime() - FTimespan::FromSeconds(1.f / FrameRate))
```

<a id="sym-458535"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01a02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 206 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01a02
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [this]
206 Возвращает MediaPlayer->IsReady() && MediaPlayer->IsPaused() && MediaPlayer->SupportsSeeking()
```

<a id="sym-458536"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01b02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 212 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01b02
```

Лямбда AST · строки 212–220

```
211 Захват лямбды — [this]
214 Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
216 Если (!FMath::IsNearlyZero(FrameRate))
218   Вызывает MediaPlayer->Seek(MediaPlayer->GetTime() + FTimespan::FromSeconds(1.f / FrameRate))
```

<a id="sym-458537"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01c02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 222 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01c02
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Возвращает MediaPlayer->IsReady() && MediaPlayer->IsPaused() && MediaPlayer->SupportsSeeking()
```

<a id="sym-458538"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01d02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 227 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01d02
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [this]
227 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red)
```

<a id="sym-458539"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01e02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 228 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01e02
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает Viewer.IsValid()
```

<a id="sym-458540"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01f02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 229 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d01f02
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [this]
229 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Red)
```

<a id="sym-458541"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02002

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 234 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02002
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green)
```

<a id="sym-458542"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 235 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02102
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Возвращает Viewer.IsValid()
```

<a id="sym-458543"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 236 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02202
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [this]
236 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Green)
```

<a id="sym-458544"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 241 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02302
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue)
```

<a id="sym-458545"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 242 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02402
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает Viewer.IsValid()
```

<a id="sym-458546"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 243 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02502
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Blue)
```

<a id="sym-458547"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 248 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02602
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Вызывает ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha)
```

<a id="sym-458548"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 249 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02702
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Возвращает Viewer.IsValid()
```

<a id="sym-458549"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.cpp, строка 250 · function

```
FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands::__anon177cb2d02802
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [this]
250 Возвращает IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask::Alpha)
```

<a id="sym-458550"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::FMediaPlayerEditorToolkitMediaPlayerBase

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 27 · prototype

```
FMediaPlayerEditorToolkitMediaPlayerBase::FMediaPlayerEditorToolkitMediaPlayerBase(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458500)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-458551"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 32 · prototype

```
MediaPlayerEditor::MediaImage::ETextureChannelMask FMediaPlayerEditorToolkitMediaPlayerBase::GetChannelMask() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458501)

Комментарий исходника

```
Returns the active mask.
```

<a id="sym-458552"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::IsChannelMasked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 37 · prototype

```
bool FMediaPlayerEditorToolkitMediaPlayerBase::IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458502)

Комментарий исходника

```
Returns true if all the given channel mask is enabled.
```

<a id="sym-458553"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 46 · prototype

```
void FMediaPlayerEditorToolkitMediaPlayerBase::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

[Разбор связанной реализации](symbols-0459.md#sym-458504)

Комментарий исходника

```
Sets a channel-based mask for the image.

If only a single channel is displayed, it will show in greyscale.

@param InMask to display.
```

<a id="sym-458554"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::ToggleChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 51 · prototype

```
void FMediaPlayerEditorToolkitMediaPlayerBase::ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannelToToggle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458503)

Комментарий исходника

```
Toggles the given mask in the channel mask.
```

<a id="sym-458555"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::OnClose

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 54 · prototype

```
void FMediaPlayerEditorToolkitMediaPlayerBase::OnClose()
```

[Разбор связанной реализации](symbols-0459.md#sym-458505)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-458556"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::AddReferencedObjects

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 58 · prototype

```
void FMediaPlayerEditorToolkitMediaPlayerBase::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0459.md#sym-458506)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-458557"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::GetForwardRate

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 73 · prototype

```
float FMediaPlayerEditorToolkitMediaPlayerBase::GetForwardRate() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458507)

Комментарий исходника

```
Gets the playback rate for fast forward.

@return Forward playback rate.
```

<a id="sym-458558"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::GetReverseRate

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 80 · prototype

```
float FMediaPlayerEditorToolkitMediaPlayerBase::GetReverseRate() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458508)

Комментарий исходника

```
Gets the playback rate for reverse.

@return Reverse playback rate.
```

<a id="sym-458559"></a>

## FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlayerEditorToolkitMediaPlayerBase.h, строка 83 · prototype

```
void FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands()
```

[Разбор связанной реализации](symbols-0459.md#sym-458509)

Комментарий исходника

```
~ Begin FMediaPlayerEditorToolkitBase
```

<a id="sym-458560"></a>

## FMediaPlaylistEditorToolkit::FMediaPlaylistEditorToolkit

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 20 · function

```
FMediaPlaylistEditorToolkit::FMediaPlaylistEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 20–23

```
21 Инициализирует — : FMediaPlayerEditorToolkitBase(InStyle) , MediaPlaylist(nullptr)
23 Пустое тело функции.
```

<a id="sym-458561"></a>

## FMediaPlaylistEditorToolkit::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 25 · function

```
void FMediaPlaylistEditorToolkit::Initialize(UMediaPlaylist * InMediaPlaylist,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 25–43

```
27 Записывает в MediaPlaylist значение InMediaPlaylist
29 Если (MediaPlaylist == nullptr)
31   Завершает вызов без значения
35 Вызывает MediaPlaylist->SetFlags(RF_Transactional)
37 Вызывает FMediaPlayerEditorToolkitBase::Initialize( InMediaPlaylist, MediaPlaylistEditorToolkit::AppIdentifier, InMode, InToolkitHost )
```

<a id="sym-458562"></a>

## FMediaPlaylistEditorToolkit::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 45 · function

```
TSharedRef<FTabManager::FLayout> FMediaPlaylistEditorToolkit::CreateLayout()
```

AST · строки 45–68

```
47 Возвращает FTabManager::NewLayout("Standalone_MediaPlaylistEditor_v3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( // details FTabManager::NewStack() ->AddTab(MediaPlaylistEditorToolkit::DetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.45f) ) ->Split ( // media library FTabManager::NewStack() ->AddTab(MediaPlaylistEditorToolkit::MediaTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.45f) ) )
```

<a id="sym-458563"></a>

## FMediaPlaylistEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 70 · function

```
void FMediaPlaylistEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 70–86

```
72 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MediaPlaylistEditor", "Media Player Editor"))
73 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
75 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
77 Вызывает InTabManager->RegisterTabSpawner(MediaPlaylistEditorToolkit::DetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaPlaylistEditorToolkit::HandleTabManagerSpawnTab, MediaPlaylistEditorToolkit::DetailsTabId)) .SetDisplayName(LOCTEXT("DetailsTabName", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
82 Вызывает InTabManager->RegisterTabSpawner(MediaPlaylistEditorToolkit::MediaTabId, FOnSpawnTab::CreateSP(this, &FMediaPlaylistEditorToolkit::HandleTabManagerSpawnTab, MediaPlaylistEditorToolkit::MediaTabId)) .SetDisplayName(LOCTEXT("MediaTabName", "Media Library")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Media"))
```

<a id="sym-458564"></a>

## FMediaPlaylistEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 88 · function

```
void FMediaPlaylistEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 88–94

```
90 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
92 Вызывает InTabManager->UnregisterTabSpawner(MediaPlaylistEditorToolkit::MediaTabId)
93 Вызывает InTabManager->UnregisterTabSpawner(MediaPlaylistEditorToolkit::DetailsTabId)
```

<a id="sym-458565"></a>

## FMediaPlaylistEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 96 · function

```
FText FMediaPlaylistEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Media Playlist Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LOCTEXT("AppLabel", "Media Playlist Editor")
```

<a id="sym-458566"></a>

## FMediaPlaylistEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 101 · function

```
FName FMediaPlaylistEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MediaPlaylistEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FName("MediaPlaylistEditor")
```

<a id="sym-458567"></a>

## FMediaPlaylistEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 106 · function

```
FString FMediaPlaylistEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 106–109

```
108 Возвращает LOCTEXT("WorldCentricTabPrefix", "MediaPlaylist ").ToString()
```

<a id="sym-458568"></a>

## FMediaPlaylistEditorToolkit::AddReferencedObjects

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 111 · function

```
void FMediaPlaylistEditorToolkit::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами MediaPlaylist. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает InCollector.AddReferencedObject(MediaPlaylist)
```

<a id="sym-458569"></a>

## FMediaPlaylistEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.cpp, строка 116 · function

```
TSharedRef<SDockTab> FMediaPlaylistEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 116–134

```
118 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
120 Если (TabIdentifier == MediaPlaylistEditorToolkit::DetailsTabId)
122   Записывает в TabWidget значение SNew(SMediaPlaylistEditorDetails, *MediaPlaylist, Style)
124 Иначе
124   Если (TabIdentifier == MediaPlaylistEditorToolkit::MediaTabId)
126     Записывает в TabWidget значение SNew(SMediaPlaylistEditorMedia, *MediaPlaylist, Style)
129 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-458570"></a>

## FMediaPlaylistEditorToolkit::FMediaPlaylistEditorToolkit

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 23 · prototype

```
FMediaPlaylistEditorToolkit::FMediaPlaylistEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458560)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-458571"></a>

## FMediaPlaylistEditorToolkit::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 32 · prototype

```
void FMediaPlaylistEditorToolkit::Initialize(UMediaPlaylist * InMediaPlaylist,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0459.md#sym-458561)

Комментарий исходника

```
Initializes the editor tool kit.

@param InMediaPlaylist The UMediaPlaylist asset to edit.
@param InMode The mode to create the toolkit in.
@param InToolkitHost The toolkit host.
```

<a id="sym-458572"></a>

## FMediaPlaylistEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 35 · prototype

```
void FMediaPlaylistEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458563)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-458573"></a>

## FMediaPlaylistEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 36 · prototype

```
void FMediaPlaylistEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458564)

<a id="sym-458574"></a>

## FMediaPlaylistEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 40 · prototype

```
FText FMediaPlaylistEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458565)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-458575"></a>

## FMediaPlaylistEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 41 · prototype

```
FName FMediaPlaylistEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458566)

<a id="sym-458576"></a>

## FMediaPlaylistEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 42 · prototype

```
FString FMediaPlaylistEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458567)

<a id="sym-458577"></a>

## FMediaPlaylistEditorToolkit::AddReferencedObjects

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 46 · prototype

```
void FMediaPlaylistEditorToolkit::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0459.md#sym-458568)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-458578"></a>

## FMediaPlaylistEditorToolkit::GetReferencerName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 47 · function

```
FString FMediaPlaylistEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaPlaylistEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("FMediaPlaylistEditorToolkit")
```

<a id="sym-458579"></a>

## FMediaPlaylistEditorToolkit::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 55 · prototype

```
TSharedRef<FTabManager::FLayout> FMediaPlaylistEditorToolkit::CreateLayout()
```

[Разбор связанной реализации](symbols-0459.md#sym-458562)

Комментарий исходника

```
~ Begin FMediaPlayerToolkitBase
```

<a id="sym-458580"></a>

## FMediaPlaylistEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaPlaylistEditorToolkit.h, строка 63 · prototype

```
TSharedRef<SDockTab> FMediaPlaylistEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-0459.md#sym-458569)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-458581"></a>

## FMediaSourceEditorToolkit::FMediaSourceEditorToolkit

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 48 · function

```
FMediaSourceEditorToolkit::FMediaSourceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 48–52

```
49 Инициализирует — : FMediaPlayerEditorToolkitMediaPlayerBase(InStyle) , MediaSource(nullptr) , MediaTexture(nullptr)
52 Пустое тело функции.
```

<a id="sym-458582"></a>

## FMediaSourceEditorToolkit::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 54 · function

```
void FMediaSourceEditorToolkit::Initialize(UMediaSource * InMediaSource,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

AST · строки 54–85

```
56 Записывает в MediaSource значение InMediaSource
58 Если (MediaSource == nullptr)
60   Завершает вызов без значения
64 Вызывает MediaSource->SetFlags(RF_Transactional)
66 Записывает в MediaPlayer значение NewObject<UMediaPlayer>(GetTransientPackage())
67 Вызывает MediaPlayer->SetLooping(true)
68 Записывает в MediaPlayer->PlayOnOpen значение true
70 Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage(), NAME_None, RF_Transient | RF_Public)
71 Если (MediaTexture != nullptr)
73   Записывает в MediaTexture->AutoClear значение true
74   Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
75   Вызывает MediaTexture->SetColorSpaceOverride(UE::Color::EColorSpace::sRGB)
76   Вызывает MediaTexture->UpdateResource()
79 Вызывает FMediaPlayerEditorToolkitBase::Initialize( InMediaSource, MediaSourceEditorToolkit::AppIdentifier, InMode, InToolkitHost )
```

<a id="sym-458583"></a>

## FMediaSourceEditorToolkit::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 87 · function

```
TSharedRef<FTabManager::FLayout> FMediaSourceEditorToolkit::CreateLayout()
```

AST · строки 87–126

```
89 Возвращает FTabManager::NewLayout("Standalone_MediaSourceEditor_v0.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( // viewer FTabManager::NewStack() ->AddTab(MediaSourceEditorToolkit::ViewerTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.6f) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.4f) ->Split ( // Media details tab. FTabManager::NewStack() ->AddTab(MediaSourceEditorToolkit::MediaDetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.2f) ) ->Split ( // Details tab. FTabManager::NewStack() ->AddTab(MediaSourceEditorToolkit::DetailsTabId, ETabState::OpenedTab) ->AddTab(MediaSourceEditorToolkit::PlayerDetailsTabId, ETabState::OpenedTab) ->SetForegroundTab(MediaSourceEditorToolkit::DetailsTabId) ->SetSizeCoefficient(0.8f) ) ) )
```

<a id="sym-458584"></a>

## FMediaSourceEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 128 · function

```
void FMediaSourceEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 128–154

```
130 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MediaSourceEditor", "Media Source Editor"))
131 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
133 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
135 Вызывает InTabManager->RegisterTabSpawner(MediaSourceEditorToolkit::DetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaSourceEditorToolkit::HandleTabManagerSpawnTab, MediaSourceEditorToolkit::DetailsTabId)) .SetDisplayName(LOCTEXT("DetailsTabName", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
140 Вызывает InTabManager->RegisterTabSpawner(MediaSourceEditorToolkit::MediaDetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaSourceEditorToolkit::HandleTabManagerSpawnTab, MediaSourceEditorToolkit::MediaDetailsTabId)) .SetDisplayName(LOCTEXT("MediaDetailsTabName", "Media Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Info"))
145 Вызывает InTabManager->RegisterTabSpawner(MediaSourceEditorToolkit::PlayerDetailsTabId, FOnSpawnTab::CreateSP(this, &FMediaSourceEditorToolkit::HandleTabManagerSpawnTab, MediaSourceEditorToolkit::PlayerDetailsTabId)) .SetDisplayName(LOCTEXT("PlayerDetailsTabName", "Player Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
150 Вызывает InTabManager->RegisterTabSpawner(MediaSourceEditorToolkit::ViewerTabId, FOnSpawnTab::CreateSP(this, &FMediaSourceEditorToolkit::HandleTabManagerSpawnTab, MediaSourceEditorToolkit::ViewerTabId)) .SetDisplayName(LOCTEXT("PlayerTabName", "Player")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(Style->GetStyleSetName(), "MediaPlayerEditor.Tabs.Player"))
```

<a id="sym-458585"></a>

## FMediaSourceEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 156 · function

```
void FMediaSourceEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 156–164

```
158 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
160 Вызывает InTabManager->UnregisterTabSpawner(MediaSourceEditorToolkit::ViewerTabId)
161 Вызывает InTabManager->UnregisterTabSpawner(MediaSourceEditorToolkit::PlayerDetailsTabId)
162 Вызывает InTabManager->UnregisterTabSpawner(MediaSourceEditorToolkit::MediaDetailsTabId)
163 Вызывает InTabManager->UnregisterTabSpawner(MediaSourceEditorToolkit::DetailsTabId)
```

<a id="sym-458586"></a>

## FMediaSourceEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 166 · function

```
FText FMediaSourceEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Media Source Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает LOCTEXT("AppLabel", "Media Source Editor")
```

<a id="sym-458587"></a>

## FMediaSourceEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 171 · function

```
FName FMediaSourceEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MediaSourceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FName("MediaSourceEditor")
```

<a id="sym-458588"></a>

## FMediaSourceEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 176 · function

```
FString FMediaSourceEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 176–179

```
178 Возвращает LOCTEXT("WorldCentricTabPrefix", "MediaSource ").ToString()
```

<a id="sym-458589"></a>

## FMediaSourceEditorToolkit::AddReferencedObjects

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 181 · function

```
void FMediaSourceEditorToolkit::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 181–187

```
183 Вызывает FMediaPlayerEditorToolkitMediaPlayerBase::AddReferencedObjects(InCollector)
185 Вызывает InCollector.AddReferencedObject(MediaSource)
186 Вызывает InCollector.AddReferencedObject(MediaTexture)
```

<a id="sym-458590"></a>

## FMediaSourceEditorToolkit::ValidateDesiredPlayer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 189 · function

```
void FMediaSourceEditorToolkit::ValidateDesiredPlayer(UMediaPlayer * InMediaPlayer,UMediaSource * InMediaSource)
```

AST · строки 189–207

```
192 Объявляет — FName DesiredPlayerName = InMediaPlayer->GetDesiredPlayerName();
193 Если (DesiredPlayerName != NAME_None)
195   Если (IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media"))
197     Если (IMediaPlayerFactory* PlayerFactory = MediaModule->GetPlayerFactory(DesiredPlayerName))
200       Если (!PlayerFactory->CanPlayUrl(InMediaSource->GetUrl(), InMediaSource))
202         Вызывает InMediaPlayer->SetDesiredPlayerName(NAME_None)
```

<a id="sym-458591"></a>

## FMediaSourceEditorToolkit::BindCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 209 · function

```
void FMediaSourceEditorToolkit::BindCommands()
```

AST · строки 209–233

```
211 Вызывает FMediaPlayerEditorToolkitMediaPlayerBase::BindCommands()
213 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
215 Вызывает ToolkitCommands->MapAction( Commands.OpenMedia, FExecuteAction::CreateLambda([this] { FMediaPlayerOptions Options; Options.SetAllAsOptional(); Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::Environment(), MediaPlayerOptionValues::Environment_Preview()); Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ParseTimecodeInfo(), FVariant()); ValidateDesiredPlayer(MediaPlayer, MediaSource); MediaPlayer->OpenSourceWithOptions(MediaSource, Options); }), FCanExecuteAction::CreateLambda([this] { return true; }) )
229 Вызывает ToolkitCommands->MapAction( Commands.GenerateThumbnail, FExecuteAction::CreateLambda([this] { GenerateThumbnail(); }) )
```

<a id="sym-458592"></a>

## FMediaSourceEditorToolkit::BindCommands::__anon5063cbac0102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 218 · function

```
FMediaSourceEditorToolkit::BindCommands::__anon5063cbac0102
```

Лямбда AST · строки 218–225

```
217 Захват лямбды — [this]
219 Объявляет — FMediaPlayerOptions Options;
220 Вызывает Options.SetAllAsOptional()
221 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::Environment(), MediaPlayerOptionValues::Environment_Preview())
222 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ParseTimecodeInfo(), FVariant())
223 Вызывает ValidateDesiredPlayer(MediaPlayer, MediaSource)
224 Вызывает MediaPlayer->OpenSourceWithOptions(MediaSource, Options)
```

<a id="sym-458593"></a>

## FMediaSourceEditorToolkit::BindCommands::__anon5063cbac0202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 226 · function

```
FMediaSourceEditorToolkit::BindCommands::__anon5063cbac0202
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Возвращает true
```

<a id="sym-458594"></a>

## FMediaSourceEditorToolkit::BindCommands::__anon5063cbac0302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 231 · function

```
FMediaSourceEditorToolkit::BindCommands::__anon5063cbac0302
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this]
231 Вызывает GenerateThumbnail()
```

<a id="sym-458595"></a>

## FMediaSourceEditorToolkit::ExtendToolBar

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 236 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMediaSourceEditorToolkit::ExtendToolBar()
```

AST · строки 236–270

```
238 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShared<FExtender>();
240 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda( [this](FToolBarBuilder& ToolbarBuilder) { const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get(); ToolbarBuilder.BeginSection("MediaControls"); { ToolbarBuilder.AddToolBarButton(Commands.GenerateThumbnail); } ToolbarBuilder.EndSection(); using namespace MediaPlayerEditor::MediaImage; ToolbarBuilder.BeginSection("TextureControls"); { ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Red, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Green, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Blue, ToolkitCommands)); ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Alpha, ToolkitCommands)); } ToolbarBuilder.EndSection(); } ) )
269 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-458596"></a>

## FMediaSourceEditorToolkit::ExtendToolBar::__anon5063cbac0402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 246 · function

```
FMediaSourceEditorToolkit::ExtendToolBar::__anon5063cbac0402(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 246–265

```
245 Захват лямбды — [this]
247 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
249 Вызывает ToolbarBuilder.BeginSection("MediaControls")
251 Вызывает ToolbarBuilder.AddToolBarButton(Commands.GenerateThumbnail)
253 Вызывает ToolbarBuilder.EndSection()
255 Объявляет — using namespace MediaPlayerEditor::MediaImage;
257 Вызывает ToolbarBuilder.BeginSection("TextureControls")
259 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Red, ToolkitCommands))
260 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Green, ToolkitCommands))
261 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Blue, ToolkitCommands))
262 Вызывает ToolbarBuilder.AddWidget(SNew(SMediaImageTextureChannelToggle, Viewer, ETextureChannelMask::Alpha, ToolkitCommands))
264 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-458597"></a>

## FMediaSourceEditorToolkit::GenerateThumbnail

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 273 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMediaSourceEditorToolkit::GenerateThumbnail()
```

AST · строки 273–349

```
276 Объявляет — UTextureRenderTarget2D* ThumbnailTexture = NewObject<UTextureRenderTarget2D>(GetTransientPackage());
278 Если (ThumbnailTexture != nullptr)
280   Записывает в ThumbnailTexture->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RGBA8
281   Записывает в ThumbnailTexture->ClearColor значение FLinearColor::Black
282   Записывает в ThumbnailTexture->bAutoGenerateMips значение false
283   Вызывает ThumbnailTexture->InitAutoFormat(MediaTexture->GetWidth(), MediaTexture->GetHeight())
284   Вызывает ThumbnailTexture->UpdateResourceImmediate(true)
287   Вызывает ENQUEUE_RENDER_COMMAND(MediaSourceRenderThumbnail)( [this, ThumbnailTexture](FRHICommandListImmediate& RHICmdList) { FTextureResource* DestResource = ThumbnailTexture->GetResource(); FTextureResource* SourceResource = MediaTexture->GetResource(); FRHITexture* SourceTexture = SourceResource->GetTextureRHI(); FRHITexture* DestTexture = DestResource->GetTextureRHI(); FRDGBuilder GraphBuilder(RHICmdList); FRDGTextureRef RDGSourceTexture = RegisterExternalTexture(GraphBuilder, SourceTexture, TEXT("MediaSourceThumnbailSourceTexture")); FRDGTextureRef RDGDestTexture = RegisterExternalTexture(GraphBuilder, DestTexture, TEXT("MediaSourceThumnbailDestTexture")); FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FScreenPassVS> VertexShader(ShaderMap); TShaderMapRef<FCopyRectPS> PixelShader(ShaderMap); FCopyRectPS::FParameters* PixelShaderParameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>(); PixelShaderParameters->InputTexture = RDGSourceTexture; PixelShaderParameters->InputSampler = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI(); PixelShaderParameters->RenderTargets[0] = FRenderTargetBinding(RDGDestTexture, ERenderTargetLoadAction::ELoad); ClearUnusedGraphResources(PixelShader, PixelShaderParameters); FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI(); FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI(); // Create the pipline state that will execute const FScreenPassPipelineState PipelineState(VertexShader, PixelShader, BlendState, DepthStencilState); GraphBuilder.AddPass( RDG_EVENT_NAME("MediaSourceThumbnailCopy"), PixelShaderParameters, ERDGPassFlags::Raster, [PipelineState, Extent = RDGSourceTexture->Desc.Extent, PixelShader, PixelShaderParameters](FRHICommandList& RHICmdList) { PipelineState.Validate(); RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), 1.0f); SetScreenPassPipelineState(RHICmdList, PipelineState); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PixelShaderParameters); FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, PipelineState.VertexShader.GetShader(), 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), Extent, Extent); RHICmdList.SetBatchedShaderParameters(PipelineState.VertexShader.GetVertexShader(), BatchedParameters); FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList); }); GraphBuilder.Execute(); })
341   Вызывает MediaSource->SetThumbnail(ThumbnailTexture)
344   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
345   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(MediaSource, EmptyPropertyChangedEvent)
347   Вызывает MediaSource->MarkPackageDirty()
```

<a id="sym-458598"></a>

## FMediaSourceEditorToolkit::GenerateThumbnail::__anon5063cbac0502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 289 · function

```
FMediaSourceEditorToolkit::GenerateThumbnail::__anon5063cbac0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 289–339

```
288 Захват лямбды — [this, ThumbnailTexture]
290 Объявляет — FTextureResource* DestResource = ThumbnailTexture->GetResource();
291 Объявляет — FTextureResource* SourceResource = MediaTexture->GetResource();
292 Объявляет — FRHITexture* SourceTexture = SourceResource->GetTextureRHI();
293 Объявляет — FRHITexture* DestTexture = DestResource->GetTextureRHI();
295 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
296 Объявляет — FRDGTextureRef RDGSourceTexture = RegisterExternalTexture(GraphBuilder, SourceTexture, TEXT("MediaSourceThumnbailSourceTexture"));
297 Объявляет — FRDGTextureRef RDGDestTexture = RegisterExternalTexture(GraphBuilder, DestTexture, TEXT("MediaSourceThumnbailDestTexture"));
299 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
301 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(ShaderMap);
302 Объявляет — TShaderMapRef<FCopyRectPS> PixelShader(ShaderMap);
304 Объявляет — FCopyRectPS::FParameters* PixelShaderParameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>();
305 Записывает в PixelShaderParameters->InputTexture значение RDGSourceTexture
306 Записывает в PixelShaderParameters->InputSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
307 Записывает в PixelShaderParameters->RenderTargets[0] значение FRenderTargetBinding(RDGDestTexture, ERenderTargetLoadAction::ELoad)
309 Вызывает ClearUnusedGraphResources(PixelShader, PixelShaderParameters)
311 Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
312 Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
315 Объявляет — const FScreenPassPipelineState PipelineState(VertexShader, PixelShader, BlendState, DepthStencilState);
316 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MediaSourceThumbnailCopy"), PixelShaderParameters, ERDGPassFlags::Raster, [PipelineState, Extent = RDGSourceTexture->Desc.Extent, PixelShader, PixelShaderParameters](FRHICommandList& RHICmdList) { PipelineState.Validate(); RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), 1.0f); SetScreenPassPipelineState(RHICmdList, PipelineState); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PixelShaderParameters); FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, PipelineState.VertexShader.GetShader(), 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), Extent, Extent); RHICmdList.SetBatchedShaderParameters(PipelineState.VertexShader.GetVertexShader(), BatchedParameters); FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList); })
337 Вызывает GraphBuilder.Execute()
```

<a id="sym-458599"></a>

## FMediaSourceEditorToolkit::GenerateThumbnail::__anon5063cbac0502::__anon5063cbac0602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 320 · function

```
FMediaSourceEditorToolkit::GenerateThumbnail::__anon5063cbac0502::__anon5063cbac0602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 320–335

```
320 Захват лямбды — [PipelineState, Extent = RDGSourceTexture->Desc.Extent, PixelShader, PixelShaderParameters]
321 Вызывает PipelineState.Validate()
323 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), 1.0f)
324 Вызывает SetScreenPassPipelineState(RHICmdList, PipelineState)
325 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PixelShaderParameters)
327 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
328 Вызывает UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, PipelineState.VertexShader.GetShader(), 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), 0.0f, 0.0f, static_cast<float>(Extent.X), static_cast<float>(Extent.Y), Extent, Extent)
333 Вызывает RHICmdList.SetBatchedShaderParameters(PipelineState.VertexShader.GetVertexShader(), BatchedParameters)
334 Вызывает FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList)
```

<a id="sym-458600"></a>

## FMediaSourceEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.cpp, строка 351 · function

```
TSharedRef<SDockTab> FMediaSourceEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 351–379

```
353 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
355 Если (TabIdentifier == MediaSourceEditorToolkit::DetailsTabId)
357   Записывает в TabWidget значение SNew(SMediaSourceEditorDetails, *MediaSource, Style)
359 Иначе
359   Если (TabIdentifier == MediaSourceEditorToolkit::MediaDetailsTabId)
361     Записывает в TabWidget значение SNew(SMediaPlayerEditorMediaDetails, MediaPlayer, MediaTexture)
363   Иначе
363     Если (TabIdentifier == MediaSourceEditorToolkit::PlayerDetailsTabId)
365       Записывает в TabWidget значение SNew(SMediaPlayerEditorDetails, *MediaPlayer, Style)
367     Иначе
367       Если (TabIdentifier == MediaSourceEditorToolkit::ViewerTabId)
369         Записывает в TabWidget значение SAssignNew(Viewer, SMediaPlayerEditorViewer, *MediaPlayer, MediaTexture, Style, true) .bShowUrl(false) .Commands(ToolkitCommands)
374 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-458601"></a>

## FMediaSourceEditorToolkit::FMediaSourceEditorToolkit

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 25 · prototype

```
FMediaSourceEditorToolkit::FMediaSourceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458581)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-458602"></a>

## FMediaSourceEditorToolkit::Initialize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 34 · prototype

```
void FMediaSourceEditorToolkit::Initialize(UMediaSource * InMediaSource,const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0459.md#sym-458582)

Комментарий исходника

```
Initializes the editor tool kit.

@param InMediaSource The UMediaSource asset to edit.
@param InMode The mode to create the toolkit in.
@param InToolkitHost The toolkit host.
```

<a id="sym-458603"></a>

## FMediaSourceEditorToolkit::RegisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 37 · prototype

```
void FMediaSourceEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458584)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-458604"></a>

## FMediaSourceEditorToolkit::UnregisterTabSpawners

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 38 · prototype

```
void FMediaSourceEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0459.md#sym-458585)

<a id="sym-458605"></a>

## FMediaSourceEditorToolkit::GetBaseToolkitName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 42 · prototype

```
FText FMediaSourceEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458586)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-458606"></a>

## FMediaSourceEditorToolkit::GetToolkitFName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 43 · prototype

```
FName FMediaSourceEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458587)

<a id="sym-458607"></a>

## FMediaSourceEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 44 · prototype

```
FString FMediaSourceEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458588)

<a id="sym-458608"></a>

## FMediaSourceEditorToolkit::AddReferencedObjects

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 48 · prototype

```
void FMediaSourceEditorToolkit::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0459.md#sym-458589)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-458609"></a>

## FMediaSourceEditorToolkit::GetReferencerName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 49 · function

```
FString FMediaSourceEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaSourceEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает TEXT("FMediaSourceEditorToolkit")
```

<a id="sym-458610"></a>

## FMediaSourceEditorToolkit::CreateLayout

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 57 · prototype

```
TSharedRef<FTabManager::FLayout> FMediaSourceEditorToolkit::CreateLayout()
```

[Разбор связанной реализации](symbols-0459.md#sym-458583)

Комментарий исходника

```
~ Begin FMediaPlayerToolkitBase
```

<a id="sym-458611"></a>

## FMediaSourceEditorToolkit::BindCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 58 · prototype

```
void FMediaSourceEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0459.md#sym-458591)

<a id="sym-458612"></a>

## FMediaSourceEditorToolkit::ExtendToolBar

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 59 · prototype

```
void FMediaSourceEditorToolkit::ExtendToolBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-458613"></a>

## FMediaSourceEditorToolkit::ValidateDesiredPlayer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 67 · prototype

```
void FMediaSourceEditorToolkit::ValidateDesiredPlayer(UMediaPlayer * InMediaPlayer,UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0459.md#sym-458590)

Комментарий исходника

```
Validates that the given player can open the media source with the selected desired player.
If not, the desired player is reset to fallback to the media source selection.
```

<a id="sym-458614"></a>

## FMediaSourceEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 76 · prototype

```
TSharedRef<SDockTab> FMediaSourceEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-0459.md#sym-458600)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-458615"></a>

## FMediaSourceEditorToolkit::GenerateThumbnail

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Toolkits/MediaSourceEditorToolkit.h, строка 79 · prototype

```
void FMediaSourceEditorToolkit::GenerateThumbnail()
```

Комментарий исходника

```
Enqueues rendering commands to generate a thumbnail.
```

<a id="sym-458616"></a>

## FMediaSoundComponentVisualizer::IsVisualizerEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Visualizers/MediaSoundComponentVisualizer.h, строка 17 · function

```
bool FMediaSoundComponentVisualizer::IsVisualizerEnabled(const FEngineShowFlags & ShowFlags) const
```

AST · строки 17–20

```
19 Возвращает ShowFlags.AudioRadius
```

<a id="sym-458617"></a>

## MediaPlayerEditor::Private::GetKeybindText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 24 · function

```
FText MediaPlayerEditor::Private::GetKeybindText(const TSharedPtr<FUICommandInfo> & InCommand)
```

AST · строки 24–37

```
26 Если (InCommand.IsValid())
28   Объявляет — const TSharedRef<const FInputChord>& Chord = InCommand->GetFirstValidChord();
30   Если (Chord->IsValidChord())
32     Возвращает Chord->GetInputText(/* Long display name */ false)
36 Возвращает FText::GetEmpty()
```

<a id="sym-458618"></a>

## MediaPlayerEditor::Private::GetToolTipWithKeybind

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 39 · function

```
FText MediaPlayerEditor::Private::GetToolTipWithKeybind(const TSharedRef<FUICommandInfo> & InCommand,TSharedPtr<FUICommandInfo> InBackupKeybindCommand=nullptr)
```

AST · строки 39–57

```
41 Объявляет — FText KeybindText = GetKeybindText(InCommand);
43 Если (KeybindText.IsEmpty())
45   Записывает в KeybindText значение GetKeybindText(InBackupKeybindCommand)
48 Объявляет — const FText& Description = InCommand->GetDescription();
49 Объявляет — const FText& Text = Description.IsEmpty() ? InCommand->GetLabel() : Description;
51 Если (KeybindText.IsEmpty())
53   Возвращает Text
56 Возвращает FText::Format(LOCTEXT("GetToolTipWithKeybind", "{0}\n\nKey: {1}"), Text, KeybindText)
```

<a id="sym-458619"></a>

## SMediaControls::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 61 · function

```
void SMediaControls::Construct(const FArguments & InArgs,TSharedPtr<FUICommandList> InCommandList,UMediaPlayer * InMediaPlayer)
```

AST · строки 61–70

```
63 Записывает в CommandListWeak значение InCommandList
64 Записывает в PlayerWeak значение InMediaPlayer
66 Операция — ChildSlot [ CreateControls() ]
```

<a id="sym-458620"></a>

## SMediaControls::CreateControls

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 72 · function

```
TSharedRef<SWidget> SMediaControls::CreateControls()
```

AST · строки 72–307

```
74 Объявляет — using namespace MediaPlayerEditor::Private;
76 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
78 Объявляет — IMediaPlayerEditorModule& Module = FModuleManager::GetModuleChecked<IMediaPlayerEditorModule>("MediaPlayerEditor");
79 Объявляет — TSharedPtr<ISlateStyle> Style = Module.GetStyle();
81 Возвращает SNew(SHorizontalBox) // Rewind button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::Rewind_IsEnabled) .OnClicked(this, &SMediaControls::Rewind_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.RewindMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.RewindMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Reverse button. /* + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::Reverse_IsEnabled) .OnClicked(this, &SMediaControls::Reverse_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.ReverseMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.ReverseMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] */ // Step back button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::StepBack_IsEnabled) .OnClicked(this, &SMediaControls::StepBack_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.StepBackwardMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.StepBackwardMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Reverse button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::PlayReverse_IsEnabled) .OnClicked(this, &SMediaControls::PlayReverse_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMediaControls::PlayReverse_GetBrush) .ToolTipText(this, &SMediaControls::PlayReverse_GetToolTip) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Play button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::Play_IsEnabled) .OnClicked(this, &SMediaControls::Play_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMediaControls::Play_GetBrush) .ToolTipText(this, &SMediaControls::Play_GetToolTip) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Step forward button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::StepForwardMedia_IsEnabled) .OnClicked(this, &SMediaControls::StepForwardMedia_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.StepForwardMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.StepForwardMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Fast forward button. /* + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::Forward_IsEnabled) .OnClicked(this, &SMediaControls::Forward_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.ForwardMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.ForwardMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] */ // Jump to end button. + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::JumpToEndMedia_IsEnabled) .OnClicked(this, &SMediaControls::JumpToEndMedia_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.JumpToEndMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.JumpToEndMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Previous button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(20.f, 0.f, 0.f, 0.f) [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::PreviousMedia_IsEnabled) .OnClicked(this, &SMediaControls::PreviousMedia_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.PreviousMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.PreviousMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Next button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::NextMedia_IsEnabled) .OnClicked(this, &SMediaControls::NextMedia_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Style->GetBrush("MediaPlayerEditor.NextMedia")) .ToolTipText(GetToolTipWithKeybind(Commands.NextMedia.ToSharedRef())) .DesiredSizeOverride(FVector2D(20.f)) ] ] // Open/Close Media + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .IsEnabled(this, &SMediaControls::OpenCloseMedia_IsEnabled) .OnClicked(this, &SMediaControls::OpenCloseMedia_OnClicked) .ButtonStyle(Style, "MediaPlayerEditor.MediaControlButton") .ContentPadding(2.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMediaControls::OpenCloseMedia_GetBrush) .ToolTipText(this, &SMediaControls::OpenCloseMedia_GetToolTip) .DesiredSizeOverride(FVector2D(20.f)) ] ]
```

<a id="sym-458621"></a>

## SMediaControls::PreviousMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 309 · function

```
bool SMediaControls::PreviousMedia_IsEnabled() const
```

AST · строки 309–317

```
311 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
313   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().PreviousMedia.ToSharedRef())
316 Возвращает false
```

<a id="sym-458622"></a>

## SMediaControls::PreviousMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 319 · function

```
FReply SMediaControls::PreviousMedia_OnClicked()
```

AST · строки 319–327

```
321 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
323   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().PreviousMedia.ToSharedRef())
326 Возвращает FReply::Handled()
```

<a id="sym-458623"></a>

## SMediaControls::Rewind_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 329 · function

```
bool SMediaControls::Rewind_IsEnabled() const
```

AST · строки 329–337

```
331 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
333   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().RewindMedia.ToSharedRef())
336 Возвращает false
```

<a id="sym-458624"></a>

## SMediaControls::Rewind_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 339 · function

```
FReply SMediaControls::Rewind_OnClicked()
```

AST · строки 339–347

```
341 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
343   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().RewindMedia.ToSharedRef())
346 Возвращает FReply::Handled()
```

<a id="sym-458625"></a>

## SMediaControls::PlayReverse_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 349 · function

```
bool SMediaControls::PlayReverse_IsEnabled() const
```

AST · строки 349–357

```
351 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
353   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().TogglePlayReversePauseMedia.ToSharedRef())
356 Возвращает false
```

<a id="sym-458626"></a>

## SMediaControls::PlayReverse_GetBrush

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 359 · function

```
const FSlateBrush * SMediaControls::PlayReverse_GetBrush() const
```

AST · строки 359–375

```
361 Объявляет — IMediaPlayerEditorModule& Module = FModuleManager::GetModuleChecked<IMediaPlayerEditorModule>("MediaPlayerEditor");
362 Объявляет — TSharedPtr<ISlateStyle> Style = Module.GetStyle();
364 Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
366   Объявляет — const float Rate = MediaPlayer->GetRate();
368   Если (Rate < 0 && !FMath::IsNearlyZero(Rate))
370     Возвращает Style->GetBrush("MediaPlayerEditor.PauseMedia")
374 Возвращает Style->GetBrush("MediaPlayerEditor.PlayReverseMedia")
```

<a id="sym-458627"></a>

## SMediaControls::PlayReverse_GetToolTip

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 377 · function

```
FText SMediaControls::PlayReverse_GetToolTip() const
```

AST · строки 377–394

```
379 Объявляет — using namespace MediaPlayerEditor::Private;
381 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
383 Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
385   Объявляет — const float Rate = MediaPlayer->GetRate();
387   Если (Rate < 0 && !FMath::IsNearlyZero(Rate))
389     Возвращает GetToolTipWithKeybind(Commands.PauseMedia.ToSharedRef(), Commands.TogglePlayReversePauseMedia)
393 Возвращает GetToolTipWithKeybind(Commands.PlayReverseMedia.ToSharedRef(), Commands.TogglePlayReversePauseMedia)
```

<a id="sym-458628"></a>

## SMediaControls::PlayReverse_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 396 · function

```
FReply SMediaControls::PlayReverse_OnClicked()
```

AST · строки 396–404

```
398 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
400   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().TogglePlayReversePauseMedia.ToSharedRef())
403 Возвращает FReply::Handled()
```

<a id="sym-458629"></a>

## SMediaControls::Reverse_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 406 · function

```
bool SMediaControls::Reverse_IsEnabled() const
```

AST · строки 406–414

```
408 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
410   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().ReverseMedia.ToSharedRef())
413 Возвращает false
```

<a id="sym-458630"></a>

## SMediaControls::Reverse_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 416 · function

```
FReply SMediaControls::Reverse_OnClicked()
```

AST · строки 416–424

```
418 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
420   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().ReverseMedia.ToSharedRef())
423 Возвращает FReply::Handled()
```

<a id="sym-458631"></a>

## SMediaControls::StepBack_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 426 · function

```
bool SMediaControls::StepBack_IsEnabled() const
```

AST · строки 426–434

```
428 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
430   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().StepBackwardMedia.ToSharedRef())
433 Возвращает false
```

<a id="sym-458632"></a>

## SMediaControls::StepBack_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 436 · function

```
FReply SMediaControls::StepBack_OnClicked()
```

AST · строки 436–444

```
438 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
440   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().StepBackwardMedia.ToSharedRef())
443 Возвращает FReply::Handled()
```

<a id="sym-458633"></a>

## SMediaControls::Play_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 446 · function

```
bool SMediaControls::Play_IsEnabled() const
```

AST · строки 446–454

```
448 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
450   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().TogglePlayPauseMedia.ToSharedRef())
453 Возвращает false
```

<a id="sym-458634"></a>

## SMediaControls::Play_GetBrush

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 456 · function

```
const FSlateBrush * SMediaControls::Play_GetBrush() const
```

AST · строки 456–472

```
458 Объявляет — IMediaPlayerEditorModule& Module = FModuleManager::GetModuleChecked<IMediaPlayerEditorModule>("MediaPlayerEditor");
459 Объявляет — TSharedPtr<ISlateStyle> Style = Module.GetStyle();
461 Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
463   Объявляет — const float Rate = MediaPlayer->GetRate();
465   Если (Rate > 0 && !FMath::IsNearlyZero(Rate))
467     Возвращает Style->GetBrush("MediaPlayerEditor.PauseMedia")
471 Возвращает Style->GetBrush("MediaPlayerEditor.PlayMedia")
```

<a id="sym-458635"></a>

## SMediaControls::Play_GetToolTip

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 474 · function

```
FText SMediaControls::Play_GetToolTip() const
```

AST · строки 474–491

```
476 Объявляет — using namespace MediaPlayerEditor::Private;
478 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
480 Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
482   Объявляет — const float Rate = MediaPlayer->GetRate();
484   Если (Rate > 0 && !FMath::IsNearlyZero(Rate))
486     Возвращает GetToolTipWithKeybind(Commands.PauseMedia.ToSharedRef(), Commands.TogglePlayPauseMedia)
490 Возвращает GetToolTipWithKeybind(Commands.PlayMedia.ToSharedRef(), Commands.TogglePlayPauseMedia)
```

<a id="sym-458636"></a>

## SMediaControls::Play_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 493 · function

```
FReply SMediaControls::Play_OnClicked()
```

AST · строки 493–501

```
495 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
497   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().TogglePlayPauseMedia.ToSharedRef())
500 Возвращает FReply::Handled()
```

<a id="sym-458637"></a>

## SMediaControls::StepForwardMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 503 · function

```
bool SMediaControls::StepForwardMedia_IsEnabled() const
```

AST · строки 503–511

```
505 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
507   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().StepForwardMedia.ToSharedRef())
510 Возвращает false
```

<a id="sym-458638"></a>

## SMediaControls::StepForwardMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 513 · function

```
FReply SMediaControls::StepForwardMedia_OnClicked()
```

AST · строки 513–521

```
515 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
517   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().StepForwardMedia.ToSharedRef())
520 Возвращает FReply::Handled()
```

<a id="sym-458639"></a>

## SMediaControls::Forward_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 523 · function

```
bool SMediaControls::Forward_IsEnabled() const
```

AST · строки 523–531

```
525 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
527   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().ForwardMedia.ToSharedRef())
530 Возвращает false
```

<a id="sym-458640"></a>

## SMediaControls::Forward_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 533 · function

```
FReply SMediaControls::Forward_OnClicked()
```

AST · строки 533–541

```
535 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
537   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().ForwardMedia.ToSharedRef())
540 Возвращает FReply::Handled()
```

<a id="sym-458641"></a>

## SMediaControls::JumpToEndMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 543 · function

```
bool SMediaControls::JumpToEndMedia_IsEnabled() const
```

AST · строки 543–551

```
545 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
547   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().JumpToEndMedia.ToSharedRef())
550 Возвращает false
```

<a id="sym-458642"></a>

## SMediaControls::JumpToEndMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 553 · function

```
FReply SMediaControls::JumpToEndMedia_OnClicked()
```

AST · строки 553–561

```
555 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
557   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().JumpToEndMedia.ToSharedRef())
560 Возвращает FReply::Handled()
```

<a id="sym-458643"></a>

## SMediaControls::NextMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 563 · function

```
bool SMediaControls::NextMedia_IsEnabled() const
```

AST · строки 563–571

```
565 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
567   Возвращает CommandList->CanExecuteAction(FMediaPlayerEditorCommands::Get().NextMedia.ToSharedRef())
570 Возвращает false
```

<a id="sym-458644"></a>

## SMediaControls::NextMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 573 · function

```
FReply SMediaControls::NextMedia_OnClicked()
```

AST · строки 573–581

```
575 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
577   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().NextMedia.ToSharedRef())
580 Возвращает FReply::Handled()
```

<a id="sym-458645"></a>

## SMediaControls::OpenCloseMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 583 · function

```
bool SMediaControls::OpenCloseMedia_IsEnabled() const
```

AST · строки 583–601

```
585 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
587   Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
589   Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
591     Если (MediaPlayer->IsReady())
593       Возвращает CommandList->CanExecuteAction(Commands.CloseMedia.ToSharedRef())
597   Возвращает CommandList->CanExecuteAction(Commands.OpenMedia.ToSharedRef())
600 Возвращает false
```

<a id="sym-458646"></a>

## SMediaControls::OpenCloseMedia_GetBrush

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 603 · function

```
const FSlateBrush * SMediaControls::OpenCloseMedia_GetBrush() const
```

AST · строки 603–617

```
605 Объявляет — IMediaPlayerEditorModule& Module = FModuleManager::GetModuleChecked<IMediaPlayerEditorModule>("MediaPlayerEditor");
606 Объявляет — TSharedPtr<ISlateStyle> Style = Module.GetStyle();
608 Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
610   Если (MediaPlayer->IsReady())
612     Возвращает Style->GetBrush("MediaPlayerEditor.CloseMedia")
616 Возвращает Style->GetBrush("MediaPlayerEditor.OpenMedia")
```

<a id="sym-458647"></a>

## SMediaControls::OpenCloseMedia_GetToolTip

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 619 · function

```
FText SMediaControls::OpenCloseMedia_GetToolTip() const
```

AST · строки 619–632

```
621 Объявляет — using namespace MediaPlayerEditor::Private;
623 Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
625   Если (MediaPlayer->IsReady())
627     Возвращает GetToolTipWithKeybind(FMediaPlayerEditorCommands::Get().CloseMedia.ToSharedRef())
631 Возвращает GetToolTipWithKeybind(FMediaPlayerEditorCommands::Get().OpenMedia.ToSharedRef())
```

<a id="sym-458648"></a>

## SMediaControls::OpenCloseMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.cpp, строка 634 · function

```
FReply SMediaControls::OpenCloseMedia_OnClicked()
```

AST · строки 634–651

```
636 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
638   Если (UMediaPlayer* MediaPlayer = PlayerWeak.Get())
640     Если (MediaPlayer->IsReady())
642       Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().CloseMedia.ToSharedRef())
643       Возвращает FReply::Handled()
647   Вызывает CommandList->TryExecuteAction(FMediaPlayerEditorCommands::Get().OpenMedia.ToSharedRef())
650 Возвращает FReply::Handled()
```

<a id="sym-458649"></a>

## SMediaControls::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 16 · function

```
SMediaControls::SLATE_BEGIN_ARGS(SMediaControls)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-458650"></a>

## SMediaControls::SLATE_END_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 18 · prototype

```
SMediaControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-458651"></a>

## SMediaControls::CreateControls

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 26 · prototype

```
TSharedRef<SWidget> SMediaControls::CreateControls()
```

[Разбор связанной реализации](symbols-0459.md#sym-458620)

<a id="sym-458652"></a>

## SMediaControls::PreviousMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 28 · prototype

```
bool SMediaControls::PreviousMedia_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458621)

<a id="sym-458653"></a>

## SMediaControls::PreviousMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 29 · prototype

```
FReply SMediaControls::PreviousMedia_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458622)

<a id="sym-458654"></a>

## SMediaControls::Rewind_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 31 · prototype

```
bool SMediaControls::Rewind_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458623)

<a id="sym-458655"></a>

## SMediaControls::Rewind_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 32 · prototype

```
FReply SMediaControls::Rewind_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458624)

<a id="sym-458656"></a>

## SMediaControls::PlayReverse_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 34 · prototype

```
bool SMediaControls::PlayReverse_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458625)

<a id="sym-458657"></a>

## SMediaControls::PlayReverse_GetBrush

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 35 · prototype

```
const FSlateBrush * SMediaControls::PlayReverse_GetBrush() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458626)

<a id="sym-458658"></a>

## SMediaControls::PlayReverse_GetToolTip

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 36 · prototype

```
FText SMediaControls::PlayReverse_GetToolTip() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458627)

<a id="sym-458659"></a>

## SMediaControls::PlayReverse_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 37 · prototype

```
FReply SMediaControls::PlayReverse_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458628)

<a id="sym-458660"></a>

## SMediaControls::Reverse_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 39 · prototype

```
bool SMediaControls::Reverse_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458629)

<a id="sym-458661"></a>

## SMediaControls::Reverse_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 40 · prototype

```
FReply SMediaControls::Reverse_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458630)

<a id="sym-458662"></a>

## SMediaControls::StepBack_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 42 · prototype

```
bool SMediaControls::StepBack_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458631)

<a id="sym-458663"></a>

## SMediaControls::StepBack_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 43 · prototype

```
FReply SMediaControls::StepBack_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458632)

<a id="sym-458664"></a>

## SMediaControls::Play_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 45 · prototype

```
bool SMediaControls::Play_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458633)

<a id="sym-458665"></a>

## SMediaControls::Play_GetBrush

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 46 · prototype

```
const FSlateBrush * SMediaControls::Play_GetBrush() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458634)

<a id="sym-458666"></a>

## SMediaControls::Play_GetToolTip

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 47 · prototype

```
FText SMediaControls::Play_GetToolTip() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458635)

<a id="sym-458667"></a>

## SMediaControls::Play_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 48 · prototype

```
FReply SMediaControls::Play_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458636)

<a id="sym-458668"></a>

## SMediaControls::StepForwardMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 50 · prototype

```
bool SMediaControls::StepForwardMedia_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458637)

<a id="sym-458669"></a>

## SMediaControls::StepForwardMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 51 · prototype

```
FReply SMediaControls::StepForwardMedia_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458638)

<a id="sym-458670"></a>

## SMediaControls::Forward_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 53 · prototype

```
bool SMediaControls::Forward_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458639)

<a id="sym-458671"></a>

## SMediaControls::Forward_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 54 · prototype

```
FReply SMediaControls::Forward_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458640)

<a id="sym-458672"></a>

## SMediaControls::JumpToEndMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 56 · prototype

```
bool SMediaControls::JumpToEndMedia_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458641)

<a id="sym-458673"></a>

## SMediaControls::JumpToEndMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 57 · prototype

```
FReply SMediaControls::JumpToEndMedia_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458642)

<a id="sym-458674"></a>

## SMediaControls::NextMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 59 · prototype

```
bool SMediaControls::NextMedia_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458643)

<a id="sym-458675"></a>

## SMediaControls::NextMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 60 · prototype

```
FReply SMediaControls::NextMedia_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458644)

<a id="sym-458676"></a>

## SMediaControls::OpenCloseMedia_IsEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 62 · prototype

```
bool SMediaControls::OpenCloseMedia_IsEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458645)

<a id="sym-458677"></a>

## SMediaControls::OpenCloseMedia_GetBrush

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 63 · prototype

```
const FSlateBrush * SMediaControls::OpenCloseMedia_GetBrush() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458646)

<a id="sym-458678"></a>

## SMediaControls::OpenCloseMedia_GetToolTip

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 64 · prototype

```
FText SMediaControls::OpenCloseMedia_GetToolTip() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458647)

<a id="sym-458679"></a>

## SMediaControls::OpenCloseMedia_OnClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaControls.h, строка 65 · prototype

```
FReply SMediaControls::OpenCloseMedia_OnClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458648)

<a id="sym-458680"></a>

## MediaPlayerEditor::MediaImage::Private::CreateChannelMaskMaterial

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 26 · function

```
UMaterial * MediaPlayerEditor::MediaImage::Private::CreateChannelMaskMaterial(UTexture * InTexture,MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

AST · строки 26–146

```
28 Объявляет — UMaterial* Material = NewObject<UMaterial>(GetTransientPackage(), NAME_None, RF_Transient);
30 Если (!Material)
32   Возвращает {}
35 Объявляет — UMaterialEditorOnlyData* MaterialEditorOnly = Material->GetEditorOnlyData();
37 Объявляет — UMaterialExpressionTextureObjectParameter* TextureParameter = NewObject<UMaterialExpressionTextureObjectParameter>(Material);
39 Вызывает TextureParameter->SetParameterName(TextureParameterName)
40 Записывает в TextureParameter->SamplerSource значение ESamplerSourceMode::SSM_Clamp_WorldGroupSettings
43 Объявляет — UMaterialExpressionTextureSample* TextureSampler = NewObject<UMaterialExpressionTextureSample>(Material);
45 Записывает в TextureSampler->Texture значение InTexture
46 Вызывает TextureSampler->AutoSetSampleType()
47 Записывает в TextureSampler->Texture значение nullptr
49 Вызывает TextureSampler->TextureObject.Connect(0, TextureParameter)
52 Объявляет — using namespace MediaPlayerEditor::MediaImage;
54 Объявляет — UMaterialExpressionConvert* ConvertNode = NewObject<UMaterialExpressionConvert>(Material);
56 Объявляет — FMaterialExpressionConvertInput& RedInput = ConvertNode->ConvertInputs.AddDefaulted_GetRef();
57 Записывает в RedInput.Type значение EMaterialExpressionConvertType::Scalar
59 Если (EnumHasAnyFlags(InMask, ETextureChannelMask::Red))
61   Вызывает RedInput.ExpressionInput.Connect(1, TextureSampler)
64 Объявляет — FMaterialExpressionConvertInput& GreenInput = ConvertNode->ConvertInputs.AddDefaulted_GetRef();
65 Записывает в GreenInput.Type значение EMaterialExpressionConvertType::Scalar
67 Если (EnumHasAnyFlags(InMask, ETextureChannelMask::Green))
69   Вызывает GreenInput.ExpressionInput.Connect(2, TextureSampler)
72 Объявляет — FMaterialExpressionConvertInput& BlueInput = ConvertNode->ConvertInputs.AddDefaulted_GetRef();
73 Записывает в BlueInput.Type значение EMaterialExpressionConvertType::Scalar
75 Если (EnumHasAnyFlags(InMask, ETextureChannelMask::Blue))
77   Вызывает BlueInput.ExpressionInput.Connect(3, TextureSampler)
80 Объявляет — FMaterialExpressionConvertOutput& ConvertOutput = ConvertNode->ConvertOutputs.AddDefaulted_GetRef();
81 Записывает в ConvertOutput.Type значение EMaterialExpressionConvertType::Vector3
83 Вызывает ConvertNode->ConvertMappings.Add({ 0, 0, 0, 0 })
84 Вызывает ConvertNode->ConvertMappings.Add({ 1, 0, 0, 1 })
85 Вызывает ConvertNode->ConvertMappings.Add({ 2, 0, 0, 2 })
88 Объявляет — FExpressionOutput& Output = TextureSampler->GetOutputs()[0];
89 Если (Substrate::IsSubstrateEnabled())
91   Объявляет — UMaterialExpressionSubstrateUI* UINode = NewObject<UMaterialExpressionSubstrateUI>(Material);
92   Записывает в UINode->Material значение Material
94   Записывает в UINode->Color.Expression значение ConvertNode
95   Записывает в UINode->Color.Mask значение 1
96   Записывает в UINode->Color.MaskR значение 1
97   Записывает в UINode->Color.MaskG значение 1
98   Записывает в UINode->Color.MaskB значение 1
99   Записывает в UINode->Color.MaskA значение 0
101   Если (EnumHasAnyFlags(InMask, ETextureChannelMask::Alpha))
103     Записывает в UINode->Opacity.Expression значение TextureSampler
104     Записывает в UINode->Opacity.Mask значение 1
105     Записывает в UINode->Opacity.MaskR значение 0
106     Записывает в UINode->Opacity.MaskG значение 0
107     Записывает в UINode->Opacity.MaskB значение 0
108     Записывает в UINode->Opacity.MaskA значение 1
111   Вызывает MaterialEditorOnly->FrontMaterial.Connect(0, UINode)
113 Иначе
115   Объявляет — FExpressionInput& Input = MaterialEditorOnly->EmissiveColor;
117   Записывает в Input.Expression значение ConvertNode
118   Записывает в Input.Mask значение 1
119   Записывает в Input.MaskR значение 1
120   Записывает в Input.MaskG значение 1
121   Записывает в Input.MaskB значение 1
122   Записывает в Input.MaskA значение 0
125   Если (EnumHasAnyFlags(InMask, ETextureChannelMask::Alpha))
127     Объявляет — FExpressionInput& Opacity = MaterialEditorOnly->Opacity;
128     Записывает в Opacity.Expression значение TextureSampler
129     Записывает в Opacity.Mask значение 1
130     Записывает в Opacity.MaskR значение 0
131     Записывает в Opacity.MaskG значение 0
132     Записывает в Opacity.MaskB значение 0
133     Записывает в Opacity.MaskA значение 1
137 Записывает в Material->BlendMode значение BLEND_AlphaComposite
139 Вызывает Material->GetExpressionCollection().AddExpression(TextureParameter)
140 Вызывает Material->GetExpressionCollection().AddExpression(TextureSampler)
141 Вызывает Material->GetExpressionCollection().AddExpression(ConvertNode)
142 Записывает в Material->MaterialDomain значение EMaterialDomain::MD_UI
143 Вызывает Material->PostEditChange()
145 Возвращает Material
```

<a id="sym-458681"></a>

## MediaPlayerEditor::MediaImage::Private::CreateGreyscaleMaterial

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 148 · function

```
UMaterial * MediaPlayerEditor::MediaImage::Private::CreateGreyscaleMaterial(UTexture * InTexture,MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel)
```

AST · строки 148–247

```
150 Объявляет — UMaterial* Material = NewObject<UMaterial>(GetTransientPackage(), NAME_None, RF_Transient);
152 Если (!Material)
154   Возвращает {}
157 Объявляет — UMaterialEditorOnlyData* MaterialEditorOnly = Material->GetEditorOnlyData();
159 Объявляет — UMaterialExpressionTextureObjectParameter* TextureParameter = NewObject<UMaterialExpressionTextureObjectParameter>(Material);
161 Вызывает TextureParameter->SetParameterName(TextureParameterName)
162 Записывает в TextureParameter->SamplerSource значение ESamplerSourceMode::SSM_Clamp_WorldGroupSettings
165 Объявляет — UMaterialExpressionTextureSample* TextureSampler = NewObject<UMaterialExpressionTextureSample>(Material);
167 Записывает в TextureSampler->Texture значение InTexture
168 Вызывает TextureSampler->AutoSetSampleType()
169 Записывает в TextureSampler->Texture значение nullptr
171 Вызывает TextureSampler->TextureObject.Connect(0, TextureParameter)
174 Объявляет — using namespace MediaPlayerEditor::MediaImage;
176 Объявляет — UMaterialExpressionConvert* ConvertNode = NewObject<UMaterialExpressionConvert>(Material);
178 Объявляет — FMaterialExpressionConvertInput& ConvertInput = ConvertNode->ConvertInputs.AddDefaulted_GetRef();
179 Записывает в ConvertInput.Type значение EMaterialExpressionConvertType::Vector3
181 Выбор ветви — switch (InChannel)
183   Ветка ETextureChannelMask::Red
184     Вызывает ConvertInput.ExpressionInput.Connect(1, TextureSampler)
185     Выходит из ближайшего цикла или switch — break;
187   Ветка ETextureChannelMask::Green
188     Вызывает ConvertInput.ExpressionInput.Connect(2, TextureSampler)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка ETextureChannelMask::Blue
192     Вызывает ConvertInput.ExpressionInput.Connect(3, TextureSampler)
193     Выходит из ближайшего цикла или switch — break;
195   Ветка ETextureChannelMask::Alpha
196     Вызывает ConvertInput.ExpressionInput.Connect(4, TextureSampler)
197     Выходит из ближайшего цикла или switch — break;
199   Ветка default
200     Возвращает {}
203 Объявляет — FMaterialExpressionConvertOutput& ConvertOutput = ConvertNode->ConvertOutputs.AddDefaulted_GetRef();
204 Записывает в ConvertOutput.Type значение EMaterialExpressionConvertType::Vector3
206 Вызывает ConvertNode->ConvertMappings.Add({ 0, 0, 0, 0 })
207 Вызывает ConvertNode->ConvertMappings.Add({ 0, 0, 0, 1 })
208 Вызывает ConvertNode->ConvertMappings.Add({ 0, 0, 0, 2 })
211 Если (Substrate::IsSubstrateEnabled())
213   Объявляет — UMaterialExpressionSubstrateUI* UINode = NewObject<UMaterialExpressionSubstrateUI>(Material);
214   Записывает в UINode->Material значение Material
216   Записывает в UINode->Color.Expression значение ConvertNode
217   Записывает в UINode->Color.Mask значение 1
218   Записывает в UINode->Color.MaskR значение 1
219   Записывает в UINode->Color.MaskG значение 1
220   Записывает в UINode->Color.MaskB значение 1
221   Записывает в UINode->Color.MaskA значение 0
223   Вызывает MaterialEditorOnly->FrontMaterial.Connect(0, UINode)
225 Иначе
227   Объявляет — FExpressionInput& Input = MaterialEditorOnly->EmissiveColor;
229   Записывает в Input.Expression значение ConvertNode
230   Записывает в Input.Mask значение 1
231   Записывает в Input.MaskR значение 1
232   Записывает в Input.MaskG значение 1
233   Записывает в Input.MaskB значение 1
234   Записывает в Input.MaskA значение 0
238 Записывает в Material->BlendMode значение BLEND_Opaque
240 Вызывает Material->GetExpressionCollection().AddExpression(TextureParameter)
241 Вызывает Material->GetExpressionCollection().AddExpression(TextureSampler)
242 Вызывает Material->GetExpressionCollection().AddExpression(ConvertNode)
243 Записывает в Material->MaterialDomain значение EMaterialDomain::MD_UI
244 Вызывает Material->PostEditChange()
246 Возвращает Material
```

<a id="sym-458682"></a>

## MediaPlayerEditor::MediaImage::Private::CreateInstance

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 249 · function

```
UMaterialInstanceDynamic * MediaPlayerEditor::MediaImage::Private::CreateInstance(UMaterial * InBaseMaterial,UTexture * InTexture)
```

AST · строки 249–260

```
251 Если (!InBaseMaterial || !InTexture)
253   Возвращает nullptr
256 Объявляет — UMaterialInstanceDynamic* Instance = UMaterialInstanceDynamic::Create(InBaseMaterial, GetTransientPackage());
257 Вызывает Instance->SetTextureParameterValue(TextureParameterName, InTexture)
259 Возвращает Instance
```

<a id="sym-458683"></a>

## SMediaImage::SMediaImage

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 266 · function

```
SMediaImage::SMediaImage()
```

AST · строки 266–268

```
267 Инициализирует — : Mask(MediaPlayerEditor::MediaImage::ETextureChannelMask::RGBA)
268 Пустое тело функции.
```

<a id="sym-458684"></a>

## SMediaImage::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 270 · function

```
void SMediaImage::Construct(const FArguments & InArgs,UTexture * InTexture)
```

AST · строки 270–295

```
272 Записывает в TextureWeak значение InTexture
275 Записывает в BrushImageSize значение InArgs._BrushImageSize
277 Если (InTexture != nullptr)
280   Записывает в MaterialBrush значение MakeShareable(new FSlateBrush())
283   Вызывает SetChannelMask(Mask)
286 Операция — ChildSlot [ SNew(SScaleBox) .Stretch_Lambda([]() -> EStretch::Type { return EStretch::Fill; }) [ SNew(SImage) .Image(MaterialBrush.IsValid() ? MaterialBrush.Get() : FAppStyle::GetBrush("WhiteTexture")) ] ]
```

<a id="sym-458685"></a>

## SMediaImage::Construct::__anonda2e66e20102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 289 · function

```
EStretch::Type SMediaImage::Construct::__anonda2e66e20102()
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — []
289 Возвращает EStretch::Fill
```

<a id="sym-458686"></a>

## SMediaImage::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 297 · function

```
void SMediaImage::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 297–307

```
299 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
301 Если (MaterialBrush.IsValid() && BrushImageSize.IsSet())
303   Объявляет — FVector2D Size = BrushImageSize.Get();
304   Записывает в MaterialBrush->ImageSize.X значение static_cast<float>(Size.X)
305   Записывает в MaterialBrush->ImageSize.Y значение static_cast<float>(Size.Y)
```

<a id="sym-458687"></a>

## SMediaImage::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 309 · function

```
MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaImage::GetChannelMask() const
```

AST · строки 309–312

```
311 Возвращает Mask
```

<a id="sym-458688"></a>

## SMediaImage::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImage.cpp, строка 314 · function

```
void SMediaImage::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

AST · строки 314–375

```
316 Объявляет — using namespace MediaPlayerEditor::MediaImage;
318 Объявляет — UTexture* Texture = TextureWeak.Get();
320 Если (!Texture)
322   Завершает вызов без значения
326 Если (!EnumHasAnyFlags(InMask, ETextureChannelMask::RGBA))
328   Завершает вызов без значения
331 Объявляет — UMaterial* MaskMaterial = nullptr;
333 Если (const TStrongObjectPtr<UMaterial>* CachedMaterial = CachedMaterials.Find(InMask))
335   Записывает в MaskMaterial значение CachedMaterial->Get()
337 Иначе
339   Выбор ветви — switch (InMask)
341     Ветка ETextureChannelMask::Red
342     Ветка ETextureChannelMask::Green
343     Ветка ETextureChannelMask::Blue
344     Ветка ETextureChannelMask::Alpha
346       Записывает в MaskMaterial значение Private::CreateGreyscaleMaterial(Texture, InMask)
347       Выходит из ближайшего цикла или switch — break;
349     Ветка default
351       Записывает в MaskMaterial значение Private::CreateChannelMaskMaterial(Texture, InMask)
352       Выходит из ближайшего цикла или switch — break;
355   Если (!MaskMaterial)
357     Завершает вызов без значения
361   Вызывает CachedMaterials.Add(InMask, TStrongObjectPtr<UMaterial>(MaskMaterial))
364 Если (MaskMaterial)
366   Вызывает MaterialAInstance.Reset(Private::CreateInstance(MaskMaterial, Texture))
368   Если (MaterialBrush.IsValid())
370     Вызывает MaterialBrush->SetResourceObject(MaterialAInstance.Get())
373   Записывает в Mask значение InMask
```

<a id="sym-458689"></a>

## SMediaImageTextureChannelToggle::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImageTextureChannelToggle.cpp, строка 14 · function

```
void SMediaImageTextureChannelToggle::Construct(const FArguments & InArgs,TSharedPtr<SMediaPlayerEditorViewer> InViewer,MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel,TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 14–69

```
17 Записывает в ViewerWeak значение InViewer
18 Записывает в Channel значение InChannel
19 Записывает в CommandListWeak значение InCommandList
21 Объявляет — using namespace MediaPlayerEditor::MediaImage;
23 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
24 Объявляет — TSharedPtr<FUICommandInfo> Command;
26 Выбор ветви — switch (InChannel)
28   Ветка ETextureChannelMask::Red
29     Записывает в Command значение Commands.ToggledRedTextureChannel
30     Выходит из ближайшего цикла или switch — break;
32   Ветка ETextureChannelMask::Green
33     Записывает в Command значение Commands.ToggledGreenTextureChannel
34     Выходит из ближайшего цикла или switch — break;
36   Ветка ETextureChannelMask::Blue
37     Записывает в Command значение Commands.ToggledBlueTextureChannel
38     Выходит из ближайшего цикла или switch — break;
40   Ветка ETextureChannelMask::Alpha
41     Записывает в Command значение Commands.ToggledAlphaTextureChannel
42     Выходит из ближайшего цикла или switch — break;
44   Ветка default
45     Вызывает check(false)
46     Завершает вызов без значения
49 Операция — ChildSlot [ SNew(SBox) .Padding(1.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "TextureEditor.ChannelButtonStyle") .BorderBackgroundColor(this, &SMediaImageTextureChannelToggle::GetChannelButtonBackgroundColor) .ForegroundColor(this, &SMediaImageTextureChannelToggle::GetChannelButtonForegroundColor) .OnCheckStateChanged(this, &SMediaImageTextureChannelToggle::OnChannelButtonCheckStateChanged) .IsChecked(this, &SMediaImageTextureChannelToggle::OnGetChannelButtonCheckState) .IsEnabled(this, &SMediaImageTextureChannelToggle::IsChannelButtonEnabled) .ToolTipText(Command->GetDescription()) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TextureEditor.ChannelButtonFont")) .Text(Command->GetLabel()) ] ] ]
```

<a id="sym-458690"></a>

## SMediaImageTextureChannelToggle::GetChannelButtonBackgroundColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImageTextureChannelToggle.cpp, строка 71 · function

```
FSlateColor SMediaImageTextureChannelToggle::GetChannelButtonBackgroundColor() const
```

AST · строки 71–102

```
73 Объявляет — using namespace MediaPlayerEditor::MediaImage;
75 Объявляет — FSlateColor Dropdown = FAppStyle::Get().GetSlateColor("Colors.Dropdown");
77 Объявляет — TSharedPtr<SMediaPlayerEditorViewer> Viewer = ViewerWeak.Pin();
79 Если (!Viewer.IsValid())
81   Возвращает FLinearColor::White
84 Выбор ветви — switch (Channel)
86   Ветка ETextureChannelMask::Red
87     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Red : FLinearColor::White
89   Ветка ETextureChannelMask::Green
90     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Green : FLinearColor::White
92   Ветка ETextureChannelMask::Blue
93     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Blue : FLinearColor::White
95   Ветка ETextureChannelMask::Alpha
96     Возвращает FLinearColor::White
98   Ветка default
99     Вызывает check(false)
100     Возвращает FSlateColor()
```

<a id="sym-458691"></a>

## SMediaImageTextureChannelToggle::GetChannelButtonForegroundColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImageTextureChannelToggle.cpp, строка 104 · function

```
FSlateColor SMediaImageTextureChannelToggle::GetChannelButtonForegroundColor() const
```

AST · строки 104–135

```
106 Объявляет — using namespace MediaPlayerEditor::MediaImage;
108 Объявляет — FSlateColor DefaultForeground = FAppStyle::Get().GetSlateColor("Colors.Foreground");
110 Объявляет — TSharedPtr<SMediaPlayerEditorViewer> Viewer = ViewerWeak.Pin();
112 Если (!Viewer.IsValid())
114   Возвращает DefaultForeground
117 Выбор ветви — switch (Channel)
119   Ветка ETextureChannelMask::Red
120     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Black : DefaultForeground
122   Ветка ETextureChannelMask::Green
123     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Black : DefaultForeground
125   Ветка ETextureChannelMask::Blue
126     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Black : DefaultForeground
128   Ветка ETextureChannelMask::Alpha
129     Возвращает Viewer->IsChannelMasked(Channel) ? FLinearColor::Black : DefaultForeground
131   Ветка default
132     Вызывает check(false)
133     Возвращает FSlateColor::UseForeground()
```

<a id="sym-458692"></a>

## SMediaImageTextureChannelToggle::OnGetChannelButtonCheckState

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImageTextureChannelToggle.cpp, строка 137 · function

```
ECheckBoxState SMediaImageTextureChannelToggle::OnGetChannelButtonCheckState() const
```

AST · строки 137–148

```
139 Если (TSharedPtr<SMediaPlayerEditorViewer> Viewer = ViewerWeak.Pin())
141   Если (Viewer->IsChannelMasked(Channel))
143     Возвращает ECheckBoxState::Checked
147 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-458693"></a>

## SMediaImageTextureChannelToggle::IsChannelButtonEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImageTextureChannelToggle.cpp, строка 150 · function

```
bool SMediaImageTextureChannelToggle::IsChannelButtonEnabled() const
```

AST · строки 150–161

```
152 Если (TSharedPtr<SMediaPlayerEditorViewer> Viewer = ViewerWeak.Pin())
154   Если (UMediaPlayer* MediaPlayer = Viewer->GetMediaPlayer())
156     Возвращает MediaPlayer->IsReady()
160 Возвращает false
```

<a id="sym-458694"></a>

## SMediaImageTextureChannelToggle::OnChannelButtonCheckStateChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaImageTextureChannelToggle.cpp, строка 163 · function

```
void SMediaImageTextureChannelToggle::OnChannelButtonCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 163–205

```
165 Объявляет — using namespace MediaPlayerEditor::MediaImage;
167 Объявляет — TSharedPtr<SMediaPlayerEditorViewer> Viewer = ViewerWeak.Pin();
169 Если (!Viewer.IsValid())
171   Завершает вызов без значения
174 Объявляет — TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin();
176 Если (!CommandList.IsValid())
178   Завершает вызов без значения
181 Объявляет — const FMediaPlayerEditorCommands& Commands = FMediaPlayerEditorCommands::Get();
183 Выбор ветви — switch (Channel)
185   Ветка ETextureChannelMask::Red
186     Вызывает CommandList->TryExecuteAction(Commands.ToggledRedTextureChannel.ToSharedRef())
187     Выходит из ближайшего цикла или switch — break;
189   Ветка ETextureChannelMask::Green
190     Вызывает CommandList->TryExecuteAction(Commands.ToggledGreenTextureChannel.ToSharedRef())
191     Выходит из ближайшего цикла или switch — break;
193   Ветка ETextureChannelMask::Blue
194     Вызывает CommandList->TryExecuteAction(Commands.ToggledBlueTextureChannel.ToSharedRef())
195     Выходит из ближайшего цикла или switch — break;
197   Ветка ETextureChannelMask::Alpha
198     Вызывает CommandList->TryExecuteAction(Commands.ToggledAlphaTextureChannel.ToSharedRef())
199     Выходит из ближайшего цикла или switch — break;
201   Ветка default
202     Вызывает check(false)
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-458695"></a>

## SMediaPlayerEditorCache::SMediaPlayerEditorCache

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 19 · function

```
SMediaPlayerEditorCache::SMediaPlayerEditorCache()
```

AST · строки 19–21

```
20 Инициализирует — : MediaPlayer(nullptr)
21 Пустое тело функции.
```

<a id="sym-458696"></a>

## SMediaPlayerEditorCache::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 27 · function

```
void SMediaPlayerEditorCache::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 27–35

```
29 Записывает в MediaPlayer значение &InMediaPlayer
30 Записывает в Style значение InStyle
32 Записывает в PositionMarkerMargin значение InArgs._PositionMarkerMargin
33 Записывает в PositionMarkerSize значение InArgs._PositionMarkerSize
34 Записывает в ProgressBarHeight значение InArgs._ProgressBarHeight
```

<a id="sym-458697"></a>

## SMediaPlayerEditorCache::ComputeDesiredSize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 41 · function

```
FVector2D SMediaPlayerEditorCache::ComputeDesiredSize(float) const
```

AST · строки 41–44

```
43 Возвращает FVector2D(0.0f, ProgressBarHeight.Get() + PositionMarkerMargin.Get() + PositionMarkerSize.Get())
```

<a id="sym-458698"></a>

## SMediaPlayerEditorCache::OnPaint

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 47 · function

```
int32 SMediaPlayerEditorCache::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 47–70

```
50 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X, ProgressBarHeight.Get()), FSlateLayoutTransform()), FCoreStyle::Get().GetBrush("GenericWhiteBox"), ESlateDrawEffect::None, InWidgetStyle.GetColorAndOpacityTint() * FLinearColor::Black )
59 Операция — ++LayerId
62 Если (MediaPlayer->IsReady())
64   Вызывает DrawSampleCache(EMediaTrackType::Audio, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, 0.0f, 0.5f)
65   Вызывает DrawSampleCache(EMediaTrackType::Video, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, 0.5f, 0.5f)
66   Вызывает DrawPlayerPosition(MediaPlayer->GetDisplayTime(), AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, FLinearColor::Gray)
69 Возвращает LayerId + 1
```

<a id="sym-458699"></a>

## SMediaPlayerEditorCache::DrawPlayerPosition

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 76 · function

```
void SMediaPlayerEditorCache::DrawPlayerPosition(FTimespan Time,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FLinearColor & Color) const
```

AST · строки 76–93

```
78 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
80 Объявляет — const FTimespan Duration = MediaPlayer->GetDuration();
81 Объявляет — const float MarkerSize = PositionMarkerSize.Get();
83 Объявляет — const float DrawOffset = static_cast<float>(FTimespan::Ratio(Time, Duration) * AllottedGeometry.Size.X - 0.5f * MarkerSize);
85 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(PositionMarkerSize.Get(), MarkerSize), FSlateLayoutTransform(FVector2f(DrawOffset, ProgressBarHeight.Get() + PositionMarkerMargin.Get()))), GenericBrush, ESlateDrawEffect::None, InWidgetStyle.GetColorAndOpacityTint() * Color )
```

<a id="sym-458700"></a>

## SMediaPlayerEditorCache::DrawSampleCache

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 96 · function

```
void SMediaPlayerEditorCache::DrawSampleCache(EMediaTrackType TrackType,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,float YPos,float YScale) const
```

AST · строки 96–118

```
98 Объявляет — auto PlayerFacade = MediaPlayer->GetPlayerFacade();
99 Объявляет — TRangeSet<FTimespan> CacheRangeSet;
101 Вызывает PlayerFacade->QueryCacheState(TrackType, EMediaCacheState::Pending, CacheRangeSet)
102 Вызывает DrawSampleStates(CacheRangeSet, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, FLinearColor::Gray, YPos, YScale)
104 Вызывает CacheRangeSet.Empty()
106 Вызывает PlayerFacade->QueryCacheState(TrackType, EMediaCacheState::Loading, CacheRangeSet)
107 Вызывает DrawSampleStates(CacheRangeSet, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, FLinearColor::Yellow, YPos, YScale)
109 Вызывает CacheRangeSet.Empty()
111 Вызывает PlayerFacade->QueryCacheState(TrackType, EMediaCacheState::Loaded, CacheRangeSet)
112 Вызывает DrawSampleStates(CacheRangeSet, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, FLinearColor(0.10616f, 0.48777f, 0.10616f), YPos, YScale)
114 Вызывает CacheRangeSet.Empty()
116 Вызывает PlayerFacade->QueryCacheState(TrackType, EMediaCacheState::Cached, CacheRangeSet)
117 Вызывает DrawSampleStates(CacheRangeSet, AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, FLinearColor(0.07059f, 0.32941f, 0.07059f), YPos, YScale)
```

<a id="sym-458701"></a>

## SMediaPlayerEditorCache::DrawSampleStates

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.cpp, строка 121 · function

```
void SMediaPlayerEditorCache::DrawSampleStates(const TRangeSet<FTimespan> & RangeSet,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FLinearColor & Color,float YPos,float YScale) const
```

AST · строки 121–150

```
123 Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
125 Объявляет — const FTimespan Duration = MediaPlayer->GetDuration();
127 Объявляет — FSlateClippingZone ClippingZone(AllottedGeometry);
128 Вызывает OutDrawElements.PushClip(ClippingZone)
130 Объявляет — TArray<TRange<FTimespan>> Ranges;
131 Вызывает RangeSet.GetRanges(Ranges)
133 Перебор — for (auto& Range : Ranges)
135   Объявляет — const float DrawOffset = static_cast<float>(FMath::RoundToNegativeInfinity(FTimespan::Ratio(Range.GetLowerBoundValue(), Duration) * AllottedGeometry.Size.X));
136   Объявляет — const float DrawSize = static_cast<float>(FMath::RoundToPositiveInfinity(FTimespan::Ratio(Range.Size<FTimespan>(), Duration) * AllottedGeometry.Size.X));
137   Объявляет — const float BarHeight = ProgressBarHeight.Get();
139   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(DrawSize, YScale * BarHeight), FSlateLayoutTransform(FVector2f(DrawOffset, YPos * BarHeight))), GenericBrush, ESlateDrawEffect::None, InWidgetStyle.GetColorAndOpacityTint() * Color )
149 Вызывает OutDrawElements.PopClip()
```

<a id="sym-458702"></a>

## SMediaPlayerEditorCache::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 25 · function

```
SMediaPlayerEditorCache::SLATE_BEGIN_ARGS(SMediaPlayerEditorCache)
```

AST · строки 25–29

```
26 Инициализирует — : _PositionMarkerMargin(2.0f) , _PositionMarkerSize(2.0f) , _ProgressBarHeight(10.0f)
29 Пустое тело функции.
```

<a id="sym-458703"></a>

## SMediaPlayerEditorCache::SLATE_ATTRIBUTE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 32 · prototype

```
SMediaPlayerEditorCache::SLATE_ATTRIBUTE(float,PositionMarkerMargin)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Top margin of the position marker (in pixels).
```

<a id="sym-458704"></a>

## SMediaPlayerEditorCache::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 54 · prototype

```
void SMediaPlayerEditorCache::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458696)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The UMediaPlayer asset to show the details for.
@param InStyle The style set to use.
```

<a id="sym-458705"></a>

## SMediaPlayerEditorCache::ComputeDesiredSize

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 60 · prototype

```
FVector2D SMediaPlayerEditorCache::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458697)

<a id="sym-458706"></a>

## SMediaPlayerEditorCache::OnPaint

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 61 · prototype

```
int32 SMediaPlayerEditorCache::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458698)

<a id="sym-458707"></a>

## SMediaPlayerEditorCache::DrawPlayerPosition

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 66 · prototype

```
void SMediaPlayerEditorCache::DrawPlayerPosition(FTimespan Time,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458699)

Комментарий исходника

```
Draw the media player's current play head position.
```

<a id="sym-458708"></a>

## SMediaPlayerEditorCache::DrawSampleCache

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 69 · prototype

```
void SMediaPlayerEditorCache::DrawSampleCache(EMediaTrackType TrackType,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,float YPos,float YScale) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458700)

Комментарий исходника

```
Draw the caching state of the specified track type.
```

<a id="sym-458709"></a>

## SMediaPlayerEditorCache::DrawSampleStates

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorCache.h, строка 72 · prototype

```
void SMediaPlayerEditorCache::DrawSampleStates(const TRangeSet<FTimespan> & RangeSet,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FLinearColor & Color,float YPos,float YScale) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458701)

Комментарий исходника

```
Draw the caching state of the given media samples.
```

<a id="sym-458710"></a>

## SMediaPlayerEditorDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorDetails.cpp, строка 16 · function

```
void SMediaPlayerEditorDetails::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 16–54

```
18 Записывает в MediaPlayer значение &InMediaPlayer
21 Объявляет — FDetailsViewArgs DetailsViewArgs;
23 Записывает в DetailsViewArgs.bAllowSearch значение true
24 Записывает в DetailsViewArgs.bHideSelectionTip значение true
25 Записывает в DetailsViewArgs.bLockable значение false
26 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
27 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
28 Записывает в DetailsViewArgs.bShowOptions значение true
29 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
32 Объявляет — TSharedPtr<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
34 Вызывает DetailsView->SetIsPropertyVisibleDelegate( FIsPropertyVisible::CreateLambda( [](const FPropertyAndParent& InPropertyAndParent) -> bool { static const FLazyName HorizontalFieldOfViewName = "HorizontalFieldOfView"; static const FLazyName VerticalFieldOfViewName = "VerticalFieldOfView"; static const FLazyName ViewRotationName = "ViewRotation"; return (InPropertyAndParent.Property.GetFName() != HorizontalFieldOfViewName && InPropertyAndParent.Property.GetFName() != VerticalFieldOfViewName && InPropertyAndParent.Property.GetFName() != ViewRotationName); } ))
48 Вызывает DetailsView->SetObject(MediaPlayer)
50 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-458711"></a>

## SMediaPlayerEditorDetails::Construct::__anon0685fc390102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorDetails.cpp, строка 37 · function

```
bool SMediaPlayerEditorDetails::Construct::__anon0685fc390102(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 37–45

```
36 Захват лямбды — []
38 Объявляет — static const FLazyName HorizontalFieldOfViewName = "HorizontalFieldOfView";
39 Объявляет — static const FLazyName VerticalFieldOfViewName = "VerticalFieldOfView";
40 Объявляет — static const FLazyName ViewRotationName = "ViewRotation";
42 Возвращает (InPropertyAndParent.Property.GetFName() != HorizontalFieldOfViewName && InPropertyAndParent.Property.GetFName() != VerticalFieldOfViewName && InPropertyAndParent.Property.GetFName() != ViewRotationName)
```

<a id="sym-458712"></a>

## SMediaPlayerEditorDetails::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorDetails.h, строка 20 · function

```
SMediaPlayerEditorDetails::SLATE_BEGIN_ARGS(SMediaPlayerEditorDetails)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-458713"></a>

## SMediaPlayerEditorDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorDetails.h, строка 32 · prototype

```
void SMediaPlayerEditorDetails::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458710)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The MediaPlayer asset to show the details for.
@param InStyleSet The style set to use.
```

<a id="sym-458714"></a>

## RatesToText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.cpp, строка 29 · function

```
FText RatesToText(TRangeSet<float> Rates)
```

AST · строки 29–61

```
31 Объявляет — static const FNumberFormattingOptions Options = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1) .SetUseGrouping(false);
36 Объявляет — TArray<TRange<float>> OutRanges;
37 Вызывает Rates.GetRanges(OutRanges)
39 Объявляет — FString String;
41 Цикл — for (int32 RangeIndex = 0; RangeIndex < OutRanges.Num(); ++RangeIndex)
43   Если (RangeIndex > 0)
45     Обновляет String операцией += с TEXT(", ")
48   Объявляет — const TRange<float>& Range = OutRanges[RangeIndex];
50   Если (Range.IsDegenerate())
52     Обновляет String операцией += с FText::Format(LOCTEXT("DegenerateRateFormat", "{0}"), FText::AsNumber(Range.GetLowerBoundValue(), &Options)).ToString()
54   Иначе
56     Обновляет String операцией += с FText::Format(LOCTEXT("NormalRatesFormat", "{0} to {1}"), FText::AsNumber(Range.GetLowerBoundValue(), &Options), FText::AsNumber(Range.GetUpperBoundValue(), &Options)).ToString()
60 Возвращает FText::FromString(String)
```

<a id="sym-458715"></a>

## SMediaPlayerEditorInfo::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.cpp, строка 67 · function

```
void SMediaPlayerEditorInfo::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 67–107

```
69 Записывает в MediaPlayer значение &InMediaPlayer
71 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(4.0f) [ SAssignNew(InfoTextBlock, STextBlock) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .HAlign(HAlign_Right) .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("CopyClipboardButtonText", "Copy to Clipboard")) .ToolTipText(LOCTEXT("CopyClipboardButtonHint", "Copy the media information to the the clipboard")) .OnClicked_Lambda([this]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*InfoTextBlock->GetText().ToString()); return FReply::Handled(); }) ] ] ]
106 Вызывает MediaPlayer->OnMediaEvent().AddSP(this, &SMediaPlayerEditorInfo::HandleMediaPlayerMediaEvent)
```

<a id="sym-458716"></a>

## SMediaPlayerEditorInfo::Construct::__anon9b8a2c9f0102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.cpp, строка 98 · function

```
FReply SMediaPlayerEditorInfo::Construct::__anon9b8a2c9f0102()
```

Лямбда AST · строки 98–101

```
98 Захват лямбды — [this]
99 Вызывает FPlatformApplicationMisc::ClipboardCopy(*InfoTextBlock->GetText().ToString())
100 Возвращает FReply::Handled()
```

<a id="sym-458717"></a>

## SMediaPlayerEditorInfo::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.cpp, строка 113 · function

```
void SMediaPlayerEditorInfo::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

AST · строки 113–172

```
115 Объявляет — static FText NoMediaText = LOCTEXT("NoMediaOpened", "No media opened");
117 Если ((Event == EMediaEvent::MediaOpened) || (Event == EMediaEvent::MediaOpenFailed) || (Event == EMediaEvent::TracksChanged))
119   Объявляет — TSharedRef<FMediaPlayerFacade, ESPMode::ThreadSafe> PlayerFacade = MediaPlayer->GetPlayerFacade();
121   Если (!PlayerFacade->GetUrl().IsEmpty())
123     Объявляет — const FText ThinnedRatesText = RatesToText(PlayerFacade->GetSupportedRates(false));
124     Объявляет — const FText UnthinnedRatesText = RatesToText(PlayerFacade->GetSupportedRates(true));
126     Объявляет — FFormatNamedArguments Arguments;
128     Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
130     Вызывает Arguments.Add(TEXT("PlayerName"), FText::FromName(PlayerFacade->GetPlayerName()))
131     Вызывает Arguments.Add(TEXT("SupportsScrubbing"), PlayerFacade->CanScrub() ? CoreTexts.Yes : CoreTexts.No)
132     Вызывает Arguments.Add(TEXT("SupportsSeeking"), PlayerFacade->CanSeek() ? CoreTexts.Yes : CoreTexts.No)
133     Вызывает Arguments.Add(TEXT("PlayerInfo"), FText::FromString(PlayerFacade->GetInfo()))
135     Вызывает Arguments.Add(TEXT("ThinnedRates"), ThinnedRatesText.IsEmpty() ? LOCTEXT("RateNotSupported", "Not supported") : ThinnedRatesText )
140     Вызывает Arguments.Add(TEXT("UnthinnedRates"), UnthinnedRatesText.IsEmpty() ? LOCTEXT("RateNotSupported", "Not supported") : UnthinnedRatesText )
146     Вызывает InfoTextBlock->SetText( FText::Format(INVTEXT( "Player: {PlayerName}\n" "\n" "Play Rates\n" "    Thinned: {ThinnedRates}\n" "    Unthinned: {UnthinnedRates}\n" "\n" "Capabilities\n" "    Scrubbing: {SupportsScrubbing}\n" "    Seeking: {SupportsSeeking}\n" "\n" "{PlayerInfo}"), Arguments ) )
163   Иначе
165     Вызывает InfoTextBlock->SetText(NoMediaText)
168 Иначе
168   Если (Event == EMediaEvent::MediaClosed)
170     Вызывает InfoTextBlock->SetText(NoMediaText)
```

<a id="sym-458718"></a>

## SMediaPlayerEditorInfo::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.h, строка 22 · function

```
SMediaPlayerEditorInfo::SLATE_BEGIN_ARGS(SMediaPlayerEditorInfo)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-458719"></a>

## SMediaPlayerEditorInfo::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.h, строка 34 · prototype

```
void SMediaPlayerEditorInfo::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458715)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The MediaPlayer asset to show the information for.
@param InStyleSet The style set to use.
```

<a id="sym-458720"></a>

## SMediaPlayerEditorInfo::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorInfo.h, строка 39 · prototype

```
void SMediaPlayerEditorInfo::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0459.md#sym-458717)

Комментарий исходника

```
Callback for events from the media player.
```

<a id="sym-458721"></a>

## SMediaPlayerEditorMedia::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 34 · function

```
void SMediaPlayerEditorMedia::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 34–70

```
36 Записывает в MediaPlayer значение &InMediaPlayer
37 Записывает в Style значение InStyle
40 Объявляет — FAssetPickerConfig AssetPickerConfig;
42 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMediaPlaylist::StaticClass()->GetClassPathName())
43 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMediaSource::StaticClass()->GetClassPathName())
44 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
46 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoMediaSourcesFound", "No media sources or play lists found.")
47 Записывает в AssetPickerConfig.bAllowDragging значение false
48 Записывает в AssetPickerConfig.bAutohideSearchBar значение true
49 Записывает в AssetPickerConfig.bCanShowClasses значение false
50 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение true
51 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
52 Записывает в AssetPickerConfig.ThumbnailScale значение 0.1f
54 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP(this, &SMediaPlayerEditorMedia::HandleAssetPickerAssetDoubleClicked)
55 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SMediaPlayerEditorMedia::HandleAssetPickerAssetEnterPressed)
56 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SMediaPlayerEditorMedia::HandleAssetPickerGetAssetContextMenu)
59 Объявляет — auto& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
61 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ToolTipText(LOCTEXT("DoubleClickToAddToolTip", "Double-click a media source or playlist to open it in the player.")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-458722"></a>

## SMediaPlayerEditorMedia::OpenMediaAsset

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 76 · function

```
void SMediaPlayerEditorMedia::OpenMediaAsset(UObject * Asset)
```

AST · строки 76–102

```
78 Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(Asset);
80 Если (MediaSource != nullptr)
82   Объявляет — FMediaPlayerOptions Options;
83   Вызывает Options.SetAllAsOptional()
84   Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::Environment(), MediaPlayerOptionValues::Environment_Preview())
85   Если (!MediaPlayer->OpenSourceWithOptions(MediaSource, Options))
87     Вызывает ShowMediaOpenFailedMessage()
90   Завершает вызов без значения
93 Объявляет — UMediaPlaylist* MediaPlaylist = Cast<UMediaPlaylist>(Asset);
95 Если (MediaPlaylist != nullptr)
97   Если (!MediaPlayer->OpenPlaylist(MediaPlaylist))
99     Вызывает ShowMediaOpenFailedMessage()
```

<a id="sym-458723"></a>

## SMediaPlayerEditorMedia::ShowMediaOpenFailedMessage

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 105 · function

```
void SMediaPlayerEditorMedia::ShowMediaOpenFailedMessage()
```

AST · строки 105–113

```
107 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("MediaOpenFailedError", "The media failed to open. Check Output Log for details!"));
109 Записывает в NotificationInfo.ExpireDuration значение 2.0f
112 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-458724"></a>

## SMediaPlayerEditorMedia::HandleAssetPickerAssetDoubleClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 119 · function

```
void SMediaPlayerEditorMedia::HandleAssetPickerAssetDoubleClicked(const struct FAssetData & AssetData)
```

AST · строки 119–122

```
121 Вызывает OpenMediaAsset(AssetData.GetAsset())
```

<a id="sym-458725"></a>

## SMediaPlayerEditorMedia::HandleAssetPickerAssetEnterPressed

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 125 · function

```
void SMediaPlayerEditorMedia::HandleAssetPickerAssetEnterPressed(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 125–131

```
127 Если (SelectedAssets.Num() > 0)
129   Вызывает OpenMediaAsset(SelectedAssets[0].GetAsset())
```

<a id="sym-458726"></a>

## SMediaPlayerEditorMedia::RegisterMenus

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 133 · function

```
void SMediaPlayerEditorMedia::RegisterMenus()
```

AST · строки 133–230

```
135 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AssetPickerAssetContextMenuName);
137 Объявляет — FToolMenuSection& Section = Menu->AddSection("MediaSection", LOCTEXT("MediaSection", "Media"));
138 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( "Edit", LOCTEXT("EditMenuAction", "Edit..."), LOCTEXT("EditMenuActionTooltip", "Opens the selected asset for edit."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Edit"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>()) { if (Context->SelectedAsset) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Context->SelectedAsset); } } }) ))
156 Вызывает Section.AddDynamicEntry("Open", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UMediaPlayerEditorMediaContext* Context = InSection.FindContext<UMediaPlayerEditorMediaContext>()) { InSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Open", LOCTEXT("OpenMenuAction", "Open"), LOCTEXT("OpenMenuActionTooltip", "Open this media asset in the player"), FSlateIcon(Context->StyleSetName, "MediaPlayerEditor.NextMedia.Small"), FToolMenuExecuteAction::CreateLambda([=](const FToolMenuContext& InContext) { if (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>()) { if (Context->MediaPlayerEditorMedia.IsValid()) { Context->MediaPlayerEditorMedia.Pin()->OpenMediaAsset(Context->SelectedAsset); } } }) )); } }))
181 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetSection", LOCTEXT("AssetSection", "Asset"));
182 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( "FindInCbMenuAction", LOCTEXT("FindInCbMenuAction", "Find in Content Browser"), LOCTEXT("FindInCbMenuActionTooltip", "Summons the Content Browser and navigates to the selected asset"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>()) { TArray<UObject*> AssetsToSync = TArrayBuilder<UObject*>().Add(Context->SelectedAsset); GEditor->SyncBrowserToObjects(AssetsToSync); } }) ))
197 Вызывает Section.AddDynamicEntry("OpenInFileManager", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UMediaPlayerEditorMediaContext* Context = InSection.FindContext<UMediaPlayerEditorMediaContext>()) { if (UFileMediaSource* FileMediaSource = Cast<UFileMediaSource>(Context->SelectedAsset)) { FFormatNamedArguments Args; { Args.Add(TEXT("FileManagerName"), FPlatformMisc::GetFileManagerName()); } TWeakObjectPtr<UFileMediaSource> FileMediaSourceWeak = FileMediaSource; InSection.AddEntry(FToolMenuEntry::InitMenuEntry( "OpenInFileManager", FText::Format(LOCTEXT("OpenInFileManager", "Show Media File in {FileManagerName}"), Args), LOCTEXT("OpenInFileManagerTooltip", "Finds the media file that this asset points to on disk"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"), FUIAction( FExecuteAction::CreateLambda([=]() { if (FileMediaSourceWeak.IsValid()) { FPlatformProcess::ExploreFolder(*FileMediaSourceWeak->GetFullPath()); } }), FCanExecuteAction::CreateLambda([=]() -> bool { return FileMediaSourceWeak.IsValid() && FileMediaSourceWeak->Validate(); }) ) )); } } }))
```

<a id="sym-458727"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 144 · function

```
SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130102(const FToolMenuContext& InContext)
```

Лямбда AST · строки 144–152

```
143 Захват лямбды — []
145 Если (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>())
147   Если (Context->SelectedAsset)
149     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Context->SelectedAsset)
```

<a id="sym-458728"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 157 · function

```
SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130202(FToolMenuSection& InSection)
```

Лямбда AST · строки 157–177

```
156 Захват лямбды — []
158 Если (UMediaPlayerEditorMediaContext* Context = InSection.FindContext<UMediaPlayerEditorMediaContext>())
160   Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( "Open", LOCTEXT("OpenMenuAction", "Open"), LOCTEXT("OpenMenuActionTooltip", "Open this media asset in the player"), FSlateIcon(Context->StyleSetName, "MediaPlayerEditor.NextMedia.Small"), FToolMenuExecuteAction::CreateLambda([=](const FToolMenuContext& InContext) { if (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>()) { if (Context->MediaPlayerEditorMedia.IsValid()) { Context->MediaPlayerEditorMedia.Pin()->OpenMediaAsset(Context->SelectedAsset); } } }) ))
```

<a id="sym-458729"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130202::__anonebfb36130302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 166 · function

```
SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130202::__anonebfb36130302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 166–174

```
165 Захват лямбды — [=]
167 Если (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>())
169   Если (Context->MediaPlayerEditorMedia.IsValid())
171     Вызывает Context->MediaPlayerEditorMedia.Pin()->OpenMediaAsset(Context->SelectedAsset)
```

<a id="sym-458730"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 188 · function

```
SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130402(const FToolMenuContext& InContext)
```

Лямбда AST · строки 188–194

```
187 Захват лямбды — []
189 Если (UMediaPlayerEditorMediaContext* Context = InContext.FindContext<UMediaPlayerEditorMediaContext>())
191   Объявляет — TArray<UObject*> AssetsToSync = TArrayBuilder<UObject*>().Add(Context->SelectedAsset);
192   Вызывает GEditor->SyncBrowserToObjects(AssetsToSync)
```

<a id="sym-458731"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 198 · function

```
SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130502(FToolMenuSection& InSection)
```

Лямбда AST · строки 198–228

```
197 Захват лямбды — []
199 Если (UMediaPlayerEditorMediaContext* Context = InSection.FindContext<UMediaPlayerEditorMediaContext>())
201   Если (UFileMediaSource* FileMediaSource = Cast<UFileMediaSource>(Context->SelectedAsset))
203     Объявляет — FFormatNamedArguments Args;
205     Вызывает Args.Add(TEXT("FileManagerName"), FPlatformMisc::GetFileManagerName())
208     Объявляет — TWeakObjectPtr<UFileMediaSource> FileMediaSourceWeak = FileMediaSource;
209     Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( "OpenInFileManager", FText::Format(LOCTEXT("OpenInFileManager", "Show Media File in {FileManagerName}"), Args), LOCTEXT("OpenInFileManagerTooltip", "Finds the media file that this asset points to on disk"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"), FUIAction( FExecuteAction::CreateLambda([=]() { if (FileMediaSourceWeak.IsValid()) { FPlatformProcess::ExploreFolder(*FileMediaSourceWeak->GetFullPath()); } }), FCanExecuteAction::CreateLambda([=]() -> bool { return FileMediaSourceWeak.IsValid() && FileMediaSourceWeak->Validate(); }) ) ))
```

<a id="sym-458732"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130502::__anonebfb36130602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 215 · function

```
SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130502::__anonebfb36130602()
```

Лямбда AST · строки 215–220

```
215 Захват лямбды — [=]
216 Если (FileMediaSourceWeak.IsValid())
218   Вызывает FPlatformProcess::ExploreFolder(*FileMediaSourceWeak->GetFullPath())
```

<a id="sym-458733"></a>

## SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130502::__anonebfb36130702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 221 · function

```
bool SMediaPlayerEditorMedia::RegisterMenus::__anonebfb36130502::__anonebfb36130702()
```

Лямбда AST · строки 221–223

```
221 Захват лямбды — [=]
222 Возвращает FileMediaSourceWeak.IsValid() && FileMediaSourceWeak->Validate()
```

<a id="sym-458734"></a>

## SMediaPlayerEditorMedia::HandleAssetPickerGetAssetContextMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.cpp, строка 232 · function

```
TSharedPtr<SWidget> SMediaPlayerEditorMedia::HandleAssetPickerGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 232–250

```
234 Если (SelectedAssets.Num() <= 0)
236   Возвращает nullptr
239 Объявляет — UObject* SelectedAsset = SelectedAssets[0].GetAsset();
240 Если (SelectedAsset == nullptr)
242   Возвращает nullptr
245 Объявляет — UMediaPlayerEditorMediaContext* ContextObject = NewObject<UMediaPlayerEditorMediaContext>();
246 Вызывает ContextObject->InitContext(SelectedAsset, Style->GetStyleSetName())
247 Записывает в ContextObject->MediaPlayerEditorMedia значение SharedThis(this)
248 Объявляет — FToolMenuContext MenuContext(ContextObject);
249 Возвращает UToolMenus::Get()->GenerateWidget(AssetPickerAssetContextMenuName, MenuContext)
```

<a id="sym-458735"></a>

## SMediaPlayerEditorMedia::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 23 · function

```
SMediaPlayerEditorMedia::SLATE_BEGIN_ARGS(SMediaPlayerEditorMedia)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-458736"></a>

## SMediaPlayerEditorMedia::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 35 · prototype

```
void SMediaPlayerEditorMedia::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458721)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The MediaPlayer asset to show the details for.
@param InStyleSet The style set to use.
```

<a id="sym-458737"></a>

## SMediaPlayerEditorMedia::RegisterMenus

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 38 · prototype

```
void SMediaPlayerEditorMedia::RegisterMenus()
```

[Разбор связанной реализации](symbols-0459.md#sym-458726)

Комментарий исходника

```
Register menus associated with this widget
```

<a id="sym-458738"></a>

## SMediaPlayerEditorMedia::OpenMediaAsset

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 45 · prototype

```
void SMediaPlayerEditorMedia::OpenMediaAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0459.md#sym-458722)

Комментарий исходника

```
Open an asset in the media player.

@param Asset The asset to open.
```

<a id="sym-458739"></a>

## SMediaPlayerEditorMedia::ShowMediaOpenFailedMessage

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 49 · prototype

```
void SMediaPlayerEditorMedia::ShowMediaOpenFailedMessage()
```

[Разбор связанной реализации](symbols-0459.md#sym-458723)

Комментарий исходника

```
Show a message box for media opening failures.
```

<a id="sym-458740"></a>

## SMediaPlayerEditorMedia::HandleAssetPickerAssetDoubleClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 54 · prototype

```
void SMediaPlayerEditorMedia::HandleAssetPickerAssetDoubleClicked(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0459.md#sym-458724)

Комментарий исходника

```
Callback for double-clicking an asset in the asset picker.
```

<a id="sym-458741"></a>

## SMediaPlayerEditorMedia::HandleAssetPickerAssetEnterPressed

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 57 · prototype

```
void SMediaPlayerEditorMedia::HandleAssetPickerAssetEnterPressed(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0459.md#sym-458725)

Комментарий исходника

```
Callback for pressing Enter on a selected asset in the asset picker.
```

<a id="sym-458742"></a>

## SMediaPlayerEditorMedia::HandleAssetPickerGetAssetContextMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMedia.h, строка 60 · prototype

```
TSharedPtr<SWidget> SMediaPlayerEditorMedia::HandleAssetPickerGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0459.md#sym-458734)

Комментарий исходника

```
Callback for getting the context menu of an asset in the asset picker.
```

<a id="sym-458743"></a>

## SMediaPlayerEditorMediaDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMediaDetails.cpp, строка 17 · function

```
void SMediaPlayerEditorMediaDetails::Construct(const FArguments & InArgs,UMediaPlayer * InMediaPlayer,UMediaTexture * InMediaTexture,FName InTextStyleName)
```

AST · строки 17–182

```
21 Записывает в MediaPlayerWeak значение InMediaPlayer
22 Записывает в MediaTextureWeak значение InMediaTexture
24 Объявляет — const ISlateStyle& SlateStyle = FAppStyle::Get();
25 Объявляет — const FName StyleName = InTextStyleName.IsNone() ? TEXT("NormalText") : InTextStyleName;
27 Операция — ChildSlot [ SNew(SScrollBox) // Add details. + SScrollBox::Slot() [ SNew(SHorizontalBox) // Left side. + SHorizontalBox::Slot() [ SNew(SVerticalBox) // Player name. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(MediaPlayerName, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Resolution. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(ResolutionText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Frame rate. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(FrameRateText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Resource size. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(ResourceSizeText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Method. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(MethodText, STextBlock) .TextStyle(SlateStyle, StyleName) ] ] // Right side. + SHorizontalBox::Slot() [ SNew(SVerticalBox) // LOD bias. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(LODBiasText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Num mips. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(NumMipsText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Num tiles. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(NumTilesText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Format. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(FormatText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Start Timecode. + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(StartTimecodeText, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Seek Performance + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(SeekPerformance, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Video decoder provider + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(VideoDecoderProvider, STextBlock) .TextStyle(SlateStyle, StyleName) ] // Audio decoder provider + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(AudioDecoderProvider, STextBlock) .TextStyle(SlateStyle, StyleName) ] ] ] ]
181 Вызывает UpdateDetails()
```

<a id="sym-458744"></a>

## SMediaPlayerEditorMediaDetails::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMediaDetails.cpp, строка 185 · function

```
void SMediaPlayerEditorMediaDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 185–191

```
188 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
190 Вызывает UpdateDetails()
```

<a id="sym-458745"></a>

## SMediaPlayerEditorMediaDetails::GetMediaPlayer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMediaDetails.cpp, строка 193 · function

```
UMediaPlayer * SMediaPlayerEditorMediaDetails::GetMediaPlayer() const
```

Возвращает результат MediaPlayerWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает MediaPlayerWeak.Get()
```

<a id="sym-458746"></a>

## SMediaPlayerEditorMediaDetails::GetMediaTexture

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMediaDetails.cpp, строка 198 · function

```
UMediaTexture * SMediaPlayerEditorMediaDetails::GetMediaTexture() const
```

Возвращает результат MediaTextureWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает MediaTextureWeak.Get()
```

<a id="sym-458747"></a>

## SMediaPlayerEditorMediaDetails::UpdateDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorMediaDetails.cpp, строка 203 · function

```
void SMediaPlayerEditorMediaDetails::UpdateDetails()
```

AST · строки 203–312

```
205 Объявляет — FName PlayerName;
206 Объявляет — FString Format;
207 Объявляет — float FrameRate = 0.0f;
208 Объявляет — int32 LODBias = 0;
209 Объявляет — FText Method;
210 Объявляет — int32 NumMips = 0;
211 Объявляет — int32 NumTotalTiles = 0;
212 Объявляет — int64 ResourceSize = 0;
213 Объявляет — int32 SurfaceWidth = 0;
214 Объявляет — int32 SurfaceHeight = 0;
215 Объявляет — FString StartTimecode;
216 Объявляет — int32 KeyframeInterval = -1;
217 Объявляет — FString VideoDecoderImpl;
218 Объявляет — FString AudioDecoderImpl;
220 Объявляет — const UMediaPlayer* MediaPlayer = GetMediaPlayer();
221 Объявляет — UMediaTexture* MediaTexture = GetMediaTexture();
224 Если (MediaPlayer != nullptr)
226   Записывает в PlayerName значение MediaPlayer->GetPlayerName()
227   Записывает в FrameRate значение MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE)
228   Записывает в Format значение MediaPlayer->GetVideoTrackType(INDEX_NONE, INDEX_NONE)
229   Объявляет — FIntPoint NumTiles(EForceInit::ForceInitToZero);
230   Вызывает MediaPlayer->GetMediaInfo<FIntPoint>(NumTiles, UMediaPlayer::MediaInfoNameSourceNumTiles.Resolve())
231   Записывает в NumTotalTiles значение NumTiles.X * NumTiles.Y
232   Вызывает MediaPlayer->GetMediaInfo<FString>(StartTimecode, UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve())
233   Вызывает MediaPlayer->GetMediaInfo<int32>(KeyframeInterval, UMediaPlayer::MediaInfoNameKeyframeInterval.Resolve())
234   Вызывает MediaPlayer->GetMediaInfo<FString>(VideoDecoderImpl, UMediaPlayer::MediaInfoNameVideoDecoderProvider.Resolve())
235   Вызывает MediaPlayer->GetMediaInfo<FString>(AudioDecoderImpl, UMediaPlayer::MediaInfoNameAudioDecoderProvider.Resolve())
239 Если (MediaTexture != nullptr)
241   Записывает в LODBias значение MediaTexture->GetCachedLODBias()
242   Записывает в Method значение MediaTexture->IsCurrentlyVirtualTextured() ? LOCTEXT("MethodVirtualStreamed", "Virtual Streamed") : (!MediaTexture->IsStreamable() ? LOCTEXT("QuickInfo_MethodNotStreamed", "Not Streamed") : LOCTEXT("MethodStreamed", "Streamed"))
246   Записывает в NumMips значение MediaTexture->GetTextureNumMips()
247   Записывает в ResourceSize значение (MediaTexture->GetResourceSizeBytes(EResourceSizeMode::Exclusive) + 512) / 1024
248   Записывает в SurfaceWidth значение static_cast<int32>(MediaTexture->GetSurfaceWidth())
249   Записывает в SurfaceHeight значение static_cast<int32>(MediaTexture->GetSurfaceHeight())
253 Вызывает MediaPlayerName->SetText(FText::Format(LOCTEXT("Player", "Player: {0}"), FText::FromName(PlayerName)))
255 Вызывает FormatText->SetText(FText::Format(LOCTEXT("Format", "Format: {0}"), FText::FromString(Format)))
257 Вызывает FrameRateText->SetText(FText::Format(LOCTEXT("FrameRate", "Frame Rate: {0}"), FText::AsNumber(FrameRate)))
259 Вызывает LODBiasText->SetText(FText::Format(LOCTEXT("LODBias", "Combined LOD Bias: {0}"), FText::AsNumber(LODBias)))
261 Вызывает MethodText->SetText(FText::Format(LOCTEXT("Method", "Method: {0}"), Method))
262 Вызывает NumMipsText->SetText(FText::Format(LOCTEXT("NumberOfMips", "Mips Qty: {0}"), FText::AsNumber(NumMips)))
264 Вызывает NumTilesText->SetText(FText::Format(LOCTEXT("NumberOfTiles", "Tiles Qty: {0}"), FText::AsNumber(NumTotalTiles)))
266 Вызывает ResolutionText->SetText(FText::Format(LOCTEXT("Resolution", "Resolution: {0}x{1}"), FText::AsNumber(SurfaceWidth), FText::AsNumber(SurfaceHeight)))
268 Вызывает ResourceSizeText->SetText(FText::Format(LOCTEXT("ResourceSize", "Resource Size: {0} KB"), FText::AsNumber(ResourceSize)))
271 Если (!StartTimecode.IsEmpty())
273   Вызывает StartTimecodeText->SetText(FText::Format(LOCTEXT("StartTimecode", "Start Timecode: {0}"), FText::FromString(StartTimecode)))
275 Вызывает StartTimecodeText->SetVisibility(!StartTimecode.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed)
284 Если (KeyframeInterval >= 0)
286   Вызывает SeekPerformance->SetText(FText::Format(LOCTEXT("SeekPerformance", "Seek Performance: {0}"), KeyframeInterval == 1 ? LOCTEXT("SeekPerformanceF", "Fast") : LOCTEXT("SeekPerformanceS", "Slow (GOP codec)")))
287   Вызывает SeekPerformance->SetVisibility(EVisibility::Visible)
289 Иначе
291   Вызывает SeekPerformance->SetVisibility(EVisibility::Collapsed)
294 Если (!VideoDecoderImpl.IsEmpty())
296   Вызывает VideoDecoderProvider->SetText(FText::Format(LOCTEXT("VideoDecoderProvider", "Video decoder: {0}"), FText::FromString(VideoDecoderImpl)))
297   Вызывает VideoDecoderProvider->SetVisibility(EVisibility::Visible)
299 Иначе
301   Вызывает VideoDecoderProvider->SetVisibility(EVisibility::Collapsed)
303 Если (!AudioDecoderImpl.IsEmpty())
305   Вызывает AudioDecoderProvider->SetText(FText::Format(LOCTEXT("AudioDecoderProvider", "Audio decoder: {0}"), FText::FromString(AudioDecoderImpl)))
306   Вызывает AudioDecoderProvider->SetVisibility(EVisibility::Visible)
308 Иначе
310   Вызывает AudioDecoderProvider->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-458748"></a>

## SMediaPlayerEditorOutput::SMediaPlayerEditorOutput

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 19 · function

```
SMediaPlayerEditorOutput::SMediaPlayerEditorOutput()
```

AST · строки 19–24

```
20 Инициализирует — : MediaPlayer(nullptr) , MediaTexture(nullptr) , SoundComponent(nullptr) , bIsOurMediaTexture(false)
24 Пустое тело функции.
```

<a id="sym-458749"></a>

## SMediaPlayerEditorOutput::~SMediaPlayerEditorOutput

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 27 · function

```
SMediaPlayerEditorOutput::~SMediaPlayerEditorOutput()
```

AST · строки 27–65

```
29 Если (TextureTrackerObject.IsValid())
31   Если (MediaTexture != nullptr)
33     Вызывает FMediaTextureTracker::Get().UnregisterTexture(TextureTrackerObject, MediaTexture)
35   Вызывает TextureTrackerObject->TileVisibilityProvider.Reset()
36   Вызывает TextureTrackerObject.Reset()
38 Вызывает TileVisibilityProvider.Reset()
40 Если (MediaPlayer.IsValid())
42   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
43   Вызывает MediaPlayer.Reset()
47 Если (bIsOurMediaTexture)
49   Записывает в bIsOurMediaTexture значение false
50   Если (MediaTexture != nullptr)
52     Вызывает MediaTexture->RemoveFromRoot()
53     Записывает в MediaTexture значение nullptr
57 Если (SoundComponent != nullptr)
59   Вызывает SoundComponent->Stop()
60   Вызывает SoundComponent->RemoveFromRoot()
61   Вызывает SoundComponent->SetMediaPlayer(nullptr)
62   Вызывает SoundComponent->UpdatePlayer()
63   Записывает в SoundComponent значение nullptr
```

<a id="sym-458750"></a>

## SMediaPlayerEditorOutput::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 71 · function

```
void SMediaPlayerEditorOutput::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,UMediaTexture * InMediaTexture,bool bInIsSoundEnabled)
```

AST · строки 71–140

```
74 Записывает в MediaPlayer значение &InMediaPlayer
77 Если ((GEngine != nullptr) && GEngine->UseSound() && (bInIsSoundEnabled))
79   Записывает в SoundComponent значение NewObject<UMediaSoundComponent>(GetTransientPackage(), NAME_None, RF_Transient | RF_Public)
81   Если (SoundComponent != nullptr)
83     Записывает в SoundComponent->bIsUISound значение true
84     Записывает в SoundComponent->bIsPreviewSound значение true
85     Вызывает SoundComponent->SetMediaPlayer(&InMediaPlayer)
86     Вызывает SoundComponent->Initialize()
87     Вызывает SoundComponent->AddToRoot()
92 Если (InMediaTexture != nullptr)
94   Записывает в MediaTexture значение InMediaTexture
95   Записывает в bIsOurMediaTexture значение false
97 Иначе
100   Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage(), NAME_None, RF_Transient | RF_Public)
101   Записывает в bIsOurMediaTexture значение true
103   Если (MediaTexture != nullptr)
105     Записывает в MediaTexture->AutoClear значение true
106     Вызывает MediaTexture->SetMediaPlayer(&InMediaPlayer)
107     Вызывает MediaTexture->SetColorSpaceOverride(UE::Color::EColorSpace::sRGB)
108     Вызывает MediaTexture->UpdateResource()
109     Вызывает MediaTexture->AddToRoot()
113 Вызывает SAssignNew(MediaImage, SMediaImage, MediaTexture) .BrushImageSize_Lambda([&]() { if (MediaTexture) return FVector2D(MediaTexture->GetSurfaceWidth(), MediaTexture->GetSurfaceHeight()); else return FVector2D::ZeroVector; })
122 Операция — ChildSlot [ MediaImage.ToSharedRef() ]
129 Если (MediaTexture != nullptr)
131   Записывает в TileVisibilityProvider значение MakeShared<UE::MediaPlayerEditor::FViewportTileVisibilityProvider, ESPMode::ThreadSafe>()
133   Записывает в TextureTrackerObject значение MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>()
134   Записывает в TextureTrackerObject->TileVisibilityProvider значение TileVisibilityProvider
136   Вызывает FMediaTextureTracker::Get().RegisterTexture(TextureTrackerObject, MediaTexture)
139 Вызывает MediaPlayer->OnMediaEvent().AddRaw(this, &SMediaPlayerEditorOutput::HandleMediaPlayerMediaEvent)
```

<a id="sym-458751"></a>

## SMediaPlayerEditorOutput::Construct::__anoncdafbb040102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 115 · function

```
SMediaPlayerEditorOutput::Construct::__anoncdafbb040102()
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [&]
116 Если (MediaTexture)
117   Возвращает FVector2D(MediaTexture->GetSurfaceWidth(), MediaTexture->GetSurfaceHeight())
118 Иначе
119   Возвращает FVector2D::ZeroVector
```

<a id="sym-458752"></a>

## SMediaPlayerEditorOutput::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 142 · function

```
MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaPlayerEditorOutput::GetChannelMask() const
```

AST · строки 142–150

```
144 Если (MediaImage.IsValid())
146   Возвращает MediaImage->GetChannelMask()
149 Возвращает MediaPlayerEditor::MediaImage::ETextureChannelMask::RGBA
```

<a id="sym-458753"></a>

## SMediaPlayerEditorOutput::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 152 · function

```
void SMediaPlayerEditorOutput::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

AST · строки 152–158

```
154 Если (MediaImage.IsValid())
156   Вызывает MediaImage->SetChannelMask(InMask)
```

<a id="sym-458754"></a>

## SMediaPlayerEditorOutput::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 164 · function

```
void SMediaPlayerEditorOutput::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 164–189

```
166 Если (SoundComponent != nullptr)
168   Вызывает SoundComponent->UpdatePlayer()
171 Если (TileVisibilityProvider.IsValid())
176   Объявляет — FVector2D AbsSize = AllottedGeometry.GetAbsoluteSize();
177   Если (MediaImage.IsValid())
179     Объявляет — const FVector2D ChildSize = MediaImage->GetTickSpaceGeometry().GetAbsoluteSize();
180     Если (ChildSize.X > 0.0 && ChildSize.Y > 0.0)
182       Записывает в AbsSize значение ChildSize
185   Вызывает TileVisibilityProvider->SetDisplaySizePx(FIntPoint( FMath::CeilToInt32(AbsSize.X), FMath::CeilToInt32(AbsSize.Y)))
```

<a id="sym-458755"></a>

## SMediaPlayerEditorOutput::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.cpp, строка 195 · function

```
void SMediaPlayerEditorOutput::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

AST · строки 195–213

```
197 Если (SoundComponent == nullptr)
199   Завершает вызов без значения
202 Если (Event == EMediaEvent::PlaybackSuspended)
204   Вызывает SoundComponent->Stop()
206 Иначе
206   Если (Event == EMediaEvent::PlaybackResumed)
208     Если (GEditor->PlayWorld == nullptr)
210       Вызывает SoundComponent->Start()
```

<a id="sym-458756"></a>

## SMediaPlayerEditorOutput::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 34 · function

```
SMediaPlayerEditorOutput::SLATE_BEGIN_ARGS(SMediaPlayerEditorOutput)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-458757"></a>

## SMediaPlayerEditorOutput::SMediaPlayerEditorOutput

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 40 · prototype

```
SMediaPlayerEditorOutput::SMediaPlayerEditorOutput()
```

[Разбор связанной реализации](symbols-0459.md#sym-458748)

Комментарий исходника

```
Default constructor.
```

<a id="sym-458758"></a>

## SMediaPlayerEditorOutput::~SMediaPlayerEditorOutput

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 43 · prototype

```
SMediaPlayerEditorOutput::~SMediaPlayerEditorOutput()
```

[Разбор связанной реализации](symbols-0459.md#sym-458749)

Комментарий исходника

```
Destructor.
```

<a id="sym-458759"></a>

## SMediaPlayerEditorOutput::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 55 · prototype

```
void SMediaPlayerEditorOutput::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,UMediaTexture * InMediaTexture,bool bInIsSoundEnabled)
```

[Разбор связанной реализации](symbols-0459.md#sym-458750)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The UMediaPlayer asset to show the details for.
@param InMediaTexture The UMediaTexture asset to output video to. If nullptr then use our own.
@param bInIsSoundEnabled If true then produce sound.
```

<a id="sym-458760"></a>

## SMediaPlayerEditorOutput::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 61 · prototype

```
MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaPlayerEditorOutput::GetChannelMask() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458752)

Комментарий исходника

```
Returns the active mask.
```

<a id="sym-458761"></a>

## SMediaPlayerEditorOutput::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 70 · prototype

```
void SMediaPlayerEditorOutput::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

[Разбор связанной реализации](symbols-0459.md#sym-458753)

Комментарий исходника

```
Sets a channel-based mask for the image.

If only a single channel is displayed, it will show in greyscale.

@param InMask to display.
```

<a id="sym-458762"></a>

## SMediaPlayerEditorOutput::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 76 · prototype

```
void SMediaPlayerEditorOutput::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458754)

<a id="sym-458763"></a>

## SMediaPlayerEditorOutput::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOutput.h, строка 81 · prototype

```
void SMediaPlayerEditorOutput::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0459.md#sym-458755)

Комментарий исходника

```
Callback for media events from the media player.
```

<a id="sym-458764"></a>

## SMediaPlayerEditorOverlay::FInternal::FInternal

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.cpp, строка 26 · function

```
SMediaPlayerEditorOverlay::FInternal::FInternal()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-458765"></a>

## SMediaPlayerEditorOverlay::FInternal::~FInternal

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.cpp, строка 29 · function

```
SMediaPlayerEditorOverlay::FInternal::~FInternal()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-458766"></a>

## SMediaPlayerEditorOverlay::FInternal::OnSinkEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.cpp, строка 32 · function

```
void SMediaPlayerEditorOverlay::FInternal::OnSinkEvent(EMediaSampleSinkEvent InEvent,const FMediaSampleSinkEventData & InData)
```

AST · строки 32–52

```
34 Выбор ветви — switch(InEvent)
36   Ветка EMediaSampleSinkEvent::Attached
37   Ветка EMediaSampleSinkEvent::Detached
38   Ветка EMediaSampleSinkEvent::FlushWasRequested
39   Ветка EMediaSampleSinkEvent::MediaClosed
40   Ветка EMediaSampleSinkEvent::PlaybackEndReached
42     Записывает в PrevPlayerTime значение FTimespan::MinValue()
43     Записывает в ClearAfterPlayerTime значение FTimespan::MaxValue()
44     Записывает в bIsDirty значение true
45     Выходит из ближайшего цикла или switch — break;
47   Ветка default
49     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-458767"></a>

## SMediaPlayerEditorOverlay::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.cpp, строка 64 · function

```
void SMediaPlayerEditorOverlay::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer)
```

AST · строки 64–90

```
66 Записывает в MediaPlayer значение &InMediaPlayer
69 Записывает в Configuration значение MakePimpl<FConfig>()
70 Записывает в Configuration->TextStyle значение FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", 20)) .SetColorAndOpacity(FSlateColor::UseForeground())
76 Записывает в Configuration->TextStyle.Font.OutlineSettings.OutlineSize значение 2
77 Записывает в Configuration->BackgroundColor значение FLinearColor { 0.5f, 0.5f, 0.5f, 1.0f }
78 Записывает в Configuration->BackgroundBrush.TintColor значение Configuration->BackgroundColor
80 Операция — ChildSlot [ SAssignNew(Canvas, SConstraintCanvas) ]
86 Записывает в Internal значение MakeShared<FInternal, ESPMode::ThreadSafe>()
87 Записывает в Internal->SubtitleQueue значение MakeShared<FMediaOverlaySampleQueue, ESPMode::ThreadSafe>()
88 Вызывает Internal->SubtitleQueue->OnMediaSampleSinkEvent().AddThreadSafeSP(Internal->AsShared(), &FInternal::OnSinkEvent)
89 Вызывает MediaPlayer->GetPlayerFacade()->AddSubtitleSampleSink(Internal->SubtitleQueue.ToSharedRef())
```

<a id="sym-458768"></a>

## SMediaPlayerEditorOverlay::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.cpp, строка 96 · function

```
void SMediaPlayerEditorOverlay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 96–208

```
99 Если (!Internal.IsValid() || !Internal->SubtitleQueue.IsValid())
101   Вызывает Canvas->ClearChildren()
102   Завершает вызов без значения
105 Если (MediaPlayer)
108   Объявляет — int32 CurrentTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Subtitle);
109   Если (CurrentTrack != Internal->SelectedTrack)
111     Записывает в Internal->SelectedTrack значение CurrentTrack
112     Записывает в Internal->bIsDirty значение true
115   Объявляет — const float CurrentRate = MediaPlayer->GetRate();
116   Если (CurrentRate != 0.0f)
118     Объявляет — FTimespan PlayPosNow = MediaPlayer->GetTime();
119     Если (PlayPosNow >= FTimespan::Zero())
123       Если ((CurrentRate > 0.0f && PlayPosNow < Internal->PrevPlayerTime) || (CurrentRate < 0.0f && PlayPosNow > Internal->PrevPlayerTime))
126         Записывает в Internal->bIsDirty значение true
128       Записывает в Internal->PrevPlayerTime значение PlayPosNow
132       Если (CurrentRate > 0.0f && PlayPosNow > Internal->ClearAfterPlayerTime)
134         Записывает в Internal->ClearAfterPlayerTime значение FTimespan::MaxValue()
135         Записывает в Internal->bIsDirty значение true
138     Иначе
140       Записывает в Internal->bIsDirty значение true
148 Объявляет — TArray<TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe>> OverlaySamples;
149 Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> NewSample;
150 Объявляет — FTimespan ClearAfterPlayerTime = FTimespan::MinValue();
151 Цикл с условием — while(Internal->SubtitleQueue->Dequeue(NewSample))
153   Если (NewSample.IsValid())
155     Записывает в ClearAfterPlayerTime значение FMath::Max(ClearAfterPlayerTime, NewSample->GetTime().GetTime() + NewSample->GetDuration())
156     Вызывает OverlaySamples.Emplace(MoveTemp(NewSample))
157     Записывает в Internal->bIsDirty значение true
160 Если (ClearAfterPlayerTime > FTimespan::MinValue())
162   Записывает в Internal->ClearAfterPlayerTime значение ClearAfterPlayerTime
166 Если (Internal->bIsDirty)
168   Записывает в Internal->bIsDirty значение false
170   Вызывает Canvas->ClearChildren()
173   Перебор — for(const auto& Sample : OverlaySamples)
175     Объявляет — auto RichTextBlock = SNew(SRichTextBlock) .AutoWrapText(true) .Justification(ETextJustify::Center) .Text(Sample->GetText());
180     Вызывает RichTextBlock->SetTextStyle(Configuration->TextStyle)
183     Объявляет — const TOptional<FVector2D> Position = Sample->GetPosition();
184     Если (Position.IsSet())
186       Операция — Canvas->AddSlot() .Alignment(FVector2D(0.0f, 0.0f)) .Anchors(FAnchors(0.0f, 0.0f, 0.0f, 0.0f)) .AutoSize(true) .Offset(FMargin(Position->X, Position->Y, 0.0f, 0.0f)) [ RichTextBlock ]
195     Иначе
197       Операция — Canvas->AddSlot() .Alignment(FVector2D(0.0f, 1.0f)) .Anchors(FAnchors(0.1f, 0.8f, 0.9f, 0.9f)) .AutoSize(true) [ RichTextBlock ]
206   Вызывает SlatePrepass(AllottedGeometry.GetAccumulatedLayoutTransform().GetScale())
```

<a id="sym-458769"></a>

## SMediaPlayerEditorOverlay::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.h, строка 22 · function

```
SMediaPlayerEditorOverlay::SLATE_BEGIN_ARGS(SMediaPlayerEditorOverlay)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-458770"></a>

## SMediaPlayerEditorOverlay::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.h, строка 33 · prototype

```
void SMediaPlayerEditorOverlay::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer)
```

[Разбор связанной реализации](symbols-0459.md#sym-458767)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The UMediaPlayer asset to show the details for.
```

<a id="sym-458771"></a>

## SMediaPlayerEditorOverlay::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorOverlay.h, строка 39 · prototype

```
void SMediaPlayerEditorOverlay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458768)

<a id="sym-458772"></a>

## SMediaPlayerEditorPlaylist::SMediaPlayerEditorPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 25 · function

```
SMediaPlayerEditorPlaylist::SMediaPlayerEditorPlaylist()
```

AST · строки 25–27

```
26 Инициализирует — : MediaPlayer(nullptr)
27 Пустое тело функции.
```

<a id="sym-458773"></a>

## SMediaPlayerEditorPlaylist::~SMediaPlayerEditorPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 30 · function

```
SMediaPlayerEditorPlaylist::~SMediaPlayerEditorPlaylist()
```

AST · строки 30–38

```
32 Если (MediaPlayer != nullptr)
34   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
37 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-458774"></a>

## SMediaPlayerEditorPlaylist::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 44 · function

```
void SMediaPlayerEditorPlaylist::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 44–238

```
46 Записывает в MediaPlayer значение &InMediaPlayer
47 Записывает в Style значение InStyle
49 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // play list name SNew(STextBlock) .Text_Lambda([this]() -> FText { UMediaPlaylist& Playlist = MediaPlayer->GetPlaylistRef(); if ((Playlist.GetFlags() & RF_Transient) != 0) { return LOCTEXT("UnsavedPlaylistLabel", "[Unsaved play list]"); } else { FString PlaylistName; MediaPlayer->GetPlaylistRef().GetName(PlaylistName); return FText::FromString(PlaylistName); } }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // browse button SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled_Lambda([this]() -> bool { return ((MediaPlayer->GetPlaylistRef().GetFlags() & RF_Transient) == 0); }) .OnClicked_Lambda([this]() -> FReply { TArray<UObject*> AssetsToSync; AssetsToSync.Add(MediaPlayer->GetPlaylist()); GEditor->SyncBrowserToObjects(AssetsToSync); return FReply::Handled(); }) .ToolTipText(LOCTEXT("FindPlaylistButtonToolTip", "Find this playlist in the Content Browser")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ // save button SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled_Lambda([this]() -> bool { UMediaPlaylist& Playlist = MediaPlayer->GetPlaylistRef(); UPackage* Package = Playlist.GetOutermost(); return ((Playlist.GetFlags() & RF_Transient) != 0) || ((Package != nullptr) && Package->IsDirty()); }) .OnClicked(this, &SMediaPlayerEditorPlaylist::HandleSavePlaylistButtonClicked) .ToolTipText(LOCTEXT("SavePlaylistButtonToolTip", "Save this playlist")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this]() -> const FSlateBrush* { return FAppStyle::GetBrush( ((MediaPlayer->GetPlaylistRef().GetFlags() & RF_Transient) != 0) ? "LevelEditor.Save" : "LevelEditor.SaveAs" ); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // previous item button SNew(SButton) .IsEnabled_Lambda([this]() -> bool { return (MediaPlayer->GetPlaylistIndex() > 0); }) .OnClicked_Lambda([this]() -> FReply { MediaPlayer->Previous(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("PreviousPlaylistItemButtonToolTip", "Jump to the previous item in the playlist")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.CircleArrowLeft")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // next item button SNew(SButton) .IsEnabled_Lambda([this]() -> bool { return (MediaPlayer->GetPlaylistIndex() + 1 < MediaPlayer->GetPlaylistRef().Num()); }) .OnClicked_Lambda([this]() -> FReply { MediaPlayer->Next(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("NextPlaylistItemButtonToolTip", "Jump to the next item in the playlist")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.CircleArrowRight")) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ // media source list SAssignNew(MediaSourceListView, SListView<TSharedPtr<FMediaSourceTableEntry>>) .ListItemsSource(&MediaSourceList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow_Lambda([this](TSharedPtr<FMediaSourceTableEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SMediaSourceTableRow, OwnerTable) .Entry(Entry) .Opened_Lambda([this, Entry]() { return MediaPlayer->GetPlaylistIndex() == Entry->Index; }) .Style(Style); }) .OnMouseButtonDoubleClick_Lambda([this](TSharedPtr<FMediaSourceTableEntry> InItem) { if (InItem.IsValid()) { MediaPlayer->OpenPlaylistIndex(&MediaPlayer->GetPlaylistRef(), InItem->Index); } }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Icon") .DefaultLabel(LOCTEXT("PlaylistIconColumnHeader", " ")) .FixedWidth(12.0f) + SHeaderRow::Column("Index") .DefaultLabel(LOCTEXT("PlaylistIndexColumnHeader", "#")) .FillWidth(0.1f) + SHeaderRow::Column("Source") .DefaultLabel(LOCTEXT("PlaylistSourceColumnHeader", "Media Source")) .FillWidth(0.5f) + SHeaderRow::Column("Type") .DefaultLabel(LOCTEXT("PlaylistTypeColumnHeader", "Type")) .FillWidth(0.4f) ) ] ] ]
234 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SMediaPlayerEditorPlaylist::HandleCoreObjectPropertyChanged)
235 Вызывает MediaPlayer->OnMediaEvent().AddSP(this, &SMediaPlayerEditorPlaylist::HandleMediaPlayerMediaEvent)
237 Вызывает ReloadMediaSourceList()
```

<a id="sym-458775"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 66 · function

```
FText SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050102()
```

Лямбда AST · строки 66–78

```
65 Захват лямбды — [this]
67 Объявляет — UMediaPlaylist& Playlist = MediaPlayer->GetPlaylistRef();
68 Если ((Playlist.GetFlags() & RF_Transient) != 0)
70   Возвращает LOCTEXT("UnsavedPlaylistLabel", "[Unsaved play list]")
72 Иначе
74   Объявляет — FString PlaylistName;
75   Вызывает MediaPlayer->GetPlaylistRef().GetName(PlaylistName)
76   Возвращает FText::FromString(PlaylistName)
```

<a id="sym-458776"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 91 · function

```
bool SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050202()
```

Лямбда AST · строки 91–93

```
91 Захват лямбды — [this]
92 Возвращает ((MediaPlayer->GetPlaylistRef().GetFlags() & RF_Transient) == 0)
```

<a id="sym-458777"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 95 · function

```
FReply SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050302()
```

Лямбда AST · строки 95–100

```
94 Захват лямбды — [this]
96 Объявляет — TArray<UObject*> AssetsToSync;
97 Вызывает AssetsToSync.Add(MediaPlayer->GetPlaylist())
98 Вызывает GEditor->SyncBrowserToObjects(AssetsToSync)
99 Возвращает FReply::Handled()
```

<a id="sym-458778"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 119 · function

```
bool SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050402()
```

Лямбда AST · строки 119–123

```
119 Захват лямбды — [this]
120 Объявляет — UMediaPlaylist& Playlist = MediaPlayer->GetPlaylistRef();
121 Объявляет — UPackage* Package = Playlist.GetOutermost();
122 Возвращает ((Playlist.GetFlags() & RF_Transient) != 0) || ((Package != nullptr) && Package->IsDirty())
```

<a id="sym-458779"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 130 · function

```
const FSlateBrush * SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050502()
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — [this]
131 Возвращает FAppStyle::GetBrush( ((MediaPlayer->GetPlaylistRef().GetFlags() & RF_Transient) != 0) ? "LevelEditor.Save" : "LevelEditor.SaveAs" )
```

<a id="sym-458780"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 147 · function

```
bool SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050602()
```

Лямбда AST · строки 147–149

```
147 Захват лямбды — [this]
148 Возвращает (MediaPlayer->GetPlaylistIndex() > 0)
```

<a id="sym-458781"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 151 · function

```
FReply SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050702()
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — [this]
152 Вызывает MediaPlayer->Previous()
153 Возвращает FReply::Handled()
```

<a id="sym-458782"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 169 · function

```
bool SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050802()
```

Лямбда AST · строки 169–171

```
169 Захват лямбды — [this]
170 Возвращает (MediaPlayer->GetPlaylistIndex() + 1 < MediaPlayer->GetPlaylistRef().Num())
```

<a id="sym-458783"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050902

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 173 · function

```
FReply SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050902()
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [this]
174 Вызывает MediaPlayer->Next()
175 Возвращает FReply::Handled()
```

<a id="sym-458784"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050a02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 197 · function

```
TSharedRef<ITableRow> SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050a02(TSharedPtr<FMediaSourceTableEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 197–202

```
196 Захват лямбды — [this]
198 Возвращает SNew(SMediaSourceTableRow, OwnerTable) .Entry(Entry) .Opened_Lambda([this, Entry]() { return MediaPlayer->GetPlaylistIndex() == Entry->Index; }) .Style(Style)
```

<a id="sym-458785"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050a02::__anon49c4e0050b02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 200 · function

```
SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050a02::__anon49c4e0050b02()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this, Entry]
200 Возвращает MediaPlayer->GetPlaylistIndex() == Entry->Index
```

<a id="sym-458786"></a>

## SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050c02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 204 · function

```
SMediaPlayerEditorPlaylist::Construct::__anon49c4e0050c02(TSharedPtr<FMediaSourceTableEntry> InItem)
```

Лямбда AST · строки 204–209

```
203 Захват лямбды — [this]
205 Если (InItem.IsValid())
207   Вызывает MediaPlayer->OpenPlaylistIndex(&MediaPlayer->GetPlaylistRef(), InItem->Index)
```

<a id="sym-458787"></a>

## SMediaPlayerEditorPlaylist::ReloadMediaSourceList

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 244 · function

```
void SMediaPlayerEditorPlaylist::ReloadMediaSourceList()
```

AST · строки 244–256

```
246 Вызывает MediaSourceList.Reset()
248 Объявляет — UMediaPlaylist& Playlist = MediaPlayer->GetPlaylistRef();
250 Цикл — for (int32 EntryIndex = 0; EntryIndex < Playlist.Num(); ++EntryIndex)
252   Вызывает MediaSourceList.Add(MakeShareable(new FMediaSourceTableEntry(EntryIndex, Playlist.Get(EntryIndex))))
255 Вызывает MediaSourceListView->RequestListRefresh()
```

<a id="sym-458788"></a>

## SMediaPlayerEditorPlaylist::HandleCoreObjectPropertyChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 262 · function

```
void SMediaPlayerEditorPlaylist::HandleCoreObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & ChangedEvent)
```

AST · строки 262–268

```
264 Если ((Object != nullptr) && (Object == &MediaPlayer->GetPlaylistRef()))
266   Вызывает ReloadMediaSourceList()
```

<a id="sym-458789"></a>

## SMediaPlayerEditorPlaylist::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 271 · function

```
void SMediaPlayerEditorPlaylist::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

AST · строки 271–277

```
273 Если ((Event == EMediaEvent::MediaClosed) || (Event == EMediaEvent::MediaOpened))
275   Вызывает ReloadMediaSourceList()
```

<a id="sym-458790"></a>

## SMediaPlayerEditorPlaylist::HandleSavePlaylistButtonClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.cpp, строка 280 · function

```
FReply SMediaPlayerEditorPlaylist::HandleSavePlaylistButtonClicked()
```

AST · строки 280–333

```
282 Объявляет — UMediaPlaylist& Playlist = MediaPlayer->GetPlaylistRef();
285 Цикл — for (int32 MediaSourceIndex = 0; MediaSourceIndex < Playlist.Num(); ++MediaSourceIndex)
287   Объявляет — UMediaSource* MediaSource = Playlist.Get(MediaSourceIndex);
289   Если ((MediaSource != nullptr) && MediaSource->HasAnyFlags(RF_Transient))
291     Объявляет — TArray<UObject*> MediaSourcesToSave;
292     Объявляет — TArray<UObject*> SavedMediaSources;
294     Вызывает MediaSourcesToSave.Add(MediaSource)
295     Вызывает FEditorFileUtils::SaveAssetsAs(MediaSourcesToSave, SavedMediaSources)
297     Если ((SavedMediaSources.Num() != 1) || (SavedMediaSources[0] == MediaSourcesToSave[0]))
299       Возвращает FReply::Handled()
302     Вызывает Playlist.Replace(MediaSourceIndex, CastChecked<UMediaSource>(SavedMediaSources[0]))
307 Если ((Playlist.GetFlags() & RF_Transient) == 0)
310   Объявляет — TArray<UPackage*> PackagesToSave;
312   Вызывает PackagesToSave.Add(Playlist.GetOutermost())
313   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false /*bCheckDirty*/, false /*bPromptToSave*/)
315 Иначе
318   Объявляет — TArray<UObject*> PlaylistsToSave;
319   Объявляет — TArray<UObject*> SavedPlaylists;
321   Вызывает PlaylistsToSave.Add(&Playlist)
322   Вызывает FEditorFileUtils::SaveAssetsAs(PlaylistsToSave, SavedPlaylists)
324   Если ((SavedPlaylists.Num() != 1) || (SavedPlaylists[0] == &Playlist))
326     Возвращает FReply::Handled()
329   Вызывает MediaPlayer->OpenPlaylistIndex(CastChecked<UMediaPlaylist>(SavedPlaylists[0]), MediaPlayer->GetPlaylistIndex())
332 Возвращает FReply::Handled()
```

<a id="sym-458791"></a>

## SMediaPlayerEditorPlaylist::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 25 · function

```
SMediaPlayerEditorPlaylist::SLATE_BEGIN_ARGS(SMediaPlayerEditorPlaylist)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-458792"></a>

## SMediaPlayerEditorPlaylist::SMediaPlayerEditorPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 31 · prototype

```
SMediaPlayerEditorPlaylist::SMediaPlayerEditorPlaylist()
```

[Разбор связанной реализации](symbols-0459.md#sym-458772)

Комментарий исходника

```
Default constructor.
```

<a id="sym-458793"></a>

## SMediaPlayerEditorPlaylist::~SMediaPlayerEditorPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 34 · prototype

```
SMediaPlayerEditorPlaylist::~SMediaPlayerEditorPlaylist()
```

[Разбор связанной реализации](symbols-0459.md#sym-458773)

Комментарий исходника

```
Destructor.
```

<a id="sym-458794"></a>

## SMediaPlayerEditorPlaylist::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 45 · prototype

```
void SMediaPlayerEditorPlaylist::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458774)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The MediaPlayer asset to show the details for.
@param InStyleSet The style set to use.
```

<a id="sym-458795"></a>

## SMediaPlayerEditorPlaylist::ReloadMediaSourceList

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 50 · prototype

```
void SMediaPlayerEditorPlaylist::ReloadMediaSourceList()
```

[Разбор связанной реализации](symbols-0459.md#sym-458787)

Комментарий исходника

```
Reload the list of media sources in the play list.
```

<a id="sym-458796"></a>

## SMediaPlayerEditorPlaylist::HandleCoreObjectPropertyChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 55 · prototype

```
void SMediaPlayerEditorPlaylist::HandleCoreObjectPropertyChanged(UObject * Object,struct FPropertyChangedEvent & ChangedEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458788)

Комментарий исходника

```
Callback for when a UObject property has changed (used to monitor play list changed).
```

<a id="sym-458797"></a>

## SMediaPlayerEditorPlaylist::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 58 · prototype

```
void SMediaPlayerEditorPlaylist::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0459.md#sym-458789)

Комментарий исходника

```
Callback for media player events.
```

<a id="sym-458798"></a>

## SMediaPlayerEditorPlaylist::HandleSavePlaylistButtonClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorPlaylist.h, строка 61 · prototype

```
FReply SMediaPlayerEditorPlaylist::HandleSavePlaylistButtonClicked()
```

[Разбор связанной реализации](symbols-0459.md#sym-458790)

Комментарий исходника

```
Callback for clicking the Save button.
```

<a id="sym-458799"></a>

## SMediaPlayerEditorStats::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorStats.cpp, строка 21 · function

```
void SMediaPlayerEditorStats::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 21–60

```
23 Записывает в MediaPlayer значение &InMediaPlayer
25 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(4.0f) [ SAssignNew(StatsTextBlock, STextBlock) .Text(this, &SMediaPlayerEditorStats::HandleStatsTextBlockText) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .HAlign(HAlign_Right) .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("CopyClipboardButtonText", "Copy to Clipboard")) .ToolTipText(LOCTEXT("CopyClipboardButtonHint", "Copy the media statistics to the the clipboard")) .OnClicked_Lambda([this]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*StatsTextBlock->GetText().ToString()); return FReply::Handled(); }) ] ] ]
```

<a id="sym-458800"></a>

## SMediaPlayerEditorStats::Construct::__anonb2c117020102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorStats.cpp, строка 53 · function

```
FReply SMediaPlayerEditorStats::Construct::__anonb2c117020102()
```

Лямбда AST · строки 53–56

```
53 Захват лямбды — [this]
54 Вызывает FPlatformApplicationMisc::ClipboardCopy(*StatsTextBlock->GetText().ToString())
55 Возвращает FReply::Handled()
```

<a id="sym-458801"></a>

## SMediaPlayerEditorStats::HandleStatsTextBlockText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorStats.cpp, строка 66 · function

```
FText SMediaPlayerEditorStats::HandleStatsTextBlockText() const
```

AST · строки 66–74

```
68 Если (MediaPlayer->GetUrl().IsEmpty())
70   Возвращает LOCTEXT("NoMediaOpened", "No media opened")
73 Возвращает FText::FromString(MediaPlayer->GetPlayerFacade()->GetStats())
```

<a id="sym-458802"></a>

## SMediaPlayerEditorStats::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorStats.h, строка 21 · function

```
SMediaPlayerEditorStats::SLATE_BEGIN_ARGS(SMediaPlayerEditorStats)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-458803"></a>

## SMediaPlayerEditorStats::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorStats.h, строка 33 · prototype

```
void SMediaPlayerEditorStats::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458799)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The MediaPlayer asset to show the information for.
@param InStyleSet The style set to use.
```

<a id="sym-458804"></a>

## SMediaPlayerEditorStats::HandleStatsTextBlockText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorStats.h, строка 38 · prototype

```
FText SMediaPlayerEditorStats::HandleStatsTextBlockText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458801)

Комментарий исходника

```
Callback for getting the text of the statistics text block.
```

<a id="sym-458805"></a>

## UE::MediaPlayerEditor::GetVideoFrameDuration

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 50 · function

```
FTimespan UE::MediaPlayerEditor::GetVideoFrameDuration(const UMediaPlayer * InMediaPlayer)
```

AST · строки 50–57

```
53 Объявляет — constexpr int32 SelectedTrackIndex = INDEX_NONE;
54 Объявляет — constexpr int32 SelectedFormatIndex = INDEX_NONE;
55 Объявляет — const float Framerate = InMediaPlayer ? InMediaPlayer->GetVideoTrackFrameRate(SelectedTrackIndex, SelectedFormatIndex) : 0.0f;
56 Возвращает Framerate > 0.0f ? FTimespan::FromSeconds(1.0f / Framerate) : FTimespan::Zero()
```

<a id="sym-458806"></a>

## SMediaPlayerEditorViewer::SMediaPlayerEditorViewer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 63 · function

```
SMediaPlayerEditorViewer::SMediaPlayerEditorViewer()
```

AST · строки 63–67

```
64 Инициализирует — : DragOver(false) , DragValid(false) , MediaPlayer(nullptr)
67 Пустое тело функции.
```

<a id="sym-458807"></a>

## SMediaPlayerEditorViewer::~SMediaPlayerEditorViewer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 70 · function

```
SMediaPlayerEditorViewer::~SMediaPlayerEditorViewer()
```

AST · строки 70–76

```
72 Если (MediaPlayer != nullptr)
74   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
```

<a id="sym-458808"></a>

## SMediaPlayerEditorViewer::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 82 · function

```
void SMediaPlayerEditorViewer::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,UMediaTexture * InMediaTexture,const TSharedRef<ISlateStyle> & InStyle,bool bInIsSoundEnabled)
```

AST · строки 82–550

```
86 Записывает в MediaPlayer значение &InMediaPlayer
87 Записывает в Style значение InStyle
88 Записывает в CommandListWeak значение InArgs._Commands
91 Вызывает MediaPlayer->OnMediaEvent().AddSP(this, &SMediaPlayerEditorViewer::HandleMediaPlayerMediaEvent)
92 Вызывает MediaPlayer->SetDesiredPlayerName(NAME_None)
94 Объявляет — TWeakObjectPtr<UMediaPlayer> MediaPlayerWeak(&InMediaPlayer);
96 Объявляет — FName DesiredPlayerName = GetDefault<UMediaPlayerEditorSettings>()->DesiredPlayerName;
98 Если (DesiredPlayerName != NAME_None)
100   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
102   Если ((MediaModule != nullptr) && (MediaModule->GetPlayerFactory(DesiredPlayerName) != nullptr))
104     Вызывает MediaPlayer->SetDesiredPlayerName(DesiredPlayerName)
109 Объявляет — FMenuBuilder SourceMenuBuilder(true, nullptr);
111 Вызывает SourceMenuBuilder.BeginSection("CaptureDevicesSection", LOCTEXT("CaptureDevicesSection", "Capture Devices"))
113 Вызывает SourceMenuBuilder.AddSubMenu( LOCTEXT("AudioMenuLabel", "Audio"), LOCTEXT("AudioMenuTooltip", "Available audio capture devices"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleAudioCaptureDevicesMenuNewMenu), false, FSlateIcon() )
121 Вызывает SourceMenuBuilder.AddSubMenu( LOCTEXT("VideoMenuLabel", "Video"), LOCTEXT("VideoMenuTooltip", "Available video capture devices"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleVideoCaptureDevicesMenuNewMenu), false, FSlateIcon() )
129 Вызывает SourceMenuBuilder.EndSection()
133 Объявляет — FMenuBuilder SettingsMenuBuilder(true, nullptr);
135 Вызывает SettingsMenuBuilder.BeginSection("PlayerSection", LOCTEXT("PlayerSection", "Player"))
137 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("DecoderMenuLabel", "Decoder"), LOCTEXT("DecoderMenuTooltip", "Select the desired media decoder"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu), false, FSlateIcon() )
145 Вызывает SettingsMenuBuilder.EndSection()
147 Вызывает SettingsMenuBuilder.BeginSection("TracksSection", LOCTEXT("TracksSection", "Tracks"))
149 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("AudioTrackMenuLabel", "Audio"), LOCTEXT("AudioTrackMenuTooltip", "Select the active audio track"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleTrackMenuNewMenu, EMediaPlayerTrack::Audio), false, FSlateIcon() )
157 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("CaptionTrackMenuLabel", "Captions"), LOCTEXT("CaptionTrackMenuTooltip", "Select the active closed caption track"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleTrackMenuNewMenu, EMediaPlayerTrack::Caption), false, FSlateIcon() )
165 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("SubtitleTrackMenuLabel", "Subtitles"), LOCTEXT("SubtitleTrackMenuTooltip", "Select the active subtitle track"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleTrackMenuNewMenu, EMediaPlayerTrack::Subtitle), false, FSlateIcon() )
173 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("TextTrackMenuLabel", "Text"), LOCTEXT("TextTrackMenuTooltip", "Select the active generic text track"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleTrackMenuNewMenu, EMediaPlayerTrack::Text), false, FSlateIcon() )
181 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("VideoTrackMenuLabel", "Video"), LOCTEXT("VideoTrackMenuTooltip", "Select the active video track"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleTrackMenuNewMenu, EMediaPlayerTrack::Video), false, FSlateIcon() )
189 Вызывает SettingsMenuBuilder.EndSection()
191 Вызывает SettingsMenuBuilder.BeginSection("FormatsSection", LOCTEXT("FormatsSection", "Formats"))
193 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("AudioFormatMenuLabel", "Audio"), LOCTEXT("AudioFormatMenuTooltip", "Select the active audio format"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleFormatMenuNewMenu, EMediaPlayerTrack::Audio), false, FSlateIcon() )
201 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("CaptionFormatMenuLabel", "Captions"), LOCTEXT("CaptionFormatMenuTooltip", "Select the active closed caption format"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleFormatMenuNewMenu, EMediaPlayerTrack::Caption), false, FSlateIcon() )
209 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("SubtitleFormatMenuLabel", "Subtitles"), LOCTEXT("SubtitleFormatMenuTooltip", "Select the active subtitle format"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleFormatMenuNewMenu, EMediaPlayerTrack::Subtitle), false, FSlateIcon() )
217 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("TextFormatMenuLabel", "Text"), LOCTEXT("TextFormatMenuTooltip", "Select the active generic text format"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleFormatMenuNewMenu, EMediaPlayerTrack::Text), false, FSlateIcon() )
225 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("VideoFormatMenuLabel", "Video"), LOCTEXT("VideoFormatMenuTooltip", "Select the active video format"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleFormatMenuNewMenu, EMediaPlayerTrack::Video), false, FSlateIcon() )
233 Вызывает SettingsMenuBuilder.EndSection()
235 Вызывает SettingsMenuBuilder.BeginSection("ViewSection", LOCTEXT("ViewSection", "View"))
237 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("ScaleMenuLabel", "Scale"), LOCTEXT("ScaleMenuTooltip", "Select the video viewport's scaling mode"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleScaleMenuNewMenu), false, FSlateIcon() )
245 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("BackgroundMenuLabel", "Background"), LOCTEXT("BackgroundMenuTooltip", "Change the background behind the media"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu), false, FSlateIcon() )
253 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("TimerUnitMenuLabel", "Timer Units"), LOCTEXT("TimerUnitMenuTooltip", "Change the timer units"), FNewMenuDelegate::CreateRaw(this, &SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu), false, FSlateIcon() )
261 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("ShowTextOverlaysMenuLabel", "Show Text Overlays"), LOCTEXT("ShowTextOverlaysMenuTooltip", "Show caption and subtitle text overlays"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{ UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->ShowTextOverlays = !Settings->ShowTextOverlays; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]{ return GetDefault<UMediaPlayerEditorSettings>()->ShowTextOverlays; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
278 Вызывает SettingsMenuBuilder.EndSection()
282 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // url area SNew(SHorizontalBox) .Visibility(InArgs._bShowUrl ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .AutoWidth() [ // capture source drop-down SNew(SComboButton) .ContentPadding(0.0f) .ButtonContent() [ SNew(SImage) .Image(InStyle->GetBrush("MediaPlayerEditor.SourceButton")) ] .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ForegroundColor(FSlateColor::UseForeground()) .MenuContent() [ SourceMenuBuilder.MakeWidget() ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ // url box SAssignNew(UrlTextBox, SEditableTextBox) .BackgroundColor_Lambda([this]() -> FSlateColor { return (MediaPlayer->IsPreparing() || LastUrl.IsEmpty()) ? FLinearColor::White : FLinearColor::Red; }) .ClearKeyboardFocusOnCommit(true) .HintText(LOCTEXT("UrlTextBoxHint", "Media URL")) .Text_Lambda([this]() -> FText { return LastUrl.IsEmpty() ? FText::FromString(MediaPlayer->GetUrl()) : LastUrl; }) .ToolTipText(LOCTEXT("UrlTextBoxToolTip", "Enter the URL of a media source")) .OnKeyDownHandler(this, &SMediaPlayerEditorViewer::HandleUrlBoxKeyDown) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType){ if (InCommitType == ETextCommit::OnEnter) { OpenUrl(InText); } }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ // go button SNew(SButton) .ToolTipText_Lambda([this]() { return ((UrlTextBox->GetText().ToString() == MediaPlayer->GetUrl()) && !MediaPlayer->GetUrl().IsEmpty()) ? LOCTEXT("ReloadButtonToolTip", "Reload the current media URL") : LOCTEXT("GoButtonToolTip", "Open the specified media URL"); }) .IsEnabled_Lambda([this]{ return !UrlTextBox->GetText().IsEmpty(); }) .OnClicked_Lambda([this]{ OpenUrl(UrlTextBox->GetText()); return FReply::Handled(); }) [ SNew(SImage) .Image_Lambda([this]() { return ((UrlTextBox->GetText().ToString() == MediaPlayer->GetUrl()) && !MediaPlayer->GetUrl().IsEmpty()) ? Style->GetBrush("MediaPlayerEditor.ReloadButton") : Style->GetBrush("MediaPlayerEditor.GoButton"); }) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("BlackBrush")) .Padding(0.0f) [ // movie area SAssignNew(PlayerViewport, SMediaPlayerEditorViewport, InMediaPlayer, InMediaTexture, InStyle, bInIsSoundEnabled, InArgs._Commands) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // playback controls SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ForegroundColor(FLinearColor::Gray) .Padding(6.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .Padding(2.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Top) [ // cache visualization SNew(SMediaPlayerEditorCache, InMediaPlayer, InStyle) ] + SOverlay::Slot() .VAlign(VAlign_Top) [ // time slider SNew(SMediaPlayerSlider, MakeArrayView(&MediaPlayerWeak, 1)) .ToolTipText( LOCTEXT("PlaybackPosition", "Current Playback Position")) .Style(&InStyle->GetWidgetStyle<FSliderStyle>("MediaPlayerEditor.Scrubber")) ] + SOverlay::Slot() .VAlign(VAlign_Center) [ // animated progress bar SNew(SProgressBar) .ToolTipText(LOCTEXT("PreparingTooltip", "Preparing...")) .Visibility_Lambda([this]() -> EVisibility { return MediaPlayer->IsPreparing() ? EVisibility::Visible : EVisibility::Hidden; }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) // timer + SHorizontalBox::Slot() .MinWidth(85.f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SMediaPlayerEditorViewer::HandleTimerTextBlockText) .ToolTipText(this, &SMediaPlayerEditorViewer::HandleTimerTextBlockToolTipText) ] // fps + SHorizontalBox::Slot() .MinWidth(45.f) .Padding(8.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SMediaPlayerEditorViewer::HandleFpsTextBlockText) ] // buffering indicator + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SThrobber) .ToolTipText(LOCTEXT("BufferingTooltip", "Buffering...")) .Visibility_Lambda([this]() -> EVisibility { return MediaPlayer->IsBuffering() ? EVisibility::Visible : EVisibility::Hidden; }) ] ] // transport controls + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ CreatePlayerControls() ] // settings + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .ContentPadding(0.0f) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(InStyle->GetBrush("MediaPlayerEditor.SettingsButton")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OptionsButton", "Playback Options")) ] ] .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ForegroundColor(FSlateColor::UseForeground()) .MenuContent() [ SettingsMenuBuilder.MakeWidget() ] ] ] ] ] ] + SOverlay::Slot() [ // drag & drop indicator SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor_Lambda([this]() -> FLinearColor { return DragValid ? FLinearColor(0.0f, 1.0f, 0.0f, 0.15f) : FLinearColor(1.0f, 0.0f, 0.0f, 0.15f); }) .Visibility_Lambda([this]() -> EVisibility { return DragOver && FSlateApplication::Get().IsDragDropping() ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) ] ]
```

<a id="sym-458809"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 266 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50102
```

Лямбда AST · строки 266–270

```
266 Захват лямбды — []
267 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
268 Записывает в Settings->ShowTextOverlays значение !Settings->ShowTextOverlays
269 Вызывает Settings->SaveConfig()
```

<a id="sym-458810"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 272 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50202
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — []
272 Возвращает GetDefault<UMediaPlayerEditorSettings>()->ShowTextOverlays
```

<a id="sym-458811"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 322 · function

```
FSlateColor SMediaPlayerEditorViewer::Construct::__anon91a9dbe50302()
```

Лямбда AST · строки 322–324

```
322 Захват лямбды — [this]
323 Возвращает (MediaPlayer->IsPreparing() || LastUrl.IsEmpty()) ? FLinearColor::White : FLinearColor::Red
```

<a id="sym-458812"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 327 · function

```
FText SMediaPlayerEditorViewer::Construct::__anon91a9dbe50402()
```

Лямбда AST · строки 327–329

```
327 Захват лямбды — [this]
328 Возвращает LastUrl.IsEmpty() ? FText::FromString(MediaPlayer->GetUrl()) : LastUrl
```

<a id="sym-458813"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 332 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50502(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 332–337

```
332 Захват лямбды — [this]
333 Если (InCommitType == ETextCommit::OnEnter)
335   Вызывает OpenUrl(InText)
```

<a id="sym-458814"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 346 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50602()
```

Лямбда AST · строки 346–350

```
346 Захват лямбды — [this]
347 Возвращает ((UrlTextBox->GetText().ToString() == MediaPlayer->GetUrl()) && !MediaPlayer->GetUrl().IsEmpty()) ? LOCTEXT("ReloadButtonToolTip", "Reload the current media URL") : LOCTEXT("GoButtonToolTip", "Open the specified media URL")
```

<a id="sym-458815"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 351 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50702
```

Лямбда AST · строки 351–353

```
351 Захват лямбды — [this]
352 Возвращает !UrlTextBox->GetText().IsEmpty()
```

<a id="sym-458816"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 354 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50802
```

Лямбда AST · строки 354–357

```
354 Захват лямбды — [this]
355 Вызывает OpenUrl(UrlTextBox->GetText())
356 Возвращает FReply::Handled()
```

<a id="sym-458817"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50902

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 360 · function

```
SMediaPlayerEditorViewer::Construct::__anon91a9dbe50902()
```

Лямбда AST · строки 360–364

```
360 Захват лямбды — [this]
361 Возвращает ((UrlTextBox->GetText().ToString() == MediaPlayer->GetUrl()) && !MediaPlayer->GetUrl().IsEmpty()) ? Style->GetBrush("MediaPlayerEditor.ReloadButton") : Style->GetBrush("MediaPlayerEditor.GoButton")
```

<a id="sym-458818"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50a02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 424 · function

```
EVisibility SMediaPlayerEditorViewer::Construct::__anon91a9dbe50a02()
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this]
425 Возвращает MediaPlayer->IsPreparing() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-458819"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50b02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 475 · function

```
EVisibility SMediaPlayerEditorViewer::Construct::__anon91a9dbe50b02()
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [this]
476 Возвращает MediaPlayer->IsBuffering() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-458820"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50c02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 538 · function

```
FLinearColor SMediaPlayerEditorViewer::Construct::__anon91a9dbe50c02()
```

Лямбда AST · строки 538–542

```
538 Захват лямбды — [this]
539 Возвращает DragValid ? FLinearColor(0.0f, 1.0f, 0.0f, 0.15f) : FLinearColor(1.0f, 0.0f, 0.0f, 0.15f)
```

<a id="sym-458821"></a>

## SMediaPlayerEditorViewer::Construct::__anon91a9dbe50d02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 543 · function

```
EVisibility SMediaPlayerEditorViewer::Construct::__anon91a9dbe50d02()
```

Лямбда AST · строки 543–547

```
543 Захват лямбды — [this]
544 Возвращает DragOver && FSlateApplication::Get().IsDragDropping() ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-458822"></a>

## SMediaPlayerEditorViewer::GetMediaPlayer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 552 · function

```
UMediaPlayer * SMediaPlayerEditorViewer::GetMediaPlayer() const
```

AST · строки 552–555

```
554 Возвращает MediaPlayer
```

<a id="sym-458823"></a>

## SMediaPlayerEditorViewer::EnableMouseControl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 557 · function

```
void SMediaPlayerEditorViewer::EnableMouseControl(bool bIsEnabled)
```

AST · строки 557–563

```
559 Если (PlayerViewport.IsValid())
561   Вызывает PlayerViewport->EnableMouseControl(bIsEnabled)
```

<a id="sym-458824"></a>

## SMediaPlayerEditorViewer::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 565 · function

```
MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaPlayerEditorViewer::GetChannelMask() const
```

AST · строки 565–573

```
567 Если (PlayerViewport.IsValid())
569   Возвращает PlayerViewport->GetChannelMask()
572 Возвращает MediaPlayerEditor::MediaImage::ETextureChannelMask::RGBA
```

<a id="sym-458825"></a>

## SMediaPlayerEditorViewer::IsChannelMasked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 575 · function

```
bool SMediaPlayerEditorViewer::IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel) const
```

AST · строки 575–583

```
577 Если (PlayerViewport.IsValid())
579   Возвращает EnumHasAllFlags(PlayerViewport->GetChannelMask(), InChannel)
582 Возвращает true
```

<a id="sym-458826"></a>

## SMediaPlayerEditorViewer::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 585 · function

```
void SMediaPlayerEditorViewer::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

AST · строки 585–591

```
587 Если (PlayerViewport.IsValid())
589   Вызывает PlayerViewport->SetChannelMask(InMask)
```

<a id="sym-458827"></a>

## SMediaPlayerEditorViewer::ToggleChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 593 · function

```
void SMediaPlayerEditorViewer::ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannelToToggle)
```

AST · строки 593–612

```
595 Если (!PlayerViewport.IsValid())
597   Завершает вызов без значения
600 Объявляет — using namespace MediaPlayerEditor::MediaImage;
602 Объявляет — const ETextureChannelMask CurrentMask = PlayerViewport->GetChannelMask();
604 Если (EnumHasAllFlags(CurrentMask, InChannelToToggle))
606   Вызывает PlayerViewport->SetChannelMask(CurrentMask & ~InChannelToToggle)
608 Иначе
610   Вызывает PlayerViewport->SetChannelMask(CurrentMask | InChannelToToggle)
```

<a id="sym-458828"></a>

## SMediaPlayerEditorViewer::OnDragEnter

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 617 · function

```
void SMediaPlayerEditorViewer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 617–623

```
619 Записывает в DragOver значение true
621 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
622 Записывает в DragValid значение DragDropOp.IsValid() && DragDropOp->HasFiles()
```

<a id="sym-458829"></a>

## SMediaPlayerEditorViewer::OnDragLeave

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 626 · function

```
void SMediaPlayerEditorViewer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание DragOver из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 626–629

```
628 Записывает в DragOver значение false
```

<a id="sym-458830"></a>

## SMediaPlayerEditorViewer::OnDragOver

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 632 · function

```
FReply SMediaPlayerEditorViewer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 632–640

```
634 Если (DragValid)
636   Возвращает FReply::Handled()
639 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-458831"></a>

## SMediaPlayerEditorViewer::OnDrop

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 643 · function

```
FReply SMediaPlayerEditorViewer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 643–668

```
645 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
647 Если (DragDropOp.IsValid() && DragDropOp->HasFiles())
649   Объявляет — const TArray<FString>& Files = DragDropOp->GetFiles();
651   Если (Files.Num() > 0)
653     Вызывает MediaPlayer->Close()
655     Цикл — for (int32 FileIndex = 0; FileIndex < Files.Num(); ++FileIndex)
657       Объявляет — const FString FilePath = FPaths::ConvertRelativePathToFull(Files[FileIndex]);
658       Вызывает MediaPlayer->GetPlaylist()->AddFile(FilePath)
661     Вызывает MediaPlayer->Next()
663     Возвращает FReply::Handled()
667 Возвращает SCompoundWidget::OnDrop(MyGeometry,DragDropEvent)
```

<a id="sym-458832"></a>

## SMediaPlayerEditorViewer::MakeCaptureDeviceMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 674 · function

```
void SMediaPlayerEditorViewer::MakeCaptureDeviceMenu(TArray<FMediaCaptureDeviceInfo> & DeviceInfos,FMenuBuilder & MenuBuilder)
```

AST · строки 674–689

```
676 Перебор — for (const FMediaCaptureDeviceInfo& DeviceInfo : DeviceInfos)
678   Вызывает MenuBuilder.AddMenuEntry( DeviceInfo.DisplayName, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Url = DeviceInfo.Url] { MediaPlayer->OpenUrl(Url); })), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-458833"></a>

## SMediaPlayerEditorViewer::MakeCaptureDeviceMenu::__anon91a9dbe50e02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 682 · function

```
SMediaPlayerEditorViewer::MakeCaptureDeviceMenu::__anon91a9dbe50e02
```

Лямбда AST · строки 682–684

```
682 Захват лямбды — [this, Url = DeviceInfo.Url]
683 Вызывает MediaPlayer->OpenUrl(Url)
```

<a id="sym-458834"></a>

## SMediaPlayerEditorViewer::OpenUrl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 692 · function

```
void SMediaPlayerEditorViewer::OpenUrl(const FText & TextUrl)
```

AST · строки 692–707

```
694 Записывает в LastUrl значение TextUrl
696 Объявляет — FString Url = TextUrl.ToString();
698 Вызывает Url.TrimStartAndEndInline()
701 Если (!Url.Contains(TEXT("://"), ESearchCase::CaseSensitive))
703   Вызывает Url.InsertAt(0, TEXT("file://"))
706 Вызывает MediaPlayer->OpenUrl(Url)
```

<a id="sym-458835"></a>

## SMediaPlayerEditorViewer::SetDesiredPlayerName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 710 · function

```
void SMediaPlayerEditorViewer::SetDesiredPlayerName(FName PlayerName)
```

AST · строки 710–727

```
712 Если (PlayerName != MediaPlayer->GetDesiredPlayerName())
714   Вызывает MediaPlayer->SetDesiredPlayerName(PlayerName)
716   Если ((PlayerName != NAME_None) && (PlayerName != MediaPlayer->GetPlayerName()))
718     Вызывает MediaPlayer->Reopen()
722 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
724 Записывает в Settings->DesiredPlayerName значение PlayerName
725 Вызывает Settings->SaveConfig()
```

<a id="sym-458836"></a>

## SMediaPlayerEditorViewer::HandleAudioCaptureDevicesMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 733 · function

```
void SMediaPlayerEditorViewer::HandleAudioCaptureDevicesMenuNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 733–738

```
735 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
736 Вызывает MediaCaptureSupport::EnumerateAudioCaptureDevices(DeviceInfos)
737 Вызывает MakeCaptureDeviceMenu(DeviceInfos, MenuBuilder)
```

<a id="sym-458837"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 741 · function

```
void SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 741–805

```
744 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoPlayer", "Automatic"), LOCTEXT("AutoPlayerTooltip", "Select a player automatically based on the media source"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { SetDesiredPlayerName(NAME_None); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return MediaPlayer->GetDesiredPlayerName() == NAME_None; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
757 Вызывает MenuBuilder.AddMenuSeparator()
760 Объявляет — const IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
762 Если (MediaModule == nullptr)
764   Завершает вызов без значения
767 Объявляет — TArray<IMediaPlayerFactory*> PlayerFactories = MediaModule->GetPlayerFactories();
769 Если (PlayerFactories.Num() == 0)
771   Объявляет — TSharedRef<SWidget> NoPlayersAvailableWidget = SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoPlayerPluginsInstalled", "No media player plug-ins installed"));
775   Вызывает MenuBuilder.AddWidget(NoPlayersAvailableWidget, FText::GetEmpty(), true, false)
777   Завершает вызов без значения
780 Вызывает PlayerFactories.Sort([](IMediaPlayerFactory& A, IMediaPlayerFactory& B) -> bool { return (A.GetDisplayName().CompareTo(B.GetDisplayName()) < 0); })
785 Объявляет — const FString PlatformName(FPlatformProperties::IniPlatformName());
787 Перебор — for (IMediaPlayerFactory* Factory : PlayerFactories)
789   Объявляет — const bool SupportsRunningPlatform = Factory->GetSupportedPlatforms().Contains(PlatformName);
790   Объявляет — const FName PlayerName = Factory->GetPlayerName();
792   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("PlayerNameFormat", "{0} ({1})"), Factory->GetDisplayName(), FText::FromName(PlayerName)), FText::FromString(FString::Join(Factory->GetSupportedPlatforms(), TEXT(", "))), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, PlayerName] { SetDesiredPlayerName(PlayerName); }), FCanExecuteAction::CreateLambda([SupportsRunningPlatform] { return SupportsRunningPlatform; }), FIsActionChecked::CreateLambda([this, PlayerName] { return MediaPlayer->GetDesiredPlayerName() == PlayerName; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-458838"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe50f02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 749 · function

```
SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe50f02
```

Лямбда AST · строки 749–749

```
749 Захват лямбды — [this]
749 Вызывает SetDesiredPlayerName(NAME_None)
```

<a id="sym-458839"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51002

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 751 · function

```
SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51002
```

Лямбда AST · строки 751–751

```
751 Захват лямбды — [this]
751 Возвращает MediaPlayer->GetDesiredPlayerName() == NAME_None
```

<a id="sym-458840"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 780 · function

```
bool SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51102(IMediaPlayerFactory& A, IMediaPlayerFactory& B)
```

Лямбда AST · строки 780–782

```
780 Захват лямбды — []
781 Возвращает (A.GetDisplayName().CompareTo(B.GetDisplayName()) < 0)
```

<a id="sym-458841"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 797 · function

```
SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51202
```

Лямбда AST · строки 797–797

```
797 Захват лямбды — [this, PlayerName]
797 Вызывает SetDesiredPlayerName(PlayerName)
```

<a id="sym-458842"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 798 · function

```
SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51302
```

Лямбда AST · строки 798–798

```
798 Захват лямбды — [SupportsRunningPlatform]
798 Возвращает SupportsRunningPlatform
```

<a id="sym-458843"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 799 · function

```
SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu::__anon91a9dbe51402
```

Лямбда AST · строки 799–799

```
799 Захват лямбды — [this, PlayerName]
799 Возвращает MediaPlayer->GetDesiredPlayerName() == PlayerName
```

<a id="sym-458844"></a>

## SMediaPlayerEditorViewer::HandleFormatMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 808 · function

```
void SMediaPlayerEditorViewer::HandleFormatMenuNewMenu(FMenuBuilder & MenuBuilder,EMediaPlayerTrack TrackType)
```

AST · строки 808–893

```
810 Объявляет — const int32 SelectedTrack = MediaPlayer->GetSelectedTrack(TrackType);
811 Объявляет — const int32 NumFormats = MediaPlayer->GetNumTrackFormats(TrackType, SelectedTrack);
813 Если ((SelectedTrack != INDEX_NONE) && (NumFormats > 0))
815   Цикл — for (int32 FormatIndex = 0; FormatIndex < NumFormats; ++FormatIndex)
817     Объявляет — FText DisplayText;
819     Если (TrackType == EMediaPlayerTrack::Audio)
821       Объявляет — const uint32 Channels = MediaPlayer->GetAudioTrackChannels(SelectedTrack, FormatIndex);
822       Объявляет — const uint32 SampleRate = MediaPlayer->GetAudioTrackSampleRate(SelectedTrack, FormatIndex);
823       Объявляет — const FString Type = MediaPlayer->GetAudioTrackType(SelectedTrack, FormatIndex);
825       Записывает в DisplayText значение FText::Format(LOCTEXT("TrackFormatMenuAudioFormat", "{0}: {1} {2} channels @ {3} Hz"), FText::AsNumber(FormatIndex), FText::FromString(Type), FText::AsNumber(Channels), FText::AsNumber(SampleRate) )
832     Иначе
832       Если (TrackType == EMediaPlayerTrack::Video)
834         Объявляет — const FIntPoint Dim = MediaPlayer->GetVideoTrackDimensions(SelectedTrack, FormatIndex);
835         Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(SelectedTrack, FormatIndex);
836         Объявляет — const TRange<float> FrameRates = MediaPlayer->GetVideoTrackFrameRates(SelectedTrack, FormatIndex);
837         Объявляет — const FString Type = MediaPlayer->GetVideoTrackType(SelectedTrack, FormatIndex);
839         Объявляет — FFormatNamedArguments Arguments;
840         Вызывает Arguments.Add(TEXT("Index"), FText::AsNumber(FormatIndex))
841         Вызывает Arguments.Add(TEXT("DimX"), FText::AsNumber(Dim.X))
842         Вызывает Arguments.Add(TEXT("DimY"), FText::AsNumber(Dim.Y))
843         Вызывает Arguments.Add(TEXT("Fps"), FText::AsNumber(FrameRate))
844         Вызывает Arguments.Add(TEXT("Type"), FText::FromString(Type))
846         Если (FrameRates.IsDegenerate() && (FrameRates.GetLowerBoundValue() == FrameRate))
848           Записывает в DisplayText значение FText::Format(LOCTEXT("TrackFormatMenuVideoFormat", "{Index}: {Type} {DimX}x{DimY} {Fps} fps"), Arguments)
850         Иначе
852           Вызывает Arguments.Add(TEXT("FpsLower"), FText::AsNumber(FrameRates.GetLowerBoundValue()))
853           Вызывает Arguments.Add(TEXT("FpsUpper"), FText::AsNumber(FrameRates.GetUpperBoundValue()))
855           Записывает в DisplayText значение FText::Format(LOCTEXT("TrackFormatMenuVideoFormat2", "{Index}: {Type} {DimX}x{DimY} {Fps} [{FpsLower}-{FpsUpper}] fps"), Arguments)
858       Иначе
860         Записывает в DisplayText значение LOCTEXT("TrackFormatDefault", "Default")
863     Вызывает MenuBuilder.AddMenuEntry( DisplayText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TrackType, SelectedTrack, FormatIndex] { MediaPlayer->SetTrackFormat(TrackType, SelectedTrack, FormatIndex); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, TrackType, SelectedTrack, FormatIndex] { return (MediaPlayer->GetTrackFormat(TrackType, SelectedTrack) == FormatIndex); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
877 Иначе
879   Объявляет — FText Label = (SelectedTrack == INDEX_NONE) ? LOCTEXT("NoTrackSelectedLabel", "No track selected") : LOCTEXT("NoFormatsAvailableLabel", "No formats available");
883   Объявляет — TSharedRef<SWidget> NoTracksAvailableWidget = SNew(SBox) .Padding(FMargin(2.0f, 2.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(Label) ];
891   Вызывает MenuBuilder.AddWidget(NoTracksAvailableWidget, FText::GetEmpty(), true, false)
```

<a id="sym-458845"></a>

## SMediaPlayerEditorViewer::HandleFormatMenuNewMenu::__anon91a9dbe51502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 868 · function

```
SMediaPlayerEditorViewer::HandleFormatMenuNewMenu::__anon91a9dbe51502
```

Лямбда AST · строки 868–868

```
868 Захват лямбды — [this, TrackType, SelectedTrack, FormatIndex]
868 Вызывает MediaPlayer->SetTrackFormat(TrackType, SelectedTrack, FormatIndex)
```

<a id="sym-458846"></a>

## SMediaPlayerEditorViewer::HandleFormatMenuNewMenu::__anon91a9dbe51602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 870 · function

```
SMediaPlayerEditorViewer::HandleFormatMenuNewMenu::__anon91a9dbe51602
```

Лямбда AST · строки 870–870

```
870 Захват лямбды — [this, TrackType, SelectedTrack, FormatIndex]
870 Возвращает (MediaPlayer->GetTrackFormat(TrackType, SelectedTrack) == FormatIndex)
```

<a id="sym-458847"></a>

## SMediaPlayerEditorViewer::HandleFpsTextBlockText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 896 · function

```
FText SMediaPlayerEditorViewer::HandleFpsTextBlockText() const
```

AST · строки 896–917

```
898 Если (!MediaPlayer->IsReady())
900   Возвращает FText::GetEmpty()
903 Объявляет — const int32 SelectedTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video);
904 Объявляет — const int32 SelectedFormat = MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, SelectedTrack);
905 Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(SelectedTrack, SelectedFormat);
908 Если (FrameRate <= 0.0f)
910   Возвращает FText::GetEmpty()
913 Объявляет — FNumberFormattingOptions FormattingOptions;
914 Записывает в FormattingOptions.MaximumFractionalDigits значение 3
916 Возвращает FText::Format(LOCTEXT("FpsTextBlockFormat", "{0} fps"), FText::AsNumber(FrameRate, &FormattingOptions))
```

<a id="sym-458848"></a>

## SMediaPlayerEditorViewer::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 920 · function

```
void SMediaPlayerEditorViewer::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

AST · строки 920–935

```
922 Если (Event == EMediaEvent::MediaOpened)
924   Записывает в LastUrl значение FText::GetEmpty()
926 Иначе
926   Если (Event == EMediaEvent::MediaOpenFailed)
928     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("MediaOpenFailedError", "The media failed to open. Check Output Log for details!"));
930     Записывает в NotificationInfo.ExpireDuration значение 2.0f
933     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-458849"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 938 · function

```
void SMediaPlayerEditorViewer::HandleScaleMenuNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 938–990

```
940 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ScaleFitMenuLabel", "Fit"), LOCTEXT("ScaleFitMenuTooltip", "Scale the video to fit the viewport, but maintain the aspect ratio"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{ UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->ViewportScale = EMediaPlayerEditorScale::Fit; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]{ return (GetDefault<UMediaPlayerEditorSettings>()->ViewportScale == EMediaPlayerEditorScale::Fit); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
957 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ScaleFillMenuLabel", "Fill"), LOCTEXT("ScaleFillMenuTooltip", "Scale the video non-uniformly to fill the entire viewport"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{ UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->ViewportScale = EMediaPlayerEditorScale::Fill; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]{ return (GetDefault<UMediaPlayerEditorSettings>()->ViewportScale == EMediaPlayerEditorScale::Fill); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
974 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ScaleOriginalMenuLabel", "Original Size"), LOCTEXT("ScaleOriginalMenuTooltip", "Do not scale or stretch the video"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{ UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->ViewportScale = EMediaPlayerEditorScale::Original; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]{ return (GetDefault<UMediaPlayerEditorSettings>()->ViewportScale == EMediaPlayerEditorScale::Original); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-458850"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 945 · function

```
SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51702
```

Лямбда AST · строки 945–949

```
945 Захват лямбды — []
946 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
947 Записывает в Settings->ViewportScale значение EMediaPlayerEditorScale::Fit
948 Вызывает Settings->SaveConfig()
```

<a id="sym-458851"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 951 · function

```
SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51802
```

Лямбда AST · строки 951–951

```
951 Захват лямбды — []
951 Возвращает (GetDefault<UMediaPlayerEditorSettings>()->ViewportScale == EMediaPlayerEditorScale::Fit)
```

<a id="sym-458852"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51902

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 962 · function

```
SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51902
```

Лямбда AST · строки 962–966

```
962 Захват лямбды — []
963 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
964 Записывает в Settings->ViewportScale значение EMediaPlayerEditorScale::Fill
965 Вызывает Settings->SaveConfig()
```

<a id="sym-458853"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51a02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 968 · function

```
SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51a02
```

Лямбда AST · строки 968–968

```
968 Захват лямбды — []
968 Возвращает (GetDefault<UMediaPlayerEditorSettings>()->ViewportScale == EMediaPlayerEditorScale::Fill)
```

<a id="sym-458854"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51b02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 979 · function

```
SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51b02
```

Лямбда AST · строки 979–983

```
979 Захват лямбды — []
980 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
981 Записывает в Settings->ViewportScale значение EMediaPlayerEditorScale::Original
982 Вызывает Settings->SaveConfig()
```

<a id="sym-458855"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51c02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 985 · function

```
SMediaPlayerEditorViewer::HandleScaleMenuNewMenu::__anon91a9dbe51c02
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — []
985 Возвращает (GetDefault<UMediaPlayerEditorSettings>()->ViewportScale == EMediaPlayerEditorScale::Original)
```

<a id="sym-458856"></a>

## SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 992 · function

```
void SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 992–1027

```
994 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TimerUnitTimecodesMenuLabel", "Timecode (HH:MM:SS)"), LOCTEXT("TimerUnitTimecodesMenuTooltip", "Display the timer as HH:MM:SS formatted timecode."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{ UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->TimerUnit = EMediaPlayerEditorTimerUnit::Timecode; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]{ return (GetDefault<UMediaPlayerEditorSettings>()->TimerUnit == EMediaPlayerEditorTimerUnit::Timecode); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1011 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TimerUnitFramesMenuLabel", "Frame Number"), LOCTEXT("TimerUnitFramesMenuTooltip", "Display the timer as frame number. Note: will revert to \"timecode\" for variable frame rate videos."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]{ UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->TimerUnit = EMediaPlayerEditorTimerUnit::FrameNumber; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]{ return (GetDefault<UMediaPlayerEditorSettings>()->TimerUnit == EMediaPlayerEditorTimerUnit::FrameNumber); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-458857"></a>

## SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe51d02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 999 · function

```
SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe51d02
```

Лямбда AST · строки 999–1003

```
999 Захват лямбды — []
1000 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
1001 Записывает в Settings->TimerUnit значение EMediaPlayerEditorTimerUnit::Timecode
1002 Вызывает Settings->SaveConfig()
```

<a id="sym-458858"></a>

## SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe51e02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1005 · function

```
SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe51e02
```

Лямбда AST · строки 1005–1005

```
1005 Захват лямбды — []
1005 Возвращает (GetDefault<UMediaPlayerEditorSettings>()->TimerUnit == EMediaPlayerEditorTimerUnit::Timecode)
```

<a id="sym-458859"></a>

## SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe51f02

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1016 · function

```
SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe51f02
```

Лямбда AST · строки 1016–1020

```
1016 Захват лямбды — []
1017 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
1018 Записывает в Settings->TimerUnit значение EMediaPlayerEditorTimerUnit::FrameNumber
1019 Вызывает Settings->SaveConfig()
```

<a id="sym-458860"></a>

## SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe52002

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1022 · function

```
SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu::__anon91a9dbe52002
```

Лямбда AST · строки 1022–1022

```
1022 Захват лямбды — []
1022 Возвращает (GetDefault<UMediaPlayerEditorSettings>()->TimerUnit == EMediaPlayerEditorTimerUnit::FrameNumber)
```

<a id="sym-458861"></a>

## SMediaPlayerEditorViewer::HandleTimerTextBlockText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1029 · function

```
FText SMediaPlayerEditorViewer::HandleTimerTextBlockText() const
```

AST · строки 1029–1084

```
1031 Если (!MediaPlayer->IsReady())
1033   Возвращает FText::GetEmpty()
1036 Объявляет — const FTimespan Time = MediaPlayer->GetDisplayTime();
1039 Если (Time < FTimespan::Zero())
1041   Возвращает FText::GetEmpty()
1044 Объявляет — const FTimespan Duration = MediaPlayer->GetDuration();
1046 Объявляет — const FText TimerTextBlockFormat = LOCTEXT("TimerTextBlockFormat", "{0} / {1}");
1048 Если (GetDefault<UMediaPlayerEditorSettings>()->TimerUnit == EMediaPlayerEditorTimerUnit::FrameNumber)
1050   Объявляет — const FTimespan FrameDuration = UE::MediaPlayerEditor::GetVideoFrameDuration(MediaPlayer);
1053   Если (FrameDuration != FTimespan::Zero())
1055     Объявляет — const int32 FrameNumber = static_cast<int32>(FMath::RoundHalfToEven(Time.GetTotalSeconds() / FrameDuration.GetTotalSeconds()));
1058     Если (Duration <= FTimespan::Zero())
1060       Возвращает FText::AsNumber(FrameNumber)
1064     Объявляет — const FText DurationText = (Duration == FTimespan::MaxValue()) ? FText::FromString(TEXT("\u221E")) // infinity symbol : FText::AsNumber(static_cast<int32>(FMath::RoundHalfToEven(Duration.GetTotalSeconds() / FrameDuration.GetTotalSeconds())));
1068     Возвращает FText::Format(TimerTextBlockFormat, FText::AsNumber(FrameNumber), DurationText)
1073 Если (Duration <= FTimespan::Zero())
1075   Возвращает FText::AsTimespan(Time)
1079 Объявляет — const FText DurationText = (Duration == FTimespan::MaxValue()) ? FText::FromString(TEXT("\u221E")) // infinity symbol : FText::AsTimespan(Duration);
1083 Возвращает FText::Format(TimerTextBlockFormat, FText::AsTimespan(Time), DurationText)
```

<a id="sym-458862"></a>

## SMediaPlayerEditorViewer::HandleTimerTextBlockToolTipText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1087 · function

```
FText SMediaPlayerEditorViewer::HandleTimerTextBlockToolTipText() const
```

AST · строки 1087–1109

```
1089 Если (!MediaPlayer->IsReady())
1091   Возвращает FText::GetEmpty()
1094 Объявляет — FTimespan Duration = MediaPlayer->GetDuration();
1095 Объявляет — FTimespan Remaining = Duration - MediaPlayer->GetDisplayTime();
1096 Объявляет — bool bInfiniteTimeRemaining = Duration == FTimespan::MaxValue();
1098 Если (Remaining <= FTimespan::Zero() && !bInfiniteTimeRemaining)
1100   Возвращает LOCTEXT("UnknownTimeRemainingTooltip", "Unknown time remaining")
1103 Если (Remaining == FTimespan::MaxValue() || bInfiniteTimeRemaining)
1105   Возвращает LOCTEXT("InfiniteTimeRemainingTooltip", "Infinite time remaining")
1108 Возвращает FText::Format(LOCTEXT("TimeRemainingTooltipFormat", "{0} remaining"), FText::AsTimespan(Remaining))
```

<a id="sym-458863"></a>

## SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1111 · function

```
void SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1111–1158

```
1113 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BackgroundBlack", "Black"), LOCTEXT("BackgroundBlackTooltip", "Use a black media background"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [] { UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->MediaBackground = EMediaPlayerEditorBackground::Black; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [] { return GetDefault<UMediaPlayerEditorSettings>()->MediaBackground == EMediaPlayerEditorBackground::Black; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1136 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BackgroundCheckered", "Checkered"), LOCTEXT("BackgroundCheckeredTooltip", "Use a checkered media background"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [] { UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>(); Settings->MediaBackground = EMediaPlayerEditorBackground::Checkered; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [] { return GetDefault<UMediaPlayerEditorSettings>()->MediaBackground == EMediaPlayerEditorBackground::Checkered; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-458864"></a>

## SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1120 · function

```
SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52102
```

Лямбда AST · строки 1120–1124

```
1119 Захват лямбды — []
1121 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
1122 Записывает в Settings->MediaBackground значение EMediaPlayerEditorBackground::Black
1123 Вызывает Settings->SaveConfig()
```

<a id="sym-458865"></a>

## SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1128 · function

```
SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52202
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — []
1129 Возвращает GetDefault<UMediaPlayerEditorSettings>()->MediaBackground == EMediaPlayerEditorBackground::Black
```

<a id="sym-458866"></a>

## SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1143 · function

```
SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52302
```

Лямбда AST · строки 1143–1147

```
1142 Захват лямбды — []
1144 Объявляет — UMediaPlayerEditorSettings* Settings = GetMutableDefault<UMediaPlayerEditorSettings>();
1145 Записывает в Settings->MediaBackground значение EMediaPlayerEditorBackground::Checkered
1146 Вызывает Settings->SaveConfig()
```

<a id="sym-458867"></a>

## SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1151 · function

```
SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu::__anon91a9dbe52402
```

Лямбда AST · строки 1151–1153

```
1150 Захват лямбды — []
1152 Возвращает GetDefault<UMediaPlayerEditorSettings>()->MediaBackground == EMediaPlayerEditorBackground::Checkered
```

<a id="sym-458868"></a>

## SMediaPlayerEditorViewer::HandleTrackMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1161 · function

```
void SMediaPlayerEditorViewer::HandleTrackMenuNewMenu(FMenuBuilder & MenuBuilder,EMediaPlayerTrack TrackType)
```

AST · строки 1161–1221

```
1163 Объявляет — const int32 NumTracks = MediaPlayer->GetNumTracks(TrackType);
1165 Если (NumTracks > 0)
1167   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisabledTrackMenuName", "Disabled"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TrackType] { MediaPlayer->SelectTrack(TrackType, INDEX_NONE); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, TrackType] { return (MediaPlayer->GetSelectedTrack(TrackType) == INDEX_NONE); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1180   Вызывает MenuBuilder.AddMenuSeparator()
1182   Объявляет — FInternationalization& I18n = FInternationalization::Get();
1184   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
1186     Объявляет — const FText DisplayName = MediaPlayer->GetTrackDisplayName(TrackType, TrackIndex);
1187     Объявляет — const FString Language = MediaPlayer->GetTrackLanguage(TrackType, TrackIndex);
1188     Объявляет — const FCulturePtr Culture = I18n.GetCulture(Language);
1189     Объявляет — const FString LanguageDisplayName = Culture.IsValid() ? Culture->GetDisplayName() : FString();
1190     Объявляет — const FString LanguageNativeName = Culture.IsValid() ? Culture->GetNativeName() : FString();
1192     Объявляет — const FText DisplayText = LanguageNativeName.IsEmpty() ? DisplayName : FText::Format(LOCTEXT("TrackNameFormat", "{0} ({1})"), DisplayName, FText::FromString(LanguageNativeName));
1193     Объявляет — const FText TooltipText = FText::FromString(LanguageDisplayName);
1195     Вызывает MenuBuilder.AddMenuEntry( DisplayText, TooltipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TrackType, TrackIndex] { MediaPlayer->SelectTrack(TrackType, TrackIndex); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, TrackType, TrackIndex] { return (MediaPlayer->GetSelectedTrack(TrackType) == TrackIndex); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1209 Иначе
1211   Объявляет — TSharedRef<SWidget> NoTracksAvailableWidget = SNew(SBox) .Padding(FMargin(2.0f, 2.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoTracksAvailableLabel", "No tracks available")) ];
1219   Вызывает MenuBuilder.AddWidget(NoTracksAvailableWidget, FText::GetEmpty(), true, false)
```

<a id="sym-458869"></a>

## SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52502

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1172 · function

```
SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52502
```

Лямбда AST · строки 1172–1172

```
1172 Захват лямбды — [this, TrackType]
1172 Вызывает MediaPlayer->SelectTrack(TrackType, INDEX_NONE)
```

<a id="sym-458870"></a>

## SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52602

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1174 · function

```
SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52602
```

Лямбда AST · строки 1174–1174

```
1174 Захват лямбды — [this, TrackType]
1174 Возвращает (MediaPlayer->GetSelectedTrack(TrackType) == INDEX_NONE)
```

<a id="sym-458871"></a>

## SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52702

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1200 · function

```
SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52702
```

Лямбда AST · строки 1200–1200

```
1200 Захват лямбды — [this, TrackType, TrackIndex]
1200 Вызывает MediaPlayer->SelectTrack(TrackType, TrackIndex)
```

<a id="sym-458872"></a>

## SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52802

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1202 · function

```
SMediaPlayerEditorViewer::HandleTrackMenuNewMenu::__anon91a9dbe52802
```

Лямбда AST · строки 1202–1202

```
1202 Захват лямбды — [this, TrackType, TrackIndex]
1202 Возвращает (MediaPlayer->GetSelectedTrack(TrackType) == TrackIndex)
```

<a id="sym-458873"></a>

## SMediaPlayerEditorViewer::HandleUrlBoxKeyDown

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1224 · function

```
FReply SMediaPlayerEditorViewer::HandleUrlBoxKeyDown(const FGeometry &,const FKeyEvent & KeyEvent)
```

AST · строки 1224–1234

```
1226 Если (KeyEvent.GetKey() == EKeys::Escape)
1228   Вызывает UrlTextBox->SetText(LastUrl)
1230   Возвращает FReply::Handled().ClearUserFocus(true)
1233 Возвращает FReply::Unhandled()
```

<a id="sym-458874"></a>

## SMediaPlayerEditorViewer::HandleVideoCaptureDevicesMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1237 · function

```
void SMediaPlayerEditorViewer::HandleVideoCaptureDevicesMenuNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1237–1242

```
1239 Объявляет — TArray<FMediaCaptureDeviceInfo> DeviceInfos;
1240 Вызывает MediaCaptureSupport::EnumerateVideoCaptureDevices(DeviceInfos)
1241 Вызывает MakeCaptureDeviceMenu(DeviceInfos, MenuBuilder)
```

<a id="sym-458875"></a>

## SMediaPlayerEditorViewer::CreatePlayerControls

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewer.cpp, строка 1244 · function

```
TSharedRef<SWidget> SMediaPlayerEditorViewer::CreatePlayerControls()
```

AST · строки 1244–1247

```
1246 Возвращает SNew(SMediaControls, CommandListWeak.Pin(), MediaPlayer)
```

<a id="sym-458876"></a>

## SMediaPlayerEditorViewport::SMediaPlayerEditorViewport

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 25 · function

```
SMediaPlayerEditorViewport::SMediaPlayerEditorViewport()
```

AST · строки 25–28

```
26 Инициализирует — : MediaPlayer(nullptr) , bIsMouseControlEnabled(true)
28 Пустое тело функции.
```

<a id="sym-458877"></a>

## SMediaPlayerEditorViewport::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 34 · function

```
void SMediaPlayerEditorViewport::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,UMediaTexture * InMediaTexture,const TSharedRef<ISlateStyle> & InStyle,bool bInIsSoundEnabled,TSharedPtr<FUICommandList> InCommands)
```

AST · строки 34–156

```
38 Записывает в MediaPlayer значение &InMediaPlayer
39 Записывает в Style значение InStyle
40 Записывает в CommandsWeak значение InCommands
42 Объявляет — const auto OverlayFont = Style->GetFontStyle("MediaPlayerEditor.ViewportFont");
44 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(this, &SMediaPlayerEditorViewport::GetMediaBorderImage) .Padding(0.0f) [ // movie viewport SNew(SScaleBox) .Stretch_Lambda([]() -> EStretch::Type { auto Settings = GetDefault<UMediaPlayerEditorSettings>(); if (Settings->ViewportScale == EMediaPlayerEditorScale::Fill) { return EStretch::Fill; } if (Settings->ViewportScale == EMediaPlayerEditorScale::Fit) { return EStretch::ScaleToFit; } return EStretch::None; }) [ // movie texture SAssignNew(Output, SMediaPlayerEditorOutput, InMediaPlayer, InMediaTexture, bInIsSoundEnabled) ] ] ] + SOverlay::Slot() [ // subtitle & caption overlays SNew(SMediaPlayerEditorOverlay, InMediaPlayer) .Visibility_Lambda([]{ return GetDefault<UMediaPlayerEditorSettings>()->ShowTextOverlays ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SOverlay::Slot() .Padding(FMargin(12.0f, 8.0f)) [ // info overlays SNew(SVerticalBox) .Visibility_Lambda([this]() -> EVisibility { return (IsHovered() || HasMouseCapture()) ? EVisibility::Visible : EVisibility::Hidden; }) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ // media source name SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(OverlayFont) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &SMediaPlayerEditorViewport::HandleMediaSourceNameText) .ToolTipText(LOCTEXT("OverlaySourceNameTooltip", "Name of the currently opened media source")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ // player name SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(OverlayFont) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &SMediaPlayerEditorViewport::HandleMediaPlayerNameText) .ToolTipText(LOCTEXT("OverlayPlayerNameTooltip", "Name of the currently used media player plug-in")) ] ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ // playback state SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(OverlayFont) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &SMediaPlayerEditorViewport::HandleMediaPlayerStateText) .ToolTipText(LOCTEXT("OverlayPlayerStateTooltip", "The media player's current state")) ] ] ] + SOverlay::Slot() .Padding(FMargin(12.0f, 8.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ // notification overlay SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(OverlayFont) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &SMediaPlayerEditorViewport::HandleNotificationText) ] ]
```

<a id="sym-458878"></a>

## SMediaPlayerEditorViewport::Construct::__anon8323ea730102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 56 · function

```
EStretch::Type SMediaPlayerEditorViewport::Construct::__anon8323ea730102()
```

Лямбда AST · строки 56–67

```
56 Захват лямбды — []
57 Объявляет — auto Settings = GetDefault<UMediaPlayerEditorSettings>();
58 Если (Settings->ViewportScale == EMediaPlayerEditorScale::Fill)
60   Возвращает EStretch::Fill
62 Если (Settings->ViewportScale == EMediaPlayerEditorScale::Fit)
64   Возвращает EStretch::ScaleToFit
66 Возвращает EStretch::None
```

<a id="sym-458879"></a>

## SMediaPlayerEditorViewport::Construct::__anon8323ea730202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 79 · function

```
SMediaPlayerEditorViewport::Construct::__anon8323ea730202
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает GetDefault<UMediaPlayerEditorSettings>()->ShowTextOverlays ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-458880"></a>

## SMediaPlayerEditorViewport::Construct::__anon8323ea730302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 87 · function

```
EVisibility SMediaPlayerEditorViewport::Construct::__anon8323ea730302()
```

Лямбда AST · строки 87–89

```
87 Захват лямбды — [this]
88 Возвращает (IsHovered() || HasMouseCapture()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-458881"></a>

## SMediaPlayerEditorViewport::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 158 · function

```
MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaPlayerEditorViewport::GetChannelMask() const
```

AST · строки 158–166

```
160 Если (Output.IsValid())
162   Возвращает Output->GetChannelMask()
165 Возвращает MediaPlayerEditor::MediaImage::ETextureChannelMask::RGBA
```

<a id="sym-458882"></a>

## SMediaPlayerEditorViewport::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 168 · function

```
void SMediaPlayerEditorViewport::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

AST · строки 168–174

```
170 Если (Output.IsValid())
172   Вызывает Output->SetChannelMask(InMask)
```

<a id="sym-458883"></a>

## SMediaPlayerEditorViewport::OnMouseButtonDoubleClick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 180 · function

```
FReply SMediaPlayerEditorViewport::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 180–188

```
182 Если (TSharedPtr<FUICommandList> Commands = CommandsWeak.Pin())
184   Вызывает Commands->TryExecuteAction(FMediaPlayerEditorCommands::Get().TogglePlayPauseMedia.ToSharedRef())
187 Возвращает FReply::Handled()
```

<a id="sym-458884"></a>

## SMediaPlayerEditorViewport::OnKeyDown

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 191 · function

```
FReply SMediaPlayerEditorViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 191–202

```
193 Если (TSharedPtr<FUICommandList> Commands = CommandsWeak.Pin())
195   Если (Commands->ProcessCommandBindings(InKeyEvent))
197     Возвращает FReply::Handled()
201 Возвращает FReply::Unhandled()
```

<a id="sym-458885"></a>

## SMediaPlayerEditorViewport::HandleMediaPlayerNameText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 208 · function

```
FText SMediaPlayerEditorViewport::HandleMediaPlayerNameText() const
```

AST · строки 208–225

```
210 Объявляет — FName PlayerName = MediaPlayer->GetPlayerName();
212 Если ((PlayerName == NAME_None) || MediaPlayer->GetUrl().IsEmpty())
214   Объявляет — const FName DesiredPlayerName = MediaPlayer->GetDesiredPlayerName();
216   Если (DesiredPlayerName == NAME_None)
218     Возвращает LOCTEXT("AutoPlayerName", "Auto")
221   Возвращает FText::FromName(DesiredPlayerName)
224 Возвращает FText::FromName(PlayerName)
```

<a id="sym-458886"></a>

## SMediaPlayerEditorViewport::HandleMediaPlayerStateText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 228 · function

```
FText SMediaPlayerEditorViewport::HandleMediaPlayerStateText() const
```

AST · строки 228–273

```
230 Если (MediaPlayer->HasError())
232   Возвращает LOCTEXT("StateOverlayError", "Error")
235 Если (MediaPlayer->IsBuffering())
237   Возвращает LOCTEXT("StateOverlayBuffering", "Buffering")
240 Если (MediaPlayer->IsPreparing())
242   Возвращает LOCTEXT("StateOverlayPreparing", "Preparing")
245 Если (!MediaPlayer->IsReady())
247   Возвращает LOCTEXT("StateOverlayStopped", "Not Ready")
250 Если (MediaPlayer->IsPaused())
252   Возвращает LOCTEXT("StateOverlayPaused", "Paused")
255 Если (MediaPlayer->IsPlaying())
257   Объявляет — float Rate = MediaPlayer->GetRate();
259   Если (Rate == 1.0f)
261     Возвращает LOCTEXT("StateOverlayPlaying", "Playing")
264   Если (Rate < 0.0f)
266     Возвращает FText::Format(LOCTEXT("StateOverlayReverseFormat", "Reverse ({0}x)"), FText::AsNumber(-Rate))
269   Возвращает FText::Format(LOCTEXT("StateOverlayForwardFormat", "Forward ({0}x)"), FText::AsNumber(Rate))
272 Возвращает LOCTEXT("StateOverlayReady", "Ready")
```

<a id="sym-458887"></a>

## SMediaPlayerEditorViewport::HandleMediaSourceNameText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 276 · function

```
FText SMediaPlayerEditorViewport::HandleMediaSourceNameText() const
```

AST · строки 276–286

```
278 Объявляет — const FText MediaName = MediaPlayer->GetMediaName();
280 Если (MediaName.IsEmpty())
282   Возвращает LOCTEXT("StateOverlayNoMedia", "No Media")
285 Возвращает MediaName
```

<a id="sym-458888"></a>

## SMediaPlayerEditorViewport::HandleNotificationText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 289 · function

```
FText SMediaPlayerEditorViewport::HandleNotificationText() const
```

AST · строки 289–317

```
291 Если (MediaPlayer->IsPlaying())
293   Если (MediaPlayer->GetNumTracks(EMediaPlayerTrack::Video) == 0)
295     Возвращает LOCTEXT("NoVideoTrackAvailable", "No video track available")
298   Объявляет — const int32 SelectedVideoTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video);
300   Если (SelectedVideoTrack == INDEX_NONE)
302     Возвращает LOCTEXT("NoVideoTrackSelected", "No video track selected")
305   Если (MediaPlayer->GetNumTrackFormats(EMediaPlayerTrack::Video, SelectedVideoTrack) == 0)
307     Возвращает LOCTEXT("NoVideoFormatsAvailable", "No video formats available")
310   Если (MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, SelectedVideoTrack) == INDEX_NONE)
312     Возвращает LOCTEXT("NoVideoFormatSelected", "No video format selected")
316 Возвращает FText::GetEmpty()
```

<a id="sym-458889"></a>

## SMediaPlayerEditorViewport::GetMediaBorderImage

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.cpp, строка 319 · function

```
const FSlateBrush * SMediaPlayerEditorViewport::GetMediaBorderImage() const
```

AST · строки 319–335

```
321 Если (const UMediaPlayerEditorSettings* Settings = GetDefault<UMediaPlayerEditorSettings>())
323   Выбор ветви — switch (Settings->MediaBackground)
325     Ветка EMediaPlayerEditorBackground::Checkered
326       Возвращает FCoreStyle::Get().GetBrush("ColorPicker.AlphaBackground")
328     Ветка default
330       Выходит из ближайшего цикла или switch — break;
334 Возвращает FCoreStyle::Get().GetBrush("BlackBrush")
```

<a id="sym-458890"></a>

## SMediaPlayerEditorViewport::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 22 · function

```
SMediaPlayerEditorViewport::SLATE_BEGIN_ARGS(SMediaPlayerEditorViewport)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-458891"></a>

## SMediaPlayerEditorViewport::SMediaPlayerEditorViewport

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 28 · prototype

```
SMediaPlayerEditorViewport::SMediaPlayerEditorViewport()
```

[Разбор связанной реализации](symbols-0459.md#sym-458876)

Комментарий исходника

```
Default constructor.
```

<a id="sym-458892"></a>

## SMediaPlayerEditorViewport::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 42 · prototype

```
void SMediaPlayerEditorViewport::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,UMediaTexture * InMediaTexture,const TSharedRef<ISlateStyle> & InStyle,bool bInIsSoundEnabled,TSharedPtr<FUICommandList> InCommands)
```

[Разбор связанной реализации](symbols-0459.md#sym-458877)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The UMediaPlayer asset to show the details for.
@param InMediaTexture The UMediaTexture asset to output video to. If nullptr then use our own.
@param InStyle The style set to use.
@param bInIsSoundEnabled If true then produce sound.
@param InCommands Command list for keybinds.
```

<a id="sym-458893"></a>

## SMediaPlayerEditorViewport::EnableMouseControl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 49 · function

```
void SMediaPlayerEditorViewport::EnableMouseControl(bool bIsEnabled)
```

Выполняет присваивание bIsMouseControlEnabled из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в bIsMouseControlEnabled значение bIsEnabled
```

<a id="sym-458894"></a>

## SMediaPlayerEditorViewport::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 54 · prototype

```
MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaPlayerEditorViewport::GetChannelMask() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458881)

Комментарий исходника

```
Returns the active mask.
```

<a id="sym-458895"></a>

## SMediaPlayerEditorViewport::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 63 · prototype

```
void SMediaPlayerEditorViewport::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

[Разбор связанной реализации](symbols-0459.md#sym-458882)

Комментарий исходника

```
Sets a channel-based mask for the image.

If only a single channel is displayed, it will show in greyscale.

@param InMask to display.
```

<a id="sym-458896"></a>

## SMediaPlayerEditorViewport::OnMouseButtonDoubleClick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 69 · prototype

```
FReply SMediaPlayerEditorViewport::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458883)

<a id="sym-458897"></a>

## SMediaPlayerEditorViewport::OnKeyDown

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 70 · prototype

```
FReply SMediaPlayerEditorViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458884)

<a id="sym-458898"></a>

## SMediaPlayerEditorViewport::HandleMediaPlayerNameText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 75 · prototype

```
FText SMediaPlayerEditorViewport::HandleMediaPlayerNameText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458885)

Комментарий исходника

```
Callback for getting the text of the player name overlay.
```

<a id="sym-458899"></a>

## SMediaPlayerEditorViewport::HandleMediaPlayerStateText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 78 · prototype

```
FText SMediaPlayerEditorViewport::HandleMediaPlayerStateText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458886)

Комментарий исходника

```
Callback for getting the text of the playback state overlay.
```

<a id="sym-458900"></a>

## SMediaPlayerEditorViewport::HandleMediaSourceNameText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 81 · prototype

```
FText SMediaPlayerEditorViewport::HandleMediaSourceNameText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458887)

Комментарий исходника

```
Callback for getting the text of the media source name overlay.
```

<a id="sym-458901"></a>

## SMediaPlayerEditorViewport::HandleNotificationText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 84 · prototype

```
FText SMediaPlayerEditorViewport::HandleNotificationText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458888)

Комментарий исходника

```
Callback for getting the text of the notification overlay.
```

<a id="sym-458902"></a>

## SMediaPlayerEditorViewport::GetMediaBorderImage

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerEditorViewport.h, строка 87 · prototype

```
const FSlateBrush * SMediaPlayerEditorViewport::GetMediaBorderImage() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458889)

Комментарий исходника

```
Returns the image used for the background of the media.
```

<a id="sym-458903"></a>

## SMediaPlayerSlider::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 9 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaPlayerSlider::Construct(const FArguments & InArgs,const TArrayView<TWeakObjectPtr<UMediaPlayer>> InMediaPlayers)
```

AST · строки 9–34

```
11 Вызывает MediaPlayerEntries.Reserve(InMediaPlayers.Num())
12 Перебор — for (const TWeakObjectPtr<UMediaPlayer>& MediaPlayerWeak : InMediaPlayers)
14   Если (MediaPlayerWeak.IsValid())
16     Вызывает MediaPlayerEntries.Emplace(MediaPlayerWeak)
20 Операция — ChildSlot [ SAssignNew(ScrubberSlider, SSlider) .IsEnabled_Raw(this, &SMediaPlayerSlider::DoesMediaPlayerSupportSeeking) .OnMouseCaptureBegin_Raw(this, &SMediaPlayerSlider::OnScrubBegin) .OnMouseCaptureEnd_Raw(this, &SMediaPlayerSlider::OnScrubEnd) .OnValueChanged_Raw(this, &SMediaPlayerSlider::Seek) .Value_Raw(this, &SMediaPlayerSlider::GetPlaybackPosition) .Visibility_Raw(this, &SMediaPlayerSlider::GetScrubberVisibility) .Orientation(Orient_Horizontal) .SliderBarColor(FLinearColor::Transparent) .Style(InArgs._Style) .PreventThrottling(true) ]
```

<a id="sym-458904"></a>

## SMediaPlayerSlider::DoesMediaPlayerSupportSeeking

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 37 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SMediaPlayerSlider::DoesMediaPlayerSupportSeeking() const
```

AST · строки 37–51

```
40 Перебор — for (const FMediaPlayerEntry& Entry : MediaPlayerEntries)
42   Если (const UMediaPlayer* MediaPlayer = Entry.MediaPlayerWeak.Get())
44     Если (MediaPlayer->SupportsSeeking())
46       Возвращает true
50 Возвращает false
```

<a id="sym-458905"></a>

## SMediaPlayerSlider::OnScrubBegin

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 53 · function

```
void SMediaPlayerSlider::OnScrubBegin()
```

AST · строки 53–76

```
55 Объявляет — TArray<UMediaPlayer*, TInlineAllocator<1>> MediaPlayers;
56 Вызывает MediaPlayers.Reserve(MediaPlayerEntries.Num())
58 Перебор — for (FMediaPlayerEntry& Entry : MediaPlayerEntries)
60   Если (UMediaPlayer* MediaPlayer = Entry.MediaPlayerWeak.Get())
62     Вызывает MediaPlayers.Add(MediaPlayer)
64     Записывает в Entry.ScrubValue значение static_cast<float>(FTimespan::Ratio(MediaPlayer->GetDisplayTime(), MediaPlayer->GetDuration()))
65     Записывает в Entry.LastScrubValue значение Entry.ScrubValue
67     Если (MediaPlayer->SupportsScrubbing())
69       Записывает в Entry.PreScrubRate значение MediaPlayer->GetRate()
70       Вызывает MediaPlayer->SetRate(0.0f)
75 Вызывает ScrubEvent.Broadcast(IMediaPlayerSlider::EScrubEventType::Begin, MediaPlayers, GetSliderValue())
```

<a id="sym-458906"></a>

## SMediaPlayerSlider::OnScrubEnd

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 78 · function

```
void SMediaPlayerSlider::OnScrubEnd()
```

AST · строки 78–103

```
80 Объявляет — TArray<UMediaPlayer*, TInlineAllocator<1>> MediaPlayers;
81 Вызывает MediaPlayers.Reserve(MediaPlayerEntries.Num())
83 Перебор — for (FMediaPlayerEntry& Entry : MediaPlayerEntries)
85   Если (UMediaPlayer* MediaPlayer = Entry.MediaPlayerWeak.Get())
87     Вызывает MediaPlayers.Add(MediaPlayer)
90     Если (Entry.LastScrubValue != Entry.ScrubValue && MediaPlayer->SupportsSeeking())
92       Вызывает MediaPlayer->Seek(MediaPlayer->GetDuration() * Entry.ScrubValue)
95     Если (MediaPlayer->SupportsScrubbing())
97       Вызывает MediaPlayer->SetRate(Entry.PreScrubRate)
102 Вызывает ScrubEvent.Broadcast(IMediaPlayerSlider::EScrubEventType::End, MediaPlayers, GetSliderValue())
```

<a id="sym-458907"></a>

## SMediaPlayerSlider::Seek

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 105 · function

```
void SMediaPlayerSlider::Seek(float InPlaybackPosition)
```

AST · строки 105–127

```
107 Объявляет — TArray<UMediaPlayer*, TInlineAllocator<1>> MediaPlayers;
108 Вызывает MediaPlayers.Reserve(MediaPlayerEntries.Num())
110 Перебор — for (FMediaPlayerEntry& Entry : MediaPlayerEntries)
112   Если (UMediaPlayer* MediaPlayer = Entry.MediaPlayerWeak.Get())
114     Вызывает MediaPlayers.Add(MediaPlayer)
116     Записывает в Entry.ScrubValue значение InPlaybackPosition
118     Если (!ScrubberSlider->HasMouseCapture() || MediaPlayer->SupportsScrubbing())
120       Вызывает MediaPlayer->Scrub(MediaPlayer->GetDuration() * InPlaybackPosition)
121       Записывает в Entry.LastScrubValue значение Entry.ScrubValue
126 Вызывает ScrubEvent.Broadcast(IMediaPlayerSlider::EScrubEventType::Update, MediaPlayers, InPlaybackPosition)
```

<a id="sym-458908"></a>

## SMediaPlayerSlider::GetPlaybackPosition

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 129 · function

```
float SMediaPlayerSlider::GetPlaybackPosition() const
```

AST · строки 129–154

```
133 Объявляет — const FMediaPlayerEntry* PlayerEntry = FindValidPlayerEntryForTrackType(EMediaPlayerTrack::Video);
134 Если (!PlayerEntry)
137   Записывает в PlayerEntry значение FindValidPlayerEntryForTrackType(EMediaPlayerTrack::Audio)
140 Если (PlayerEntry)
142   Если (ScrubberSlider->HasMouseCapture())
144     Возвращает PlayerEntry->ScrubValue
147   Если (const UMediaPlayer* MediaPlayer = PlayerEntry->MediaPlayerWeak.Get())
149     Возвращает static_cast<float>(FTimespan::Ratio(MediaPlayer->GetDisplayTime(), MediaPlayer->GetDuration()))
153 Возвращает 0.0f
```

<a id="sym-458909"></a>

## SMediaPlayerSlider::GetScrubberVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 156 · function

```
EVisibility SMediaPlayerSlider::GetScrubberVisibility() const
```

AST · строки 156–172

```
158 Объявляет — bool bIsActive = false;
159 Перебор — for (const FMediaPlayerEntry& Entry : MediaPlayerEntries)
161   Если (const UMediaPlayer* MediaPlayer = Entry.MediaPlayerWeak.Get())
163     Записывает в bIsActive значение (MediaPlayer->SupportsScrubbing() || MediaPlayer->SupportsSeeking())
164     Если (bIsActive)
166       Выходит из ближайшего цикла или switch — break;
171 Возвращает bIsActive ? EVisibility::Visible : VisibilityWhenInactive
```

<a id="sym-458910"></a>

## SMediaPlayerSlider::GetSliderValue

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 174 · function

```
float SMediaPlayerSlider::GetSliderValue() const
```

AST · строки 174–182

```
176 Если (ScrubberSlider.IsValid())
178   Возвращает ScrubberSlider->GetValue()
181 Возвращает 0.f
```

<a id="sym-458911"></a>

## SMediaPlayerSlider::SetSliderHandleColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 184 · function

```
void SMediaPlayerSlider::SetSliderHandleColor(const FSlateColor & InSliderColor)
```

AST · строки 184–190

```
186 Если (ScrubberSlider)
188   Вызывает ScrubberSlider->SetSliderHandleColor(InSliderColor)
```

<a id="sym-458912"></a>

## SMediaPlayerSlider::SetSliderBarColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 192 · function

```
void SMediaPlayerSlider::SetSliderBarColor(const FSlateColor & InSliderColor)
```

AST · строки 192–198

```
194 Если (ScrubberSlider)
196   Вызывает ScrubberSlider->SetSliderBarColor(InSliderColor)
```

<a id="sym-458913"></a>

## SMediaPlayerSlider::SetVisibleWhenInactive

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 200 · function

```
void SMediaPlayerSlider::SetVisibleWhenInactive(EVisibility InVisibility)
```

Выполняет присваивание VisibilityWhenInactive из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в VisibilityWhenInactive значение InVisibility
```

<a id="sym-458914"></a>

## SMediaPlayerSlider::GetScrubEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 205 · function

```
IMediaPlayerSlider::FScrubEvent::RegistrationType & SMediaPlayerSlider::GetScrubEvent()
```

Границы Ctags · строки 205–208

```
207 Возвращает ScrubEvent
```

<a id="sym-458915"></a>

## SMediaPlayerSlider::FindValidPlayerEntryForTrackType

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.cpp, строка 211 · function

```
const SMediaPlayerSlider::FMediaPlayerEntry * SMediaPlayerSlider::FindValidPlayerEntryForTrackType(EMediaPlayerTrack InTrackType) const
```

AST · строки 211–224

```
213 Перебор — for (const FMediaPlayerEntry& Entry : MediaPlayerEntries)
215   Если (const UMediaPlayer* MediaPlayer = Entry.MediaPlayerWeak.Get())
217     Если (MediaPlayer->GetNumTracks(InTrackType) > 0 && MediaPlayer->GetDuration() > FTimespan::Zero())
219       Возвращает &Entry
223 Возвращает nullptr
```

<a id="sym-458916"></a>

## SMediaPlayerSlider::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 22 · function

```
SMediaPlayerSlider::SLATE_BEGIN_ARGS(SMediaPlayerSlider)
```

AST · строки 22–25

```
23 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FSliderStyle>("Slider"))
24 Пустое тело функции.
```

<a id="sym-458917"></a>

## SMediaPlayerSlider::SLATE_STYLE_ARGUMENT

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 28 · prototype

```
SMediaPlayerSlider::SLATE_STYLE_ARGUMENT(FSliderStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The Slider style used to draw the scrubber.
```

<a id="sym-458918"></a>

## SMediaPlayerSlider::SetSliderHandleColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 35 · prototype

```
void SMediaPlayerSlider::SetSliderHandleColor(const FSlateColor & InSliderColor)
```

[Разбор связанной реализации](symbols-0459.md#sym-458911)

Комментарий исходника

```
~Begin IMediaPlayerSlider
```

<a id="sym-458919"></a>

## SMediaPlayerSlider::SetSliderBarColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 36 · prototype

```
void SMediaPlayerSlider::SetSliderBarColor(const FSlateColor & InSliderColor)
```

[Разбор связанной реализации](symbols-0459.md#sym-458912)

<a id="sym-458920"></a>

## SMediaPlayerSlider::SetVisibleWhenInactive

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 37 · prototype

```
void SMediaPlayerSlider::SetVisibleWhenInactive(EVisibility InVisibility)
```

[Разбор связанной реализации](symbols-0459.md#sym-458913)

<a id="sym-458921"></a>

## SMediaPlayerSlider::GetScrubEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 38 · prototype

```
FScrubEvent::RegistrationType & SMediaPlayerSlider::GetScrubEvent()
```

[Разбор связанной реализации](symbols-0459.md#sym-458914)

<a id="sym-458922"></a>

## SMediaPlayerSlider::DoesMediaPlayerSupportSeeking

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 42 · prototype

```
bool SMediaPlayerSlider::DoesMediaPlayerSupportSeeking() const
```

Реализация для этой записи пока не установлена.

<a id="sym-458923"></a>

## SMediaPlayerSlider::OnScrubBegin

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 43 · prototype

```
void SMediaPlayerSlider::OnScrubBegin()
```

[Разбор связанной реализации](symbols-0459.md#sym-458905)

<a id="sym-458924"></a>

## SMediaPlayerSlider::OnScrubEnd

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 44 · prototype

```
void SMediaPlayerSlider::OnScrubEnd()
```

[Разбор связанной реализации](symbols-0459.md#sym-458906)

<a id="sym-458925"></a>

## SMediaPlayerSlider::Seek

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 45 · prototype

```
void SMediaPlayerSlider::Seek(float InPlaybackPosition)
```

[Разбор связанной реализации](symbols-0459.md#sym-458907)

<a id="sym-458926"></a>

## SMediaPlayerSlider::GetPlaybackPosition

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 46 · prototype

```
float SMediaPlayerSlider::GetPlaybackPosition() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458908)

<a id="sym-458927"></a>

## SMediaPlayerSlider::GetScrubberVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 47 · prototype

```
EVisibility SMediaPlayerSlider::GetScrubberVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458909)

<a id="sym-458928"></a>

## SMediaPlayerSlider::GetSliderValue

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 48 · prototype

```
float SMediaPlayerSlider::GetSliderValue() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458910)

<a id="sym-458929"></a>

## SMediaPlayerSlider::FMediaPlayerEntry::FMediaPlayerEntry

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 66 · function

```
SMediaPlayerSlider::FMediaPlayerEntry::FMediaPlayerEntry(const TWeakObjectPtr<UMediaPlayer> & InMediaPlayerWeak)
```

AST · строки 66–66

```
66 Инициализирует — : MediaPlayerWeak(InMediaPlayerWeak)
66 Пустое тело функции.
```

<a id="sym-458930"></a>

## SMediaPlayerSlider::FindValidPlayerEntryForTrackType

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlayerSlider.h, строка 69 · prototype

```
const FMediaPlayerEntry * SMediaPlayerSlider::FindValidPlayerEntryForTrackType(EMediaPlayerTrack InTrackType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-458931"></a>

## SMediaPlaylistEditorDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorDetails.cpp, строка 16 · function

```
void SMediaPlaylistEditorDetails::Construct(const FArguments & InArgs,UMediaPlaylist & InMediaPlaylist,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 16–39

```
18 Записывает в MediaPlaylist значение &InMediaPlaylist
21 Объявляет — FDetailsViewArgs DetailsViewArgs;
23 Записывает в DetailsViewArgs.bAllowSearch значение true
24 Записывает в DetailsViewArgs.bHideSelectionTip значение true
25 Записывает в DetailsViewArgs.bLockable значение false
26 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
27 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
28 Записывает в DetailsViewArgs.bShowOptions значение true
29 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
32 Объявляет — TSharedPtr<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
33 Вызывает DetailsView->SetObject(MediaPlaylist)
35 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-458932"></a>

## SMediaPlaylistEditorDetails::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorDetails.h, строка 20 · function

```
SMediaPlaylistEditorDetails::SLATE_BEGIN_ARGS(SMediaPlaylistEditorDetails)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-458933"></a>

## SMediaPlaylistEditorDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorDetails.h, строка 32 · prototype

```
void SMediaPlaylistEditorDetails::Construct(const FArguments & InArgs,UMediaPlaylist & InMediaPlaylist,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458931)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlaylist The MediaPlaylist asset to show the details for.
@param InStyleSet The style set to use.
```

<a id="sym-458934"></a>

## SMediaPlaylistEditorMedia::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorMedia.cpp, строка 20 · function

```
void SMediaPlaylistEditorMedia::Construct(const FArguments & InArgs,UMediaPlaylist & InMediaPlaylist,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 20–50

```
22 Записывает в MediaPlaylist значение &InMediaPlaylist
25 Объявляет — FAssetPickerConfig AssetPickerConfig;
27 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMediaSource::StaticClass()->GetClassPathName())
28 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
29 Записывает в AssetPickerConfig.bAllowDragging значение false
30 Записывает в AssetPickerConfig.bAutohideSearchBar значение true
31 Записывает в AssetPickerConfig.bCanShowClasses значение false
32 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение true
33 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
34 Записывает в AssetPickerConfig.ThumbnailScale значение 0.1f
36 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP(this, &SMediaPlaylistEditorMedia::HandleAssetPickerAssetDoubleClicked)
39 Объявляет — auto& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
41 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ToolTipText(LOCTEXT("DoubleClickToAddToolTip", "Double-click a media source to add it to the play list.")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-458935"></a>

## SMediaPlaylistEditorMedia::HandleAssetPickerAssetDoubleClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorMedia.cpp, строка 55 · function

```
void SMediaPlaylistEditorMedia::HandleAssetPickerAssetDoubleClicked(const struct FAssetData & AssetData)
```

AST · строки 55–67

```
57 Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(AssetData.GetAsset());
59 Если (MediaSource != nullptr)
61   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMediaSourceTransaction", "Add Media Source to Playlist"));
63   Вызывает MediaPlaylist->PreEditChange(nullptr)
64   Вызывает MediaPlaylist->Add(MediaSource)
65   Вызывает MediaPlaylist->PostEditChange()
```

<a id="sym-458936"></a>

## SMediaPlaylistEditorMedia::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorMedia.h, строка 20 · function

```
SMediaPlaylistEditorMedia::SLATE_BEGIN_ARGS(SMediaPlaylistEditorMedia)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-458937"></a>

## SMediaPlaylistEditorMedia::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorMedia.h, строка 32 · prototype

```
void SMediaPlaylistEditorMedia::Construct(const FArguments & InArgs,UMediaPlaylist & InMediaPlaylist,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458934)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlaylist The MediaPlaylist asset to show the details for.
@param InStyleSet The style set to use.
```

<a id="sym-458938"></a>

## SMediaPlaylistEditorMedia::HandleAssetPickerAssetDoubleClicked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorMedia.h, строка 37 · prototype

```
void SMediaPlaylistEditorMedia::HandleAssetPickerAssetDoubleClicked(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0459.md#sym-458935)

Комментарий исходника

```
Callback for double-clicking an asset in the asset picker.
```

<a id="sym-458939"></a>

## SMediaPlaylistEditorTracks::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 21 · function

```
void SMediaPlaylistEditorTracks::Construct(const FArguments & InArgs,UMediaPlaylist * InMediaPlaylist,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 21–82

```
23 Записывает в MediaPlaylistPtr значение InMediaPlaylist
24 Записывает в bShowAddEntryButton значение InArgs._ShowAddEntryButton
26 Операция — ChildSlot .Padding(4.0f) [ SNew(SScrollBox) // Buttons to manipulate playlist. + SScrollBox::Slot() .Padding(2) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2) .HAlign(HAlign_Center) [ // Add button to add to the playlist. SNew(SButton) .ToolTipText(LOCTEXT("Add_ToolTip", "Add an entry to the playlist.")) .VAlign(VAlign_Center) .Visibility(this, &SMediaPlaylistEditorTracks::GetAddEntryButtonVisibility) .OnClicked_Lambda([this]() -> FReply { AddToPlaylist(); return FReply::Handled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] ] // Container for our media sources. + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Visibility(this, &SMediaPlaylistEditorTracks::GetSourcesContainerHeaderTextVisibility) .Text(this, &SMediaPlaylistEditorTracks::GetSourcesContainerHeaderText) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SourcesContainer, SVerticalBox) ] ] ]
80 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &SMediaPlaylistEditorTracks::OnObjectTransacted)
81 Вызывает RefreshPlaylist()
```

<a id="sym-458940"></a>

## SMediaPlaylistEditorTracks::Construct::__anon8e5580c00102

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 49 · function

```
FReply SMediaPlaylistEditorTracks::Construct::__anon8e5580c00102()
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [this]
50 Вызывает AddToPlaylist()
51 Возвращает FReply::Handled()
```

<a id="sym-458941"></a>

## SMediaPlaylistEditorTracks::~SMediaPlaylistEditorTracks

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 84 · function

```
SMediaPlaylistEditorTracks::~SMediaPlaylistEditorTracks()
```

Передаёт управление FCoreUObjectDelegates::OnObjectTransacted.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 84–88

```
87 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-458942"></a>

## SMediaPlaylistEditorTracks::RefreshPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 90 · function

```
void SMediaPlaylistEditorTracks::RefreshPlaylist()
```

AST · строки 90–170

```
92 Вызывает SourcesContainer->ClearChildren()
94 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
95 Если (MediaPlaylist != nullptr)
98   Цикл — for (int32 Index = 0; Index < MediaPlaylist->Num(); ++Index)
100     Объявляет — UMediaSource* MediaSource = MediaPlaylist->Get(Index);
102     Операция — SourcesContainer->AddSlot() .AutoHeight() .Padding(2) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2) .HAlign(HAlign_Left) [ // Add asset picker. SNew(SObjectPropertyEntryBox) .AllowedClass(UMediaSource::StaticClass()) .ObjectPath(this, &SMediaPlaylistEditorTracks::GetMediaSourcePath, Index) .OnObjectChanged(this, &SMediaPlaylistEditorTracks::OnMediaSourceChanged, Index) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) .HAlign(HAlign_Left) [ PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton( FExecuteAction::CreateLambda([this, Index]() { UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get(); if (MediaPlaylist != nullptr) { #if WITH_EDITOR FScopedTransaction Transaction(LOCTEXT("Array.InsertMediaSource", "Insert Media Source")); MediaPlaylist->Modify(); #endif MediaPlaylist->Insert(nullptr, Index); RefreshPlaylist(); } }), FExecuteAction::CreateLambda([this, Index]() { UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get(); if (MediaPlaylist != nullptr) { #if WITH_EDITOR FScopedTransaction Transaction(LOCTEXT("Array.RemoveMediaSource", "Remove Media Source")); MediaPlaylist->Modify(); #endif MediaPlaylist->RemoveAt(Index); RefreshPlaylist(); } }), FExecuteAction::CreateLambda([this, Index]() { UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get(); if (MediaPlaylist != nullptr) { #if WITH_EDITOR FScopedTransaction Transaction(LOCTEXT("Array.DuplicateMediaSource", "Duplicate Media Source")); MediaPlaylist->Modify(); #endif MediaPlaylist->Insert(MediaPlaylist->Get(Index), Index); RefreshPlaylist(); } })) ] ]
```

<a id="sym-458943"></a>

## SMediaPlaylistEditorTracks::RefreshPlaylist::__anon8e5580c00202

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 128 · function

```
SMediaPlaylistEditorTracks::RefreshPlaylist::__anon8e5580c00202()
```

Лямбда AST · строки 128–139

```
127 Захват лямбды — [this, Index]
129 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
130 Если (MediaPlaylist != nullptr)
132   Ветка препроцессора — #if WITH_EDITOR
133     Объявляет — FScopedTransaction Transaction(LOCTEXT("Array.InsertMediaSource", "Insert Media Source"));
134     Вызывает MediaPlaylist->Modify()
136   Вызывает MediaPlaylist->Insert(nullptr, Index)
137   Вызывает RefreshPlaylist()
```

<a id="sym-458944"></a>

## SMediaPlaylistEditorTracks::RefreshPlaylist::__anon8e5580c00302

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 141 · function

```
SMediaPlaylistEditorTracks::RefreshPlaylist::__anon8e5580c00302()
```

Лямбда AST · строки 141–152

```
140 Захват лямбды — [this, Index]
142 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
143 Если (MediaPlaylist != nullptr)
145   Ветка препроцессора — #if WITH_EDITOR
146     Объявляет — FScopedTransaction Transaction(LOCTEXT("Array.RemoveMediaSource", "Remove Media Source"));
147     Вызывает MediaPlaylist->Modify()
149   Вызывает MediaPlaylist->RemoveAt(Index)
150   Вызывает RefreshPlaylist()
```

<a id="sym-458945"></a>

## SMediaPlaylistEditorTracks::RefreshPlaylist::__anon8e5580c00402

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 154 · function

```
SMediaPlaylistEditorTracks::RefreshPlaylist::__anon8e5580c00402()
```

Лямбда AST · строки 154–165

```
153 Захват лямбды — [this, Index]
155 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
156 Если (MediaPlaylist != nullptr)
158   Ветка препроцессора — #if WITH_EDITOR
159     Объявляет — FScopedTransaction Transaction(LOCTEXT("Array.DuplicateMediaSource", "Duplicate Media Source"));
160     Вызывает MediaPlaylist->Modify()
162   Вызывает MediaPlaylist->Insert(MediaPlaylist->Get(Index), Index)
163   Вызывает RefreshPlaylist()
```

<a id="sym-458946"></a>

## SMediaPlaylistEditorTracks::AddToPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 172 · function

```
void SMediaPlaylistEditorTracks::AddToPlaylist()
```

AST · строки 172–184

```
174 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
175 Если (MediaPlaylist != nullptr)
177   Ветка препроцессора — #if WITH_EDITOR
178     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddToPlaylist", "Add Media Source"));
179     Вызывает MediaPlaylist->Modify()
181   Вызывает MediaPlaylist->Insert(nullptr, MediaPlaylist->Num())
182   Вызывает RefreshPlaylist()
```

<a id="sym-458947"></a>

## SMediaPlaylistEditorTracks::GetMediaSourcePath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 186 · function

```
FString SMediaPlaylistEditorTracks::GetMediaSourcePath(int32 Index) const
```

AST · строки 186–201

```
188 Объявляет — FString Path;
190 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
191 Если (MediaPlaylist != nullptr)
193   Объявляет — UMediaSource* MediaSource = MediaPlaylist->Get(Index);
194   Если (MediaSource != nullptr)
196     Записывает в Path значение MediaSource->GetPathName()
200 Возвращает Path
```

<a id="sym-458948"></a>

## SMediaPlaylistEditorTracks::OnMediaSourceChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 203 · function

```
void SMediaPlaylistEditorTracks::OnMediaSourceChanged(const FAssetData & AssetData,int32 Index)
```

AST · строки 203–215

```
205 Объявляет — UMediaPlaylist* MediaPlaylist = MediaPlaylistPtr.Get();
206 Если (MediaPlaylist != nullptr)
208   Объявляет — UMediaSource* MediaSource = Cast<UMediaSource>(AssetData.GetAsset());
209   Ветка препроцессора — #if WITH_EDITOR
210     Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeMediaSource", "Change Media Source"));
211     Вызывает MediaPlaylist->Modify()
213   Вызывает MediaPlaylist->Replace(Index, MediaSource)
```

<a id="sym-458949"></a>

## SMediaPlaylistEditorTracks::OnObjectTransacted

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 217 · function

```
void SMediaPlaylistEditorTracks::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 217–223

```
219 Если (Object == MediaPlaylistPtr.Get())
221   Вызывает RefreshPlaylist()
```

<a id="sym-458950"></a>

## SMediaPlaylistEditorTracks::GetAddEntryButtonVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 225 · function

```
EVisibility SMediaPlaylistEditorTracks::GetAddEntryButtonVisibility() const
```

AST · строки 225–228

```
227 Возвращает bShowAddEntryButton && MediaPlaylistPtr.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-458951"></a>

## SMediaPlaylistEditorTracks::GetSourcesContainerHeaderTextVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 230 · function

```
EVisibility SMediaPlaylistEditorTracks::GetSourcesContainerHeaderTextVisibility() const
```

AST · строки 230–244

```
232 Объявляет — TStrongObjectPtr<UMediaPlaylist> MediaPlaylistPinned = MediaPlaylistPtr.Pin();
233 Если (!MediaPlaylistPinned)
235   Возвращает EVisibility::Visible
238 Если (MediaPlaylistPinned->Num() == 0)
240   Возвращает EVisibility::Visible
243 Возвращает EVisibility::Collapsed
```

<a id="sym-458952"></a>

## SMediaPlaylistEditorTracks::GetSourcesContainerHeaderText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaPlaylistEditorTracks.cpp, строка 246 · function

```
FText SMediaPlaylistEditorTracks::GetSourcesContainerHeaderText() const
```

AST · строки 246–260

```
248 Объявляет — TStrongObjectPtr<UMediaPlaylist> MediaPlaylistPinned = MediaPlaylistPtr.Pin();
249 Если (!MediaPlaylistPinned)
251   Возвращает LOCTEXT("MissingPlaylistText", "No playlist source selected.")
254 Если (MediaPlaylistPinned->Num() == 0)
256   Возвращает LOCTEXT("EmptyPlaylistText", "Selected playlist source is empty.")
259 Возвращает FText()
```

<a id="sym-458953"></a>

## SMediaSourceEditorDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceEditorDetails.cpp, строка 12 · function

```
void SMediaSourceEditorDetails::Construct(const FArguments & InArgs,UMediaSource & InMediaSource,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 12–35

```
14 Записывает в MediaSource значение &InMediaSource
17 Объявляет — FDetailsViewArgs DetailsViewArgs;
19 Записывает в DetailsViewArgs.bAllowSearch значение true
20 Записывает в DetailsViewArgs.bHideSelectionTip значение true
21 Записывает в DetailsViewArgs.bLockable значение false
22 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
23 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
24 Записывает в DetailsViewArgs.bShowOptions значение true
25 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
28 Объявляет — TSharedPtr<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
29 Вызывает DetailsView->SetObject(MediaSource)
31 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-458954"></a>

## SMediaSourceEditorDetails::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceEditorDetails.h, строка 19 · function

```
SMediaSourceEditorDetails::SLATE_BEGIN_ARGS(SMediaSourceEditorDetails)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-458955"></a>

## SMediaSourceEditorDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceEditorDetails.h, строка 31 · prototype

```
void SMediaSourceEditorDetails::Construct(const FArguments & InArgs,UMediaSource & InMediaSource,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458953)

Комментарий исходника

```
Construct this widget.

@param InArgs		The declaration data for this widget.
@param InMediaSource	The MediaSource to show the details for.
@param InStyleSet	The style set to use.
```

<a id="sym-458956"></a>

## FMediaSourceTableEntry::FMediaSourceTableEntry

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceTableRow.h, строка 30 · function

```
FMediaSourceTableEntry::FMediaSourceTableEntry(int32 InIndex,UMediaSource * InMediaSource)
```

AST · строки 30–33

```
31 Инициализирует — : Index(InIndex) , MediaSource(InMediaSource)
33 Пустое тело функции.
```

<a id="sym-458957"></a>

## SMediaSourceTableRow::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceTableRow.h, строка 45 · function

```
SMediaSourceTableRow::SLATE_BEGIN_ARGS(SMediaSourceTableRow)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-458958"></a>

## SMediaSourceTableRow::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceTableRow.h, строка 59 · function

```
void SMediaSourceTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 59–69

```
61 Вызывает check(InArgs._Entry.IsValid())
62 Вызывает check(InArgs._Style.IsValid())
64 Записывает в Entry значение InArgs._Entry
65 Записывает в Opened значение InArgs._Opened
66 Записывает в Style значение InArgs._Style
68 Вызывает SMultiColumnTableRow<TSharedPtr<FMediaSourceTableEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-458959"></a>

## SMediaSourceTableRow::GenerateWidgetForColumn

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Private/Widgets/SMediaSourceTableRow.h, строка 76 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SMediaSourceTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 76–114

```
78 Если (ColumnName == "Icon")
80   Если (Opened.Get(false))
82     Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Style->GetBrush("MediaPlayerEditor.MediaSourceOpened")) ]
91 Иначе
91   Если (ColumnName == "Index")
93     Возвращает SNew(STextBlock) .Text(FText::AsNumber(Entry->Index))
96   Иначе
96     Если (ColumnName == "Source")
98       Если (Entry->MediaSource.IsValid())
100         Возвращает SNew(STextBlock) .Text(FText::FromName(Entry->MediaSource->GetFName()))
104     Иначе
104       Если (ColumnName == "Type")
106         Если (Entry->MediaSource.IsValid())
108           Возвращает SNew(STextBlock) .Text(Entry->MediaSource->GetClass()->GetDisplayNameText())
113 Возвращает SNullWidget::NullWidget
```

<a id="sym-458960"></a>

## UAssetDefinition_MediaSource::GetAssetDisplayName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetDefinition/AssetDefinition_MediaSource.h, строка 15 · function

```
FText UAssetDefinition_MediaSource::GetAssetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FText::GetEmpty()
```

<a id="sym-458961"></a>

## UAssetDefinition_MediaSource::GetAssetColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetDefinition/AssetDefinition_MediaSource.h, строка 16 · function

```
FLinearColor UAssetDefinition_MediaSource::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает FColor::White
```

<a id="sym-458962"></a>

## UAssetDefinition_MediaSource::GetAssetClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetDefinition/AssetDefinition_MediaSource.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MediaSource::GetAssetClass() const
```

Возвращает результат UMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UMediaSource::StaticClass()
```

<a id="sym-458963"></a>

## UAssetDefinition_MediaSource::OpenAssets

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetDefinition/AssetDefinition_MediaSource.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_MediaSource::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458262)

<a id="sym-458964"></a>

## FMediaSourceActions::CanFilter

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 24 · prototype

```
UE_API bool FMediaSourceActions::CanFilter()
```

[Разбор связанной реализации](symbols-0459.md#sym-458275)

<a id="sym-458965"></a>

## FMediaSourceActions::GetAssetDescription

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 25 · prototype

```
UE_API FText FMediaSourceActions::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458276)

<a id="sym-458966"></a>

## FMediaSourceActions::GetCategories

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 26 · prototype

```
UE_API uint32 FMediaSourceActions::GetCategories()
```

[Разбор связанной реализации](symbols-0459.md#sym-458277)

<a id="sym-458967"></a>

## FMediaSourceActions::GetName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 27 · prototype

```
UE_API FText FMediaSourceActions::GetName() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458278)

<a id="sym-458968"></a>

## FMediaSourceActions::GetSupportedClass

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 28 · prototype

```
UE_API UClass * FMediaSourceActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458279)

<a id="sym-458969"></a>

## FMediaSourceActions::GetTypeColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 29 · prototype

```
UE_API FColor FMediaSourceActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458280)

<a id="sym-458970"></a>

## FMediaSourceActions::GetThumbnailOverlay

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 30 · prototype

```
UE_API TSharedPtr<class SWidget> FMediaSourceActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458281)

<a id="sym-458971"></a>

## FMediaSourceActions::OpenAssetEditor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/AssetTools/MediaSourceActions.h, строка 32 · prototype

```
UE_API void FMediaSourceActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0459.md#sym-458282)

<a id="sym-458972"></a>

## IMediaPlayerSlider::SetSliderHandleColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 21 · prototype

```
void IMediaPlayerSlider::SetSliderHandleColor(const FSlateColor & InSliderColor)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458973"></a>

## IMediaPlayerSlider::SetSliderBarColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 24 · prototype

```
void IMediaPlayerSlider::SetSliderBarColor(const FSlateColor & InSliderColor)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458974"></a>

## IMediaPlayerSlider::SetVisibleWhenInactive

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 27 · prototype

```
void IMediaPlayerSlider::SetVisibleWhenInactive(EVisibility InVisibility)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458975"></a>

## IMediaPlayerSlider::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 40 · prototype

```
IMediaPlayerSlider::DECLARE_MULTICAST_DELEGATE_ThreeParams(FScrubEvent,EScrubEventType,TConstArrayView<UMediaPlayer * >,float)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FScrubEvent,EScrubEventType,TConstArrayView<UMediaPlayer * >,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-458976"></a>

## IMediaPlayerEditorModule::GetStyle

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 55 · prototype

```
TSharedPtr<ISlateStyle> IMediaPlayerEditorModule::GetStyle()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458977"></a>

## IMediaPlayerEditorModule::CreateMediaPlayerSliderWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 64 · prototype

```
TSharedRef<IMediaPlayerSlider> IMediaPlayerEditorModule::CreateMediaPlayerSliderWidget(UMediaPlayer * InMediaPlayer,const FSliderStyle & InStyle=FCoreStyle::Get ().GetWidgetStyle<FSliderStyle> ("Slider"))
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458978"></a>

## IMediaPlayerEditorModule::CreateMediaPlayerSliderWidget

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/MediaPlayerEditorModule.h, строка 72 · prototype

```
TSharedRef<IMediaPlayerSlider> IMediaPlayerEditorModule::CreateMediaPlayerSliderWidget(const TArrayView<TWeakObjectPtr<UMediaPlayer>> InMediaPlayers,const FSliderStyle & InStyle=FCoreStyle::Get ().GetWidgetStyle<FSliderStyle> ("Slider"))
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-458979"></a>

## FMediaPlayerEditorCommands::GetExternal

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Models/MediaPlayerEditorCommands.h, строка 17 · prototype

```
UE_API const FMediaPlayerEditorCommands & FMediaPlayerEditorCommands::GetExternal()
```

[Разбор связанной реализации](symbols-0459.md#sym-458430)

<a id="sym-458980"></a>

## FMediaPlayerEditorCommands::FMediaPlayerEditorCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Models/MediaPlayerEditorCommands.h, строка 20 · function

```
FMediaPlayerEditorCommands::FMediaPlayerEditorCommands()
```

AST · строки 20–22

```
21 Инициализирует — : TCommands<FMediaPlayerEditorCommands>("MediaPlayerEditor", NSLOCTEXT("Contexts", "MediaPlayerEditor", "MediaPlayer Editor"), NAME_None, "MediaPlayerEditorStyle")
22 Пустое тело функции.
```

<a id="sym-458981"></a>

## FMediaPlayerEditorCommands::RegisterCommands

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Models/MediaPlayerEditorCommands.h, строка 28 · prototype

```
void FMediaPlayerEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0459.md#sym-458431)

<a id="sym-458982"></a>

## MediaPlayerEditor::MediaImage::ENUM_CLASS_FLAGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 31 · prototype

```
MediaPlayerEditor::MediaImage::ENUM_CLASS_FLAGS(ETextureChannelMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-458983"></a>

## SMediaImage::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 38 · function

```
SMediaImage::SLATE_BEGIN_ARGS(SMediaImage)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-458984"></a>

## SMediaImage::SLATE_ATTRIBUTE

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 39 · prototype

```
SMediaImage::SLATE_ATTRIBUTE(FVector2D,BrushImageSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-458985"></a>

## SMediaImage::SMediaImage

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 45 · prototype

```
UE_API SMediaImage::SMediaImage()
```

[Разбор связанной реализации](symbols-0459.md#sym-458683)

Комментарий исходника

```
Default constructor.
```

<a id="sym-458986"></a>

## SMediaImage::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 55 · prototype

```
UE_API void SMediaImage::Construct(const FArguments & InArgs,UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0459.md#sym-458684)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InTexture The source texture to render if any
```

<a id="sym-458987"></a>

## SMediaImage::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 64 · prototype

```
UE_API void SMediaImage::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458686)

Комментарий исходника

```
Tick this widget

@param InAllottedGeometry Geometry of the widget.
@param InCurrentTime CurrentTime of the engine.
@param InDeltaTime Deltatime since last frame.
```

<a id="sym-458988"></a>

## SMediaImage::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 69 · prototype

```
UE_API MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaImage::GetChannelMask() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458687)

Комментарий исходника

```
Returns the active mask.
```

<a id="sym-458989"></a>

## SMediaImage::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImage.h, строка 78 · prototype

```
UE_API void SMediaImage::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

[Разбор связанной реализации](symbols-0459.md#sym-458688)

Комментарий исходника

```
Sets a channel-based mask for the image.

If only a single channel is displayed, it will show in greyscale.

@param InMask to display.
```

<a id="sym-458990"></a>

## SMediaImageTextureChannelToggle::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 22 · function

```
SMediaImageTextureChannelToggle::SLATE_BEGIN_ARGS(SMediaImageTextureChannelToggle)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-458991"></a>

## SMediaImageTextureChannelToggle::SLATE_END_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 25 · prototype

```
SMediaImageTextureChannelToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-458992"></a>

## SMediaImageTextureChannelToggle::GetChannelButtonBackgroundColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 40 · prototype

```
FSlateColor SMediaImageTextureChannelToggle::GetChannelButtonBackgroundColor() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458690)

<a id="sym-458993"></a>

## SMediaImageTextureChannelToggle::GetChannelButtonForegroundColor

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 42 · prototype

```
FSlateColor SMediaImageTextureChannelToggle::GetChannelButtonForegroundColor() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458691)

<a id="sym-458994"></a>

## SMediaImageTextureChannelToggle::OnGetChannelButtonCheckState

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 44 · prototype

```
ECheckBoxState SMediaImageTextureChannelToggle::OnGetChannelButtonCheckState() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458692)

<a id="sym-458995"></a>

## SMediaImageTextureChannelToggle::IsChannelButtonEnabled

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 46 · prototype

```
bool SMediaImageTextureChannelToggle::IsChannelButtonEnabled() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458693)

<a id="sym-458996"></a>

## SMediaImageTextureChannelToggle::OnChannelButtonCheckStateChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaImageTextureChannelToggle.h, строка 48 · prototype

```
void SMediaImageTextureChannelToggle::OnChannelButtonCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0459.md#sym-458694)

<a id="sym-458997"></a>

## SMediaPlayerEditorMediaDetails::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorMediaDetails.h, строка 23 · function

```
SMediaPlayerEditorMediaDetails::SLATE_BEGIN_ARGS(SMediaPlayerEditorMediaDetails)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-458998"></a>

## SMediaPlayerEditorMediaDetails::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorMediaDetails.h, строка 37 · prototype

```
UE_API void SMediaPlayerEditorMediaDetails::Construct(const FArguments & InArgs,UMediaPlayer * InMediaPlayer,UMediaTexture * InMediaTexture,FName InTextStyleName=NAME_None)
```

[Разбор связанной реализации](symbols-0459.md#sym-458743)

Комментарий исходника

```
Construct this widget.

@param InArgs			The declaration data for this widget.
@param InMediaPlayer		The MediaPlayer to show the details for.
@param InMediaTexture	The MediaTexture to show the details for.
@param InTextStyleName	The text style name to use.
```

<a id="sym-458999"></a>

## SMediaPlayerEditorMediaDetails::Tick

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorMediaDetails.h, строка 40 · prototype

```
UE_API void SMediaPlayerEditorMediaDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0459.md#sym-458744)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-459000"></a>

## SMediaPlayerEditorMediaDetails::GetMediaPlayer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorMediaDetails.h, строка 44 · prototype

```
UE_API UMediaPlayer * SMediaPlayerEditorMediaDetails::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458745)

Комментарий исходника

```
Accessor for media player.
```

