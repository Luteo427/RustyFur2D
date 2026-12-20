# Записи 110001–111000

[По модулям](README.md) · [Предыдущий том](symbols-0110.md) · [Следующий том](symbols-0112.md)

<a id="sym-110001"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::OnBeginPIE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.cpp, строка 253 · function

```
void UE::Cameras::FGameplayCamerasLiveEditManager::OnBeginPIE(const bool bSimulate)
```

AST · строки 253–294

```
255 Объявляет — using namespace Internal;
257 Объявляет — const UGameplayCamerasSettings* Settings = GetDefault<UGameplayCamerasSettings>();
258 Если (!Settings->bAutoBuildInPIE)
260   Завершает вызов без значения
263 Объявляет — TArray<UCameraRigAsset*> CameraRigsToBuild;
264 Объявляет — const int32 NumCameraRigs = TCameraObjectBuilderUtil<UCameraRigAsset>::Gather(CameraRigsToBuild);
266 Объявляет — TArray<UCameraShakeAsset*> CameraShakesToBuild;
267 Объявляет — const int32 NumCameraShakes = TCameraObjectBuilderUtil<UCameraShakeAsset>::Gather(CameraShakesToBuild);
269 Объявляет — TArray<UCameraAsset*> CamerasToBuild;
270 Объявляет — const int32 NumCameras = TCameraObjectBuilderUtil<UCameraAsset>::Gather(CamerasToBuild);
272 Объявляет — const int32 NumCameraObjects = (NumCameras + NumCameraRigs + NumCameraShakes);
273 Объявляет — const int32 NumCameraObjectsToBuild = (CamerasToBuild.Num() + CameraRigsToBuild.Num() + CameraShakesToBuild.Num());
274 Если (NumCameraObjectsToBuild > 0)
276   Объявляет — const double BuildStartTime = FPlatformTime::Seconds();
278   Вызывает TCameraObjectBuilderUtil<UCameraRigAsset>::Build(CameraRigsToBuild)
279   Вызывает TCameraObjectBuilderUtil<UCameraShakeAsset>::Build(CameraShakesToBuild)
280   Вызывает TCameraObjectBuilderUtil<UCameraAsset>::Build(CamerasToBuild)
282   Объявляет — const double BuildEndTime = FPlatformTime::Seconds();
283   Вызывает UE_LOGF(LogCameraSystemEditor, Log, "Built %d/%d camera objects in %d ms", NumCameraObjectsToBuild, NumCameraObjects, (int32)((BuildEndTime - BuildStartTime) * 1000))
288 Иначе
290   Вызывает UE_LOGF(LogCameraSystemEditor, Log, "No camera objects needed building (inspected %d objects)", NumCameraObjects)
```

<a id="sym-110002"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::FGameplayCamerasLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 19 · prototype

```
UE::Cameras::FGameplayCamerasLiveEditManager::FGameplayCamerasLiveEditManager()
```

[Разбор связанной реализации](symbols-0110.md#sym-109984)

<a id="sym-110003"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::~FGameplayCamerasLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 20 · prototype

```
UE::Cameras::FGameplayCamerasLiveEditManager::~FGameplayCamerasLiveEditManager()
```

[Разбор связанной реализации](symbols-0110.md#sym-109985)

<a id="sym-110004"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::CanRunInEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 25 · prototype

```
bool UE::Cameras::FGameplayCamerasLiveEditManager::CanRunInEditor() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109986)

Комментарий исходника

```
IGameplayCamerasLiveEditManager interface
```

<a id="sym-110005"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 26 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostBuildAsset(const UPackage * InAssetPackage) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109987)

<a id="sym-110006"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::AddListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 27 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::AddListener(const UPackage * InAssetPackage,IGameplayCamerasLiveEditListener * Listener)
```

[Разбор связанной реализации](symbols-0110.md#sym-109988)

<a id="sym-110007"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 28 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener(const UPackage * InAssetPackage,IGameplayCamerasLiveEditListener * Listener)
```

[Разбор связанной реализации](symbols-0110.md#sym-109989)

<a id="sym-110008"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 29 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::NotifyPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109990)

<a id="sym-110009"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::AddListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 30 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::AddListener(const UCameraNode * InCameraNode,IGameplayCamerasLiveEditListener * Listener)
```

[Разбор связанной реализации](symbols-0110.md#sym-109991)

<a id="sym-110010"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 31 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener(const UCameraNode * InCameraNode,IGameplayCamerasLiveEditListener * Listener)
```

[Разбор связанной реализации](symbols-0110.md#sym-109992)

<a id="sym-110011"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 32 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveListener(IGameplayCamerasLiveEditListener * Listener)
```

[Разбор связанной реализации](symbols-0110.md#sym-109993)

<a id="sym-110012"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::OnPostGarbageCollection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 36 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::OnPostGarbageCollection()
```

[Разбор связанной реализации](symbols-0110.md#sym-109994)

<a id="sym-110013"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::OnBeginPIE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 37 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::OnBeginPIE(const bool bSimulate)
```

[Разбор связанной реализации](symbols-0111.md#sym-110001)

<a id="sym-110014"></a>

## UE::Cameras::FGameplayCamerasLiveEditManager::RemoveGarbage

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/GameplayCamerasLiveEditManager.h, строка 39 · prototype

```
void UE::Cameras::FGameplayCamerasLiveEditManager::RemoveGarbage()
```

[Разбор связанной реализации](symbols-0110.md#sym-109995)

<a id="sym-110015"></a>

## UE::Cameras::FAssetTypeMenuOverlayHelper::CreateMenuOverlay

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/AssetTypeMenuOverlayHelper.cpp, строка 14 · function

```
TSharedRef<SWidget> UE::Cameras::FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UClass * InAssetType)
```

AST · строки 14–35

```
16 Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("CameraAssetType", "Asset Type: ")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ FEditorClassUtils::GetSourceLink(InAssetType) ];
34 Возвращает MenuOverlayBox
```

<a id="sym-110016"></a>

## UE::Cameras::FAssetTypeMenuOverlayHelper::CreateMenuOverlay

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/AssetTypeMenuOverlayHelper.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::Cameras::FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UClass * InAssetType)
```

[Разбор связанной реализации](symbols-0111.md#sym-110015)

<a id="sym-110017"></a>

## UE::Cameras::FCameraDirectorClassFilter::FCameraDirectorClassFilter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 23 · function

```
UE::Cameras::FCameraDirectorClassFilter::FCameraDirectorClassFilter()
```

AST · строки 23–27

```
25 Вызывает AllowedClasses.Add(UCameraDirector::StaticClass())
26 Записывает в DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated
```

<a id="sym-110018"></a>

## UE::Cameras::FCameraDirectorClassFilter::IsClassAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 29 · function

```
bool UE::Cameras::FCameraDirectorClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 29–34

```
31 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-110019"></a>

## UE::Cameras::FCameraDirectorClassFilter::IsUnloadedClassAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 36 · function

```
bool UE::Cameras::FCameraDirectorClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 36–41

```
38 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-110020"></a>

## UE::Cameras::FCameraDirectorClassPicker::FCameraDirectorClassPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 44 · function

```
UE::Cameras::FCameraDirectorClassPicker::FCameraDirectorClassPicker()
```

AST · строки 44–48

```
46 Вызывает CommonCameraDirectorClasses.Add(UBlueprintCameraDirector::StaticClass())
47 Вызывает CommonCameraDirectorClasses.Add(USingleCameraDirector::StaticClass())
```

<a id="sym-110021"></a>

## UE::Cameras::FCameraDirectorClassPicker::AddCommonCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 50 · function

```
void UE::Cameras::FCameraDirectorClassPicker::AddCommonCameraDirector(TSubclassOf<UCameraDirector> InClass)
```

Передаёт управление CommonCameraDirectorClasses.Add с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает CommonCameraDirectorClasses.Add(InClass)
```

<a id="sym-110022"></a>

## UE::Cameras::FCameraDirectorClassPicker::ResetCommonCameraDirectors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 55 · function

```
void UE::Cameras::FCameraDirectorClassPicker::ResetCommonCameraDirectors()
```

Передаёт управление CommonCameraDirectorClasses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает CommonCameraDirectorClasses.Reset()
```

<a id="sym-110023"></a>

## UE::Cameras::FCameraDirectorClassPicker::PickCameraDirectorClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.cpp, строка 60 · function

```
bool UE::Cameras::FCameraDirectorClassPicker::PickCameraDirectorClass(TSubclassOf<UCameraDirector> & OutChosenClass)
```

AST · строки 60–81

```
62 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
64 Объявляет — FClassViewerInitializationOptions Options;
65 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
66 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
67 Записывает в Options.bShowNoneOption значение true
68 Вызывает Options.ExtraPickerCommonClasses.Append(CommonCameraDirectorClasses)
70 Объявляет — TSharedPtr<FCameraDirectorClassFilter> Filter = MakeShareable(new FCameraDirectorClassFilter);
71 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
73 Объявляет — UClass* ChosenClass = nullptr;
74 Объявляет — const FText TitleText = LOCTEXT("CameraDirectorPicker", "Pick Camera Director Type");
75 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UCameraDirector::StaticClass());
76 Если (bPressedOk)
78   Записывает в OutChosenClass значение ChosenClass
80 Возвращает bPressedOk
```

<a id="sym-110024"></a>

## UE::Cameras::FCameraDirectorClassPicker::FCameraDirectorClassPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.h, строка 17 · prototype

```
UE::Cameras::FCameraDirectorClassPicker::FCameraDirectorClassPicker()
```

[Разбор связанной реализации](symbols-0111.md#sym-110020)

<a id="sym-110025"></a>

## UE::Cameras::FCameraDirectorClassPicker::AddCommonCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.h, строка 19 · prototype

```
void UE::Cameras::FCameraDirectorClassPicker::AddCommonCameraDirector(TSubclassOf<UCameraDirector> InClass)
```

[Разбор связанной реализации](symbols-0111.md#sym-110021)

<a id="sym-110026"></a>

## UE::Cameras::FCameraDirectorClassPicker::ResetCommonCameraDirectors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.h, строка 20 · prototype

```
void UE::Cameras::FCameraDirectorClassPicker::ResetCommonCameraDirectors()
```

[Разбор связанной реализации](symbols-0111.md#sym-110022)

<a id="sym-110027"></a>

## UE::Cameras::FCameraDirectorClassPicker::PickCameraDirectorClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Helpers/CameraDirectorClassPicker.h, строка 22 · prototype

```
bool UE::Cameras::FCameraDirectorClassPicker::PickCameraDirectorClass(TSubclassOf<UCameraDirector> & OutChosenClass)
```

[Разбор связанной реализации](symbols-0111.md#sym-110023)

<a id="sym-110028"></a>

## UE::Cameras::IGameplayCamerasFamily::CreateFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/IGameplayCamerasFamily.cpp, строка 15 · function

```
TSharedPtr<IGameplayCamerasFamily> UE::Cameras::IGameplayCamerasFamily::CreateFamily(UObject * InAsset)
```

AST · строки 15–37

```
17 Если (!ensure(InAsset))
19   Возвращает nullptr
22 Объявляет — UClass* AssetType = InAsset->GetClass();
23 Если (AssetType == UCameraAsset::StaticClass())
25   Возвращает MakeShared<FCameraAssetFamily>(CastChecked<UCameraAsset>(InAsset))
27 Иначе
27   Если (AssetType == UCameraRigAsset::StaticClass())
29     Возвращает MakeShared<FCameraRigAssetFamily>(CastChecked<UCameraRigAsset>(InAsset))
31   Иначе
31     Если (AssetType == UCameraRigProxyAsset::StaticClass())
33       Возвращает MakeShared<FCameraRigProxyAssetFamily>(CastChecked<UCameraRigProxyAsset>(InAsset))
36 Возвращает nullptr
```

<a id="sym-110029"></a>

## UE::Cameras::FCameraFramingZoneTrackEditor::CreateTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/CameraFramingZoneTrackEditor.cpp, строка 25 · function

```
TSharedRef<ISequencerTrackEditor> UE::Cameras::FCameraFramingZoneTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FCameraFramingZoneTrackEditor(InSequencer))
```

<a id="sym-110030"></a>

## UE::Cameras::FCameraFramingZoneTrackEditor::GenerateKeysFromPropertyChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/CameraFramingZoneTrackEditor.cpp, строка 30 · function

```
void UE::Cameras::FCameraFramingZoneTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 30–48

```
32 Объявляет — using namespace UE::MovieScene;
34 Объявляет — FPropertyPath StructPath = PropertyChangedParams.StructPathToKey;
35 Объявляет — FName ChannelName = StructPath.GetNumProperties() != 0 ? StructPath.GetLeafMostProperty().Property->GetFName() : NAME_None;
37 Объявляет — FCameraFramingZone CameraFramingZone = PropertyChangedParams.GetPropertyValue<FCameraFramingZone>();
39 Объявляет — const bool bKeyLeft = ChannelName == NAME_None || ChannelName == LeftName;
40 Объявляет — const bool bKeyTop = ChannelName == NAME_None || ChannelName == TopName;
41 Объявляет — const bool bKeyRight = ChannelName == NAME_None || ChannelName == RightName;
42 Объявляет — const bool bKeyBottom = ChannelName == NAME_None || ChannelName == BottomName;
44 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(0, CameraFramingZone.Left, bKeyLeft))
45 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(1, CameraFramingZone.Top, bKeyTop))
46 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(2, CameraFramingZone.Right, bKeyRight))
47 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(3, CameraFramingZone.Bottom, bKeyBottom))
```

<a id="sym-110031"></a>

## UE::Cameras::FCameraFramingZoneTrackEditor::FCameraFramingZoneTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/CameraFramingZoneTrackEditor.h, строка 29 · function

```
UE::Cameras::FCameraFramingZoneTrackEditor::FCameraFramingZoneTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 29–32

```
30 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
31 Пустое тело функции.
```

<a id="sym-110032"></a>

## UE::Cameras::FCameraFramingZoneTrackEditor::GetAnimatedPropertyTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/CameraFramingZoneTrackEditor.h, строка 34 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> UE::Cameras::FCameraFramingZoneTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 34–37

```
36 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromStructType(FCameraFramingZone::StaticStruct()) })
```

<a id="sym-110033"></a>

## UE::Cameras::FCameraFramingZoneTrackEditor::CreateTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/CameraFramingZoneTrackEditor.h, строка 39 · prototype

```
TSharedRef<ISequencerTrackEditor> UE::Cameras::FCameraFramingZoneTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0111.md#sym-110029)

<a id="sym-110034"></a>

## UE::Cameras::FCameraFramingZoneTrackEditor::GenerateKeysFromPropertyChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/CameraFramingZoneTrackEditor.h, строка 43 · prototype

```
void UE::Cameras::FCameraFramingZoneTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-0111.md#sym-110030)

<a id="sym-110035"></a>

## UE::Cameras::Internal::GetKeyablePropertyPathsImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 34 · function

```
void UE::Cameras::Internal::GetKeyablePropertyPathsImpl(TSharedPtr<ISequencer> Sequencer,const UClass * BaseObjectClass,const UStruct * Struct,const void * StructValuePtr,FPropertyPath PropertyPath,TArray<FPropertyPath> & KeyablePropertyPaths)
```

AST · строки 34–77

```
36 Цикл — for (TFieldIterator<FProperty> PropertyIterator(Struct); PropertyIterator; ++PropertyIterator)
38   Объявляет — FProperty* Property = *PropertyIterator;
40   Если (!Property || Property->HasAnyPropertyFlags(CPF_Deprecated))
42     Переходит к следующей итерации — continue;
45   Вызывает PropertyPath.AddProperty(FPropertyInfo(Property))
47   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
49     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(StructValuePtr));
50     Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
52       Вызывает PropertyPath.AddProperty(FPropertyInfo(ArrayProperty->Inner, Index))
54       Если (Sequencer->CanKeyProperty(FCanKeyPropertyParams(BaseObjectClass, PropertyPath)))
56         Вызывает KeyablePropertyPaths.Add(PropertyPath)
58       Иначе
58         Если (FStructProperty* StructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
60           Вызывает GetKeyablePropertyPathsImpl(Sequencer, BaseObjectClass, StructProperty->Struct, ArrayHelper.GetRawPtr(Index), PropertyPath, KeyablePropertyPaths)
63       Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
66   Иначе
66     Если (Sequencer->CanKeyProperty(FCanKeyPropertyParams(BaseObjectClass, PropertyPath)))
68       Вызывает KeyablePropertyPaths.Add(PropertyPath)
70     Иначе
70       Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
72         Вызывает GetKeyablePropertyPathsImpl(Sequencer, BaseObjectClass, StructProperty->Struct, StructProperty->ContainerPtrToValuePtr<void>(StructValuePtr), PropertyPath, KeyablePropertyPaths)
75   Записывает в PropertyPath значение *PropertyPath.TrimPath(1)
```

<a id="sym-110036"></a>

## UE::Cameras::Internal::GetKeyablePropertyPaths

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 81 · function

```
void UE::Cameras::Internal::GetKeyablePropertyPaths(TSharedPtr<ISequencer> Sequencer,const UGameplayCameraComponentBase * CameraComponentBase,TArray<FPropertyPath> & KeyablePropertyPaths)
```

AST · строки 81–133

```
84 Объявляет — FPropertyPath PropertyPath;
85 Объявляет — const UPropertyBag* CameraParametersStruct = nullptr;
86 Объявляет — const uint8* CameraParametersMemory = nullptr;
88 Если (const UGameplayCameraComponent* CameraComponent = Cast<UGameplayCameraComponent>(CameraComponentBase))
90   Объявляет — const UCameraAsset* CameraAsset = CameraComponent->CameraReference.GetCameraAsset();
91   Если (CameraAsset)
93     Объявляет — const FInstancedPropertyBag& CameraParameters = CameraComponent->CameraReference.GetParameters();
94     Записывает в CameraParametersStruct значение CameraParameters.GetPropertyBagStruct()
95     Записывает в CameraParametersMemory значение CameraParameters.GetValue().GetMemory()
97     Вызывает PropertyPath.AddProperty(FPropertyInfo(UGameplayCameraComponent::StaticClass()->FindPropertyByName(TEXT("CameraReference"))))
98     Вызывает PropertyPath.AddProperty(FPropertyInfo(FCameraAssetReference::StaticStruct()->FindPropertyByName(TEXT("Parameters"))))
101 Иначе
101   Если (const UGameplayCameraRigComponent* CameraRigComponent = Cast<UGameplayCameraRigComponent>(CameraComponentBase))
103     Объявляет — const UCameraRigAsset* CameraRigAsset = CameraRigComponent->CameraRigReference.GetCameraRig();
104     Если (CameraRigAsset)
106       Объявляет — const FInstancedPropertyBag& CameraParameters = CameraRigComponent->CameraRigReference.GetParameters();
107       Записывает в CameraParametersStruct значение CameraParameters.GetPropertyBagStruct()
108       Записывает в CameraParametersMemory значение CameraParameters.GetValue().GetMemory()
110       Вызывает PropertyPath.AddProperty(FPropertyInfo(UGameplayCameraRigComponent::StaticClass()->FindPropertyByName(TEXT("CameraRigReference"))))
111       Вызывает PropertyPath.AddProperty(FPropertyInfo(FCameraRigAssetReference::StaticStruct()->FindPropertyByName(TEXT("Parameters"))))
115 Если (!CameraParametersStruct || !CameraParametersMemory)
117   Завершает вызов без значения
120 Ветка препроцессора — #if UE_VERSION_OLDER_THAN(5,7,0)
123   Объявляет — const UStruct* PropertyBagStruct = FInstancedPropertyBag::StaticStruct();
124   Вызывает PropertyPath.AddProperty(FPropertyInfo(PropertyBagStruct->FindPropertyByName(TEXT("Value"))))
127 Объявляет — const UClass* ComponentClass = CameraComponentBase->GetClass();
128 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
129   Вызывает FSequencerObjectBindingHelper::GetKeyablePropertyPaths(ComponentClass, CameraParametersMemory, CameraParametersStruct, PropertyPath, Sequencer.ToSharedRef(), KeyablePropertyPaths)
130   Ветка препроцессора — #else
131     Вызывает GetKeyablePropertyPathsImpl(Sequencer, ComponentClass, CameraParametersStruct, CameraParametersMemory, PropertyPath, KeyablePropertyPaths)
```

<a id="sym-110037"></a>

## UE::Cameras::Internal::FCameraParameterTrackSetupHandler::FCameraParameterTrackSetupHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 139 · function

```
UE::Cameras::Internal::FCameraParameterTrackSetupHandler::FCameraParameterTrackSetupHandler(const FGuid & ObjectBindingID)
```

AST · строки 139–142

```
140 Инициализирует — : MonitoredObjectBindingID(ObjectBindingID)
141 Пустое тело функции.
```

<a id="sym-110038"></a>

## UE::Cameras::Internal::FCameraParameterTrackSetupHandler::SetDesiredTrackName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 144 · function

```
void UE::Cameras::Internal::FCameraParameterTrackSetupHandler::SetDesiredTrackName(const FText & InDesiredTrackName)
```

Выполняет присваивание DesiredTrackName из InDesiredTrackName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в DesiredTrackName значение InDesiredTrackName
```

<a id="sym-110039"></a>

## UE::Cameras::Internal::FCameraParameterTrackSetupHandler::OnTrackAddedToBinding

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 149 · function

```
void UE::Cameras::Internal::FCameraParameterTrackSetupHandler::OnTrackAddedToBinding(UMovieSceneTrack * Track,const FGuid & ObjectBindingID)
```

AST · строки 149–166

```
151 Если (ObjectBindingID != MonitoredObjectBindingID)
153   Завершает вызов без значения
156 Объявляет — UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track);
157 Если (!PropertyTrack)
159   Завершает вызов без значения
162 Если (!DesiredTrackName.IsEmpty())
164   Вызывает PropertyTrack->SetDisplayName(DesiredTrackName)
```

<a id="sym-110040"></a>

## FGameplayCameraComponentTrackEditor::CreateTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 176 · function

```
TSharedRef<ISequencerTrackEditor> FGameplayCameraComponentTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 176–179

```
178 Возвращает MakeShareable(new FGameplayCameraComponentTrackEditor(OwningSequencer))
```

<a id="sym-110041"></a>

## FGameplayCameraComponentTrackEditor::FGameplayCameraComponentTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 181 · function

```
FGameplayCameraComponentTrackEditor::FGameplayCameraComponentTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 181–184

```
182 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
183 Пустое тело функции.
```

<a id="sym-110042"></a>

## FGameplayCameraComponentTrackEditor::BindCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 186 · function

```
void FGameplayCameraComponentTrackEditor::BindCommands(TSharedRef<FUICommandList> SequencerCommandBindings)
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-110043"></a>

## FGameplayCameraComponentTrackEditor::BuildAddTrackMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 190 · function

```
void FGameplayCameraComponentTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 190–192

```
191 Пустое тело функции.
```

<a id="sym-110044"></a>

## FGameplayCameraComponentTrackEditor::BuildTrackContextMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 194 · function

```
void FGameplayCameraComponentTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 194–196

```
195 Пустое тело функции.
```

<a id="sym-110045"></a>

## FGameplayCameraComponentTrackEditor::ExtendObjectBindingTrackMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 198 · function

```
void FGameplayCameraComponentTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 198–206

```
200 Если (ObjectClass && ObjectClass->IsChildOf<UGameplayCameraComponentBase>())
202   Вызывает Extender->AddMenuExtension( TEXT("Tracks"), EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateSP(this, &FGameplayCameraComponentTrackEditor::OnExtendObjectBindingTrackMenu, ObjectBindings))
```

<a id="sym-110046"></a>

## FGameplayCameraComponentTrackEditor::OnExtendObjectBindingTrackMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 208 · function

```
void FGameplayCameraComponentTrackEditor::OnExtendObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 208–235

```
210 Если (ObjectBindings.Num() != 1)
212   Завершает вызов без значения
215 Объявляет — const UGameplayCameraComponentBase* CameraComponent = GetCameraComponentForBinding(ObjectBindings[0]);
216 Если (CameraComponent)
218   Объявляет — using namespace UE::Cameras::Internal;
220   Объявляет — TArray<FPropertyPath> KeyablePropertyPaths;
221   Вызывает GetKeyablePropertyPaths(GetSequencer(), CameraComponent, KeyablePropertyPaths)
223   Вызывает MenuBuilder.BeginSection(TEXT("CameraParameters"), LOCTEXT("AddCameraParametersMenuSection", "Camera Parameters"))
225   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
227     Вызывает BuildAddParameterTrackMenuItems(ObjectBindings[0], MenuBuilder, KeyablePropertyPaths, 2)
228     Ветка препроцессора — #else
230       Вызывает BuildAddParameterTrackMenuItems(ObjectBindings[0], MenuBuilder, KeyablePropertyPaths, 3)
233   Вызывает MenuBuilder.EndSection()
```

<a id="sym-110047"></a>

## FGameplayCameraComponentTrackEditor::BuildOutlinerEditWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 237 · function

```
TSharedPtr<SWidget> FGameplayCameraComponentTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

Возвращает результат FMovieSceneTrackEditor::BuildOutlinerEditWidget с аргументами ObjectBinding, Track, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FMovieSceneTrackEditor::BuildOutlinerEditWidget(ObjectBinding, Track, Params)
```

<a id="sym-110048"></a>

## FGameplayCameraComponentTrackEditor::BuildOutlinerColumnWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 242 · function

```
TSharedPtr<SWidget> FGameplayCameraComponentTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

Возвращает результат FMovieSceneTrackEditor::BuildOutlinerColumnWidget с аргументами Params, ColumnName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FMovieSceneTrackEditor::BuildOutlinerColumnWidget(Params, ColumnName)
```

<a id="sym-110049"></a>

## FGameplayCameraComponentTrackEditor::MakeSectionInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 247 · function

```
TSharedRef<ISequencerSection> FGameplayCameraComponentTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

Возвращает результат FMovieSceneTrackEditor::MakeSectionInterface с аргументами SectionObject, Track, ObjectBinding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает FMovieSceneTrackEditor::MakeSectionInterface(SectionObject, Track, ObjectBinding)
```

<a id="sym-110050"></a>

## FGameplayCameraComponentTrackEditor::OnRelease

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 252 · function

```
void FGameplayCameraComponentTrackEditor::OnRelease()
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-110051"></a>

## FGameplayCameraComponentTrackEditor::SupportsType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 256 · function

```
bool FGameplayCameraComponentTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–260

```
259 Возвращает false
```

<a id="sym-110052"></a>

## FGameplayCameraComponentTrackEditor::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 262 · function

```
void FGameplayCameraComponentTrackEditor::Tick(float DeltaTime)
```

AST · строки 262–264

```
263 Пустое тело функции.
```

<a id="sym-110053"></a>

## FGameplayCameraComponentTrackEditor::GetIconBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 266 · function

```
const FSlateBrush * FGameplayCameraComponentTrackEditor::GetIconBrush() const
```

AST · строки 266–271

```
268 Объявляет — using namespace UE::Cameras;
269 Объявляет — TSharedRef<FGameplayCamerasEditorStyle> CamerasEditorStyle = FGameplayCamerasEditorStyle::Get();
270 Возвращает CamerasEditorStyle->GetBrush("Sequencer.CameraRigTrack")
```

<a id="sym-110054"></a>

## FGameplayCameraComponentTrackEditor::OnAllowDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 273 · function

```
bool FGameplayCameraComponentTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–276

```
275 Возвращает false
```

<a id="sym-110055"></a>

## FGameplayCameraComponentTrackEditor::OnDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 278 · function

```
FReply FGameplayCameraComponentTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает FReply::Unhandled()
```

<a id="sym-110056"></a>

## FGameplayCameraComponentTrackEditor::GetCameraComponentForBinding

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 283 · function

```
UGameplayCameraComponentBase * FGameplayCameraComponentTrackEditor::GetCameraComponentForBinding(const FGuid & ObjectBinding) const
```

AST · строки 283–292

```
285 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
286 Если (SequencerPtr.IsValid())
288   Объявляет — UObject* BoundObject = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
289   Возвращает Cast<UGameplayCameraComponentBase>(BoundObject)
291 Возвращает nullptr
```

<a id="sym-110057"></a>

## FGameplayCameraComponentTrackEditor::AddCameraParameterTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 294 · function

```
void FGameplayCameraComponentTrackEditor::AddCameraParameterTrack(FPropertyMenuData PropertyMenuData,FGuid ObjectBinding)
```

AST · строки 294–324

```
296 Объявляет — using namespace UE::Cameras::Internal;
297 Объявляет — using namespace UE::MovieScene;
299 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
300 Объявляет — UObject* BoundObject = Sequencer->FindSpawnedObjectOrTemplate(ObjectBinding);
302 Если (BoundObject != nullptr)
304   Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
305   Объявляет — FCameraParameterTrackSetupHandler TrackSetupHandler(ObjectBinding);
306   Вызывает FocusedSequence->GetMovieScene()->EventHandlers.Link(&TrackSetupHandler)
308   Если (PropertyMenuData.PropertyIndexForMenuName != INDEX_NONE)
310     Объявляет — const FPropertyInfo& PropertyInfoForTrackName = PropertyMenuData.PropertyPath.GetPropertyInfo(PropertyMenuData.PropertyIndexForMenuName);
311     Объявляет — const FProperty* PropertyForTrackName = PropertyInfoForTrackName.Property.Get();
312     Вызывает TrackSetupHandler.SetDesiredTrackName(PropertyForTrackName->GetDisplayNameText())
315   Объявляет — TArray<UObject*> KeyableBoundObjects;
316   Вызывает KeyableBoundObjects.Add(BoundObject)
318   Объявляет — ESequencerKeyMode KeyMode = Sequencer->GetAutoSetTrackDefaults() == false ? ESequencerKeyMode::ManualKeyForced : ESequencerKeyMode::ManualKey;
320   Объявляет — FKeyPropertyParams KeyPropertyParams(KeyableBoundObjects, PropertyMenuData.PropertyPath, KeyMode);
322   Вызывает Sequencer->KeyProperty(KeyPropertyParams)
```

<a id="sym-110058"></a>

## FGameplayCameraComponentTrackEditor::CanAddCameraParameterTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 326 · function

```
bool FGameplayCameraComponentTrackEditor::CanAddCameraParameterTrack(FPropertyMenuData PropertyMenuData,FGuid ObjectBinding) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 326–329

```
328 Возвращает true
```

<a id="sym-110059"></a>

## FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 334 · function

```
void FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItem(FMenuBuilder & MenuBuilder,const FPropertyMenuData & KeyablePropertyMenuData,const FGuid & ObjectBinding)
```

AST · строки 334–340

```
336 Объявляет — FUIAction AddTrackMenuAction( FExecuteAction::CreateSP(this, &FGameplayCameraComponentTrackEditor::AddCameraParameterTrack, KeyablePropertyMenuData, ObjectBinding), FCanExecuteAction::CreateSP(this, &FGameplayCameraComponentTrackEditor::CanAddCameraParameterTrack, KeyablePropertyMenuData, ObjectBinding));
339 Вызывает MenuBuilder.AddMenuEntry(FText::FromString(KeyablePropertyMenuData.MenuName), FText(), FSlateIcon(), AddTrackMenuAction)
```

<a id="sym-110060"></a>

## FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItems

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 342 · function

```
void FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItems(const FGuid & ObjectBinding,FMenuBuilder & MenuBuilder,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

AST с фрагментами · строки 342–434

```
344 Если (KeyablePropertyPaths.IsEmpty())
346   Завершает вызов без значения
350 Объявляет — TArray<FPropertyMenuData> KeyablePropertyMenuDatas;
351 Перебор — for (const FPropertyPath& KeyablePropertyPath : KeyablePropertyPaths)
353   Если (!ensure(KeyablePropertyPath.GetNumProperties() > PropertyNameIndexStart))
355     Переходит к следующей итерации — continue;
358   Объявляет — const FPropertyInfo& PropertyInfo = KeyablePropertyPath.GetPropertyInfo(PropertyNameIndexStart);
359   Если (const FProperty* Property = PropertyInfo.Property.Get())
361     Объявляет — FPropertyMenuData KeyableMenuData;
362     Записывает в KeyableMenuData.PropertyPath значение KeyablePropertyPath
363     Если (PropertyInfo.ArrayIndex != INDEX_NONE)
365       Записывает в KeyableMenuData.MenuName значение FText::Format(LOCTEXT("PropertyMenuTextFormat", "{0} [{1}]"), Property->GetDisplayNameText(), FText::AsNumber(PropertyInfo.ArrayIndex)).ToString()
367     Иначе
369       Записывает в KeyableMenuData.MenuName значение Property->GetDisplayNameText().ToString()
372     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
374       Объявляет — bool bIsCameraParameter = false;
375       Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ if (StructProperty->Struct == F##ValueName##CameraParameter::StaticStruct())\ {\ bIsCameraParameter = true;\ }\ else
381       Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
382       Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
386       Если (bIsCameraParameter)
388         Записывает в KeyableMenuData.PropertyIndexForMenuName значение PropertyNameIndexStart
392     Вызывает KeyablePropertyMenuDatas.Add(KeyableMenuData)
396 Вызывает KeyablePropertyMenuDatas.Sort()
398 Цикл — for (int32 MenuDataIndex = 0; MenuDataIndex < KeyablePropertyMenuDatas.Num(); )
401   Если (KeyablePropertyMenuDatas[MenuDataIndex].PropertyPath.GetNumProperties() == PropertyNameIndexStart + 1 || KeyablePropertyMenuDatas[MenuDataIndex].PropertyIndexForMenuName == PropertyNameIndexStart)
404     Вызывает BuildAddParameterTrackMenuItem(MenuBuilder, KeyablePropertyMenuDatas[MenuDataIndex], ObjectBinding)
405     Операция — ++MenuDataIndex
408   Иначе
410     Объявляет — TArray<FPropertyPath> KeyableSubMenuPropertyPaths;
411     Вызывает KeyableSubMenuPropertyPaths.Add(KeyablePropertyMenuDatas[MenuDataIndex].PropertyPath)
413     Цикл — for (; MenuDataIndex < KeyablePropertyMenuDatas.Num() - 1; )
415       Если (KeyablePropertyMenuDatas[MenuDataIndex].MenuName == KeyablePropertyMenuDatas[MenuDataIndex + 1].MenuName)
417         Операция — ++MenuDataIndex
418         Вызывает KeyableSubMenuPropertyPaths.Add(KeyablePropertyMenuDatas[MenuDataIndex].PropertyPath)
420       Иначе
422         Выходит из ближайшего цикла или switch — break;
426     Вызывает MenuBuilder.AddSubMenu( FText::FromString(KeyablePropertyMenuDatas[MenuDataIndex].MenuName), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &FGameplayCameraComponentTrackEditor::BuildAddParameterTrackSubMenuItems, ObjectBinding, KeyableSubMenuPropertyPaths, PropertyNameIndexStart + 1))
431     Операция — ++MenuDataIndex
```

<a id="sym-110061"></a>

## FGameplayCameraComponentTrackEditor::BuildAddParameterTrackSubMenuItems

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.cpp, строка 436 · function

```
void FGameplayCameraComponentTrackEditor::BuildAddParameterTrackSubMenuItems(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

Передаёт управление BuildAddParameterTrackMenuItems с аргументами ObjectBinding, MenuBuilder, KeyablePropertyPaths, PropertyNameIndexStart. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает BuildAddParameterTrackMenuItems(ObjectBinding, MenuBuilder, KeyablePropertyPaths, PropertyNameIndexStart)
```

<a id="sym-110062"></a>

## FGameplayCameraComponentTrackEditor::CreateTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 28 · prototype

```
TSharedRef<ISequencerTrackEditor> FGameplayCameraComponentTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0111.md#sym-110040)

<a id="sym-110063"></a>

## FGameplayCameraComponentTrackEditor::FGameplayCameraComponentTrackEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 30 · prototype

```
FGameplayCameraComponentTrackEditor::FGameplayCameraComponentTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0111.md#sym-110041)

<a id="sym-110064"></a>

## FGameplayCameraComponentTrackEditor::BindCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 35 · prototype

```
void FGameplayCameraComponentTrackEditor::BindCommands(TSharedRef<FUICommandList> SequencerCommandBindings)
```

[Разбор связанной реализации](symbols-0111.md#sym-110042)

Комментарий исходника

```
ISequencerTrackEditor interface.
```

<a id="sym-110065"></a>

## FGameplayCameraComponentTrackEditor::BuildAddTrackMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 36 · prototype

```
void FGameplayCameraComponentTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0111.md#sym-110043)

<a id="sym-110066"></a>

## FGameplayCameraComponentTrackEditor::BuildTrackContextMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 37 · prototype

```
void FGameplayCameraComponentTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0111.md#sym-110044)

<a id="sym-110067"></a>

## FGameplayCameraComponentTrackEditor::ExtendObjectBindingTrackMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 38 · prototype

```
void FGameplayCameraComponentTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0111.md#sym-110045)

<a id="sym-110068"></a>

## FGameplayCameraComponentTrackEditor::BuildOutlinerEditWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 39 · prototype

```
TSharedPtr<SWidget> FGameplayCameraComponentTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0111.md#sym-110047)

<a id="sym-110069"></a>

## FGameplayCameraComponentTrackEditor::BuildOutlinerColumnWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 40 · prototype

```
TSharedPtr<SWidget> FGameplayCameraComponentTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110048)

<a id="sym-110070"></a>

## FGameplayCameraComponentTrackEditor::MakeSectionInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 41 · prototype

```
TSharedRef<ISequencerSection> FGameplayCameraComponentTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0111.md#sym-110049)

<a id="sym-110071"></a>

## FGameplayCameraComponentTrackEditor::OnRelease

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 42 · prototype

```
void FGameplayCameraComponentTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-0111.md#sym-110050)

<a id="sym-110072"></a>

## FGameplayCameraComponentTrackEditor::SupportsType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 43 · prototype

```
bool FGameplayCameraComponentTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110051)

<a id="sym-110073"></a>

## FGameplayCameraComponentTrackEditor::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 44 · prototype

```
void FGameplayCameraComponentTrackEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0111.md#sym-110052)

<a id="sym-110074"></a>

## FGameplayCameraComponentTrackEditor::GetIconBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 45 · prototype

```
const FSlateBrush * FGameplayCameraComponentTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110053)

<a id="sym-110075"></a>

## FGameplayCameraComponentTrackEditor::OnAllowDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 46 · prototype

```
bool FGameplayCameraComponentTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110054)

<a id="sym-110076"></a>

## FGameplayCameraComponentTrackEditor::OnDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 47 · prototype

```
FReply FGameplayCameraComponentTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110055)

<a id="sym-110077"></a>

## FGameplayCameraComponentTrackEditor::GetCameraComponentForBinding

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 51 · prototype

```
UGameplayCameraComponentBase * FGameplayCameraComponentTrackEditor::GetCameraComponentForBinding(const FGuid & ObjectBinding) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110056)

<a id="sym-110078"></a>

## FGameplayCameraComponentTrackEditor::OnExtendObjectBindingTrackMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 53 · prototype

```
void FGameplayCameraComponentTrackEditor::OnExtendObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-0111.md#sym-110046)

<a id="sym-110079"></a>

## FGameplayCameraComponentTrackEditor::FPropertyMenuData::operator <

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 63 · function

```
bool FGameplayCameraComponentTrackEditor::FPropertyMenuData::operator <(const FPropertyMenuData & Other) const
```

AST · строки 63–67

```
65 Объявляет — int32 CompareResult = MenuName.Compare(Other.MenuName);
66 Возвращает CompareResult < 0
```

<a id="sym-110080"></a>

## FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItems

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 70 · prototype

```
void FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItems(const FGuid & ObjectBinding,FMenuBuilder & MenuBuilder,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

[Разбор связанной реализации](symbols-0111.md#sym-110060)

<a id="sym-110081"></a>

## FGameplayCameraComponentTrackEditor::BuildAddParameterTrackSubMenuItems

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 71 · prototype

```
void FGameplayCameraComponentTrackEditor::BuildAddParameterTrackSubMenuItems(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

[Разбор связанной реализации](symbols-0111.md#sym-110061)

<a id="sym-110082"></a>

## FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 72 · prototype

```
void FGameplayCameraComponentTrackEditor::BuildAddParameterTrackMenuItem(FMenuBuilder & MenuBuilder,const FPropertyMenuData & KeyablePropertyMenuData,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-0111.md#sym-110059)

<a id="sym-110083"></a>

## FGameplayCameraComponentTrackEditor::AddCameraParameterTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 74 · prototype

```
void FGameplayCameraComponentTrackEditor::AddCameraParameterTrack(FPropertyMenuData PropertyMenuData,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0111.md#sym-110057)

<a id="sym-110084"></a>

## FGameplayCameraComponentTrackEditor::CanAddCameraParameterTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Sequencer/GameplayCameraComponentTrackEditor.h, строка 75 · prototype

```
bool FGameplayCameraComponentTrackEditor::CanAddCameraParameterTrack(FPropertyMenuData PropertyMenuData,FGuid ObjectBinding) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110058)

<a id="sym-110085"></a>

## UE::Cameras::FGameplayCamerasEditorStyle::FGameplayCamerasEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/GameplayCamerasEditorStyle.cpp, строка 20 · function

```
UE::Cameras::FGameplayCamerasEditorStyle::FGameplayCamerasEditorStyle()
```

AST · строки 20–168

```
21 Инициализирует — : FSlateStyleSet("GameplayCamerasEditorStyle")
23 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
24 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
25 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
26 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
27 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
28 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
30 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("GameplayCameras"))->GetContentDir();
31 Вызывает SetContentRoot(ContentDir)
32 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
34 Объявляет — const ISlateStyle& CoreStyle = FAppStyle::Get();
35 Объявляет — const FTextBlockStyle& NormalText = CoreStyle.GetWidgetStyle<FTextBlockStyle>("NormalText");
36 Объявляет — const FInlineEditableTextBlockStyle& NormalInlineEditableText = CoreStyle.GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle");
37 Объявляет — const FTableRowStyle AlternatingTableRowStyle = CoreStyle.GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow");
40 Вызывает Set("ClassIcon.CameraAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraKit", Icon16x16))
41 Вызывает Set("ClassThumbnail.CameraAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraKit", Icon64x64))
42 Вызывает Set("ClassIcon.CameraRigAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraRig", Icon16x16))
43 Вызывает Set("ClassThumbnail.CameraRigAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraRig", Icon64x64))
44 Вызывает Set("ClassIcon.CameraRigProxyAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraRigProxy", Icon16x16))
45 Вызывает Set("ClassThumbnail.CameraRigProxyAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraRigProxy", Icon64x64))
46 Вызывает Set("ClassIcon.CameraVariableCollection", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraVariableCollection", Icon16x16))
47 Вызывает Set("ClassThumbnail.CameraVariableCollection", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraVariableCollection", Icon64x64))
48 Вызывает Set("ClassIcon.CameraShakeAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraShake", Icon16x16))
49 Вызывает Set("ClassThumbnail.CameraShakeAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraShake", Icon64x64))
52 Вызывает Set("ClassIcon.GameplayCameraRigComponent", new IMAGE_BRUSH_SVG("Icons/GameplayCameraRig_16", Icon16x16))
53 Вызывает Set("ClassThumbnail.GameplayCameraRigComponent", new IMAGE_BRUSH_SVG("Icons/GameplayCameraRig_64", Icon64x64))
54 Вызывает Set("ClassIcon.GameplayCameraRigActor", new IMAGE_BRUSH_SVG("Icons/GameplayCameraRig_16", Icon16x16))
55 Вызывает Set("ClassThumbnail.GameplayCameraRigActor", new IMAGE_BRUSH_SVG("Icons/GameplayCameraRig_64", Icon64x64))
56 Вызывает Set("ClassIcon.GameplayCameraComponent", new IMAGE_BRUSH_SVG("Icons/GameplayCamera_16", Icon16x16))
57 Вызывает Set("ClassThumbnail.GameplayCameraComponent", new IMAGE_BRUSH_SVG("Icons/GameplayCamera_64", Icon64x64))
58 Вызывает Set("ClassIcon.GameplayCameraActor", new IMAGE_BRUSH_SVG("Icons/GameplayCamera_16", Icon16x16))
59 Вызывает Set("ClassThumbnail.GameplayCameraActor", new IMAGE_BRUSH_SVG("Icons/GameplayCamera_64", Icon64x64))
60 Вызывает Set("ClassIcon.GameplayCameraSystemComponent", new IMAGE_BRUSH_SVG("Icons/GameplayCameraSystem_16", Icon16x16))
61 Вызывает Set("ClassThumbnail.GameplayCameraSystemComponent", new IMAGE_BRUSH_SVG("Icons/GameplayCameraSystem_64", Icon64x64))
62 Вызывает Set("ClassIcon.GameplayCameraSystemActor", new IMAGE_BRUSH_SVG("Icons/GameplayCameraSystem_16", Icon16x16))
63 Вызывает Set("ClassThumbnail.GameplayCameraSystemActor", new IMAGE_BRUSH_SVG("Icons/GameplayCameraSystem_64", Icon64x64))
66 Вызывает Set("CameraAssetEditor.ShowCameraDirector", new IMAGE_BRUSH_SVG("Icons/CameraEditor-CameraDirector", Icon20x20))
67 Вызывает Set("CameraAssetEditor.ShowCameraRigs", new IMAGE_BRUSH_SVG("Icons/CameraEditor-CameraRigs", Icon20x20))
68 Вызывает Set("CameraAssetEditor.ShowSharedTransitions", new IMAGE_BRUSH_SVG("Icons/CameraEditor-SharedTransitions", Icon20x20))
70 Вызывает Set("CameraAssetEditor.Tabs.Search", new CORE_IMAGE_BRUSH_SVG("Starship/Common/search", Icon16x16))
71 Вызывает Set("CameraAssetEditor.Tabs.Messages", new CORE_IMAGE_BRUSH_SVG("Starship/Common/OutputLog", Icon16x16))
72 Вызывает Set("CameraAssetEditor.Tabs.CameraRigs", new IMAGE_BRUSH_SVG("Icons/CameraEditor-CameraRigs", Icon16x16))
74 Вызывает Set("CameraAssetEditor.FindInCamera", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Search", Icon20x20))
76 Вызывает Set("CameraAssetEditor.AddCameraRig", new IMAGE_BRUSH_SVG("Icons/CameraEditor-AddCameraRig", Icon16x16))
77 Вызывает Set("CameraAssetEditor.DeleteCameraRig", new IMAGE_BRUSH_SVG("Icons/CameraEditor-DeleteCameraRig", Icon16x16))
78 Вызывает Set("CameraAssetEditor.RenameCameraRig", new IMAGE_BRUSH_SVG("Icons/CameraEditor-RenameCameraRig", Icon16x16))
80 Вызывает Set("CameraAssetEditor.CameraRigsList.RowStyle", AlternatingTableRowStyle)
83 Вызывает Set("CameraRigAssetEditor.Tabs.Toolbox", new IMAGE_BRUSH_SVG("Icons/CameraRig-Toolbox", Icon16x16))
84 Вызывает Set("CameraRigAssetEditor.Tabs.Search", new CORE_IMAGE_BRUSH_SVG("Starship/Common/search", Icon16x16))
85 Вызывает Set("CameraRigAssetEditor.Tabs.Messages", new CORE_IMAGE_BRUSH_SVG("Starship/Common/OutputLog", Icon16x16))
86 Вызывает Set("CameraRigAssetEditor.Tabs.NodeHierarchy", new IMAGE_BRUSH_SVG("Icons/CameraRig-NodeHierarchy", Icon16x16))
87 Вызывает Set("CameraRigAssetEditor.Tabs.Transitions", new IMAGE_BRUSH_SVG("Icons/CameraRig-Transitions", Icon16x16))
88 Вызывает Set("CameraRigAssetEditor.Tabs.Curves", new IMAGE_BRUSH_SVG("Icons/CurveEditor", Icon16x16))
89 Вызывает Set("CameraRigAssetEditor.Tabs.InterfaceParameters", new IMAGE_BRUSH_SVG("Icons/CameraRig-InterfaceParameters", Icon16x16))
91 Вызывает Set("CameraRigAssetEditor.ShowNodeHierarchy", new IMAGE_BRUSH_SVG("Icons/CameraRig-NodeHierarchy", Icon20x20))
92 Вызывает Set("CameraRigAssetEditor.ShowTransitions", new IMAGE_BRUSH_SVG("Icons/CameraRig-Transitions", Icon20x20))
93 Вызывает Set("CameraRigAssetEditor.FocusHome", new IMAGE_BRUSH_SVG("Icons/GraphEditor-Home", Icon20x20))
94 Вызывает Set("CameraRigAssetEditor.FindInCameraRig", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Search", Icon20x20))
97 Вызывает Set("CameraShakeAssetEditor.Tabs.Toolbox", new IMAGE_BRUSH_SVG("Icons/CameraRig-Toolbox", Icon16x16))
98 Вызывает Set("CameraShakeAssetEditor.Tabs.Search", new CORE_IMAGE_BRUSH_SVG("Starship/Common/search", Icon16x16))
99 Вызывает Set("CameraShakeAssetEditor.Tabs.Messages", new CORE_IMAGE_BRUSH_SVG("Starship/Common/OutputLog", Icon16x16))
100 Вызывает Set("CameraShakeAssetEditor.Tabs.InterfaceParameters", new IMAGE_BRUSH_SVG("Icons/CameraRig-InterfaceParameters", Icon16x16))
102 Вызывает Set("CameraShakeAssetEditor.FocusHome", new IMAGE_BRUSH_SVG("Icons/GraphEditor-Home", Icon20x20))
103 Вызывает Set("CameraShakeAssetEditor.FindInCameraShake", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Search", Icon20x20))
106 Вызывает Set("CameraObjectEditor.BuildStatus.Background", new IMAGE_BRUSH_SVG("Icons/CameraRig-BuildStatus_Background", Icon20x20))
107 Вызывает Set("CameraObjectEditor.BuildStatus.Overlay.Error", new IMAGE_BRUSH_SVG("Icons/CameraRig-BuildStatus_Fail_Badge", Icon20x20, FStyleColors::Error))
108 Вызывает Set("CameraObjectEditor.BuildStatus.Overlay.Good", new IMAGE_BRUSH_SVG("Icons/CameraRig-BuildStatus_Good_Badge", Icon20x20, FStyleColors::AccentGreen))
109 Вызывает Set("CameraObjectEditor.BuildStatus.Overlay.Unknown", new IMAGE_BRUSH_SVG("Icons/CameraRig-BuildStatus_Unknown_Badge", Icon20x20, FStyleColors::AccentYellow))
110 Вызывает Set("CameraObjectEditor.BuildStatus.Overlay.Warning", new IMAGE_BRUSH_SVG("Icons/CameraRig-BuildStatus_Warning_Badge", Icon20x20, FStyleColors::Warning))
113 Вызывает Set("CameraObjectEditor.InterfaceParameter.Message", FTextBlockStyle(NormalText).SetFont(DEFAULT_FONT("Italic", 10)))
116 Вызывает Set("CameraParameter.VariableBrowser", new IMAGE_BRUSH_SVG("Icons/CameraParameter-Variable", Icon16x16))
117 Вызывает Set("CameraParameter.TypeIcon", new IMAGE_BRUSH_SVG("Icons/CameraParameter-Pill", Icon16x16))
120 Вызывает Set("CameraVariableCollectionEditor.CreateVariable", new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus", Icon16x16))
121 Вызывает Set("CameraVariableCollectionEditor.RenameVariable", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Rename", Icon16x16))
122 Вызывает Set("CameraVariableCollectionEditor.DeleteVariable", new CORE_IMAGE_BRUSH_SVG("Starship/Common/minus", Icon16x16))
124 Объявляет — FInlineEditableTextBlockStyle CameraVariableCollectionEntryNameStyle(NormalInlineEditableText);
125 Вызывает CameraVariableCollectionEntryNameStyle.TextStyle.SetFont(DEFAULT_FONT("Bold", 12))
126 Вызывает Set("CameraVariableCollectionEditor.Entry.Name", CameraVariableCollectionEntryNameStyle)
127 Вызывает Set("CameraVariableCollectionEditor.Entry.Type", FTextBlockStyle(NormalText).SetFont(DEFAULT_FONT("Italic", 10)))
128 Вызывает Set("CameraVariableCollectionEditor.Entry.Value", FTextBlockStyle(NormalText).SetFont(DEFAULT_FONT("Regular", 10)))
131 Вызывает Set("CurveEditor.ShowInCurvesTab", new IMAGE_BRUSH_SVG("Icons/CurveEditor", Icon16x16))
135 Вызывает Set("Debugger.TabIcon", new IMAGE_BRUSH_SVG("Icons/GameplayCameraSystem_16", Icon16x16))
137 Вызывает Set("Debugger.BindToCameraSystem", new IMAGE_BRUSH_SVG("Icons/DebugLink", Icon16x16))
139 Вызывает Set("Debugger.DebugInfoEnabled.Icon", new IMAGE_BRUSH_SVG("Icons/DebugInfo-ToggleCheck", Icon16x16, FStyleColors::AccentGreen))
140 Вызывает Set("Debugger.DebugInfoDisabled.Icon", new IMAGE_BRUSH_SVG("Icons/DebugInfo-ToggleCheck", Icon16x16, FStyleColors::AccentGray))
142 Вызывает Set("DebugCategory.NodeTree.Icon", new IMAGE_BRUSH_SVG("Icons/DebugCategory-NodeTree", Icon16x16))
143 Вызывает Set("DebugCategory.DirectorTree.Icon", new IMAGE_BRUSH_SVG("Icons/DebugCategory-DirectorTree", Icon16x16))
144 Вызывает Set("DebugCategory.BlendStacks.Icon", new IMAGE_BRUSH_SVG("Icons/DebugCategory-BlendStacks", Icon16x16))
145 Вызывает Set("DebugCategory.Services.Icon", new IMAGE_BRUSH_SVG("Icons/DebugCategory-Services", Icon16x16))
146 Вызывает Set("DebugCategory.PoseStats.Icon", new IMAGE_BRUSH_SVG("Icons/DebugCategory-PoseStats", Icon16x16))
147 Вызывает Set("DebugCategory.Viewfinder.Icon", new IMAGE_BRUSH_SVG("Icons/DebugCategory-Viewfinder", Icon16x16))
150 Вызывает Set("Graph.CameraRigParameterNode.Body", new BOX_BRUSH("Graph/CameraRigParameterNode_Body", FMargin(16.f/64.f, 12.f/28.f)))
151 Вызывает Set("Graph.CameraRigParameterNode.ColorSpill", new IMAGE_BRUSH("Graph/CameraRigParameterNode_ColorSpill", FVector2D(132,28)))
152 Вызывает Set("Graph.CameraRigParameterNode.Gloss", new BOX_BRUSH("Graph/CameraRigParameterNode_Gloss", FMargin(16.f/64.f, 16.f/28.f, 16.f/64.f, 4.f/28.f)))
153 Вызывает Set("Graph.CameraRigParameterNode.Shadow", new BOX_BRUSH("Graph/CameraRigParameterNode_Shadow", FMargin(26.0f/64.0f)))
154 Вызывает Set("Graph.CameraRigParameterNode.ShadowSelected", new BOX_BRUSH("Graph/CameraRigParameterNode_ShadowSelected", FMargin(26.0f/64.0f)))
155 Вызывает Set("Graph.CameraRigParameterNode.DiffHighlight", new BOX_BRUSH("Graph/CameraRigParameterNode_DiffHighlight", FMargin(18.0f/64.0f)))
156 Вызывает Set("Graph.CameraRigParameterNode.DiffHighlightShading", new BOX_BRUSH("Graph/CameraRigParameterNode_DiffHighlightShading", FMargin(18.0f/64.0f)))
158 Вызывает Set("Graph.CameraRigParameterPin.Connected", new IMAGE_BRUSH("Graph/ObjectTreeGraphNode_DiamondPin_Connected", Icon16x16))
159 Вызывает Set("Graph.CameraRigParameterPin.Disconnected", new IMAGE_BRUSH("Graph/ObjectTreeGraphNode_DiamondPin_Disconnected", Icon16x16))
162 Вызывает Set("Family.CameraAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraKit", Icon20x20))
163 Вызывает Set("Family.CameraDirector", new IMAGE_BRUSH_SVG("Icons/CameraEditor-CameraDirector", Icon20x20))
164 Вызывает Set("Family.CameraRigAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraRig", Icon20x20))
165 Вызывает Set("Family.CameraRigProxyAsset", new IMAGE_BRUSH_SVG("Icons/ContentBrowser-CameraRigProxy", Icon20x20))
167 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-110086"></a>

## UE::Cameras::FGameplayCamerasEditorStyle::~FGameplayCamerasEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/GameplayCamerasEditorStyle.cpp, строка 170 · function

```
UE::Cameras::FGameplayCamerasEditorStyle::~FGameplayCamerasEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-110087"></a>

## UE::Cameras::FGameplayCamerasEditorStyle::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/GameplayCamerasEditorStyle.cpp, строка 175 · function

```
TSharedRef<FGameplayCamerasEditorStyle> UE::Cameras::FGameplayCamerasEditorStyle::Get()
```

AST · строки 175–182

```
177 Если (!Singleton.IsValid())
179   Записывает в Singleton значение MakeShareable(new FGameplayCamerasEditorStyle)
181 Возвращает Singleton.ToSharedRef()
```

<a id="sym-110088"></a>

## UE::Cameras::FGameplayCamerasEditorStyle::FGameplayCamerasEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/GameplayCamerasEditorStyle.h, строка 17 · prototype

```
UE::Cameras::FGameplayCamerasEditorStyle::FGameplayCamerasEditorStyle()
```

[Разбор связанной реализации](symbols-0111.md#sym-110085)

<a id="sym-110089"></a>

## UE::Cameras::FGameplayCamerasEditorStyle::~FGameplayCamerasEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/GameplayCamerasEditorStyle.h, строка 18 · prototype

```
UE::Cameras::FGameplayCamerasEditorStyle::~FGameplayCamerasEditorStyle()
```

[Разбор связанной реализации](symbols-0111.md#sym-110086)

<a id="sym-110090"></a>

## UE::Cameras::FGameplayCamerasEditorStyle::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/GameplayCamerasEditorStyle.h, строка 20 · prototype

```
TSharedRef<FGameplayCamerasEditorStyle> UE::Cameras::FGameplayCamerasEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0111.md#sym-110087)

<a id="sym-110091"></a>

## FObjectTreeGraphEditorStyle::FObjectTreeGraphEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/ObjectTreeGraphEditorStyle.cpp, строка 17 · function

```
FObjectTreeGraphEditorStyle::FObjectTreeGraphEditorStyle()
```

AST · строки 17–80

```
18 Инициализирует — : FSlateStyleSet("ObjectTreeGraphEditorStyle")
20 Объявляет — const FVector2D Icon12x16(12.0f, 16.0f);
21 Объявляет — const FVector2D Icon15x11(15.0f, 11.0f);
22 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
24 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
25 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
26 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
27 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
29 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("GameplayCameras"))->GetContentDir();
30 Вызывает SetContentRoot(ContentDir)
31 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
33 Объявляет — const FButtonStyle& DefaultButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
34 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
37 Вызывает Set("ObjectTreeGraphNode.Body", new BOX_BRUSH("Graph/ObjectTreeGraphNode_Body", FMargin(16.f/64.f, 25.f/64.f, 16.f/64.f, 16.f/64.f)))
38 Вызывает Set("ObjectTreeGraphNode.Shadow", new BOX_BRUSH("Graph/ObjectTreeGraphNode_Shadow", FMargin(18.0f/64.0f)))
39 Вызывает Set("ObjectTreeGraphNode.ShadowSelected", new BOX_BRUSH("Graph/ObjectTreeGraphNode_Shadow_Selected", FMargin(18.0f/64.0f)))
40 Вызывает Set("ObjectTreeGraphNode.TitleHighlight", new BOX_BRUSH("Graph/ObjectTreeGraphNode_TitleHighlight", FMargin(16.f/64.f, 1.f, 16.f/64.f, 0.f)))
41 Вызывает Set("ObjectTreeGraphNode.TitleBackground", new BOX_BRUSH("Graph/ObjectTreeGraphNode_TitleBackground", FMargin(16.f/64.f, 25.f/64.f, 16.f/64.f, 16.f/64.f)))
42 Вызывает Set("ObjectTreeGraphNode.DiffHighlight", new BOX_BRUSH("Graph/ObjectTreeGraphNode_DiffHighlight", FMargin(18.0f/64.0f)))
43 Вызывает Set("ObjectTreeGraphNode.DiffHighlightShading", new BOX_BRUSH("Graph/ObjectTreeGraphNode_DiffHighlightShading", FMargin(18.0f/64.0f)))
46 Вызывает Set("ObjectTreeGraphNode.SelfPin.Connected", new IMAGE_BRUSH("Graph/ObjectTreeGraphNode_SelfPin_Connected", Icon12x16))
47 Вызывает Set("ObjectTreeGraphNode.SelfPin.Disconnected", new IMAGE_BRUSH("Graph/ObjectTreeGraphNode_SelfPin_Disconnected", Icon12x16))
49 Вызывает Set("ObjectTreeGraphNode.ObjectPin.Connected", new IMAGE_BRUSH("Graph/ObjectTreeGraphNode_ArrowPin_Connected", Icon15x11))
50 Вызывает Set("ObjectTreeGraphNode.ObjectPin.Disconnected", new IMAGE_BRUSH("Graph/ObjectTreeGraphNode_ArrowPin_Disconnected", Icon15x11))
53 Вызывает Set("ObjectTreeGraphToolbox.Entry", FButtonStyle(DefaultButton) .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 6.0f, FStyleColors::Dropdown, 1.0f)) .SetHovered(FSlateRoundedBoxBrush(FLinearColor::Transparent, 6.0f, FStyleColors::Hover, 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor::Transparent, 6.0f, FStyleColors::Primary, 1.0f)) .SetNormalPadding(0) .SetPressedPadding(0))
60 Вызывает Set("ObjectTreeGraphToolbox.Entry.Name", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.9f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
66 Вызывает Set("ObjectTreeGraphToolbox.Entry.Type", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 8)) .SetColorAndOpacity(FLinearColor(0.8f, 0.8f, 0.8f, 0.9f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
72 Вызывает Set("ObjectTreeGraphToolbox.Entry.Background", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 6.f))
73 Вызывает Set("ObjectTreeGraphToolbox.Entry.LabelBack", new BOX_BRUSH("Icons/Toolbox-LabelBack", 6.f/18.f, FStyleColors::Dropdown))
75 Вызывает Set("ObjectTreeGraphToolbox.EntryToolTip.Name", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 9)))
76 Вызывает Set("ObjectTreeGraphToolbox.EntryToolTip.ClassName", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 9)))
77 Вызывает Set("ObjectTreeGraphToolbox.EntryToolTip.Path", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 8)))
79 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-110092"></a>

## FObjectTreeGraphEditorStyle::~FObjectTreeGraphEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/ObjectTreeGraphEditorStyle.cpp, строка 82 · function

```
FObjectTreeGraphEditorStyle::~FObjectTreeGraphEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-110093"></a>

## FObjectTreeGraphEditorStyle::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/ObjectTreeGraphEditorStyle.cpp, строка 87 · function

```
TSharedRef<FObjectTreeGraphEditorStyle> FObjectTreeGraphEditorStyle::Get()
```

AST · строки 87–94

```
89 Если (!Singleton.IsValid())
91   Записывает в Singleton значение MakeShareable(new FObjectTreeGraphEditorStyle)
93 Возвращает Singleton.ToSharedRef()
```

<a id="sym-110094"></a>

## FObjectTreeGraphEditorStyle::FObjectTreeGraphEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/ObjectTreeGraphEditorStyle.h, строка 14 · prototype

```
FObjectTreeGraphEditorStyle::FObjectTreeGraphEditorStyle()
```

[Разбор связанной реализации](symbols-0111.md#sym-110091)

<a id="sym-110095"></a>

## FObjectTreeGraphEditorStyle::~FObjectTreeGraphEditorStyle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/ObjectTreeGraphEditorStyle.h, строка 15 · prototype

```
FObjectTreeGraphEditorStyle::~FObjectTreeGraphEditorStyle()
```

[Разбор связанной реализации](symbols-0111.md#sym-110092)

<a id="sym-110096"></a>

## FObjectTreeGraphEditorStyle::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Styles/ObjectTreeGraphEditorStyle.h, строка 17 · prototype

```
TSharedRef<FObjectTreeGraphEditorStyle> FObjectTreeGraphEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0111.md#sym-110093)

<a id="sym-110097"></a>

## UE::Cameras::FAssetEditorMode::FAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorMode.cpp, строка 11 · function

```
UE::Cameras::FAssetEditorMode::FAssetEditorMode()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-110098"></a>

## UE::Cameras::FAssetEditorMode::FAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorMode.cpp, строка 15 · function

```
UE::Cameras::FAssetEditorMode::FAssetEditorMode(FName InModeName)
```

AST · строки 15–18

```
16 Инициализирует — : ModeName(InModeName)
17 Пустое тело функции.
```

<a id="sym-110099"></a>

## UE::Cameras::FAssetEditorMode::~FAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorMode.cpp, строка 20 · function

```
UE::Cameras::FAssetEditorMode::~FAssetEditorMode()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-110100"></a>

## UE::Cameras::FAssetEditorMode::ActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorMode.cpp, строка 24 · function

```
void UE::Cameras::FAssetEditorMode::ActivateMode(const FAssetEditorModeActivateParams & InParams)
```

Передаёт управление OnActivateMode с аргументами InParams. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает OnActivateMode(InParams)
```

<a id="sym-110101"></a>

## UE::Cameras::FAssetEditorMode::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorMode.cpp, строка 29 · function

```
void UE::Cameras::FAssetEditorMode::InitToolMenuContext(FToolMenuContext & MenuContext)
```

Передаёт управление OnInitToolMenuContext с аргументами MenuContext. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает OnInitToolMenuContext(MenuContext)
```

<a id="sym-110102"></a>

## UE::Cameras::FAssetEditorMode::DeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorMode.cpp, строка 34 · function

```
void UE::Cameras::FAssetEditorMode::DeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

Передаёт управление OnDeactivateMode с аргументами InParams. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает OnDeactivateMode(InParams)
```

<a id="sym-110103"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::FAssetEditorModeManagerToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 13 · function

```
UE::Cameras::FAssetEditorModeManagerToolkit::FAssetEditorModeManagerToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 13–16

```
14 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
15 Пустое тело функции.
```

<a id="sym-110104"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::~FAssetEditorModeManagerToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 18 · function

```
UE::Cameras::FAssetEditorModeManagerToolkit::~FAssetEditorModeManagerToolkit()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-110105"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 22 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 22–30

```
24 Вызывает FBaseAssetToolkit::InitToolMenuContext(MenuContext)
26 Если (CurrentEditorMode)
28   Вызывает CurrentEditorMode->InitToolMenuContext(MenuContext)
```

<a id="sym-110106"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::AddEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 32 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::AddEditorMode(TSharedRef<FAssetEditorMode> InMode)
```

AST · строки 32–42

```
34 Если (!ensureMsgf( !EditorModes.Contains(InMode->GetModeName()), TEXT("An editor mode named '%s' has already been added!"), *InMode->GetModeName().ToString()))
38   Завершает вызов без значения
41 Вызывает EditorModes.Add(InMode->GetModeName(), InMode)
```

<a id="sym-110107"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 44 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode(TSharedRef<FAssetEditorMode> InMode)
```

AST · строки 44–47

```
46 Вызывает RemoveEditorMode(InMode->GetModeName())
```

<a id="sym-110108"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 49 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode(FName InModeName)
```

AST · строки 49–65

```
51 Объявляет — TSharedPtr<FAssetEditorMode> ModeToRemove = EditorModes.FindRef(InModeName);
52 Если (!ensureMsgf( ModeToRemove, TEXT("No editor mode named '%s' was added!"), *InModeName.ToString()))
56   Завершает вызов без значения
59 Если (CurrentEditorMode == ModeToRemove)
61   Вызывает SetEditorMode(NAME_None)
64 Вызывает EditorModes.Remove(InModeName)
```

<a id="sym-110109"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorModes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 67 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorModes(TArray<TSharedPtr<FAssetEditorMode>> & OutModes) const
```

AST · строки 67–73

```
69 Перебор — for (const TPair<FName, TSharedPtr<FAssetEditorMode>>& Pair : EditorModes)
71   Вызывает OutModes.Add(Pair.Value)
```

<a id="sym-110110"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 75 · function

```
TSharedPtr<FAssetEditorMode> UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorMode(FName InModeName) const
```

Возвращает результат EditorModes.FindRef с аргументами InModeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает EditorModes.FindRef(InModeName)
```

<a id="sym-110111"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::SetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 80 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::SetEditorMode(FName InModeName)
```

AST · строки 80–153

```
82 Если (CurrentEditorModeName == InModeName)
84   Завершает вызов без значения
87 Если (!ensure(TabManager))
89   Завершает вызов без значения
93 Если (CurrentEditorMode)
96   Объявляет — FAssetEditorModeDeactivateParams DeactivateParams;
97   Записывает в DeactivateParams.Toolkit значение SharedThis(this)
98   Записывает в DeactivateParams.TabManager значение TabManager
99   Вызывает CurrentEditorMode->DeactivateMode(DeactivateParams)
101   Если (TSharedPtr<FExtender> OldToolbarExtender = CurrentEditorMode->GetToolbarExtender())
103     Вызывает RemoveToolbarExtender(OldToolbarExtender)
106   Если (TSharedPtr<FLayoutExtender> OldLayoutExtender = CurrentEditorMode->GetLayoutExtender())
108     Вызывает LayoutExtenders.Remove(OldLayoutExtender)
112 Вызывает RemoveAllToolbarWidgets()
115 Объявляет — TSharedPtr<FAssetEditorMode> NewMode = EditorModes.FindRef(InModeName);
116 Записывает в CurrentEditorMode значение NewMode
117 Записывает в CurrentEditorModeName значение InModeName
120 Если (NewMode)
122   Объявляет — FName ParentName;
123   Объявляет — const FName ToolbarMenuName = GetToolMenuToolbarName(ParentName);
126   Объявляет — FAssetEditorModeActivateParams ActivateParams;
127   Записывает в ActivateParams.Toolkit значение SharedThis(this)
128   Записывает в ActivateParams.TabManager значение TabManager
129   Записывает в ActivateParams.AssetEditorTabsCategory значение AssetEditorTabsCategory
130   Записывает в ActivateParams.CommandList значение ToolkitCommands
131   Записывает в ActivateParams.ToolbarMenuName значение ToolbarMenuName
132   Вызывает NewMode->ActivateMode(ActivateParams)
134   Если (TSharedPtr<FLayoutExtender> NewLayoutExtender = NewMode->GetLayoutExtender())
136     Вызывает LayoutExtenders.Add(NewLayoutExtender)
139   Если (TSharedPtr<FTabManager::FLayout> NewLayout = NewMode->GetDefaultLayout())
141     Вызывает RestoreFromLayout(NewLayout.ToSharedRef())
144   Если (TSharedPtr<FExtender> NewToolbarExtender = NewMode->GetToolbarExtender())
146     Вызывает AddToolbarExtender(NewToolbarExtender)
149   Вызывает OnEditorToolkitModeActivated()
152 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-110112"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::CanSetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 155 · function

```
bool UE::Cameras::FAssetEditorModeManagerToolkit::CanSetEditorMode(FName InModeName) const
```

Возвращает результат EditorModes.Contains с аргументами InModeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает EditorModes.Contains(InModeName)
```

<a id="sym-110113"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::IsEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 160 · function

```
bool UE::Cameras::FAssetEditorModeManagerToolkit::IsEditorMode(FName InModeName) const
```

Результат определяет оператор == для левого операнда CurrentEditorModeName и правого операнда InModeName.

AST · строки 160–163

```
162 Возвращает CurrentEditorModeName == InModeName
```

<a id="sym-110114"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetCurrentEditorModeName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/AssetEditorModeManagerToolkit.cpp, строка 165 · function

```
FName UE::Cameras::FAssetEditorModeManagerToolkit::GetCurrentEditorModeName() const
```

AST · строки 165–168

```
167 Возвращает CurrentEditorModeName
```

<a id="sym-110115"></a>

## UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::CreateInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BlueprintCameraDirectorAssetEditorMode.cpp, строка 10 · function

```
TSharedPtr<FCameraDirectorAssetEditorMode> UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::CreateInstance(UCameraAsset * InCameraAsset)
```

AST · строки 10–18

```
12 Объявляет — UCameraDirector* CameraDirector = InCameraAsset->GetCameraDirector();
13 Если (Cast<UBlueprintCameraDirector>(CameraDirector))
15   Возвращает MakeShared<FBlueprintCameraDirectorAssetEditorMode>(InCameraAsset)
17 Возвращает nullptr
```

<a id="sym-110116"></a>

## UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::FBlueprintCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BlueprintCameraDirectorAssetEditorMode.cpp, строка 20 · function

```
UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::FBlueprintCameraDirectorAssetEditorMode(UCameraAsset * InCameraAsset)
```

AST · строки 20–23

```
21 Инициализирует — : FCameraDirectorAssetEditorMode(InCameraAsset)
22 Пустое тело функции.
```

<a id="sym-110117"></a>

## UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BuildButtonToolkit.cpp, строка 15 · function

```
UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-110118"></a>

## UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BuildButtonToolkit.cpp, строка 19 · function

```
UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit(TScriptInterface<IHasCameraBuildStatus> InTarget)
```

AST · строки 19–22

```
20 Инициализирует — : Target(InTarget)
21 Пустое тело функции.
```

<a id="sym-110119"></a>

## UE::Cameras::FBuildButtonToolkit::SetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BuildButtonToolkit.cpp, строка 24 · function

```
void UE::Cameras::FBuildButtonToolkit::SetTarget(TScriptInterface<IHasCameraBuildStatus> InTarget)
```

Выполняет присваивание Target из InTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в Target значение InTarget
```

<a id="sym-110120"></a>

## UE::Cameras::FBuildButtonToolkit::MakeToolbarButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BuildButtonToolkit.cpp, строка 29 · function

```
FToolMenuEntry UE::Cameras::FBuildButtonToolkit::MakeToolbarButton(TSharedPtr<FUICommandInfo> InCommand)
```

AST · строки 29–35

```
31 Объявляет — FToolMenuEntry BuildButton = FToolMenuEntry::InitToolBarButton(InCommand);
32 Записывает в BuildButton.Icon значение TAttribute<FSlateIcon>(this, &FBuildButtonToolkit::GetBuildButtonIcon)
33 Записывает в BuildButton.ToolTip значение TAttribute<FText>(this, &FBuildButtonToolkit::GetBuildButtonTooltip)
34 Возвращает BuildButton
```

<a id="sym-110121"></a>

## UE::Cameras::FBuildButtonToolkit::GetBuildButtonIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BuildButtonToolkit.cpp, строка 37 · function

```
FSlateIcon UE::Cameras::FBuildButtonToolkit::GetBuildButtonIcon() const
```

AST · строки 37–65

```
39 Объявляет — static const FName BuildStatusBackground("CameraObjectEditor.BuildStatus.Background");
40 Объявляет — static const FName BuildStatusError("CameraObjectEditor.BuildStatus.Overlay.Error");
41 Объявляет — static const FName BuildStatusGood("CameraObjectEditor.BuildStatus.Overlay.Good");
42 Объявляет — static const FName BuildStatusUnknown("CameraObjectEditor.BuildStatus.Overlay.Unknown");
43 Объявляет — static const FName BuildStatusWarning("CameraObjectEditor.BuildStatus.Overlay.Warning");
45 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
47 Объявляет — IHasCameraBuildStatus* Interface = Target.GetInterface();
48 Если (!Interface)
50   Возвращает FSlateIcon(CamerasStyleSetName, BuildStatusBackground, NAME_None, BuildStatusError)
53 Выбор ветви — switch (Interface->GetBuildStatus())
55   Ветка default
56   Ветка ECameraBuildStatus::Dirty
57     Возвращает FSlateIcon(CamerasStyleSetName, BuildStatusBackground, NAME_None, BuildStatusUnknown)
58   Ветка ECameraBuildStatus::WithErrors
59     Возвращает FSlateIcon(CamerasStyleSetName, BuildStatusBackground, NAME_None, BuildStatusError)
60   Ветка ECameraBuildStatus::Clean
61     Возвращает FSlateIcon(CamerasStyleSetName, BuildStatusBackground, NAME_None, BuildStatusGood)
62   Ветка ECameraBuildStatus::CleanWithWarnings
63     Возвращает FSlateIcon(CamerasStyleSetName, BuildStatusBackground, NAME_None, BuildStatusWarning)
```

<a id="sym-110122"></a>

## UE::Cameras::FBuildButtonToolkit::GetBuildButtonTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/BuildButtonToolkit.cpp, строка 67 · function

```
FText UE::Cameras::FBuildButtonToolkit::GetBuildButtonTooltip() const
```

AST · строки 67–87

```
69 Объявляет — IHasCameraBuildStatus* Interface = Target.GetInterface();
70 Если (!Interface)
72   Возвращает LOCTEXT("BuildButtonStatusNoAsset", "No asset is open")
75 Выбор ветви — switch (Interface->GetBuildStatus())
77   Ветка default
78   Ветка ECameraBuildStatus::Dirty
79     Возвращает LOCTEXT("BuildButtonStatusDirty", "Dirty or unknown, should rebuild")
80   Ветка ECameraBuildStatus::WithErrors
81     Возвращает LOCTEXT("BuildButtonStatusWithErrors", "There were errors during the build, see the log window for details")
82   Ветка ECameraBuildStatus::Clean
83     Возвращает LOCTEXT("BuildButtonStatusClean", "Good to go")
84   Ветка ECameraBuildStatus::CleanWithWarnings
85     Возвращает LOCTEXT("BuildButtonStatusCleanWithWarnings", "There were warnings during the build, see the log window for details")
```

<a id="sym-110123"></a>

## UE::Cameras::FCameraAssetEditorToolkit::FCameraAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 54 · function

```
UE::Cameras::FCameraAssetEditorToolkit::FCameraAssetEditorToolkit(UCameraAssetEditor * InOwningAssetEditor)
```

AST · строки 54–90

```
55 Инициализирует — : FAssetEditorModeManagerToolkit(InOwningAssetEditor) , CameraAsset(InOwningAssetEditor->GetCameraAsset()) , StandardLayout(new FStandardToolkitLayout(TEXT("CameraAssetEditor_Layout_v2"))) , BuildButtonToolkit(MakeShared<FBuildButtonToolkit>(CameraAsset)) , BuildLogToolkit(MakeShared<FCameraBuildLogToolkit>())
61 Вызывает CameraAsset->EventHandlers.Register(CameraAssetEventHandler, this)
63 Вызывает StandardLayout->AddBottomTab(SearchTabId)
64 Вызывает StandardLayout->AddBottomTab(MessagesTabId)
65 Вызывает StandardLayout->AddLeftTab(InterfaceParametersTabId, ETabState::OpenedTab)
67 Объявляет — TSharedPtr<FLayoutExtender> NewLayoutExtender = MakeShared<FLayoutExtender>();
69 Вызывает NewLayoutExtender->ExtendStack( FStandardToolkitLayout::BottomStackExtensionId, ELayoutExtensionPosition::After, FTabManager::FTab(SearchTabId, ETabState::ClosedTab))
74 Вызывает NewLayoutExtender->ExtendStack( FStandardToolkitLayout::BottomStackExtensionId, ELayoutExtensionPosition::After, FTabManager::FTab(MessagesTabId, ETabState::ClosedTab))
79 Вызывает NewLayoutExtender->ExtendStack( FStandardToolkitLayout::LeftStackExtensionId, ELayoutExtensionPosition::Above, FTabManager::FTab(InterfaceParametersTabId, ETabState::OpenedTab))
84 Вызывает LayoutExtenders.Add(NewLayoutExtender)
86 Если (GEditor)
88   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-110124"></a>

## UE::Cameras::FCameraAssetEditorToolkit::~FCameraAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 92 · function

```
UE::Cameras::FCameraAssetEditorToolkit::~FCameraAssetEditorToolkit()
```

AST · строки 92–98

```
94 Если (GEditor)
96   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-110125"></a>

## UE::Cameras::FCameraAssetEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 100 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CameraAsset. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Collector.AddReferencedObject(CameraAsset)
```

<a id="sym-110126"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 105 · function

```
FString UE::Cameras::FCameraAssetEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraAssetEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TEXT("FCameraAssetEditorToolkit")
```

<a id="sym-110127"></a>

## UE::Cameras::FCameraAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 110 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 110–131

```
113 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
115 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
117 Вызывает InTabManager->RegisterTabSpawner(SearchTabId, FOnSpawnTab::CreateSP(this, &FCameraAssetEditorToolkit::SpawnTab_Search)) .SetDisplayName(LOCTEXT("Search", "Search")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraAssetEditor.Tabs.Search"))
122 Вызывает InTabManager->RegisterTabSpawner(MessagesTabId, FOnSpawnTab::CreateSP(this, &FCameraAssetEditorToolkit::SpawnTab_Messages)) .SetDisplayName(LOCTEXT("Messages", "Messages")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraAssetEditor.Tabs.Messages"))
127 Вызывает InTabManager->RegisterTabSpawner(InterfaceParametersTabId, FOnSpawnTab::CreateSP(this, &FCameraAssetEditorToolkit::SpawnTab_InterfaceParameters)) .SetDisplayName(LOCTEXT("InterfaceParameters", "Interface Parameters")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.InterfaceParameters"))
```

<a id="sym-110128"></a>

## UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 133 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Search(const FSpawnTabArgs & Args)
```

AST · строки 133–142

```
135 Объявляет — TSharedPtr<SDockTab> SearchTab = SNew(SDockTab) .Label(LOCTEXT("SearchTabTitle", "Search")) [ SearchWidget.ToSharedRef() ];
141 Возвращает SearchTab.ToSharedRef()
```

<a id="sym-110129"></a>

## UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Messages

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 144 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Messages(const FSpawnTabArgs & Args)
```

AST · строки 144–153

```
146 Объявляет — TSharedPtr<SDockTab> MessagesTab = SNew(SDockTab) .Label(LOCTEXT("MessagesTabTitle", "Messages")) [ BuildLogToolkit->GetMessagesWidget().ToSharedRef() ];
152 Возвращает MessagesTab.ToSharedRef()
```

<a id="sym-110130"></a>

## UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_InterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 155 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_InterfaceParameters(const FSpawnTabArgs & Args)
```

AST · строки 155–164

```
157 Объявляет — TSharedPtr<SDockTab> InterfaceParametersTab = SNew(SDockTab) .Label(LOCTEXT("InterfaceParametersTabTitle", "Parameters")) [ InterfaceParametersPanel.ToSharedRef() ];
163 Возвращает InterfaceParametersTab.ToSharedRef()
```

<a id="sym-110131"></a>

## UE::Cameras::FCameraAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 166 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 166–174

```
169 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
171 Вызывает InTabManager->UnregisterTabSpawner(SearchTabId)
172 Вызывает InTabManager->UnregisterTabSpawner(MessagesTabId)
173 Вызывает InTabManager->UnregisterTabSpawner(InterfaceParametersTabId)
```

<a id="sym-110132"></a>

## UE::Cameras::FCameraAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 176 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::CreateWidgets()
```

AST · строки 176–200

```
181 Вызывает RegisterToolbar()
182 Вызывает CreateEditorModeManager()
183 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
185 Записывает в DetailsView значение CreateDetailsView()
190 Записывает в SearchWidget значение SNew(SFindInObjectTreeGraph) .OnGetGraphsToSearch(this, &FCameraAssetEditorToolkit::OnGetGraphsToSearch) .OnJumpToNodeRequested(this, &FCameraAssetEditorToolkit::OnJumpToNode)
195 Записывает в InterfaceParametersPanel значение SNew(SCameraAssetInterfaceParametersPanel, this)
196 Вызывает InterfaceParametersPanel->OnInterfaceParameterSelected().AddSP(this, &FCameraAssetEditorToolkit::OnInterfaceParameterSelected)
199 Вызывает BuildLogToolkit->Initialize("CameraAssetBuildMessages")
```

<a id="sym-110133"></a>

## UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 202 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar()
```

AST · строки 202–250

```
204 Объявляет — FName ParentName;
205 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
206 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
207 Если (!ToolMenus->IsMenuRegistered(MenuName))
209   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
211   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu( MenuName, ParentName, EMultiBoxType::ToolBar);
214   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
215   Объявляет — const FCameraAssetEditorCommands& Commands = FCameraAssetEditorCommands::Get();
217   Вызывает ToolbarMenu->AddDynamicSection("Tools", FNewToolMenuDelegate::CreateLambda( [&Commands](UToolMenu* InMenu) { UCameraAssetEditorMenuContext* Context = InMenu->FindContext<UCameraAssetEditorMenuContext>(); FCameraAssetEditorToolkit* This = Context ? Context->Toolkit.Pin().Get() : nullptr; if (!ensure(This)) { return; } FToolMenuSection& ToolsSection = InMenu->AddSection("Tools"); ToolsSection.AddEntry(This->BuildButtonToolkit->MakeToolbarButton(Commands.Build)); ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FindInCamera)); }), InsertAfterAssetSection)
233   Объявляет — FToolMenuSection& ModesSection = ToolbarMenu->AddSection("EditorModes", TAttribute<FText>(), InsertAfterAssetSection);
234   Вызывает ModesSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ShowCameraDirector))
235   Вызывает ModesSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ShowSharedTransitions))
238 Объявляет — TSharedRef<IGameplayCamerasFamily> Family = IGameplayCamerasFamily::CreateFamily(CameraAsset).ToSharedRef();
239 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
240 Вызывает AddToolbarExtender(ToolbarExtender)
241 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this, Family](FToolBarBuilder& Builder) { AddToolbarWidget(SNew(SCameraFamilyShortcutBar, SharedThis(this), Family)); }) )
```

<a id="sym-110134"></a>

## UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar::__anon9521f2170102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 219 · function

```
UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar::__anon9521f2170102(UToolMenu* InMenu)
```

Лямбда AST · строки 219–230

```
218 Захват лямбды — [&Commands]
220 Объявляет — UCameraAssetEditorMenuContext* Context = InMenu->FindContext<UCameraAssetEditorMenuContext>();
221 Объявляет — FCameraAssetEditorToolkit* This = Context ? Context->Toolkit.Pin().Get() : nullptr;
222 Если (!ensure(This))
224   Завершает вызов без значения
227 Объявляет — FToolMenuSection& ToolsSection = InMenu->AddSection("Tools");
228 Вызывает ToolsSection.AddEntry(This->BuildButtonToolkit->MakeToolbarButton(Commands.Build))
229 Вызывает ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FindInCamera))
```

<a id="sym-110135"></a>

## UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar::__anon9521f2170202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 246 · function

```
UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar::__anon9521f2170202(FToolBarBuilder& Builder)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [this, Family]
247 Вызывает AddToolbarWidget(SNew(SCameraFamilyShortcutBar, SharedThis(this), Family))
```

<a id="sym-110136"></a>

## UE::Cameras::FCameraAssetEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 252 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 252–259

```
254 Вызывает FBaseAssetToolkit::InitToolMenuContext(MenuContext)
256 Объявляет — UCameraAssetEditorMenuContext* Context = NewObject<UCameraAssetEditorMenuContext>();
257 Записывает в Context->Toolkit значение SharedThis(this)
258 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-110137"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 261 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor()
```

AST · строки 261–335

```
263 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShared<FExtender>();
265 Вызывает MenuExtender->AddMenuExtension( "AssetEditorActions", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FCameraAssetEditorToolkit::FillCameraMenu))
271 Вызывает AddMenuExtender(MenuExtender)
273 Записывает в Settings значение GetMutableDefault<UGameplayCamerasEditorSettings>()
275 Объявляет — const FName CameraDirectorModeName = FCameraDirectorAssetEditorMode::ModeName;
276 Вызывает AddEditorMode(CreateCameraDirectorAssetEditorMode().ToSharedRef())
278 Объявляет — const FName SharedTransitionsModeName = FCameraSharedTransitionsAssetEditorMode::ModeName;
279 Вызывает AddEditorMode(MakeShared<FCameraSharedTransitionsAssetEditorMode>(CameraAsset))
281 Объявляет — const FCameraAssetEditorCommands& Commands = FCameraAssetEditorCommands::Get();
282 Объявляет — TMap<FName, TSharedPtr<FUICommandInfo>> ModeCommands;
283 Вызывает ModeCommands.Add(CameraDirectorModeName, Commands.ShowCameraDirector)
284 Вызывает ModeCommands.Add(SharedTransitionsModeName, Commands.ShowSharedTransitions)
285 Перебор — for (auto& Pair : ModeCommands)
287   Вызывает ToolkitCommands->MapAction( Pair.Value, FExecuteAction::CreateSP(this, &FCameraAssetEditorToolkit::SetEditorMode, Pair.Key), FCanExecuteAction::CreateSP(this, &FCameraAssetEditorToolkit::CanSetEditorMode, Pair.Key), FIsActionChecked::CreateSP(this, &FCameraAssetEditorToolkit::IsEditorMode, Pair.Key))
294 Вызывает ToolkitCommands->MapAction( Commands.ChangeCameraDirector, FExecuteAction::CreateSP(this, &FCameraAssetEditorToolkit::OnChangeCameraDirector))
298 Вызывает ToolkitCommands->MapAction( Commands.Build, FExecuteAction::CreateSP(this, &FCameraAssetEditorToolkit::OnBuild))
302 Вызывает ToolkitCommands->MapAction( Commands.FindInCamera, FExecuteAction::CreateSP(this, &FCameraAssetEditorToolkit::OnFindInCamera))
306 Вызывает BuildLogToolkit->OnRequestJumpToObject().BindSP(this, &FCameraAssetEditorToolkit::OnJumpToObject)
308 Вызывает ToolkitCommands->MapAction( Commands.RenameInterfaceParameter, FExecuteAction::CreateSPLambda(this, [this]() { InterfaceParametersPanel->RenameSelectedParameter(); }))
315 Вызывает ToolkitCommands->MapAction( Commands.DeleteInterfaceParameter, FExecuteAction::CreateSPLambda(this, [this]() { InterfaceParametersPanel->DeleteSelectedParameter(); }))
322 Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
323 Записывает в LiveEditManager значение GameplayCamerasModule.GetLiveEditManager()
325 Объявляет — const FName InitialModeName = !Settings->LastCameraAssetToolkitModeName.IsNone() ? Settings->LastCameraAssetToolkitModeName : CameraDirectorModeName;
327 Вызывает SetEditorMode(InitialModeName)
329 Вызывает UpgradeLegacyCameraAssets()
334 Вызывает FCameraAssetBuilder::BuildDefaultInterfaceIfNeeded(CameraAsset)
```

<a id="sym-110138"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor::__anon9521f2170302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 311 · function

```
UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor::__anon9521f2170302()
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [this]
312 Вызывает InterfaceParametersPanel->RenameSelectedParameter()
```

<a id="sym-110139"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor::__anon9521f2170402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 318 · function

```
UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor::__anon9521f2170402()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this]
319 Вызывает InterfaceParametersPanel->DeleteSelectedParameter()
```

<a id="sym-110140"></a>

## UE::Cameras::FCameraAssetEditorToolkit::CreateCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 337 · function

```
TSharedPtr<FAssetEditorMode> UE::Cameras::FCameraAssetEditorToolkit::CreateCameraDirectorAssetEditorMode()
```

AST · строки 337–355

```
339 Объявляет — IGameplayCamerasEditorModule& GameplayCamerasEditorModule = IGameplayCamerasEditorModule::Get();
341 Объявляет — TSharedPtr<FCameraDirectorAssetEditorMode> CameraDirectorEditor;
342 Перебор — for (const FOnCreateCameraDirectorAssetEditorMode& EditorCreator : GameplayCamerasEditorModule.GetCameraDirectorEditorCreators())
344   Записывает в CameraDirectorEditor значение EditorCreator.Execute(CameraAsset)
345   Если (CameraDirectorEditor)
347     Выходит из ближайшего цикла или switch — break;
350 Если (!CameraDirectorEditor)
352   Записывает в CameraDirectorEditor значение MakeShared<FCameraDirectorAssetEditorMode>(CameraAsset)
354 Возвращает CameraDirectorEditor
```

<a id="sym-110141"></a>

## UE::Cameras::FCameraAssetEditorToolkit::FillCameraMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 357 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::FillCameraMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 357–364

```
359 Объявляет — const FCameraAssetEditorCommands& Commands = FCameraAssetEditorCommands::Get();
361 Вызывает MenuBuilder.BeginSection(TEXT("Camera"), LOCTEXT("CameraMenuTitle", "Camera"))
362 Вызывает MenuBuilder.AddMenuEntry(Commands.ChangeCameraDirector)
363 Вызывает MenuBuilder.EndSection()
```

<a id="sym-110142"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 366 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 366–369

```
368 Вызывает SetMenuOverlay(FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UCameraAsset::StaticClass()))
```

<a id="sym-110143"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnEditorToolkitModeActivated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 371 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnEditorToolkitModeActivated()
```

AST · строки 371–375

```
373 Записывает в Settings->LastCameraAssetToolkitModeName значение GetCurrentEditorModeName()
374 Вызывает Settings->SaveConfig()
```

<a id="sym-110144"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnCameraDirectorChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 377 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnCameraDirectorChanged(UCameraAsset * InCameraAsset,const TCameraPropertyChangedEvent<UCameraDirector * > & Event)
```

AST · строки 377–389

```
379 Объявляет — const FName CameraDirectorModeName = FCameraDirectorAssetEditorMode::ModeName;
381 Вызывает RemoveEditorMode(CameraDirectorModeName)
383 Вызывает AddEditorMode(CreateCameraDirectorAssetEditorMode().ToSharedRef())
385 Если (GetCurrentEditorModeName().IsNone())
387   Вызывает SetEditorMode(CameraDirectorModeName)
```

<a id="sym-110145"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnChangeCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 391 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnChangeCameraDirector()
```

AST · строки 391–403

```
393 Объявляет — FCameraDirectorClassPicker Picker;
394 Объявляет — TSubclassOf<UCameraDirector> ChosenClass;
395 Объявляет — const bool bPressedOk = Picker.PickCameraDirectorClass(ChosenClass);
396 Если (bPressedOk && ChosenClass != CameraAsset->GetCameraDirector()->GetClass())
398   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeCameraDirector", "Change Camera Director"));
400   Объявляет — UCameraDirector* NewCameraDirector = NewObject<UCameraDirector>(CameraAsset, ChosenClass, NAME_None, RF_Transactional);
401   Вызывает CameraAsset->SetCameraDirector(NewCameraDirector)
```

<a id="sym-110146"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 405 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnBuild()
```

AST · строки 405–447

```
407 Объявляет — using namespace UE::Cameras;
409 Если (!CameraAsset)
411   Завершает вызов без значения
414 Объявляет — FCameraBuildLog BuildLog;
415 Объявляет — FCameraBuildContext BuildContext(BuildLog, ECameraBuildReason::UserAction);
416 Объявляет — FCameraAssetBuilder Builder(BuildContext);
417 Вызывает Builder.BuildCamera(CameraAsset)
419 Вызывает BuildLogToolkit->PopulateMessageListing(BuildLog)
421 Если (CameraAsset->GetBuildStatus() != ECameraBuildStatus::Clean)
423   Вызывает TabManager->TryInvokeTab(MessagesTabId)
426 Вызывает DetailsView->RequestForceRefresh()
428 Объявляет — TConstArrayView<UObject*> BuiltObjects = Builder.GetBuiltReferencedAssets();
429 Перебор — for (UObject* BuiltObject : BuiltObjects)
431   Если (UCameraRigAsset* CameraRigAsset = Cast<UCameraRigAsset>(BuiltObject))
433     Объявляет — FCameraRigPackages BuiltPackages;
434     Вызывает CameraRigAsset->GatherPackages(BuiltPackages)
436     Перебор — for (const UPackage* BuiltPackage : BuiltPackages)
438       Вызывает LiveEditManager->NotifyPostBuildAsset(BuiltPackage)
443 Если (FBlueprintActionDatabase* Database = FBlueprintActionDatabase::TryGet())
445   Вызывает Database->RefreshAssetActions(CameraAsset)
```

<a id="sym-110147"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnFindInCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 449 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnFindInCamera()
```

AST · строки 449–453

```
451 Вызывает TabManager->TryInvokeTab(SearchTabId)
452 Вызывает SearchWidget->FocusSearchEditBox()
```

<a id="sym-110148"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 455 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

AST · строки 455–460

```
457 Объявляет — TSharedPtr<FCameraSharedTransitionsAssetEditorMode> SharedTransitionsMode = GetTypedEditorMode<FCameraSharedTransitionsAssetEditorMode>( FCameraSharedTransitionsAssetEditorMode::ModeName);
459 Вызывает SharedTransitionsMode->OnGetGraphsToSearch(OutSources)
```

<a id="sym-110149"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnJumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 462 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnJumpToNode(UEdGraphNode * Node,FName PinName)
```

AST · строки 462–469

```
465 Объявляет — TSharedPtr<FCameraSharedTransitionsAssetEditorMode> SharedTransitionsMode = GetTypedEditorMode<FCameraSharedTransitionsAssetEditorMode>( FCameraSharedTransitionsAssetEditorMode::ModeName);
467 Вызывает SetEditorMode(FCameraSharedTransitionsAssetEditorMode::ModeName)
468 Вызывает SharedTransitionsMode->JumpToNode(Node, PinName)
```

<a id="sym-110150"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 471 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject(UObject * Object)
```

Передаёт управление OnJumpToObject с аргументами Object, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает OnJumpToObject(Object, NAME_None)
```

<a id="sym-110151"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 476 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject(UObject * Object,FName PropertyName)
```

AST · строки 476–520

```
478 Объявляет — bool bFindInCameraDirector = false;
479 Объявляет — bool bFindInCameraRig = false;
480 Объявляет — bool bFindInSharedTranstions = false;
481 Объявляет — UObject* CurOuter = Object;
482 Цикл с условием — while (CurOuter != nullptr)
484   Если (CurOuter->IsA<UCameraDirector>())
486     Записывает в bFindInCameraDirector значение true
487     Выходит из ближайшего цикла или switch — break;
489   Если (CurOuter->IsA<UCameraRigAsset>())
491     Записывает в bFindInCameraRig значение true
492     Выходит из ближайшего цикла или switch — break;
494   Если (CurOuter == CameraAsset)
496     Записывает в bFindInSharedTranstions значение true
497     Выходит из ближайшего цикла или switch — break;
500   Записывает в CurOuter значение CurOuter->GetOuter()
503 Если (bFindInCameraDirector)
505   Объявляет — TSharedPtr<FCameraDirectorAssetEditorMode> DirectorMode = GetTypedEditorMode<FCameraDirectorAssetEditorMode>( FCameraDirectorAssetEditorMode::ModeName);
507   Вызывает SetEditorMode(FCameraDirectorAssetEditorMode::ModeName)
508   Вызывает DirectorMode->JumpToObject(Object, PropertyName)
509   Завершает вызов без значения
512 Если (bFindInSharedTranstions)
514   Объявляет — TSharedPtr<FCameraSharedTransitionsAssetEditorMode> SharedTransitionsMode = GetTypedEditorMode<FCameraSharedTransitionsAssetEditorMode>( FCameraSharedTransitionsAssetEditorMode::ModeName);
516   Вызывает SetEditorMode(FCameraSharedTransitionsAssetEditorMode::ModeName)
517   Вызывает SharedTransitionsMode->JumpToObject(Object, PropertyName)
518   Завершает вызов без значения
```

<a id="sym-110152"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 522 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::OnInterfaceParameterSelected(UCameraAssetInterfaceParameter * InterfaceParameter)
```

Передаёт управление DetailsView->SetObject с аргументами InterfaceParameter. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает DetailsView->SetObject(InterfaceParameter)
```

<a id="sym-110153"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 527 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::PostUndo(bool bSuccess)
```

Передаёт управление InterfaceParametersPanel->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает InterfaceParametersPanel->RequestListRefresh()
```

<a id="sym-110154"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 532 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::PostRedo(bool bSuccess)
```

Передаёт управление InterfaceParametersPanel->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает InterfaceParametersPanel->RequestListRefresh()
```

<a id="sym-110155"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 537 · function

```
FText UE::Cameras::FCameraAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Camera Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает LOCTEXT("AppLabel", "Camera Asset")
```

<a id="sym-110156"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 542 · function

```
FName UE::Cameras::FCameraAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 542–546

```
544 Объявляет — static FName SequencerName("CameraAssetEditor");
545 Возвращает SequencerName
```

<a id="sym-110157"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 548 · function

```
FString UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 548–551

```
550 Возвращает LOCTEXT("WorldCentricTabPrefix", "Camera Asset ").ToString()
```

<a id="sym-110158"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 553 · function

```
FLinearColor UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-110159"></a>

## UE::Cameras::FCameraAssetEditorToolkit::UpgradeLegacyCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraAssetEditorToolkit.cpp, строка 558 · function

```
void UE::Cameras::FCameraAssetEditorToolkit::UpgradeLegacyCameraAssets()
```

AST с фрагментами · строки 558–705

```
560 Если (!CameraAsset)
562   Завершает вызов без значения
565 Объявляет — UPackage* CameraAssetPackage = CameraAsset->GetOutermost();
566 Если (!CameraAssetPackage || CameraAssetPackage == GetTransientPackage())
568   Завершает вызов без значения
573 Объявляет — TSet<UCameraRigAsset*> KnownCameraRigs;
575 Объявляет — TArray<UObject*> ObjectsInPackage;
576 Вызывает GetObjectsWithPackage(CameraAssetPackage, ObjectsInPackage)
577 Перебор — for (UObject* Object : ObjectsInPackage)
579   Если (UCameraRigAsset* CameraRig = Cast<UCameraRigAsset>(Object))
581     Вызывает KnownCameraRigs.Add(CameraRig)
586   Если (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object))
588     Если (KnownCameraRigs.Contains(Cast<UCameraRigAsset>(Redirector->DestinationObject)))
590       Вызывает CameraAsset->Modify()
592       Вызывает Redirector->ClearFlags(RF_Public | RF_Standalone)
593       Записывает в Redirector->DestinationObject значение nullptr
600 Если (KnownCameraRigs.IsEmpty())
602   Завершает вызов без значения
606 Объявляет — FScopedSlowTask SlowTask(KnownCameraRigs.Num() + 1, LOCTEXT("UpgradeLegacyCameraAssets", "Upgrading legacy camera asset"));
608 Вызывает SlowTask.MakeDialog(true)
610 Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
611 Объявляет — IAssetTools& AssetTools = IAssetTools::Get();
613 Объявляет — TArray<UPackage*> PackagesToSave;
614 Вызывает PackagesToSave.Add(CameraAssetPackage)
620 Вызывает SlowTask.EnterProgressFrame()
622 Объявляет — TArray<FName> OnDiskReferencers;
623 Вызывает AssetRegistry.GetReferencers(CameraAssetPackage->GetFName(), OnDiskReferencers)
624 Объявляет — TArray<UObject*> KnownCameraRigsArray(KnownCameraRigs.Array());
626 Перебор — for (FName OnDiskReferencer : OnDiskReferencers)
628   Объявляет — UPackage* ReferencerPackage = FindPackage(nullptr, *OnDiskReferencer.ToString());
629   Если (!ReferencerPackage)
631     Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(OnDiskReferencer);
632     Записывает в ReferencerPackage значение LoadPackage(nullptr, PackagePath, LOAD_None)
634   Если (!ensure(ReferencerPackage))
636     Переходит к следующей итерации — continue;
639   Объявляет — UObject* ReferencingAsset = ReferencerPackage->FindAssetInPackage();
640   Если (!ensure(ReferencingAsset))
642     Переходит к следующей итерации — continue;
645   Объявляет — FObjectReferenceFinder ReferenceFinder(ReferencingAsset, KnownCameraRigsArray);
646   Вызывает ReferenceFinder.CollectReferences()
648   Если (ReferenceFinder.HasAnyObjectReference())
650     Вызывает ReferencingAsset->Modify()
651     Вызывает ReferencerPackage->MarkPackageDirty()
652     Вызывает PackagesToSave.Add(ReferencerPackage)
658 Объявляет — const FString CameraRigsBaseName = CameraAsset->GetName();
659 Объявляет — const FString CameraRigsBasePath = FPaths::GetPath(CameraAssetPackage->GetPathName());
660 Объявляет — const EObjectFlags CameraRigFlags = RF_Public | RF_Standalone | RF_Transactional;
662 Перебор — for (UCameraRigAsset* CameraRig : KnownCameraRigs)
664   Вызывает SlowTask.EnterProgressFrame()
667   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString CameraRigName = CameraRig->Interface.GetDisplayName();
669   Если (CameraRigName.IsEmpty())
671     Записывает в CameraRigName значение CameraRig->GetName()
673   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FString CameraRigPackageName = FString::Printf(TEXT("%s_%s"), *CameraRigsBaseName, *CameraRigName);
676   Объявляет — FString CameraRigPackagePath;
677   Объявляет — FString CameraRigAssetName;
678   Вызывает AssetTools.CreateUniqueAssetName( CameraRigsBasePath / CameraRigPackageName, FString(), CameraRigPackagePath, CameraRigAssetName)
682   Объявляет — UPackage* CameraRigPackage = CreatePackage(*CameraRigPackagePath);
683   Вызывает CameraRig->Rename(*CameraRigAssetName, CameraRigPackage, REN_DontCreateRedirectors)
684   Вызывает CameraRig->SetFlags(CameraRigFlags)
687   Вызывает AssetRegistry.AssetCreated(CameraRig)
689   Вызывает CameraRigPackage->MarkPackageDirty()
691   Вызывает PackagesToSave.Add(CameraRigPackage)
695 Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
696 Записывает в SaveParams.bCheckDirty значение false
697 Записывает в SaveParams.bPromptToSave значение true
698 Записывает в SaveParams.Title значение LOCTEXT("SaveUpgradedAsset_Title", "Save upgraded packages")
699 Записывает в SaveParams.Message значение LOCTEXT( "SaveUpgradedAsset_Message", "This camera asset had legacy private camera rigs. " "They have been re-created as standalone assets, and referencing packages have been fixed up. " "Please save all new and modified packages.")
704 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, SaveParams)
```

<a id="sym-110160"></a>

## UE::Cameras::FCameraBuildLogToolkit::FCameraBuildLogToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraBuildLogToolkit.cpp, строка 16 · function

```
UE::Cameras::FCameraBuildLogToolkit::FCameraBuildLogToolkit()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-110161"></a>

## UE::Cameras::FCameraBuildLogToolkit::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraBuildLogToolkit.cpp, строка 20 · function

```
void UE::Cameras::FCameraBuildLogToolkit::Initialize(FName InLogName)
```

AST · строки 20–39

```
22 Если (InLogName.IsNone())
24   Записывает в InLogName значение "CameraBuildLogMessages"
28 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
29 Объявляет — FMessageLogInitializationOptions LogOptions;
30 Записывает в LogOptions.bShowPages значение false
31 Записывает в LogOptions.bShowFilters значение false
32 Записывает в LogOptions.bAllowClear значение false
33 Записывает в LogOptions.MaxPageCount значение 1
34 Записывает в MessageListing значение MessageLogModule.CreateLogListing(InLogName, LogOptions)
35 Вызывает MessageListing->OnMessageTokenClicked().AddSP(this, &FCameraBuildLogToolkit::OnMessageTokenClicked)
38 Записывает в MessagesWidget значение MessageLogModule.CreateLogListingWidget(MessageListing.ToSharedRef())
```

<a id="sym-110162"></a>

## UE::Cameras::FCameraBuildLogToolkit::PopulateMessageListing

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraBuildLogToolkit.cpp, строка 41 · function

```
void UE::Cameras::FCameraBuildLogToolkit::PopulateMessageListing(FCameraBuildLog & InBuildLog)
```

AST · строки 41–71

```
43 Если (!ensureMsgf(MessageListing, TEXT("This toolkit wasn't initialized")))
45   Завершает вызов без значения
48 Вызывает MessageListing->ClearMessages()
50 Перебор — for (const FCameraBuildLogMessage& Message : InBuildLog.GetMessages())
52   Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = FTokenizedMessage::Create(Message.Severity);
54   Если (Message.Object)
56     Объявляет — TSharedRef<FUObjectToken> ObjectToken = FUObjectToken::Create( Message.Object, FText::FromName(Message.Object->GetFName()));
61     Объявляет — static auto DummyActivation = [](const TSharedRef<class IMessageToken>&) {};
62     Вызывает ObjectToken->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda(DummyActivation))
64     Вызывает TokenizedMessage->AddToken(ObjectToken)
67   Вызывает TokenizedMessage->AddToken(FTextToken::Create(Message.Text))
69   Вызывает MessageListing->AddMessage(TokenizedMessage)
```

<a id="sym-110163"></a>

## UE::Cameras::FCameraBuildLogToolkit::PopulateMessageListing::__anond64f65a20102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraBuildLogToolkit.cpp, строка 61 · function

```
UE::Cameras::FCameraBuildLogToolkit::PopulateMessageListing::__anond64f65a20102(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Пустое тело функции.
```

<a id="sym-110164"></a>

## UE::Cameras::FCameraBuildLogToolkit::OnMessageTokenClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraBuildLogToolkit.cpp, строка 73 · function

```
void UE::Cameras::FCameraBuildLogToolkit::OnMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

AST · строки 73–83

```
75 Если (InMessageToken->GetType() == EMessageToken::Object)
77   Объявляет — const TSharedRef<FUObjectToken> ObjectToken = StaticCastSharedRef<FUObjectToken>(InMessageToken);
78   Если (UObject* Object = ObjectToken->GetObject().Get())
80     Вызывает RequestJumpToObject.ExecuteIfBound(Object)
```

<a id="sym-110165"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::FCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraDirectorAssetEditorMode.cpp, строка 22 · function

```
UE::Cameras::FCameraDirectorAssetEditorMode::FCameraDirectorAssetEditorMode(UCameraAsset * InCameraAsset)
```

AST · строки 22–32

```
23 Инициализирует — : FAssetEditorMode(ModeName) , CameraAsset(InCameraAsset)
26 Записывает в StandardLayout значение MakeShared<FStandardToolkitLayout>("CameraAssetEditor_Mode_CameraDirector_Layout_v1")
28 Вызывает StandardLayout->AddCenterTab(DirectorEditorTabId)
31 Записывает в DefaultLayout значение StandardLayout->GetLayout()
```

<a id="sym-110166"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::OnActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraDirectorAssetEditorMode.cpp, строка 34 · function

```
void UE::Cameras::FCameraDirectorAssetEditorMode::OnActivateMode(const FAssetEditorModeActivateParams & InParams)
```

AST · строки 34–53

```
36 Если (!bInitializedToolkit)
38   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
39   Объявляет — FDetailsViewArgs DetailsViewArgs;
40   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
41   Записывает в DetailsViewArgs.bHideSelectionTip значение true
42   Записывает в DetailsViewArgs.NotifyHook значение this
43   Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
45   Записывает в bInitializedToolkit значение true
48 Вызывает DetailsView->SetObject(CameraAsset->GetCameraDirector())
50 Вызывает InParams.TabManager->RegisterTabSpawner(DirectorEditorTabId, FOnSpawnTab::CreateSP(this, &FCameraDirectorAssetEditorMode::SpawnTab_DirectorEditor)) .SetDisplayName(LOCTEXT("CameraDirectorEditor", "Camera Director")) .SetGroup(InParams.AssetEditorTabsCategory.ToSharedRef())
```

<a id="sym-110167"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::SpawnTab_DirectorEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraDirectorAssetEditorMode.cpp, строка 55 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraDirectorAssetEditorMode::SpawnTab_DirectorEditor(const FSpawnTabArgs & Args)
```

AST · строки 55–64

```
57 Объявляет — TSharedPtr<SDockTab> DirectorEditorTab = SNew(SDockTab) .Label(LOCTEXT("CameraDirectorEditorTabTitle", "Camera Director")) [ DetailsView.ToSharedRef() ];
63 Возвращает DirectorEditorTab.ToSharedRef()
```

<a id="sym-110168"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::OnDeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraDirectorAssetEditorMode.cpp, строка 66 · function

```
void UE::Cameras::FCameraDirectorAssetEditorMode::OnDeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

Передаёт управление InParams.TabManager->UnregisterTabSpawner с аргументами DirectorEditorTabId. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает InParams.TabManager->UnregisterTabSpawner(DirectorEditorTabId)
```

<a id="sym-110169"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraDirectorAssetEditorMode.cpp, строка 71 · function

```
void UE::Cameras::FCameraDirectorAssetEditorMode::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 71–77

```
73 Если (CameraAsset)
75   Вызывает CameraAsset->DirtyBuildStatus()
```

<a id="sym-110170"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::JumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraDirectorAssetEditorMode.cpp, строка 79 · function

```
bool UE::Cameras::FCameraDirectorAssetEditorMode::JumpToObject(UObject * InObject,FName InPropertyName)
```

AST · строки 79–86

```
81 Если (InObject == CameraAsset->GetCameraDirector())
83   Возвращает true
85 Возвращает false
```

<a id="sym-110171"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::FCameraObjectInterfaceParametersToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 18 · function

```
UE::Cameras::FCameraObjectInterfaceParametersToolkit::FCameraObjectInterfaceParametersToolkit()
```

AST · строки 18–26

```
20 Вызывает SAssignNew(PanelContainer, SBox)
22 Если (GEditor)
24   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-110172"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::~FCameraObjectInterfaceParametersToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 28 · function

```
UE::Cameras::FCameraObjectInterfaceParametersToolkit::~FCameraObjectInterfaceParametersToolkit()
```

AST · строки 28–34

```
30 Если (GEditor)
32   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-110173"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::SetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 36 · function

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::SetCameraObject(UBaseCameraObject * InCameraObject)
```

AST · строки 36–50

```
38 Если (CameraObject != InCameraObject)
40   Вызывает PanelContainer->SetContent(SNullWidget::NullWidget)
42   Записывает в CameraObject значение InCameraObject
44   Если (CameraObject)
46     Записывает в Panel значение SNew(SCameraObjectInterfaceParametersPanel, this)
47     Вызывает PanelContainer->SetContent(Panel.ToSharedRef())
```

<a id="sym-110174"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::GetInterfaceParametersPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 52 · function

```
TSharedPtr<SWidget> UE::Cameras::FCameraObjectInterfaceParametersToolkit::GetInterfaceParametersPanel() const
```

AST · строки 52–55

```
54 Возвращает PanelContainer
```

<a id="sym-110175"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 57 · function

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostUndo(bool bSuccess)
```

Передаёт управление Panel->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Panel->RequestListRefresh()
```

<a id="sym-110176"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 62 · function

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostRedo(bool bSuccess)
```

Передаёт управление Panel->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Panel->RequestListRefresh()
```

<a id="sym-110177"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::RenameSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 67 · function

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::RenameSelectedParameter()
```

Передаёт управление Panel->RenameSelectedParameter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Panel->RenameSelectedParameter()
```

<a id="sym-110178"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::DeleteSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraObjectInterfaceParametersToolkit.cpp, строка 72 · function

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::DeleteSelectedParameter()
```

Передаёт управление Panel->DeleteSelectedParameter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Panel->DeleteSelectedParameter()
```

<a id="sym-110179"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::FCameraRigAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 46 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::FCameraRigAssetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 46–72

```
47 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
49 Записывает в Impl значение MakeShared<FCameraRigAssetEditorToolkitBase>(TEXT("CameraRigAssetEditor_Layout_v6"))
50 Записывает в BuildButtonToolkit значение MakeShared<FBuildButtonToolkit>()
51 Записывает в BuildLogToolkit значение MakeShared<FCameraBuildLogToolkit>()
52 Записывает в CurveEditorToolkit значение MakeShared<FCurveEditorToolkit>()
53 Записывает в InterfaceParametersToolkit значение MakeShared<FCameraObjectInterfaceParametersToolkit>()
56 Объявляет — TSharedPtr<FStandardToolkitLayout> StandardLayout = Impl->GetStandardLayout();
58 Вызывает StandardLayout->AddBottomTab(SearchTabId)
59 Вызывает StandardLayout->AddBottomTab(MessagesTabId)
60 Вызывает StandardLayout->AddBottomTab(CurvesTabId)
61 Вызывает StandardLayout->AddLeftTab(InterfaceParametersTabId, ETabState::OpenedTab)
63 Записывает в StandaloneDefaultLayout значение StandardLayout->GetLayout()
65 Объявляет — UClass* NodeGraphSchemaClass = UCameraRigCameraNodeGraphSchema::StaticClass();
66 Объявляет — UCameraRigCameraNodeGraphSchema* DefaultNodeGraphSchema = Cast<UCameraRigCameraNodeGraphSchema>(NodeGraphSchemaClass->GetDefaultObject());
67 Записывает в NodeGraphConfig значение DefaultNodeGraphSchema->BuildGraphConfig()
69 Объявляет — UClass* TransitionSchemaClass = UCameraRigTransitionGraphSchema::StaticClass();
70 Объявляет — UCameraRigTransitionGraphSchema* DefaultTransitionGraphSchema = Cast<UCameraRigTransitionGraphSchema>(TransitionSchemaClass->GetDefaultObject());
71 Записывает в TransitionGraphConfig значение DefaultTransitionGraphSchema->BuildGraphConfig()
```

<a id="sym-110180"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::~FCameraRigAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 74 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::~FCameraRigAssetEditorToolkit()
```

AST · строки 74–77

```
76 Вызывает FRichCurveDetailsCustomization::OnInvokeCurveEditor().RemoveAll(this)
```

<a id="sym-110181"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 79 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::SetCameraRigAsset(UCameraRigAsset * InCameraRig)
```

AST · строки 79–91

```
81 Вызывает EventHandler.Unlink()
83 Вызывает Impl->SetCameraRigAsset(InCameraRig)
84 Вызывает BuildButtonToolkit->SetTarget(InCameraRig)
85 Вызывает InterfaceParametersToolkit->SetCameraObject(InCameraRig)
87 Если (InCameraRig && bIsInitialized)
89   Вызывает InCameraRig->EventHandlers.Register(EventHandler, this)
```

<a id="sym-110182"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 93 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 93–121

```
96 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
98 Вызывает Impl->RegisterTabSpawners(InTabManager, AssetEditorTabsCategory)
100 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
102 Вызывает InTabManager->RegisterTabSpawner(SearchTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkit::SpawnTab_Search)) .SetDisplayName(LOCTEXT("Search", "Search")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.Search"))
107 Вызывает InTabManager->RegisterTabSpawner(MessagesTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkit::SpawnTab_Messages)) .SetDisplayName(LOCTEXT("Messages", "Messages")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.Messages"))
112 Вызывает InTabManager->RegisterTabSpawner(CurvesTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkit::SpawnTab_Curves)) .SetDisplayName(LOCTEXT("Curves", "Curves")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.Curves"))
117 Вызывает InTabManager->RegisterTabSpawner(InterfaceParametersTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkit::SpawnTab_InterfaceParameters)) .SetDisplayName(LOCTEXT("InterfaceParameters", "Interface Parameters")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.InterfaceParameters"))
```

<a id="sym-110183"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 123 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Search(const FSpawnTabArgs & Args)
```

AST · строки 123–132

```
125 Объявляет — TSharedPtr<SDockTab> SearchTab = SNew(SDockTab) .Label(LOCTEXT("SearchTabTitle", "Search")) [ SearchWidget.ToSharedRef() ];
131 Возвращает SearchTab.ToSharedRef()
```

<a id="sym-110184"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Messages

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 134 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Messages(const FSpawnTabArgs & Args)
```

AST · строки 134–143

```
136 Объявляет — TSharedPtr<SDockTab> MessagesTab = SNew(SDockTab) .Label(LOCTEXT("MessagesTabTitle", "Messages")) [ BuildLogToolkit->GetMessagesWidget().ToSharedRef() ];
142 Возвращает MessagesTab.ToSharedRef()
```

<a id="sym-110185"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Curves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 145 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Curves(const FSpawnTabArgs & Args)
```

AST · строки 145–160

```
147 Если (!CurveEditorToolkit->IsInitialized())
149   Вызывает CurveEditorToolkit->Initialize()
152 Объявляет — TSharedPtr<SDockTab> CurvesTab = SNew(SDockTab) .Label(LOCTEXT("CurvesTabTitle", "Curves")) .OnTabClosed(this, &FCameraRigAssetEditorToolkit::OnCurvesTabClosed) [ CurveEditorToolkit->GetCurveEditorWidget().ToSharedRef() ];
159 Возвращает CurvesTab.ToSharedRef()
```

<a id="sym-110186"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_InterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 162 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_InterfaceParameters(const FSpawnTabArgs & Args)
```

AST · строки 162–171

```
164 Объявляет — TSharedPtr<SDockTab> InterfaceParametersTab = SNew(SDockTab) .Label(LOCTEXT("InterfaceParametersTabTitle", "Parameters")) [ InterfaceParametersToolkit->GetInterfaceParametersPanel().ToSharedRef() ];
170 Возвращает InterfaceParametersTab.ToSharedRef()
```

<a id="sym-110187"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnCurvesTabClosed

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 173 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnCurvesTabClosed(TSharedRef<SDockTab> InTab)
```

AST · строки 173–182

```
175 Если (CurveEditorToolkit->IsInitialized())
177   Вызывает InTab->ClearContent()
180   Вызывает CurveEditorToolkit->Shutdown()
```

<a id="sym-110188"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 184 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 184–195

```
187 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
189 Вызывает Impl->UnregisterTabSpawners(InTabManager)
191 Вызывает InTabManager->UnregisterTabSpawner(SearchTabId)
192 Вызывает InTabManager->UnregisterTabSpawner(MessagesTabId)
193 Вызывает InTabManager->UnregisterTabSpawner(CurvesTabId)
194 Вызывает InTabManager->UnregisterTabSpawner(InterfaceParametersTabId)
```

<a id="sym-110189"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 197 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::CreateWidgets()
```

AST · строки 197–229

```
203 Вызывает RegisterToolbar()
204 Вызывает CreateEditorModeManager()
205 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
209 Вызывает Impl->CreateWidgets()
213 Записывает в DetailsView значение Impl->GetDetailsView()
216 Объявляет — TSharedPtr<SCameraRigAssetEditor> CameraRigEditorWidget = Impl->GetCameraRigAssetEditor();
217 Объявляет — TArray<UEdGraph*> CameraRigGraphs;
218 Вызывает CameraRigEditorWidget->GetGraphs(CameraRigGraphs)
219 Записывает в SearchWidget значение SNew(SFindInObjectTreeGraph) .OnGetGraphsToSearch(this, &FCameraRigAssetEditorToolkit::OnGetGraphsToSearch) .OnJumpToNodeRequested(this, &FCameraRigAssetEditorToolkit::OnJumpToNode)
224 Вызывает BuildLogToolkit->Initialize("CameraRigAssetBuildMessages")
227 Вызывает InterfaceParametersToolkit->OnInterfaceParameterSelected().AddSP(this, &FCameraRigAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected)
228 Вызывает InterfaceParametersToolkit->OnSearchInterfaceParameterNodes().AddSP(this, &FCameraRigAssetEditorToolkit::OnSearchCameraObjectInterfaceParameterNodes)
```

<a id="sym-110190"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 231 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar()
```

AST · строки 231–277

```
233 Объявляет — FName ParentName;
234 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
235 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
236 Если (!ToolMenus->IsMenuRegistered(MenuName))
238   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
239   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
241   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu( MenuName, ParentName, EMultiBoxType::ToolBar);
244   Вызывает ToolbarMenu->AddDynamicSection("Tools", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UCameraRigAssetEditorMenuContext* Context = InMenu->FindContext<UCameraRigAssetEditorMenuContext>(); FCameraRigAssetEditorToolkit* This = Context ? Context->Toolkit.Pin().Get() : nullptr; if (!ensure(This)) { return; } const FCameraRigAssetEditorCommands& Commands = FCameraRigAssetEditorCommands::Get(); FToolMenuSection& ToolsSection = InMenu->AddSection("Tools"); ToolsSection.AddEntry(This->BuildButtonToolkit->MakeToolbarButton(Commands.Build)); ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FindInCameraRig)); }), InsertAfterAssetSection)
262   Вызывает Impl->BuildToolbarMenu(ToolbarMenu)
265 Объявляет — TSharedRef<IGameplayCamerasFamily> Family = IGameplayCamerasFamily::CreateFamily(Impl->GetCameraRigAsset()).ToSharedRef();
266 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
267 Вызывает AddToolbarExtender(ToolbarExtender)
268 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this, Family](FToolBarBuilder& Builder) { AddToolbarWidget(SNew(SCameraFamilyShortcutBar, SharedThis(this), Family)); }) )
```

<a id="sym-110191"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar::__anon40fd5fb90102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 246 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar::__anon40fd5fb90102(UToolMenu* InMenu)
```

Лямбда AST · строки 246–259

```
245 Захват лямбды — []
247 Объявляет — UCameraRigAssetEditorMenuContext* Context = InMenu->FindContext<UCameraRigAssetEditorMenuContext>();
248 Объявляет — FCameraRigAssetEditorToolkit* This = Context ? Context->Toolkit.Pin().Get() : nullptr;
249 Если (!ensure(This))
251   Завершает вызов без значения
254 Объявляет — const FCameraRigAssetEditorCommands& Commands = FCameraRigAssetEditorCommands::Get();
256 Объявляет — FToolMenuSection& ToolsSection = InMenu->AddSection("Tools");
257 Вызывает ToolsSection.AddEntry(This->BuildButtonToolkit->MakeToolbarButton(Commands.Build))
258 Вызывает ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FindInCameraRig))
```

<a id="sym-110192"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar::__anon40fd5fb90202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 273 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar::__anon40fd5fb90202(FToolBarBuilder& Builder)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [this, Family]
274 Вызывает AddToolbarWidget(SNew(SCameraFamilyShortcutBar, SharedThis(this), Family))
```

<a id="sym-110193"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 279 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 279–286

```
281 Вызывает FBaseAssetToolkit::InitToolMenuContext(MenuContext)
283 Объявляет — UCameraRigAssetEditorMenuContext* Context = NewObject<UCameraRigAssetEditorMenuContext>();
284 Записывает в Context->Toolkit значение SharedThis(this)
285 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-110194"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 288 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor()
```

AST · строки 288–342

```
290 Вызывает Impl->BindCommands(ToolkitCommands)
292 Объявляет — const FCameraRigAssetEditorCommands& Commands = FCameraRigAssetEditorCommands::Get();
294 Вызывает ToolkitCommands->MapAction( Commands.Build, FExecuteAction::CreateSP(this, &FCameraRigAssetEditorToolkit::OnBuild))
298 Вызывает ToolkitCommands->MapAction( Commands.FindInCameraRig, FExecuteAction::CreateSP(this, &FCameraRigAssetEditorToolkit::OnFindInCameraRig))
302 Вызывает BuildLogToolkit->OnRequestJumpToObject().BindSPLambda(this, [this](UObject* Object) { TSharedPtr<SCameraRigAssetEditor> CameraRigEditorWidget = Impl->GetCameraRigAssetEditor(); CameraRigEditorWidget->FindAndJumpToObjectNode(Object); })
308 Вызывает ToolkitCommands->MapAction( Commands.RenameInterfaceParameter, FExecuteAction::CreateSPLambda(this, [this]() { InterfaceParametersToolkit->RenameSelectedParameter(); }))
315 Вызывает ToolkitCommands->MapAction( Commands.DeleteInterfaceParameter, FExecuteAction::CreateSPLambda(this, [this]() { InterfaceParametersToolkit->DeleteSelectedParameter(); }))
322 Объявляет — IGameplayCamerasModule& GameplayCamerasModule = FModuleManager::GetModuleChecked<IGameplayCamerasModule>("GameplayCameras");
323 Записывает в LiveEditManager значение GameplayCamerasModule.GetLiveEditManager()
325 Вызывает Impl->SetLiveEditManager(LiveEditManager)
327 Вызывает RegenerateMenusAndToolbars()
329 Если (UCameraRigAsset* CameraRig = Impl->GetCameraRigAsset())
331   Объявляет — TArray<UObject*> CameraRigObjects;
332   Объявляет — UPackage* CameraRigPackage = CameraRig->GetPackage();
333   Вызывает GetObjectsWithPackage(CameraRigPackage, CameraRigObjects)
334   Вызывает CurveEditorToolkit->AddCurveOwners(CameraRigObjects)
336   Вызывает CameraRig->EventHandlers.Register(EventHandler, this)
339 Вызывает FRichCurveDetailsCustomization::OnInvokeCurveEditor().AddSP(this, &FCameraRigAssetEditorToolkit::OnInvokeCurveEditor)
341 Записывает в bIsInitialized значение true
```

<a id="sym-110195"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor::__anon40fd5fb90302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 303 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor::__anon40fd5fb90302(UObject* Object)
```

Лямбда AST · строки 303–306

```
302 Захват лямбды — [this]
304 Объявляет — TSharedPtr<SCameraRigAssetEditor> CameraRigEditorWidget = Impl->GetCameraRigAssetEditor();
305 Вызывает CameraRigEditorWidget->FindAndJumpToObjectNode(Object)
```

<a id="sym-110196"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor::__anon40fd5fb90402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 311 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor::__anon40fd5fb90402()
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [this]
312 Вызывает InterfaceParametersToolkit->RenameSelectedParameter()
```

<a id="sym-110197"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor::__anon40fd5fb90502

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 318 · function

```
UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor::__anon40fd5fb90502()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this]
319 Вызывает InterfaceParametersToolkit->DeleteSelectedParameter()
```

<a id="sym-110198"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 344 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 344–347

```
346 Вызывает SetMenuOverlay(FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UCameraRigAsset::StaticClass()))
```

<a id="sym-110199"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 349 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected(UCameraObjectInterfaceParameterBase * Object)
```

Передаёт управление DetailsView->SetObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает DetailsView->SetObject(Object)
```

<a id="sym-110200"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnSearchCameraObjectInterfaceParameterNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 354 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnSearchCameraObjectInterfaceParameterNodes(UCameraObjectInterfaceParameterBase * Object)
```

AST · строки 354–359

```
356 Вызывает TabManager->TryInvokeTab(SearchTabId)
358 Вызывает SearchWidget->Search(Object->InterfaceParameterName)
```

<a id="sym-110201"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 361 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnBuild()
```

AST · строки 361–395

```
363 Объявляет — UCameraRigAsset* CameraRigAsset = Impl->GetCameraRigAsset();
364 Если (!CameraRigAsset)
366   Завершает вызов без значения
369 Объявляет — FCameraBuildLog BuildLog;
370 Объявляет — FCameraBuildContext BuildContext(BuildLog, ECameraBuildReason::UserAction);
371 Объявляет — FCameraRigAssetBuilder Builder(BuildContext);
372 Вызывает Builder.BuildCameraRig(CameraRigAsset)
374 Вызывает BuildLogToolkit->PopulateMessageListing(BuildLog)
376 Если (CameraRigAsset->BuildStatus != ECameraBuildStatus::Clean)
378   Вызывает TabManager->TryInvokeTab(MessagesTabId)
381 Вызывает DetailsView->RequestForceRefresh()
383 Объявляет — FCameraRigPackages BuiltPackages;
384 Вызывает CameraRigAsset->GatherPackages(BuiltPackages)
386 Перебор — for (const UPackage* BuiltPackage : BuiltPackages)
388   Вызывает LiveEditManager->NotifyPostBuildAsset(BuiltPackage)
391 Если (FBlueprintActionDatabase* Database = FBlueprintActionDatabase::TryGet())
393   Вызывает Database->RefreshAssetActions(CameraRigAsset)
```

<a id="sym-110202"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnFindInCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 397 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnFindInCameraRig()
```

AST · строки 397–401

```
399 Вызывает TabManager->TryInvokeTab(SearchTabId)
400 Вызывает SearchWidget->FocusSearchEditBox()
```

<a id="sym-110203"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 403 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

AST · строки 403–412

```
405 Объявляет — TArray<UEdGraph*> Graphs;
406 Объявляет — TSharedPtr<SCameraRigAssetEditor> CameraRigEditor = Impl->GetCameraRigAssetEditor();
407 Вызывает CameraRigEditor->GetGraphs(Graphs)
408 Перебор — for (UEdGraph* Graph : Graphs)
410   Вызывает OutSources.Add(FFindInObjectTreeGraphSource{ Graph })
```

<a id="sym-110204"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnJumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 414 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnJumpToNode(UEdGraphNode * Node,FName PinName)
```

AST · строки 414–418

```
416 Объявляет — TSharedPtr<SCameraRigAssetEditor> CameraRigEditor = Impl->GetCameraRigAssetEditor();
417 Вызывает CameraRigEditor->JumpToNode(Node, PinName)
```

<a id="sym-110205"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnInvokeCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 420 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnInvokeCurveEditor(UObject * Object,FName PropertyName)
```

AST · строки 420–429

```
422 Объявляет — UPackage* Package = Impl->GetCameraRigAsset()->GetPackage();
423 Если (Object->IsIn(Package))
425   Вызывает TabManager->TryInvokeTab(CurvesTabId)
427   Вызывает CurveEditorToolkit->SelectCurves(Object, PropertyName)
```

<a id="sym-110206"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectAddedToGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 431 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectAddedToGraph(const FName GraphName,UObject * Object)
```

AST · строки 431–439

```
433 Объявляет — ECameraRigAssetEditorMode CurrentMode = Impl->GetCameraRigEditorMode();
434 Если ((GraphName == UCameraRigAsset::NodeTreeGraphName && CurrentMode == ECameraRigAssetEditorMode::NodeGraph) || (GraphName == UCameraRigAsset::TransitionsGraphName && CurrentMode == ECameraRigAssetEditorMode::TransitionGraph))
437   Вызывает CurveEditorToolkit->AddCurveOwner(Object)
```

<a id="sym-110207"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectRemovedFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 441 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectRemovedFromGraph(const FName GraphName,UObject * Object)
```

AST · строки 441–449

```
443 Объявляет — ECameraRigAssetEditorMode CurrentMode = Impl->GetCameraRigEditorMode();
444 Если ((GraphName == UCameraRigAsset::NodeTreeGraphName && CurrentMode == ECameraRigAssetEditorMode::NodeGraph) || (GraphName == UCameraRigAsset::TransitionsGraphName && CurrentMode == ECameraRigAssetEditorMode::TransitionGraph))
447   Вызывает CurveEditorToolkit->RemoveCurveOwner(Object)
```

<a id="sym-110208"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 451 · function

```
FText UE::Cameras::FCameraRigAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Camera Rig Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает LOCTEXT("AppLabel", "Camera Rig Asset")
```

<a id="sym-110209"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 456 · function

```
FName UE::Cameras::FCameraRigAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 456–460

```
458 Объявляет — static FName ToolkitName("CameraRigAssetEditor");
459 Возвращает ToolkitName
```

<a id="sym-110210"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 462 · function

```
FString UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 462–465

```
464 Возвращает LOCTEXT("WorldCentricTabPrefix", "Camera Rig Asset ").ToString()
```

<a id="sym-110211"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkit.cpp, строка 467 · function

```
FLinearColor UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-110212"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::FCameraRigAssetEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 29 · function

```
UE::Cameras::FCameraRigAssetEditorToolkitBase::FCameraRigAssetEditorToolkitBase(FName InLayoutName)
```

AST · строки 29–35

```
30 Инициализирует — : StandardLayout(new FStandardToolkitLayout(InLayoutName))
32 Вызывает StandardLayout->AddLeftTab(ToolboxTabId)
33 Вызывает StandardLayout->AddCenterTab(CameraRigEditorTabId)
34 Вызывает StandardLayout->AddRightTab(DetailsViewTabId)
```

<a id="sym-110213"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::~FCameraRigAssetEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 37 · function

```
UE::Cameras::FCameraRigAssetEditorToolkitBase::~FCameraRigAssetEditorToolkitBase()
```

AST · строки 37–43

```
39 Если (CameraRigEditorWidget)
41   Вызывает CameraRigEditorWidget->RemoveOnAnyGraphChanged(this)
```

<a id="sym-110214"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 45 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CameraRigAsset. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Collector.AddReferencedObject(CameraRigAsset)
```

<a id="sym-110215"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 50 · function

```
FString UE::Cameras::FCameraRigAssetEditorToolkitBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraRigAssetEditorToolkitBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT("FCameraRigAssetEditorToolkitBase")
```

<a id="sym-110216"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 55 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigAsset(UCameraRigAsset * InCameraRig)
```

AST · строки 55–63

```
57 Записывает в CameraRigAsset значение InCameraRig
59 Если (CameraRigEditorWidget)
61   Вызывает CameraRigEditorWidget->SetCameraRigAsset(InCameraRig)
```

<a id="sym-110217"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 65 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::RegisterTabSpawners(TSharedRef<FTabManager> InTabManager,TSharedPtr<FWorkspaceItem> InAssetEditorTabsCategory)
```

AST · строки 65–82

```
67 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
69 Вызывает InTabManager->RegisterTabSpawner(ToolboxTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkitBase::SpawnTab_Toolbox)) .SetDisplayName(LOCTEXT("Toolbox", "Toolbox")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.Toolbox"))
74 Вызывает InTabManager->RegisterTabSpawner(CameraRigEditorTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkitBase::SpawnTab_CameraRigEditor)) .SetDisplayName(LOCTEXT("CameraRigEditor", "Camera Rig")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef())
78 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabId, FOnSpawnTab::CreateSP(this, &FCameraRigAssetEditorToolkitBase::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-110218"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Toolbox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 84 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Toolbox(const FSpawnTabArgs & Args)
```

AST · строки 84–93

```
86 Объявляет — TSharedPtr<SDockTab> ToolboxTab = SNew(SDockTab) .Label(LOCTEXT("ToolboxTabTitle", "Toolbox")) [ ToolboxWidget.ToSharedRef() ];
92 Возвращает ToolboxTab.ToSharedRef()
```

<a id="sym-110219"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_CameraRigEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 95 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_CameraRigEditor(const FSpawnTabArgs & Args)
```

AST · строки 95–104

```
97 Объявляет — TSharedPtr<SDockTab> CameraRigEditorTab = SNew(SDockTab) .Label(LOCTEXT("CameraRigEditorTabTitle", "Camera Rig Editor")) [ CameraRigEditorWidget.ToSharedRef() ];
103 Возвращает CameraRigEditorTab.ToSharedRef()
```

<a id="sym-110220"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Details

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 106 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 106–115

```
108 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label(LOCTEXT("DetailsTitle", "Details")) [ DetailsView.ToSharedRef() ];
114 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-110221"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 117 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::UnregisterTabSpawners(TSharedRef<FTabManager> InTabManager)
```

AST · строки 117–122

```
119 Вызывает InTabManager->UnregisterTabSpawner(ToolboxTabId)
120 Вызывает InTabManager->UnregisterTabSpawner(CameraRigEditorTabId)
121 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabId)
```

<a id="sym-110222"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 124 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::CreateWidgets()
```

AST · строки 124–144

```
127 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
128 Объявляет — FDetailsViewArgs DetailsViewArgs;
129 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
130 Записывает в DetailsViewArgs.bHideSelectionTip значение true
131 Записывает в DetailsViewArgs.NotifyHook значение this
132 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
135 Записывает в CameraRigEditorWidget значение SNew(SCameraRigAssetEditor) .DetailsView(DetailsView) .CameraRigAsset(CameraRigAsset)
138 Вызывает CameraRigEditorWidget->AddOnAnyGraphChanged(FOnGraphChanged::FDelegate::CreateSP( this, &FCameraRigAssetEditorToolkitBase::OnAnyGraphChanged))
142 Записывает в ToolboxWidget значение SNew(SObjectTreeGraphToolbox) .GraphConfig(CameraRigEditorWidget->GetFocusedGraphConfig())
```

<a id="sym-110223"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::BuildToolbarMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 146 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::BuildToolbarMenu(UToolMenu * ToolbarMenu)
```

AST · строки 146–156

```
148 Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
149 Объявляет — const FCameraRigAssetEditorCommands& Commands = FCameraRigAssetEditorCommands::Get();
151 Объявляет — FToolMenuSection& GraphsSection = ToolbarMenu->AddSection("Graphs", TAttribute<FText>(), InsertAfterAssetSection);
153 Вызывает GraphsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FocusHome))
154 Вызывает GraphsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ShowNodeHierarchy))
155 Вызывает GraphsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ShowTransitions))
```

<a id="sym-110224"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::BindCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 158 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::BindCommands(TSharedRef<FUICommandList> CommandList)
```

AST · строки 158–179

```
160 Объявляет — const FCameraRigAssetEditorCommands& Commands = FCameraRigAssetEditorCommands::Get();
162 Объявляет — TSharedRef<SCameraRigAssetEditor> CameraRigEditor = CameraRigEditorWidget.ToSharedRef();
164 Вызывает CommandList->MapAction( Commands.FocusHome, FExecuteAction::CreateSP(CameraRigEditor, &SCameraRigAssetEditor::FocusHome))
168 Вызывает CommandList->MapAction( Commands.ShowNodeHierarchy, FExecuteAction::CreateSP(this, &FCameraRigAssetEditorToolkitBase::SetCameraRigEditorMode, ECameraRigAssetEditorMode::NodeGraph), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCameraRigAssetEditorToolkitBase::IsCameraRigEditorMode, ECameraRigAssetEditorMode::NodeGraph))
174 Вызывает CommandList->MapAction( Commands.ShowTransitions, FExecuteAction::CreateSP(this, &FCameraRigAssetEditorToolkitBase::SetCameraRigEditorMode, ECameraRigAssetEditorMode::TransitionGraph), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCameraRigAssetEditorToolkitBase::IsCameraRigEditorMode, ECameraRigAssetEditorMode::TransitionGraph))
```

<a id="sym-110225"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 181 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 181–197

```
184 Если (CameraRigAsset)
186   Записывает в CameraRigAsset->BuildStatus значение ECameraBuildStatus::Dirty
189 Если (LiveEditManager && PropertyChangedEvent.GetNumObjectsBeingEdited() > 0)
191   Объявляет — const UCameraNode* EditedCameraNode = Cast<UCameraNode>(PropertyChangedEvent.GetObjectBeingEdited(0));
192   Если (EditedCameraNode)
194     Вызывает LiveEditManager->NotifyPostEditChangeProperty(EditedCameraNode, PropertyChangedEvent)
```

<a id="sym-110226"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 199 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigEditorMode(ECameraRigAssetEditorMode InEditorMode)
```

AST · строки 199–203

```
201 Вызывает CameraRigEditorWidget->SetEditorMode(InEditorMode)
202 Вызывает ToolboxWidget->SetGraphConfig(CameraRigEditorWidget->GetFocusedGraphConfig())
```

<a id="sym-110227"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::IsCameraRigEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 205 · function

```
bool UE::Cameras::FCameraRigAssetEditorToolkitBase::IsCameraRigEditorMode(ECameraRigAssetEditorMode InEditorMode) const
```

Возвращает результат CameraRigEditorWidget->IsEditorMode с аргументами InEditorMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает CameraRigEditorWidget->IsEditorMode(InEditorMode)
```

<a id="sym-110228"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 210 · function

```
ECameraRigAssetEditorMode UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigEditorMode() const
```

Возвращает результат CameraRigEditorWidget->GetEditorMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает CameraRigEditorWidget->GetEditorMode()
```

<a id="sym-110229"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::OnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 215 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::OnAnyGraphChanged(const FEdGraphEditAction & InEditAction)
```

AST · строки 215–222

```
218 Если (CameraRigAsset)
220   Записывает в CameraRigAsset->BuildStatus значение ECameraBuildStatus::Dirty
```

<a id="sym-110230"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SetLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigAssetEditorToolkitBase.cpp, строка 224 · function

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::SetLiveEditManager(TSharedPtr<IGameplayCamerasLiveEditManager> InLiveEditManager)
```

Выполняет присваивание LiveEditManager из InLiveEditManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–227

```
226 Записывает в LiveEditManager значение InLiveEditManager
```

<a id="sym-110231"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::FCameraRigProxyAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 20 · function

```
UE::Cameras::FCameraRigProxyAssetEditorToolkit::FCameraRigProxyAssetEditorToolkit(UCameraRigProxyAssetEditor * InOwningAssetEditor)
```

AST · строки 20–35

```
21 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
24 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout("CameraRigProxyAssetEditor_Layout") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(DetailsViewTabId, ETabState::OpenedTab) ->SetForegroundTab(DetailsViewTabId) ) )
```

<a id="sym-110232"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::~FCameraRigProxyAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 37 · function

```
UE::Cameras::FCameraRigProxyAssetEditorToolkit::~FCameraRigProxyAssetEditorToolkit()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-110233"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::SetCameraRigProxyAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 41 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::SetCameraRigProxyAsset(UCameraRigProxyAsset * InCameraRigProxyAsset)
```

Выполняет присваивание CameraRigProxyAsset из InCameraRigProxyAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в CameraRigProxyAsset значение InCameraRigProxyAsset
```

<a id="sym-110234"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 46 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CameraRigProxyAsset. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Collector.AddReferencedObject(CameraRigProxyAsset)
```

<a id="sym-110235"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 51 · function

```
FString UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraRigProxyAssetEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает TEXT("FCameraRigProxyAssetEditorToolkit")
```

<a id="sym-110236"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 56 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 56–65

```
59 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
61 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabId, FOnSpawnTab::CreateSP(this, &FCameraRigProxyAssetEditorToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-110237"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 67 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 67–73

```
70 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
72 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabId)
```

<a id="sym-110238"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 75 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::CreateWidgets()
```

AST · строки 75–85

```
81 Вызывает RegisterToolbar()
82 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
84 Записывает в DetailsView значение CreateDetailsView()
```

<a id="sym-110239"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 87 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterToolbar()
```

AST · строки 87–101

```
89 Объявляет — TSharedRef<IGameplayCamerasFamily> Family = IGameplayCamerasFamily::CreateFamily(CameraRigProxyAsset).ToSharedRef();
90 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
91 Вызывает AddToolbarExtender(ToolbarExtender)
92 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this, Family](FToolBarBuilder& Builder) { AddToolbarWidget(SNew(SCameraFamilyShortcutBar, SharedThis(this), Family)); }) )
```

<a id="sym-110240"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterToolbar::__anon527a75bb0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 97 · function

```
UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterToolbar::__anon527a75bb0102(FToolBarBuilder& Builder)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this, Family]
98 Вызывает AddToolbarWidget(SNew(SCameraFamilyShortcutBar, SharedThis(this), Family))
```

<a id="sym-110241"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 103 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostInitAssetEditor()
```

Передаёт управление RegenerateMenusAndToolbars без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-110242"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 108 · function

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 108–111

```
110 Вызывает SetMenuOverlay(FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UCameraRigProxyAsset::StaticClass()))
```

<a id="sym-110243"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 113 · function

```
FText UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Camera Rig Proxy Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает LOCTEXT("AppLabel", "Camera Rig Proxy Asset")
```

<a id="sym-110244"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 118 · function

```
FName UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 118–122

```
120 Объявляет — static FName SequencerName("CameraRigProxyAssetEditor");
121 Возвращает SequencerName
```

<a id="sym-110245"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 124 · function

```
FString UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 124–127

```
126 Возвращает LOCTEXT("WorldCentricTabPrefix", "Camera Rig Proxy Asset ").ToString()
```

<a id="sym-110246"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigProxyAssetEditorToolkit.cpp, строка 129 · function

```
FLinearColor UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-110247"></a>

## UE::Cameras::Internal::FCameraRigTransitionEditorToolkitBaseImpl::FCameraRigTransitionEditorToolkitBaseImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 24 · function

```
UE::Cameras::Internal::FCameraRigTransitionEditorToolkitBaseImpl::FCameraRigTransitionEditorToolkitBaseImpl()
```

AST · строки 24–26

```
25 Инициализирует — : FCameraRigTransitionEditorToolkitBase(TEXT("CameraRigTransitionEditor_Layout_v2"))
26 Пустое тело функции.
```

<a id="sym-110248"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::FCameraRigTransitionEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 31 · function

```
UE::Cameras::FCameraRigTransitionEditorToolkit::FCameraRigTransitionEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 31–38

```
32 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
34 Записывает в Impl значение MakeShared<Internal::FCameraRigTransitionEditorToolkitBaseImpl>()
37 Записывает в StandaloneDefaultLayout значение Impl->GetStandardLayout()->GetLayout()
```

<a id="sym-110249"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::SetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 40 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::SetTransitionOwner(UObject * InTransitionOwner)
```

Передаёт управление Impl->SetTransitionOwner с аргументами InTransitionOwner. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Impl->SetTransitionOwner(InTransitionOwner)
```

<a id="sym-110250"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 45 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 45–51

```
48 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
50 Вызывает Impl->RegisterTabSpawners(InTabManager, AssetEditorTabsCategory)
```

<a id="sym-110251"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 53 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 53–59

```
56 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
58 Вызывает Impl->UnregisterTabSpawners(InTabManager)
```

<a id="sym-110252"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 61 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::CreateWidgets()
```

AST · строки 61–74

```
67 Вызывает RegisterToolbar()
68 Вызывает CreateEditorModeManager()
69 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
73 Вызывает Impl->CreateWidgets()
```

<a id="sym-110253"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 76 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterToolbar()
```

AST · строки 76–89

```
78 Объявляет — FName ParentName;
79 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
80 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
81 Если (!ToolMenus->IsMenuRegistered(MenuName))
83   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
85   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu( MenuName, ParentName, EMultiBoxType::ToolBar);
87   Вызывает Impl->BuildToolbarMenu(ToolbarMenu)
```

<a id="sym-110254"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 91 · function

```
FText UE::Cameras::FCameraRigTransitionEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Camera Transitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("AppLabel", "Camera Transitions")
```

<a id="sym-110255"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 96 · function

```
FName UE::Cameras::FCameraRigTransitionEditorToolkit::GetToolkitFName() const
```

AST · строки 96–100

```
98 Объявляет — static FName ToolkitName("CameraRigTransitionEditor");
99 Возвращает ToolkitName
```

<a id="sym-110256"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 102 · function

```
FString UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 102–105

```
104 Возвращает LOCTEXT("WorldCentricTabPrefix", "Camera Transitions ").ToString()
```

<a id="sym-110257"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkit.cpp, строка 107 · function

```
FLinearColor UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.1f, 0.8f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FLinearColor(0.1f, 0.8f, 0.2f, 0.5f)
```

<a id="sym-110258"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::FCameraRigTransitionEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 29 · function

```
UE::Cameras::FCameraRigTransitionEditorToolkitBase::FCameraRigTransitionEditorToolkitBase(FName InLayoutName)
```

AST · строки 29–35

```
30 Инициализирует — : StandardLayout(new FStandardToolkitLayout(InLayoutName))
32 Вызывает StandardLayout->AddLeftTab(ToolboxTabId)
33 Вызывает StandardLayout->AddCenterTab(TransitionEditorTabId)
34 Вызывает StandardLayout->AddRightTab(DetailsViewTabId)
```

<a id="sym-110259"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::~FCameraRigTransitionEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 37 · function

```
UE::Cameras::FCameraRigTransitionEditorToolkitBase::~FCameraRigTransitionEditorToolkitBase()
```

AST · строки 37–43

```
39 Если (TransitionEditorWidget)
41   Вызывает TransitionEditorWidget->RemoveOnGraphChanged(this)
```

<a id="sym-110260"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 45 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TransitionOwner. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Collector.AddReferencedObject(TransitionOwner)
```

<a id="sym-110261"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 50 · function

```
FString UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraRigTransitionEditorToolkitBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT("FCameraRigTransitionEditorToolkitBase")
```

<a id="sym-110262"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 55 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::SetTransitionOwner(UObject * InTransitionOwner)
```

AST · строки 55–63

```
57 Записывает в TransitionOwner значение InTransitionOwner
59 Если (TransitionEditorWidget)
61   Вызывает TransitionEditorWidget->SetTransitionOwner(InTransitionOwner)
```

<a id="sym-110263"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 65 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::RegisterTabSpawners(TSharedRef<FTabManager> InTabManager,TSharedPtr<FWorkspaceItem> InAssetEditorTabsCategory)
```

AST · строки 65–82

```
67 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
69 Вызывает InTabManager->RegisterTabSpawner(ToolboxTabId, FOnSpawnTab::CreateSP(this, &FCameraRigTransitionEditorToolkitBase::SpawnTab_Toolbox)) .SetDisplayName(LOCTEXT("Toolbox", "Toolbox")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraRigAssetEditor.Tabs.Toolbox"))
74 Вызывает InTabManager->RegisterTabSpawner(TransitionEditorTabId, FOnSpawnTab::CreateSP(this, &FCameraRigTransitionEditorToolkitBase::SpawnTab_TransitionEditor)) .SetDisplayName(LOCTEXT("TransitionEditor", "Camera Transitions")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef())
78 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabId, FOnSpawnTab::CreateSP(this, &FCameraRigTransitionEditorToolkitBase::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-110264"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Toolbox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 84 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Toolbox(const FSpawnTabArgs & Args)
```

AST · строки 84–93

```
86 Объявляет — TSharedPtr<SDockTab> ToolboxTab = SNew(SDockTab) .Label(LOCTEXT("ToolboxTabTitle", "Toolbox")) [ ToolboxWidget.ToSharedRef() ];
92 Возвращает ToolboxTab.ToSharedRef()
```

<a id="sym-110265"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_TransitionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 95 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_TransitionEditor(const FSpawnTabArgs & Args)
```

AST · строки 95–104

```
97 Объявляет — TSharedPtr<SDockTab> TransitionEditorTab = SNew(SDockTab) .Label(LOCTEXT("TransitionEditorTabTitle", "Camera Transitions")) [ TransitionEditorWidget.ToSharedRef() ];
103 Возвращает TransitionEditorTab.ToSharedRef()
```

<a id="sym-110266"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Details

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 106 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 106–115

```
108 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label(LOCTEXT("BaseDetailsTitle", "Details")) [ DetailsView.ToSharedRef() ];
114 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-110267"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 117 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::UnregisterTabSpawners(TSharedRef<FTabManager> InTabManager)
```

AST · строки 117–122

```
119 Вызывает InTabManager->UnregisterTabSpawner(ToolboxTabId)
120 Вызывает InTabManager->UnregisterTabSpawner(TransitionEditorTabId)
121 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabId)
```

<a id="sym-110268"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 124 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::CreateWidgets()
```

AST · строки 124–151

```
127 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
128 Объявляет — FDetailsViewArgs DetailsViewArgs;
129 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
130 Записывает в DetailsViewArgs.bHideSelectionTip значение true
131 Записывает в DetailsViewArgs.NotifyHook значение this
132 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
134 Объявляет — TSubclassOf<UCameraRigTransitionGraphSchemaBase> SchemaClass = GetTransitionGraphSchemaClass();
136 Объявляет — FGraphAppearanceInfo GraphAppearanceInfo;
137 Вызывает GetTransitionGraphAppearanceInfo(GraphAppearanceInfo)
140 Записывает в TransitionEditorWidget значение SNew(SCameraRigTransitionEditor) .DetailsView(DetailsView) .TransitionOwner(TransitionOwner) .TransitionGraphSchemaClass(SchemaClass) .TransitionGraphEditorAppearance(GraphAppearanceInfo)
145 Вызывает TransitionEditorWidget->AddOnGraphChanged(FOnGraphChanged::FDelegate::CreateSP( this, &FCameraRigTransitionEditorToolkitBase::OnTransitionGraphChanged))
149 Записывает в ToolboxWidget значение SNew(SObjectTreeGraphToolbox) .GraphConfig(TransitionEditorWidget->GetTransitionGraphConfig())
```

<a id="sym-110269"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionGraphSchemaClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 153 · function

```
TSubclassOf<UCameraRigTransitionGraphSchemaBase> UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionGraphSchemaClass()
```

Возвращает результат UCameraRigTransitionGraphSchemaBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает UCameraRigTransitionGraphSchemaBase::StaticClass()
```

<a id="sym-110270"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::BuildToolbarMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 158 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::BuildToolbarMenu(UToolMenu * ToolbarMenu)
```

AST · строки 158–163

```
160 Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
161 Объявляет — const FCameraRigTransitionEditorCommands& Commands = FCameraRigTransitionEditorCommands::Get();
162 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
```

<a id="sym-110271"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 165 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 165–172

```
168 Если (IHasCameraBuildStatus* Buildable = Cast<IHasCameraBuildStatus>(TransitionOwner))
170   Вызывает Buildable->DirtyBuildStatus()
```

<a id="sym-110272"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::OnTransitionGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraRigTransitionEditorToolkitBase.cpp, строка 174 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::OnTransitionGraphChanged(const FEdGraphEditAction & InEditAction)
```

AST · строки 174–181

```
177 Если (IHasCameraBuildStatus* Buildable = Cast<IHasCameraBuildStatus>(TransitionOwner))
179   Вызывает Buildable->DirtyBuildStatus()
```

<a id="sym-110273"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::FCameraShakeAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 44 · function

```
UE::Cameras::FCameraShakeAssetEditorToolkit::FCameraShakeAssetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 44–64

```
45 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
47 Записывает в BuildButtonToolkit значение MakeShared<FBuildButtonToolkit>()
48 Записывает в BuildLogToolkit значение MakeShared<FCameraBuildLogToolkit>()
49 Записывает в InterfaceParametersToolkit значение MakeShared<FCameraObjectInterfaceParametersToolkit>()
51 Записывает в StandardLayout значение MakeShared<FStandardToolkitLayout>(TEXT("CameraShakeAssetEditor_Layout_v1"))
53 Вызывает StandardLayout->AddCenterTab(CameraShakeEditorTabId)
55 Вызывает StandardLayout->AddRightTab(DetailsViewTabId)
57 Вызывает StandardLayout->AddBottomTab(SearchTabId)
58 Вызывает StandardLayout->AddBottomTab(MessagesTabId)
60 Вызывает StandardLayout->AddLeftTab(ToolboxTabId)
61 Вызывает StandardLayout->AddLeftTab(InterfaceParametersTabId, ETabState::OpenedTab)
63 Записывает в StandaloneDefaultLayout значение StandardLayout->GetLayout()
```

<a id="sym-110274"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::~FCameraShakeAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 66 · function

```
UE::Cameras::FCameraShakeAssetEditorToolkit::~FCameraShakeAssetEditorToolkit()
```

AST · строки 66–72

```
68 Если (!GExitPurge)
70   Вызывает DiscardNodeGraphEditor()
```

<a id="sym-110275"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 74 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CameraShakeAsset. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Collector.AddReferencedObject(CameraShakeAsset)
```

<a id="sym-110276"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 79 · function

```
FString UE::Cameras::FCameraShakeAssetEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraRigAssetEditorToolkitBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("FCameraRigAssetEditorToolkitBase")
```

<a id="sym-110277"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SetCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 84 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::SetCameraShakeAsset(UCameraShakeAsset * InCameraShake)
```

AST · строки 84–90

```
86 Записывает в CameraShakeAsset значение InCameraShake
88 Вызывает BuildButtonToolkit->SetTarget(InCameraShake)
89 Вызывает InterfaceParametersToolkit->SetCameraObject(InCameraShake)
```

<a id="sym-110278"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetCameraShakeAssetName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 92 · function

```
FText UE::Cameras::FCameraShakeAssetEditorToolkit::GetCameraShakeAssetName() const
```

AST · строки 92–99

```
94 Если (CameraShakeAsset)
96   Возвращает NodeGraphConfig.GetDisplayNameText(CameraShakeAsset)
98 Возвращает LOCTEXT("NoCameraShake", "No Camera Shake")
```

<a id="sym-110279"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::IsGraphEditorEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 101 · function

```
bool UE::Cameras::FCameraShakeAssetEditorToolkit::IsGraphEditorEnabled() const
```

Результат определяет оператор != для левого операнда CameraShakeAsset и правого операнда nullptr.

AST · строки 101–104

```
103 Возвращает CameraShakeAsset != nullptr
```

<a id="sym-110280"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 106 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 106–141

```
109 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
111 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
113 Вызывает InTabManager->RegisterTabSpawner(ToolboxTabId, FOnSpawnTab::CreateSP(this, &FCameraShakeAssetEditorToolkit::SpawnTab_Toolbox)) .SetDisplayName(LOCTEXT("Toolbox", "Toolbox")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraShakeAssetEditor.Tabs.Toolbox"))
118 Вызывает InTabManager->RegisterTabSpawner(CameraShakeEditorTabId, FOnSpawnTab::CreateSP(this, &FCameraShakeAssetEditorToolkit::SpawnTab_CameraShakeEditor)) .SetDisplayName(LOCTEXT("CameraShakeEditor", "Camera Shake")) .SetGroup(AssetEditorTabsCategory.ToSharedRef())
122 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabId, FOnSpawnTab::CreateSP(this, &FCameraShakeAssetEditorToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
127 Вызывает InTabManager->RegisterTabSpawner(SearchTabId, FOnSpawnTab::CreateSP(this, &FCameraShakeAssetEditorToolkit::SpawnTab_Search)) .SetDisplayName(LOCTEXT("Search", "Search")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraShakeAssetEditor.Tabs.Search"))
132 Вызывает InTabManager->RegisterTabSpawner(MessagesTabId, FOnSpawnTab::CreateSP(this, &FCameraShakeAssetEditorToolkit::SpawnTab_Messages)) .SetDisplayName(LOCTEXT("Messages", "Messages")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraShakeAssetEditor.Tabs.Messages"))
137 Вызывает InTabManager->RegisterTabSpawner(InterfaceParametersTabId, FOnSpawnTab::CreateSP(this, &FCameraShakeAssetEditorToolkit::SpawnTab_InterfaceParameters)) .SetDisplayName(LOCTEXT("InterfaceParameters", "InterfaceParameters")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(CamerasStyleSetName, "CameraShakeAssetEditor.Tabs.InterfaceParameters"))
```

<a id="sym-110281"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_CameraShakeEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 143 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_CameraShakeEditor(const FSpawnTabArgs & Args)
```

AST · строки 143–152

```
145 Объявляет — TSharedPtr<SDockTab> CameraShakeEditorTab = SNew(SDockTab) .Label(LOCTEXT("CameraShakeEditorTabTitle", "Camera Shake Editor")) [ NodeGraphEditor.ToSharedRef() ];
151 Возвращает CameraShakeEditorTab.ToSharedRef()
```

<a id="sym-110282"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Details

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 154 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 154–163

```
156 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label(LOCTEXT("DetailsTitle", "Details")) [ DetailsView.ToSharedRef() ];
162 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-110283"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 165 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Search(const FSpawnTabArgs & Args)
```

AST · строки 165–174

```
167 Объявляет — TSharedPtr<SDockTab> SearchTab = SNew(SDockTab) .Label(LOCTEXT("SearchTabTitle", "Search")) [ SearchWidget.ToSharedRef() ];
173 Возвращает SearchTab.ToSharedRef()
```

<a id="sym-110284"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Messages

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 176 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Messages(const FSpawnTabArgs & Args)
```

AST · строки 176–185

```
178 Объявляет — TSharedPtr<SDockTab> MessagesTab = SNew(SDockTab) .Label(LOCTEXT("MessagesTabTitle", "Messages")) [ BuildLogToolkit->GetMessagesWidget().ToSharedRef() ];
184 Возвращает MessagesTab.ToSharedRef()
```

<a id="sym-110285"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Toolbox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 187 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Toolbox(const FSpawnTabArgs & Args)
```

AST · строки 187–196

```
189 Объявляет — TSharedPtr<SDockTab> ToolboxTab = SNew(SDockTab) .Label(LOCTEXT("ToolboxTabTitle", "Toolbox")) [ ToolboxWidget.ToSharedRef() ];
195 Возвращает ToolboxTab.ToSharedRef()
```

<a id="sym-110286"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_InterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 198 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_InterfaceParameters(const FSpawnTabArgs & Args)
```

AST · строки 198–207

```
200 Объявляет — TSharedPtr<SDockTab> InterfaceParametersTab = SNew(SDockTab) .Label(LOCTEXT("InterfaceParametersTabTitle", "Parameters")) [ InterfaceParametersToolkit->GetInterfaceParametersPanel().ToSharedRef() ];
206 Возвращает InterfaceParametersTab.ToSharedRef()
```

<a id="sym-110287"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 209 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 209–220

```
212 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
214 Вызывает InTabManager->UnregisterTabSpawner(CameraShakeEditorTabId)
215 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabId)
216 Вызывает InTabManager->UnregisterTabSpawner(SearchTabId)
217 Вызывает InTabManager->UnregisterTabSpawner(MessagesTabId)
218 Вызывает InTabManager->UnregisterTabSpawner(ToolboxTabId)
219 Вызывает InTabManager->UnregisterTabSpawner(InterfaceParametersTabId)
```

<a id="sym-110288"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 222 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::CreateWidgets()
```

AST · строки 222–259

```
228 Вызывает RegisterToolbar()
229 Вызывает CreateEditorModeManager()
230 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
235 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
236 Объявляет — FDetailsViewArgs DetailsViewArgs;
237 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
238 Записывает в DetailsViewArgs.bHideSelectionTip значение true
239 Записывает в DetailsViewArgs.NotifyHook значение this
240 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
243 Вызывает CreateNodeGraphEditor()
246 Записывает в ToolboxWidget значение SNew(SObjectTreeGraphToolbox) .GraphConfig(NodeGraphConfig)
250 Записывает в SearchWidget значение SNew(SFindInObjectTreeGraph) .OnGetGraphsToSearch(this, &FCameraShakeAssetEditorToolkit::OnGetGraphsToSearch) .OnJumpToNodeRequested(this, &FCameraShakeAssetEditorToolkit::OnJumpToNode)
255 Вызывает BuildLogToolkit->Initialize("CameraShakeAssetBuildMessages")
258 Вызывает InterfaceParametersToolkit->OnInterfaceParameterSelected().AddSP(this, &FCameraShakeAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected)
```

<a id="sym-110289"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::CreateNodeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 261 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::CreateNodeGraphEditor()
```

AST · строки 261–282

```
263 Объявляет — UClass* SchemaClass = UCameraShakeCameraNodeGraphSchema::StaticClass();
264 Объявляет — UCameraShakeCameraNodeGraphSchema* DefaultSchemaObject = Cast<UCameraShakeCameraNodeGraphSchema>(SchemaClass->GetDefaultObject());
265 Записывает в NodeGraphConfig значение DefaultSchemaObject->BuildGraphConfig()
267 Записывает в NodeGraph значение NewObject<UObjectTreeGraph>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Standalone)
268 Записывает в NodeGraph->Schema значение SchemaClass
269 Вызывает NodeGraph->Reset(CameraShakeAsset, NodeGraphConfig)
271 Объявляет — FGraphAppearanceInfo Appearance;
272 Записывает в Appearance.CornerText значение LOCTEXT("CameraShakeGraphText", "CAMERA SHAKE")
274 Записывает в NodeGraphEditor значение SNew(SCameraNodeGraphEditor) .Appearance(Appearance) .DetailsView(DetailsView) .GraphTitle(this, &FCameraShakeAssetEditorToolkit::GetCameraShakeAssetName) .IsEnabled(this, &FCameraShakeAssetEditorToolkit::IsGraphEditorEnabled) .GraphToEdit(NodeGraph) .AssetEditorToolkit(SharedThis(this))
281 Вызывает NodeGraphEditor->RegisterEditor()
```

<a id="sym-110290"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::DiscardNodeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 284 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::DiscardNodeGraphEditor()
```

Передаёт управление NodeGraphEditor->UnregisterEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает NodeGraphEditor->UnregisterEditor()
```

<a id="sym-110291"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 289 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterToolbar()
```

AST · строки 289–326

```
291 Объявляет — FName ParentName;
292 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
293 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
294 Если (!ToolMenus->IsMenuRegistered(MenuName))
296   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
297   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
299   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu( MenuName, ParentName, EMultiBoxType::ToolBar);
302   Вызывает ToolbarMenu->AddDynamicSection("Tools", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UCameraShakeAssetEditorMenuContext* Context = InMenu->FindContext<UCameraShakeAssetEditorMenuContext>(); FCameraShakeAssetEditorToolkit* This = Context ? Context->Toolkit.Pin().Get() : nullptr; if (!ensure(This)) { return; } const FCameraShakeAssetEditorCommands& Commands = FCameraShakeAssetEditorCommands::Get(); FToolMenuSection& ToolsSection = InMenu->AddSection("Tools"); ToolsSection.AddEntry(This->BuildButtonToolkit->MakeToolbarButton(Commands.Build)); ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FindInCameraShake)); }), InsertAfterAssetSection)
320   Объявляет — const FCameraShakeAssetEditorCommands& Commands = FCameraShakeAssetEditorCommands::Get();
322   Объявляет — FToolMenuSection& GraphsSection = ToolbarMenu->AddSection("Graphs", TAttribute<FText>(), InsertAfterAssetSection);
324   Вызывает GraphsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FocusHome))
```

<a id="sym-110292"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterToolbar::__anon1d3f7ec30102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 304 · function

```
UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterToolbar::__anon1d3f7ec30102(UToolMenu* InMenu)
```

Лямбда AST · строки 304–317

```
303 Захват лямбды — []
305 Объявляет — UCameraShakeAssetEditorMenuContext* Context = InMenu->FindContext<UCameraShakeAssetEditorMenuContext>();
306 Объявляет — FCameraShakeAssetEditorToolkit* This = Context ? Context->Toolkit.Pin().Get() : nullptr;
307 Если (!ensure(This))
309   Завершает вызов без значения
312 Объявляет — const FCameraShakeAssetEditorCommands& Commands = FCameraShakeAssetEditorCommands::Get();
314 Объявляет — FToolMenuSection& ToolsSection = InMenu->AddSection("Tools");
315 Вызывает ToolsSection.AddEntry(This->BuildButtonToolkit->MakeToolbarButton(Commands.Build))
316 Вызывает ToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FindInCameraShake))
```

<a id="sym-110293"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 328 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 328–335

```
330 Вызывает FBaseAssetToolkit::InitToolMenuContext(MenuContext)
332 Объявляет — UCameraShakeAssetEditorMenuContext* Context = NewObject<UCameraShakeAssetEditorMenuContext>();
333 Записывает в Context->Toolkit значение SharedThis(this)
334 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-110294"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 337 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor()
```

AST · строки 337–373

```
339 Объявляет — const FCameraShakeAssetEditorCommands& Commands = FCameraShakeAssetEditorCommands::Get();
341 Вызывает ToolkitCommands->MapAction( Commands.Build, FExecuteAction::CreateSP(this, &FCameraShakeAssetEditorToolkit::OnBuild))
345 Вызывает ToolkitCommands->MapAction( Commands.FocusHome, FExecuteAction::CreateSP(this, &FCameraShakeAssetEditorToolkit::OnFocusHome))
349 Вызывает ToolkitCommands->MapAction( Commands.FindInCameraShake, FExecuteAction::CreateSP(this, &FCameraShakeAssetEditorToolkit::OnFindInCameraShake))
353 Вызывает BuildLogToolkit->OnRequestJumpToObject().BindSPLambda(this, [this](UObject* Object) { OnJumpToObject(Object, NAME_None); })
358 Вызывает ToolkitCommands->MapAction( Commands.RenameInterfaceParameter, FExecuteAction::CreateSPLambda(this, [this]() { InterfaceParametersToolkit->RenameSelectedParameter(); }))
365 Вызывает ToolkitCommands->MapAction( Commands.DeleteInterfaceParameter, FExecuteAction::CreateSPLambda(this, [this]() { InterfaceParametersToolkit->DeleteSelectedParameter(); }))
372 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-110295"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor::__anon1d3f7ec30202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 354 · function

```
UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor::__anon1d3f7ec30202(UObject* Object)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [this]
355 Вызывает OnJumpToObject(Object, NAME_None)
```

<a id="sym-110296"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor::__anon1d3f7ec30302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 361 · function

```
UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor::__anon1d3f7ec30302()
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Вызывает InterfaceParametersToolkit->RenameSelectedParameter()
```

<a id="sym-110297"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor::__anon1d3f7ec30402

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 368 · function

```
UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor::__anon1d3f7ec30402()
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [this]
369 Вызывает InterfaceParametersToolkit->DeleteSelectedParameter()
```

<a id="sym-110298"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 375 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 375–378

```
377 Вызывает SetMenuOverlay(FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UCameraShakeAsset::StaticClass()))
```

<a id="sym-110299"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 380 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 380–387

```
383 Если (CameraShakeAsset)
385   Записывает в CameraShakeAsset->BuildStatus значение ECameraBuildStatus::Dirty
```

<a id="sym-110300"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 389 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected(UCameraObjectInterfaceParameterBase * Object)
```

Передаёт управление OnJumpToObject с аргументами Object, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает OnJumpToObject(Object, NAME_None)
```

<a id="sym-110301"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 394 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnBuild()
```

AST · строки 394–414

```
396 Если (!CameraShakeAsset)
398   Завершает вызов без значения
401 Объявляет — FCameraBuildLog BuildLog;
402 Объявляет — FCameraBuildContext BuildContext(BuildLog, ECameraBuildReason::UserAction);
403 Объявляет — FCameraShakeAssetBuilder Builder(BuildContext);
404 Вызывает Builder.BuildCameraShake(CameraShakeAsset)
406 Вызывает BuildLogToolkit->PopulateMessageListing(BuildLog)
408 Если (CameraShakeAsset->BuildStatus != ECameraBuildStatus::Clean)
410   Вызывает TabManager->TryInvokeTab(MessagesTabId)
413 Вызывает DetailsView->RequestForceRefresh()
```

<a id="sym-110302"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnFindInCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 416 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnFindInCameraShake()
```

AST · строки 416–420

```
418 Вызывает TabManager->TryInvokeTab(SearchTabId)
419 Вызывает SearchWidget->FocusSearchEditBox()
```

<a id="sym-110303"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 422 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

Передаёт управление OutSources.Add с аргументами FFindInObjectTreeGraphSource{ NodeGraph }. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает OutSources.Add(FFindInObjectTreeGraphSource{ NodeGraph })
```

<a id="sym-110304"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 427 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToNode(UEdGraphNode * Node,FName PinName)
```

Передаёт управление NodeGraphEditor->JumpToNode с аргументами Node, PinName. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает NodeGraphEditor->JumpToNode(Node, PinName)
```

<a id="sym-110305"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 432 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToObject(UObject * Object,FName PropertyName)
```

Передаёт управление NodeGraphEditor->FindAndJumpToObjectNode с аргументами Object, PropertyName. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает NodeGraphEditor->FindAndJumpToObjectNode(Object, PropertyName)
```

<a id="sym-110306"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnFocusHome

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 437 · function

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnFocusHome()
```

Передаёт управление NodeGraphEditor->FindAndJumpToObjectNode с аргументами CameraShakeAsset. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает NodeGraphEditor->FindAndJumpToObjectNode(CameraShakeAsset)
```

<a id="sym-110307"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 442 · function

```
FText UE::Cameras::FCameraShakeAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Camera Shake Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает LOCTEXT("AppLabel", "Camera Shake Asset")
```

<a id="sym-110308"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 447 · function

```
FName UE::Cameras::FCameraShakeAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 447–451

```
449 Объявляет — static FName ToolkitName("CameraShakeAssetEditor");
450 Возвращает ToolkitName
```

<a id="sym-110309"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 453 · function

```
FString UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 453–456

```
455 Возвращает LOCTEXT("WorldCentricTabPrefix", "Camera Shake Asset ").ToString()
```

<a id="sym-110310"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraShakeAssetEditorToolkit.cpp, строка 458 · function

```
FLinearColor UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-110311"></a>

## UE::Cameras::Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl::FCameraSharedTransitionsAssetEditorModeBaseImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 25 · function

```
UE::Cameras::Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl::FCameraSharedTransitionsAssetEditorModeBaseImpl()
```

AST · строки 25–27

```
26 Инициализирует — : FCameraRigTransitionEditorToolkitBase(TEXT("CameraAssetEditor_Mode_SharedTransitions_v1"))
27 Пустое тело функции.
```

<a id="sym-110312"></a>

## UE::Cameras::Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl::GetTransitionGraphSchemaClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 31 · function

```
TSubclassOf<UCameraRigTransitionGraphSchemaBase> UE::Cameras::Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl::GetTransitionGraphSchemaClass()
```

Возвращает результат UCameraSharedTransitionGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UCameraSharedTransitionGraphSchema::StaticClass()
```

<a id="sym-110313"></a>

## UE::Cameras::Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl::GetTransitionGraphAppearanceInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 36 · function

```
void UE::Cameras::Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl::GetTransitionGraphAppearanceInfo(FGraphAppearanceInfo & OutGraphAppearanceInfo)
```

AST · строки 36–39

```
38 Записывает в OutGraphAppearanceInfo.CornerText значение LOCTEXT("SharedTransitionGraphCornerText", "SHARED TRANSITIONS")
```

<a id="sym-110314"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::FCameraSharedTransitionsAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 46 · function

```
UE::Cameras::FCameraSharedTransitionsAssetEditorMode::FCameraSharedTransitionsAssetEditorMode(UCameraAsset * InCameraAsset)
```

AST · строки 46–59

```
47 Инициализирует — : FAssetEditorMode(ModeName) , CameraAsset(InCameraAsset)
50 Записывает в Impl значение MakeShared<Internal::FCameraSharedTransitionsAssetEditorModeBaseImpl>()
52 Вызывает Impl->SetTransitionOwner(CameraAsset)
54 Записывает в DefaultLayout значение Impl->GetStandardLayout()->GetLayout()
56 Объявляет — UClass* SharedTransitionSchemaClass = UCameraSharedTransitionGraphSchema::StaticClass();
57 Объявляет — UCameraSharedTransitionGraphSchema* DefaultTransitionGraphSchema = Cast<UCameraSharedTransitionGraphSchema>(SharedTransitionSchemaClass->GetDefaultObject());
58 Записывает в TransitionGraphConfig значение DefaultTransitionGraphSchema->BuildGraphConfig()
```

<a id="sym-110315"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 61 · function

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnActivateMode(const FAssetEditorModeActivateParams & InParams)
```

AST · строки 61–74

```
63 Если (!bInitializedToolkit)
65   Вызывает Impl->CreateWidgets()
66   Записывает в bInitializedToolkit значение true
69 Вызывает Impl->RegisterTabSpawners(InParams.TabManager.ToSharedRef(), InParams.AssetEditorTabsCategory)
71 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
72 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu(InParams.ToolbarMenuName);
73 Вызывает Impl->BuildToolbarMenu(ToolbarMenu)
```

<a id="sym-110316"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnDeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 76 · function

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnDeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

AST · строки 76–81

```
78 Вызывает Impl->UnregisterTabSpawners(InParams.TabManager.ToSharedRef())
80 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-110317"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 83 · function

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

AST · строки 83–87

```
85 Объявляет — UEdGraph* TransitionGraph = Impl->GetCameraRigTransitionEditor()->GetTransitionGraph();
86 Вызывает OutSources.Add(FFindInObjectTreeGraphSource{ TransitionGraph })
```

<a id="sym-110318"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 89 · function

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToNode(UEdGraphNode * InNode,FName InPinName)
```

AST · строки 89–95

```
91 Если (TSharedPtr<SCameraRigTransitionEditor> TransitionEditor = Impl->GetCameraRigTransitionEditor())
93   Вызывает TransitionEditor->JumpToNode(InNode, InPinName)
```

<a id="sym-110319"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraSharedTransitionsAssetEditorMode.cpp, строка 97 · function

```
bool UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToObject(UObject * InObject,FName InPropertyName)
```

AST · строки 97–104

```
99 Если (TSharedPtr<SCameraRigTransitionEditor> TransitionEditor = Impl->GetCameraRigTransitionEditor())
101   Возвращает TransitionEditor->FindAndJumpToObjectNode(InObject)
103 Возвращает false
```

<a id="sym-110320"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::FCameraVariableCollectionEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 35 · function

```
UE::Cameras::FCameraVariableCollectionEditorToolkit::FCameraVariableCollectionEditorToolkit(UCameraVariableCollectionEditor * InOwningAssetEditor)
```

AST · строки 35–64

```
36 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor) , VariableCollection(InOwningAssetEditor->GetVariableCollection())
40 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout("CameraVariableCollectionEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(VariableCollectionEditorTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(DetailsViewTabId, ETabState::OpenedTab) ) )
60 Если (GEditor)
62   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-110321"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::~FCameraVariableCollectionEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 66 · function

```
UE::Cameras::FCameraVariableCollectionEditorToolkit::~FCameraVariableCollectionEditorToolkit()
```

AST · строки 66–72

```
68 Если (GEditor)
70   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-110322"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 74 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 74–89

```
77 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
79 Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
81 Вызывает InTabManager->RegisterTabSpawner(VariableCollectionEditorTabId, FOnSpawnTab::CreateSP(this, &FCameraVariableCollectionEditorToolkit::SpawnTab_VariableCollectionEditor)) .SetDisplayName(LOCTEXT("VariableCollectionEditor", "Camera Variable Collection")) .SetGroup(AssetEditorTabsCategory.ToSharedRef())
85 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabId, FOnSpawnTab::CreateSP(this, &FCameraVariableCollectionEditorToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-110323"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::SpawnTab_VariableCollectionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 91 · function

```
TSharedRef<SDockTab> UE::Cameras::FCameraVariableCollectionEditorToolkit::SpawnTab_VariableCollectionEditor(const FSpawnTabArgs & Args)
```

AST · строки 91–100

```
93 Объявляет — TSharedPtr<SDockTab> VariableCollectionEditorTab = SNew(SDockTab) .Label(LOCTEXT("VariableCollectionEditorTabTitle", "Camera Variable Collection")) [ VariableCollectionEditorWidget.ToSharedRef() ];
99 Возвращает VariableCollectionEditorTab.ToSharedRef()
```

<a id="sym-110324"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 102 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 102–109

```
105 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
107 Вызывает InTabManager->UnregisterTabSpawner(VariableCollectionEditorTabId)
108 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabId)
```

<a id="sym-110325"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 111 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::CreateWidgets()
```

AST · строки 111–132

```
116 Вызывает RegisterToolbar()
117 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
119 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
120 Объявляет — FDetailsViewArgs DetailsViewArgs;
121 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
122 Записывает в DetailsViewArgs.bHideSelectionTip значение true
123 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
128 Записывает в VariableCollectionEditorWidget значение SNew(SCameraVariableCollectionEditor) .DetailsView(DetailsView) .VariableCollection(VariableCollection) .AdditionalCommands(ToolkitCommands)
```

<a id="sym-110326"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 134 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterToolbar()
```

AST · строки 134–168

```
136 Объявляет — FName ParentName;
137 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
138 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
139 Если (!ToolMenus->IsMenuRegistered(MenuName))
141   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
143   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu( MenuName, ParentName, EMultiBoxType::ToolBar);
146   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
147   Объявляет — const FCameraVariableCollectionEditorCommands& Commands = FCameraVariableCollectionEditorCommands::Get();
148   Объявляет — const FName CamerasStyleSetName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
150   Объявляет — FToolMenuSection& VariablesSection = ToolbarMenu->AddSection("Variables", TAttribute<FText>(), InsertAfterAssetSection);
152   Объявляет — FToolMenuEntry CreateVariableEntry = FToolMenuEntry::InitComboButton( "CreateVariable", FUIAction(), FNewToolMenuDelegate::CreateStatic(&FCameraVariableCollectionEditorToolkit::GenerateAddNewVariableMenu), LOCTEXT("CreateVariableCombo_Label", "Add"), LOCTEXT("CreateVariableCombo_ToolTip", "Add a new camera variable to the collection"), FSlateIcon(CamerasStyleSetName, "CameraVariableCollectionEditor.CreateVariable") );
160   Вызывает VariablesSection.AddEntry(CreateVariableEntry)
162   Объявляет — FToolMenuEntry RenameVariableEntry = FToolMenuEntry::InitToolBarButton(Commands.RenameVariable);
163   Вызывает VariablesSection.AddEntry(RenameVariableEntry)
165   Объявляет — FToolMenuEntry DeleteVariableEntry = FToolMenuEntry::InitToolBarButton(Commands.DeleteVariable);
166   Вызывает VariablesSection.AddEntry(DeleteVariableEntry)
```

<a id="sym-110327"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GenerateAddNewVariableMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 170 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::GenerateAddNewVariableMenu(UToolMenu * InMenu)
```

AST · строки 170–206

```
172 Объявляет — UCameraVariableCollectionEditorMenuContext* Context = InMenu->FindContext<UCameraVariableCollectionEditorMenuContext>();
173 Если (!ensure(Context))
175   Завершает вызов без значения
178 Объявляет — FCameraVariableCollectionEditorToolkit* This = Context->EditorToolkit.Pin().Get();
179 Если (!ensure(This))
181   Завершает вызов без значения
184 Объявляет — const FCameraVariableCollectionEditorCommands& Commands = FCameraVariableCollectionEditorCommands::Get();
185 Объявляет — FToolMenuSection& VariableTypesSection = InMenu->AddSection("VariableTypes");
187 Цикл — for (TObjectIterator<UClass> It; It; ++It)
189   Объявляет — UClass* VariableClass = *It;
190   Если (VariableClass->IsChildOf<UCameraVariableAsset>() && !VariableClass->HasAnyClassFlags(CLASS_Abstract))
193     Объявляет — const FText VariableTypeDisplayName(VariableClass->GetDisplayNameText());
194     Вызывает VariableTypesSection.AddEntry(FToolMenuEntry::InitMenuEntry( FName(FString::Format(TEXT("AddCameraVariable_{0}"), { VariableClass->GetName() })), TAttribute<FText>(VariableTypeDisplayName), TAttribute<FText>(FText::Format( LOCTEXT("CreateVariableEntry_LabelFmt", "Add a {0} to the collection"), VariableTypeDisplayName)), TAttribute<FSlateIcon>(), FExecuteAction::CreateSP( This, &FCameraVariableCollectionEditorToolkit::OnCreateVariable, TSubclassOf<UCameraVariableAsset>(VariableClass)) ))
```

<a id="sym-110328"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 208 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 208–215

```
210 Вызывает FBaseAssetToolkit::InitToolMenuContext(MenuContext)
212 Объявляет — UCameraVariableCollectionEditorMenuContext* Context = NewObject<UCameraVariableCollectionEditorMenuContext>();
213 Записывает в Context->EditorToolkit значение SharedThis(this)
214 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-110329"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 217 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostInitAssetEditor()
```

AST · строки 217–232

```
219 Объявляет — const FCameraVariableCollectionEditorCommands& Commands = FCameraVariableCollectionEditorCommands::Get();
221 Вызывает ToolkitCommands->MapAction( Commands.RenameVariable, FExecuteAction::CreateSP(this, &FCameraVariableCollectionEditorToolkit::OnRenameVariable), FCanExecuteAction::CreateSP(this, &FCameraVariableCollectionEditorToolkit::CanRenameVariable))
226 Вызывает ToolkitCommands->MapAction( Commands.DeleteVariable, FExecuteAction::CreateSP(this, &FCameraVariableCollectionEditorToolkit::OnDeleteVariable), FCanExecuteAction::CreateSP(this, &FCameraVariableCollectionEditorToolkit::CanDeleteVariable))
231 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-110330"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 234 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 234–237

```
236 Вызывает SetMenuOverlay(FAssetTypeMenuOverlayHelper::CreateMenuOverlay(UCameraVariableCollection::StaticClass()))
```

<a id="sym-110331"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 239 · function

```
FText UE::Cameras::FCameraVariableCollectionEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Camera Variable Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("AppLabel", "Camera Variable Collection")
```

<a id="sym-110332"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 244 · function

```
FName UE::Cameras::FCameraVariableCollectionEditorToolkit::GetToolkitFName() const
```

AST · строки 244–248

```
246 Объявляет — static FName ToolkitName("CameraVariableCollectionEditor");
247 Возвращает ToolkitName
```

<a id="sym-110333"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 250 · function

```
FString UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 250–253

```
252 Возвращает LOCTEXT("WorldCentricTabPrefix", "Camera Variable Collection ").ToString()
```

<a id="sym-110334"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 255 · function

```
FLinearColor UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.1f, 0.8f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает FLinearColor(0.1f, 0.8f, 0.2f, 0.5f)
```

<a id="sym-110335"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnCreateVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 260 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::OnCreateVariable(TSubclassOf<UCameraVariableAsset> InVariableClass)
```

AST · строки 260–281

```
262 Вызывает GEditor->BeginTransaction(LOCTEXT("CreateVariable", "Create camera variable"))
264 Вызывает VariableCollection->Modify()
266 Объявляет — UCameraVariableAsset* NewVariable = NewObject<UCameraVariableAsset>( VariableCollection, InVariableClass.Get(), NAME_None, RF_Transactional | RF_Public // Must be referenceable by camera parameters. );
272 Вызывает VariableCollection->Variables.Add(NewVariable)
274 Вызывает VariableCollectionEditorWidget->RequestListRefresh()
275 Вызывает VariableCollectionEditorWidget->RequestRenameVariable(NewVariable, FSimpleDelegate::CreateLambda([]() { // End the transaction when the user exits the editing mode on the // editable text block for the new variable's name. GEditor->EndTransaction(); }))
```

<a id="sym-110336"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnCreateVariable::__anon685e28e90102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 276 · function

```
UE::Cameras::FCameraVariableCollectionEditorToolkit::OnCreateVariable::__anon685e28e90102()
```

Лямбда AST · строки 276–280

```
275 Захват лямбды — []
279 Вызывает GEditor->EndTransaction()
```

<a id="sym-110337"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnRenameVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 283 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::OnRenameVariable()
```

Передаёт управление VariableCollectionEditorWidget->RequestRenameSelectedVariable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает VariableCollectionEditorWidget->RequestRenameSelectedVariable()
```

<a id="sym-110338"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::CanRenameVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 288 · function

```
bool UE::Cameras::FCameraVariableCollectionEditorToolkit::CanRenameVariable()
```

AST · строки 288–293

```
290 Объявляет — TArray<UCameraVariableAsset*> Selection;
291 Вызывает VariableCollectionEditorWidget->GetSelectedVariables(Selection)
292 Возвращает !Selection.IsEmpty()
```

<a id="sym-110339"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnDeleteVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 295 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::OnDeleteVariable()
```

AST · строки 295–339

```
297 Объявляет — TArray<UCameraVariableAsset*> Selection;
298 Вызывает VariableCollectionEditorWidget->GetSelectedVariables(Selection)
299 Если (Selection.IsEmpty())
301   Завершает вызов без значения
304 Объявляет — TSharedRef<SWindow> DeleteVariableWindow = SNew(SWindow) .Title(LOCTEXT("DeleteVariablesWindowTitle", "Delete Variables")) .ClientSize(FVector2D(600, 700));
308 Объявляет — TSharedRef<SDeleteCameraObjectDialog> DeleteVariableDialog = SNew(SDeleteCameraObjectDialog) .ParentWindow(DeleteVariableWindow) .ObjectsToDelete(TArray<UObject*>(Selection)) .OnDeletedObject_Lambda([](UObject* Obj) { if (UCameraVariableAsset* TrashVariable = Cast<UCameraVariableAsset>(Obj)) { SDeleteCameraObjectDialog::RenameObjectAsTrash(TrashVariable->DisplayName); } });
318 Вызывает DeleteVariableWindow->SetContent(DeleteVariableDialog)
320 Вызывает GEditor->EditorAddModalWindow(DeleteVariableWindow)
322 Объявляет — const bool bPerformDelete = DeleteVariableDialog->ShouldPerformDelete();
323 Если (bPerformDelete)
325   Объявляет — FScopedTransaction DeleteTransaction(LOCTEXT("DeleteVariable", "Delete camera variable"));
327   Вызывает VariableCollection->Modify()
329   Перебор — for (UCameraVariableAsset* VariableToDelete : Selection)
331     Вызывает VariableToDelete->Modify()
332     Вызывает VariableCollection->Variables.Remove(VariableToDelete)
335   Вызывает DeleteVariableDialog->PerformReferenceReplacement()
337   Вызывает VariableCollectionEditorWidget->RequestListRefresh()
```

<a id="sym-110340"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnDeleteVariable::__anon685e28e90202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 312 · function

```
UE::Cameras::FCameraVariableCollectionEditorToolkit::OnDeleteVariable::__anon685e28e90202(UObject* Obj)
```

Лямбда AST · строки 312–317

```
311 Захват лямбды — []
313 Если (UCameraVariableAsset* TrashVariable = Cast<UCameraVariableAsset>(Obj))
315   Вызывает SDeleteCameraObjectDialog::RenameObjectAsTrash(TrashVariable->DisplayName)
```

<a id="sym-110341"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::CanDeleteVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 341 · function

```
bool UE::Cameras::FCameraVariableCollectionEditorToolkit::CanDeleteVariable()
```

AST · строки 341–346

```
343 Объявляет — TArray<UCameraVariableAsset*> Selection;
344 Вызывает VariableCollectionEditorWidget->GetSelectedVariables(Selection)
345 Возвращает !Selection.IsEmpty()
```

<a id="sym-110342"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::FocusWindow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 348 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::FocusWindow(UObject * ObjectToFocusOn)
```

AST · строки 348–356

```
350 Вызывает FBaseAssetToolkit::FocusWindow(ObjectToFocusOn)
352 Если (UCameraVariableAsset* VariableToFocusOn = Cast<UCameraVariableAsset>(ObjectToFocusOn))
354   Вызывает VariableCollectionEditorWidget->SelectVariable(VariableToFocusOn)
```

<a id="sym-110343"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 358 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostUndo(bool bSuccess)
```

Передаёт управление VariableCollectionEditorWidget->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает VariableCollectionEditorWidget->RequestListRefresh()
```

<a id="sym-110344"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 363 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRedo(bool bSuccess)
```

Передаёт управление VariableCollectionEditorWidget->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает VariableCollectionEditorWidget->RequestListRefresh()
```

<a id="sym-110345"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 368 · function

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами VariableCollection. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает Collector.AddReferencedObject(VariableCollection)
```

<a id="sym-110346"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CameraVariableCollectionEditorToolkit.cpp, строка 373 · function

```
FString UE::Cameras::FCameraVariableCollectionEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraVariableCollectionEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает TEXT("FCameraVariableCollectionEditorToolkit")
```

<a id="sym-110347"></a>

## UE::Cameras::FCurveEditorToolkit::FCurveEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 21 · function

```
UE::Cameras::FCurveEditorToolkit::FCurveEditorToolkit()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-110348"></a>

## UE::Cameras::FCurveEditorToolkit::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 25 · function

```
void UE::Cameras::FCurveEditorToolkit::Initialize()
```

AST · строки 25–77

```
27 Если (!ensureMsgf(!CurveEditor.IsValid(), TEXT("This curve editor toolkit has already been initialized.")))
29   Завершает вызов без значения
33 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
35 Объявляет — FCurveEditorInitParams InitParams;
36 Вызывает CurveEditor->InitCurveEditor(InitParams)
38 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
40 Объявляет — TUniquePtr<ICurveEditorBounds> EditorBounds = MakeUnique<FStaticCurveEditorBounds>();
41 Вызывает CurveEditor->SetBounds(MoveTemp(EditorBounds))
44 Объявляет — TSharedRef<SCurveEditorPanel> CurveEditorPanel = SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .TreeContent() [ SNew(SCurveEditorTree, CurveEditor) ];
51 Объявляет — TSharedPtr<FUICommandList> Commands = CurveEditorPanel->GetCommands();
52 Объявляет — TSharedPtr<FExtender> ToolbarExtender = CurveEditorPanel->GetToolbarExtender();
54 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(Commands, FMultiBoxCustomization::None, ToolbarExtender, true);
55 Вызывает ToolBarBuilder.BeginSection("Asset")
56 Вызывает ToolBarBuilder.EndSection()
57 Объявляет — TSharedRef<SWidget> ToolBarWidget = ToolBarBuilder.MakeWidget();
59 Объявляет — TSharedRef<SBorder> CurveEditorPanelWrapper = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16.0f, 16.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ToolBarWidget ] +SVerticalBox::Slot() .FillHeight(1.f) [ CurveEditorPanel ] ];
76 Записывает в CurveEditorWidget значение CurveEditorPanelWrapper
```

<a id="sym-110349"></a>

## UE::Cameras::FCurveEditorToolkit::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 79 · function

```
void UE::Cameras::FCurveEditorToolkit::Initialize(TArrayView<UObject * > InCurveOwners)
```

AST · строки 79–87

```
81 Вызывает Initialize()
83 Перебор — for (UObject* CurveOwner : InCurveOwners)
85   Вызывает AddCurves(CurveOwner)
```

<a id="sym-110350"></a>

## UE::Cameras::FCurveEditorToolkit::Shutdown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 89 · function

```
void UE::Cameras::FCurveEditorToolkit::Shutdown()
```

AST · строки 89–98

```
91 Если (!ensureMsgf(CurveEditor.IsValid(), TEXT("This curve editor toolkit was not initialized.")))
93   Завершает вызов без значения
96 Вызывает CurveEditorWidget.Reset()
97 Вызывает CurveEditor.Reset()
```

<a id="sym-110351"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurveOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 100 · function

```
void UE::Cameras::FCurveEditorToolkit::AddCurveOwner(UObject * InCurveOwner)
```

AST · строки 100–106

```
102 Если (IsInitialized())
104   Вызывает AddCurves(InCurveOwner)
```

<a id="sym-110352"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurveOwners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 108 · function

```
void UE::Cameras::FCurveEditorToolkit::AddCurveOwners(TArrayView<UObject * > InCurveOwners)
```

AST · строки 108–117

```
110 Если (IsInitialized())
112   Перебор — for (UObject* CurveOwner : InCurveOwners)
114     Вызывает AddCurves(CurveOwner)
```

<a id="sym-110353"></a>

## UE::Cameras::FCurveEditorToolkit::RemoveCurveOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 119 · function

```
void UE::Cameras::FCurveEditorToolkit::RemoveCurveOwner(UObject * InCurveOwner)
```

AST · строки 119–136

```
121 Если (!IsInitialized())
123   Завершает вызов без значения
126 Объявляет — TArray<FCurveEditorTreeItemID> RootTreeItemIDs = CurveEditor->GetRootTreeItems();
127 Перебор — for (FCurveEditorTreeItemID RootTreeItemID : RootTreeItemIDs)
129   Объявляет — FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(RootTreeItemID);
130   Объявляет — TSharedPtr<FCurvePropertyEditorTreeItem> SimpleTreeItem = StaticCastSharedPtr<FCurvePropertyEditorTreeItem>(TreeItem.GetItem());
131   Если (SimpleTreeItem->GetOwner() == InCurveOwner)
133     Вызывает CurveEditor->RemoveTreeItem(RootTreeItemID)
```

<a id="sym-110354"></a>

## UE::Cameras::FCurveEditorToolkit::RemoveAllCurveOwners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 138 · function

```
void UE::Cameras::FCurveEditorToolkit::RemoveAllCurveOwners()
```

Передаёт управление CurveEditor->RemoveAllTreeItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает CurveEditor->RemoveAllTreeItems()
```

<a id="sym-110355"></a>

## UE::Cameras::FCurveEditorToolkit::SelectCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 143 · function

```
void UE::Cameras::FCurveEditorToolkit::SelectCurves(UObject * InCurveOwner,FName InPropertyName)
```

AST · строки 143–172

```
145 Объявляет — TArray<FCurveEditorTreeItemID> Selection;
148 Объявляет — TArray<FCurveEditorTreeItemID> RootTreeItemIDs = CurveEditor->GetRootTreeItems();
149 Перебор — for (FCurveEditorTreeItemID RootTreeItemID : RootTreeItemIDs)
151   Объявляет — FCurveEditorTreeItem& RootTreeItem = CurveEditor->GetTreeItem(RootTreeItemID);
152   Объявляет — TSharedPtr<FCurvePropertyEditorTreeItem> ObjectTreeItem = StaticCastSharedPtr<FCurvePropertyEditorTreeItem>(RootTreeItem.GetItem());
153   Если (ObjectTreeItem->GetOwner() == InCurveOwner)
156     Перебор — for (FCurveEditorTreeItemID ChildID : RootTreeItem.GetChildren())
158       Объявляет — FCurveEditorTreeItem& ChildTreeItem = CurveEditor->GetTreeItem(ChildID);
159       Объявляет — TSharedPtr<FCurvePropertyEditorTreeItem> PropertyTreeItem = StaticCastSharedPtr<FCurvePropertyEditorTreeItem>(ChildTreeItem.GetItem());
160       Если (PropertyTreeItem->Info.PropertyName == InPropertyName)
162         Вызывает Selection.Add(ChildID)
168 Если (!Selection.IsEmpty())
170   Вызывает CurveEditor->SetTreeSelection(MoveTemp(Selection))
```

<a id="sym-110356"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 174 · function

```
void UE::Cameras::FCurveEditorToolkit::AddCurves(UObject * InObject)
```

AST · строки 174–276

```
176 Если (!InObject)
178   Завершает вызов без значения
181 Объявляет — UClass* ObjectClass = InObject->GetClass();
183 Объявляет — FCurveEditorTreeItem* ObjectItem = nullptr;
184 Объявляет — auto GetObjectItemID = [this, InObject, &ObjectItem]() -> FCurveEditorTreeItemID { if (!ObjectItem) { FCurvePropertyInfo ObjectInfo; ObjectInfo.WeakOwner = InObject; ObjectInfo.DisplayName = FText::FromName(InObject->GetFName()); ObjectItem = AddTreeItem(FCurveEditorTreeItemID::Invalid(), MoveTemp(ObjectInfo)); } return ObjectItem->GetID(); };
196 Объявляет — const FLinearColor RGBColors[3] = { FLinearColor::Red, FLinearColor::Green, FLinearColor::Blue };
198 Цикл — for (TFieldIterator<FProperty> PropertyIt(ObjectClass); PropertyIt; ++PropertyIt)
200   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(*PropertyIt);
201   Если (!StructProperty)
203     Переходит к следующей итерации — continue;
206   Объявляет — const FName PropertyName = StructProperty->GetFName();
207   Объявляет — const FText PropertyDisplayName = FText::FromName(StructProperty->GetFName());
209   Если (StructProperty->Struct == FRichCurve::StaticStruct())
211     Объявляет — FCurvePropertyInfo CurveInfo;
212     Записывает в CurveInfo.Curve значение StructProperty->ContainerPtrToValuePtr<FRichCurve>(InObject)
213     Записывает в CurveInfo.DisplayName значение PropertyDisplayName
214     Записывает в CurveInfo.Color значение FLinearColor::White
215     Записывает в CurveInfo.WeakOwner значение InObject
216     Записывает в CurveInfo.PropertyName значение PropertyName
217     Вызывает AddTreeItem(GetObjectItemID(), MoveTemp(CurveInfo))
219   Иначе
219     Если (StructProperty->Struct == FCameraSingleCurve::StaticStruct())
221       Объявляет — FCameraSingleCurve* SingleCurve = StructProperty->ContainerPtrToValuePtr<FCameraSingleCurve>(InObject);
223       Объявляет — FCurvePropertyInfo CurveInfo;
224       Записывает в CurveInfo.Curve значение &SingleCurve->Curve
225       Записывает в CurveInfo.DisplayName значение PropertyDisplayName
226       Записывает в CurveInfo.Color значение FLinearColor::White
227       Записывает в CurveInfo.WeakOwner значение InObject
228       Записывает в CurveInfo.PropertyName значение PropertyName
229       Вызывает AddTreeItem(GetObjectItemID(), MoveTemp(CurveInfo))
231     Иначе
231       Если (StructProperty->Struct == FCameraVectorCurve::StaticStruct())
233         Объявляет — const FText XYZNames[3] = { LOCTEXT("X", "X"), LOCTEXT("Y", "Y"), LOCTEXT("Z", "Z") };
234         Объявляет — FCameraVectorCurve* VectorCurve = StructProperty->ContainerPtrToValuePtr<FCameraVectorCurve>(InObject);
236         Объявляет — FCurvePropertyInfo ParentInfo;
237         Записывает в ParentInfo.DisplayName значение PropertyDisplayName
238         Записывает в ParentInfo.WeakOwner значение InObject
239         Записывает в ParentInfo.PropertyName значение PropertyName
240         Объявляет — FCurveEditorTreeItem* ParentItem = AddTreeItem(GetObjectItemID(), MoveTemp(ParentInfo));
242         Цикл — for (int32 Index = 0; Index < 3; ++Index)
244           Объявляет — FCurvePropertyInfo CurveInfo;
245           Записывает в CurveInfo.Curve значение &VectorCurve->Curves[Index]
246           Записывает в CurveInfo.DisplayName значение XYZNames[Index]
247           Записывает в CurveInfo.Color значение RGBColors[Index]
248           Записывает в CurveInfo.WeakOwner значение InObject
249           Записывает в CurveInfo.PropertyName значение PropertyName
250           Вызывает AddTreeItem(ParentItem->GetID(), MoveTemp(CurveInfo))
253       Иначе
253         Если (StructProperty->Struct == FCameraRotatorCurve::StaticStruct())
255           Объявляет — const FText YPRNames[3] = { LOCTEXT("Yaw", "Yaw"), LOCTEXT("Pitch", "Pitch"), LOCTEXT("Roll", "Roll") };
256           Объявляет — FCameraRotatorCurve* RotatorCurve = StructProperty->ContainerPtrToValuePtr<FCameraRotatorCurve>(InObject);
258           Объявляет — FCurvePropertyInfo ParentInfo;
259           Записывает в ParentInfo.DisplayName значение PropertyDisplayName
260           Записывает в ParentInfo.WeakOwner значение InObject
261           Записывает в ParentInfo.PropertyName значение PropertyName
262           Объявляет — FCurveEditorTreeItem* ParentItem = AddTreeItem(GetObjectItemID(), MoveTemp(ParentInfo));
264           Цикл — for (int32 Index = 0; Index < 3; ++Index)
266             Объявляет — FCurvePropertyInfo CurveInfo;
267             Записывает в CurveInfo.Curve значение &RotatorCurve->Curves[Index]
268             Записывает в CurveInfo.DisplayName значение YPRNames[Index]
269             Записывает в CurveInfo.Color значение RGBColors[Index]
270             Записывает в CurveInfo.WeakOwner значение InObject
271             Записывает в CurveInfo.PropertyName значение PropertyName
272             Вызывает AddTreeItem(ParentItem->GetID(), MoveTemp(CurveInfo))
```

<a id="sym-110357"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurves::__anon747bda930102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 185 · function

```
FCurveEditorTreeItemID UE::Cameras::FCurveEditorToolkit::AddCurves::__anon747bda930102()
```

Лямбда AST · строки 185–194

```
184 Захват лямбды — [this, InObject, &ObjectItem]
186 Если (!ObjectItem)
188   Объявляет — FCurvePropertyInfo ObjectInfo;
189   Записывает в ObjectInfo.WeakOwner значение InObject
190   Записывает в ObjectInfo.DisplayName значение FText::FromName(InObject->GetFName())
191   Записывает в ObjectItem значение AddTreeItem(FCurveEditorTreeItemID::Invalid(), MoveTemp(ObjectInfo))
193 Возвращает ObjectItem->GetID()
```

<a id="sym-110358"></a>

## UE::Cameras::FCurveEditorToolkit::AddTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/CurveEditorToolkit.cpp, строка 278 · function

```
FCurveEditorTreeItem * UE::Cameras::FCurveEditorToolkit::AddTreeItem(FCurveEditorTreeItemID ParentID,FCurvePropertyInfo && CurveInfo)
```

AST · строки 278–286

```
280 Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->AddTreeItem(ParentID);
282 Объявляет — TSharedPtr<FCurvePropertyEditorTreeItem> TreeItemModel = MakeShared<FCurvePropertyEditorTreeItem>(MoveTemp(CurveInfo));
283 Вызывает TreeItem->SetStrongItem(TreeItemModel)
285 Возвращает TreeItem
```

<a id="sym-110359"></a>

## UE::Cameras::FSingleCameraDirectorAssetEditorMode::CreateInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/SingleCameraDirectorAssetEditorMode.cpp, строка 10 · function

```
TSharedPtr<FCameraDirectorAssetEditorMode> UE::Cameras::FSingleCameraDirectorAssetEditorMode::CreateInstance(UCameraAsset * InCameraAsset)
```

AST · строки 10–18

```
12 Объявляет — UCameraDirector* CameraDirector = InCameraAsset->GetCameraDirector();
13 Если (Cast<USingleCameraDirector>(CameraDirector))
15   Возвращает MakeShared<FSingleCameraDirectorAssetEditorMode>(InCameraAsset)
17 Возвращает nullptr
```

<a id="sym-110360"></a>

## UE::Cameras::FSingleCameraDirectorAssetEditorMode::FSingleCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/SingleCameraDirectorAssetEditorMode.cpp, строка 20 · function

```
UE::Cameras::FSingleCameraDirectorAssetEditorMode::FSingleCameraDirectorAssetEditorMode(UCameraAsset * InCameraAsset)
```

AST · строки 20–27

```
21 Инициализирует — : FCameraDirectorAssetEditorMode(InCameraAsset)
23 Если (InCameraAsset)
25   Вызывает InCameraAsset->EventHandlers.Register(EventHandler, this)
```

<a id="sym-110361"></a>

## UE::Cameras::FStandardToolkitLayout::FStandardToolkitLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 14 · function

```
UE::Cameras::FStandardToolkitLayout::FStandardToolkitLayout(FName InLayoutName)
```

AST · строки 14–23

```
15 Инициализирует — : LayoutName(InLayoutName)
17 Если (LayoutName.IsNone())
19   Записывает в LayoutName значение TEXT("StandardCameraEditorToolkit_Layout_v1")
22 Вызывает BuildLayout()
```

<a id="sym-110362"></a>

## UE::Cameras::FStandardToolkitLayout::GetLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 25 · function

```
TSharedPtr<FTabManager::FLayout> UE::Cameras::FStandardToolkitLayout::GetLayout() const
```

AST · строки 25–28

```
27 Возвращает Layout
```

<a id="sym-110363"></a>

## UE::Cameras::FStandardToolkitLayout::BuildLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 30 · function

```
void UE::Cameras::FStandardToolkitLayout::BuildLayout()
```

AST · строки 30–85

```
32 Если (Layout.IsValid())
34   Завершает вызов без значения
37 Записывает в LeftTabStack значение FTabManager::NewStack()
38 Записывает в CenterTabStack значение FTabManager::NewStack()
39 Записывает в RightTabStack значение FTabManager::NewStack()
40 Записывает в BottomTabStack значение FTabManager::NewStack()
42 Записывает в Layout значение FTabManager::NewLayout(LayoutName) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( LeftTabStack ->SetExtensionId(LeftStackExtensionId) ->SetSizeCoefficient(0.2f) ) ->Split ( CenterTabStack ->SetExtensionId(CenterStackExtensionId) ->SetSizeCoefficient(0.6f) ->SetHideTabWell(true) ) ->Split ( RightTabStack ->SetExtensionId(RightStackExtensionId) ->SetSizeCoefficient(0.2f) ) ) ->Split ( BottomTabStack ->SetExtensionId(BottomStackExtensionId) ->SetSizeCoefficient(0.2f) ) )
81 Вызывает BottomTabStack->AddTab("ContentBrowserTab1", ETabState::ClosedTab)
82 Вызывает BottomTabStack->AddTab("ContentBrowserTab2", ETabState::ClosedTab)
83 Вызывает BottomTabStack->AddTab("ContentBrowserTab3", ETabState::ClosedTab)
84 Вызывает BottomTabStack->AddTab("ContentBrowserTab4", ETabState::ClosedTab)
```

<a id="sym-110364"></a>

## UE::Cameras::FStandardToolkitLayout::AddLeftTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 87 · function

```
void UE::Cameras::FStandardToolkitLayout::AddLeftTab(FName InTabId,ETabState::Type InTabState)
```

Передаёт управление LeftTabStack->AddTab с аргументами InTabId, InTabState. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает LeftTabStack->AddTab(InTabId, InTabState)
```

<a id="sym-110365"></a>

## UE::Cameras::FStandardToolkitLayout::AddRightTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 92 · function

```
void UE::Cameras::FStandardToolkitLayout::AddRightTab(FName InTabId,ETabState::Type InTabState)
```

Передаёт управление RightTabStack->AddTab с аргументами InTabId, InTabState. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает RightTabStack->AddTab(InTabId, InTabState)
```

<a id="sym-110366"></a>

## UE::Cameras::FStandardToolkitLayout::AddBottomTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 97 · function

```
void UE::Cameras::FStandardToolkitLayout::AddBottomTab(FName InTabId,ETabState::Type InTabState)
```

Передаёт управление BottomTabStack->AddTab с аргументами InTabId, InTabState. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает BottomTabStack->AddTab(InTabId, InTabState)
```

<a id="sym-110367"></a>

## UE::Cameras::FStandardToolkitLayout::AddCenterTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Toolkits/StandardToolkitLayout.cpp, строка 102 · function

```
void UE::Cameras::FStandardToolkitLayout::AddCenterTab(FName InTabId,ETabState::Type InTabState)
```

Передаёт управление CenterTabStack->AddTab с аргументами InTabId, InTabState. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает CenterTabStack->AddTab(InTabId, InTabState)
```

<a id="sym-110368"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::FCameraSystemRewindDebuggerExtension

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 23 · function

```
UE::Cameras::FCameraSystemRewindDebuggerExtension::FCameraSystemRewindDebuggerExtension()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-110369"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::~FCameraSystemRewindDebuggerExtension

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 27 · function

```
UE::Cameras::FCameraSystemRewindDebuggerExtension::~FCameraSystemRewindDebuggerExtension()
```

Передаёт управление EnsureDebugDrawDelegate с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает EnsureDebugDrawDelegate(false)
```

<a id="sym-110370"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 32 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 32–81

```
34 Если (RewindDebugger->IsPIESimulating() || RewindDebugger->GetRecordingDuration() == 0.0)
36   Вызывает EnsureDebugDrawDelegate(false)
37   Завершает вызов без значения
40 Вызывает EnsureDebugDrawDelegate(true)
42 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
43 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
45 Объявляет — const FCameraSystemTraceProvider* CameraSystemProvider = AnalysisSession->ReadProvider<FCameraSystemTraceProvider>(FCameraSystemTraceProvider::ProviderName);
46 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*RewindDebugger->GetAnalysisSession());
48 Объявляет — double CurrentTraceTime = RewindDebugger->CurrentTraceTime();
50 Объявляет — TraceServices::FFrame Frame;
51 Если (FrameProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, CurrentTraceTime, Frame))
53   Объявляет — const FCameraSystemTraceFrameData* FoundFrameData = nullptr;
54   Объявляет — const bool bIsActiveCamera = false;
56   Объявляет — const FCameraSystemTraceTimeline* CameraSystemTimeline = CameraSystemProvider->GetTimeline();
57   Вызывает CameraSystemTimeline->EnumerateEvents( Frame.StartTime, Frame.EndTime, [&FoundFrameData, bIsActiveCamera](double InStartTime, double InEndTime, uint32 InDepth, const FCameraSystemTraceFrameData& FrameData) { if (FRootCameraDebugBlock::ShouldDebugDraw(FrameData.CameraSystemID, bIsActiveCamera)) { FoundFrameData = &FrameData; } return TraceServices::EEventEnumerate::Continue; })
68   Если (FoundFrameData && CurrentTraceTime != LastTraceTime)
70     Записывает в LastTraceTime значение CurrentTraceTime
71     Записывает в WeakVisualizedWorld значение RewindDebugger->GetWorldToVisualize()
73     Вызывает DebugBlockStorage.DestroyDebugBlocks()
75     Объявляет — FCameraDebugBlock* ReadBlock = FCameraSystemTrace::ReadEvaluationTrace( FoundFrameData->SerializedBlocks, DebugBlockStorage);
77     Вызывает ensure(ReadBlock && ReadBlock->GetTypeID() == FRootCameraDebugBlock::StaticTypeID())
78     Записывает в RootDebugBlock значение ReadBlock->CastThisChecked<FRootCameraDebugBlock>()
```

<a id="sym-110371"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::Update::__anondd3c36b00102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 60 · function

```
UE::Cameras::FCameraSystemRewindDebuggerExtension::Update::__anondd3c36b00102(double InStartTime, double InEndTime, uint32 InDepth, const FCameraSystemTraceFrameData& FrameData)
```

Лямбда AST · строки 60–66

```
59 Захват лямбды — [&FoundFrameData, bIsActiveCamera]
61 Если (FRootCameraDebugBlock::ShouldDebugDraw(FrameData.CameraSystemID, bIsActiveCamera))
63   Записывает в FoundFrameData значение &FrameData
65 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-110372"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::Clear

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 83 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::Clear(IRewindDebugger * RewindDebugger)
```

AST · строки 83–91

```
85 Вызывает EnsureDebugDrawDelegate(false)
87 Записывает в WeakVisualizedWorld значение nullptr
89 Вызывает DebugBlockStorage.DestroyDebugBlocks(true)
90 Записывает в RootDebugBlock значение nullptr
```

<a id="sym-110373"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::EnsureDebugDrawDelegate

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 93 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::EnsureDebugDrawDelegate(bool bIsRegistered)
```

AST · строки 93–105

```
95 Если (bIsRegistered && !DebugDrawDelegateHandle.IsValid())
97   Записывает в DebugDrawDelegateHandle значение UDebugDrawService::Register( TEXT("GameplayDebug"), FDebugDrawDelegate::CreateRaw(this, &FCameraSystemRewindDebuggerExtension::DebugDraw))
100 Иначе
100   Если (!bIsRegistered && DebugDrawDelegateHandle.IsValid())
102     Вызывает UDebugDrawService::Unregister(DebugDrawDelegateHandle)
103     Вызывает DebugDrawDelegateHandle .Reset()
```

<a id="sym-110374"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.cpp, строка 107 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::DebugDraw(UCanvas * Canvas,APlayerController * PlayController)
```

AST · строки 107–129

```
109 Если (LevelEditorModule == nullptr)
111   Записывает в LevelEditorModule значение FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor")
114 Объявляет — UWorld* VisualizedWorld = WeakVisualizedWorld.Get();
115 Если (RootDebugBlock && VisualizedWorld)
117   Объявляет — bool bIsExternalRendering = false;
118   Если (LevelEditorModule)
120     Объявляет — TSharedPtr<SLevelViewport> LevelViewport = LevelEditorModule->GetFirstActiveLevelViewport();
121     Объявляет — FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
122     Записывает в bIsExternalRendering значение !LevelViewportClient.IsAnyActorLocked()
125   Объявляет — FRootCameraDebugDrawParams Params;
126   Объявляет — FCameraDebugRenderer CameraDebugRenderer(VisualizedWorld, Canvas, bIsExternalRendering);
127   Вызывает RootDebugBlock->RootDebugDraw(Params, CameraDebugRenderer)
```

<a id="sym-110375"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::FCameraSystemRewindDebuggerExtension

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.h, строка 31 · prototype

```
UE::Cameras::FCameraSystemRewindDebuggerExtension::FCameraSystemRewindDebuggerExtension()
```

[Разбор связанной реализации](symbols-0111.md#sym-110368)

<a id="sym-110376"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::~FCameraSystemRewindDebuggerExtension

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.h, строка 32 · prototype

```
UE::Cameras::FCameraSystemRewindDebuggerExtension::~FCameraSystemRewindDebuggerExtension()
```

[Разбор связанной реализации](symbols-0111.md#sym-110369)

<a id="sym-110377"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.h, строка 35 · prototype

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0111.md#sym-110370)

Комментарий исходника

```
IRewindDebuggerExtension interface.
```

<a id="sym-110378"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::Clear

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.h, строка 36 · prototype

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::Clear(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0111.md#sym-110372)

<a id="sym-110379"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::EnsureDebugDrawDelegate

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.h, строка 40 · prototype

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::EnsureDebugDrawDelegate(bool bIsRegistered)
```

[Разбор связанной реализации](symbols-0111.md#sym-110373)

<a id="sym-110380"></a>

## UE::Cameras::FCameraSystemRewindDebuggerExtension::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerExtension.h, строка 41 · prototype

```
void UE::Cameras::FCameraSystemRewindDebuggerExtension::DebugDraw(UCanvas * Canvas,APlayerController * PlayController)
```

[Разбор связанной реализации](symbols-0111.md#sym-110374)

<a id="sym-110381"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 25 · function

```
UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_BEGIN_ARGS(SCameraSystemRewindDebuggerTrackTimeline)
```

AST · строки 25–28

```
26 Инициализирует — : _ViewRange(TRange<double>(0,10)) , _DesiredSize(FVector2D(100.f, 20.f))
28 Пустое тело функции.
```

<a id="sym-110382"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_ATTRIBUTE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 29 · prototype

```
UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-110383"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_ATTRIBUTE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 30 · prototype

```
UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_ATTRIBUTE(FVector2D,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-110384"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_ATTRIBUTE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 31 · prototype

```
UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_ATTRIBUTE(TSharedPtr<FCameraSystemRewindDebuggerTrackTimelineData>,TimelineData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-110385"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 32 · function

```
UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::SLATE_END_ARGS()
```

Границы Ctags · строки 32–41

```
36 Записывает в ViewRange значение InArgs._ViewRange
37 Записывает в DesiredSize значение InArgs._DesiredSize
38 Записывает в TimelineData значение InArgs._TimelineData
40 Записывает в BackgroundBrush значение FAppStyle::GetBrush("Sequencer.SectionArea.Background")
```

<a id="sym-110386"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::ComputeDesiredSize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 45 · function

```
FVector2D UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает DesiredSize.Get()
```

<a id="sym-110387"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::OnPaint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 50 · function

```
int32 UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 50–55

```
52 Объявляет — const int32 NewLayer = PaintWindows(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
53 Объявляет — const int32 BaseLayer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled(bParentEnabled));
54 Возвращает FMath::Max(NewLayer, BaseLayer)
```

<a id="sym-110388"></a>

## UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::PaintWindows

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 59 · function

```
int32 UE::Cameras::SCameraSystemRewindDebuggerTrackTimeline::PaintWindows(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 59–96

```
61 Объявляет — TSharedPtr<FCameraSystemRewindDebuggerTrackTimelineData> ActualTimelineData = TimelineData.Get();
62 Если (!ActualTimelineData)
64   Возвращает LayerId
67 Объявляет — TRange<double> DebugTimeRange = ViewRange.Get();
69 Объявляет — SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen( DebugTimeRange, AllottedGeometry.GetLocalSize() );
70 Объявляет — FVector2D Size = AllottedGeometry.GetLocalSize();
72 Объявляет — const TArray<FCameraSystemRewindDebuggerTrackTimelineData::DataWindow>& Windows(ActualTimelineData->Windows);
73 Объявляет — const int NumWindows = Windows.Num();
74 Если (NumWindows > 0)
76   Цикл — for (int32 Index = 0; Index < NumWindows; ++Index)
78     Объявляет — const FCameraSystemRewindDebuggerTrackTimelineData::DataWindow& Window(Windows[Index]);
80     Объявляет — const float StartX = RangeToScreen.InputToLocalX(Window.TimeStart);
81     Объявляет — const float EndX = RangeToScreen.InputToLocalX(Window.TimeEnd);
82     Объявляет — const float SizeY = AllottedGeometry.Size.Y;
84     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2D(EndX - StartX, SizeY - 2), FSlateLayoutTransform(FVector2D(StartX, 1))), BackgroundBrush, ESlateDrawEffect::None, Window.Color)
94 Операция — LayerId++
95 Возвращает LayerId
```

<a id="sym-110389"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::FCameraSystemRewindDebuggerTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 107 · function

```
UE::Cameras::FCameraSystemRewindDebuggerTrack::FCameraSystemRewindDebuggerTrack()
```

AST · строки 107–113

```
109 Объявляет — const FName& GameplayCamerasEditorStyleName = FGameplayCamerasEditorStyle::Get()->GetStyleSetName();
110 Записывает в Icon значение FSlateIcon(GameplayCamerasEditorStyleName,"DebugCategory.PoseStats.Icon")
112 Записывает в TimelineData значение MakeShared<FCameraSystemRewindDebuggerTrackTimelineData>()
```

<a id="sym-110390"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetIconInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 115 · function

```
FSlateIcon UE::Cameras::FCameraSystemRewindDebuggerTrack::GetIconInternal()
```

AST · строки 115–118

```
117 Возвращает Icon
```

<a id="sym-110391"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetDisplayNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 120 · function

```
FText UE::Cameras::FCameraSystemRewindDebuggerTrack::GetDisplayNameInternal() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Gameplay Camera System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает LOCTEXT("DisplayName", "Gameplay Camera System")
```

<a id="sym-110392"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetTimelineViewInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 125 · function

```
TSharedPtr<SWidget> UE::Cameras::FCameraSystemRewindDebuggerTrack::GetTimelineViewInternal()
```

AST · строки 125–130

```
127 Возвращает SNew(SCameraSystemRewindDebuggerTrackTimeline) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .TimelineData(TimelineData)
```

<a id="sym-110393"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetTimelineViewInternal::__anondb6f16e80102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 128 · function

```
UE::Cameras::FCameraSystemRewindDebuggerTrack::GetTimelineViewInternal::__anondb6f16e80102()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-110394"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTargetTypeNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 132 · function

```
FName UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 132–137

```
135 Объявляет — static const FName TargetTypeName = APawn::StaticClass()->GetFName();
136 Возвращает TargetTypeName
```

<a id="sym-110395"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 144 · function

```
FName UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetNameInternal() const
```

AST · строки 144–147

```
146 Возвращает TrackName
```

<a id="sym-110396"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 149 · function

```
FName UE::Cameras::FCameraSystemRewindDebuggerTrack::GetNameInternal() const
```

AST · строки 149–152

```
151 Возвращает TrackName
```

<a id="sym-110397"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTrackTypesInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 154 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 154–157

```
156 Вызывает Types.Add({GetNameInternal(), LOCTEXT("DisplayName", "Gameplay Camera System")})
```

<a id="sym-110398"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::CreateTrackInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.cpp, строка 161 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 161–167

```
166 Возвращает MakeShared<FCameraSystemRewindDebuggerTrack>()
```

<a id="sym-110399"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::FCameraSystemRewindDebuggerTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 41 · prototype

```
UE::Cameras::FCameraSystemRewindDebuggerTrack::FCameraSystemRewindDebuggerTrack()
```

[Разбор связанной реализации](symbols-0111.md#sym-110389)

<a id="sym-110400"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetIconInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 45 · prototype

```
FSlateIcon UE::Cameras::FCameraSystemRewindDebuggerTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0111.md#sym-110390)

<a id="sym-110401"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetDisplayNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 46 · prototype

```
FText UE::Cameras::FCameraSystemRewindDebuggerTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110391)

<a id="sym-110402"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 47 · prototype

```
FName UE::Cameras::FCameraSystemRewindDebuggerTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110396)

<a id="sym-110403"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrack::GetTimelineViewInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 48 · prototype

```
TSharedPtr<SWidget> UE::Cameras::FCameraSystemRewindDebuggerTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0111.md#sym-110392)

<a id="sym-110404"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTargetTypeNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 64 · prototype

```
FName UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110394)

<a id="sym-110405"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetNameInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 65 · prototype

```
FName UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110395)

<a id="sym-110406"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTrackTypesInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 66 · prototype

```
void UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110397)

<a id="sym-110407"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::CreateTrackInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 68 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110398)

<a id="sym-110408"></a>

## UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::CreateTrackInternal

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemRewindDebuggerTrack.h, строка 70 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::Cameras::FCameraSystemRewindDebuggerTrackCreator::CreateTrackInternal(uint64 InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-110409"></a>

## UE::Cameras::FCameraSystemTraceAnalyzer::FCameraSystemTraceAnalyzer

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceAnalyzer.cpp, строка 13 · function

```
UE::Cameras::FCameraSystemTraceAnalyzer::FCameraSystemTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FCameraSystemTraceProvider & InProvider)
```

AST · строки 13–17

```
14 Инициализирует — : Session(InSession) , Provider(InProvider)
16 Пустое тело функции.
```

<a id="sym-110410"></a>

## UE::Cameras::FCameraSystemTraceAnalyzer::OnAnalysisBegin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceAnalyzer.cpp, строка 19 · function

```
void UE::Cameras::FCameraSystemTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 19–24

```
21 Объявляет — auto& Builder = Context.InterfaceBuilder;
23 Вызывает Builder.RouteEvent(0, "CameraSystem", "CameraSystemEvaluation")
```

<a id="sym-110411"></a>

## UE::Cameras::FCameraSystemTraceAnalyzer::OnEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceAnalyzer.cpp, строка 26 · function

```
bool UE::Cameras::FCameraSystemTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 26–48

```
28 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
30 Объявляет — FCameraSystemTraceFrameData FrameData;
32 Объявляет — uint64 Cycle = Context.EventData.GetValue<uint64>("Cycle");
33 Объявляет — double RecordingTime = Context.EventData.GetValue<double>("RecordingTime");
34 Записывает в FrameData.CameraSystemID значение Context.EventData.GetValue<int32>("CameraSystemDebugID")
35 Записывает в FrameData.EvaluatedLocation.X значение Context.EventData.GetValue<double>("EvaluatedLocationX")
36 Записывает в FrameData.EvaluatedLocation.Y значение Context.EventData.GetValue<double>("EvaluatedLocationY")
37 Записывает в FrameData.EvaluatedLocation.Z значение Context.EventData.GetValue<double>("EvaluatedLocationZ")
38 Записывает в FrameData.EvaluatedRotation.Yaw значение Context.EventData.GetValue<double>("EvaluatedRotationYaw")
39 Записывает в FrameData.EvaluatedRotation.Pitch значение Context.EventData.GetValue<double>("EvaluatedRotationPitch")
40 Записывает в FrameData.EvaluatedRotation.Roll значение Context.EventData.GetValue<double>("EvaluatedRotationRoll")
41 Записывает в FrameData.EvaluatedFieldOfView значение Context.EventData.GetValue<float>("EvaluatedFieldOfView")
42 Записывает в FrameData.SerializedBlocks значение Context.EventData.GetArrayView<uint8>("SerializedBlocks")
44 Объявляет — double EventTime = Context.EventTime.AsSeconds(Cycle);
45 Вызывает Provider.AppendFrameData(EventTime, MoveTemp(FrameData))
47 Возвращает true
```

<a id="sym-110412"></a>

## UE::Cameras::FCameraSystemTraceAnalyzer::FCameraSystemTraceAnalyzer

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceAnalyzer.h, строка 25 · prototype

```
UE::Cameras::FCameraSystemTraceAnalyzer::FCameraSystemTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FCameraSystemTraceProvider & InProvider)
```

[Разбор связанной реализации](symbols-0111.md#sym-110409)

<a id="sym-110413"></a>

## UE::Cameras::FCameraSystemTraceAnalyzer::OnAnalysisBegin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceAnalyzer.h, строка 28 · prototype

```
void UE::Cameras::FCameraSystemTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0111.md#sym-110410)

Комментарий исходника

```
IAnalyzer interface
```

<a id="sym-110414"></a>

## UE::Cameras::FCameraSystemTraceAnalyzer::OnEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceAnalyzer.h, строка 29 · prototype

```
bool UE::Cameras::FCameraSystemTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0111.md#sym-110411)

<a id="sym-110415"></a>

## UE::Cameras::FCameraSystemTraceModule::GetModuleInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.cpp, строка 17 · function

```
void UE::Cameras::FCameraSystemTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 17–21

```
19 Записывает в OutModuleInfo.Name значение ModuleName
20 Записывает в OutModuleInfo.DisplayName значение TEXT("Camera System")
```

<a id="sym-110416"></a>

## UE::Cameras::FCameraSystemTraceModule::OnAnalysisBegin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.cpp, строка 23 · function

```
void UE::Cameras::FCameraSystemTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 23–28

```
25 Объявляет — TSharedPtr<FCameraSystemTraceProvider> CameraSystemProvider = MakeShared<FCameraSystemTraceProvider>(InSession);
26 Вызывает InSession.AddProvider(FCameraSystemTraceProvider::ProviderName, CameraSystemProvider)
27 Вызывает InSession.AddAnalyzer(new FCameraSystemTraceAnalyzer(InSession, *CameraSystemProvider))
```

<a id="sym-110417"></a>

## UE::Cameras::FCameraSystemTraceModule::GetLoggers

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.cpp, строка 30 · function

```
void UE::Cameras::FCameraSystemTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

Передаёт управление OutLoggers.Add с аргументами *FCameraSystemTrace::LoggerName. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает OutLoggers.Add(*FCameraSystemTrace::LoggerName)
```

<a id="sym-110418"></a>

## UE::Cameras::FCameraSystemTraceModule::GenerateReports

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.cpp, строка 35 · function

```
void UE::Cameras::FCameraSystemTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-110419"></a>

## UE::Cameras::FCameraSystemTraceModule::GetModuleInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.h, строка 22 · prototype

```
void UE::Cameras::FCameraSystemTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0111.md#sym-110415)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-110420"></a>

## UE::Cameras::FCameraSystemTraceModule::OnAnalysisBegin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.h, строка 23 · prototype

```
void UE::Cameras::FCameraSystemTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0111.md#sym-110416)

<a id="sym-110421"></a>

## UE::Cameras::FCameraSystemTraceModule::GetLoggers

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.h, строка 24 · prototype

```
void UE::Cameras::FCameraSystemTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0111.md#sym-110417)

<a id="sym-110422"></a>

## UE::Cameras::FCameraSystemTraceModule::GenerateReports

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.h, строка 25 · prototype

```
void UE::Cameras::FCameraSystemTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0111.md#sym-110418)

<a id="sym-110423"></a>

## UE::Cameras::FCameraSystemTraceModule::GetCommandLineArgument

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceModule.h, строка 26 · function

```
const TCHAR * UE::Cameras::FCameraSystemTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "gameplaycameras". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("gameplaycameras")
```

<a id="sym-110424"></a>

## UE::Cameras::FCameraSystemTraceProvider::FCameraSystemTraceProvider

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceProvider.cpp, строка 12 · function

```
UE::Cameras::FCameraSystemTraceProvider::FCameraSystemTraceProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 12–16

```
13 Инициализирует — : Session(InSession)
15 Записывает в Timeline значение MakeShared<FFrameDataPointTimeline>(Session.GetLinearAllocator())
```

<a id="sym-110425"></a>

## UE::Cameras::FCameraSystemTraceProvider::AppendFrameData

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceProvider.cpp, строка 18 · function

```
void UE::Cameras::FCameraSystemTraceProvider::AppendFrameData(double InRecordingTime,FCameraSystemTraceFrameData && InFrameData)
```

AST · строки 18–23

```
20 Вызывает Session.WriteAccessCheck()
22 Вызывает Timeline->AppendEvent(InRecordingTime, MoveTemp(InFrameData))
```

<a id="sym-110426"></a>

## UE::Cameras::FCameraSystemTraceProvider::FCameraSystemTraceProvider

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceProvider.h, строка 40 · prototype

```
UE::Cameras::FCameraSystemTraceProvider::FCameraSystemTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0111.md#sym-110424)

<a id="sym-110427"></a>

## UE::Cameras::FCameraSystemTraceProvider::AppendFrameData

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceProvider.h, строка 42 · prototype

```
void UE::Cameras::FCameraSystemTraceProvider::AppendFrameData(double InRecordingTime,FCameraSystemTraceFrameData && InFrameData)
```

[Разбор связанной реализации](symbols-0111.md#sym-110425)

<a id="sym-110428"></a>

## UE::Cameras::FCameraSystemTraceProvider::GetTimeline

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Trace/CameraSystemTraceProvider.h, строка 44 · function

```
const FCameraSystemTraceTimeline * UE::Cameras::FCameraSystemTraceProvider::GetTimeline() const
```

Возвращает результат Timeline.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Timeline.Get()
```

<a id="sym-110429"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 37 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::Construct(const FArguments & InArgs,const TSharedRef<FBaseAssetToolkit> & InToolkit,const TSharedRef<IGameplayCamerasFamily> & InFamily,UClass * InAssetType)
```

AST · строки 37–136

```
39 Записывает в WeakToolkit значение InToolkit
41 Записывает в Family значение InFamily
42 Записывает в FamilyAssetType значение InAssetType
44 Записывает в bRefreshAssetDatas значение true
46 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
47 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SCameraFamilyAssetShortcut::HandleFilesLoaded)
48 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SCameraFamilyAssetShortcut::HandleAssetAdded)
49 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SCameraFamilyAssetShortcut::HandleAssetRemoved)
50 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &SCameraFamilyAssetShortcut::HandleAssetRenamed)
52 Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().AddSP(this, &SCameraFamilyAssetShortcut::HandleCameraAssetBuilt)
53 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().AddSP(this, &SCameraFamilyAssetShortcut::HandleCameraRigAssetBuilt)
55 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar");
57 Операция — ChildSlot [ SNew(SHorizontalBox) // Fat button, when there's only one asset of this type. +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(SoloCheckBox, SCheckBox) .Style(FAppStyle::Get(), "SegmentedCombo.ButtonOnly") .OnCheckStateChanged(this, &SCameraFamilyAssetShortcut::HandleButtonClick) .IsChecked(this, &SCameraFamilyAssetShortcut::GetCheckState) .IsEnabled(this, &SCameraFamilyAssetShortcut::IsSoloButtonEnabled) .Visibility(this, &SCameraFamilyAssetShortcut::GetSoloButtonVisibility) .ToolTipText(this, &SCameraFamilyAssetShortcut::GetButtonTooltip) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(28.f, 4.f)) [ SNew(SImage) .ColorAndOpacity(this, &SCameraFamilyAssetShortcut::GetAssetTint) .Image(this, &SCameraFamilyAssetShortcut::GetAssetIcon) ] ] ] // Button/dropdown pair, when there are more than one asset of this type. +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(ComboCheckBox, SCheckBox) .Style(FAppStyle::Get(), "SegmentedCombo.Left") .OnCheckStateChanged(this, &SCameraFamilyAssetShortcut::HandleButtonClick) .IsChecked(this, &SCameraFamilyAssetShortcut::GetCheckState) .Visibility(this, &SCameraFamilyAssetShortcut::GetComboButtonVisibility) .ToolTipText(this, &SCameraFamilyAssetShortcut::GetButtonTooltip) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(16.f, 4.f)) [ SNew(SImage) .ColorAndOpacity(this, &SCameraFamilyAssetShortcut::GetAssetTint) .Image(this, &SCameraFamilyAssetShortcut::GetAssetIcon) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SSeparator) .Visibility(this, &SCameraFamilyAssetShortcut::GetComboDropdownVisibility) .Thickness(1.0f) .Orientation(EOrientation::Orient_Vertical) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(ComboDropdown, SComboButton) .Visibility(this, &SCameraFamilyAssetShortcut::GetComboDropdownVisibility) .ContentPadding(FMargin(7.f, 0.f)) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(&FAppStyle::Get(), "SegmentedCombo.Right") .OnGetMenuContent(this, &SCameraFamilyAssetShortcut::HandleGetDropdownMenuContent) ] ]
135 Вызывает EnableToolTipForceField(true)
```

<a id="sym-110430"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::~SCameraFamilyAssetShortcut

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 138 · function

```
UE::Cameras::SCameraFamilyAssetShortcut::~SCameraFamilyAssetShortcut()
```

AST · строки 138–154

```
140 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
142   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
143   Если (AssetRegistry)
145     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
146     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
147     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
148     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
152 Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().RemoveAll(this)
153 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().RemoveAll(this)
```

<a id="sym-110431"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 156 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 156–167

```
158 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
160 Если (bRefreshAssetDatas)
162   Записывает в bRefreshAssetDatas значение false
164   Вызывает AssetDatas.Reset()
165   Вызывает Family->FindAssetsOfType(FamilyAssetType, AssetDatas)
```

<a id="sym-110432"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 169 · function

```
const FSlateBrush * UE::Cameras::SCameraFamilyAssetShortcut::GetAssetIcon() const
```

Возвращает результат Family->GetAssetIcon с аргументами FamilyAssetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Family->GetAssetIcon(FamilyAssetType)
```

<a id="sym-110433"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 174 · function

```
FSlateColor UE::Cameras::SCameraFamilyAssetShortcut::GetAssetTint() const
```

AST · строки 174–181

```
176 Если (GetCheckState() == ECheckBoxState::Checked)
178   Возвращает FSlateColor::UseForeground()
180 Возвращает Family->GetAssetTint(FamilyAssetType)
```

<a id="sym-110434"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetCheckState

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 183 · function

```
ECheckBoxState UE::Cameras::SCameraFamilyAssetShortcut::GetCheckState() const
```

AST · строки 183–201

```
185 Если (TSharedPtr<FBaseAssetToolkit> Toolkit = WeakToolkit.Pin())
187   Объявляет — const TArray<UObject*>* Objects = Toolkit->GetObjectsCurrentlyBeingEdited();
188   Если (Objects != nullptr && AssetDatas.Num() == 1)
190     Объявляет — const FAssetData& AssetData = AssetDatas[0];
191     Перебор — for (UObject* Object : *Objects)
193       Если (Object->GetPathName().Compare(AssetData.GetObjectPathString(), ESearchCase::IgnoreCase) == 0)
195         Возвращает ECheckBoxState::Checked
200 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-110435"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetButtonTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 203 · function

```
FText UE::Cameras::SCameraFamilyAssetShortcut::GetButtonTooltip() const
```

AST · строки 203–225

```
205 Если (AssetDatas.Num() > 1)
207   Возвращает FText::Format( LOCTEXT("ShortcutComboTooltipFmt", "{0}\nAsset Types: {1}"), Family->GetAssetTypeTooltip(FamilyAssetType), FamilyAssetType->GetDisplayNameText())
212 Иначе
212   Если (AssetDatas.Num() == 1)
214     Возвращает FText::Format( LOCTEXT("ShortcutSoloTooltipFmt", "Open {0}\nAsset Type: {1}"), FText::FromString(AssetDatas[0].GetFullName()), FamilyAssetType->GetDisplayNameText())
219   Иначе
221     Возвращает FText::Format( LOCTEXT("ShortcutNoMatchTooltipFmt", "No related assets found\nAsset Type: {0}"), FamilyAssetType->GetDisplayNameText())
```

<a id="sym-110436"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleButtonClick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 227 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleButtonClick(ECheckBoxState InState)
```

AST · строки 227–247

```
229 Если (AssetDatas.Num() == 1)
231   Объявляет — const FAssetData& AssetData(AssetDatas[0]);
232   Если (UObject* AssetObject = AssetData.GetAsset())
234     Объявляет — TArray<UObject*> Assets;
235     Вызывает Assets.Add(AssetObject)
236     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
238   Иначе
240     Вызывает UE_LOGF(LogCameraSystemEditor, Error, "Asset cannot be opened: %ls", *AssetData.GetObjectPathString())
243 Иначе
243   Если (AssetDatas.Num() > 1)
245     Вызывает ComboDropdown->SetIsOpen(true)
```

<a id="sym-110437"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetSoloButtonVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 249 · function

```
EVisibility UE::Cameras::SCameraFamilyAssetShortcut::GetSoloButtonVisibility() const
```

AST · строки 249–252

```
251 Возвращает AssetDatas.Num() <= 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-110438"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::IsSoloButtonEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 254 · function

```
bool UE::Cameras::SCameraFamilyAssetShortcut::IsSoloButtonEnabled() const
```

AST · строки 254–257

```
256 Возвращает AssetDatas.Num() > 0
```

<a id="sym-110439"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetComboButtonVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 259 · function

```
EVisibility UE::Cameras::SCameraFamilyAssetShortcut::GetComboButtonVisibility() const
```

AST · строки 259–262

```
261 Возвращает AssetDatas.Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-110440"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetComboDropdownVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 264 · function

```
EVisibility UE::Cameras::SCameraFamilyAssetShortcut::GetComboDropdownVisibility() const
```

AST · строки 264–267

```
266 Возвращает AssetDatas.Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-110441"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleGetDropdownMenuContent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 269 · function

```
TSharedRef<SWidget> UE::Cameras::SCameraFamilyAssetShortcut::HandleGetDropdownMenuContent()
```

AST · строки 269–306

```
271 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
272 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
274 Если (AssetDatas.Num() > 1)
276   Вызывает MenuBuilder.BeginSection("AssetSelection", LOCTEXT("AssetSelectionSection", "Select Asset"))
278   Объявляет — FAssetPickerConfig AssetPickerConfig;
279   Записывает в AssetPickerConfig.bCanShowClasses значение false
280   Перебор — for (const FAssetData& AssetData : AssetDatas)
282     Вызывает AssetPickerConfig.Filter.SoftObjectPaths.Add(AssetData.GetSoftObjectPath())
285   Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::SingleToggle
286   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SCameraFamilyAssetShortcut::HandleOpenSecondaryAsset)
287   Записывает в AssetPickerConfig.bAllowNullSelection значение false
288   Записывает в AssetPickerConfig.ThumbnailLabel значение EThumbnailLabel::ClassName
289   Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
291   Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = IContentBrowserSingleton::Get();
293   Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.f) .HeightOverride(600.f) [ ContentBrowserSingleton.CreateAssetPicker(AssetPickerConfig) ], FText(), true)
302   Вызывает MenuBuilder.EndSection()
305 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-110442"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleOpenSecondaryAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 308 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleOpenSecondaryAsset(const FAssetData & InAssetData)
```

AST · строки 308–318

```
310 Если (InAssetData.IsValid())
312   Вызывает FSlateApplication::Get().DismissAllMenus()
314   Объявляет — TArray<UObject*> Assets;
315   Вызывает Assets.Add(InAssetData.GetAsset())
316   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
```

<a id="sym-110443"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::DoesFamilySupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 320 · function

```
bool UE::Cameras::SCameraFamilyAssetShortcut::DoesFamilySupport(const FAssetData & InAssetData)
```

AST · строки 320–328

```
322 Объявляет — TArray<UClass*> AssetTypes;
323 Вызывает Family->GetAssetTypes(AssetTypes)
324 Возвращает AssetTypes.ContainsByPredicate([&InAssetData](UClass* AssetType) { return InAssetData.AssetClassPath == AssetType->GetClassPathName(); })
```

<a id="sym-110444"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::DoesFamilySupport::__anon3ff194990102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 325 · function

```
UE::Cameras::SCameraFamilyAssetShortcut::DoesFamilySupport::__anon3ff194990102(UClass* AssetType)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [&InAssetData]
326 Возвращает InAssetData.AssetClassPath == AssetType->GetClassPathName()
```

<a id="sym-110445"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleFilesLoaded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 330 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleFilesLoaded()
```

Выполняет присваивание bRefreshAssetDatas из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в bRefreshAssetDatas значение true
```

<a id="sym-110446"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRemoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 335 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 335–341

```
337 Если (DoesFamilySupport(InAssetData))
339   Записывает в bRefreshAssetDatas значение true
```

<a id="sym-110447"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRenamed

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 343 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 343–349

```
345 Если (DoesFamilySupport(InAssetData))
347   Записывает в bRefreshAssetDatas значение true
```

<a id="sym-110448"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetAdded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 351 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetAdded(const FAssetData & InAssetData)
```

AST · строки 351–361

```
353 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
354 Если (!AssetRegistry.IsLoadingAssets())
356   Если (DoesFamilySupport(InAssetData))
358     Записывает в bRefreshAssetDatas значение true
```

<a id="sym-110449"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 363 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraAssetBuilt(const UCameraAsset * InCameraAsset)
```

Выполняет присваивание bRefreshAssetDatas из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–366

```
365 Записывает в bRefreshAssetDatas значение true
```

<a id="sym-110450"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.cpp, строка 368 · function

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraRigAssetBuilt(const UCameraRigAsset * InCameraAsset)
```

Выполняет присваивание bRefreshAssetDatas из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–371

```
370 Записывает в bRefreshAssetDatas значение true
```

<a id="sym-110451"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 24 · function

```
UE::Cameras::SCameraFamilyAssetShortcut::SLATE_BEGIN_ARGS(SCameraFamilyAssetShortcut)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-110452"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 26 · prototype

```
UE::Cameras::SCameraFamilyAssetShortcut::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-110453"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::~SCameraFamilyAssetShortcut

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 29 · prototype

```
UE::Cameras::SCameraFamilyAssetShortcut::~SCameraFamilyAssetShortcut()
```

[Разбор связанной реализации](symbols-0111.md#sym-110430)

<a id="sym-110454"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 33 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0111.md#sym-110431)

<a id="sym-110455"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 37 · prototype

```
const FSlateBrush * UE::Cameras::SCameraFamilyAssetShortcut::GetAssetIcon() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110432)

<a id="sym-110456"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 38 · prototype

```
FSlateColor UE::Cameras::SCameraFamilyAssetShortcut::GetAssetTint() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110433)

<a id="sym-110457"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetCheckState

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 39 · prototype

```
ECheckBoxState UE::Cameras::SCameraFamilyAssetShortcut::GetCheckState() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110434)

<a id="sym-110458"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetButtonTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 40 · prototype

```
FText UE::Cameras::SCameraFamilyAssetShortcut::GetButtonTooltip() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110435)

<a id="sym-110459"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleButtonClick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 41 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleButtonClick(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0111.md#sym-110436)

<a id="sym-110460"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetSoloButtonVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 43 · prototype

```
EVisibility UE::Cameras::SCameraFamilyAssetShortcut::GetSoloButtonVisibility() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110437)

<a id="sym-110461"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::IsSoloButtonEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 44 · prototype

```
bool UE::Cameras::SCameraFamilyAssetShortcut::IsSoloButtonEnabled() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110438)

<a id="sym-110462"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetComboButtonVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 46 · prototype

```
EVisibility UE::Cameras::SCameraFamilyAssetShortcut::GetComboButtonVisibility() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110439)

<a id="sym-110463"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::GetComboDropdownVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 47 · prototype

```
EVisibility UE::Cameras::SCameraFamilyAssetShortcut::GetComboDropdownVisibility() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110440)

<a id="sym-110464"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleGetDropdownMenuContent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::Cameras::SCameraFamilyAssetShortcut::HandleGetDropdownMenuContent()
```

[Разбор связанной реализации](symbols-0111.md#sym-110441)

<a id="sym-110465"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleOpenSecondaryAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 49 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleOpenSecondaryAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0111.md#sym-110442)

<a id="sym-110466"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::DoesFamilySupport

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 51 · prototype

```
bool UE::Cameras::SCameraFamilyAssetShortcut::DoesFamilySupport(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0111.md#sym-110443)

<a id="sym-110467"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleFilesLoaded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 53 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleFilesLoaded()
```

[Разбор связанной реализации](symbols-0111.md#sym-110445)

<a id="sym-110468"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRemoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 54 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0111.md#sym-110446)

<a id="sym-110469"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRenamed

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 55 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0111.md#sym-110447)

<a id="sym-110470"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetAdded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 56 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0111.md#sym-110448)

<a id="sym-110471"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 58 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraAssetBuilt(const UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110449)

<a id="sym-110472"></a>

## UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyAssetShortcut.h, строка 59 · prototype

```
void UE::Cameras::SCameraFamilyAssetShortcut::HandleCameraRigAssetBuilt(const UCameraRigAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110450)

<a id="sym-110473"></a>

## UE::Cameras::SCameraFamilyShortcutBar::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyShortcutBar.cpp, строка 19 · function

```
void UE::Cameras::SCameraFamilyShortcutBar::Construct(const FArguments & InArgs,const TSharedRef<FBaseAssetToolkit> & InToolkit,const TSharedRef<IGameplayCamerasFamily> & InFamily)
```

AST · строки 19–34

```
21 Записывает в WeakToolkit значение InToolkit
23 Записывает в Family значение InFamily
25 Записывает в HorizontalBox значение SNew(SHorizontalBox)
27 Вызывает BuildShortcuts()
30 Операция — ChildSlot [ HorizontalBox.ToSharedRef() ]
```

<a id="sym-110474"></a>

## UE::Cameras::SCameraFamilyShortcutBar::BuildShortcuts

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SCameraFamilyShortcutBar.cpp, строка 36 · function

```
void UE::Cameras::SCameraFamilyShortcutBar::BuildShortcuts()
```

AST · строки 36–52

```
38 Объявляет — TArray<UClass*> AssetTypes;
39 Вызывает Family->GetAssetTypes(AssetTypes)
41 Объявляет — TSharedRef<FBaseAssetToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
43 Перебор — for (UClass* Class : AssetTypes)
45   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(0.0f, 4.0f, 16.0f, 4.0f) [ SNew(SCameraFamilyAssetShortcut, Toolkit, Family.ToSharedRef(), Class) ]
```

<a id="sym-110475"></a>

## UE::Cameras::SDeleteCameraObjectDialog::Construct

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 25 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::Construct(const FArguments & InArgs)
```

AST · строки 25–161

```
27 Записывает в WeakParentWindow значение InArgs._ParentWindow
29 Записывает в ObjectsToDelete значение InArgs._ObjectsToDelete
30 Вызывает ObjectsToDelete.Remove(nullptr)
32 Записывает в State значение (ObjectsToDelete.Num() > 0) ? EState::StartScanning : EState::Waiting
34 Записывает в bRenameObjectsAsTrash значение InArgs._RenameObjectsAsTrash.Get()
36 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Green) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility(this, &SDeleteCameraObjectDialog::GetNoReferencesVisibility) .Padding(5.0f) [ SNew(STextBlock) .Text(LOCTEXT( "ObjectsOkToDelete", "No assets reference the objects being deleted.")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Red) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility(this, &SDeleteCameraObjectDialog::GetReferencesVisiblity) .Padding(5.0f) [ SNew(STextBlock) .Text(LOCTEXT( "ObjectsPendingDeleteAreInUse", "Some of the objects being deleted are referenced by other assets.")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(5.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(0, 0, 0, 3)) .Visibility(this, &SDeleteCameraObjectDialog::GetReferencesVisiblity) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .Padding(3.0f) [ SNew(STextBlock) .Text(LOCTEXT( "AssetsReferencingObjectsPendingDelete", "Assets Referencing the Objects to Delete")) .Font(FAppStyle::GetFontStyle("BoldFont")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SDeleteCameraObjectDialog::BuildReferencerAssetPicker() ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(6, 0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Delete", "Delete")) .ToolTipText(LOCTEXT("DeleteTooltipText", "Perform the delete")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Danger") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .IsEnabled(this, &SDeleteCameraObjectDialog::IsDeleteEnabled) .OnClicked(this, &SDeleteCameraObjectDialog::OnDeleteClicked) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(6, 0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .ToolTipText(LOCTEXT("CancelDeleteTooltipText", "Cancel the delete")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .OnClicked(this, &SDeleteCameraObjectDialog::OnCancelClicked) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SProgressBar) .Visibility(this, &SDeleteCameraObjectDialog::GetProgressBarVisibility) .Percent(this, &SDeleteCameraObjectDialog::GetProgressBarPercent) ] ]
```

<a id="sym-110476"></a>

## UE::Cameras::SDeleteCameraObjectDialog::ShouldPerformDelete

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 163 · function

```
bool UE::Cameras::SDeleteCameraObjectDialog::ShouldPerformDelete() const
```

AST · строки 163–166

```
165 Возвращает bPerformDelete
```

<a id="sym-110477"></a>

## UE::Cameras::SDeleteCameraObjectDialog::PerformReferenceReplacement

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 168 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::PerformReferenceReplacement()
```

AST · строки 168–267

```
176 Объявляет — TArray<UPackage*> DirtiedPackages;
177 Объявляет — TArray<UPackage*> PackagesToDeleteFrom;
178 Объявляет — TSet<UObject*> ObjectsToReplaceWithin;
179 Перебор — for (const FName PackageName : ReferencingPackages)
181   Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName.ToString());
182   Если (ensure(Package))
184     Вызывает DirtiedPackages.Add(Package)
186     Объявляет — UObject* PackageAsset = Package->FindAssetInPackage();
187     Если (ensure(PackageAsset))
189       Вызывает ObjectsToReplaceWithin.Add(PackageAsset)
193 Перебор — for (UObject* Object : ObjectsToDelete)
195   Объявляет — UPackage* Package = Object->GetOutermost();
196   Если (ensure(Package))
198     Вызывает DirtiedPackages.Add(Package)
199     Вызывает PackagesToDeleteFrom.Add(Package)
201     Объявляет — UObject* PackageAsset = Package->FindAssetInPackage();
202     Если (ensure(PackageAsset))
204       Вызывает ObjectsToReplaceWithin.Add(PackageAsset)
208 Вызывает ensure(ObjectsToReplaceWithin.Num() > 0)
209 Вызывает ObjectTools::ForceReplaceReferences(nullptr, ObjectsToDelete, ObjectsToReplaceWithin)
212 Если (DirtiedPackages.Num() > 0)
214   Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
215   Записывает в SaveParams.bCheckDirty значение false
216   Записывает в SaveParams.bPromptToSave значение true
217   Записывает в SaveParams.bCanBeDeclined значение false
218   Записывает в SaveParams.bIsExplicitSave значение true
220   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(ObjectPtrDecay(DirtiedPackages), SaveParams)
224 Перебор — for (UObject* Object : ObjectsToDelete)
226   Вызывает Object->ClearFlags(RF_Public | RF_Standalone)
230 Объявляет — TSet<UObject*> ObjectsToDeleteSet(ObjectsToDelete);
231 Перебор — for (UPackage* Package : PackagesToDeleteFrom)
233   Объявляет — TArray<UObject*> ObjectsInPackage;
234   Вызывает GetObjectsWithPackage(Package, ObjectsInPackage)
235   Перебор — for (UObject* Object : ObjectsInPackage)
237     Объявляет — UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object);
238     Если (Redirector && ObjectsToDeleteSet.Contains(Redirector->DestinationObject))
240       Вызывает Redirector->ClearFlags(RF_Public | RF_Standalone)
241       Записывает в Redirector->DestinationObject значение nullptr
247 Если (bRenameObjectsAsTrash)
249   Объявляет — TStringBuilder<256> StringBuilder;
250   Перебор — for (UObject* Object : ObjectsToDelete)
252     Вызывает StringBuilder.Reset()
253     Вызывает StringBuilder.Append("TRASH_")
254     Вызывает StringBuilder.Append(Object->GetName())
255     Вызывает Object->Rename(StringBuilder.ToString())
260 Если (OnDeletedObject.IsBound())
262   Перебор — for (UObject* Object : ObjectsToDelete)
264     Вызывает OnDeletedObject.Execute(Object)
```

<a id="sym-110478"></a>

## UE::Cameras::SDeleteCameraObjectDialog::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 269 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 269–301

```
271 Объявляет — static const double MaxTickTime = 0.1;
273 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
274 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
276 Объявляет — const double StartTickTime = FPlatformTime::Seconds();
277 Цикл с условием — while (State != EState::Waiting && FPlatformTime::Seconds() - StartTickTime < MaxTickTime)
279   Выбор ветви — switch (State)
281     Ветка EState::Waiting
283       Вызывает ensure(false)
284       Выходит из ближайшего цикла или switch — break;
285     Ветка EState::StartScanning
286       Вызывает StartScanning()
287       Выходит из ближайшего цикла или switch — break;
288     Ветка EState::ScanNextObject
289       Вызывает ScanNextObject(AssetRegistry)
290       Выходит из ближайшего цикла или switch — break;
291     Ветка EState::ScanNextReferencingPackage
292       Вызывает ScanNextReferencingPackage()
293       Выходит из ближайшего цикла или switch — break;
294     Ветка EState::FinishScanning
295       Вызывает FinishScanning()
296       Выходит из ближайшего цикла или switch — break;
300 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-110479"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnKeyDown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 303 · function

```
FReply UE::Cameras::SDeleteCameraObjectDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 303–312

```
305 Если (InKeyEvent.GetKey() == EKeys::Escape)
307   Вызывает OnCancelClicked()
308   Возвращает FReply::Handled()
311 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-110480"></a>

## UE::Cameras::SDeleteCameraObjectDialog::StartScanning

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 314 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::StartScanning()
```

AST · строки 314–325

```
316 Вызывает ReferencingPackages.Reset()
317 Записывает в bIsAnyReferencedInMemoryByNonUndo значение false
318 Записывает в bIsAnyReferencedInMemoryByUndo значение false
320 Вызывает PossiblyReferencingPackages.Reset()
321 Записывает в NextObjectToScan значение 0
322 Записывает в NextPackageToScan значение 0
324 Записывает в State значение ObjectsToDelete.Num() > 0 ? EState::ScanNextObject : EState::FinishScanning
```

<a id="sym-110481"></a>

## UE::Cameras::SDeleteCameraObjectDialog::ScanNextObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 327 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::ScanNextObject(IAssetRegistry & AssetRegistry)
```

AST · строки 327–380

```
329 Если (!ensure(ObjectsToDelete.IsValidIndex(NextObjectToScan)))
331   Записывает в State значение EState::ScanNextReferencingPackage
332   Завершает вызов без значения
335 Объявляет — UObject* ObjectToScan = ObjectsToDelete[NextObjectToScan];
336 Операция — NextObjectToScan++
337 Если (NextObjectToScan >= ObjectsToDelete.Num())
339   Записывает в State значение EState::ScanNextReferencingPackage
342 Если (!ensure(ObjectToScan))
344   Завершает вызов без значения
347 Объявляет — UPackage* Package = ObjectToScan->GetOutermost();
352 Если (Package)
354   Объявляет — TArray<FName> OnDiskReferencers;
355   Вызывает AssetRegistry.GetReferencers(Package->GetFName(), OnDiskReferencers)
356   Вызывает PossiblyReferencingPackages.Append(OnDiskReferencers)
361 Объявляет — bool bIsReferencedInMemoryByNonUndo = false;
362 Объявляет — bool bIsReferencedInMemoryByUndo = false;
363 Объявляет — FReferencerInformationList MemoryReferences;
364 Вызывает ObjectTools::GatherObjectReferencersForDeletion( ObjectToScan, bIsReferencedInMemoryByNonUndo, bIsReferencedInMemoryByUndo, &MemoryReferences)
367 Объявляет — UPackage* TransientPackage = GetTransientPackage();
368 Перебор — for (const FReferencerInformation& ExternalReference : MemoryReferences.ExternalReferences)
370   Объявляет — UPackage* ExternalReferencePackage = ExternalReference.Referencer->GetOutermost();
371   Если (ExternalReferencePackage != Package && ExternalReferencePackage != TransientPackage)
373     Вызывает ReferencingPackages.Add(ExternalReferencePackage->GetFName())
377 Обновляет bIsAnyReferencedInMemoryByNonUndo операцией |= с bIsReferencedInMemoryByNonUndo
378 Обновляет bIsAnyReferencedInMemoryByUndo операцией |= с bIsReferencedInMemoryByUndo
```

<a id="sym-110482"></a>

## UE::Cameras::SDeleteCameraObjectDialog::ScanNextReferencingPackage

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 382 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::ScanNextReferencingPackage()
```

AST · строки 382–432

```
387 Если (ReferencingPackagesToScan.IsEmpty())
389   Если (!PossiblyReferencingPackages.IsEmpty())
391     Записывает в ReferencingPackagesToScan значение PossiblyReferencingPackages.Array()
393   Иначе
395     Записывает в State значение EState::FinishScanning
396     Завершает вызов без значения
400 Если (!ensure(ReferencingPackagesToScan.IsValidIndex(NextPackageToScan)))
402   Записывает в State значение EState::FinishScanning
403   Завершает вызов без значения
406 Объявляет — const FName ReferencingPackageName = ReferencingPackagesToScan[NextPackageToScan];
407 Операция — NextPackageToScan++
408 Если (NextPackageToScan >= ReferencingPackagesToScan.Num())
410   Записывает в State значение EState::FinishScanning
413 Объявляет — UPackage* Package = FindPackage(nullptr, *ReferencingPackageName.ToString());
414 Если (!ensure(Package))
416   Завершает вызов без значения
419 Объявляет — UObject* PackageAsset = Package->FindAssetInPackage();
420 Если (!ensure(PackageAsset))
422   Завершает вызов без значения
425 Объявляет — FObjectReferenceFinder ReferenceFinder(PackageAsset, ObjectsToDelete);
426 Вызывает ReferenceFinder.CollectReferences()
427 Если (ReferenceFinder.HasAnyObjectReference())
430   Вызывает ReferencingPackages.Add(ReferencingPackageName)
```

<a id="sym-110483"></a>

## UE::Cameras::SDeleteCameraObjectDialog::FinishScanning

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 434 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::FinishScanning()
```

Выполняет присваивание State из EState::Waiting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–437

```
436 Записывает в State значение EState::Waiting
```

<a id="sym-110484"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarPercent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 439 · function

```
TOptional<float> UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarPercent() const
```

AST · строки 439–455

```
441 Выбор ветви — switch (State)
443   Ветка EState::Waiting
444   Ветка default
445     Возвращает TOptional<float>()
446   Ветка EState::StartScanning
447     Возвращает 0.f
448   Ветка EState::ScanNextObject
449     Возвращает ((float)NextObjectToScan / (float)FMath::Max(1, ObjectsToDelete.Num())) * 0.5f
450   Ветка EState::ScanNextReferencingPackage
451     Возвращает ((float)NextPackageToScan / (float)FMath::Max(1, ReferencingPackagesToScan.Num())) * 0.5f + 0.5f
452   Ветка EState::FinishScanning
453     Возвращает 1.f
```

<a id="sym-110485"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetNoReferencesVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 457 · function

```
EVisibility UE::Cameras::SDeleteCameraObjectDialog::GetNoReferencesVisibility() const
```

AST · строки 457–460

```
459 Возвращает ReferencingPackages.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-110486"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetReferencesVisiblity

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 462 · function

```
EVisibility UE::Cameras::SDeleteCameraObjectDialog::GetReferencesVisiblity() const
```

AST · строки 462–465

```
464 Возвращает ReferencingPackages.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-110487"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 467 · function

```
EVisibility UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarVisibility() const
```

AST · строки 467–470

```
469 Возвращает State == EState::Waiting ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-110488"></a>

## UE::Cameras::SDeleteCameraObjectDialog::BuildReferencerAssetPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 472 · function

```
TSharedRef<SWidget> UE::Cameras::SDeleteCameraObjectDialog::BuildReferencerAssetPicker()
```

AST · строки 472–487

```
474 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
476 Объявляет — FAssetPickerConfig AssetPickerConfig;
477 Записывает в AssetPickerConfig.bAllowDragging значение false
478 Записывает в AssetPickerConfig.bCanShowClasses значение false
479 Записывает в AssetPickerConfig.bAllowNullSelection значение false
480 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
481 Записывает в AssetPickerConfig.bAutohideSearchBar значение true
482 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
483 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SDeleteCameraObjectDialog::OnShouldFilterReferencerAsset)
484 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SDeleteCameraObjectDialog::OnAssetsActivated)
486 Возвращает ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
```

<a id="sym-110489"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnShouldFilterReferencerAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 489 · function

```
bool UE::Cameras::SDeleteCameraObjectDialog::OnShouldFilterReferencerAsset(const FAssetData & InAssetData) const
```

AST · строки 489–496

```
491 Если (ReferencingPackages.Contains(InAssetData.PackageName))
493   Возвращает false
495 Возвращает true
```

<a id="sym-110490"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnAssetsActivated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 498 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::OnAssetsActivated(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 498–509

```
500 Если (ActivationMethod == EAssetTypeActivationMethod::DoubleClicked || ActivationMethod == EAssetTypeActivationMethod::Opened)
502   Вызывает CloseWindow()
504   Перебор — for (const FAssetData& ActivatedAsset : ActivatedAssets)
506     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ActivatedAsset.GetAsset())
```

<a id="sym-110491"></a>

## UE::Cameras::SDeleteCameraObjectDialog::IsDeleteEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 511 · function

```
bool UE::Cameras::SDeleteCameraObjectDialog::IsDeleteEnabled() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Waiting.

AST · строки 511–514

```
513 Возвращает State == EState::Waiting
```

<a id="sym-110492"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnDeleteClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 516 · function

```
FReply UE::Cameras::SDeleteCameraObjectDialog::OnDeleteClicked()
```

AST · строки 516–521

```
518 Записывает в bPerformDelete значение true
519 Вызывает CloseWindow()
520 Возвращает FReply::Handled()
```

<a id="sym-110493"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnCancelClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 523 · function

```
FReply UE::Cameras::SDeleteCameraObjectDialog::OnCancelClicked()
```

AST · строки 523–528

```
525 Записывает в bPerformDelete значение false
526 Вызывает CloseWindow()
527 Возвращает FReply::Handled()
```

<a id="sym-110494"></a>

## UE::Cameras::SDeleteCameraObjectDialog::CloseWindow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 530 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::CloseWindow()
```

AST · строки 530–536

```
532 Если (TSharedPtr<SWindow> ParentWindow = WeakParentWindow.Pin())
534   Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-110495"></a>

## UE::Cameras::SDeleteCameraObjectDialog::RenameObjectAsTrash

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 538 · function

```
void UE::Cameras::SDeleteCameraObjectDialog::RenameObjectAsTrash(FString & InOutName)
```

AST · строки 538–547

```
540 Если (!InOutName.IsEmpty())
542   Объявляет — TStringBuilder<256> StringBuilder;
543   Вызывает StringBuilder.Append(TEXT("TRASH_"))
544   Вызывает StringBuilder.Append(InOutName)
545   Записывает в InOutName значение StringBuilder.ToString()
```

<a id="sym-110496"></a>

## UE::Cameras::SDeleteCameraObjectDialog::MakeTrashName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Private/Widgets/SDeleteCameraObjectDialog.cpp, строка 549 · function

```
FString UE::Cameras::SDeleteCameraObjectDialog::MakeTrashName(const FString & InName)
```

AST · строки 549–554

```
551 Объявляет — FString Result(InName);
552 Вызывает RenameObjectAsTrash(Result)
553 Возвращает Result
```

<a id="sym-110497"></a>

## UCameraAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraAssetEditor.h, строка 22 · prototype

```
void UCameraAssetEditor::Initialize(TObjectPtr<UCameraAsset> InCameraAsset)
```

[Разбор связанной реализации](symbols-0109.md#sym-109000)

<a id="sym-110498"></a>

## UCameraAssetEditor::GetCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraAssetEditor.h, строка 24 · function

```
UCameraAsset * UCameraAssetEditor::GetCameraAsset() const
```

AST · строки 24–24

```
24 Возвращает CameraAsset
```

<a id="sym-110499"></a>

## UCameraAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraAssetEditor.h, строка 29 · prototype

```
void UCameraAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109001)

Комментарий исходника

```
UAssetEditor interface
```

<a id="sym-110500"></a>

## UCameraAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraAssetEditor.h, строка 30 · prototype

```
TSharedPtr<FBaseAssetToolkit> UCameraAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0110.md#sym-109002)

<a id="sym-110501"></a>

## UCameraRigAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigAssetEditor.h, строка 22 · prototype

```
void UCameraRigAssetEditor::Initialize(TObjectPtr<UCameraRigAsset> InCameraRigAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109003)

<a id="sym-110502"></a>

## UCameraRigAssetEditor::GetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigAssetEditor.h, строка 24 · function

```
UCameraRigAsset * UCameraRigAssetEditor::GetCameraRigAsset() const
```

AST · строки 24–24

```
24 Возвращает CameraRigAsset
```

<a id="sym-110503"></a>

## UCameraRigAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigAssetEditor.h, строка 29 · prototype

```
void UCameraRigAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109004)

Комментарий исходника

```
UAssetEditor interface
```

<a id="sym-110504"></a>

## UCameraRigAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigAssetEditor.h, строка 30 · prototype

```
TSharedPtr<FBaseAssetToolkit> UCameraRigAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0110.md#sym-109005)

<a id="sym-110505"></a>

## UCameraRigProxyAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigProxyAssetEditor.h, строка 22 · prototype

```
void UCameraRigProxyAssetEditor::Initialize(TObjectPtr<UCameraRigProxyAsset> InCameraRigProxyAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109006)

<a id="sym-110506"></a>

## UCameraRigProxyAssetEditor::GetCameraRigProxyAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigProxyAssetEditor.h, строка 24 · function

```
UCameraRigProxyAsset * UCameraRigProxyAssetEditor::GetCameraRigProxyAsset() const
```

AST · строки 24–24

```
24 Возвращает CameraRigProxyAsset
```

<a id="sym-110507"></a>

## UCameraRigProxyAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigProxyAssetEditor.h, строка 29 · prototype

```
void UCameraRigProxyAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109007)

Комментарий исходника

```
UAssetEditor interface
```

<a id="sym-110508"></a>

## UCameraRigProxyAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigProxyAssetEditor.h, строка 30 · prototype

```
TSharedPtr<FBaseAssetToolkit> UCameraRigProxyAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0110.md#sym-109008)

<a id="sym-110509"></a>

## UCameraRigTransitionEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigTransitionEditor.h, строка 21 · prototype

```
void UCameraRigTransitionEditor::Initialize(TObjectPtr<UObject> InTransitionOwner)
```

[Разбор связанной реализации](symbols-0110.md#sym-109009)

<a id="sym-110510"></a>

## UCameraRigTransitionEditor::GetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigTransitionEditor.h, строка 23 · function

```
UObject * UCameraRigTransitionEditor::GetTransitionOwner() const
```

AST · строки 23–23

```
23 Возвращает TransitionOwner
```

<a id="sym-110511"></a>

## UCameraRigTransitionEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigTransitionEditor.h, строка 28 · prototype

```
void UCameraRigTransitionEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109010)

Комментарий исходника

```
UAssetEditor interface
```

<a id="sym-110512"></a>

## UCameraRigTransitionEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraRigTransitionEditor.h, строка 29 · prototype

```
TSharedPtr<FBaseAssetToolkit> UCameraRigTransitionEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0110.md#sym-109011)

<a id="sym-110513"></a>

## UCameraShakeAssetEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraShakeAssetEditor.h, строка 22 · prototype

```
void UCameraShakeAssetEditor::Initialize(TObjectPtr<UCameraShakeAsset> InCameraShakeAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109012)

<a id="sym-110514"></a>

## UCameraShakeAssetEditor::GetCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraShakeAssetEditor.h, строка 24 · function

```
UCameraShakeAsset * UCameraShakeAssetEditor::GetCameraShakeAsset() const
```

AST · строки 24–24

```
24 Возвращает CameraShakeAsset
```

<a id="sym-110515"></a>

## UCameraShakeAssetEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraShakeAssetEditor.h, строка 29 · prototype

```
void UCameraShakeAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109013)

Комментарий исходника

```
UAssetEditor interface
```

<a id="sym-110516"></a>

## UCameraShakeAssetEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraShakeAssetEditor.h, строка 30 · prototype

```
TSharedPtr<FBaseAssetToolkit> UCameraShakeAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0110.md#sym-109014)

<a id="sym-110517"></a>

## UCameraVariableCollectionEditor::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraVariableCollectionEditor.h, строка 22 · prototype

```
void UCameraVariableCollectionEditor::Initialize(TObjectPtr<UCameraVariableCollection> InVariableCollection)
```

[Разбор связанной реализации](symbols-0110.md#sym-109015)

<a id="sym-110518"></a>

## UCameraVariableCollectionEditor::GetVariableCollection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraVariableCollectionEditor.h, строка 24 · function

```
UCameraVariableCollection * UCameraVariableCollectionEditor::GetVariableCollection() const
```

AST · строки 24–24

```
24 Возвращает VariableCollection
```

<a id="sym-110519"></a>

## UCameraVariableCollectionEditor::GetObjectsToEdit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraVariableCollectionEditor.h, строка 29 · prototype

```
void UCameraVariableCollectionEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109016)

Комментарий исходника

```
UAssetEditor interface
```

<a id="sym-110520"></a>

## UCameraVariableCollectionEditor::CreateToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/AssetTools/CameraVariableCollectionEditor.h, строка 30 · prototype

```
TSharedPtr<FBaseAssetToolkit> UCameraVariableCollectionEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0110.md#sym-109017)

<a id="sym-110521"></a>

## UE::Cameras::FCameraAssetEditorCommands::FCameraAssetEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraAssetEditorCommands.h, строка 19 · prototype

```
UE::Cameras::FCameraAssetEditorCommands::FCameraAssetEditorCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109018)

<a id="sym-110522"></a>

## UE::Cameras::FCameraAssetEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraAssetEditorCommands.h, строка 21 · prototype

```
void UE::Cameras::FCameraAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109019)

<a id="sym-110523"></a>

## UE::Cameras::FCameraRigAssetEditorCommands::FCameraRigAssetEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraRigAssetEditorCommands.h, строка 19 · prototype

```
UE::Cameras::FCameraRigAssetEditorCommands::FCameraRigAssetEditorCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109020)

<a id="sym-110524"></a>

## UE::Cameras::FCameraRigAssetEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraRigAssetEditorCommands.h, строка 21 · prototype

```
void UE::Cameras::FCameraRigAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109021)

<a id="sym-110525"></a>

## UE::Cameras::FCameraRigTransitionEditorCommands::FCameraRigTransitionEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraRigTransitionEditorCommands.h, строка 19 · prototype

```
UE::Cameras::FCameraRigTransitionEditorCommands::FCameraRigTransitionEditorCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109022)

<a id="sym-110526"></a>

## UE::Cameras::FCameraRigTransitionEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraRigTransitionEditorCommands.h, строка 21 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109023)

<a id="sym-110527"></a>

## UE::Cameras::FCameraShakeAssetEditorCommands::FCameraShakeAssetEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraShakeAssetEditorCommands.h, строка 19 · prototype

```
UE::Cameras::FCameraShakeAssetEditorCommands::FCameraShakeAssetEditorCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109024)

<a id="sym-110528"></a>

## UE::Cameras::FCameraShakeAssetEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraShakeAssetEditorCommands.h, строка 21 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109025)

<a id="sym-110529"></a>

## UE::Cameras::FCameraVariableCollectionEditorCommands::FCameraVariableCollectionEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraVariableCollectionEditorCommands.h, строка 19 · prototype

```
UE::Cameras::FCameraVariableCollectionEditorCommands::FCameraVariableCollectionEditorCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109026)

<a id="sym-110530"></a>

## UE::Cameras::FCameraVariableCollectionEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/CameraVariableCollectionEditorCommands.h, строка 21 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109027)

<a id="sym-110531"></a>

## UE::Cameras::FGameplayCamerasDebuggerCommands::FGameplayCamerasDebuggerCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/GameplayCamerasDebuggerCommands.h, строка 19 · prototype

```
UE::Cameras::FGameplayCamerasDebuggerCommands::FGameplayCamerasDebuggerCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109028)

<a id="sym-110532"></a>

## UE::Cameras::FGameplayCamerasDebuggerCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/GameplayCamerasDebuggerCommands.h, строка 21 · prototype

```
void UE::Cameras::FGameplayCamerasDebuggerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109029)

<a id="sym-110533"></a>

## UE::Cameras::FObjectTreeGraphEditorCommands::FObjectTreeGraphEditorCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/ObjectTreeGraphEditorCommands.h, строка 19 · prototype

```
UE::Cameras::FObjectTreeGraphEditorCommands::FObjectTreeGraphEditorCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109030)

<a id="sym-110534"></a>

## UE::Cameras::FObjectTreeGraphEditorCommands::RegisterCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Commands/ObjectTreeGraphEditorCommands.h, строка 21 · prototype

```
void UE::Cameras::FObjectTreeGraphEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109031)

<a id="sym-110535"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraAssetReferenceDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Cameras::FCameraAssetReferenceDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0110.md#sym-109076)

<a id="sym-110536"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::~FCameraAssetReferenceDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraAssetReferenceDetailsCustomization.h, строка 22 · prototype

```
UE::Cameras::FCameraAssetReferenceDetailsCustomization::~FCameraAssetReferenceDetailsCustomization()
```

[Разбор связанной реализации](symbols-0110.md#sym-109077)

<a id="sym-110537"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraAssetReferenceDetailsCustomization.h, строка 25 · prototype

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109078)

Комментарий исходника

```
IPropertyTypeCustomization interface.
```

<a id="sym-110538"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraAssetReferenceDetailsCustomization.h, строка 26 · prototype

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109079)

<a id="sym-110539"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::OnCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraAssetReferenceDetailsCustomization.h, строка 30 · prototype

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::OnCameraAssetBuilt(const UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0110.md#sym-109080)

<a id="sym-110540"></a>

## UE::Cameras::FCameraAssetReferenceDetailsCustomization::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraAssetReferenceDetailsCustomization.h, строка 31 · prototype

```
void UE::Cameras::FCameraAssetReferenceDetailsCustomization::RebuildParametersIfNeeded()
```

[Разбор связанной реализации](symbols-0110.md#sym-109081)

<a id="sym-110541"></a>

## UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterDetailsCustomization.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0110.md#sym-109082)

<a id="sym-110542"></a>

## UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::CustomizeDetails

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterDetailsCustomization.h, строка 27 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0110.md#sym-109083)

Комментарий исходника

```
IDetailCustomization interface.
```

<a id="sym-110543"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::TCameraObjectInterfaceParameterOverrideDataDetails

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 22 · function

```
UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::TCameraObjectInterfaceParameterOverrideDataDetails(TSharedPtr<IPropertyHandle> InStructPropertyHandle,TSharedPtr<IPropertyHandle> InParametersPropertyHandle,TSharedPtr<IPropertyUtilities> & InPropertyUtilities)
```

AST · строки 22–29

```
26 Инициализирует — : FPropertyBagInstanceDataDetails(InParametersPropertyHandle, InPropertyUtilities, true) , StructPropertyHandle(InStructPropertyHandle)
28 Пустое тело функции.
```

<a id="sym-110544"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::FOverrideProvider::FOverrideProvider

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 35 · function

```
UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::FOverrideProvider::FOverrideProvider(AssetReferenceStruct & InAssetReference)
```

AST · строки 35–38

```
36 Инициализирует — : AssetReference(InAssetReference)
37 Пустое тело функции.
```

<a id="sym-110545"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::FOverrideProvider::IsPropertyOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 40 · function

```
bool UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::FOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат AssetReference.IsParameterOverridden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает AssetReference.IsParameterOverridden(PropertyID)
```

<a id="sym-110546"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::FOverrideProvider::SetPropertyOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 45 · function

```
void UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::FOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Передаёт управление AssetReference.SetParameterOverridden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает AssetReference.SetParameterOverridden(PropertyID, bIsOverridden)
```

<a id="sym-110547"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::HasPropertyOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 54 · function

```
bool UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::HasPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-110548"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::PreChangeOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 59 · function

```
void UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::PreChangeOverrides()
```

Передаёт управление StructPropertyHandle->NotifyPreChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает StructPropertyHandle->NotifyPreChange()
```

<a id="sym-110549"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::PostChangeOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 64 · function

```
void UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::PostChangeOverrides()
```

AST · строки 64–68

```
66 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
67 Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-110550"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::EnumeratePropertyBags

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 70 · function

```
void UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 70–89

```
72 Вызывает StructPropertyHandle->EnumerateRawData([Func](void* RawData, const int32 DataIndex, const int32 NumDatas) { if (AssetReferenceStruct* AssetReference = static_cast<AssetReferenceStruct*>(RawData)) { if (const UBaseCameraObject* CameraObject = AssetReference->GetCameraObject()) { const FInstancedPropertyBag& DefaultParameters = CameraObject->GetDefaultParameters(); FInstancedPropertyBag& Parameters = AssetReference->GetParameters(); FOverrideProvider OverrideProvider(*AssetReference); if (!Func(DefaultParameters, Parameters, OverrideProvider)) { return false; } } } return true; })
```

<a id="sym-110551"></a>

## UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::EnumeratePropertyBags::__anon23cce78f0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraObjectInterfaceParameterOverrideDataDetails.h, строка 73 · function

```
UE::Cameras::TCameraObjectInterfaceParameterOverrideDataDetails::EnumeratePropertyBags::__anon23cce78f0102(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 73–88

```
72 Захват лямбды — [Func]
74 Если (AssetReferenceStruct* AssetReference = static_cast<AssetReferenceStruct*>(RawData))
76   Если (const UBaseCameraObject* CameraObject = AssetReference->GetCameraObject())
78     Объявляет — const FInstancedPropertyBag& DefaultParameters = CameraObject->GetDefaultParameters();
79     Объявляет — FInstancedPropertyBag& Parameters = AssetReference->GetParameters();
80     Объявляет — FOverrideProvider OverrideProvider(*AssetReference);
81     Если (!Func(DefaultParameters, Parameters, OverrideProvider))
83       Возвращает false
87 Возвращает true
```

<a id="sym-110552"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 31 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::Register(FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0110.md#sym-109086)

Комментарий исходника

```
Registers details customizations for all camera parameter types.
```

<a id="sym-110553"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::Unregister

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 33 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::Unregister(FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0110.md#sym-109087)

Комментарий исходника

```
Unregisters details customizations for all camera parameter types.
```

<a id="sym-110554"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 38 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109088)

Комментарий исходника

```
IPropertyTypeCustomization interface.
```

<a id="sym-110555"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 39 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109089)

<a id="sym-110556"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 42 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109090)

Комментарий исходника

```
FTickableEditorObject interface.
```

<a id="sym-110557"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetTickableTickType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 43 · function

```
ETickableTickType UE::Cameras::FCameraParameterDetailsCustomization::GetTickableTickType() const
```

AST · строки 43–43

```
43 Возвращает ETickableTickType::Always
```

<a id="sym-110558"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetStatId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 44 · function

```
TStatId UE::Cameras::FCameraParameterDetailsCustomization::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCameraParameterDetailsCustomization, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCameraParameterDetailsCustomization, STATGROUP_Tickables)
```

<a id="sym-110559"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::HasOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 48 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::HasOverride(void * InRawData)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-110560"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::HasNonUserOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 49 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::HasNonUserOverride(void * InRawData)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-110561"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::SetParameterVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 50 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::SetParameterVariable(void * InRawData,UCameraVariableAsset * InVariable)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-110562"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::UpdateVariableInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 73 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::UpdateVariableInfo()
```

[Разбор связанной реализации](symbols-0110.md#sym-109091)

<a id="sym-110563"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::BuildCameraVariableBrowser

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 75 · prototype

```
TSharedRef<SWidget> UE::Cameras::FCameraParameterDetailsCustomization::BuildCameraVariableBrowser()
```

[Разбор связанной реализации](symbols-0110.md#sym-109093)

<a id="sym-110564"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::IsValueEditorEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 77 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::IsValueEditorEnabled() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109094)

<a id="sym-110565"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::IsCameraVariableBrowserEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 78 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::IsCameraVariableBrowserEnabled() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109095)

<a id="sym-110566"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetCameraVariableBrowserToolTip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 79 · prototype

```
FText UE::Cameras::FCameraParameterDetailsCustomization::GetCameraVariableBrowserToolTip() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109096)

<a id="sym-110567"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 81 · prototype

```
FText UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109097)

<a id="sym-110568"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 82 · prototype

```
EVisibility UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextVisibility() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109098)

<a id="sym-110569"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextMaxWidth

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 83 · prototype

```
FOptionalSize UE::Cameras::FCameraParameterDetailsCustomization::GetVariableInfoTextMaxWidth() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109099)

<a id="sym-110570"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 85 · prototype

```
FText UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109100)

<a id="sym-110571"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 86 · prototype

```
EVisibility UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextVisibility() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109101)

<a id="sym-110572"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextMaxWidth

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 87 · prototype

```
FOptionalSize UE::Cameras::FCameraParameterDetailsCustomization::GetVariableErrorTextMaxWidth() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109102)

<a id="sym-110573"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CanGoToVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 89 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::CanGoToVariable() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109103)

<a id="sym-110574"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnGoToVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 90 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnGoToVariable()
```

[Разбор связанной реализации](symbols-0110.md#sym-109104)

<a id="sym-110575"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::CanClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 92 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::CanClearVariable() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109105)

<a id="sym-110576"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 93 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnClearVariable()
```

[Разбор связанной реализации](symbols-0110.md#sym-109106)

<a id="sym-110577"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnSetVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 95 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnSetVariable(UCameraVariableAsset * InVariable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109107)

<a id="sym-110578"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::IsResetToDefaultVisible

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 97 · prototype

```
bool UE::Cameras::FCameraParameterDetailsCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109108)

<a id="sym-110579"></a>

## UE::Cameras::FCameraParameterDetailsCustomization::OnResetToDefault

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraParameterDetailsCustomizations.h, строка 98 · prototype

```
void UE::Cameras::FCameraParameterDetailsCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0110.md#sym-109109)

<a id="sym-110580"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraRigAssetReferenceDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0110.md#sym-109110)

<a id="sym-110581"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::~FCameraRigAssetReferenceDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraRigAssetReferenceDetailsCustomization.h, строка 22 · prototype

```
UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::~FCameraRigAssetReferenceDetailsCustomization()
```

[Разбор связанной реализации](symbols-0110.md#sym-109111)

<a id="sym-110582"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraRigAssetReferenceDetailsCustomization.h, строка 25 · prototype

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109112)

Комментарий исходника

```
IPropertyTypeCustomization interface.
```

<a id="sym-110583"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraRigAssetReferenceDetailsCustomization.h, строка 26 · prototype

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109113)

<a id="sym-110584"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraRigAssetReferenceDetailsCustomization.h, строка 30 · prototype

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::OnCameraRigAssetBuilt(const UCameraRigAsset * CameraRig)
```

[Разбор связанной реализации](symbols-0110.md#sym-109114)

<a id="sym-110585"></a>

## UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraRigAssetReferenceDetailsCustomization.h, строка 31 · prototype

```
void UE::Cameras::FCameraRigAssetReferenceDetailsCustomization::RebuildParametersIfNeeded()
```

[Разбор связанной реализации](symbols-0110.md#sym-109115)

<a id="sym-110586"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraShakeAssetReferenceDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0110.md#sym-109116)

<a id="sym-110587"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::~FCameraShakeAssetReferenceDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraShakeAssetReferenceDetailsCustomization.h, строка 22 · prototype

```
UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::~FCameraShakeAssetReferenceDetailsCustomization()
```

[Разбор связанной реализации](symbols-0110.md#sym-109117)

<a id="sym-110588"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraShakeAssetReferenceDetailsCustomization.h, строка 25 · prototype

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109118)

Комментарий исходника

```
IPropertyTypeCustomization interface.
```

<a id="sym-110589"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraShakeAssetReferenceDetailsCustomization.h, строка 26 · prototype

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109119)

<a id="sym-110590"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::OnCameraShakeAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraShakeAssetReferenceDetailsCustomization.h, строка 30 · prototype

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::OnCameraShakeAssetBuilt(const UCameraShakeAsset * CameraShake)
```

[Разбор связанной реализации](symbols-0110.md#sym-109120)

<a id="sym-110591"></a>

## UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraShakeAssetReferenceDetailsCustomization.h, строка 31 · prototype

```
void UE::Cameras::FCameraShakeAssetReferenceDetailsCustomization::RebuildParametersIfNeeded()
```

[Разбор связанной реализации](symbols-0110.md#sym-109121)

<a id="sym-110592"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 24 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::Register(FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0110.md#sym-109122)

Комментарий исходника

```
Registers details customizations for all camera variable reference types.
```

<a id="sym-110593"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::Unregister

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 26 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::Unregister(FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0110.md#sym-109123)

Комментарий исходника

```
Unregisters details customizations for all camera variable reference types.
```

<a id="sym-110594"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 31 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109124)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-110595"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 32 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109125)

<a id="sym-110596"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::HasNonUserOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 36 · prototype

```
bool UE::Cameras::FCameraVariableReferenceDetailsCustomization::HasNonUserOverride(void * InRawData) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-110597"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::SetReferenceVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 37 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::SetReferenceVariable(void * InRawData,UCameraVariableAsset * InVariable)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-110598"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::BuildCameraVariableBrowser

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Cameras::FCameraVariableReferenceDetailsCustomization::BuildCameraVariableBrowser()
```

[Разбор связанной реализации](symbols-0110.md#sym-109126)

<a id="sym-110599"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::IsCameraVariableBrowserEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 43 · prototype

```
bool UE::Cameras::FCameraVariableReferenceDetailsCustomization::IsCameraVariableBrowserEnabled() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109127)

<a id="sym-110600"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::GetVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 45 · prototype

```
FText UE::Cameras::FCameraVariableReferenceDetailsCustomization::GetVariableName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109128)

<a id="sym-110601"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::CanClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 47 · prototype

```
bool UE::Cameras::FCameraVariableReferenceDetailsCustomization::CanClearVariable() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109129)

<a id="sym-110602"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnClearVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 48 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnClearVariable()
```

[Разбор связанной реализации](symbols-0110.md#sym-109130)

<a id="sym-110603"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnSetVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 50 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnSetVariable(UCameraVariableAsset * InVariable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109131)

<a id="sym-110604"></a>

## UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnResetToDefault

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/CameraVariableReferenceDetailsCustomizations.h, строка 51 · prototype

```
void UE::Cameras::FCameraVariableReferenceDetailsCustomization::OnResetToDefault()
```

[Разбор связанной реализации](symbols-0110.md#sym-109132)

<a id="sym-110605"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakeInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0110.md#sym-109133)

<a id="sym-110606"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::CustomizeDetails

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 28 · prototype

```
void UE::Cameras::FFilmbackCameraNodeDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0110.md#sym-109134)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-110607"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::BuildPresetComboList

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 32 · prototype

```
void UE::Cameras::FFilmbackCameraNodeDetailsCustomization::BuildPresetComboList()
```

[Разбор связанной реализации](symbols-0110.md#sym-109135)

<a id="sym-110608"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::IsPresetEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 34 · prototype

```
bool UE::Cameras::FFilmbackCameraNodeDetailsCustomization::IsPresetEnabled() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109136)

<a id="sym-110609"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakePresetComboWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::Cameras::FFilmbackCameraNodeDetailsCustomization::MakePresetComboWidget(TSharedPtr<FText> InItem)
```

[Разбор связанной реализации](symbols-0110.md#sym-109137)

<a id="sym-110610"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::OnPresetChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 36 · prototype

```
void UE::Cameras::FFilmbackCameraNodeDetailsCustomization::OnPresetChanged(TSharedPtr<FText> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0110.md#sym-109138)

<a id="sym-110611"></a>

## UE::Cameras::FFilmbackCameraNodeDetailsCustomization::GetPresetComboBoxContent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/FilmbackCameraNodeDetailsCustomization.h, строка 38 · prototype

```
FText UE::Cameras::FFilmbackCameraNodeDetailsCustomization::GetPresetComboBoxContent() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109139)

<a id="sym-110612"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 20 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInvokeCurveEditor,UObject *,FName)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInvokeCurveEditor,UObject *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-110613"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 26 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::Register(FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0110.md#sym-109181)

<a id="sym-110614"></a>

## UE::Cameras::FRichCurveDetailsCustomization::Unregister

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 27 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::Unregister(FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0110.md#sym-109185)

<a id="sym-110615"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnInvokeCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 29 · function

```
FOnInvokeCurveEditor & UE::Cameras::FRichCurveDetailsCustomization::OnInvokeCurveEditor()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnInvokeCurveEditorDelegate
```

<a id="sym-110616"></a>

## UE::Cameras::FRichCurveDetailsCustomization::~FRichCurveDetailsCustomization

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 37 · prototype

```
UE::Cameras::FRichCurveDetailsCustomization::~FRichCurveDetailsCustomization()
```

[Разбор связанной реализации](symbols-0110.md#sym-109186)

<a id="sym-110617"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CustomizeHeader

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 40 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109187)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-110618"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CustomizeChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 41 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0110.md#sym-109188)

<a id="sym-110619"></a>

## UE::Cameras::FRichCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 45 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-110620"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnPropertyValueChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 54 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::OnPropertyValueChanged()
```

[Разбор связанной реализации](symbols-0110.md#sym-109189)

<a id="sym-110621"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnObjectPropertyChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 55 · prototype

```
void UE::Cameras::FRichCurveDetailsCustomization::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109190)

<a id="sym-110622"></a>

## UE::Cameras::FRichCurveDetailsCustomization::OnFocusInCurvesTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 57 · prototype

```
FReply UE::Cameras::FRichCurveDetailsCustomization::OnFocusInCurvesTab()
```

[Разбор связанной реализации](symbols-0110.md#sym-109191)

<a id="sym-110623"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 59 · prototype

```
TSharedRef<FCurveEditor> UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109192)

<a id="sym-110624"></a>

## UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditorPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 60 · prototype

```
TSharedRef<SWidget> UE::Cameras::FRichCurveDetailsCustomization::CreateCurveEditorPanel(TSharedRef<FCurveEditor> CurveEditor)
```

[Разбор связанной реализации](symbols-0110.md#sym-109193)

<a id="sym-110625"></a>

## UE::Cameras::FRichSingleCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 72 · prototype

```
void UE::Cameras::FRichSingleCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

[Разбор связанной реализации](symbols-0110.md#sym-109194)

<a id="sym-110626"></a>

## UE::Cameras::FRichRotatorCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 83 · prototype

```
void UE::Cameras::FRichRotatorCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

[Разбор связанной реализации](symbols-0110.md#sym-109195)

<a id="sym-110627"></a>

## UE::Cameras::FRichVectorCurveDetailsCustomization::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Customizations/RichCurveDetailsCustomizations.h, строка 94 · prototype

```
void UE::Cameras::FRichVectorCurveDetailsCustomization::AddCurves(TSharedRef<IPropertyHandle> PropertyHandle,TSharedRef<SRichCurveViewport> InRichCurveViewport,const FText & PropertyDisplayName,UObject * OuterObject,void * RawData)
```

[Разбор связанной реализации](symbols-0110.md#sym-109196)

<a id="sym-110628"></a>

## FCameraNodeGraphInterfaceParameterDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphDragDropOp.h, строка 15 · prototype

```
FCameraNodeGraphInterfaceParameterDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCameraNodeGraphInterfaceParameterDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-110629"></a>

## FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphDragDropOp.h, строка 19 · prototype

```
FReply FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDragOver(TSharedPtr<SGraphEditor> GraphEditor)
```

[Разбор связанной реализации](symbols-0110.md#sym-109317)

<a id="sym-110630"></a>

## FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphDragDropOp.h, строка 20 · prototype

```
FReply FCameraNodeGraphInterfaceParameterDragDropOp::ExecuteDrop(TSharedPtr<SGraphEditor> GraphEditor,const FSlateCompatVector2f & NewLocation)
```

[Разбор связанной реализации](symbols-0110.md#sym-109318)

<a id="sym-110631"></a>

## UCameraNodeGraphNode::UCameraNodeGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphNode.h, строка 23 · prototype

```
UCameraNodeGraphNode::UCameraNodeGraphNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109319)

Комментарий исходника

```
Creates a new graph node.
```

<a id="sym-110632"></a>

## UCameraNodeGraphNode::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphNode.h, строка 25 · prototype

```
void UCameraNodeGraphNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0110.md#sym-109321)

<a id="sym-110633"></a>

## UCameraNodeGraphNode::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphNode.h, строка 30 · prototype

```
void UCameraNodeGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0110.md#sym-109323)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-110634"></a>

## UCameraNodeGraphNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphNode.h, строка 31 · prototype

```
TSharedPtr<SGraphNode> UCameraNodeGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0110.md#sym-109324)

<a id="sym-110635"></a>

## UCameraNodeGraphNode::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphNode.h, строка 34 · prototype

```
void UCameraNodeGraphNode::OnInitialize()
```

[Разбор связанной реализации](symbols-0110.md#sym-109320)

Комментарий исходника

```
UObjectTreeGraphNode interface.
```

<a id="sym-110636"></a>

## UCameraNodeGraphNode::OnCustomCameraNodeParametersChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraNodeGraphNode.h, строка 38 · prototype

```
void UCameraNodeGraphNode::OnCustomCameraNodeParametersChanged(const UCameraNode * CameraNode)
```

[Разбор связанной реализации](symbols-0110.md#sym-109322)

<a id="sym-110637"></a>

## UCameraObjectGraphSchemaBase::UCameraObjectGraphSchemaBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 31 · prototype

```
UCameraObjectGraphSchemaBase::UCameraObjectGraphSchemaBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109331)

<a id="sym-110638"></a>

## UCameraObjectGraphSchemaBase::BuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 34 · prototype

```
FObjectTreeGraphConfig UCameraObjectGraphSchemaBase::BuildGraphConfig() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109332)

Комментарий исходника

```
Builds the config for a graph managed by this schema.
```

<a id="sym-110639"></a>

## UCameraObjectGraphSchemaBase::GetGraphContextActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 39 · prototype

```
void UCameraObjectGraphSchemaBase::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109337)

Комментарий исходника

```
UEdGraphSchema interface.
```

<a id="sym-110640"></a>

## UCameraObjectGraphSchemaBase::CanCreateConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 40 · prototype

```
const FPinConnectionResponse UCameraObjectGraphSchemaBase::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109338)

<a id="sym-110641"></a>

## UCameraObjectGraphSchemaBase::OnBreakCustomPinLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 41 · prototype

```
bool UCameraObjectGraphSchemaBase::OnBreakCustomPinLinks(UEdGraphPin & TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109340)

<a id="sym-110642"></a>

## UCameraObjectGraphSchemaBase::OnBreakSingleCustomPinLink

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 42 · prototype

```
bool UCameraObjectGraphSchemaBase::OnBreakSingleCustomPinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109341)

<a id="sym-110643"></a>

## UCameraObjectGraphSchemaBase::GetPinTypeColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 43 · prototype

```
FLinearColor UCameraObjectGraphSchemaBase::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109342)

<a id="sym-110644"></a>

## UCameraObjectGraphSchemaBase::OnCreateAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 46 · prototype

```
void UCameraObjectGraphSchemaBase::OnCreateAllNodes(UObjectTreeGraph * InGraph,const FCreatedNodes & InCreatedNodes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109333)

Комментарий исходника

```
UObjectTreeGraphSchema interface.
```

<a id="sym-110645"></a>

## UCameraObjectGraphSchemaBase::OnTryCreateCustomConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 47 · prototype

```
bool UCameraObjectGraphSchemaBase::OnTryCreateCustomConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109339)

<a id="sym-110646"></a>

## UCameraObjectGraphSchemaBase::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 52 · function

```
void UCameraObjectGraphSchemaBase::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-110647"></a>

## UCameraObjectGraphSchemaBase::CreateValueFlowConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 56 · prototype

```
void UCameraObjectGraphSchemaBase::CreateValueFlowConnections(UObjectTreeGraph * InGraph,const FCreatedNodes & InCreatedNodes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109334)

<a id="sym-110648"></a>

## UCameraObjectGraphSchemaBase::FindPinByType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 57 · prototype

```
UEdGraphPin * UCameraObjectGraphSchemaBase::FindPinByType(UEdGraphNode * InNode,const FName & InPinCategory) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109335)

<a id="sym-110649"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 78 · prototype

```
FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109343)

<a id="sym-110650"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 79 · prototype

```
FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::FCameraObjectGraphSchemaAction_NewInterfaceParameterNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping=0,FText InKeywords=FText ())
```

[Разбор связанной реализации](symbols-0110.md#sym-109344)

<a id="sym-110651"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::StaticGetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 84 · function

```
FName FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::StaticGetTypeId()
```

AST · строки 84–84

```
84 Объявляет — static FName Type("FCameraObjectGraphSchemaAction_NewInterfaceParameterNode");
84 Возвращает Type
```

<a id="sym-110652"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::GetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 85 · function

```
FName FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает StaticGetTypeId()
```

<a id="sym-110653"></a>

## FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 86 · prototype

```
UEdGraphNode * FCameraObjectGraphSchemaAction_NewInterfaceParameterNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,FPerformGraphActionLocation Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0110.md#sym-109345)

<a id="sym-110654"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 105 · prototype

```
FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109346)

<a id="sym-110655"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 106 · prototype

```
FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping=0,FText InKeywords=FText ())
```

[Разбор связанной реализации](symbols-0110.md#sym-109347)

<a id="sym-110656"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::StaticGetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 111 · function

```
FName FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::StaticGetTypeId()
```

AST · строки 111–111

```
111 Объявляет — static FName Type("FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode");
111 Возвращает Type
```

<a id="sym-110657"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::GetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 112 · function

```
FName FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает StaticGetTypeId()
```

<a id="sym-110658"></a>

## FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectGraphSchemaBase.h, строка 113 · prototype

```
UEdGraphNode * FCameraObjectGraphSchemaAction_AddInterfaceParameterGetterNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,FPerformGraphActionLocation Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0110.md#sym-109348)

<a id="sym-110659"></a>

## UCameraObjectInterfaceParameterGraphNode::UCameraObjectInterfaceParameterGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectInterfaceParameterGraphNode.h, строка 22 · prototype

```
UCameraObjectInterfaceParameterGraphNode::UCameraObjectInterfaceParameterGraphNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109349)

Комментарий исходника

```
Creates a new graph node.
```

<a id="sym-110660"></a>

## UCameraObjectInterfaceParameterGraphNode::GetInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectInterfaceParameterGraphNode.h, строка 25 · prototype

```
UCameraObjectInterfaceParameterBase * UCameraObjectInterfaceParameterGraphNode::GetInterfaceParameter() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109350)

Комментарий исходника

```
Finds the camera interface parameter.
```

<a id="sym-110661"></a>

## UCameraObjectInterfaceParameterGraphNode::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectInterfaceParameterGraphNode.h, строка 30 · prototype

```
FText UCameraObjectInterfaceParameterGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109351)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-110662"></a>

## UCameraObjectInterfaceParameterGraphNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraObjectInterfaceParameterGraphNode.h, строка 31 · prototype

```
TSharedPtr<SGraphNode> UCameraObjectInterfaceParameterGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0110.md#sym-109352)

<a id="sym-110663"></a>

## UCameraRigCameraNodeGraphSchema::UCameraRigCameraNodeGraphSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigCameraNodeGraphSchema.h, строка 19 · prototype

```
UCameraRigCameraNodeGraphSchema::UCameraRigCameraNodeGraphSchema(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109353)

<a id="sym-110664"></a>

## UCameraRigCameraNodeGraphSchema::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigCameraNodeGraphSchema.h, строка 24 · prototype

```
void UCameraRigCameraNodeGraphSchema::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109356)

Комментарий исходника

```
UObjectTreeGraphSchema interface.
```

<a id="sym-110665"></a>

## UCameraRigCameraNodeGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigCameraNodeGraphSchema.h, строка 27 · prototype

```
void UCameraRigCameraNodeGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109354)

Комментарий исходника

```
UCameraObjectGraphSchemaBase interface.
```

<a id="sym-110666"></a>

## UE::Cameras::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigPickerConfig.h, строка 16 · prototype

```
UE::Cameras::DECLARE_DELEGATE_OneParam(FOnCameraRigSelected,UCameraRigAsset *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCameraRigSelected,UCameraRigAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-110667"></a>

## UCameraRigTransitionGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigTransitionGraphSchema.h, строка 20 · prototype

```
void UCameraRigTransitionGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109357)

Комментарий исходника

```
UCameraRigTransitionGraphSchemaBase interface.
```

<a id="sym-110668"></a>

## UCameraRigTransitionGraphSchemaBase::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigTransitionGraphSchemaBase.h, строка 22 · prototype

```
void UCameraRigTransitionGraphSchemaBase::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109362)

Комментарий исходника

```
UObjectTreeGraphSchema interface.
```

<a id="sym-110669"></a>

## UCameraRigTransitionGraphSchemaBase::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraRigTransitionGraphSchemaBase.h, строка 25 · prototype

```
void UCameraRigTransitionGraphSchemaBase::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109361)

Комментарий исходника

```
UCameraObjectGraphSchemaBase interface.
```

<a id="sym-110670"></a>

## UCameraShakeCameraNodeGraphSchema::UCameraShakeCameraNodeGraphSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraShakeCameraNodeGraphSchema.h, строка 19 · prototype

```
UCameraShakeCameraNodeGraphSchema::UCameraShakeCameraNodeGraphSchema(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109363)

<a id="sym-110671"></a>

## UCameraShakeCameraNodeGraphSchema::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraShakeCameraNodeGraphSchema.h, строка 24 · prototype

```
void UCameraShakeCameraNodeGraphSchema::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109364)

Комментарий исходника

```
UObjectTreeGraphSchema interface.
```

<a id="sym-110672"></a>

## UCameraShakeCameraNodeGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraShakeCameraNodeGraphSchema.h, строка 27 · prototype

```
void UCameraShakeCameraNodeGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109365)

Комментарий исходника

```
UCameraObjectGraphSchemaBase interface.
```

<a id="sym-110673"></a>

## UCameraSharedTransitionGraphSchema::OnBuildGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraSharedTransitionGraphSchema.h, строка 20 · prototype

```
void UCameraSharedTransitionGraphSchema::OnBuildGraphConfig(FObjectTreeGraphConfig & InOutGraphConfig) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109366)

Комментарий исходника

```
UCameraRigTransitionGraphSchemaBase interface.
```

<a id="sym-110674"></a>

## UE::Cameras::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/CameraVariablePickerConfig.h, строка 14 · prototype

```
UE::Cameras::DECLARE_DELEGATE_OneParam(FOnCameraVariableSelected,UCameraVariableAsset *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCameraVariableSelected,UCameraVariableAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-110675"></a>

## UE::Cameras::FGameplayCamerasGraphPanelPinFactory::CreatePin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/GameplayCamerasGraphPanelPinFactory.h, строка 21 · prototype

```
TSharedPtr<SGraphPin> UE::Cameras::FGameplayCamerasGraphPanelPinFactory::CreatePin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109367)

Комментарий исходника

```
FGraphPanelPinFactory interface.
```

<a id="sym-110676"></a>

## FObjectTreeConnectionDrawingPolicy::FObjectTreeConnectionDrawingPolicy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeConnectionDrawingPolicy.h, строка 11 · prototype

```
FObjectTreeConnectionDrawingPolicy::FObjectTreeConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

[Разбор связанной реализации](symbols-0110.md#sym-109368)

<a id="sym-110677"></a>

## FObjectTreeClassDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeDragDropOp.h, строка 19 · prototype

```
FObjectTreeClassDragDropOp::DRAG_DROP_OPERATOR_TYPE(FObjectTreeClassDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-110678"></a>

## FObjectTreeClassDragDropOp::New

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeDragDropOp.h, строка 22 · prototype

```
TSharedRef<FObjectTreeClassDragDropOp> FObjectTreeClassDragDropOp::New(TArrayView<UClass * > InObjectClasses)
```

[Разбор связанной реализации](symbols-0110.md#sym-109370)

<a id="sym-110679"></a>

## FObjectTreeClassDragDropOp::GetObjectClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeDragDropOp.h, строка 24 · function

```
TArrayView<UClass * const> FObjectTreeClassDragDropOp::GetObjectClasses() const
```

AST · строки 24–24

```
24 Возвращает ObjectClasses
```

<a id="sym-110680"></a>

## FObjectTreeClassDragDropOp::ExecuteDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeDragDropOp.h, строка 26 · prototype

```
FReply FObjectTreeClassDragDropOp::ExecuteDragOver(TSharedPtr<SGraphEditor> GraphEditor)
```

[Разбор связанной реализации](symbols-0110.md#sym-109371)

<a id="sym-110681"></a>

## FObjectTreeClassDragDropOp::ExecuteDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeDragDropOp.h, строка 27 · prototype

```
FReply FObjectTreeClassDragDropOp::ExecuteDrop(TSharedPtr<SGraphEditor> GraphEditor,const FSlateCompatVector2f & NewLocation)
```

[Разбор связанной реализации](symbols-0110.md#sym-109372)

<a id="sym-110682"></a>

## FObjectTreeClassDragDropOp::FilterPlaceableObjectClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeDragDropOp.h, строка 31 · prototype

```
TArray<UClass * > FObjectTreeClassDragDropOp::FilterPlaceableObjectClasses(UObjectTreeGraph * InGraph)
```

[Разбор связанной реализации](symbols-0110.md#sym-109373)

<a id="sym-110683"></a>

## UObjectTreeGraph::UObjectTreeGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 29 · prototype

```
UObjectTreeGraph::UObjectTreeGraph(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109375)

Комментарий исходника

```
Creates a new graph.
```

<a id="sym-110684"></a>

## UObjectTreeGraph::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 32 · prototype

```
void UObjectTreeGraph::Reset(TObjectPtr<UObject> InRootObject,const FObjectTreeGraphConfig & InConfig)
```

[Разбор связанной реализации](symbols-0110.md#sym-109376)

Комментарий исходника

```
Initializes the graph given a root object and a graph configuration.
```

<a id="sym-110685"></a>

## UObjectTreeGraph::GetRootObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 35 · function

```
UObject * UObjectTreeGraph::GetRootObject() const
```

Возвращает результат WeakRootObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает WeakRootObject.Get()
```

<a id="sym-110686"></a>

## UObjectTreeGraph::GetRootObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 37 · function

```
UObjectTreeGraphNode * UObjectTreeGraph::GetRootObjectNode() const
```

AST · строки 37–37

```
37 Возвращает RootObjectNode
```

<a id="sym-110687"></a>

## UObjectTreeGraph::FindObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 40 · prototype

```
UObjectTreeGraphNode * UObjectTreeGraph::FindObjectNode(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109377)

Комментарий исходника

```
Finds a node for the given object.
```

<a id="sym-110688"></a>

## UObjectTreeGraph::GetConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 43 · prototype

```
const FObjectTreeGraphConfig & UObjectTreeGraph::GetConfig() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109378)

Комментарий исходника

```
Gets the graph configuration.
```

<a id="sym-110689"></a>

## UObjectTreeGraph::RebuildGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraph.h, строка 47 · prototype

```
void UObjectTreeGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-0110.md#sym-109379)

<a id="sym-110690"></a>

## UObjectTreeGraphCommentNode::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 21 · prototype

```
void UObjectTreeGraphCommentNode::Initialize(UObjectTreeGraphComment * InObject)
```

[Разбор связанной реализации](symbols-0110.md#sym-109380)

Комментарий исходника

```
Initializes this graph node for the given comment object.
```

<a id="sym-110691"></a>

## UObjectTreeGraphCommentNode::GetObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 24 · function

```
UObjectTreeGraphComment * UObjectTreeGraphCommentNode::GetObject() const
```

Возвращает результат WeakObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает WeakObject.Get()
```

<a id="sym-110692"></a>

## UObjectTreeGraphCommentNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 29 · prototype

```
TSharedPtr<SGraphNode> UObjectTreeGraphCommentNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0110.md#sym-109381)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-110693"></a>

## UObjectTreeGraphCommentNode::GetNodeContextMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 30 · prototype

```
void UObjectTreeGraphCommentNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109382)

<a id="sym-110694"></a>

## UObjectTreeGraphCommentNode::PostPlacedNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 31 · prototype

```
void UObjectTreeGraphCommentNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109385)

<a id="sym-110695"></a>

## UObjectTreeGraphCommentNode::ResizeNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 32 · prototype

```
void UObjectTreeGraphCommentNode::ResizeNode(const FSlateCompatVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0110.md#sym-109386)

<a id="sym-110696"></a>

## UObjectTreeGraphCommentNode::OnRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 33 · prototype

```
void UObjectTreeGraphCommentNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109387)

<a id="sym-110697"></a>

## UObjectTreeGraphCommentNode::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphCommentNode.h, строка 37 · prototype

```
void UObjectTreeGraphCommentNode::OnGraphNodeMoved(bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0110.md#sym-109388)

<a id="sym-110698"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBuildObjectTreeGraphConfig,FObjectTreeGraphConfig & InOutConfig)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildObjectTreeGraphConfig,FObjectTreeGraphConfig & InOutConfig). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-110699"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetupNewObject,UObject *)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetupNewObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-110700"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FOnGetObjectClassDisplayName,const UClass *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetObjectClassDisplayName,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-110701"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 29 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGetGraphDisplayInfo,const UObjectTreeGraph *,FGraphDisplayInfo &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetGraphDisplayInfo,const UObjectTreeGraph *,FGraphDisplayInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-110702"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 30 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnFormatObjectDisplayName,const UObject *,FText &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFormatObjectDisplayName,const UObject *,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-110703"></a>

## FObjectTreeGraphClassConfig::FObjectTreeGraphClassConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 112 · prototype

```
FObjectTreeGraphClassConfig::FObjectTreeGraphClassConfig()
```

[Разбор связанной реализации](symbols-0110.md#sym-109389)

<a id="sym-110704"></a>

## FObjectTreeGraphClassConfig::OnlyAsRoot

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 115 · prototype

```
FObjectTreeGraphClassConfig & FObjectTreeGraphClassConfig::OnlyAsRoot()
```

[Разбор связанной реализации](symbols-0110.md#sym-109390)

Комментарий исходника

```
A shortcut for disabling CanCreateNew and CanDelete.
```

<a id="sym-110705"></a>

## FObjectTreeGraphClassConfig::StripDisplayNameSuffixes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 120 · function

```
TArrayView<const FString> FObjectTreeGraphClassConfig::StripDisplayNameSuffixes() const
```

AST · строки 120–120

```
120 Возвращает _StripDisplayNameSuffixes
```

<a id="sym-110706"></a>

## FObjectTreeGraphClassConfig::StripDisplayNameSuffix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 123 · function

```
FObjectTreeGraphClassConfig & FObjectTreeGraphClassConfig::StripDisplayNameSuffix(const FString & InSuffix)
```

Границы Ctags · строки 123–127

```
125 Вызывает _StripDisplayNameSuffixes.Add(InSuffix)
126 Возвращает *this
```

<a id="sym-110707"></a>

## FObjectTreeGraphClassConfig::StripDisplayNameSuffixes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 130 · function

```
FObjectTreeGraphClassConfig & FObjectTreeGraphClassConfig::StripDisplayNameSuffixes(std::initializer_list<FString> InSuffixes)
```

Границы Ctags · строки 130–134

```
132 Вызывает _StripDisplayNameSuffixes.Append(InSuffixes)
133 Возвращает *this
```

<a id="sym-110708"></a>

## FObjectTreeGraphClassConfig::PropertyPinDirectionOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 137 · function

```
const TMap<FName,EEdGraphPinDirection> & FObjectTreeGraphClassConfig::PropertyPinDirectionOverrides() const
```

Границы Ctags · строки 137–137

```
137 Возвращает _PropertyPinDirectionOverrides
```

<a id="sym-110709"></a>

## FObjectTreeGraphClassConfig::SetPropertyPinDirectionOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 140 · function

```
FObjectTreeGraphClassConfig & FObjectTreeGraphClassConfig::SetPropertyPinDirectionOverride(const FName & InPropertyName,EEdGraphPinDirection InDirection)
```

Границы Ctags · строки 140–144

```
142 Вызывает _PropertyPinDirectionOverrides.Add(InPropertyName, InDirection)
143 Возвращает *this
```

<a id="sym-110710"></a>

## FObjectTreeGraphClassConfig::GetPropertyPinDirectionOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 147 · function

```
TOptional<EEdGraphPinDirection> FObjectTreeGraphClassConfig::GetPropertyPinDirectionOverride(const FName & InPropertyName) const
```

AST · строки 147–154

```
149 Если (const EEdGraphPinDirection* PinDirection = _PropertyPinDirectionOverrides.Find(InPropertyName))
151   Возвращает *PinDirection
153 Возвращает TOptional<EEdGraphPinDirection>()
```

<a id="sym-110711"></a>

## FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 231 · prototype

```
FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs()
```

[Разбор связанной реализации](symbols-0110.md#sym-109391)

<a id="sym-110712"></a>

## FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 232 · prototype

```
FObjectTreeGraphClassConfigs::FObjectTreeGraphClassConfigs(TArrayView<const FObjectTreeGraphClassConfig * > InClassConfigs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109392)

<a id="sym-110713"></a>

## FObjectTreeGraphClassConfigs::GetStripDisplayNameSuffixes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 237 · prototype

```
void FObjectTreeGraphClassConfigs::GetStripDisplayNameSuffixes(TArray<FString> & OutSuffixes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109393)

Комментарий исходника

```
Gets the name suffixes to strip.
```

<a id="sym-110714"></a>

## FObjectTreeGraphClassConfigs::GetPropertyPinDirectionOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 240 · prototype

```
TOptional<EEdGraphPinDirection> FObjectTreeGraphClassConfigs::GetPropertyPinDirectionOverride(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109394)

Комментарий исходника

```
Gets the custom property pin direction for a given named property.
```

<a id="sym-110715"></a>

## FObjectTreeGraphConfig::FObjectTreeGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 312 · prototype

```
FObjectTreeGraphConfig::FObjectTreeGraphConfig()
```

[Разбор связанной реализации](symbols-0110.md#sym-109395)

Комментарий исходника

```
Creates a new graph config.
```

<a id="sym-110716"></a>

## FObjectTreeGraphConfig::IsConnectable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 320 · prototype

```
bool FObjectTreeGraphConfig::IsConnectable(UClass * InObjectClass) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109396)

Комментарий исходника

```
Returns whether the given class is connectable.

It is connectable if it, or one of its parent classes, is inside ConnectableObjectClasses,
and nor it or any of its parent classes is in NonConnectableObjectClasses.
```

<a id="sym-110717"></a>

## FObjectTreeGraphConfig::IsConnectable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 328 · prototype

```
bool FObjectTreeGraphConfig::IsConnectable(FObjectProperty * InObjectProperty) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109399)

Комментарий исходника

```
Returns whether the given object reference property is connectable.

It is connectable if the property's reference type is for a connectable class, and if the
property doesn't have the ObjectTreeGraphHidden metadata.
```

<a id="sym-110718"></a>

## FObjectTreeGraphConfig::IsConnectable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 336 · prototype

```
bool FObjectTreeGraphConfig::IsConnectable(FArrayProperty * InArrayProperty) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109400)

Комментарий исходника

```
Returns whether the given object array property is connectable.

It is connectable if the array's item type is for a connectable class, and if the array
property doesn't have the ObjectTreeGraphHidden metadata.
```

<a id="sym-110719"></a>

## FObjectTreeGraphConfig::GetConnectableClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 343 · prototype

```
void FObjectTreeGraphConfig::GetConnectableClasses(TArray<UClass * > & OutClasses,bool bPlaceableOnly=false)
```

[Разбор связанной реализации](symbols-0110.md#sym-109401)

Комментарий исходника

```
Gets all possible known connectable classes.

@param bPlaceableOnly  If set, only return those that can be created.
```

<a id="sym-110720"></a>

## FObjectTreeGraphConfig::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 346 · prototype

```
FObjectTreeGraphClassConfigs FObjectTreeGraphConfig::GetObjectClassConfigs(const UClass * InObjectClass) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109402)

Комментарий исходника

```
Gets the advanced class-specific configuration for the given class.
```

<a id="sym-110721"></a>

## FObjectTreeGraphConfig::GetDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 349 · prototype

```
FText FObjectTreeGraphConfig::GetDisplayNameText(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109403)

Комментарий исходника

```
Computes the display name of the given object.
```

<a id="sym-110722"></a>

## FObjectTreeGraphConfig::GetDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 351 · prototype

```
FText FObjectTreeGraphConfig::GetDisplayNameText(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109404)

Комментарий исходника

```
Computes the display name of the given object class.
```

<a id="sym-110723"></a>

## FObjectTreeGraphConfig::GetSelfPinDirection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 354 · prototype

```
EEdGraphPinDirection FObjectTreeGraphConfig::GetSelfPinDirection(const UClass * InObjectClass) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109407)

Комментарий исходника

```
Gets the "self" pin direction for a given class.
```

<a id="sym-110724"></a>

## FObjectTreeGraphConfig::GetPropertyPinDirection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 357 · prototype

```
EEdGraphPinDirection FObjectTreeGraphConfig::GetPropertyPinDirection(const UClass * InObjectClass,const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109408)

Комментарий исходника

```
Gets the custom property pin direction for a given named property.
```

<a id="sym-110725"></a>

## FObjectTreeGraphConfig::GetDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 361 · prototype

```
FText FObjectTreeGraphConfig::GetDisplayNameText(const UClass * InClass,const FObjectTreeGraphClassConfigs & InClassConfig) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109405)

<a id="sym-110726"></a>

## FObjectTreeGraphConfig::FormatDisplayNameText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphConfig.h, строка 362 · prototype

```
void FObjectTreeGraphConfig::FormatDisplayNameText(const UObject * InObject,const FObjectTreeGraphClassConfigs & InClassConfig,FText & InOutDisplayNameText) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109406)

<a id="sym-110727"></a>

## UObjectTreeGraphNode::UObjectTreeGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 28 · prototype

```
UObjectTreeGraphNode::UObjectTreeGraphNode(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109409)

Комментарий исходника

```
Creates a new graph node.
```

<a id="sym-110728"></a>

## UObjectTreeGraphNode::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 31 · prototype

```
void UObjectTreeGraphNode::Initialize(UObject * InObject)
```

[Разбор связанной реализации](symbols-0110.md#sym-109410)

Комментарий исходника

```
Initializes this graph node for the given object.
```

<a id="sym-110729"></a>

## UObjectTreeGraphNode::GetObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 34 · function

```
UObject * UObjectTreeGraphNode::GetObject() const
```

Возвращает результат WeakObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает WeakObject.Get()
```

<a id="sym-110730"></a>

## UObjectTreeGraphNode::IsObjectA

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 36 · prototype

```
bool UObjectTreeGraphNode::IsObjectA() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110772)

Комментарий исходника

```
Gets whether we have a valid underlying object, and that it's a type of ObjectClass.
```

<a id="sym-110731"></a>

## UObjectTreeGraphNode::CastObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 38 · prototype

```
ObjectClass * UObjectTreeGraphNode::CastObject() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110773)

Комментарий исходника

```
Gets the underlying object as a point to the given sub-class.
```

<a id="sym-110732"></a>

## UObjectTreeGraphNode::GetAllConnectableProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 41 · prototype

```
void UObjectTreeGraphNode::GetAllConnectableProperties(TArray<FProperty * > & OutProperties) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109430)

Комментарий исходника

```
Gets all connectable properties on the underlying object.
```

<a id="sym-110733"></a>

## UObjectTreeGraphNode::GetSelfPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 44 · prototype

```
UEdGraphPin * UObjectTreeGraphNode::GetSelfPin() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109431)

Комментарий исходника

```
Finds the self pin that represents the underlying object itself.
```

<a id="sym-110734"></a>

## UObjectTreeGraphNode::OverrideSelfPinDirection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 46 · prototype

```
void UObjectTreeGraphNode::OverrideSelfPinDirection(EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-0110.md#sym-109433)

Комментарий исходника

```
Changes the direction of the self pin.
```

<a id="sym-110735"></a>

## UObjectTreeGraphNode::GetPinForProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 49 · prototype

```
UEdGraphPin * UObjectTreeGraphNode::GetPinForProperty(FObjectProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109434)

Комментарий исходника

```
Finds the pin for the given object property.
```

<a id="sym-110736"></a>

## UObjectTreeGraphNode::GetPinForProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 51 · prototype

```
UEdGraphPin * UObjectTreeGraphNode::GetPinForProperty(FArrayProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109436)

Комментарий исходника

```
Finds the invisible parent pin for the given array property.
```

<a id="sym-110737"></a>

## UObjectTreeGraphNode::GetPinForProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 53 · prototype

```
UEdGraphPin * UObjectTreeGraphNode::GetPinForProperty(FArrayProperty * InProperty,int32 Index) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109438)

Комментарий исходника

```
Finds the pin for the given item in an array property.
```

<a id="sym-110738"></a>

## UObjectTreeGraphNode::GetPropertyForPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 55 · prototype

```
FProperty * UObjectTreeGraphNode::GetPropertyForPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109439)

Комментарий исходника

```
Gets the underlying property represented by the given pin.
```

<a id="sym-110739"></a>

## UObjectTreeGraphNode::GetConnectedObjectClassForPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 57 · prototype

```
UClass * UObjectTreeGraphNode::GetConnectedObjectClassForPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109440)

Комментарий исходника

```
Gets the type of object that can connect to the given pin.
```

<a id="sym-110740"></a>

## UObjectTreeGraphNode::GetIndexOfArrayPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 59 · prototype

```
int32 UObjectTreeGraphNode::GetIndexOfArrayPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109441)

Комментарий исходника

```
Gets the index of the given pin's underlying value inside an array property.
```

<a id="sym-110741"></a>

## UObjectTreeGraphNode::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 64 · prototype

```
FText UObjectTreeGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109411)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-110742"></a>

## UObjectTreeGraphNode::CreateVisualWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 65 · prototype

```
TSharedPtr<SGraphNode> UObjectTreeGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0110.md#sym-109412)

<a id="sym-110743"></a>

## UObjectTreeGraphNode::GetNodeTitleColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 66 · prototype

```
FLinearColor UObjectTreeGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109413)

<a id="sym-110744"></a>

## UObjectTreeGraphNode::GetNodeTitleTextColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 68 · prototype

```
FLinearColor UObjectTreeGraphNode::GetNodeTitleTextColor() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109414)

<a id="sym-110745"></a>

## UObjectTreeGraphNode::GetNodeBodyTintColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 70 · prototype

```
FLinearColor UObjectTreeGraphNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109415)

<a id="sym-110746"></a>

## UObjectTreeGraphNode::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 71 · prototype

```
FText UObjectTreeGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109416)

<a id="sym-110747"></a>

## UObjectTreeGraphNode::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 72 · prototype

```
void UObjectTreeGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0110.md#sym-109417)

<a id="sym-110748"></a>

## UObjectTreeGraphNode::PostPlacedNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 73 · prototype

```
void UObjectTreeGraphNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109442)

<a id="sym-110749"></a>

## UObjectTreeGraphNode::AutowireNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 74 · prototype

```
void UObjectTreeGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0110.md#sym-109418)

<a id="sym-110750"></a>

## UObjectTreeGraphNode::PinConnectionListChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 75 · prototype

```
void UObjectTreeGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0110.md#sym-109419)

<a id="sym-110751"></a>

## UObjectTreeGraphNode::NodeConnectionListChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 76 · prototype

```
void UObjectTreeGraphNode::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-0110.md#sym-109420)

<a id="sym-110752"></a>

## UObjectTreeGraphNode::OnPinRemoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 77 · prototype

```
void UObjectTreeGraphNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

[Разбор связанной реализации](symbols-0110.md#sym-109421)

<a id="sym-110753"></a>

## UObjectTreeGraphNode::ReconstructNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 78 · prototype

```
void UObjectTreeGraphNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109422)

<a id="sym-110754"></a>

## UObjectTreeGraphNode::GetNodeContextMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 79 · prototype

```
void UObjectTreeGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109443)

<a id="sym-110755"></a>

## UObjectTreeGraphNode::GetCanRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 80 · prototype

```
bool UObjectTreeGraphNode::GetCanRenameNode() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109446)

<a id="sym-110756"></a>

## UObjectTreeGraphNode::OnRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 81 · prototype

```
void UObjectTreeGraphNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0110.md#sym-109447)

<a id="sym-110757"></a>

## UObjectTreeGraphNode::CanDuplicateNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 82 · prototype

```
bool UObjectTreeGraphNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109448)

<a id="sym-110758"></a>

## UObjectTreeGraphNode::CanUserDeleteNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 83 · prototype

```
bool UObjectTreeGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109449)

<a id="sym-110759"></a>

## UObjectTreeGraphNode::SupportsCommentBubble

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 84 · prototype

```
bool UObjectTreeGraphNode::SupportsCommentBubble() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109450)

<a id="sym-110760"></a>

## UObjectTreeGraphNode::OnUpdateCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 85 · prototype

```
void UObjectTreeGraphNode::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-0110.md#sym-109451)

<a id="sym-110761"></a>

## UObjectTreeGraphNode::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 88 · function

```
void UObjectTreeGraphNode::OnInitialize()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-110762"></a>

## UObjectTreeGraphNode::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 89 · prototype

```
void UObjectTreeGraphNode::OnGraphNodeMoved(bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0110.md#sym-109452)

<a id="sym-110763"></a>

## UObjectTreeGraphNode::OnDoubleClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 90 · function

```
void UObjectTreeGraphNode::OnDoubleClicked()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-110764"></a>

## UObjectTreeGraphNode::GetArrayProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 95 · prototype

```
void UObjectTreeGraphNode::GetArrayProperties(TArray<FArrayProperty * > & OutArrayProperties,EEdGraphPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109423)

Комментарий исходника

```
Internal API.
```

<a id="sym-110765"></a>

## UObjectTreeGraphNode::CreateNewItemPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 96 · prototype

```
void UObjectTreeGraphNode::CreateNewItemPins(FArrayProperty & InArrayProperty,int32 NumExtraPins)
```

[Разбор связанной реализации](symbols-0110.md#sym-109424)

<a id="sym-110766"></a>

## UObjectTreeGraphNode::CreateNewItemPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 97 · prototype

```
void UObjectTreeGraphNode::CreateNewItemPins(UEdGraphPin * InParentArrayPin,int32 NumExtraPins)
```

[Разбор связанной реализации](symbols-0110.md#sym-109426)

<a id="sym-110767"></a>

## UObjectTreeGraphNode::InsertNewItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 98 · prototype

```
void UObjectTreeGraphNode::InsertNewItemPin(UEdGraphPin * InParentArrayPin,int32 Index)
```

[Разбор связанной реализации](symbols-0110.md#sym-109427)

<a id="sym-110768"></a>

## UObjectTreeGraphNode::RemoveItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 99 · prototype

```
void UObjectTreeGraphNode::RemoveItemPin(UEdGraphPin * InItemPin)
```

[Разбор связанной реализации](symbols-0110.md#sym-109428)

<a id="sym-110769"></a>

## UObjectTreeGraphNode::RefreshArrayPropertyPinNames

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 100 · prototype

```
void UObjectTreeGraphNode::RefreshArrayPropertyPinNames()
```

[Разбор связанной реализации](symbols-0110.md#sym-109429)

<a id="sym-110770"></a>

## UObjectTreeGraphNode::GetNodeContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 112 · prototype

```
FNodeContext UObjectTreeGraphNode::GetNodeContext() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109453)

<a id="sym-110771"></a>

## UObjectTreeGraphNode::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 113 · prototype

```
const FObjectTreeGraphClassConfigs UObjectTreeGraphNode::GetObjectClassConfigs() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109454)

<a id="sym-110772"></a>

## UObjectTreeGraphNode::IsObjectA

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 128 · function

```
bool UObjectTreeGraphNode::IsObjectA() const
```

AST · строки 128–135

```
130 Если (UObject* Object = WeakObject.Get())
132   Возвращает Object->IsA<ObjectClass>()
134 Возвращает false
```

<a id="sym-110773"></a>

## UObjectTreeGraphNode::CastObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphNode.h, строка 138 · function

```
ObjectClass * UObjectTreeGraphNode::CastObject() const
```

AST · строки 138–145

```
140 Если (UObject* Object = WeakObject.Get())
142   Возвращает Cast<ObjectClass>(Object)
144 Возвращает nullptr
```

<a id="sym-110774"></a>

## UObjectTreeGraphSchema::UObjectTreeGraphSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 46 · prototype

```
UObjectTreeGraphSchema::UObjectTreeGraphSchema(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0110.md#sym-109463)

Комментарий исходника

```
Creates a new schema.
```

<a id="sym-110775"></a>

## UObjectTreeGraphSchema::RebuildGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 49 · prototype

```
void UObjectTreeGraphSchema::RebuildGraph(UObjectTreeGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109464)

Комментарий исходника

```
Rebuilds the graph from scratch.
```

<a id="sym-110776"></a>

## UObjectTreeGraphSchema::CreateObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 52 · prototype

```
UEdGraphNode * UObjectTreeGraphSchema::CreateObjectNode(UObjectTreeGraph * InGraph,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109472)

Комментарий исходника

```
Creates an object graph node for the given object.
```

<a id="sym-110777"></a>

## UObjectTreeGraphSchema::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 55 · prototype

```
void UObjectTreeGraphSchema::AddConnectableObject(UObjectTreeGraph * InGraph,UObject * InNewObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109475)

Комментарий исходника

```
Adds an object to the underlying data after it has been added to the graph.
```

<a id="sym-110778"></a>

## UObjectTreeGraphSchema::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 58 · prototype

```
void UObjectTreeGraphSchema::RemoveConnectableObject(UObjectTreeGraph * InGraph,UObject * InRemovedObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109477)

Комментарий исходника

```
Removes an object from the underlying data after it has been removed from the graph.
```

<a id="sym-110779"></a>

## UObjectTreeGraphSchema::ExportNodesToText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 61 · prototype

```
FString UObjectTreeGraphSchema::ExportNodesToText(const FGraphPanelSelectionSet & Nodes,bool bOnlyCanDuplicateNodes,bool bOnlyCanDeleteNodes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109511)

Комментарий исходника

```
Export the given selection into a text suitable for copy/pasting.
```

<a id="sym-110780"></a>

## UObjectTreeGraphSchema::ImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 64 · prototype

```
void UObjectTreeGraphSchema::ImportNodesFromText(UObjectTreeGraph * InGraph,const FString & TextToImport,TArray<UEdGraphNode * > & OutPastedNodes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109513)

Комментарий исходника

```
Imports the given text into the given graph.
```

<a id="sym-110781"></a>

## UObjectTreeGraphSchema::CanImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 67 · prototype

```
bool UObjectTreeGraphSchema::CanImportNodesFromText(UObjectTreeGraph * InGraph,const FString & TextToImport) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109514)

Комментарий исходника

```
Checks if the given text is suitable for importing.
```

<a id="sym-110782"></a>

## UObjectTreeGraphSchema::InsertArrayItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 70 · prototype

```
void UObjectTreeGraphSchema::InsertArrayItemPin(UEdGraphPin * ArrayPin,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109503)

Комментарий исходника

```
Inserts a new array property item pin.
```

<a id="sym-110783"></a>

## UObjectTreeGraphSchema::InsertArrayItemPinBefore

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 73 · prototype

```
void UObjectTreeGraphSchema::InsertArrayItemPinBefore(UEdGraphPin * ArrayItemPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109504)

Комментарий исходника

```
Inserts a new array property item pin before the given pin.
```

<a id="sym-110784"></a>

## UObjectTreeGraphSchema::InsertArrayItemPinAfter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 76 · prototype

```
void UObjectTreeGraphSchema::InsertArrayItemPinAfter(UEdGraphPin * ArrayItemPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109505)

Комментарий исходника

```
Inserts a new array property item pin after the given pin.
```

<a id="sym-110785"></a>

## UObjectTreeGraphSchema::RemoveArrayItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 79 · prototype

```
void UObjectTreeGraphSchema::RemoveArrayItemPin(UEdGraphPin * ArrayItemPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109506)

Комментарий исходника

```
Removes an array property item pin.
```

<a id="sym-110786"></a>

## UObjectTreeGraphSchema::GetGraphContextActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 84 · prototype

```
void UObjectTreeGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109479)

Комментарий исходника

```
UEdGraphSchema interface.
```

<a id="sym-110787"></a>

## UObjectTreeGraphSchema::GetContextMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 85 · prototype

```
void UObjectTreeGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109481)

<a id="sym-110788"></a>

## UObjectTreeGraphSchema::GetCreateCommentAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 86 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UObjectTreeGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109482)

<a id="sym-110789"></a>

## UObjectTreeGraphSchema::GetParentContextMenuName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 87 · prototype

```
FName UObjectTreeGraphSchema::GetParentContextMenuName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109484)

<a id="sym-110790"></a>

## UObjectTreeGraphSchema::GetPinTypeColor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 88 · prototype

```
FLinearColor UObjectTreeGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109485)

<a id="sym-110791"></a>

## UObjectTreeGraphSchema::CreateConnectionDrawingPolicy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 89 · prototype

```
class:FConnectionDrawingPolicy * UObjectTreeGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109486)

<a id="sym-110792"></a>

## UObjectTreeGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 90 · prototype

```
bool UObjectTreeGraphSchema::ShouldAlwaysPurgeOnModification() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109487)

<a id="sym-110793"></a>

## UObjectTreeGraphSchema::CanCreateNewNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 91 · prototype

```
FPinConnectionResponse UObjectTreeGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109488)

<a id="sym-110794"></a>

## UObjectTreeGraphSchema::CanCreateConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 92 · prototype

```
const FPinConnectionResponse UObjectTreeGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109489)

<a id="sym-110795"></a>

## UObjectTreeGraphSchema::TryCreateConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 93 · prototype

```
bool UObjectTreeGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109490)

<a id="sym-110796"></a>

## UObjectTreeGraphSchema::BreakNodeLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 94 · prototype

```
void UObjectTreeGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109492)

<a id="sym-110797"></a>

## UObjectTreeGraphSchema::BreakPinLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 95 · prototype

```
void UObjectTreeGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109493)

<a id="sym-110798"></a>

## UObjectTreeGraphSchema::BreakSinglePinLink

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 96 · prototype

```
void UObjectTreeGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109495)

<a id="sym-110799"></a>

## UObjectTreeGraphSchema::SupportsDropPinOnNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 97 · prototype

```
bool UObjectTreeGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109507)

<a id="sym-110800"></a>

## UObjectTreeGraphSchema::SafeDeleteNodeFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 98 · prototype

```
bool UObjectTreeGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109508)

<a id="sym-110801"></a>

## UObjectTreeGraphSchema::GetGraphDisplayInformation

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 99 · prototype

```
void UObjectTreeGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & OutDisplayInfo) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109510)

<a id="sym-110802"></a>

## UObjectTreeGraphSchema::CollectAllObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 109 · prototype

```
void UObjectTreeGraphSchema::CollectAllObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109466)

Комментарий исходника

```
UObjectTreeGraphSchema interface.
```

<a id="sym-110803"></a>

## UObjectTreeGraphSchema::OnCreateAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 110 · prototype

```
void UObjectTreeGraphSchema::OnCreateAllNodes(UObjectTreeGraph * InGraph,const FCreatedNodes & InCreatedNodes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109471)

<a id="sym-110804"></a>

## UObjectTreeGraphSchema::OnCreateObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 111 · prototype

```
UEdGraphNode * UObjectTreeGraphSchema::OnCreateObjectNode(UObjectTreeGraph * InGraph,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109474)

<a id="sym-110805"></a>

## UObjectTreeGraphSchema::OnAddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 112 · prototype

```
void UObjectTreeGraphSchema::OnAddConnectableObject(UObjectTreeGraph * InGraph,UObject * InNewObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109476)

<a id="sym-110806"></a>

## UObjectTreeGraphSchema::OnRemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 113 · prototype

```
void UObjectTreeGraphSchema::OnRemoveConnectableObject(UObjectTreeGraph * InGraph,UObject * InRemovedObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109478)

<a id="sym-110807"></a>

## UObjectTreeGraphSchema::CopyNonObjectNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 114 · prototype

```
void UObjectTreeGraphSchema::CopyNonObjectNodes(TArrayView<UObject * > InObjects,FStringOutputDevice & OutDevice) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109512)

<a id="sym-110808"></a>

## UObjectTreeGraphSchema::OnTryCreateCustomConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 115 · prototype

```
bool UObjectTreeGraphSchema::OnTryCreateCustomConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109491)

<a id="sym-110809"></a>

## UObjectTreeGraphSchema::OnBreakCustomPinLinks

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 116 · prototype

```
bool UObjectTreeGraphSchema::OnBreakCustomPinLinks(UEdGraphPin & TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109494)

<a id="sym-110810"></a>

## UObjectTreeGraphSchema::OnBreakSingleCustomPinLink

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 117 · prototype

```
bool UObjectTreeGraphSchema::OnBreakSingleCustomPinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109496)

<a id="sym-110811"></a>

## UObjectTreeGraphSchema::OnApplyConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 118 · prototype

```
bool UObjectTreeGraphSchema::OnApplyConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109498)

<a id="sym-110812"></a>

## UObjectTreeGraphSchema::OnApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 119 · prototype

```
bool UObjectTreeGraphSchema::OnApplyDisconnection(UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109500)

<a id="sym-110813"></a>

## UObjectTreeGraphSchema::OnApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 120 · prototype

```
bool UObjectTreeGraphSchema::OnApplyDisconnection(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109502)

<a id="sym-110814"></a>

## UObjectTreeGraphSchema::OnDeleteNodeFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 121 · prototype

```
void UObjectTreeGraphSchema::OnDeleteNodeFromGraph(UObjectTreeGraph * Graph,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109509)

<a id="sym-110815"></a>

## UObjectTreeGraphSchema::FilterGraphContextPlaceableClasses

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 122 · prototype

```
void UObjectTreeGraphSchema::FilterGraphContextPlaceableClasses(TArray<UClass * > & InOutClasses) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109480)

<a id="sym-110816"></a>

## UObjectTreeGraphSchema::CollectAllReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 126 · prototype

```
void UObjectTreeGraphSchema::CollectAllReferencedObjects(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects)
```

[Разбор связанной реализации](symbols-0110.md#sym-109467)

<a id="sym-110817"></a>

## UObjectTreeGraphSchema::CollectAllConnectableObjectsFromRootInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 127 · prototype

```
bool UObjectTreeGraphSchema::CollectAllConnectableObjectsFromRootInterface(UObjectTreeGraph * InGraph,TSet<UObject * > & OutAllObjects,bool bAllowNoRootInterface)
```

[Разбор связанной реализации](symbols-0110.md#sym-109468)

<a id="sym-110818"></a>

## UObjectTreeGraphSchema::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 129 · prototype

```
const FObjectTreeGraphClassConfigs UObjectTreeGraphSchema::GetObjectClassConfigs(const UObjectTreeGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109515)

<a id="sym-110819"></a>

## UObjectTreeGraphSchema::GetObjectClassConfigs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 130 · prototype

```
const FObjectTreeGraphClassConfigs UObjectTreeGraphSchema::GetObjectClassConfigs(const UObjectTreeGraph * InGraph,UClass * InObjectClass) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109516)

<a id="sym-110820"></a>

## UObjectTreeGraphSchema::ApplyConnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 132 · prototype

```
void UObjectTreeGraphSchema::ApplyConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109497)

<a id="sym-110821"></a>

## UObjectTreeGraphSchema::ApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 133 · prototype

```
void UObjectTreeGraphSchema::ApplyDisconnection(UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109499)

<a id="sym-110822"></a>

## UObjectTreeGraphSchema::ApplyDisconnection

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 134 · prototype

```
void UObjectTreeGraphSchema::ApplyDisconnection(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109501)

<a id="sym-110823"></a>

## UObjectTreeGraphSchema::RemoveAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 138 · prototype

```
void UObjectTreeGraphSchema::RemoveAllNodes(UObjectTreeGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109465)

<a id="sym-110824"></a>

## UObjectTreeGraphSchema::CreateAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 139 · prototype

```
void UObjectTreeGraphSchema::CreateAllNodes(UObjectTreeGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109469)

<a id="sym-110825"></a>

## UObjectTreeGraphSchema::CreateConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 140 · prototype

```
void UObjectTreeGraphSchema::CreateConnections(UObjectTreeGraphNode * InGraphNode,const FCreatedNodes & InCreatedNodes) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109470)

<a id="sym-110826"></a>

## UObjectTreeGraphSchema::CreateCommentNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 142 · prototype

```
UEdGraphNode * UObjectTreeGraphSchema::CreateCommentNode(UObjectTreeGraph * InGraph,UObjectTreeGraphComment * InComment) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109473)

<a id="sym-110827"></a>

## UObjectTreeGraphSchema::GetCommentAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 143 · prototype

```
void UObjectTreeGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109483)

<a id="sym-110828"></a>

## FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 166 · prototype

```
FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109517)

<a id="sym-110829"></a>

## FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 167 · prototype

```
FObjectTreeGraphSchemaAction_NewNode::FObjectTreeGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping=0,FText InKeywords=FText ())
```

[Разбор связанной реализации](symbols-0110.md#sym-109518)

<a id="sym-110830"></a>

## FObjectTreeGraphSchemaAction_NewNode::StaticGetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 172 · function

```
FName FObjectTreeGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 172–172

```
172 Объявляет — static FName Type("FObjectTreeGraphSchemaAction_NewNode");
172 Возвращает Type
```

<a id="sym-110831"></a>

## FObjectTreeGraphSchemaAction_NewNode::GetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 173 · function

```
FName FObjectTreeGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает StaticGetTypeId()
```

<a id="sym-110832"></a>

## FObjectTreeGraphSchemaAction_NewNode::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 174 · prototype

```
UEdGraphNode * FObjectTreeGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,FPerformGraphActionLocation Location,bool bSelectNewNode=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-110833"></a>

## FObjectTreeGraphSchemaAction_NewNode::CreateObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 178 · prototype

```
UObject * FObjectTreeGraphSchemaAction_NewNode::CreateObject()
```

[Разбор связанной реализации](symbols-0110.md#sym-109520)

<a id="sym-110834"></a>

## FObjectTreeGraphSchemaAction_NewNode::AutoSetupNewNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 179 · prototype

```
void FObjectTreeGraphSchemaAction_NewNode::AutoSetupNewNode(UEdGraphNode * NewNode,UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0110.md#sym-109521)

<a id="sym-110835"></a>

## FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 189 · prototype

```
FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment()
```

[Разбор связанной реализации](symbols-0110.md#sym-109522)

<a id="sym-110836"></a>

## FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 190 · prototype

```
FObjectTreeGraphSchemaAction_NewComment::FObjectTreeGraphSchemaAction_NewComment(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping=0,FText InKeywords=FText ())
```

[Разбор связанной реализации](symbols-0110.md#sym-109523)

<a id="sym-110837"></a>

## FObjectTreeGraphSchemaAction_NewComment::StaticGetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 195 · function

```
FName FObjectTreeGraphSchemaAction_NewComment::StaticGetTypeId()
```

AST · строки 195–195

```
195 Объявляет — static FName Type("FObjectTreeGraphSchemaAction_NewComment");
195 Возвращает Type
```

<a id="sym-110838"></a>

## FObjectTreeGraphSchemaAction_NewComment::GetTypeId

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 196 · function

```
FName FObjectTreeGraphSchemaAction_NewComment::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает StaticGetTypeId()
```

<a id="sym-110839"></a>

## FObjectTreeGraphSchemaAction_NewComment::PerformAction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSchema.h, строка 197 · prototype

```
UEdGraphNode * FObjectTreeGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,FPerformGraphActionLocation Location,bool bSelectNewNode=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-110840"></a>

## FObjectTreeGraphSearchResult::FObjectTreeGraphSearchResult

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 28 · function

```
FObjectTreeGraphSearchResult::FObjectTreeGraphSearchResult()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-110841"></a>

## FObjectTreeGraphSearchResult::FObjectTreeGraphSearchResult

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 30 · function

```
FObjectTreeGraphSearchResult::FObjectTreeGraphSearchResult(UEdGraph * InGraph,UEdGraphNode * InNode,FName InPinName=NAME_None)
```

AST · строки 30–32

```
31 Инициализирует — : Graph(InGraph), Node(InNode), PinName(InPinName)
32 Пустое тело функции.
```

<a id="sym-110842"></a>

## FObjectTreeGraphSearch::FObjectTreeGraphSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 43 · prototype

```
FObjectTreeGraphSearch::FObjectTreeGraphSearch()
```

[Разбор связанной реализации](symbols-0110.md#sym-109525)

<a id="sym-110843"></a>

## FObjectTreeGraphSearch::AddGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 48 · prototype

```
void FObjectTreeGraphSearch::AddGraph(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0110.md#sym-109526)

Комментарий исходника

```
Adds a graph to search inside of.
```

<a id="sym-110844"></a>

## FObjectTreeGraphSearch::SetGraphs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 50 · prototype

```
void FObjectTreeGraphSearch::SetGraphs(TConstArrayView<UEdGraph * > InGraphs)
```

[Разбор связанной реализации](symbols-0110.md#sym-109527)

Комментарий исходника

```
Sets the graphs to search inside of.
```

<a id="sym-110845"></a>

## FObjectTreeGraphSearch::Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 53 · prototype

```
void FObjectTreeGraphSearch::Search(TArrayView<FString> InTokens,TArray<FObjectTreeGraphSearchResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109528)

Комментарий исходника

```
Searchs for the given string tokens.
```

<a id="sym-110846"></a>

## FObjectTreeGraphSearch::SearchGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 66 · prototype

```
void FObjectTreeGraphSearch::SearchGraph(UEdGraph * Graph,FSearchState & State) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109529)

<a id="sym-110847"></a>

## FObjectTreeGraphSearch::SearchNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 67 · prototype

```
void FObjectTreeGraphSearch::SearchNode(UEdGraphNode * Node,FSearchState & State) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109530)

<a id="sym-110848"></a>

## FObjectTreeGraphSearch::MatchString

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/ObjectTreeGraphSearch.h, строка 69 · prototype

```
bool FObjectTreeGraphSearch::MatchString(const FString & InString,const FSearchState & InState) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109531)

<a id="sym-110849"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 19 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCameraAssetInterfaceParameterEvent,UCameraAssetInterfaceParameter *)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraAssetInterfaceParameterEvent,UCameraAssetInterfaceParameter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-110850"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 34 · function

```
UE::Cameras::SCameraAssetInterfaceParametersPanel::SLATE_BEGIN_ARGS(SCameraAssetInterfaceParametersPanel)
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-110851"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 36 · prototype

```
UE::Cameras::SCameraAssetInterfaceParametersPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-110852"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::RequestListRefresh

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 41 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0110.md#sym-109560)

Комментарий исходника

```
Request that the list of parameters be refreshed.
```

<a id="sym-110853"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::RenameSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 44 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::RenameSelectedParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109561)

Комментарий исходника

```
Rename the selected parameter in the focused panel.
```

<a id="sym-110854"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::DeleteSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 47 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::DeleteSelectedParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109562)

Комментарий исходника

```
Delete the selected parameter in the focused panel.
```

<a id="sym-110855"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 50 · function

```
FOnCameraAssetInterfaceParameterEvent & UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelected()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnInterfaceParameterSelectedDelegate
```

<a id="sym-110856"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 55 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109563)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-110857"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnCameraAssetInterfaceChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 58 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnCameraAssetInterfaceChanged()
```

[Разбор связанной реализации](symbols-0110.md#sym-109573)

Комментарий исходника

```
ICameraAssetEventHandler interface.
```

<a id="sym-110858"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnGenerateInterfaceParameterRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 62 · prototype

```
TSharedRef<ITableRow> UE::Cameras::SCameraAssetInterfaceParametersPanel::OnGenerateInterfaceParameterRow(TObjectPtr<UCameraAssetInterfaceParameter> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109564)

<a id="sym-110859"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 63 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterSelectionChanged(TObjectPtr<UCameraAssetInterfaceParameter> Item,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0110.md#sym-109565)

<a id="sym-110860"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 64 · prototype

```
TSharedPtr<SWidget> UE::Cameras::SCameraAssetInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening()
```

[Разбор связанной реализации](symbols-0110.md#sym-109566)

<a id="sym-110861"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnAddInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 66 · prototype

```
FReply UE::Cameras::SCameraAssetInterfaceParametersPanel::OnAddInterfaceParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109567)

<a id="sym-110862"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 67 · prototype

```
FReply UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109568)

<a id="sym-110863"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnRenameInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 69 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnRenameInterfaceParameter(TObjectPtr<UCameraAssetInterfaceParameter> Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109569)

<a id="sym-110864"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 70 · prototype

```
void UE::Cameras::SCameraAssetInterfaceParametersPanel::OnDeleteInterfaceParameter(TObjectPtr<UCameraAssetInterfaceParameter> Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109570)

<a id="sym-110865"></a>

## UE::Cameras::SCameraAssetInterfaceParametersPanel::GetNewParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraAssetInterfaceParametersPanel.h, строка 72 · prototype

```
FString UE::Cameras::SCameraAssetInterfaceParametersPanel::GetNewParameterName()
```

[Разбор связанной реализации](symbols-0110.md#sym-109571)

<a id="sym-110866"></a>

## SCameraNodeGraphEditor::OnDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraNodeGraphEditor.h, строка 13 · prototype

```
FReply SCameraNodeGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109574)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-110867"></a>

## SCameraNodeGraphEditor::OnDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraNodeGraphEditor.h, строка 14 · prototype

```
FReply SCameraNodeGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109575)

<a id="sym-110868"></a>

## SCameraNodeGraphNode::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraNodeGraphNode.h, строка 11 · function

```
SCameraNodeGraphNode::SLATE_BEGIN_ARGS(SCameraNodeGraphNode)
```

AST · строки 11–13

```
12 Инициализирует — : _GraphNode(nullptr)
13 Пустое тело функции.
```

<a id="sym-110869"></a>

## SCameraNodeGraphNode::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraNodeGraphNode.h, строка 14 · prototype

```
SCameraNodeGraphNode::SLATE_ARGUMENT(UObjectTreeGraphNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-110870"></a>

## SCameraNodeGraphNode::CreatePinWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraNodeGraphNode.h, строка 22 · prototype

```
TSharedPtr<SGraphPin> SCameraNodeGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109577)

Комментарий исходника

```
SGraphNode interface.
```

<a id="sym-110871"></a>

## SCameraObjectInterfaceParameterGraphNode::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParameterGraphNode.h, строка 16 · function

```
SCameraObjectInterfaceParameterGraphNode::SLATE_BEGIN_ARGS(SCameraObjectInterfaceParameterGraphNode)
```

AST · строки 16–18

```
17 Инициализирует — : _GraphNode(nullptr)
18 Пустое тело функции.
```

<a id="sym-110872"></a>

## SCameraObjectInterfaceParameterGraphNode::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParameterGraphNode.h, строка 19 · prototype

```
SCameraObjectInterfaceParameterGraphNode::SLATE_ARGUMENT(UCameraObjectInterfaceParameterGraphNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-110873"></a>

## SCameraObjectInterfaceParameterGraphNode::UpdateGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParameterGraphNode.h, строка 27 · prototype

```
void SCameraObjectInterfaceParameterGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109579)

Комментарий исходника

```
SGraphNode interface.
```

<a id="sym-110874"></a>

## SCameraObjectInterfaceParameterGraphNode::GetShadowBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParameterGraphNode.h, строка 28 · prototype

```
const FSlateBrush * SCameraObjectInterfaceParameterGraphNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109580)

<a id="sym-110875"></a>

## SCameraObjectInterfaceParameterGraphNode::CreatePinWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParameterGraphNode.h, строка 29 · prototype

```
TSharedPtr<SGraphPin> SCameraObjectInterfaceParameterGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109581)

<a id="sym-110876"></a>

## SCameraObjectInterfaceParameterGraphNode::GetInterfaceParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParameterGraphNode.h, строка 33 · prototype

```
FText SCameraObjectInterfaceParameterGraphNode::GetInterfaceParameterName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109582)

<a id="sym-110877"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 37 · function

```
UE::Cameras::SCameraObjectInterfaceParametersPanel::SLATE_BEGIN_ARGS(SCameraObjectInterfaceParametersPanel)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-110878"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 39 · prototype

```
UE::Cameras::SCameraObjectInterfaceParametersPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-110879"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::RequestListRefresh

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 44 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0110.md#sym-109605)

Комментарий исходника

```
Refresh the lists of parameters.
```

<a id="sym-110880"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::RenameSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 47 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::RenameSelectedParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109606)

Комментарий исходника

```
Rename the selected parameter in the focused panel.
```

<a id="sym-110881"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::DeleteSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 50 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::DeleteSelectedParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109607)

Комментарий исходника

```
Delete the selected parameter in the focused panel.
```

<a id="sym-110882"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 55 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109608)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-110883"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnCameraObjectInterfaceChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 58 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnCameraObjectInterfaceChanged()
```

[Разбор связанной реализации](symbols-0110.md#sym-109629)

Комментарий исходника

```
ICameraObjectEventHandler interface.
```

<a id="sym-110884"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateBlendableParameterRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 62 · prototype

```
TSharedRef<ITableRow> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateBlendableParameterRow(TObjectPtr<UCameraObjectInterfaceBlendableParameter> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109609)

<a id="sym-110885"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateDataParameterRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 63 · prototype

```
TSharedRef<ITableRow> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnGenerateDataParameterRow(TObjectPtr<UCameraObjectInterfaceDataParameter> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109610)

<a id="sym-110886"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 65 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableSelectionChanged(TObjectPtr<UCameraObjectInterfaceBlendableParameter> Item,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0110.md#sym-109611)

<a id="sym-110887"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 66 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterSelectionChanged(TObjectPtr<UCameraObjectInterfaceDataParameter> Item,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0110.md#sym-109612)

<a id="sym-110888"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 68 · prototype

```
TSharedPtr<SWidget> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnBlendableParameterContextMenuOpening()
```

[Разбор связанной реализации](symbols-0110.md#sym-109613)

<a id="sym-110889"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 69 · prototype

```
TSharedPtr<SWidget> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDataParameterContextMenuOpening()
```

[Разбор связанной реализации](symbols-0110.md#sym-109614)

<a id="sym-110890"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnSearchInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 71 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnSearchInterfaceParameter(TObjectPtr<UCameraObjectInterfaceParameterBase> Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109615)

<a id="sym-110891"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 74 · prototype

```
TSharedPtr<SWidget> UE::Cameras::SCameraObjectInterfaceParametersPanel::OnInterfaceParameterContextMenuOpening(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView,TObjectPtr<ItemType> Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109616)

<a id="sym-110892"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 77 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView,TObjectPtr<ItemType> Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109617)

<a id="sym-110893"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 80 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView,TObjectPtr<ItemType> Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109618)

<a id="sym-110894"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 84 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView)
```

[Разбор связанной реализации](symbols-0110.md#sym-109619)

<a id="sym-110895"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 86 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedInterfaceParameter(TSharedPtr<SListView<TObjectPtr<ItemType>>> ListView)
```

[Разбор связанной реализации](symbols-0110.md#sym-109620)

<a id="sym-110896"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 88 · prototype

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddBlendableParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109621)

<a id="sym-110897"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 89 · prototype

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnAddDataParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109622)

<a id="sym-110898"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 91 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedBlendableParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109623)

<a id="sym-110899"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 92 · prototype

```
void UE::Cameras::SCameraObjectInterfaceParametersPanel::OnRenameSelectedDataParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109624)

<a id="sym-110900"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 94 · prototype

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedBlendableParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109625)

<a id="sym-110901"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 95 · prototype

```
FReply UE::Cameras::SCameraObjectInterfaceParametersPanel::OnDeleteSelectedDataParameter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109626)

<a id="sym-110902"></a>

## UE::Cameras::SCameraObjectInterfaceParametersPanel::GetNewParameterName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 97 · prototype

```
FString UE::Cameras::SCameraObjectInterfaceParametersPanel::GetNewParameterName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109627)

<a id="sym-110903"></a>

## UEdGraphSchema_CameraNodeK2::SupportsPinTypeContainer

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraObjectInterfaceParametersPanel.h, строка 122 · function

```
bool UEdGraphSchema_CameraNodeK2::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

AST · строки 122–129

```
124 Если (ContainerType == EPinContainerType::None || ContainerType == EPinContainerType::Array)
126   Возвращает Super::SupportsPinTypeContainer(SchemaAction, PinType, ContainerType)
128 Возвращает false
```

<a id="sym-110904"></a>

## UE::Cameras::SCameraRigAssetEditor::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 44 · function

```
UE::Cameras::SCameraRigAssetEditor::SLATE_BEGIN_ARGS(SCameraRigAssetEditor)
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-110905"></a>

## UE::Cameras::SCameraRigAssetEditor::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 47 · prototype

```
UE::Cameras::SCameraRigAssetEditor::SLATE_ARGUMENT(TObjectPtr<UCameraRigAsset>,CameraRigAsset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The camera rig asset to edit.
```

<a id="sym-110906"></a>

## UE::Cameras::SCameraRigAssetEditor::~SCameraRigAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 55 · prototype

```
UE::Cameras::SCameraRigAssetEditor::~SCameraRigAssetEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109631)

<a id="sym-110907"></a>

## UE::Cameras::SCameraRigAssetEditor::SetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 57 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::SetCameraRigAsset(UCameraRigAsset * InCameraRig)
```

[Разбор связанной реализации](symbols-0110.md#sym-109632)

<a id="sym-110908"></a>

## UE::Cameras::SCameraRigAssetEditor::GetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 62 · prototype

```
ECameraRigAssetEditorMode UE::Cameras::SCameraRigAssetEditor::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109637)

Комментарий исходника

```
Gets the current editor mode.
```

<a id="sym-110909"></a>

## UE::Cameras::SCameraRigAssetEditor::IsEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 64 · prototype

```
bool UE::Cameras::SCameraRigAssetEditor::IsEditorMode(ECameraRigAssetEditorMode InMode) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109638)

Комментарий исходника

```
Checks if the editor is in the current mode.
```

<a id="sym-110910"></a>

## UE::Cameras::SCameraRigAssetEditor::SetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 66 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::SetEditorMode(ECameraRigAssetEditorMode InMode)
```

[Разбор связанной реализации](symbols-0110.md#sym-109639)

Комментарий исходника

```
Changes the editor's current mode.
```

<a id="sym-110911"></a>

## UE::Cameras::SCameraRigAssetEditor::GetGraphs

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 69 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::GetGraphs(TArray<UEdGraph * > & OutGraphs) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109641)

Комментарий исходника

```
Gets both the node hierarchy and transition graphs.
```

<a id="sym-110912"></a>

## UE::Cameras::SCameraRigAssetEditor::GetFocusedGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 72 · prototype

```
UEdGraph * UE::Cameras::SCameraRigAssetEditor::GetFocusedGraph() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109642)

Комментарий исходника

```
Gets the graph for the current mode.
```

<a id="sym-110913"></a>

## UE::Cameras::SCameraRigAssetEditor::GetFocusedGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 74 · prototype

```
const FObjectTreeGraphConfig & UE::Cameras::SCameraRigAssetEditor::GetFocusedGraphConfig() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109643)

Комментарий исходника

```
Gets the graph configuration for the current mode.
```

<a id="sym-110914"></a>

## UE::Cameras::SCameraRigAssetEditor::FocusHome

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 77 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::FocusHome()
```

[Разбор связанной реализации](symbols-0110.md#sym-109644)

Комментарий исходника

```
Focuses the current graph to the root object node.
```

<a id="sym-110915"></a>

## UE::Cameras::SCameraRigAssetEditor::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 79 · prototype

```
bool UE::Cameras::SCameraRigAssetEditor::JumpToNode(UEdGraphNode * InNode,FName InPinName=NAME_None)
```

[Разбор связанной реализации](symbols-0110.md#sym-109645)

Комментарий исходника

```
Jumps to a node.
```

<a id="sym-110916"></a>

## UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 81 · prototype

```
bool UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode(UObject * InObject)
```

[Разбор связанной реализации](symbols-0110.md#sym-109646)

Комментарий исходника

```
Finds a node for the given object and, if so, jumps to it.
```

<a id="sym-110917"></a>

## UE::Cameras::SCameraRigAssetEditor::AddOnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 84 · prototype

```
FDelegateHandle UE::Cameras::SCameraRigAssetEditor::AddOnAnyGraphChanged(FOnGraphChanged::FDelegate InAddDelegate)
```

[Разбор связанной реализации](symbols-0110.md#sym-109651)

Комментарий исходника

```
Adds a callback that will be invoked when a graph editor is changed.
```

<a id="sym-110918"></a>

## UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 86 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged(FDelegateHandle InDelegateHandle)
```

[Разбор связанной реализации](symbols-0110.md#sym-109652)

Комментарий исходника

```
Removes a previous added callback.
```

<a id="sym-110919"></a>

## UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 88 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::RemoveOnAnyGraphChanged(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0110.md#sym-109653)

Комментарий исходника

```
Removes a previous added callback.
```

<a id="sym-110920"></a>

## UE::Cameras::SCameraRigAssetEditor::CreateGraphEditors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 92 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::CreateGraphEditors()
```

[Разбор связанной реализации](symbols-0110.md#sym-109633)

<a id="sym-110921"></a>

## UE::Cameras::SCameraRigAssetEditor::CreateNodeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 93 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::CreateNodeGraphEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109634)

<a id="sym-110922"></a>

## UE::Cameras::SCameraRigAssetEditor::CreateTransitionGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 94 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::CreateTransitionGraphEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109635)

<a id="sym-110923"></a>

## UE::Cameras::SCameraRigAssetEditor::DiscardGraphEditors

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 95 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::DiscardGraphEditors()
```

[Разбор связанной реализации](symbols-0110.md#sym-109636)

<a id="sym-110924"></a>

## UE::Cameras::SCameraRigAssetEditor::SetEditorModeImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 97 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::SetEditorModeImpl(ECameraRigAssetEditorMode InMode,bool bForceSet)
```

[Разбор связанной реализации](symbols-0110.md#sym-109640)

<a id="sym-110925"></a>

## UE::Cameras::SCameraRigAssetEditor::OnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 99 · prototype

```
void UE::Cameras::SCameraRigAssetEditor::OnGraphChanged(const FEdGraphEditAction & InEditAction)
```

[Разбор связанной реализации](symbols-0110.md#sym-109650)

<a id="sym-110926"></a>

## UE::Cameras::SCameraRigAssetEditor::GetCameraRigAssetName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 101 · prototype

```
FText UE::Cameras::SCameraRigAssetEditor::GetCameraRigAssetName(UObjectTreeGraph * ForGraph) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109648)

<a id="sym-110927"></a>

## UE::Cameras::SCameraRigAssetEditor::IsGraphEditorEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 102 · prototype

```
bool UE::Cameras::SCameraRigAssetEditor::IsGraphEditorEnabled() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109649)

<a id="sym-110928"></a>

## UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigAssetEditor.h, строка 104 · prototype

```
bool UE::Cameras::SCameraRigAssetEditor::FindAndJumpToObjectNode(UObject * InObject,ECameraRigAssetEditorMode InEditorMode)
```

[Разбор связанной реализации](symbols-0110.md#sym-109647)

<a id="sym-110929"></a>

## UE::Cameras::SCameraRigTransitionEditor::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 34 · function

```
UE::Cameras::SCameraRigTransitionEditor::SLATE_BEGIN_ARGS(SCameraRigTransitionEditor)
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-110930"></a>

## UE::Cameras::SCameraRigTransitionEditor::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 37 · prototype

```
UE::Cameras::SCameraRigTransitionEditor::SLATE_ARGUMENT(UObject *,TransitionOwner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The object owning the transitions.
```

<a id="sym-110931"></a>

## UE::Cameras::SCameraRigTransitionEditor::~SCameraRigTransitionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 49 · prototype

```
UE::Cameras::SCameraRigTransitionEditor::~SCameraRigTransitionEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109655)

<a id="sym-110932"></a>

## UE::Cameras::SCameraRigTransitionEditor::SetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 52 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::SetTransitionOwner(UObject * InTransitionOwner)
```

[Разбор связанной реализации](symbols-0110.md#sym-109656)

Комментарий исходника

```
Sets the asset being edited for transitions.
```

<a id="sym-110933"></a>

## UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 57 · prototype

```
UEdGraph * UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraph() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109663)

Комментарий исходника

```
Gets the transition graph.
```

<a id="sym-110934"></a>

## UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 59 · prototype

```
const FObjectTreeGraphConfig & UE::Cameras::SCameraRigTransitionEditor::GetTransitionGraphConfig() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109664)

Комментарий исходника

```
Gets the transition graph configuration.
```

<a id="sym-110935"></a>

## UE::Cameras::SCameraRigTransitionEditor::FocusHome

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 62 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::FocusHome()
```

[Разбор связанной реализации](symbols-0110.md#sym-109665)

Комментарий исходника

```
Focuses the current graph to the root object node.
```

<a id="sym-110936"></a>

## UE::Cameras::SCameraRigTransitionEditor::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 64 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::JumpToNode(UEdGraphNode * InGraphNode,FName InPinName=NAME_None)
```

[Разбор связанной реализации](symbols-0110.md#sym-109666)

Комментарий исходника

```
Jumps the current graph to the given node.
```

<a id="sym-110937"></a>

## UE::Cameras::SCameraRigTransitionEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 66 · prototype

```
bool UE::Cameras::SCameraRigTransitionEditor::FindAndJumpToObjectNode(UObject * InObject)
```

[Разбор связанной реализации](symbols-0110.md#sym-109667)

Комментарий исходника

```
Finds a node for the given object and, if so, jumps to it.
```

<a id="sym-110938"></a>

## UE::Cameras::SCameraRigTransitionEditor::AddOnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 69 · prototype

```
FDelegateHandle UE::Cameras::SCameraRigTransitionEditor::AddOnGraphChanged(FOnGraphChanged::FDelegate InAddDelegate)
```

[Разбор связанной реализации](symbols-0110.md#sym-109660)

Комментарий исходника

```
Adds a callback that will be invoked when the editor is changed.
```

<a id="sym-110939"></a>

## UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 71 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged(FDelegateHandle InDelegateHandle)
```

[Разбор связанной реализации](symbols-0110.md#sym-109661)

Комментарий исходника

```
Removes a previous added callback.
```

<a id="sym-110940"></a>

## UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 73 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::RemoveOnGraphChanged(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0110.md#sym-109662)

Комментарий исходника

```
Removes a previous added callback.
```

<a id="sym-110941"></a>

## UE::Cameras::SCameraRigTransitionEditor::CreateTransitionGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 77 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::CreateTransitionGraphEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109657)

<a id="sym-110942"></a>

## UE::Cameras::SCameraRigTransitionEditor::DiscardTransitionGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 78 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::DiscardTransitionGraphEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109658)

<a id="sym-110943"></a>

## UE::Cameras::SCameraRigTransitionEditor::OnGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 80 · prototype

```
void UE::Cameras::SCameraRigTransitionEditor::OnGraphChanged(const FEdGraphEditAction & InEditAction)
```

[Разбор связанной реализации](symbols-0110.md#sym-109659)

<a id="sym-110944"></a>

## UE::Cameras::SCameraRigTransitionEditor::GetTransitionOwnerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraRigTransitionEditor.h, строка 82 · prototype

```
FText UE::Cameras::SCameraRigTransitionEditor::GetTransitionOwnerName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109668)

<a id="sym-110945"></a>

## UE::Cameras::SCameraVariableCollectionEditor::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 31 · function

```
UE::Cameras::SCameraVariableCollectionEditor::SLATE_BEGIN_ARGS(SCameraVariableCollectionEditor)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-110946"></a>

## UE::Cameras::SCameraVariableCollectionEditor::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 34 · prototype

```
UE::Cameras::SCameraVariableCollectionEditor::SLATE_ARGUMENT(TObjectPtr<UCameraVariableCollection>,VariableCollection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The camera variable collection to edit.
```

<a id="sym-110947"></a>

## UE::Cameras::SCameraVariableCollectionEditor::~SCameraVariableCollectionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 44 · prototype

```
UE::Cameras::SCameraVariableCollectionEditor::~SCameraVariableCollectionEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109687)

<a id="sym-110948"></a>

## UE::Cameras::SCameraVariableCollectionEditor::GetSelectedVariables

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 49 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::GetSelectedVariables(TArray<UCameraVariableAsset * > & OutSelection) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109688)

Комментарий исходника

```
Gets the selected variables in the list view.
```

<a id="sym-110949"></a>

## UE::Cameras::SCameraVariableCollectionEditor::SelectVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 52 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::SelectVariable(UCameraVariableAsset * InItem)
```

[Разбор связанной реализации](symbols-0110.md#sym-109689)

Комментарий исходника

```
Selects the given variable if it is in the list view.
```

<a id="sym-110950"></a>

## UE::Cameras::SCameraVariableCollectionEditor::RequestRenameVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 55 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::RequestRenameVariable(UCameraVariableAsset * InItem,FSimpleDelegate InOnRenamedItem)
```

[Разбор связанной реализации](symbols-0110.md#sym-109690)

Комментарий исходника

```
Enter editing mode for the given variable's name.
```

<a id="sym-110951"></a>

## UE::Cameras::SCameraVariableCollectionEditor::RequestRenameSelectedVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 58 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::RequestRenameSelectedVariable()
```

[Разбор связанной реализации](symbols-0110.md#sym-109691)

Комментарий исходника

```
Enter editing mode for the first currently selected variable's name.
```

<a id="sym-110952"></a>

## UE::Cameras::SCameraVariableCollectionEditor::RequestListRefresh

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 61 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0110.md#sym-109692)

Комментарий исходника

```
Requests that the list view be refreshed by the next tick.
```

<a id="sym-110953"></a>

## UE::Cameras::SCameraVariableCollectionEditor::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 66 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109693)

Комментарий исходника

```
~ SWidget interface.
```

<a id="sym-110954"></a>

## UE::Cameras::SCameraVariableCollectionEditor::UpdateFilteredItemSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 70 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::UpdateFilteredItemSource()
```

[Разбор связанной реализации](symbols-0110.md#sym-109694)

<a id="sym-110955"></a>

## UE::Cameras::SCameraVariableCollectionEditor::SetDetailsViewObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 71 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::SetDetailsViewObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109695)

<a id="sym-110956"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListGenerateRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 73 · prototype

```
TSharedRef<ITableRow> UE::Cameras::SCameraVariableCollectionEditor::OnListGenerateRow(UCameraVariableAsset * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109696)

<a id="sym-110957"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListSectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 74 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::OnListSectionChanged(UCameraVariableAsset * Item,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109697)

<a id="sym-110958"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListItemScrolledIntoView

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 75 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::OnListItemScrolledIntoView(UCameraVariableAsset * Item,const TSharedPtr<ITableRow> & ItemWidget)
```

[Разбор связанной реализации](symbols-0110.md#sym-109698)

<a id="sym-110959"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnListContextMenuOpening

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 76 · prototype

```
TSharedPtr<SWidget> UE::Cameras::SCameraVariableCollectionEditor::OnListContextMenuOpening()
```

[Разбор связанной реализации](symbols-0110.md#sym-109699)

<a id="sym-110960"></a>

## UE::Cameras::SCameraVariableCollectionEditor::GetEntryStrings

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 78 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::GetEntryStrings(const UCameraVariableAsset * InItem,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0110.md#sym-109700)

<a id="sym-110961"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 79 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0110.md#sym-109701)

<a id="sym-110962"></a>

## UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 80 · prototype

```
void UE::Cameras::SCameraVariableCollectionEditor::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0110.md#sym-109702)

<a id="sym-110963"></a>

## UE::Cameras::SCameraVariableCollectionEditor::GetHighlightText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableCollectionEditor.h, строка 81 · prototype

```
FText UE::Cameras::SCameraVariableCollectionEditor::GetHighlightText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109703)

<a id="sym-110964"></a>

## UE::Cameras::SCameraVariableNameGraphPin::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 23 · function

```
UE::Cameras::SCameraVariableNameGraphPin::SLATE_BEGIN_ARGS(SCameraVariableNameGraphPin)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-110965"></a>

## UE::Cameras::SCameraVariableNameGraphPin::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 25 · prototype

```
UE::Cameras::SCameraVariableNameGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-110966"></a>

## UE::Cameras::SCameraVariableNameGraphPin::GetDefaultValueWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::Cameras::SCameraVariableNameGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0110.md#sym-109705)

Комментарий исходника

```
SGraphPin interface.
```

<a id="sym-110967"></a>

## UE::Cameras::SCameraVariableNameGraphPin::DoesWidgetHandleSettingEditingEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 33 · prototype

```
bool UE::Cameras::SCameraVariableNameGraphPin::DoesWidgetHandleSettingEditingEnabled() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109706)

<a id="sym-110968"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetComboForeground

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 44 · prototype

```
FSlateColor UE::Cameras::SCameraVariableNameGraphPin::OnGetComboForeground() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109707)

<a id="sym-110969"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetForeground

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 45 · prototype

```
FSlateColor UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetForeground() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109708)

<a id="sym-110970"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetBackground

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 46 · prototype

```
FSlateColor UE::Cameras::SCameraVariableNameGraphPin::OnGetWidgetBackground() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109709)

<a id="sym-110971"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetSelectedCameraVariableName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 48 · prototype

```
FText UE::Cameras::SCameraVariableNameGraphPin::OnGetSelectedCameraVariableName() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109710)

<a id="sym-110972"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnGetCameraVariablePickerToolTipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 49 · prototype

```
FText UE::Cameras::SCameraVariableNameGraphPin::OnGetCameraVariablePickerToolTipText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109711)

<a id="sym-110973"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnBuildCameraVariablePicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::Cameras::SCameraVariableNameGraphPin::OnBuildCameraVariablePicker() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109712)

<a id="sym-110974"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnPickerAssetSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 51 · prototype

```
void UE::Cameras::SCameraVariableNameGraphPin::OnPickerAssetSelected(UCameraVariableAsset * SelectedItem) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109713)

<a id="sym-110975"></a>

## UE::Cameras::SCameraVariableNameGraphPin::OnResetButtonClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 53 · prototype

```
FReply UE::Cameras::SCameraVariableNameGraphPin::OnResetButtonClicked()
```

[Разбор связанной реализации](symbols-0110.md#sym-109714)

<a id="sym-110976"></a>

## UE::Cameras::SCameraVariableNameGraphPin::SetCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SCameraVariableNameGraphPin.h, строка 55 · prototype

```
void UE::Cameras::SCameraVariableNameGraphPin::SetCameraVariable(UCameraVariableAsset * SelectedCameraVariable) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109715)

<a id="sym-110977"></a>

## FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 50 · prototype

```
FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult(const FText & InCustomText)
```

[Разбор связанной реализации](symbols-0110.md#sym-109734)

Комментарий исходника

```
Creates a new result with a custom text.
```

<a id="sym-110978"></a>

## FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 52 · prototype

```
FFindInObjectTreeGraphResult::FFindInObjectTreeGraphResult(TSharedPtr<FFindInObjectTreeGraphResult> & InParent,UEdGraphNode * InNode,FName PinName=NAME_None)
```

[Разбор связанной реализации](symbols-0110.md#sym-109735)

Комментарий исходника

```
Creates a new result referring to an object, under a parent result.
```

<a id="sym-110979"></a>

## FFindInObjectTreeGraphResult::GetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 58 · prototype

```
TSharedRef<SWidget> FFindInObjectTreeGraphResult::GetIcon() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109736)

Комментарий исходника

```
Gets the icon for this result.
```

<a id="sym-110980"></a>

## FFindInObjectTreeGraphResult::GetCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 60 · prototype

```
FText FFindInObjectTreeGraphResult::GetCategory() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109737)

Комментарий исходника

```
Gets the category for this result.
```

<a id="sym-110981"></a>

## FFindInObjectTreeGraphResult::GetText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 62 · prototype

```
FText FFindInObjectTreeGraphResult::GetText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109738)

Комментарий исходника

```
Gets the display text for this result.
```

<a id="sym-110982"></a>

## FFindInObjectTreeGraphResult::GetCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 64 · prototype

```
FText FFindInObjectTreeGraphResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109739)

Комментарий исходника

```
Gets the comment text for this result.
```

<a id="sym-110983"></a>

## FFindInObjectTreeGraphResult::OnClick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 67 · prototype

```
FReply FFindInObjectTreeGraphResult::OnClick(TSharedRef<SFindInObjectTreeGraph> FindInObjectTreeGraph)
```

[Разбор связанной реализации](symbols-0110.md#sym-109740)

Комментарий исходника

```
Go to the graph node, pin, etc.
```

<a id="sym-110984"></a>

## SFindInObjectTreeGraph::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 77 · prototype

```
SFindInObjectTreeGraph::DECLARE_DELEGATE_OneParam(FOnGetGraphsToSearch,TArray<FFindInObjectTreeGraphSource> &)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetGraphsToSearch,TArray<FFindInObjectTreeGraphSource> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-110985"></a>

## SFindInObjectTreeGraph::DECLARE_DELEGATE_TwoParams

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 78 · prototype

```
SFindInObjectTreeGraph::DECLARE_DELEGATE_TwoParams(FOnJumpToNodeRequested,UEdGraphNode *,FName)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnJumpToNodeRequested,UEdGraphNode *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-110986"></a>

## SFindInObjectTreeGraph::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 80 · function

```
SFindInObjectTreeGraph::SLATE_BEGIN_ARGS(SFindInObjectTreeGraph)
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-110987"></a>

## SFindInObjectTreeGraph::SLATE_EVENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 83 · prototype

```
SFindInObjectTreeGraph::SLATE_EVENT(FOnGetGraphsToSearch,OnGetGraphsToSearch)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
The callback to get the graphs to search.
```

<a id="sym-110988"></a>

## SFindInObjectTreeGraph::FocusSearchEditBox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 90 · prototype

```
void SFindInObjectTreeGraph::FocusSearchEditBox()
```

[Разбор связанной реализации](symbols-0110.md#sym-109742)

<a id="sym-110989"></a>

## SFindInObjectTreeGraph::Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 92 · prototype

```
void SFindInObjectTreeGraph::Search(const FString & InSearchQuery)
```

[Разбор связанной реализации](symbols-0110.md#sym-109743)

<a id="sym-110990"></a>

## SFindInObjectTreeGraph::OnSearchTextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 99 · prototype

```
void SFindInObjectTreeGraph::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0110.md#sym-109744)

<a id="sym-110991"></a>

## SFindInObjectTreeGraph::OnSearchTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 100 · prototype

```
void SFindInObjectTreeGraph::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0110.md#sym-109745)

<a id="sym-110992"></a>

## SFindInObjectTreeGraph::OnResultTreeViewGenerateRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 102 · prototype

```
TSharedRef<ITableRow> SFindInObjectTreeGraph::OnResultTreeViewGenerateRow(FResultPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109746)

<a id="sym-110993"></a>

## SFindInObjectTreeGraph::OnResultTreeViewGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 103 · prototype

```
void SFindInObjectTreeGraph::OnResultTreeViewGetChildren(FResultPtr InItem,TArray<FResultPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0110.md#sym-109747)

<a id="sym-110994"></a>

## SFindInObjectTreeGraph::OnResultTreeViewSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 104 · prototype

```
void SFindInObjectTreeGraph::OnResultTreeViewSelectionChanged(FResultPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0110.md#sym-109748)

<a id="sym-110995"></a>

## SFindInObjectTreeGraph::OnResultTreeViewMouseButtonDoubleClick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 105 · prototype

```
void SFindInObjectTreeGraph::OnResultTreeViewMouseButtonDoubleClick(FResultPtr Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109749)

<a id="sym-110996"></a>

## SFindInObjectTreeGraph::StartSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SFindInObjectTreeGraph.h, строка 109 · prototype

```
void SFindInObjectTreeGraph::StartSearch()
```

[Разбор связанной реализации](symbols-0110.md#sym-109750)

<a id="sym-110997"></a>

## SObjectTreeGraphCommentNode::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphCommentNode.h, строка 17 · function

```
SObjectTreeGraphCommentNode::SLATE_BEGIN_ARGS(SObjectTreeGraphCommentNode)
```

AST · строки 17–19

```
18 Инициализирует — : _GraphNode(nullptr)
19 Пустое тело функции.
```

<a id="sym-110998"></a>

## SObjectTreeGraphCommentNode::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphCommentNode.h, строка 20 · prototype

```
SObjectTreeGraphCommentNode::SLATE_ARGUMENT(UObjectTreeGraphCommentNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-110999"></a>

## SObjectTreeGraphCommentNode::GetObjectGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphCommentNode.h, строка 25 · function

```
UObjectTreeGraphCommentNode * SObjectTreeGraphCommentNode::GetObjectGraphNode() const
```

AST · строки 25–25

```
25 Возвращает ObjectGraphNode
```

<a id="sym-111000"></a>

## SObjectTreeGraphCommentNode::MoveTo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphCommentNode.h, строка 30 · prototype

```
void SObjectTreeGraphCommentNode::MoveTo(const FSlateCompatVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0110.md#sym-109753)

Комментарий исходника

```
SNodePanel::SNode interface.
```

