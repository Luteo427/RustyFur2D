# Записи 1116001–1117000

[По модулям](README.md) · [Предыдущий том](symbols-1116.md) · [Следующий том](symbols-1118.md)

<a id="sym-1116001"></a>

## UThumbnailManager::TryGet

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 224 · prototype

```
UThumbnailManager * UThumbnailManager::TryGet()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134268)

Комментарий исходника

```
Returns the thumbnail manager if it exists
```

<a id="sym-1116002"></a>

## UThumbnailManager::CaptureProjectThumbnail

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 227 · prototype

```
bool UThumbnailManager::CaptureProjectThumbnail(FViewport * Viewport,const FString & OutputFilename,bool bUseSCCIfPossible)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134270)

Комментарий исходника

```
Writes out a png of what is currently in the specified viewport, scaled appropriately
```

<a id="sym-1116003"></a>

## UThumbnailManager::InitializeRenderTypeArray

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 233 · prototype

```
void UThumbnailManager::InitializeRenderTypeArray(TArray<struct FThumbnailRenderingInfo> & ThumbnailRendererTypes)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134260)

Комментарий исходника

```
Fixes up any classes that need to be loaded in the thumbnail types per-map type
```

<a id="sym-1116004"></a>

## UThumbnailManager::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 235 · prototype

```
void UThumbnailManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134261)

<a id="sym-1116005"></a>

## UThumbnailManager::SetupCheckerboardTexture

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 239 · prototype

```
void UThumbnailManager::SetupCheckerboardTexture()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134269)

Комментарий исходника

```
Initialize the checkerboard texture for texture thumbnails
```

<a id="sym-1116006"></a>

## UThumbnailManager::OnObjectPropertyChanged

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 242 · prototype

```
void UThumbnailManager::OnObjectPropertyChanged(UObject * Asset,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134271)

Комментарий исходника

```
Handler for when an object is edited. Used to dirty its thumbnail.
```

<a id="sym-1116007"></a>

## UThumbnailManager::OnActorPostEditMove

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 245 · prototype

```
void UThumbnailManager::OnActorPostEditMove(AActor * Actor)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134272)

Комментарий исходника

```
Handler for when an actor is moved in a level. Used to update world asset thumbnails.
```

<a id="sym-1116008"></a>

## UThumbnailManager::DirtyThumbnailForObject

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailManager.h, строка 248 · prototype

```
void UThumbnailManager::DirtyThumbnailForObject(UObject * ObjectBeingModified)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134273)

Комментарий исходника

```
Handler to dirty cached thumbnails in packages to make sure they are re-rendered later
```

<a id="sym-1116009"></a>

## UThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailRenderer.h, строка 43 · function

```
bool UThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1116010"></a>

## UThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailRenderer.h, строка 53 · prototype

```
void UThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1116011"></a>

## UThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailRenderer.h, строка 67 · prototype

```
void UThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * Viewport,FCanvas * Canvas,bool bAdditionalViewFamily)
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1116012"></a>

## UThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailRenderer.h, строка 79 · function

```
EThumbnailRenderFrequency UThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 79–79

```
79 Возвращает EThumbnailRenderFrequency::Realtime
```

<a id="sym-1116013"></a>

## UThumbnailRenderer::RenderViewFamily

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailRenderer.h, строка 83 · prototype

```
void UThumbnailRenderer::RenderViewFamily(FCanvas * Canvas,class FSceneViewFamily * ViewFamily,class FSceneView * View)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134400)

Комментарий исходника

```
Renders the thumbnail's view family.
```

<a id="sym-1116014"></a>

## UThumbnailRenderer::GetTime

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ThumbnailRenderer.h, строка 85 · prototype

```
struct:FGameTime UThumbnailRenderer::GetTime()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134401)

<a id="sym-1116015"></a>

## UToonProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ToonProfileRenderer.h, строка 24 · prototype

```
void UToonProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134403)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1116016"></a>

## UToonProfileRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ToonProfileRenderer.h, строка 25 · prototype

```
void UToonProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134404)

<a id="sym-1116017"></a>

## UToonProfileRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ToonProfileRenderer.h, строка 26 · prototype

```
bool UToonProfileRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134405)

<a id="sym-1116018"></a>

## UToonProfileRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Classes/ThumbnailRendering/ToonProfileRenderer.h, строка 27 · prototype

```
EThumbnailRenderFrequency UToonProfileRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134406)

<a id="sym-1116019"></a>

## UVolumeTextureThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/VolumeTextureThumbnailRenderer.h, строка 26 · prototype

```
void UVolumeTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134414)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1116020"></a>

## UVolumeTextureThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Classes/ThumbnailRendering/VolumeTextureThumbnailRenderer.h, строка 30 · prototype

```
void UVolumeTextureThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134415)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1116021"></a>

## UWorldThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Classes/ThumbnailRendering/WorldThumbnailRenderer.h, строка 25 · prototype

```
bool UWorldThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134418)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-1116022"></a>

## UWorldThumbnailRenderer::Draw

Source/Editor/UnrealEd/Classes/ThumbnailRendering/WorldThumbnailRenderer.h, строка 26 · prototype

```
void UWorldThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134419)

<a id="sym-1116023"></a>

## UWorldThumbnailRenderer::CreateView

Source/Editor/UnrealEd/Classes/ThumbnailRendering/WorldThumbnailRenderer.h, строка 31 · prototype

```
FSceneView * UWorldThumbnailRenderer::CreateView(UWorld * World,FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134420)

Комментарий исходника

```
Allocates then adds an FSceneView to the ViewFamily.
```

<a id="sym-1116024"></a>

## FStructVariableMetaData::FStructVariableMetaData

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 30 · prototype

```
UE_API FStructVariableMetaData::FStructVariableMetaData()
```

Комментарий исходника

```
This struct should never be instantiated
```

<a id="sym-1116025"></a>

## FStructVariableDescription::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 36 · prototype

```
FStructVariableDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1116026"></a>

## FStructVariableDescription::SetPinType

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 103 · prototype

```
bool FStructVariableDescription::SetPinType(const struct FEdGraphPinType & VarType)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135502)

<a id="sym-1116027"></a>

## FStructVariableDescription::ToPinType

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 105 · prototype

```
FEdGraphPinType FStructVariableDescription::ToPinType() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135503)

<a id="sym-1116028"></a>

## FStructVariableDescription::HasSameType

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 108 · prototype

```
bool FStructVariableDescription::HasSameType(const FStructVariableDescription & Other) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135504)

Комментарий исходника

```
Return true if it generates the same property.
```

<a id="sym-1116029"></a>

## FStructVariableDescription::PostSerialize

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 111 · prototype

```
void FStructVariableDescription::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135501)

Комментарий исходника

```
UE_DEPRECATED(4.17)
```

<a id="sym-1116030"></a>

## FStructVariableDescription::FStructVariableDescription

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 113 · function

```
FStructVariableDescription::FStructVariableDescription()
```

AST · строки 113–123

```
114 Инициализирует — : ContainerType(EPinContainerType::None) , bIsArray_DEPRECATED(false) , bIsSet_DEPRECATED(false) , bIsMap_DEPRECATED(false) , bInvalidMember(false) , bDontEditOnInstance(false) , bEnableSaveGame(false) , bEnableMultiLineText(false) , bEnable3dWidget(false)
123 Пустое тело функции.
```

<a id="sym-1116031"></a>

## UUserDefinedStructEditorData::FactoryTransactionAnnotation

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 157 · prototype

```
TSharedPtr<ITransactionObjectAnnotation> UUserDefinedStructEditorData::FactoryTransactionAnnotation(const ETransactionAnnotationCreationMode InCreationMode) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135517)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1116032"></a>

## UUserDefinedStructEditorData::Serialize

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 158 · prototype

```
void UUserDefinedStructEditorData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135508)

<a id="sym-1116033"></a>

## UUserDefinedStructEditorData::PostEditUndo

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 159 · prototype

```
void UUserDefinedStructEditorData::PostEditUndo()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135511)

<a id="sym-1116034"></a>

## UUserDefinedStructEditorData::PostEditUndo

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 160 · prototype

```
void UUserDefinedStructEditorData::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135518)

<a id="sym-1116035"></a>

## UUserDefinedStructEditorData::PostLoad

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 161 · prototype

```
void UUserDefinedStructEditorData::PostLoad()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135519)

<a id="sym-1116036"></a>

## UUserDefinedStructEditorData::PostLoadSubobjects

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 162 · prototype

```
void UUserDefinedStructEditorData::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135520)

<a id="sym-1116037"></a>

## UUserDefinedStructEditorData::PreSave

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 163 · prototype

```
void UUserDefinedStructEditorData::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135521)

<a id="sym-1116038"></a>

## UUserDefinedStructEditorData::PostUndo

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 167 · prototype

```
void UUserDefinedStructEditorData::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135509)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1116039"></a>

## UUserDefinedStructEditorData::PostRedo

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 168 · function

```
void UUserDefinedStructEditorData::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает PostUndo(bSuccess)
```

<a id="sym-1116040"></a>

## UUserDefinedStructEditorData::GenerateUniqueNameIdForMemberVariable

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 172 · prototype

```
uint32 UUserDefinedStructEditorData::GenerateUniqueNameIdForMemberVariable()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135506)

<a id="sym-1116041"></a>

## UUserDefinedStructEditorData::GetOwnerStruct

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 173 · prototype

```
UUserDefinedStruct * UUserDefinedStructEditorData::GetOwnerStruct() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135507)

<a id="sym-1116042"></a>

## UUserDefinedStructEditorData::GetDefaultInstance

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 175 · prototype

```
const uint8 * UUserDefinedStructEditorData::GetDefaultInstance() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135522)

<a id="sym-1116043"></a>

## UUserDefinedStructEditorData::RecreateDefaultInstance

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 176 · prototype

```
void UUserDefinedStructEditorData::RecreateDefaultInstance(FString * OutLog=nullptr)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135523)

<a id="sym-1116044"></a>

## UUserDefinedStructEditorData::ReinitializeDefaultInstance

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 177 · prototype

```
void UUserDefinedStructEditorData::ReinitializeDefaultInstance(FString * OutLog=nullptr)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135524)

<a id="sym-1116045"></a>

## UUserDefinedStructEditorData::CleanDefaultInstance

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 178 · prototype

```
void UUserDefinedStructEditorData::CleanDefaultInstance()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135525)

<a id="sym-1116046"></a>

## UUserDefinedStructEditorData::RefreshValuesFromDefaultInstance

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 179 · prototype

```
void UUserDefinedStructEditorData::RefreshValuesFromDefaultInstance()
```

[Разбор связанной реализации](symbols-1136.md#sym-1135526)

<a id="sym-1116047"></a>

## UUserDefinedStructEditorData::GetTooltip

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 181 · prototype

```
FString UUserDefinedStructEditorData::GetTooltip() const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135529)

<a id="sym-1116048"></a>

## UUserDefinedStructEditorData::FindProperty

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 182 · prototype

```
FProperty * UUserDefinedStructEditorData::FindProperty(const UUserDefinedStruct * Struct,FName Name) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135527)

<a id="sym-1116049"></a>

## UUserDefinedStructEditorData::GetFriendlyNameForProperty

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 183 · prototype

```
FString UUserDefinedStructEditorData::GetFriendlyNameForProperty(const UUserDefinedStruct * Struct,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1136.md#sym-1135528)

<a id="sym-1116050"></a>

## UUserDefinedStructEditorData::ConsolidatedPostEditUndo

Source/Editor/UnrealEd/Classes/UserDefinedStructure/UserDefinedStructEditorData.h, строка 190 · prototype

```
void UUserDefinedStructEditorData::ConsolidatedPostEditUndo(FStructureEditorUtils::EStructureEditorChangeInfo ActiveChange)
```

[Разбор связанной реализации](symbols-1136.md#sym-1135510)

Комментарий исходника

```
Utility function for both PostEditUndo to route through
```

<a id="sym-1116051"></a>

## UE::UnrealEd::PackageTools_Private::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Internal/PackageTools_Private.h, строка 11 · prototype

```
UE::UnrealEd::PackageTools_Private::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUnloadPackagesDelegate,const TSet<UPackage * >)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnloadPackagesDelegate,const TSet<UPackage * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1116052"></a>

## SAboutScreen::Construct

Source/Editor/UnrealEd/Private/AboutScreen.cpp, строка 28 · function

```
void SAboutScreen::Construct(const FArguments & InArgs)
```

AST · строки 28–172

```
30 Ветка препроцессора — #ifdef _MSC_VER
31   Операция — #pragma warning(push)
32   Операция — #pragma warning(disable : 4428) // universal-character-name encountered in source
34 Вызывает AboutLines.Add(MakeShareable(new FLineDefinition(LOCTEXT("Copyright1", "Copyright Epic Games, Inc. All rights reserved.  Epic, Epic Games, Unreal, and their respective logos are trademarks or registered trademarks of Epic Games, Inc. in the United States of America and elsewhere."), 9, FLinearColor(1.f, 1.f, 1.f), FMargin(0.f, 2.f) )))
36 Ветка препроцессора — #ifdef _MSC_VER
37   Операция — #pragma warning(pop)
40 Объявляет — FText Version = FText::Format( LOCTEXT("VersionLabel", "Version: {0}"), FText::FromString( FEngineVersion::Current().ToString( ) ) );
41 Объявляет — FText Title = FText::FromString(FApp::GetName());
43 Объявляет — FString OSLabel, OSSubLabel;
44 Вызывает FPlatformMisc::GetOSVersions(OSLabel, OSSubLabel)
45 Объявляет — FText OSName = FText::FromString(OSLabel);
46 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
47   Объявляет — FText ArchName = FText::FromString("arm64");
48   Ветка препроцессора — #else
49     Объявляет — FText ArchName = FText::FromString("x86_64");
52 Объявляет — FText Platform = FText::Format( LOCTEXT("PlatformArchLabel", "Platform: {0} ({1})"), OSName, ArchName);
54 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("AboutScreen.Background"))) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 16.f, 0.f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.f, 4.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::ForegroundHover) .Font(FAppStyle::Get().GetFontStyle("AboutScreen.TitleFont")) .Text( Title ) ] +SVerticalBox::Slot() .Padding(0.f, 4.f) [ SNew(SEditableText) .IsReadOnly(true) .ColorAndOpacity(FStyleColors::ForegroundHover) .Text( Version ) ] +SVerticalBox::Slot() [ SNew(SEditableText) .IsReadOnly(true) .ColorAndOpacity(FStyleColors::ForegroundHover) .Text(Platform) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(0.0f, 0.0f, 8.f, 0.0f) [ SAssignNew(UEButton, SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SAboutScreen::OnUEButtonClicked) .ContentPadding(0.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AboutScreen.UnrealLogo")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(0.f) [ SAssignNew(EpicGamesButton, SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked(this, &SAboutScreen::OnEpicGamesButtonClicked) .ContentPadding(0.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AboutScreen.EpicGamesLogo")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SVerticalBox::Slot() .Padding(FMargin(0.f, 16.f)) .AutoHeight() [ SNew(SListView<TSharedRef<FLineDefinition>>) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .ListItemsSource(&AboutLines) .OnGenerateRow(this, &SAboutScreen::MakeAboutTextItemWidget) .SelectionMode( ESelectionMode::None ) ] +SVerticalBox::Slot() .Padding(FMargin(0.f, 16.f, 0.0f, 0.0f)) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SPrimaryButton) .Text(LOCTEXT("Close", "Close")) .OnClicked(this, &SAboutScreen::OnClose) ] ] ] ]
```

<a id="sym-1116053"></a>

## SAboutScreen::MakeAboutTextItemWidget

Source/Editor/UnrealEd/Private/AboutScreen.cpp, строка 174 · function

```
TSharedRef<ITableRow> SAboutScreen::MakeAboutTextItemWidget(TSharedRef<FLineDefinition> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 174–201

```
176 Если ( Item->Text.IsEmpty() )
178   Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .Style( &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row") ) .Padding(6.0f) [ SNew(SSpacer) ]
186 Иначе
188   Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .Style( &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row") ) .Padding( Item->Margin ) [ SNew(STextBlock) .LineHeightPercentage(1.3f) .AutoWrapText(true) .ColorAndOpacity( Item->TextColor ) .Font( FCoreStyle::GetDefaultFontStyle("Regular", Item->FontSize) ) .Text( Item->Text ) ]
```

<a id="sym-1116054"></a>

## SAboutScreen::OnUEButtonClicked

Source/Editor/UnrealEd/Private/AboutScreen.cpp, строка 203 · function

```
FReply SAboutScreen::OnUEButtonClicked()
```

AST · строки 203–207

```
205 Вызывает IDocumentation::Get()->OpenHome(FDocumentationSourceInfo(TEXT("logo_docs")))
206 Возвращает FReply::Handled()
```

<a id="sym-1116055"></a>

## SAboutScreen::OnEpicGamesButtonClicked

Source/Editor/UnrealEd/Private/AboutScreen.cpp, строка 209 · function

```
FReply SAboutScreen::OnEpicGamesButtonClicked()
```

AST · строки 209–217

```
211 Объявляет — FString EpicGamesURL;
212 Если (FUnrealEdMisc::Get().GetURL( TEXT("EpicGamesURL"), EpicGamesURL ))
214   Вызывает FPlatformProcess::LaunchURL( *EpicGamesURL, NULL, NULL )
216 Возвращает FReply::Handled()
```

<a id="sym-1116056"></a>

## SAboutScreen::OnClose

Source/Editor/UnrealEd/Private/AboutScreen.cpp, строка 219 · function

```
FReply SAboutScreen::OnClose()
```

AST · строки 219–224

```
221 Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( AsShared() ).ToSharedRef();
222 Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentWindow )
223 Возвращает FReply::Handled()
```

<a id="sym-1116057"></a>

## UTedsActorFolderFactory::RegisterTables

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 22 · function

```
void UTedsActorFolderFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 22–38

```
24 Объявляет — using namespace UE::Editor::DataStorage;
25 Объявляет — using namespace UE::Editor::DataStorage::ActorFolders;
27 Объявляет — TableHandle Table = InDataStorage.RegisterTable( UE::Editor::DataStorage::TTypedElementColumnTypeList< FFolderTag, FFolderCompatibilityColumn, FTypedElementLabelColumn, FTypedElementLabelHashColumn, FSlateColorColumn, FExpandedInUITag, FVisibleInEditorColumn, FFolderVisibilityDirtyTag>(), GetActorFolderTableName());
34 Если (ICompatibilityProvider* DataStorageCompat = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
36   Вызывает DataStorageCompat->RegisterTypeTableAssociation(UActorFolder::StaticClass(), Table)
```

<a id="sym-1116058"></a>

## UTedsActorFolderFactory::PreRegister

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 40 · function

```
void UTedsActorFolderFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 40–51

```
42 Объявляет — using namespace UE::Editor::DataStorage;
43 Вызывает Super::PreRegister(InDataStorage)
45 Объявляет — const IConsoleVariable* TedsFoldersCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders"));
46 Если (TedsFoldersCvar && TedsFoldersCvar->GetBool())
48   Вызывает FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UTedsActorFolderFactory::PostWorldInitialized)
49   Вызывает FEditorDelegates::EndPIE.AddUObject( this, &UTedsActorFolderFactory::OnEndPIE )
```

<a id="sym-1116059"></a>

## UTedsActorFolderFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 53 · function

```
void UTedsActorFolderFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 53–89

```
55 Объявляет — using namespace UE::Editor::DataStorage;
56 Объявляет — using namespace UE::Editor::DataStorage::Queries;
58 Объявляет — const IConsoleVariable* TedsFoldersCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders"));
59 Если (TedsFoldersCvar && TedsFoldersCvar->GetBool())
66   Вызывает InDataStorage.RegisterQuery( Select( TEXT("Add PIE actor's owning folder to TEDS"), FObserver::OnAdd<FPieObjectTag>().SetExecutionMode(EExecutionMode::GameThread), [&InDataStorage](IQueryContext& Context, RowHandle RowHandle, const FTypedElementUObjectColumn& ActorColumn, const FTypedElementWorldColumn& WorldColumn) { if (AActor* Actor = Cast<AActor>(ActorColumn.Object)) { FFolder Folder = Actor->GetFolder(); if(!Folder.IsNone()) { // PIE folders are only registered through this observer and nowhere else, so we need to recurse till we reach the root constexpr bool bRecursivelyAddParents = true; ActorFolders::RegisterFolderInTeds(Context, &InDataStorage, Folder, WorldColumn.World, bRecursivelyAddParents); } } }) .Where() .All<FTypedElementActorTag>() .None<FHideRowFromUITag>() // We only want folders for actors visible in the UI .Compile())
```

<a id="sym-1116060"></a>

## UTedsActorFolderFactory::RegisterQueries::__anon1cbe4f190102

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 71 · function

```
UTedsActorFolderFactory::RegisterQueries::__anon1cbe4f190102(IQueryContext& Context, RowHandle RowHandle, const FTypedElementUObjectColumn& ActorColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [&InDataStorage]
72 Если (AActor* Actor = Cast<AActor>(ActorColumn.Object))
74   Объявляет — FFolder Folder = Actor->GetFolder();
76   Если (!Folder.IsNone())
79     Объявляет — constexpr bool bRecursivelyAddParents = true;
80     Вызывает ActorFolders::RegisterFolderInTeds(Context, &InDataStorage, Folder, WorldColumn.World, bRecursivelyAddParents)
```

<a id="sym-1116061"></a>

## UTedsActorFolderFactory::PreShutdown

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 91 · function

```
void UTedsActorFolderFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 91–101

```
93 Объявляет — const IConsoleVariable* TedsFoldersCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders"));
94 Если (TedsFoldersCvar && TedsFoldersCvar->GetBool())
96   Вызывает FWorldDelegates::OnPostWorldInitialization.RemoveAll(this)
97   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
100 Вызывает Super::PreShutdown(InDataStorage)
```

<a id="sym-1116062"></a>

## UTedsActorFolderFactory::PostWorldInitialized

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 103 · function

```
void UTedsActorFolderFactory::PostWorldInitialized(UWorld * World,const UWorld::InitializationValues InitializationValues)
```

AST · строки 103–114

```
110 Если (GEditor && World)
112   Вызывает FActorFolders::Get().InitializeForWorld(*World)
```

<a id="sym-1116063"></a>

## UTedsActorFolderFactory::OnEndPIE

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.cpp, строка 116 · function

```
void UTedsActorFolderFactory::OnEndPIE(const bool)
```

AST · строки 116–125

```
118 Объявляет — using namespace UE::Editor::DataStorage;
121 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
123   Вызывает DataStorage->RemoveAllRowsWithColumns({FPieObjectTag::StaticStruct(), FFolderCompatibilityColumn::StaticStruct()})
```

<a id="sym-1116064"></a>

## UTedsActorFolderFactory::~UTedsActorFolderFactory

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 31 · prototype

```
UTedsActorFolderFactory::~UTedsActorFolderFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1116065"></a>

## UTedsActorFolderFactory::RegisterTables

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 33 · prototype

```
void UTedsActorFolderFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116057)

<a id="sym-1116066"></a>

## UTedsActorFolderFactory::PreRegister

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 34 · prototype

```
void UTedsActorFolderFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116058)

<a id="sym-1116067"></a>

## UTedsActorFolderFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 35 · prototype

```
void UTedsActorFolderFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116059)

<a id="sym-1116068"></a>

## UTedsActorFolderFactory::PreShutdown

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 36 · prototype

```
void UTedsActorFolderFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116061)

<a id="sym-1116069"></a>

## UTedsActorFolderFactory::PostWorldInitialized

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 39 · prototype

```
void UTedsActorFolderFactory::PostWorldInitialized(UWorld * World,const UWorld::InitializationValues InitializationValues)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116062)

<a id="sym-1116070"></a>

## UTedsActorFolderFactory::OnEndPIE

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderFactory.h, строка 40 · prototype

```
void UTedsActorFolderFactory::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116063)

<a id="sym-1116071"></a>

## UE::Editor::DataStorage::ActorFolders::Private::GetEditorParentForFolder

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.cpp, строка 20 · function

```
bool UE::Editor::DataStorage::ActorFolders::Private::GetEditorParentForFolder(const FFolder & Folder,FName & OutParentMappingDomain,FMapKey & OutParentMappingKey)
```

AST · строки 20–50

```
22 Объявляет — FFolder ParentFolder = Folder.GetParent();
25 Если (!ParentFolder.IsNone())
27   Записывает в OutParentMappingDomain значение GetFolderMappingDomain(ParentFolder)
28   Записывает в OutParentMappingKey значение GetFolderIndex(ParentFolder)
29   Возвращает true
32 Объявляет — UObject* RootObj = ParentFolder.GetRootObjectPtr();
34 Если (ILevelInstanceInterface* OwningLevelInstance = Cast<ILevelInstanceInterface>(RootObj))
36   Объявляет — AActor* OwningActor = CastChecked<AActor>(OwningLevelInstance);
37   Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
38   Записывает в OutParentMappingKey значение FMapKey(OwningActor)
39   Возвращает true
43 Если (ULevel* OwningLevel = Cast<ULevel>(RootObj))
45   Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
46   Записывает в OutParentMappingKey значение FMapKey(OwningLevel)
47   Возвращает true
49 Возвращает false
```

<a id="sym-1116072"></a>

## UTedsActorFolderHierarchyFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.cpp, строка 53 · function

```
void UTedsActorFolderHierarchyFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 53–61

```
55 Объявляет — const IConsoleVariable* TedsFoldersCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders"));
57 Если (TedsFoldersCvar && TedsFoldersCvar->GetBool())
59   Вызывает RegisterFolderHierarchyQueries(DataStorage)
```

<a id="sym-1116073"></a>

## UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.cpp, строка 63 · function

```
void UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 63–136

```
65 Объявляет — using namespace UE::Editor::DataStorage;
66 Объявляет — using namespace UE::Editor::DataStorage::Queries;
68 Объявляет — FHierarchyHandle EditorFolderHierarchyHandle = DataStorage.FindHierarchyByName(TEXT("EditorObjectHierarchy"));
70 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add parent column to folder"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FFolderCompatibilityColumn& FolderColumn) { FMapKey IdKey; FName MappingDomain; if (ActorFolders::Private::GetEditorParentForFolder(FolderColumn.Folder, MappingDomain, IdKey)) { const RowHandle ParentRow = Context.LookupMappedRow(MappingDomain, IdKey); if (Context.IsRowAvailable(ParentRow)) { Context.SetParentRow(Row, ParentRow); Context.AddColumns<FFolderVisibilityDirtyTag>(ParentRow); } else { Context.SetUnresolvedParent(Row, IdKey, MappingDomain); } } }) .AccessesHierarchy(TEXT("EditorObjectHierarchy")) .Where() .All<FTypedElementSyncFromWorldTag, FFolderTag>() .None(DataStorage.GetChildTagType(EditorFolderHierarchyHandle)) .Compile())
101 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync folder's parent from world to storage"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle TargetRow, const FFolderCompatibilityColumn& FolderColumn, const FTypedElementWorldColumn& WorldColumn) { FMapKey IdKey; FName MappingDomain; if (ActorFolders::Private::GetEditorParentForFolder(FolderColumn.Folder, MappingDomain, IdKey)) { RowHandle NewParentRow = Context.LookupMappedRow(MappingDomain, IdKey); RowHandle CurrentParentRow = Context.GetParentRow(TargetRow); if (CurrentParentRow != NewParentRow) { if (Context.IsRowAvailable(NewParentRow)) { Context.SetParentRow(TargetRow, NewParentRow); Context.AddColumns<FFolderVisibilityDirtyTag>({ CurrentParentRow, NewParentRow }); } else { Context.SetUnresolvedParent(TargetRow, IdKey, MappingDomain); } } return; } Context.SetParentRow(TargetRow, InvalidRowHandle); }) .AccessesHierarchy(TEXT("EditorObjectHierarchy")) .Where(TColumn<FTypedElementSyncFromWorldTag>() && TColumn<FFolderTag>() && TColumn(DataStorage.GetChildTagType(EditorFolderHierarchyHandle))) .Compile())
```

<a id="sym-1116074"></a>

## UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries::__anondccab81e0102

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.cpp, строка 76 · function

```
UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries::__anondccab81e0102(IQueryContext& Context, RowHandle Row, const FFolderCompatibilityColumn& FolderColumn)
```

Лямбда AST · строки 76–94

```
75 Захват лямбды — []
77 Объявляет — FMapKey IdKey;
78 Объявляет — FName MappingDomain;
80 Если (ActorFolders::Private::GetEditorParentForFolder(FolderColumn.Folder, MappingDomain, IdKey))
82   Объявляет — const RowHandle ParentRow = Context.LookupMappedRow(MappingDomain, IdKey);
84   Если (Context.IsRowAvailable(ParentRow))
86     Вызывает Context.SetParentRow(Row, ParentRow)
87     Вызывает Context.AddColumns<FFolderVisibilityDirtyTag>(ParentRow)
89   Иначе
91     Вызывает Context.SetUnresolvedParent(Row, IdKey, MappingDomain)
```

<a id="sym-1116075"></a>

## UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries::__anondccab81e0202

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.cpp, строка 107 · function

```
UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries::__anondccab81e0202(IQueryContext& Context, RowHandle TargetRow, const FFolderCompatibilityColumn& FolderColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 107–132

```
106 Захват лямбды — []
108 Объявляет — FMapKey IdKey;
109 Объявляет — FName MappingDomain;
111 Если (ActorFolders::Private::GetEditorParentForFolder(FolderColumn.Folder, MappingDomain, IdKey))
113   Объявляет — RowHandle NewParentRow = Context.LookupMappedRow(MappingDomain, IdKey);
114   Объявляет — RowHandle CurrentParentRow = Context.GetParentRow(TargetRow);
116   Если (CurrentParentRow != NewParentRow)
118     Если (Context.IsRowAvailable(NewParentRow))
120       Вызывает Context.SetParentRow(TargetRow, NewParentRow)
121       Вызывает Context.AddColumns<FFolderVisibilityDirtyTag>({ CurrentParentRow, NewParentRow })
123     Иначе
125       Вызывает Context.SetUnresolvedParent(TargetRow, IdKey, MappingDomain)
128   Завершает вызов без значения
131 Вызывает Context.SetParentRow(TargetRow, InvalidRowHandle)
```

<a id="sym-1116076"></a>

## UTedsActorFolderHierarchyFactory::~UTedsActorFolderHierarchyFactory

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.h, строка 19 · prototype

```
UTedsActorFolderHierarchyFactory::~UTedsActorFolderHierarchyFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1116077"></a>

## UTedsActorFolderHierarchyFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.h, строка 20 · prototype

```
void UTedsActorFolderHierarchyFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116072)

<a id="sym-1116078"></a>

## UTedsActorFolderHierarchyFactory::RegisterWorldFolderHierarchyQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.h, строка 23 · prototype

```
void UTedsActorFolderHierarchyFactory::RegisterWorldFolderHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1116079"></a>

## UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderHierarchyQueries.h, строка 24 · prototype

```
void UTedsActorFolderHierarchyFactory::RegisterFolderHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116073)

<a id="sym-1116080"></a>

## UTedsActorFolderSyncFactory::PreRegister

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 22 · function

```
void UTedsActorFolderSyncFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 22–32

```
24 Вызывает Super::PreRegister(InDataStorage)
26 Объявляет — const IConsoleVariable* TedsFoldersCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders"));
27 Если (TedsFoldersCvar && TedsFoldersCvar->GetBool() && GEngine)
29   Записывает в DataStorage значение &InDataStorage
30   Вызывает GEngine->OnLevelActorFolderChanged().AddUObject(this, &UTedsActorFolderSyncFactory::OnLevelActorFolderChanged)
```

<a id="sym-1116081"></a>

## UTedsActorFolderSyncFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 34 · function

```
void UTedsActorFolderSyncFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 34–45

```
36 Объявляет — const IConsoleVariable* TedsFoldersCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders"));
38 Если (TedsFoldersCvar && TedsFoldersCvar->GetBool())
40   Вызывает RegisterLabelQueries(InDataStorage)
41   Вызывает RegisterTypeInfoQueries(InDataStorage)
42   Вызывает RegisterVisibilityQueries(InDataStorage)
43   Вызывает RegisterMiscQueries(InDataStorage)
```

<a id="sym-1116082"></a>

## UTedsActorFolderSyncFactory::PreShutdown

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 47 · function

```
void UTedsActorFolderSyncFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 47–56

```
49 Если (GEngine)
51   Вызывает GEngine->OnLevelActorFolderChanged().RemoveAll(this)
53 Записывает в DataStorage значение nullptr
55 Вызывает Super::PreShutdown(InDataStorage)
```

<a id="sym-1116083"></a>

## UTedsActorFolderSyncFactory::OnLevelActorFolderChanged

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 58 · function

```
void UTedsActorFolderSyncFactory::OnLevelActorFolderChanged(const AActor * Actor,FName OldPath)
```

AST · строки 58–73

```
60 Объявляет — using namespace UE::Editor::DataStorage;
61 Объявляет — using namespace UE::Editor::DataStorage::ActorFolders;
63 Если (!DataStorage || !Actor)
65   Завершает вызов без значения
68 Объявляет — const FFolder OldFolder(Actor->GetFolderRootObject(), OldPath);
69 Если (const RowHandle OldFolderRow = LookupMappedRow(DataStorage, OldFolder); DataStorage->IsRowAvailable(OldFolderRow))
71   Вызывает DataStorage->AddColumns<FFolderVisibilityDirtyTag>(OldFolderRow)
```

<a id="sym-1116084"></a>

## UTedsActorFolderSyncFactory::RegisterLabelQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 76 · function

```
void UTedsActorFolderSyncFactory::RegisterLabelQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage) const
```

AST · строки 76–140

```
78 Объявляет — using namespace UE::Editor::DataStorage::Queries;
83 Операция — struct FRenameFolderCommand { void operator()() const { FEditorFolderUtils::RenameFolder(Folder, FText::FromString(NewLabel), World.Get()); } FFolder Folder; FString NewLabel; TWeakObjectPtr<UWorld> World; }
96 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync folder name to label column"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle RowHandle, const FTypedElementLabelColumn& LabelColumn, const FTypedElementLabelHashColumn& LabelHashColumn, const FFolderCompatibilityColumn& FolderColumn, const FTypedElementWorldColumn& WorldColumn) { FString FolderLabel = FolderColumn.Folder.GetLeafName().ToString(); uint64 FolderLabelHash = CityHash64(reinterpret_cast<const char*>(*FolderLabel), FolderLabel.Len() * sizeof(**FolderLabel)); if (LabelHashColumn.LabelHash != FolderLabelHash) { FRenameFolderCommand Command{.Folder = FolderColumn.Folder, .NewLabel = LabelColumn.Label, .World = WorldColumn.World}; Context.PushCommand(Command); } } ) .Where(TColumn<FFolderTag>() && TColumn<FTypedElementSyncBackToWorldTag>()) .Compile() )
119 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync label column to folder name"), FProcessor(EQueryTickPhase::PostPhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FFolderCompatibilityColumn& FolderColumn, FTypedElementLabelColumn& LabelColumn, FTypedElementLabelHashColumn& LabelHashColumn) { FString FolderLabel = FolderColumn.Folder.GetLeafName().ToString(); uint64 FolderLabelHash = CityHash64(reinterpret_cast<const char*>(*FolderLabel), FolderLabel.Len() * sizeof(**FolderLabel)); if (LabelHashColumn.LabelHash != FolderLabelHash) { LabelColumn.Label = FolderLabel; LabelHashColumn.LabelHash = FolderLabelHash; } } ) .Where(TColumn<FFolderTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
```

<a id="sym-1116085"></a>

## UTedsActorFolderSyncFactory::RegisterLabelQueries::FRenameFolderCommand::operator ()

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 85 · function

```
void UTedsActorFolderSyncFactory::RegisterLabelQueries::FRenameFolderCommand::operator ()() const
```

AST · строки 85–90

```
87 Вызывает FEditorFolderUtils::RenameFolder(Folder, FText::FromString(NewLabel), World.Get())
```

<a id="sym-1116086"></a>

## UTedsActorFolderSyncFactory::RegisterLabelQueries::__anonac30749c0102

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 104 · function

```
UTedsActorFolderSyncFactory::RegisterLabelQueries::__anonac30749c0102(IQueryContext& Context, RowHandle RowHandle, const FTypedElementLabelColumn& LabelColumn, const FTypedElementLabelHashColumn& LabelHashColumn, const FFolderCompatibilityColumn& FolderColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 104–113

```
101 Захват лямбды — [this]
105 Объявляет — FString FolderLabel = FolderColumn.Folder.GetLeafName().ToString();
106 Объявляет — uint64 FolderLabelHash = CityHash64(reinterpret_cast<const char*>(*FolderLabel), FolderLabel.Len() * sizeof(**FolderLabel));
108 Если (LabelHashColumn.LabelHash != FolderLabelHash)
110   Объявляет — FRenameFolderCommand Command{.Folder = FolderColumn.Folder, .NewLabel = LabelColumn.Label, .World = WorldColumn.World};
111   Вызывает Context.PushCommand(Command)
```

<a id="sym-1116087"></a>

## UTedsActorFolderSyncFactory::RegisterLabelQueries::__anonac30749c0202

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 126 · function

```
UTedsActorFolderSyncFactory::RegisterLabelQueries::__anonac30749c0202(IQueryContext& Context, RowHandle Row, const FFolderCompatibilityColumn& FolderColumn, FTypedElementLabelColumn& LabelColumn, FTypedElementLabelHashColumn& LabelHashColumn)
```

Лямбда AST · строки 126–135

```
124 Захват лямбды — []
127 Объявляет — FString FolderLabel = FolderColumn.Folder.GetLeafName().ToString();
128 Объявляет — uint64 FolderLabelHash = CityHash64(reinterpret_cast<const char*>(*FolderLabel), FolderLabel.Len() * sizeof(**FolderLabel));
130 Если (LabelHashColumn.LabelHash != FolderLabelHash)
132   Записывает в LabelColumn.Label значение FolderLabel
133   Записывает в LabelHashColumn.LabelHash значение FolderLabelHash
```

<a id="sym-1116088"></a>

## UTedsActorFolderSyncFactory::RegisterTypeInfoQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 142 · function

```
void UTedsActorFolderSyncFactory::RegisterTypeInfoQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage) const
```

AST · строки 142–163

```
144 Объявляет — using namespace UE::Editor::DataStorage::Queries;
146 Объявляет — const FText FolderTypeName = NSLOCTEXT("TedsActorFolderSyncFactory", "FolderTypeName", "Folder");
148 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync folder type name to type info display override column"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this, FolderTypeName](IQueryContext& Context, RowHandle RowHandle) { Context.AddColumn(RowHandle, FTypedElementTypeInfoDisplayOverrideColumn{ .TypeDisplayName = FolderTypeName }); } ) .Where() .All<FFolderCompatibilityColumn, FTypedElementSyncFromWorldTag>() .None<FTypedElementTypeInfoDisplayOverrideColumn>() .Compile() )
```

<a id="sym-1116089"></a>

## UTedsActorFolderSyncFactory::RegisterTypeInfoQueries::__anonac30749c0302

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 154 · function

```
UTedsActorFolderSyncFactory::RegisterTypeInfoQueries::__anonac30749c0302(IQueryContext& Context, RowHandle RowHandle)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this, FolderTypeName]
155 Вызывает Context.AddColumn(RowHandle, FTypedElementTypeInfoDisplayOverrideColumn{ .TypeDisplayName = FolderTypeName })
```

<a id="sym-1116090"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 165 · function

```
void UTedsActorFolderSyncFactory::RegisterVisibilityQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 165–278

```
167 Объявляет — using namespace UE::Editor::DataStorage::Queries;
169 Записывает в FolderQuery значение InDataStorage.RegisterQuery( Select() .Where(TColumn<FFolderTag>()) .Compile())
174 Объявляет — const FName EditorObjectHierarchyName("EditorObjectHierarchy");
175 Объявляет — const FHierarchyHandle Hierarchy = InDataStorage.FindHierarchyByName(EditorObjectHierarchyName);
177 Операция — struct FSyncFolderVisibilityCommand { void operator()() const { if (Storage) { bool bVisible = false; Storage->IterateChildren(HierarchyHandle, Row, [&](const ICoreProvider& SubStorage, RowHandle Child) -> bool { if (const FVisibleInEditorColumn* VisibleColumn = SubStorage.GetColumn<FVisibleInEditorColumn>(Child)) { if (VisibleColumn->bIsVisibleInEditor) { bVisible = true; } } // Continue till we find a visible child or there are no more children to evaluate return !bVisible; }); if (FVisibleInEditorColumn* VisibilityColumn = Storage->GetColumn<FVisibleInEditorColumn>(Row)) { if (VisibilityColumn->bIsVisibleInEditor != bVisible) { VisibilityColumn->bIsVisibleInEditor = bVisible; Storage->AddColumns<FVisibilityChangedTag>(Row); } } Storage->RemoveColumns<FFolderVisibilityDirtyTag>(Row); } } RowHandle Row; FHierarchyHandle HierarchyHandle; ICoreProvider* Storage = nullptr; }
215 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Add sync tag to folder parent hierarchy on visibility changed"), FObserver::OnAdd<FVisibilityChangedTag>().SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle Row) { const RowHandle ParentRow = Context.GetParentRow(Row); Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding([](ISubqueryContext& SubContext, RowHandle TargetRow) { SubContext.AddColumns<FFolderVisibilityDirtyTag>(TargetRow); })); } ) .AccessesHierarchy(EditorObjectHierarchyName) .DependsOn() .SubQuery(FolderQuery) .Compile())
233 Если (const UScriptStruct* ParentChangedColumn = InDataStorage.GetParentChangedColumnType(Hierarchy))
237   Вызывает InDataStorage.RegisterQuery( Select( TEXT("Add sync tag to folder parent on hierarchy changed"), FProcessor(EQueryTickPhase::DuringPhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle Row) { const RowHandle ParentRow = Context.GetParentRow(Row); Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding([](ISubqueryContext& SubContext, RowHandle TargetRow) { SubContext.AddColumns<FFolderVisibilityDirtyTag>(TargetRow); })); } ) .AccessesHierarchy(EditorObjectHierarchyName) .Where(TColumn(ParentChangedColumn)) .DependsOn() .SubQuery(FolderQuery) .Compile())
258 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Recompute folder visibility"), FProcessor(EQueryTickPhase::FrameEnd, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [&InDataStorage, Hierarchy](IQueryContext& Context, RowHandle Row) { Context.PushCommand(FSyncFolderVisibilityCommand { .Row = Row, .HierarchyHandle = Hierarchy, .Storage = &InDataStorage }); }) .AccessesHierarchy(EditorObjectHierarchyName) .Where(TColumn<FFolderTag>() && TColumn<FFolderVisibilityDirtyTag>()) .DependsOn() .SubQuery(FolderQuery) .Compile() )
```

<a id="sym-1116091"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::FSyncFolderVisibilityCommand::operator ()

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 179 · function

```
void UTedsActorFolderSyncFactory::RegisterVisibilityQueries::FSyncFolderVisibilityCommand::operator ()() const
```

AST · строки 179–208

```
181 Если (Storage)
183   Объявляет — bool bVisible = false;
184   Вызывает Storage->IterateChildren(HierarchyHandle, Row, [&](const ICoreProvider& SubStorage, RowHandle Child) -> bool { if (const FVisibleInEditorColumn* VisibleColumn = SubStorage.GetColumn<FVisibleInEditorColumn>(Child)) { if (VisibleColumn->bIsVisibleInEditor) { bVisible = true; } } // Continue till we find a visible child or there are no more children to evaluate return !bVisible; })
198   Если (FVisibleInEditorColumn* VisibilityColumn = Storage->GetColumn<FVisibleInEditorColumn>(Row))
200     Если (VisibilityColumn->bIsVisibleInEditor != bVisible)
202       Записывает в VisibilityColumn->bIsVisibleInEditor значение bVisible
203       Вызывает Storage->AddColumns<FVisibilityChangedTag>(Row)
206   Вызывает Storage->RemoveColumns<FFolderVisibilityDirtyTag>(Row)
```

<a id="sym-1116092"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::FSyncFolderVisibilityCommand::operator ()::__anonac30749c0402

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 186 · function

```
bool UTedsActorFolderSyncFactory::RegisterVisibilityQueries::FSyncFolderVisibilityCommand::operator ()::__anonac30749c0402(const ICoreProvider& SubStorage, RowHandle Child)
```

Лямбда AST · строки 186–196

```
185 Захват лямбды — [&]
187 Если (const FVisibleInEditorColumn* VisibleColumn = SubStorage.GetColumn<FVisibleInEditorColumn>(Child))
189   Если (VisibleColumn->bIsVisibleInEditor)
191     Записывает в bVisible значение true
195 Возвращает !bVisible
```

<a id="sym-1116093"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0502

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 220 · function

```
UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0502(IQueryContext& Context, const RowHandle Row)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — []
221 Объявляет — const RowHandle ParentRow = Context.GetParentRow(Row);
222 Вызывает Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding([](ISubqueryContext& SubContext, RowHandle TargetRow) { SubContext.AddColumns<FFolderVisibilityDirtyTag>(TargetRow); }))
```

<a id="sym-1116094"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0502::__anonac30749c0602

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 223 · function

```
UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0502::__anonac30749c0602(ISubqueryContext& SubContext, RowHandle TargetRow)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — []
224 Вызывает SubContext.AddColumns<FFolderVisibilityDirtyTag>(TargetRow)
```

<a id="sym-1116095"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0702

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 243 · function

```
UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0702(IQueryContext& Context, const RowHandle Row)
```

Лямбда AST · строки 243–249

```
242 Захват лямбды — []
244 Объявляет — const RowHandle ParentRow = Context.GetParentRow(Row);
245 Вызывает Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding([](ISubqueryContext& SubContext, RowHandle TargetRow) { SubContext.AddColumns<FFolderVisibilityDirtyTag>(TargetRow); }))
```

<a id="sym-1116096"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0702::__anonac30749c0802

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 246 · function

```
UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0702::__anonac30749c0802(ISubqueryContext& SubContext, RowHandle TargetRow)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Вызывает SubContext.AddColumns<FFolderVisibilityDirtyTag>(TargetRow)
```

<a id="sym-1116097"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0902

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 264 · function

```
UTedsActorFolderSyncFactory::RegisterVisibilityQueries::__anonac30749c0902(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 264–271

```
263 Захват лямбды — [&InDataStorage, Hierarchy]
265 Вызывает Context.PushCommand(FSyncFolderVisibilityCommand { .Row = Row, .HierarchyHandle = Hierarchy, .Storage = &InDataStorage })
```

<a id="sym-1116098"></a>

## UTedsActorFolderSyncFactory::RegisterMiscQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 280 · function

```
void UTedsActorFolderSyncFactory::RegisterMiscQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage) const
```

AST · строки 280–339

```
282 Объявляет — using namespace UE::Editor::DataStorage::Queries;
286 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync FFolder from ActorFolder"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](RowHandle RowHandle, const FTypedElementUObjectColumn& ObjectColumn, FFolderCompatibilityColumn& FolderColumn) { if (UActorFolder* ActorFolder = Cast<UActorFolder>(ObjectColumn.Object.Get(true))) { FolderColumn.Folder = ActorFolder->GetFolder(); } } ) .Where(TColumn<FFolderTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
303 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Add level column to folder row"), FProcessor(EQueryTickPhase::DuringPhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle RowHandle, FRootObjectColumn& RootObjectColumn) { UObject* RootObj = FFolder::GetRootObjectPtr(RootObjectColumn.RootObject); if (ULevel* OwningLevel = Cast<ULevel>(RootObj)) { Context.AddColumn(RowHandle, FTypedElementLevelColumn{.Level = OwningLevel}); } else { Context.RemoveColumns<FTypedElementLevelColumn>(RowHandle); } } ) .Where(TColumn<FFolderTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
326 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync FFolder root object to FRootObjectColumn"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext&, RowHandle, const FFolderCompatibilityColumn& FolderColumn, FRootObjectColumn& RootObjectColumn) { RootObjectColumn.RootObject = FolderColumn.Folder.GetRootObject(); } ) .Where(TColumn<FFolderTag>() && TColumn<FTypedElementSyncFromWorldTag>()) .Compile() )
```

<a id="sym-1116099"></a>

## UTedsActorFolderSyncFactory::RegisterMiscQueries::__anonac30749c0a02

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 292 · function

```
UTedsActorFolderSyncFactory::RegisterMiscQueries::__anonac30749c0a02(RowHandle RowHandle, const FTypedElementUObjectColumn& ObjectColumn, FFolderCompatibilityColumn& FolderColumn)
```

Лямбда AST · строки 292–297

```
291 Захват лямбды — [this]
293 Если (UActorFolder* ActorFolder = Cast<UActorFolder>(ObjectColumn.Object.Get(true)))
295   Записывает в FolderColumn.Folder значение ActorFolder->GetFolder()
```

<a id="sym-1116100"></a>

## UTedsActorFolderSyncFactory::RegisterMiscQueries::__anonac30749c0b02

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 309 · function

```
UTedsActorFolderSyncFactory::RegisterMiscQueries::__anonac30749c0b02(IQueryContext& Context, RowHandle RowHandle, FRootObjectColumn& RootObjectColumn)
```

Лямбда AST · строки 309–320

```
308 Захват лямбды — [this]
310 Объявляет — UObject* RootObj = FFolder::GetRootObjectPtr(RootObjectColumn.RootObject);
312 Если (ULevel* OwningLevel = Cast<ULevel>(RootObj))
314   Вызывает Context.AddColumn(RowHandle, FTypedElementLevelColumn{.Level = OwningLevel})
316 Иначе
318   Вызывает Context.RemoveColumns<FTypedElementLevelColumn>(RowHandle)
```

<a id="sym-1116101"></a>

## UTedsActorFolderSyncFactory::RegisterMiscQueries::__anonac30749c0c02

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.cpp, строка 332 · function

```
UTedsActorFolderSyncFactory::RegisterMiscQueries::__anonac30749c0c02(IQueryContext&, RowHandle, const FFolderCompatibilityColumn& FolderColumn, FRootObjectColumn& RootObjectColumn)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [this]
333 Записывает в RootObjectColumn.RootObject значение FolderColumn.Folder.GetRootObject()
```

<a id="sym-1116102"></a>

## UTedsActorFolderSyncFactory::~UTedsActorFolderSyncFactory

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 21 · prototype

```
UTedsActorFolderSyncFactory::~UTedsActorFolderSyncFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1116103"></a>

## UTedsActorFolderSyncFactory::PreRegister

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 22 · prototype

```
void UTedsActorFolderSyncFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116080)

<a id="sym-1116104"></a>

## UTedsActorFolderSyncFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 23 · prototype

```
void UTedsActorFolderSyncFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116081)

<a id="sym-1116105"></a>

## UTedsActorFolderSyncFactory::PreShutdown

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 24 · prototype

```
void UTedsActorFolderSyncFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116082)

<a id="sym-1116106"></a>

## UTedsActorFolderSyncFactory::RegisterLabelQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 27 · prototype

```
void UTedsActorFolderSyncFactory::RegisterLabelQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116084)

<a id="sym-1116107"></a>

## UTedsActorFolderSyncFactory::RegisterTypeInfoQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 28 · prototype

```
void UTedsActorFolderSyncFactory::RegisterTypeInfoQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116088)

<a id="sym-1116108"></a>

## UTedsActorFolderSyncFactory::RegisterVisibilityQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 29 · prototype

```
void UTedsActorFolderSyncFactory::RegisterVisibilityQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116090)

<a id="sym-1116109"></a>

## UTedsActorFolderSyncFactory::RegisterMiscQueries

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 30 · prototype

```
void UTedsActorFolderSyncFactory::RegisterMiscQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116098)

<a id="sym-1116110"></a>

## UTedsActorFolderSyncFactory::OnLevelActorFolderChanged

Source/Editor/UnrealEd/Private/ActorFolders/ActorFolderSyncQueries.h, строка 32 · prototype

```
void UTedsActorFolderSyncFactory::OnLevelActorFolderChanged(const AActor * Actor,FName OldPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116083)

<a id="sym-1116111"></a>

## UE::Editor::ActorFolders::Tests::CreateNewFolder

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 25 · function

```
FFolder UE::Editor::ActorFolders::Tests::CreateNewFolder(FFolder ParentFolder)
```

AST · строки 25–38

```
27 Объявляет — const FFolder NewFolderName = FActorFolders::Get().GetDefaultFolderName(*World, ParentFolder);
30 Вызывает Folders.Add(NewFolderName)
32 Если (FActorFolders::Get().CreateFolder(*World, NewFolderName))
34   Возвращает NewFolderName
37 Возвращает FFolder::GetInvalidFolder()
```

<a id="sym-1116112"></a>

## UE::Editor::ActorFolders::Tests::DeleteFolder

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 40 · function

```
void UE::Editor::ActorFolders::Tests::DeleteFolder(FFolder InFolder)
```

AST · строки 40–47

```
46 Вызывает FActorFolders::Get().DeleteFolder(*World, InFolder)
```

<a id="sym-1116113"></a>

## UE::Editor::ActorFolders::Tests::CleanupFolders

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 49 · function

```
void UE::Editor::ActorFolders::Tests::CleanupFolders()
```

AST · строки 49–55

```
51 Перебор — for (const FFolder& Folder : Folders)
53   Вызывает FActorFolders::Get().DeleteFolder(*World, Folder)
```

<a id="sym-1116114"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 57 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC(TedsActorFolderTestFixture)
```

Границы Ctags · строки 57–120

```
61 Вызывает BeforeEach([this]() { TedsInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); TestTrue("", TedsInterface != nullptr); World = GEditor->GetEditorWorldContext().World(); })
69 Вызывает Describe("Verify Immediate Teds State", [this] { It(TEXT("Create Folder"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestTrue(TEXT("Expected folder row to be valid in TEDS"), TedsInterface->IsRowAvailable(FolderRow)); }); It(TEXT("Delete Folder"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); DeleteFolder(Folder); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestFalse(TEXT("Expected folder row to be invalid in TEDS after deletion"), TedsInterface->IsRowAvailable(FolderRow)); }); It(TEXT("Undo Folder Creation"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); GEditor->UndoTransaction(); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestFalse(TEXT("Expected folder row to be invalid in TEDS after undo-ing creation"), TedsInterface->IsRowAvailable(FolderRow)); }); It(TEXT("Undo Folder Deletion"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); DeleteFolder(Folder); GEditor->UndoTransaction(); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestTrue(TEXT("Expected folder row to be valid in TEDS after undo-ing deletion"), TedsInterface->IsRowAvailable(FolderRow)); }); })
115 Вызывает AfterEach([this]() { CleanupFolders(); TedsInterface = nullptr; })
```

<a id="sym-1116115"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240102

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 62 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240102()
```

Лямбда AST · строки 62–67

```
61 Захват лямбды — [this]
63 Записывает в TedsInterface значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
64 Вызывает TestTrue("", TedsInterface != nullptr)
66 Записывает в World значение GEditor->GetEditorWorldContext().World()
```

<a id="sym-1116116"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 70 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202
```

Лямбда AST · строки 70–113

```
69 Захват лямбды — [this]
71 Вызывает It(TEXT("Create Folder"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestTrue(TEXT("Expected folder row to be valid in TEDS"), TedsInterface->IsRowAvailable(FolderRow)); })
80 Вызывает It(TEXT("Delete Folder"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); DeleteFolder(Folder); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestFalse(TEXT("Expected folder row to be invalid in TEDS after deletion"), TedsInterface->IsRowAvailable(FolderRow)); })
91 Вызывает It(TEXT("Undo Folder Creation"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); GEditor->UndoTransaction(); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestFalse(TEXT("Expected folder row to be invalid in TEDS after undo-ing creation"), TedsInterface->IsRowAvailable(FolderRow)); })
102 Вызывает It(TEXT("Undo Folder Deletion"), EAsyncExecution::TaskGraphMainTick, [this]() { FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder()); TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid()); DeleteFolder(Folder); GEditor->UndoTransaction(); RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder); TestTrue(TEXT("Expected folder row to be valid in TEDS after undo-ing deletion"), TedsInterface->IsRowAvailable(FolderRow)); })
```

<a id="sym-1116117"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240302

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 72 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240302()
```

Лямбда AST · строки 72–78

```
71 Захват лямбды — [this]
73 Объявляет — FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder());
74 Вызывает TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid())
76 Объявляет — RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder);
77 Вызывает TestTrue(TEXT("Expected folder row to be valid in TEDS"), TedsInterface->IsRowAvailable(FolderRow))
```

<a id="sym-1116118"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240402

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 81 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240402()
```

Лямбда AST · строки 81–89

```
80 Захват лямбды — [this]
82 Объявляет — FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder());
83 Вызывает TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid())
85 Вызывает DeleteFolder(Folder)
87 Объявляет — RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder);
88 Вызывает TestFalse(TEXT("Expected folder row to be invalid in TEDS after deletion"), TedsInterface->IsRowAvailable(FolderRow))
```

<a id="sym-1116119"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240502

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 92 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240502()
```

Лямбда AST · строки 92–100

```
91 Захват лямбды — [this]
93 Объявляет — FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder());
94 Вызывает TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid())
96 Вызывает GEditor->UndoTransaction()
98 Объявляет — RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder);
99 Вызывает TestFalse(TEXT("Expected folder row to be invalid in TEDS after undo-ing creation"), TedsInterface->IsRowAvailable(FolderRow))
```

<a id="sym-1116120"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240602

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 103 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240202::__anonbe02d7240602()
```

Лямбда AST · строки 103–112

```
102 Захват лямбды — [this]
104 Объявляет — FFolder Folder = CreateNewFolder(FFolder::GetInvalidFolder());
105 Вызывает TestTrue(TEXT("Expected folder to be created successfully"), Folder.IsValid())
107 Вызывает DeleteFolder(Folder)
108 Вызывает GEditor->UndoTransaction()
110 Объявляет — RowHandle FolderRow = UE::Editor::DataStorage::ActorFolders::LookupMappedRow(TedsInterface, Folder);
111 Вызывает TestTrue(TEXT("Expected folder row to be valid in TEDS after undo-ing deletion"), TedsInterface->IsRowAvailable(FolderRow))
```

<a id="sym-1116121"></a>

## UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240702

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderTests.cpp, строка 116 · function

```
UE::Editor::ActorFolders::Tests::END_DEFINE_SPEC::__anonbe02d7240702()
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — [this]
117 Вызывает CleanupFolders()
118 Записывает в TedsInterface значение nullptr
```

<a id="sym-1116122"></a>

## UE::Editor::DataStorage::ActorFolders::Private::GetEditorParentForActor_Internal

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 31 · function

```
bool UE::Editor::DataStorage::ActorFolders::Private::GetEditorParentForActor_Internal(const AActor * InActor,FName & OutParentMappingDomain,FMapKey & OutParentMappingKey,const FFolder & FolderToIgnore)
```

AST · строки 31–84

```
34 Если (const AActor* ParentActor = InActor->GetSceneOutlinerParent())
37   Если (ParentActor->IsListedInSceneOutliner())
39     Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
40     Записывает в OutParentMappingKey значение FMapKey(ParentActor)
41     Возвращает true
45 Объявляет — FFolder Folder = InActor->GetFolder();
48 Если (!Folder.IsNone() && Folder == FolderToIgnore)
50   Записывает в Folder значение Folder.GetParent()
53 Если (!Folder.IsNone())
55   Записывает в OutParentMappingDomain значение GetFolderMappingDomain(Folder)
56   Записывает в OutParentMappingKey значение GetFolderIndex(Folder)
57   Возвращает true
61 Если (ILevelInstanceInterface* OwningLevelInstance = Cast<ILevelInstanceInterface>(Folder.GetRootObjectPtr()))
63   Объявляет — AActor* OwningActor = CastChecked<AActor>(OwningLevelInstance);
64   Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
65   Записывает в OutParentMappingKey значение FMapKey(OwningActor)
66   Возвращает true
69 Если (const ULevel* ParentLevel = InActor->GetLevel())
71   Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
72   Записывает в OutParentMappingKey значение FMapKey(ParentLevel)
73   Возвращает true
76 Если (const UWorld* ParentWorld = InActor->GetWorld())
78   Записывает в OutParentMappingDomain значение ICompatibilityProvider::ObjectMappingDomain
79   Записывает в OutParentMappingKey значение FMapKey(ParentWorld)
80   Возвращает true
83 Возвращает false
```

<a id="sym-1116123"></a>

## UE::Editor::DataStorage::ActorFolders::Private::FixupChildActorsOnFolderDelete

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 86 · function

```
void UE::Editor::DataStorage::ActorFolders::Private::FixupChildActorsOnFolderDelete(ICoreProvider * Storage,const FFolder & Folder)
```

AST · строки 86–132

```
88 Объявляет — RowHandle FolderRow = LookupMappedRow(Storage, Folder);
89 Объявляет — FHierarchyHandle FolderHierarchy = Storage->FindHierarchyByName("EditorObjectHierarchy");
90 Объявляет — FRowHandleArray ChildActors;
93 Вызывает Storage->IterateChildren(FolderHierarchy, FolderRow, [&ChildActors](const ICoreProvider& Context, RowHandle ChildRow) { if (Context.HasColumns<FTypedElementActorTag>(ChildRow)) { ChildActors.Add(ChildRow); } return true; })
102 Перебор — for (RowHandle ChildRow : ChildActors.GetRows())
104   Если (const FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(ChildRow))
106     Если (AActor* Actor = Cast<AActor>(ObjectColumn->Object))
108       Объявляет — FName ParentMappingDomain;
109       Объявляет — FMapKey ParentIdKey;
113       Если (GetEditorParentForActor_Internal(Actor, ParentMappingDomain, ParentIdKey, Folder))
115         Объявляет — RowHandle NewParentRow = Storage->LookupMappedRow(ParentMappingDomain, ParentIdKey);
117         Если (Storage->IsRowAvailable(NewParentRow))
119           Вызывает Storage->SetParentRow(FolderHierarchy, ChildRow, NewParentRow)
128       Вызывает Storage->SetUnresolvedParent(FolderHierarchy, ChildRow, GetFolderIndex(Folder), GetFolderMappingDomain(Folder))
```

<a id="sym-1116124"></a>

## UE::Editor::DataStorage::ActorFolders::Private::FixupChildActorsOnFolderDelete::__anonf5eb1cc20102

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 94 · function

```
UE::Editor::DataStorage::ActorFolders::Private::FixupChildActorsOnFolderDelete::__anonf5eb1cc20102(const ICoreProvider& Context, RowHandle ChildRow)
```

Лямбда AST · строки 94–100

```
93 Захват лямбды — [&ChildActors]
95 Если (Context.HasColumns<FTypedElementActorTag>(ChildRow))
97   Вызывает ChildActors.Add(ChildRow)
99 Возвращает true
```

<a id="sym-1116125"></a>

## UE::Editor::DataStorage::ActorFolders::Private::RegisterFolder_Internal

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 134 · function

```
RowHandle UE::Editor::DataStorage::ActorFolders::Private::RegisterFolder_Internal(ICoreProvider * Storage,const FFolder & Folder)
```

AST · строки 134–154

```
137 Если (Folder.GetActorFolder())
139   Объявляет — ICompatibilityProvider* StorageCompat = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
140   Возвращает StorageCompat->AddCompatibleObjectExplicit(Folder.GetActorFolder())
144 Иначе
146   Объявляет — TableHandle FolderTable = Storage->FindTable(GetActorFolderTableName());
147   Вызывает checkf(Storage->IsTableValid(FolderTable), TEXT("Cannot register folders in TEDS if the folder table is not registered."))
149   Объявляет — RowHandle Row = Storage->AddRow(FolderTable);
150   Вызывает Storage->MapRow(GetFolderMappingDomain(Folder), GetFolderIndex(Folder), Row)
151   Возвращает Row
```

<a id="sym-1116126"></a>

## UE::Editor::DataStorage::ActorFolders::Private::UnregisterFolder_Internal

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 156 · function

```
void UE::Editor::DataStorage::ActorFolders::Private::UnregisterFolder_Internal(ICoreProvider * Storage,const FFolder & Folder)
```

AST · строки 156–183

```
159 Объявляет — const FFolder ParentFolder = Folder.GetParent();
160 Если (!ParentFolder.IsNone())
162   Объявляет — const RowHandle ParentRow = LookupMappedRow(Storage, ParentFolder);
163   Если (Storage->IsRowAvailable(ParentRow) && Storage->HasColumns<FFolderTag>(ParentRow))
165     Вызывает Storage->AddColumn<FFolderVisibilityDirtyTag>(ParentRow)
169 Если (Folder.GetActorFolder())
173   Вызывает FixupChildActorsOnFolderDelete(Storage, Folder)
175   Объявляет — ICompatibilityProvider* StorageCompat = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
176   Вызывает StorageCompat->RemoveCompatibleObjectExplicit(Folder.GetActorFolder())
179 Иначе
181   Вызывает Storage->RemoveRow(LookupMappedRow(Storage, Folder))
```

<a id="sym-1116127"></a>

## UE::Editor::DataStorage::ActorFolders::GetActorFolderTableName

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 186 · function

```
FName UE::Editor::DataStorage::ActorFolders::GetActorFolderTableName()
```

AST · строки 186–189

```
188 Возвращает Private::TableName
```

<a id="sym-1116128"></a>

## UE::Editor::DataStorage::ActorFolders::SetFolderColumns

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 191 · function

```
void UE::Editor::DataStorage::ActorFolders::SetFolderColumns(ICoreProvider * Storage,RowHandle Row,UWorld * World,const FFolder & Folder)
```

AST · строки 191–213

```
193 Вызывает Storage->AddColumn(Row, FTypedElementWorldColumn{.World = TWeakObjectPtr<UWorld>(World)})
197 Если (World->IsPlayInEditor())
199   Вызывает Storage->AddColumn<FPieObjectTag>(Row)
202 Вызывает Storage->AddColumn(Row, FFolderCompatibilityColumn{.Folder = Folder})
203 Вызывает Storage->AddColumn(Row, FRootObjectColumn{.RootObject = Folder.GetRootObject()})
205 Если (UActorFolder* ActorFolder = Folder.GetActorFolder())
207   Вызывает Storage->AddColumn(Row, FTypedElementUObjectColumn{.Object = ActorFolder})
208   Вызывает Storage->AddColumn(Row, FTypedElementClassTypeInfoColumn{ .TypeInfo = UActorFolder::StaticClass() })
212 Вызывает Storage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
```

<a id="sym-1116129"></a>

## UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 215 · function

```
RowHandle UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds(ICoreProvider * Storage,const FFolder & Folder,UWorld * World,bool bRecursivelyAddParents)
```

AST · строки 215–243

```
219 Если (bRecursivelyAddParents)
221   Если (FFolder ParentFolder = Folder.GetParent(); !ParentFolder.IsNone())
223     Вызывает RegisterFolderInTeds(Storage, ParentFolder, World, bRecursivelyAddParents)
227 Объявляет — RowHandle ExistingRow = LookupMappedRow(Storage, Folder);
229 Если (Storage->IsRowAvailable(ExistingRow))
231   Возвращает ExistingRow
234 Объявляет — RowHandle FolderRow = Private::RegisterFolder_Internal(Storage, Folder);
236 Если (Storage->IsRowAvailable(FolderRow))
238   Вызывает SetFolderColumns(Storage, FolderRow, World, Folder)
239   Возвращает FolderRow
242 Возвращает InvalidRowHandle
```

<a id="sym-1116130"></a>

## UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 245 · function

```
void UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds(IQueryContext & Context,ICoreProvider * Storage,const FFolder & Folder,TWeakObjectPtr<UWorld> World,bool bRecursivelyAddParents)
```

AST · строки 245–271

```
247 Операция — struct FRegisterFolderCommand { void operator()() const { if (UWorld* World = WorldPtr.Get()) { RegisterFolderInTeds(Storage, Folder, World, bRecursivelyAddParents); } } ICoreProvider* Storage; FFolder Folder; TWeakObjectPtr<UWorld> WorldPtr; bool bRecursivelyAddParents; }
263 Объявляет — FRegisterFolderCommand Command { .Storage = Storage, .Folder = Folder, .WorldPtr = World, .bRecursivelyAddParents = bRecursivelyAddParents };
270 Вызывает Context.PushCommand(Command)
```

<a id="sym-1116131"></a>

## UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds::FRegisterFolderCommand::operator ()

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 249 · function

```
void UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds::FRegisterFolderCommand::operator ()() const
```

AST · строки 249–255

```
251 Если (UWorld* World = WorldPtr.Get())
253   Вызывает RegisterFolderInTeds(Storage, Folder, World, bRecursivelyAddParents)
```

<a id="sym-1116132"></a>

## UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 273 · function

```
void UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds(ICoreProvider * Storage,const FFolder & Folder)
```

Передаёт управление Private::UnregisterFolder_Internal с аргументами Storage, Folder. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Private::UnregisterFolder_Internal(Storage, Folder)
```

<a id="sym-1116133"></a>

## UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 278 · function

```
void UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds(IQueryContext & Context,ICoreProvider * Storage,const FFolder & Folder)
```

AST · строки 278–297

```
280 Операция — struct FUnregisterFolderCommand { void operator()() const { UnregisterFolderFromTeds(Storage, Folder); } ICoreProvider* Storage; FFolder Folder; }
291 Объявляет — FUnregisterFolderCommand Command { .Storage = Storage, .Folder = Folder, };
296 Вызывает Context.PushCommand(Command)
```

<a id="sym-1116134"></a>

## UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds::FUnregisterFolderCommand::operator ()

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 282 · function

```
void UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds::FUnregisterFolderCommand::operator ()() const
```

Передаёт управление UnregisterFolderFromTeds с аргументами Storage, Folder. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает UnregisterFolderFromTeds(Storage, Folder)
```

<a id="sym-1116135"></a>

## UE::Editor::DataStorage::ActorFolders::LookupMappedRow

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 299 · function

```
RowHandle UE::Editor::DataStorage::ActorFolders::LookupMappedRow(const ICoreProvider * Storage,const FFolder & Folder)
```

AST · строки 299–302

```
301 Возвращает Storage->LookupMappedRow(GetFolderMappingDomain(Folder), GetFolderIndex(Folder))
```

<a id="sym-1116136"></a>

## UE::Editor::DataStorage::ActorFolders::LookupMappedRow

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 304 · function

```
RowHandle UE::Editor::DataStorage::ActorFolders::LookupMappedRow(const IQueryContext & Context,const FFolder & Folder)
```

AST · строки 304–307

```
306 Возвращает Context.LookupMappedRow(GetFolderMappingDomain(Folder), GetFolderIndex(Folder))
```

<a id="sym-1116137"></a>

## UE::Editor::DataStorage::ActorFolders::RemapFolder

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 309 · function

```
RowHandle UE::Editor::DataStorage::ActorFolders::RemapFolder(ICoreProvider * Storage,const FFolder & InOldFolder,const FFolder & InNewFolder,UWorld * World)
```

AST · строки 309–332

```
311 Если (!InNewFolder.GetActorFolder())
314   Объявляет — FMapKey OldIndex = GetFolderIndex(InOldFolder);
315   Объявляет — FMapKey NewIndex = GetFolderIndex(InNewFolder);
319   Если (OldIndex != NewIndex && Storage->IsRowAvailable(Storage->LookupMappedRow(GetFolderMappingDomain(InOldFolder), OldIndex)))
321     Вызывает Storage->RemapRow(GetFolderMappingDomain(InNewFolder), OldIndex, NewIndex)
325 Объявляет — RowHandle NewFolderRow = LookupMappedRow(Storage, InNewFolder);
329 Вызывает SetFolderColumns(Storage, NewFolderRow, World, InNewFolder)
331 Возвращает NewFolderRow
```

<a id="sym-1116138"></a>

## UE::Editor::DataStorage::ActorFolders::SetUnresolvedFolderParent

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 334 · function

```
void UE::Editor::DataStorage::ActorFolders::SetUnresolvedFolderParent(IQueryContext & Context,RowHandle ChildRow,const FFolder & ParentFolder)
```

AST · строки 334–338

```
336 Объявляет — FMapKey ParentIndex = GetFolderIndex(ParentFolder);
337 Вызывает Context.SetUnresolvedParent(ChildRow, ParentIndex, GetFolderMappingDomain(ParentFolder))
```

<a id="sym-1116139"></a>

## UE::Editor::DataStorage::ActorFolders::GetFolderMappingDomain

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 340 · function

```
FName UE::Editor::DataStorage::ActorFolders::GetFolderMappingDomain(const FFolder & Folder)
```

AST · строки 340–349

```
343 Если (Folder.GetActorFolder())
345   Возвращает ICompatibilityProvider::ObjectMappingDomain
348 Возвращает Private::MappingDomain
```

<a id="sym-1116140"></a>

## UE::Editor::DataStorage::ActorFolders::GetFolderIndex

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 351 · function

```
FMapKey UE::Editor::DataStorage::ActorFolders::GetFolderIndex(const FFolder & Folder)
```

AST · строки 351–363

```
354 Если (UActorFolder* ActorFolder = Folder.GetActorFolder())
356   Возвращает FMapKey(ActorFolder)
358 Иначе
361   Возвращает FMapKey(static_cast<uint64>(HashCombine(GetTypeHash(Folder.GetRootObject()), GetTypeHash(Folder))))
```

<a id="sym-1116141"></a>

## UE::Editor::DataStorage::ActorFolders::FixupActorPostDuplicate

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 365 · function

```
void UE::Editor::DataStorage::ActorFolders::FixupActorPostDuplicate(AActor * Actor)
```

AST · строки 365–396

```
367 Объявляет — using namespace UE::Editor::DataStorage;
369 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
371   Объявляет — FFolder ParentFolder = Actor->GetFolder();
373   Объявляет — RowHandle FolderRow = LookupMappedRow(Storage, ParentFolder);
387   Если (FFolderDuplicateEventColumn* Column = Storage->GetColumn<FFolderDuplicateEventColumn>(FolderRow))
390     Если (Actor->GetFolderRootObject() == Column->DuplicatedFolder.GetRootObject())
392       Вызывает Actor->SetFolderPath_Recursively(Column->DuplicatedFolder.GetPath())
```

<a id="sym-1116142"></a>

## UE::Editor::DataStorage::ActorFolders::DeselectFolderIfSelected

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 398 · function

```
bool UE::Editor::DataStorage::ActorFolders::DeselectFolderIfSelected(ICoreProvider * Storage,const FFolder & InFolder)
```

AST · строки 398–436

```
400 Если (!GEditor || !Storage)
402   Возвращает false
405 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
406 Если (!SelectedActors)
408   Возвращает false
411 Объявляет — UTypedElementSelectionSet* SelectionSet = SelectedActors->GetElementSelectionSet();
412 Если (!SelectionSet)
414   Возвращает false
417 Объявляет — const RowHandle Row = LookupMappedRow(Storage, InFolder);
418 Если (!Storage->IsRowAvailable(Row))
420   Возвращает false
423 Объявляет — const FTypedElementHandle Handle = UE::Editor::ActorFolders::AcquireTypedElementHandle(Row, /*bAllowCreate*/false);
424 Если (!Handle || !SelectionSet->IsElementSelected(Handle, FTypedElementIsSelectedOptions()))
426   Возвращает false
429 Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetWarnIfLocked(false) .SetChildElementInclusionMethod(ETypedElementChildInclusionMethod::Recursive);
434 Вызывает SelectionSet->DeselectElement(Handle, SelectionOptions)
435 Возвращает true
```

<a id="sym-1116143"></a>

## UE::Editor::DataStorage::ActorFolders::SelectFolder

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 438 · function

```
void UE::Editor::DataStorage::ActorFolders::SelectFolder(ICoreProvider * Storage,const FFolder & InFolder)
```

AST · строки 438–472

```
440 Если (!GEditor || !Storage)
442   Завершает вызов без значения
445 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
446 Если (!SelectedActors)
448   Завершает вызов без значения
451 Объявляет — UTypedElementSelectionSet* SelectionSet = SelectedActors->GetElementSelectionSet();
452 Если (!SelectionSet)
454   Завершает вызов без значения
457 Объявляет — const RowHandle Row = LookupMappedRow(Storage, InFolder);
458 Если (!Storage->IsRowAvailable(Row))
460   Завершает вызов без значения
463 Если (FTypedElementHandle Handle = UE::Editor::ActorFolders::AcquireTypedElementHandle(Row, /*bAllowCreate*/true))
465   Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetWarnIfLocked(false) .SetChildElementInclusionMethod(ETypedElementChildInclusionMethod::Recursive);
470   Вызывает SelectionSet->SelectElement(Handle, SelectionOptions)
```

<a id="sym-1116144"></a>

## UE::Editor::DataStorage::ActorFolders::GetEditorParentForActor

Source/Editor/UnrealEd/Private/ActorFolders/TedsActorFolderUtils.cpp, строка 474 · function

```
bool UE::Editor::DataStorage::ActorFolders::GetEditorParentForActor(const AActor * InActor,FName & OutParentMappingDomain,FMapKey & OutParentMappingKey)
```

AST · строки 474–477

```
476 Возвращает Private::GetEditorParentForActor_Internal(InActor, OutParentMappingDomain, OutParentMappingKey, FFolder())
```

<a id="sym-1116145"></a>

## UTedsActorFolderTypedElementFactory::PreRegister

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.cpp, строка 13 · function

```
void UTedsActorFolderTypedElementFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

Передаёт управление FCoreDelegates::OnEnginePreExit.AddUObject с аргументами this, &UTedsActorFolderTypedElementFactory::OnEnginePreExit. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FCoreDelegates::OnEnginePreExit.AddUObject(this, &UTedsActorFolderTypedElementFactory::OnEnginePreExit)
```

<a id="sym-1116146"></a>

## UTedsActorFolderTypedElementFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.cpp, строка 18 · function

```
void UTedsActorFolderTypedElementFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 18–64

```
20 Объявляет — using namespace UE::Editor::DataStorage::Queries;
22 Вызывает DataStorage.RegisterQuery( Select( TEXT("Generated TypedElement handle for folder"), FObserver::OnAdd<FFolderCompatibilityColumn>().SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle RowHandle) { constexpr bool bAllowCreate = true; FTypedElementHandle Handle = UE::Editor::ActorFolders::AcquireTypedElementHandle(RowHandle, bAllowCreate); Context.AddColumn(RowHandle, Compatibility::FTypedElementColumn { .Handle = MoveTemp(Handle) }); }) .Compile())
38 Вызывает DataStorage.RegisterQuery( Select( TEXT("Destroy TypedElement handle for folder"), FObserver::OnRemove<FFolderCompatibilityColumn>().SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle RowHandle) { UE::Editor::ActorFolders::DestroyTypedElementHandle(RowHandle); // Not necessary since this implies the folder row is being removed, but still good to do just in case that assumption changes Context.RemoveColumns<Compatibility::FTypedElementColumn>(RowHandle); }) .Compile())
52 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove folder duplicate event column"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PostUpdate)), [](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns<FFolderDuplicateEventColumn>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount())); } ) .Where() .All<FFolderDuplicateEventColumn>() .Compile())
```

<a id="sym-1116147"></a>

## UTedsActorFolderTypedElementFactory::RegisterQueries::__anonc1f1db3b0102

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.cpp, строка 27 · function

```
UTedsActorFolderTypedElementFactory::RegisterQueries::__anonc1f1db3b0102(IQueryContext& Context, RowHandle RowHandle)
```

Лямбда AST · строки 27–35

```
26 Захват лямбды — []
28 Объявляет — constexpr bool bAllowCreate = true;
29 Объявляет — FTypedElementHandle Handle = UE::Editor::ActorFolders::AcquireTypedElementHandle(RowHandle, bAllowCreate);
31 Вызывает Context.AddColumn(RowHandle, Compatibility::FTypedElementColumn { .Handle = MoveTemp(Handle) })
```

<a id="sym-1116148"></a>

## UTedsActorFolderTypedElementFactory::RegisterQueries::__anonc1f1db3b0202

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.cpp, строка 43 · function

```
UTedsActorFolderTypedElementFactory::RegisterQueries::__anonc1f1db3b0202(IQueryContext& Context, RowHandle RowHandle)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — []
44 Вызывает UE::Editor::ActorFolders::DestroyTypedElementHandle(RowHandle)
47 Вызывает Context.RemoveColumns<Compatibility::FTypedElementColumn>(RowHandle)
```

<a id="sym-1116149"></a>

## UTedsActorFolderTypedElementFactory::RegisterQueries::__anonc1f1db3b0302

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.cpp, строка 57 · function

```
UTedsActorFolderTypedElementFactory::RegisterQueries::__anonc1f1db3b0302(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — []
58 Вызывает Context.RemoveColumns<FFolderDuplicateEventColumn>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()))
```

<a id="sym-1116150"></a>

## UTedsActorFolderTypedElementFactory::OnEnginePreExit

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.cpp, строка 66 · function

```
void UTedsActorFolderTypedElementFactory::OnEnginePreExit()
```

AST · строки 66–78

```
68 Объявляет — using namespace UE::Editor::DataStorage;
74 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
76   Вызывает Storage->RemoveAllRowsWithColumns({FFolderCompatibilityColumn::StaticStruct()})
```

<a id="sym-1116151"></a>

## UTedsActorFolderTypedElementFactory::~UTedsActorFolderTypedElementFactory

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.h, строка 30 · prototype

```
UTedsActorFolderTypedElementFactory::~UTedsActorFolderTypedElementFactory()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1116152"></a>

## UTedsActorFolderTypedElementFactory::PreRegister

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.h, строка 32 · prototype

```
void UTedsActorFolderTypedElementFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116145)

<a id="sym-1116153"></a>

## UTedsActorFolderTypedElementFactory::RegisterQueries

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.h, строка 33 · prototype

```
void UTedsActorFolderTypedElementFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116146)

<a id="sym-1116154"></a>

## UTedsActorFolderTypedElementFactory::OnEnginePreExit

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementFactory.h, строка 36 · prototype

```
void UTedsActorFolderTypedElementFactory::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116150)

<a id="sym-1116155"></a>

## UE::Editor::ActorFolders::TypedElements::Private::GetFolderDataFromHandles

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 37 · function

```
void UE::Editor::ActorFolders::TypedElements::Private::GetFolderDataFromHandles(DataStorage::ICoreProvider * Storage,TArrayView<const FTypedElementHandle> InElementHandles,TArray<FFolderData> & OutFolderData)
```

AST · строки 37–48

```
39 Перебор — for (const FTypedElementHandle& Handle : InElementHandles)
41   Объявляет — DataStorage::RowHandle FolderRow = GetFolderRow(Handle);
43   Если (FFolderCompatibilityColumn* FolderColumn = Storage->GetColumn<FFolderCompatibilityColumn>(FolderRow))
45     Вызывает OutFolderData.Add(FFolderData{.Folder = FolderColumn->Folder, .FolderRow = FolderRow})
```

<a id="sym-1116156"></a>

## UE::Editor::ActorFolders::TypedElements::Private::DuplicateFolders_Internal

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 52 · function

```
void UE::Editor::ActorFolders::TypedElements::Private::DuplicateFolders_Internal(DataStorage::ICoreProvider & Storage,TArray<FFolderData> FoldersToDuplicate,UWorld & InWorld,TArray<FTypedElementHandle> & OutDuplicatedFolders)
```

AST · строки 52–107

```
54 Объявляет — using namespace UE::Editor::DataStorage;
55 Объявляет — using namespace UE::Editor::DataStorage::ActorFolders;
57 Объявляет — using namespace UE::Editor::ActorFolders;
60 Объявляет — FFolder::FRootObject FoldersEditRootObject = FFolder::GetOptionalFolderRootObject(InWorld.GetCurrentLevel()).Get(FFolder::GetWorldRootFolder(&InWorld).GetRootObject());
64 Вызывает FoldersToDuplicate.Sort([](const FFolderData& FolderA, const FFolderData& FolderB) { return FolderA.Folder.GetPath().LexicalLess(FolderB.Folder.GetPath()); })
70 Объявляет — TMap<FName, FName> CacheFolderMap;
72 Перебор — for (const FFolderData& Folder : FoldersToDuplicate)
74   Объявляет — FName FolderPath = Folder.Folder.GetPath();
75   Объявляет — FName ParentPath = FEditorFolderUtils::GetParentPath(FolderPath);
76   Объявляет — FName LeafName = FEditorFolderUtils::GetLeafName(FolderPath);
77   Если (LeafName != TEXT(""))
79     Если (FName* NewParentPath = CacheFolderMap.Find(ParentPath))
81       Записывает в ParentPath значение *NewParentPath
83     Объявляет — FFolder NewFolderPath = FActorFolders::Get().GetFolderName(InWorld, FFolder(FoldersEditRootObject, ParentPath), LeafName);
84     Вызывает CacheFolderMap.Add(FolderPath, NewFolderPath.GetPath())
88 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ActorFolderTypedElements", "DuplicateFolders", "Duplicate Folders"));
90 Перебор — for (const FFolderData& Folder : FoldersToDuplicate)
92   Если (FName* NewFolderName = CacheFolderMap.Find(Folder.Folder.GetPath()))
94     Объявляет — FFolder NewFolder(FoldersEditRootObject, *NewFolderName);
96     Если (FActorFolders::Get().CreateFolder(InWorld, NewFolder))
98       Вызывает OutDuplicatedFolders.Add(AcquireTypedElementHandle(LookupMappedRow(&Storage, NewFolder), true))
103       Вызывает Storage.AddColumn(Folder.FolderRow, FFolderDuplicateEventColumn{.DuplicatedFolder = NewFolder})
```

<a id="sym-1116157"></a>

## UE::Editor::ActorFolders::TypedElements::Private::DuplicateFolders_Internal::__anon4e8236670102

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 65 · function

```
UE::Editor::ActorFolders::TypedElements::Private::DuplicateFolders_Internal::__anon4e8236670102(const FFolderData& FolderA, const FFolderData& FolderB)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает FolderA.Folder.GetPath().LexicalLess(FolderB.Folder.GetPath())
```

<a id="sym-1116158"></a>

## UActorFolderTypedElementBridgeInterface::GetRowHandle

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 114 · function

```
FTedsRowHandle UActorFolderTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

AST · строки 114–117

```
116 Возвращает FTedsRowHandle(UE::Editor::ActorFolders::GetFolderRow(InElementHandle))
```

<a id="sym-1116159"></a>

## UActorFolderElementWorldInterface::GetOwnerLevel

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 123 · function

```
ULevel * UActorFolderElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

AST · строки 123–139

```
125 Объявляет — using namespace UE::Editor::DataStorage;
126 Объявляет — using namespace UE::Editor::ActorFolders;
128 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
130   Объявляет — RowHandle FolderRow = GetFolderRow(InElementHandle);
132   Если (FTypedElementLevelColumn* LevelColumn = Storage->GetColumn<FTypedElementLevelColumn>(FolderRow))
134     Возвращает LevelColumn->Level.Get()
138 Возвращает nullptr
```

<a id="sym-1116160"></a>

## UActorFolderElementWorldInterface::GetOwnerWorld

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 141 · function

```
UWorld * UActorFolderElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

AST · строки 141–157

```
143 Объявляет — using namespace UE::Editor::DataStorage;
144 Объявляет — using namespace UE::Editor::ActorFolders;
146 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
148   Объявляет — RowHandle FolderRow = GetFolderRow(InElementHandle);
150   Если (FTypedElementWorldColumn* WorldColumn = Storage->GetColumn<FTypedElementWorldColumn>(FolderRow))
152     Возвращает WorldColumn->World.Get()
156 Возвращает nullptr
```

<a id="sym-1116161"></a>

## UActorFolderElementWorldInterface::CanScaleElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 159 · function

```
bool UActorFolderElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–162

```
161 Возвращает false
```

<a id="sym-1116162"></a>

## UActorFolderElementWorldInterface::FindSuitableTransformAtPoint

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 164 · function

```
bool UActorFolderElementWorldInterface::FindSuitableTransformAtPoint(const FTypedElementHandle & InElementHandle,const FTransform & InPotentialTransform,FTransform & OutSuitableTransform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–168

```
167 Возвращает false
```

<a id="sym-1116163"></a>

## UActorFolderElementWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 170 · function

```
bool UActorFolderElementWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

Возвращает результат CVarEnableInterface->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает CVarEnableInterface->GetBool()
```

<a id="sym-1116164"></a>

## UActorFolderElementWorldInterface::DeleteElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 175 · function

```
bool UActorFolderElementWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 175–275

```
180 Объявляет — using namespace UE::Editor::DataStorage;
181 Объявляет — using namespace UE::Editor::ActorFolders;
182 Объявляет — using namespace UE::Editor::ActorFolders::TypedElements::Private;
184 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
187   Объявляет — TArray<FFolderData> FoldersToDelete;
188   Вызывает GetFolderDataFromHandles(Storage, InElementHandles, FoldersToDelete)
191   Вызывает FoldersToDelete.Sort([](const FFolderData& FolderA, const FFolderData& FolderB) { return FolderB.Folder.GetPath().LexicalLess(FolderA.Folder.GetPath()); })
196   Объявляет — FHierarchyHandle FolderHierarchy = Storage->FindHierarchyByName("EditorObjectHierarchy");
198   Операция — struct FMatchFolder { FMatchFolder(const FFolder& InFolder) : Folder(InFolder) {} const FFolder Folder; bool operator()(const FFolderData& Entry) { return Folder == Entry.Folder; } }
211   Перебор — for (const FFolderData& Folder : FoldersToDelete)
214     Объявляет — FFolder NewParentPath = Folder.Folder.GetParent();
215     Цикл с условием — while (!NewParentPath.IsNone() && FoldersToDelete.FindByPredicate(FMatchFolder(NewParentPath)))
217       Записывает в NewParentPath значение NewParentPath.GetParent()
222     Объявляет — TArray<RowHandle> Children;
224     Вызывает Storage->IterateChildren(FolderHierarchy, Folder.FolderRow, [&Children](const ICoreProvider& Context, RowHandle Child) { Children.Add(Child); return true; })
230     Перебор — for (RowHandle ChildRow : Children)
233       Если (Storage->HasColumns<FTypedElementActorTag>(ChildRow))
235         Объявляет — FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(ChildRow);
236         Объявляет — FTypedElementLevelColumn* LevelColumn = Storage->GetColumn<FTypedElementLevelColumn>(ChildRow);
237         Если (ObjectColumn && LevelColumn && LevelColumn->Level.IsValid())
240           Если (!LevelColumn->Level->IsUsingActorFolders())
242             Если (AActor* Actor = Cast<AActor>(ObjectColumn->Object.Get()))
244               Вызывает Actor->SetFolderPath_Recursively(NewParentPath.GetPath())
250       Иначе
250         Если (FFolderCompatibilityColumn* FolderCompatibilityColumn = Storage->GetColumn<FFolderCompatibilityColumn>(ChildRow))
253           Если (!Storage->HasColumns<FTypedElementUObjectColumn>(ChildRow))
255             Объявляет — const FFolder NewPath = FActorFolders::Get().GetFolderName(*InWorld, NewParentPath, FolderCompatibilityColumn->Folder.GetLeafName());
256             Вызывает FActorFolders::Get().RenameFolderInWorld(*InWorld, FolderCompatibilityColumn->Folder, NewPath)
262     Вызывает FActorFolders::Get().DeleteFolder(*InWorld, Folder.Folder)
266   Если (InSelectionSet)
268     Вызывает InSelectionSet->DeselectElements(InElementHandles, FTypedElementSelectionOptions())
271   Возвращает true
274 Возвращает false
```

<a id="sym-1116165"></a>

## UActorFolderElementWorldInterface::DeleteElements::__anon4e8236670202

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 192 · function

```
UActorFolderElementWorldInterface::DeleteElements::__anon4e8236670202(const FFolderData& FolderA, const FFolderData& FolderB)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — []
193 Возвращает FolderB.Folder.GetPath().LexicalLess(FolderA.Folder.GetPath())
```

<a id="sym-1116166"></a>

## UActorFolderElementWorldInterface::DeleteElements::FMatchFolder::FMatchFolder

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 200 · function

```
UActorFolderElementWorldInterface::DeleteElements::FMatchFolder::FMatchFolder(const FFolder & InFolder)
```

AST · строки 200–201

```
201 Инициализирует — : Folder(InFolder)
201 Пустое тело функции.
```

<a id="sym-1116167"></a>

## UActorFolderElementWorldInterface::DeleteElements::FMatchFolder::operator ()

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 205 · function

```
bool UActorFolderElementWorldInterface::DeleteElements::FMatchFolder::operator ()(const FFolderData & Entry)
```

Результат определяет оператор == для левого операнда Folder и правого операнда Entry.Folder.

AST · строки 205–208

```
207 Возвращает Folder == Entry.Folder
```

<a id="sym-1116168"></a>

## UActorFolderElementWorldInterface::DeleteElements::__anon4e8236670302

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 225 · function

```
UActorFolderElementWorldInterface::DeleteElements::__anon4e8236670302(const ICoreProvider& Context, RowHandle Child)
```

Лямбда AST · строки 225–228

```
224 Захват лямбды — [&Children]
226 Вызывает Children.Add(Child)
227 Возвращает true
```

<a id="sym-1116169"></a>

## UActorFolderElementWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 277 · function

```
bool UActorFolderElementWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

Возвращает результат CVarEnableInterface->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает CVarEnableInterface->GetBool()
```

<a id="sym-1116170"></a>

## UActorFolderElementWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 282 · function

```
void UActorFolderElementWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 282–300

```
285 Объявляет — using namespace UE::Editor::DataStorage;
286 Объявляет — using namespace UE::Editor::ActorFolders;
287 Объявляет — using namespace UE::Editor::ActorFolders::TypedElements::Private;
289 Если (InWorld)
291   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
294     Объявляет — TArray<FFolderData> FoldersToDuplicate;
295     Вызывает GetFolderDataFromHandles(Storage, InElementHandles, FoldersToDuplicate)
297     Вызывает DuplicateFolders_Internal(*Storage, FoldersToDuplicate, *InWorld, OutNewElements)
```

<a id="sym-1116171"></a>

## UActorFolderElementWorldInterface::CanCopyElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 302 · function

```
bool UActorFolderElementWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

Возвращает результат CVarEnableInterface->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает CVarEnableInterface->GetBool()
```

<a id="sym-1116172"></a>

## UActorFolderElementWorldInterface::CopyElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 307 · function

```
void UActorFolderElementWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

AST · строки 307–338

```
309 Объявляет — using namespace UE::Editor::DataStorage;
310 Объявляет — using namespace UE::Editor::ActorFolders;
311 Объявляет — using namespace UE::Editor::ActorFolders::TypedElements::Private;
313 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
316   Объявляет — TArray<FFolderData> FoldersToDuplicate;
317   Вызывает GetFolderDataFromHandles(Storage, InElementHandles, FoldersToDuplicate)
321   Вызывает Out.Logf(TEXT("Begin FolderList\n"))
323   Перебор — for (const FFolderData& FolderData : FoldersToDuplicate)
325     Вызывает Out.Logf(TEXT("\tFolder=%s"), *FolderData.Folder.GetPath().ToString())
328     Если (UObject* RootObject = FolderData.Folder.GetRootObjectPtr())
330       Вызывает Out.Logf(TEXT(" RootObject=%s"), *RootObject->GetPathName())
332     Вызывает Out.Logf(TEXT("\n"))
336   Вызывает Out.Logf(TEXT("End FolderList\n"))
```

<a id="sym-1116173"></a>

## UActorFolderElementWorldInterface::GetPasteImporter

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 340 · function

```
TSharedPtr<FWorldElementPasteImporter> UActorFolderElementWorldInterface::GetPasteImporter()
```

AST · строки 340–343

```
342 Возвращает MakeShared<FActorFolderElementPasteImporter>()
```

<a id="sym-1116174"></a>

## FActorFolderElementPasteImporter::Import

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 345 · function

```
void FActorFolderElementPasteImporter::Import(FContext & Context)
```

AST · строки 345–404

```
347 Объявляет — using namespace UE::Editor::DataStorage;
348 Объявляет — using namespace UE::Editor::ActorFolders::TypedElements::Private;
350 Если (Context.World)
352   Вызывает ImportedFolders.Empty()
354   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
356     Объявляет — FStringView InText = Context.Text;
358     Объявляет — int32 Index = InText.Find(TEXT("Begin FolderList"));
360     Объявляет — TArray<FFolderData> FoldersToDuplicate;
362     Если (Index != INDEX_NONE)
364       Объявляет — FStringView TmpStr = InText.RightChop(Index);
365       Объявляет — const TCHAR* Buffer = TmpStr.GetData();
367       Объявляет — FString StrLine;
368       Цикл с условием — while (FParse::Line(&Buffer, StrLine))
370         Объявляет — const TCHAR* Str = *StrLine;
371         Объявляет — FString FolderName;
373         Если (FParse::Command(&Str, TEXT("Begin")) && FParse::Command(&Str, TEXT("FolderList")))
375           Переходит к следующей итерации — continue;
377         Иначе
377           Если (FParse::Command(&Str, TEXT("End")) && FParse::Command(&Str, TEXT("FolderList")))
379             Выходит из ближайшего цикла или switch — break;
381           Иначе
381             Если (FParse::Value(Str, TEXT("Folder="), FolderName))
384               Объявляет — FFolder::FRootObject RootObjectKey = FFolder::GetInvalidRootObject();
385               Объявляет — FString RootObjectPath;
386               Если (FParse::Value(Str, TEXT("RootObject="), RootObjectPath))
388                 Если (UObject* RootObject = FindObject<UObject>(nullptr, RootObjectPath))
390                   Записывает в RootObjectKey значение RootObject
394               Объявляет — FFolder Folder(RootObjectKey, FName(FolderName));
395               Вызывает FoldersToDuplicate.Add(FFolderData{.Folder = Folder, .FolderRow = ActorFolders::LookupMappedRow(Storage, Folder)})
400     Вызывает DuplicateFolders_Internal(*Storage, FoldersToDuplicate, *Context.World, ImportedFolders)
```

<a id="sym-1116175"></a>

## FActorFolderElementPasteImporter::GetImportedElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.cpp, строка 406 · function

```
TArray<FTypedElementHandle> FActorFolderElementPasteImporter::GetImportedElements()
```

AST · строки 406–409

```
408 Возвращает ImportedFolders
```

<a id="sym-1116176"></a>

## UActorFolderTypedElementBridgeInterface::GetRowHandle

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 31 · prototype

```
FTedsRowHandle UActorFolderTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116158)

<a id="sym-1116177"></a>

## UActorFolderElementWorldInterface::GetOwnerLevel

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 43 · prototype

```
ULevel * UActorFolderElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116159)

<a id="sym-1116178"></a>

## UActorFolderElementWorldInterface::GetOwnerWorld

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 44 · prototype

```
UWorld * UActorFolderElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116160)

<a id="sym-1116179"></a>

## UActorFolderElementWorldInterface::CanScaleElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 45 · prototype

```
bool UActorFolderElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116161)

<a id="sym-1116180"></a>

## UActorFolderElementWorldInterface::FindSuitableTransformAtPoint

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 46 · prototype

```
bool UActorFolderElementWorldInterface::FindSuitableTransformAtPoint(const FTypedElementHandle & InElementHandle,const FTransform & InPotentialTransform,FTransform & OutSuitableTransform)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116162)

<a id="sym-1116181"></a>

## UActorFolderElementWorldInterface::CanDeleteElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 47 · prototype

```
bool UActorFolderElementWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116163)

<a id="sym-1116182"></a>

## UActorFolderElementWorldInterface::DeleteElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 48 · prototype

```
bool UActorFolderElementWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116164)

<a id="sym-1116183"></a>

## UActorFolderElementWorldInterface::CanDuplicateElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 49 · prototype

```
bool UActorFolderElementWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116169)

<a id="sym-1116184"></a>

## UActorFolderElementWorldInterface::DuplicateElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 50 · prototype

```
void UActorFolderElementWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116170)

<a id="sym-1116185"></a>

## UActorFolderElementWorldInterface::CanCopyElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 51 · prototype

```
bool UActorFolderElementWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116171)

<a id="sym-1116186"></a>

## UActorFolderElementWorldInterface::CopyElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 52 · prototype

```
void UActorFolderElementWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116172)

<a id="sym-1116187"></a>

## UActorFolderElementWorldInterface::GetPasteImporter

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 53 · prototype

```
TSharedPtr<FWorldElementPasteImporter> UActorFolderElementWorldInterface::GetPasteImporter()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116173)

<a id="sym-1116188"></a>

## FActorFolderElementPasteImporter::Import

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 62 · prototype

```
void FActorFolderElementPasteImporter::Import(FContext & Context)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116174)

<a id="sym-1116189"></a>

## FActorFolderElementPasteImporter::GetImportedElements

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementInterfaces.h, строка 64 · prototype

```
TArray<FTypedElementHandle> FActorFolderElementPasteImporter::GetImportedElements()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116175)

<a id="sym-1116190"></a>

## UE::Editor::ActorFolders::UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 13 · prototype

```
UE::Editor::ActorFolders::UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FActorFolderElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-1116191"></a>

## UE::Editor::ActorFolders::CreateActorFolderElement

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 18 · function

```
TTypedElementOwner<FActorFolderElementData> UE::Editor::ActorFolders::CreateActorFolderElement(DataStorage::RowHandle FolderRow)
```

AST · строки 18–36

```
21 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
23 Объявляет — TTypedElementOwner<FActorFolderElementData> TypedElement;
24 Если (ensureMsgf(Registry, TEXT("Typed element was requested for before the registry was available.")))
26   Записывает в TypedElement значение Registry->CreateElement<FActorFolderElementData>(NAME_ActorFolder)
30 Если (TypedElement)
32   Записывает в TypedElement.GetDataChecked().FolderRow значение FolderRow
35 Возвращает TypedElement
```

<a id="sym-1116192"></a>

## UE::Editor::ActorFolders::AcquireTypedElementHandle

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 38 · function

```
FTypedElementHandle UE::Editor::ActorFolders::AcquireTypedElementHandle(DataStorage::RowHandle FolderRow,const bool bAllowCreate)
```

AST · строки 38–59

```
40 Объявляет — using namespace DataStorage;
42 Если (const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
44   Если (Storage->IsRowAvailable(FolderRow))
46     Объявляет — TTypedElementOwnerScopedAccess<FActorFolderElementData> EditorElement = bAllowCreate ? GActorFolderElementOwnerStore.FindOrRegisterElementOwner(FolderRow, [FolderRow]() { return CreateActorFolderElement(FolderRow); }) : GActorFolderElementOwnerStore.FindElementOwner(FolderRow);
51     Если (EditorElement)
53       Возвращает EditorElement->AcquireHandle()
58 Возвращает FTypedElementHandle()
```

<a id="sym-1116193"></a>

## UE::Editor::ActorFolders::AcquireTypedElementHandle::__anon116a55200102

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 48 · function

```
UE::Editor::ActorFolders::AcquireTypedElementHandle::__anon116a55200102()
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [FolderRow]
48 Возвращает CreateActorFolderElement(FolderRow)
```

<a id="sym-1116194"></a>

## UE::Editor::ActorFolders::DestroyTypedElementHandle

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 61 · function

```
void UE::Editor::ActorFolders::DestroyTypedElementHandle(DataStorage::RowHandle FolderRow)
```

AST · строки 61–76

```
63 Объявляет — TTypedElementOwner<FActorFolderElementData> EditorElement = GActorFolderElementOwnerStore.UnregisterElementOwner(FolderRow);
64 Если (!EditorElement)
66   Завершает вызов без значения
69 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
70 Если (!Registry)
72   Завершает вызов без значения
75 Вызывает Registry->DestroyElement(EditorElement)
```

<a id="sym-1116195"></a>

## UE::Editor::ActorFolders::GetFolderRow

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 78 · function

```
DataStorage::RowHandle UE::Editor::ActorFolders::GetFolderRow(const FTypedElementHandle & InElementHandle)
```

AST · строки 78–86

```
80 Если (const FActorFolderElementData* Element = InElementHandle.GetData<FActorFolderElementData>())
82   Возвращает Element->FolderRow
85 Возвращает DataStorage::InvalidRowHandle
```

<a id="sym-1116196"></a>

## UE::Editor::ActorFolders::GetFolder

Source/Editor/UnrealEd/Private/ActorFolders/TypedElements/ActorFolderTypedElementSupport.cpp, строка 88 · function

```
FFolder UE::Editor::ActorFolders::GetFolder(const FTypedElementHandle & InElementHandle)
```

AST · строки 88–103

```
90 Объявляет — using namespace DataStorage;
92 Если (const ICoreProvider* Storage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName))
94   Объявляет — RowHandle FolderRow = GetFolderRow(InElementHandle);
96   Если (const FFolderCompatibilityColumn* FolderCompatibilityColumn = Storage->GetColumn<FFolderCompatibilityColumn>(FolderRow))
98     Возвращает FolderCompatibilityColumn->Folder
102 Возвращает FFolder::GetInvalidFolder()
```

<a id="sym-1116197"></a>

## UActorGroupingUtils::SetGroupingActive

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 17 · function

```
void UActorGroupingUtils::SetGroupingActive(bool bInGroupingActive)
```

Выполняет присваивание bGroupingActive из bInGroupingActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в bGroupingActive значение bInGroupingActive
```

<a id="sym-1116198"></a>

## UActorGroupingUtils::Get

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 22 · function

```
UActorGroupingUtils * UActorGroupingUtils::Get()
```

Возвращает результат GEditor->GetActorGroupingUtils без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–26

```
25 Возвращает GEditor->GetActorGroupingUtils()
```

<a id="sym-1116199"></a>

## UActorGroupingUtils::GroupSelected

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 28 · function

```
AGroupActor * UActorGroupingUtils::GroupSelected()
```

AST · строки 28–52

```
30 Если (IsGroupingActive() && CanGroupSelectedActors())
32   Объявляет — TArray<AActor*> ActorsToAdd;
33   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
35     Вызывает ActorsToAdd.Add(CastChecked<AActor>(*It))
38   Если (ActorsToAdd.Num() > 0)
40     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "Group_Selected", "Group Selected"));
42     Объявляет — AGroupActor* GroupActor = GroupActors(ActorsToAdd);
43     Если (GroupActor)
45       Вызывает GEditor->SelectActor(GroupActor, /*bIsSelected*/true, /*bNotify*/false)
47     Возвращает GroupActor
51 Возвращает nullptr
```

<a id="sym-1116200"></a>

## UActorGroupingUtils::GroupActors

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 54 · function

```
AGroupActor * UActorGroupingUtils::GroupActors(const TArray<AActor * > & ActorsToGroup)
```

AST · строки 54–142

```
56 Если (IsGroupingActive() && CanGroupActors(ActorsToGroup))
58   Объявляет — ULevel* ActorLevel = nullptr;
59   Объявляет — TArray<AActor*> FinalActorList;
61   Объявляет — bool bActorsInSameLevel = true;
62   Перебор — for (AActor* Actor : ActorsToGroup)
64     Если (!IsValid(Actor))
66       Переходит к следующей итерации — continue;
69     Если (!ActorLevel)
71       Записывает в ActorLevel значение Actor->GetLevel()
73     Иначе
73       Если (ActorLevel != Actor->GetLevel())
75         Записывает в bActorsInSameLevel значение false
76         Выходит из ближайшего цикла или switch — break;
79     Если (Actor->IsA(AActor::StaticClass()) && !Actor->IsA(AGroupActor::StaticClass()))
83       Вызывает FinalActorList.Add(Actor)
87   Если (bActorsInSameLevel)
89     Если (FinalActorList.Num() > 1)
91       Вызывает check(ActorLevel)
93       Объявляет — UWorld* World = ActorLevel->OwningWorld;
94       Вызывает check(World)
96       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "Group_Regroup", "Regroup Ctrl+G"));
98       Объявляет — FActorSpawnParameters SpawnInfo;
99       Записывает в SpawnInfo.OverrideLevel значение ActorLevel
100       Объявляет — AGroupActor* SpawnedGroupActor = World->SpawnActor<AGroupActor>(SpawnInfo);
102       Объявляет — bool bActorsInSameFolder = true;
103       Объявляет — FName FolderPath;
105       Перебор — for (AActor* FinalActor : FinalActorList)
107         Вызывает SpawnedGroupActor->Add(*FinalActor)
109         Если (bActorsInSameFolder)
111           Если (FolderPath.IsNone())
113             Записывает в FolderPath значение FinalActor->GetFolderPath()
115           Иначе
115             Если (FolderPath != FinalActor->GetFolderPath())
117               Записывает в bActorsInSameFolder значение false
118               Записывает в FolderPath значение FName()
123       Вызывает SpawnedGroupActor->SetFolderPath(FolderPath)
124       Вызывает SpawnedGroupActor->CenterGroupLocation()
125       Вызывает SpawnedGroupActor->SetActorRotation(FinalActorList.Last()->GetActorRotation())
126       Вызывает SpawnedGroupActor->Lock()
128       Возвращает SpawnedGroupActor
132   Иначе
134     Объявляет — const FText NotificationErrorText = NSLOCTEXT("UnrealEd", "Group_CantCreateGroupMultipleLevels", "Can't group the selected actors because they are in different levels.");
135     Объявляет — FNotificationInfo Info(NotificationErrorText);
136     Записывает в Info.ExpireDuration значение 5.0f
137     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
141 Возвращает nullptr
```

<a id="sym-1116201"></a>

## UActorGroupingUtils::UngroupSelected

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 144 · function

```
void UActorGroupingUtils::UngroupSelected()
```

AST · строки 144–163

```
146 Если (IsGroupingActive())
148   Объявляет — TArray<AActor*> ActorsToUngroup;
150   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
152     Объявляет — AActor* Actor = CastChecked<AActor>(*It);
153     Вызывает ActorsToUngroup.Add(Actor)
156   Если (ActorsToUngroup.Num())
158     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "Ungroup_Selected", "Ungroup Selected"));
160     Вызывает UngroupActors(ActorsToUngroup)
```

<a id="sym-1116202"></a>

## UActorGroupingUtils::UngroupActors

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 165 · function

```
void UActorGroupingUtils::UngroupActors(const TArray<AActor * > & ActorsToUngroup)
```

AST · строки 165–197

```
167 Если (IsGroupingActive())
169   Объявляет — TArray<AGroupActor*> OutermostGroupActors;
171   Перебор — for (AActor* Actor : ActorsToUngroup)
174     Объявляет — AGroupActor* OutermostGroup = AGroupActor::GetRootForActor(Actor, true);
175     Если (OutermostGroup == NULL)
178       Записывает в OutermostGroup значение AGroupActor::GetParentForActor(Actor)
181     Если (OutermostGroup)
183       Вызывает OutermostGroupActors.AddUnique(OutermostGroup)
187   Если (OutermostGroupActors.Num())
189     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "Group_Disband", "Disband Group"));
190     Цикл — for (int32 GroupIndex = 0; GroupIndex < OutermostGroupActors.Num(); ++GroupIndex)
192       Объявляет — AGroupActor* GroupActor = OutermostGroupActors[GroupIndex];
193       Вызывает GroupActor->ClearAndRemove()
```

<a id="sym-1116203"></a>

## UActorGroupingUtils::LockSelectedGroups

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 199 · function

```
void UActorGroupingUtils::LockSelectedGroups()
```

AST · строки 199–205

```
201 Если (IsGroupingActive())
203   Вызывает AGroupActor::LockSelectedGroups()
```

<a id="sym-1116204"></a>

## UActorGroupingUtils::UnlockSelectedGroups

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 207 · function

```
void UActorGroupingUtils::UnlockSelectedGroups()
```

AST · строки 207–213

```
209 Если (IsGroupingActive())
211   Вызывает AGroupActor::UnlockSelectedGroups()
```

<a id="sym-1116205"></a>

## UActorGroupingUtils::AddSelectedToGroup

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 215 · function

```
void UActorGroupingUtils::AddSelectedToGroup()
```

AST · строки 215–221

```
217 Если (IsGroupingActive() && CanGroupSelectedActors())
219   Вызывает AGroupActor::AddSelectedActorsToSelectedGroup()
```

<a id="sym-1116206"></a>

## UActorGroupingUtils::RemoveSelectedFromGroup

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 224 · function

```
void UActorGroupingUtils::RemoveSelectedFromGroup()
```

AST · строки 224–289

```
226 Если (IsGroupingActive())
228   Объявляет — TArray<AActor*> ActorsToRemove;
229   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
231     Объявляет — AActor* Actor = static_cast<AActor*>(*It);
232     Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
235     Объявляет — AGroupActor* GroupActor = Cast<AGroupActor>(Actor);
236     Если (GroupActor == NULL)
239       Записывает в GroupActor значение AGroupActor::GetParentForActor(Actor)
240       Если (GroupActor && !GroupActor->IsLocked())
242         Записывает в GroupActor значение NULL
246     Если (GroupActor)
249       Если (AGroupActor::GetParentForActor(GroupActor))
251         Вызывает ActorsToRemove.AddUnique(GroupActor)
254     Иначе
256       Вызывает ActorsToRemove.AddUnique(Actor)
260   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "Group_Remove", "Remove from Group"));
261   Цикл — for (int32 ActorIndex = 0; ActorIndex < ActorsToRemove.Num(); ++ActorIndex)
263     Объявляет — AActor* Actor = ActorsToRemove[ActorIndex];
264     Объявляет — AGroupActor* ActorGroup = AGroupActor::GetParentForActor(Actor);
266     Если (ActorGroup)
268       Объявляет — AGroupActor* ActorGroupParent = AGroupActor::GetParentForActor(ActorGroup);
269       Если (ActorGroupParent)
271         Вызывает ActorGroupParent->Add(*Actor)
272         Вызывает ActorGroupParent->CenterGroupLocation()
274       Иначе
276         Вызывает ActorGroup->Remove(*Actor)
277         Вызывает ActorGroup->CenterGroupLocation()
282   Вызывает GEditor->SelectNone(true, true)
283   Цикл — for (int32 ActorIndex = 0; ActorIndex < ActorsToRemove.Num(); ++ActorIndex)
285     Вызывает GEditor->SelectActor(ActorsToRemove[ActorIndex], true, false)
```

<a id="sym-1116207"></a>

## UActorGroupingUtils::AddCanGroupActorsDelegate

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 291 · function

```
void UActorGroupingUtils::AddCanGroupActorsDelegate(const FName & Owner,const FCanGroupActors & InGroupActorsFilter)
```

Передаёт управление CanGroupActorsDelegates.Emplace с аргументами Owner, InGroupActorsFilter. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает CanGroupActorsDelegates.Emplace(Owner, InGroupActorsFilter)
```

<a id="sym-1116208"></a>

## UActorGroupingUtils::RemoveCanGroupActorsDelegate

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 296 · function

```
void UActorGroupingUtils::RemoveCanGroupActorsDelegate(const FName & Owner)
```

Передаёт управление CanGroupActorsDelegates.Remove с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает CanGroupActorsDelegates.Remove(Owner)
```

<a id="sym-1116209"></a>

## UActorGroupingUtils::CanGroupActors

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 301 · function

```
bool UActorGroupingUtils::CanGroupActors(const TArray<AActor * > & ActorsToGroup) const
```

AST · строки 301–312

```
303 Перебор — for(const TPair<FName, FCanGroupActors>& Filter : CanGroupActorsDelegates)
305   Если (!Filter.Value.Execute(ActorsToGroup))
307     Возвращает false
311 Возвращает true
```

<a id="sym-1116210"></a>

## UActorGroupingUtils::CanGroupSelectedActors

Source/Editor/UnrealEd/Private/ActorGroupingUtils.cpp, строка 314 · function

```
bool UActorGroupingUtils::CanGroupSelectedActors() const
```

AST · строки 314–329

```
316 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
317 Объявляет — TArray<AActor*> Actors;
318 Вызывает ActorSelection->GetSelectedObjects(Actors)
320 Перебор — for(const TPair<FName, FCanGroupActors>& Filter : CanGroupActorsDelegates)
322   Если (!Filter.Value.Execute(Actors))
324     Возвращает false
328 Возвращает true
```

<a id="sym-1116211"></a>

## UAnalyticsPrivacySettings::UAnalyticsPrivacySettings

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 13 · function

```
UAnalyticsPrivacySettings::UAnalyticsPrivacySettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer) , bSendUsageData(true)
16 Пустое тело функции.
```

<a id="sym-1116212"></a>

## UAnalyticsPrivacySettings::GetToggleCategoryAndPropertyNames

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 19 · function

```
void UAnalyticsPrivacySettings::GetToggleCategoryAndPropertyNames(FName & OutCategory,FName & OutProperty) const
```

AST · строки 19–23

```
21 Записывает в OutCategory значение FName("Options")
22 Записывает в OutProperty значение FName("bSendUsageData")
```

<a id="sym-1116213"></a>

## UAnalyticsPrivacySettings::GetFalseStateLabel

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 25 · function

```
FText UAnalyticsPrivacySettings::GetFalseStateLabel() const
```

Возвращает результат LOCTEXT с аргументами "FalseStateLabel", "Don't Send". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("FalseStateLabel", "Don't Send")
```

<a id="sym-1116214"></a>

## UAnalyticsPrivacySettings::GetFalseStateTooltip

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 30 · function

```
FText UAnalyticsPrivacySettings::GetFalseStateTooltip() const
```

Возвращает результат LOCTEXT с аргументами "FalseStateTooltip", "Don't send Editor usage data to Epic Games.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("FalseStateTooltip", "Don't send Editor usage data to Epic Games.")
```

<a id="sym-1116215"></a>

## UAnalyticsPrivacySettings::GetFalseStateDescription

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 35 · function

```
FText UAnalyticsPrivacySettings::GetFalseStateDescription() const
```

Возвращает результат LOCTEXT с аргументами "FalseStateDescription", "By opting out you have chosen to not send Editor usage data to Epic Games. Please consider opting in to help improve Unreal Engine. Epic Games will never sell or trade individual usage data to / with third party organizations. If you enable this feature, we will collect information about how you use the editor, when you use the editor, the type of projects you are creating, how you interact with the various editor components and we would perform occasional checks on the type of hardware/OS you are using.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("FalseStateDescription", "By opting out you have chosen to not send Editor usage data to Epic Games. Please consider opting in to help improve Unreal Engine. Epic Games will never sell or trade individual usage data to / with third party organizations. If you enable this feature, we will collect information about how you use the editor, when you use the editor, the type of projects you are creating, how you interact with the various editor components and we would perform occasional checks on the type of hardware/OS you are using.")
```

<a id="sym-1116216"></a>

## UAnalyticsPrivacySettings::GetTrueStateLabel

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 40 · function

```
FText UAnalyticsPrivacySettings::GetTrueStateLabel() const
```

Возвращает результат LOCTEXT с аргументами "TrueStateLabel", "Send Usage Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("TrueStateLabel", "Send Usage Data")
```

<a id="sym-1116217"></a>

## UAnalyticsPrivacySettings::GetTrueStateTooltip

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 45 · function

```
FText UAnalyticsPrivacySettings::GetTrueStateTooltip() const
```

Возвращает результат LOCTEXT с аргументами "TrueStateTooltip", "Send your Editor usage data to Epic Games.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("TrueStateTooltip", "Send your Editor usage data to Epic Games.")
```

<a id="sym-1116218"></a>

## UAnalyticsPrivacySettings::GetTrueStateDescription

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 50 · function

```
FText UAnalyticsPrivacySettings::GetTrueStateDescription() const
```

Возвращает результат LOCTEXT с аргументами "TrueStateDescription", "By opting in you have chosen to send Editor usage data to Epic Games. Thank you for helping to improve Unreal Engine. Epic Games will never sell or trade individual usage data to / with third party organizations. We will collect information about how you use the editor, when you use the editor, the type of projects you are creating, how you interact with the various editor components and we perform occasional checks on the type of hardware/OS you are using.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("TrueStateDescription", "By opting in you have chosen to send Editor usage data to Epic Games. Thank you for helping to improve Unreal Engine. Epic Games will never sell or trade individual usage data to / with third party organizations. We will collect information about how you use the editor, when you use the editor, the type of projects you are creating, how you interact with the various editor components and we perform occasional checks on the type of hardware/OS you are using.")
```

<a id="sym-1116219"></a>

## UAnalyticsPrivacySettings::GetAdditionalInfoUrl

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 55 · function

```
FString UAnalyticsPrivacySettings::GetAdditionalInfoUrl() const
```

AST · строки 55–58

```
57 Возвращает FString(TEXT("http://epicgames.com/privacynotice"))
```

<a id="sym-1116220"></a>

## UAnalyticsPrivacySettings::GetAdditionalInfoUrlLabel

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 60 · function

```
FText UAnalyticsPrivacySettings::GetAdditionalInfoUrlLabel() const
```

Возвращает результат LOCTEXT с аргументами "HyperlinkLabel", "Epic Games Privacy Policy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает LOCTEXT("HyperlinkLabel", "Epic Games Privacy Policy")
```

<a id="sym-1116221"></a>

## UAnalyticsPrivacySettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 66 · function

```
void UAnalyticsPrivacySettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 66–82

```
68 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
70 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
71 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnalyticsPrivacySettings, bSendUsageData))
73   Вызывает OnSendFullUsageDataChanged()
75   Объявляет — FCrashOverrideParameters Params;
76   Записывает в Params.bSetCrashReportClientMessageText значение false
77   Записывает в Params.bSetGameNameSuffix значение false
78   Записывает в Params.SendUsageData значение bSendUsageData
80   Вызывает FCoreDelegates::CrashOverrideParamsChanged.Broadcast(Params)
```

<a id="sym-1116222"></a>

## UAnalyticsPrivacySettings::OnSendFullUsageDataChanged

Source/Editor/UnrealEd/Private/Analytics/AnalyticsPrivacySettings.cpp, строка 84 · function

```
void UAnalyticsPrivacySettings::OnSendFullUsageDataChanged()
```

AST · строки 84–108

```
86 Если (bSendUsageData)
89   Если (!FEngineAnalytics::IsAvailable())
91     Вызывает FEngineAnalytics::Initialize()
92     Если (FEngineAnalytics::IsAvailable())
94       Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString("Editor.Privacy.EndUserOptIn"))
98 Иначе
101   Если (FEngineAnalytics::IsAvailable())
103     Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString("Editor.Privacy.EndUserOptOut"))
104     Объявляет — const bool bIsEngineShutdown = false;
105     Вызывает FEngineAnalytics::Shutdown(bIsEngineShutdown)
```

<a id="sym-1116223"></a>

## UCrashReportsPrivacySettings::UCrashReportsPrivacySettings

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 14 · function

```
UCrashReportsPrivacySettings::UCrashReportsPrivacySettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
15 Инициализирует — : Super(ObjectInitializer) , bSendUnattendedBugReports(false)
18 Если (GConfig)
20   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), bSendUnattendedBugReports, GEditorSettingsIni)
```

<a id="sym-1116224"></a>

## UCrashReportsPrivacySettings::GetToggleCategoryAndPropertyNames

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 24 · function

```
void UCrashReportsPrivacySettings::GetToggleCategoryAndPropertyNames(FName & OutCategory,FName & OutProperty) const
```

AST · строки 24–28

```
26 Записывает в OutCategory значение FName("Options")
27 Записывает в OutProperty значение FName("bSendUnattendedBugReports")
```

<a id="sym-1116225"></a>

## UCrashReportsPrivacySettings::GetFalseStateLabel

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 30 · function

```
FText UCrashReportsPrivacySettings::GetFalseStateLabel() const
```

Возвращает результат LOCTEXT с аргументами "FalseStateLabel", "Don't Send". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("FalseStateLabel", "Don't Send")
```

<a id="sym-1116226"></a>

## UCrashReportsPrivacySettings::GetFalseStateTooltip

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 35 · function

```
FText UCrashReportsPrivacySettings::GetFalseStateTooltip() const
```

Возвращает результат LOCTEXT с аргументами "FalseStateTooltip", "Don't send unattended bug reports to Epic Games.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("FalseStateTooltip", "Don't send unattended bug reports to Epic Games.")
```

<a id="sym-1116227"></a>

## UCrashReportsPrivacySettings::GetFalseStateDescription

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 40 · function

```
FText UCrashReportsPrivacySettings::GetFalseStateDescription() const
```

Возвращает результат LOCTEXT с аргументами "FalseStateDescription", "By opting out you have chosen to not send Editor non-critical bug reports by default to Epic Games. Please consider opting in to help improve Unreal Engine. Please note that while this setting is disabled, we may ask you to share information about critical bugs, but sharing such information is optional. You can find out more at our Privacy Policy.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("FalseStateDescription", "By opting out you have chosen to not send Editor non-critical bug reports by default to Epic Games. Please consider opting in to help improve Unreal Engine. Please note that while this setting is disabled, we may ask you to share information about critical bugs, but sharing such information is optional. You can find out more at our Privacy Policy.")
```

<a id="sym-1116228"></a>

## UCrashReportsPrivacySettings::GetTrueStateLabel

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 45 · function

```
FText UCrashReportsPrivacySettings::GetTrueStateLabel() const
```

Возвращает результат LOCTEXT с аргументами "TrueStateLabel", "Send Unattended Bug Reports". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("TrueStateLabel", "Send Unattended Bug Reports")
```

<a id="sym-1116229"></a>

## UCrashReportsPrivacySettings::GetTrueStateTooltip

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 50 · function

```
FText UCrashReportsPrivacySettings::GetTrueStateTooltip() const
```

Возвращает результат LOCTEXT с аргументами "TrueStateTooltip", "Automatically send bug reports that don't require user attention to Epic Games .". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("TrueStateTooltip", "Automatically send bug reports that don't require user attention to Epic Games .")
```

<a id="sym-1116230"></a>

## UCrashReportsPrivacySettings::GetTrueStateDescription

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 55 · function

```
FText UCrashReportsPrivacySettings::GetTrueStateDescription() const
```

Возвращает результат LOCTEXT с аргументами "TrueStateDescription", "By opting in you have chosen to send Editor non-critical bug reports by default to Epic Games to help us improve Unreal Engine. Please note that if you turn off this setting, we may ask you to share information about critical bugs, but sharing such information is optional. You can find out more at our Privacy Policy.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("TrueStateDescription", "By opting in you have chosen to send Editor non-critical bug reports by default to Epic Games to help us improve Unreal Engine. Please note that if you turn off this setting, we may ask you to share information about critical bugs, but sharing such information is optional. You can find out more at our Privacy Policy.")
```

<a id="sym-1116231"></a>

## UCrashReportsPrivacySettings::GetAdditionalInfoUrl

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 60 · function

```
FString UCrashReportsPrivacySettings::GetAdditionalInfoUrl() const
```

AST · строки 60–63

```
62 Возвращает FString(TEXT("http://epicgames.com/privacynotice"))
```

<a id="sym-1116232"></a>

## UCrashReportsPrivacySettings::GetAdditionalInfoUrlLabel

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 65 · function

```
FText UCrashReportsPrivacySettings::GetAdditionalInfoUrlLabel() const
```

Возвращает результат LOCTEXT с аргументами "HyperlinkLabel", "Epic Games Privacy Policy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает LOCTEXT("HyperlinkLabel", "Epic Games Privacy Policy")
```

<a id="sym-1116233"></a>

## UCrashReportsPrivacySettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Analytics/CrashReportsPrivacySettings.cpp, строка 71 · function

```
void UCrashReportsPrivacySettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 71–83

```
73 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
74 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCrashReportsPrivacySettings, bSendUnattendedBugReports))
76   Объявляет — FCrashOverrideParameters Params;
77   Записывает в Params.bSetCrashReportClientMessageText значение false
78   Записывает в Params.bSetGameNameSuffix значение false
79   Записывает в Params.SendUnattendedBugReports значение bSendUnattendedBugReports
81   Вызывает FCoreDelegates::CrashOverrideParamsChanged.Broadcast(Params)
```

<a id="sym-1116234"></a>

## FEditorAnalytics::ReportEvent

Source/Editor/UnrealEd/Private/Analytics/EditorAnalytics.cpp, строка 16 · function

```
void FEditorAnalytics::ReportEvent(FString EventName,FString PlatformName,bool bHasCode)
```

AST · строки 16–20

```
18 Объявляет — TArray<FAnalyticsEventAttribute> Empty;
19 Вызывает ReportEvent(EventName, PlatformName, bHasCode, Empty)
```

<a id="sym-1116235"></a>

## FEditorAnalytics::ReportEvent

Source/Editor/UnrealEd/Private/Analytics/EditorAnalytics.cpp, строка 22 · function

```
void FEditorAnalytics::ReportEvent(FString EventName,FString PlatformName,bool bHasCode,const TArray<FAnalyticsEventAttribute> & ExtraParams)
```

AST · строки 22–36

```
24 Если ( FEngineAnalytics::IsAvailable() )
26   Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
27   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
28   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ProjectID"), ProjectSettings.ProjectID.ToString()))
29   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Platform"), PlatformName))
30   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ProjectType"), bHasCode ? TEXT("C++ Code") : TEXT("Content Only")))
31   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VanillaEditor"), (GEngine && GEngine->IsVanillaProduct()) ? TEXT("Yes") : TEXT("No")))
32   Вызывает ParamArray.Append(ExtraParams)
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent( EventName, ParamArray )
```

<a id="sym-1116236"></a>

## FEditorAnalytics::ReportEvent

Source/Editor/UnrealEd/Private/Analytics/EditorAnalytics.cpp, строка 38 · function

```
void FEditorAnalytics::ReportEvent(FString EventName,FString PlatformName,bool bHasCode,int32 ErrorCode,TArray<FAnalyticsEventAttribute> & ExtraParams)
```

AST · строки 38–55

```
40 Если ( FEngineAnalytics::IsAvailable() )
42   Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
43   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
44   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ProjectID"), ProjectSettings.ProjectID.ToString()))
45   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Platform"), PlatformName))
46   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ProjectType"), bHasCode ? TEXT("C++ Code") : TEXT("Content Only")))
47   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("VanillaEditor"), (GEngine && GEngine->IsVanillaProduct()) ? TEXT("Yes") : TEXT("No")))
48   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ErrorCode"), ErrorCode))
49   Объявляет — const FString ErrorMessage = TranslateErrorCode(ErrorCode);
50   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("ErrorName"), ErrorMessage))
51   Вызывает ParamArray.Append(ExtraParams)
53   Вызывает FEngineAnalytics::GetProvider().RecordEvent( EventName, ParamArray )
```

<a id="sym-1116237"></a>

## FEditorAnalytics::TranslateErrorCode

Source/Editor/UnrealEd/Private/Analytics/EditorAnalytics.cpp, строка 57 · function

```
FString FEditorAnalytics::TranslateErrorCode(int32 ErrorCode)
```

AST · строки 57–155

```
59 Выбор ветви — switch (ErrorCode)
61   Ветка EAnalyticsErrorCodes::UATNotFound
62     Возвращает TEXT("UAT Not Found")
63   Ветка EAnalyticsErrorCodes::Unknown
64     Возвращает TEXT("Unknown Error")
65   Ветка EAnalyticsErrorCodes::Arguments
66     Возвращает TEXT("Invalid Arguments")
67   Ветка EAnalyticsErrorCodes::UnknownCommand
68     Возвращает TEXT("Unknown Command")
69   Ветка EAnalyticsErrorCodes::SDKNotFound
70     Возвращает TEXT("SDK Not Found")
71   Ветка EAnalyticsErrorCodes::ProvisionNotFound
72     Возвращает TEXT("Provision Not Found")
73   Ветка EAnalyticsErrorCodes::CertificateNotFound
74     Возвращает TEXT("Certificate Not Found")
75   Ветка EAnalyticsErrorCodes::ManifestNotFound
76     Возвращает TEXT("Manifest Not Found")
77   Ветка EAnalyticsErrorCodes::KeyNotFound
78     Возвращает TEXT("Key Not Found in Manifest")
79   Ветка EAnalyticsErrorCodes::ProvisionExpired
80     Возвращает TEXT("Provision Has Expired")
81   Ветка EAnalyticsErrorCodes::CertificateExpired
82     Возвращает TEXT("Certificate Has Expired")
83   Ветка EAnalyticsErrorCodes::CertificateProvisionMismatch
84     Возвращает TEXT("Certificate Doesn't Match Provision")
85   Ветка EAnalyticsErrorCodes::LauncherFailed
86     Возвращает TEXT("LauncherWorker Failed to Launch")
87   Ветка EAnalyticsErrorCodes::UATLaunchFailure
88     Возвращает TEXT("UAT Failed to Launch")
89   Ветка EAnalyticsErrorCodes::UnknownCookFailure
90     Возвращает TEXT("Unknown Cook Failure")
91   Ветка EAnalyticsErrorCodes::UnknownDeployFailure
92     Возвращает TEXT("Unknown Deploy Failure")
93   Ветка EAnalyticsErrorCodes::UnknownBuildFailure
94     Возвращает TEXT("Unknown Build Failure")
95   Ветка EAnalyticsErrorCodes::UnknownPackageFailure
96     Возвращает TEXT("Unknown Package Failure")
97   Ветка EAnalyticsErrorCodes::UnknownLaunchFailure
98     Возвращает TEXT("Unknown Launch Failure")
99   Ветка EAnalyticsErrorCodes::StageMissingFile
100     Возвращает TEXT("Could not find file for staging")
101   Ветка EAnalyticsErrorCodes::FailedToCreateIPA
102     Возвращает TEXT("Failed to Create IPA")
103   Ветка EAnalyticsErrorCodes::FailedToCodeSign
104     Возвращает TEXT("Failed to Code Sign")
105   Ветка EAnalyticsErrorCodes::DeviceBackupFailed
106     Возвращает TEXT("Failed to backup device")
107   Ветка EAnalyticsErrorCodes::AppUninstallFailed
108     Возвращает TEXT("Failed to Uninstall app")
109   Ветка EAnalyticsErrorCodes::AppInstallFailed
110     Возвращает TEXT("Failed to Install app")
111   Ветка EAnalyticsErrorCodes::AppNotFound
112     Возвращает TEXT("App package file not found for Install")
113   Ветка EAnalyticsErrorCodes::StubNotSignedCorrectly
114     Возвращает TEXT("Stub not signed correctly.")
115   Ветка EAnalyticsErrorCodes::IPAMissingInfoPList
116     Возвращает TEXT("Failed to find Info.plist in IPA")
117   Ветка EAnalyticsErrorCodes::DeleteFile
118     Возвращает TEXT("Could not delete file")
119   Ветка EAnalyticsErrorCodes::DeleteDirectory
120     Возвращает TEXT("Could not delete directory")
121   Ветка EAnalyticsErrorCodes::CreateDirectory
122     Возвращает TEXT("Could not create directory")
123   Ветка EAnalyticsErrorCodes::CopyFile
124     Возвращает TEXT("Could not copy file")
125   Ветка EAnalyticsErrorCodes::OnlyOneObbFileSupported
126     Возвращает TEXT("Android packaging supports only exactly one obb/pak file")
127   Ветка EAnalyticsErrorCodes::FailureGettingPackageInfo
128     Возвращает TEXT("Failed to get package info from APK file")
129   Ветка EAnalyticsErrorCodes::OnlyOneTargetConfigurationSupported
130     Возвращает TEXT("Android is only able to package a single target configuration")
131   Ветка EAnalyticsErrorCodes::ObbNotFound
132     Возвращает TEXT("OBB/PAK file not found")
133   Ветка EAnalyticsErrorCodes::AndroidBuildToolsPathNotFound
134     Возвращает TEXT("Android build-tools directory not found")
135   Ветка EAnalyticsErrorCodes::NoApkSuitableForArchitecture
136     Возвращает TEXT("No APK suitable for architecture found")
137   Ветка EAnalyticsErrorCodes::FailedToDeleteStagingDirectory
138     Возвращает TEXT("Failed to delete staging directory.  This could be because something is currently using the staging directory (ps4/xbox/etc)")
139   Ветка EAnalyticsErrorCodes::MissingExecutable
140     Возвращает LOCTEXT("UATErrorMissingExecutable", "Missing UnrealGame binary.\nYou may have to build the UE project with your IDE. Alternatively, build using UnrealBuildTool with the commandline:\nUnrealGame <Platform> <Configuration>").ToString()
141   Ветка EAnalyticsErrorCodes::FilesInstallFailed
142     Возвращает TEXT("Failed to deploy files to device.  Check to make sure your device is connected.")
143   Ветка EAnalyticsErrorCodes::DeviceNotSetupForDevelopment
144     Возвращает TEXT("Failed to launch on device.  Make sure your device is currently unlocked and has been enabled for development by using a mobile provision including your device id.")
145   Ветка EAnalyticsErrorCodes::DeviceOSNewerThanSDK
146     Возвращает TEXT("Failed to launch on device.  Make sure your install of Xcode matches or is newer than the OS on your device.")
147   Ветка EAnalyticsErrorCodes::RemoteCertificatesNotFound
148     Возвращает TEXT("Failed to sign executable.  Make sure your developer certificates have been installed in the System Keychain on the remote Mac.")
149   Ветка EAnalyticsErrorCodes::SymbolizedSONotFound
150     Возвращает TEXT("Symbolized .so file not found")
151   Ветка EAnalyticsErrorCodes::AndroidOBBError
152     Возвращает TEXT("Failed to create valid OBB.  OBB may have exceeded 2 GiB limit; check log for details.")
154 Возвращает TEXT("Unknown Error")
```

<a id="sym-1116238"></a>

## FEditorAnalytics::ShouldElevateMessageThroughDialog

Source/Editor/UnrealEd/Private/Analytics/EditorAnalytics.cpp, строка 157 · function

```
bool FEditorAnalytics::ShouldElevateMessageThroughDialog(const int32 ErrorCode)
```

AST · строки 157–160

```
159 Возвращает (EAnalyticsErrorCodes::Type)ErrorCode == EAnalyticsErrorCodes::MissingExecutable
```

<a id="sym-1116239"></a>

## FEditorAnalytics::ReportBuildRequirementsFailure

Source/Editor/UnrealEd/Private/Analytics/EditorAnalytics.cpp, строка 162 · function

```
void FEditorAnalytics::ReportBuildRequirementsFailure(FString EventName,FString PlatformName,bool bHasCode,int32 Requirements)
```

AST · строки 162–190

```
164 Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
165 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), 0.0))
166 Если (Requirements & ETargetPlatformReadyStatus::SDKNotFound)
168   Вызывает ReportEvent(EventName, PlatformName, bHasCode, EAnalyticsErrorCodes::SDKNotFound, ParamArray)
170 Если (Requirements & ETargetPlatformReadyStatus::LicenseNotAccepted)
172   Вызывает ReportEvent(EventName, PlatformName, bHasCode, EAnalyticsErrorCodes::LicenseNotAccepted, ParamArray)
174 Если (Requirements & ETargetPlatformReadyStatus::ProvisionNotFound)
176   Вызывает ReportEvent(EventName, PlatformName, bHasCode, EAnalyticsErrorCodes::ProvisionNotFound, ParamArray)
178 Если (Requirements & ETargetPlatformReadyStatus::SigningKeyNotFound)
180   Вызывает ReportEvent(EventName, PlatformName, bHasCode, EAnalyticsErrorCodes::CertificateNotFound, ParamArray)
182 Если (Requirements & ETargetPlatformReadyStatus::CodeUnsupported)
184   Вызывает ReportEvent(EventName, PlatformName, bHasCode, EAnalyticsErrorCodes::CodeUnsupported, ParamArray)
186 Если (Requirements & ETargetPlatformReadyStatus::PluginsUnsupported)
188   Вызывает ReportEvent(EventName, PlatformName, bHasCode, EAnalyticsErrorCodes::PluginsUnsupported, ParamArray)
```

<a id="sym-1116240"></a>

## UAnimSeqExportOption::UAnimSeqExportOption

Source/Editor/UnrealEd/Private/Animation/AnimSeqExportOption.cpp, строка 12 · function

```
UAnimSeqExportOption::UAnimSeqExportOption(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает ResetToDefault()
```

<a id="sym-1116241"></a>

## UAnimSeqExportOption::ResetToDefault

Source/Editor/UnrealEd/Private/Animation/AnimSeqExportOption.cpp, строка 18 · function

```
void UAnimSeqExportOption::ResetToDefault()
```

AST · строки 18–43

```
20 Записывает в bExportTransforms значение true
21 Записывает в bExportMorphTargets значение true
22 Записывает в bExportAttributeCurves значение true
23 Записывает в bExportMaterialCurves значение true
24 Записывает в bSkipCurvesWithZeroValue значение true
25 Записывает в bRemoveExcludedCurves значение false
26 Записывает в bRecordInWorldSpace значение false
27 Записывает в bSetRetargetSourceAsset значение CVarSetRetargetSourceAsset.GetValueOnGameThread()
28 Записывает в Interpolation значение EAnimInterpolationType::Linear
29 Записывает в CurveInterpolation значение ERichCurveInterpMode::RCIM_Linear
30 Записывает в bEvaluateAllSkeletalMeshComponents значение true
31 Записывает в WarmUpFrames значение 0
32 Записывает в DelayBeforeStart значение 0
33 Записывает в bTransactRecording значение true
34 Записывает в bBakeTimecode значение false
35 Записывает в bTimecodeRateOverride значение false
36 Записывает в OverrideTimecodeRate значение FFrameRate(30, 1)
37 Записывает в bUseCustomTimeRange значение false
38 Записывает в CustomStartFrame значение 0
39 Записывает в CustomEndFrame значение 120
40 Записывает в CustomDisplayRate значение FFrameRate(30, 1)
41 Записывает в bUseCustomFrameRate значение false
42 Записывает в CustomFrameRate значение FFrameRate(30, 1)
```

<a id="sym-1116242"></a>

## UDebugSkelMeshComponent::UDebugSkelMeshComponent

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 37 · function

```
UDebugSkelMeshComponent::UDebugSkelMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–69

```
38 Инициализирует — : Super(ObjectInitializer)
40 Записывает в bDrawMesh значение true
41 Записывает в PreviewInstance значение nullptr
42 Записывает в bDisplayRawAnimation значение false
43 Записывает в bDisplayNonRetargetedPose значение false
45 Записывает в bMeshSocketsVisible значение true
46 Записывает в bSkeletonSocketsVisible значение true
48 Записывает в bShowNotificationVisualizations значение true
49 Записывает в VisualizeRootMotionMode значение EVisualizeRootMotionMode::Trajectory
50 Записывает в bShowAssetUserDataVisualizations значение true
52 Записывает в TurnTableSpeedScaling значение 1.f
53 Записывает в TurnTableMode значение EPersonaTurnTableMode::Stopped
55 Записывает в RootMotionReferenceTransform значение FTransform::Identity
57 Записывает в bPauseClothingSimulationWithAnim значение false
58 Записывает в bPerformSingleClothingTick значение false
60 Записывает в bTrackAttachedInstanceLOD значение false
62 Записывает в WireframeMeshOverlayColor значение FLinearColor(0.4f, 0.8f, 0.66f)
64 Записывает в CachedClothBounds значение FBoxSphereBounds(ForceInit)
66 Записывает в RequestedProcessRootMotionMode значение EProcessRootMotionMode::LoopAndReset
67 Записывает в ProcessRootMotionMode значение EProcessRootMotionMode::Ignore
68 Записывает в ConsumeRootMotionPreviousPlaybackTime значение 0.f
```

<a id="sym-1116243"></a>

## UDebugSkelMeshComponent::GetBoneColor

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 71 · function

```
FLinearColor UDebugSkelMeshComponent::GetBoneColor(int32 InBoneIndex) const
```

AST · строки 71–90

```
77 Если (SkeletonDrawMode == ESkeletonDrawMode::GreyedOut)
79   Возвращает GetDefault<UPersonaOptions>()->DisabledBoneColor
83 Если (!GetDefault<UPersonaOptions>()->bShowBoneColors)
85   Возвращает GetDefault<UPersonaOptions>()->DefaultBoneColor
89 Возвращает SkeletalDebugRendering::GetSemiRandomColorForBone(InBoneIndex)
```

<a id="sym-1116244"></a>

## UDebugSkelMeshComponent::SetDebugForcedLOD

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 92 · function

```
void UDebugSkelMeshComponent::SetDebugForcedLOD(int32 InNewForcedLOD)
```

AST · строки 92–102

```
94 Вызывает SetForcedLOD(InNewForcedLOD)
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (OnDebugForceLODChangedDelegate.IsBound())
99     Вызывает OnDebugForceLODChangedDelegate.Execute()
```

<a id="sym-1116245"></a>

## UDebugSkelMeshComponent::CalcBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 104 · function

```
FBoxSphereBounds UDebugSkelMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 104–147

```
107 Если (IsUsingPreSkinnedBounds())
109   Объявляет — FBoxSphereBounds PreSkinnedLocalBounds;
110   Вызывает GetPreSkinnedLocalBounds(PreSkinnedLocalBounds)
111   Возвращает PreSkinnedLocalBounds
114 Объявляет — FBoxSphereBounds Result = Super::CalcBounds(LocalToWorld);
116 Если (!IsUsingInGameBounds())
119   Если (GetNumComponentSpaceTransforms())
121     Объявляет — FBox BoundingBox(ForceInit);
122     Объявляет — const int32 NumRequiredBones = RequiredBones.Num();
123     Цикл — for (int32 BoneIndex = 1; BoneIndex < NumRequiredBones; ++BoneIndex)
125       Объявляет — FBoneIndexType RequiredBoneIndex = RequiredBones[BoneIndex];
126       Обновляет BoundingBox операцией += с GetBoneMatrix((int32)RequiredBoneIndex).GetOrigin()
129     Если (BoundingBox.IsValid)
131       Записывает в Result значение Result + FBoxSphereBounds(BoundingBox)
135   Если (GetSkeletalMeshAsset() && !GetSkeletalMeshAsset()->IsCompiling())
137     Записывает в Result значение Result + GetSkeletalMeshAsset()->GetBounds()
141 Если (!FMath::IsNearlyZero(CachedClothBounds.SphereRadius))
143   Записывает в Result значение Result + CachedClothBounds
146 Возвращает Result
```

<a id="sym-1116246"></a>

## UDebugSkelMeshComponent::CalcGameBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 149 · function

```
FBoxSphereBounds UDebugSkelMeshComponent::CalcGameBounds(const FTransform & LocalToWorld) const
```

Возвращает результат Super::CalcBounds с аргументами LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает Super::CalcBounds(LocalToWorld)
```

<a id="sym-1116247"></a>

## UDebugSkelMeshComponent::IsUsingInGameBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 154 · function

```
bool UDebugSkelMeshComponent::IsUsingInGameBounds() const
```

AST · строки 154–157

```
156 Возвращает bIsUsingInGameBounds
```

<a id="sym-1116248"></a>

## UDebugSkelMeshComponent::UseInGameBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 159 · function

```
void UDebugSkelMeshComponent::UseInGameBounds(bool bUseInGameBounds)
```

Выполняет присваивание bIsUsingInGameBounds из bUseInGameBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в bIsUsingInGameBounds значение bUseInGameBounds
```

<a id="sym-1116249"></a>

## UDebugSkelMeshComponent::IsUsingPreSkinnedBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 164 · function

```
bool UDebugSkelMeshComponent::IsUsingPreSkinnedBounds() const
```

AST · строки 164–167

```
166 Возвращает bIsUsingPreSkinnedBounds
```

<a id="sym-1116250"></a>

## UDebugSkelMeshComponent::UsePreSkinnedBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 169 · function

```
void UDebugSkelMeshComponent::UsePreSkinnedBounds(bool bUsePreSkinnedBounds)
```

Выполняет присваивание bIsUsingPreSkinnedBounds из bUsePreSkinnedBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в bIsUsingPreSkinnedBounds значение bUsePreSkinnedBounds
```

<a id="sym-1116251"></a>

## UDebugSkelMeshComponent::CheckIfBoundsAreCorrrect

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 174 · function

```
bool UDebugSkelMeshComponent::CheckIfBoundsAreCorrrect()
```

AST · строки 174–195

```
176 Если (GetPhysicsAsset())
178   Объявляет — bool bWasUsingInGameBounds = IsUsingInGameBounds();
179   Объявляет — FTransform TempTransform = FTransform::Identity;
180   Вызывает UseInGameBounds(true)
181   Объявляет — FBoxSphereBounds InGameBounds = CalcBounds(TempTransform);
182   Вызывает UseInGameBounds(false)
183   Объявляет — FBoxSphereBounds PreviewBounds = CalcBounds(TempTransform);
184   Вызывает UseInGameBounds(bWasUsingInGameBounds)
186   Вызывает CalcBounds(TempTransform)
188   Если (! InGameBounds.GetSphere().IsInside(PreviewBounds.GetSphere(), PreviewBounds.GetSphere().W * 0.1f) && // for spheres: A.IsInside(B) checks if A is inside of B ! PreviewBounds.GetBox().IsInside(InGameBounds.GetBox().ExpandBy(PreviewBounds.GetSphere().W * 0.1f)))
191     Возвращает true
194 Возвращает false
```

<a id="sym-1116252"></a>

## WrapInRange

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 197 · function

```
double WrapInRange(double StartVal,double MinVal,double MaxVal)
```

AST · строки 197–211

```
199 Объявляет — double Size = MaxVal - MinVal;
200 Объявляет — double EndVal = StartVal;
201 Цикл с условием — while (EndVal < MinVal)
203   Обновляет EndVal операцией += с Size
206 Цикл с условием — while (EndVal > MaxVal)
208   Обновляет EndVal операцией -= с Size
210 Возвращает EndVal
```

<a id="sym-1116253"></a>

## UDebugSkelMeshComponent::ConsumeRootMotion

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 213 · function

```
void UDebugSkelMeshComponent::ConsumeRootMotion(const FVector & FloorMin,const FVector & FloorMax)
```

AST · строки 213–360

```
218 Если (PreviewInstance == nullptr)
220   Записывает в ConsumeRootMotionPreviousAdditiveAnimType значение AAT_MAX
221   Завершает вызов без значения
224 Если (PreviewInstance->GetAnimSequence() != nullptr && ConsumeRootMotionPreviousAdditiveAnimType != PreviewInstance->GetAnimSequence()->GetAdditiveAnimType())
226   Записывает в ConsumeRootMotionPreviousAdditiveAnimType значение PreviewInstance->GetAnimSequence()->GetAdditiveAnimType()
227   Вызывает ResetRootTransform()
231 Если (ProcessRootMotionMode != EProcessRootMotionMode::Ignore && DoesCurrentAssetHaveRootMotion() == false)
233   Вызывает SetProcessRootMotionModeInternal(EProcessRootMotionMode::Ignore)
237 Если (ProcessRootMotionMode != RequestedProcessRootMotionMode && CanUseProcessRootMotionMode(RequestedProcessRootMotionMode))
239   Вызывает SetProcessRootMotionModeInternal(RequestedProcessRootMotionMode)
243 Объявляет — FRootMotionMovementParams ExtractedRootMotion = ConsumeRootMotion_Internal(1.0f);
244 Если (PreviewInstance->GetMirrorDataTable())
246   Объявляет — const FTransform MirroredTransform = UE::Anim::MirrorTransform(ExtractedRootMotion.GetRootMotionTransform(), *PreviewInstance->GetMirrorDataTable());
247   Вызывает ExtractedRootMotion.Set(MirroredTransform)
250 Объявляет — const float CurrentTime = PreviewInstance->GetCurrentTime();
251 Объявляет — const float PreviousTime = ConsumeRootMotionPreviousPlaybackTime;
252 Записывает в ConsumeRootMotionPreviousPlaybackTime значение CurrentTime
258 Если (!ShouldBlendPhysicsBones())
260   Если (ProcessRootMotionMode != EProcessRootMotionMode::Ignore)
262     Если (PreviewInstance->IsPlaying())
265       Объявляет — float SectionStartPosition = 0.0f;
266       Объявляет — bool bLooped = false;
270       Если (const UAnimMontage* Montage = Cast<UAnimMontage>(PreviewInstance->CurrentAsset))
272         Объявляет — const int32 PreviewStartSectionIdx = Montage->CompositeSections.IsValidIndex(PreviewInstance->MontagePreviewStartSectionIdx) ? PreviewInstance->MontagePreviewStartSectionIdx : Montage->GetSectionIndexFromPosition(CurrentTime);
273         Объявляет — const int32 FirstSectionIdx = PreviewInstance->MontagePreview_FindFirstSectionAsInMontage(PreviewStartSectionIdx);
274         Объявляет — const int32 LastSectionIdx = PreviewInstance->MontagePreview_FindLastSection(FirstSectionIdx);
278         Если (FirstSectionIdx == LastSectionIdx)
280           Записывает в bLooped значение PreviewInstance->IsReverse() ? (CurrentTime > PreviousTime) : (CurrentTime < PreviousTime)
283         Иначе
285           Объявляет — const int32 SectionIndexPrevTime = Montage->GetSectionIndexFromPosition(PreviousTime);
286           Объявляет — const int32 SectionIndexCurrentTime = Montage->GetSectionIndexFromPosition(CurrentTime);
287           Записывает в bLooped значение PreviewInstance->IsReverse() ? (SectionIndexPrevTime == FirstSectionIdx && SectionIndexCurrentTime == LastSectionIdx) : (SectionIndexPrevTime == LastSectionIdx && SectionIndexCurrentTime == FirstSectionIdx)
291         Если (bLooped)
293           Объявляет — float StartTime = 0.0f, EndTime = 0.0f;
294           Вызывает Montage->GetSectionStartAndEndTime(LastSectionIdx, StartTime, EndTime)
295           Записывает в SectionStartPosition значение StartTime
298       Иначе
300         Записывает в bLooped значение PreviewInstance->IsReverse() ? (CurrentTime > PreviousTime) : (CurrentTime < PreviousTime)
304       Если (ProcessRootMotionMode == EProcessRootMotionMode::Loop)
306         Объявляет — FTransform RootMotionTransform = GetRelativeTransform();
307         Объявляет — const FTransform RootMotionDelta = ExtractedRootMotion.GetRootMotionTransform();
308         Записывает в RootMotionTransform значение RootMotionDelta * RootMotionTransform
311         Объявляет — FVector Trans = RootMotionTransform.GetLocation();
312         Записывает в Trans.X значение WrapInRange(Trans.X, FloorMin.X, FloorMax.X)
313         Записывает в Trans.Y значение WrapInRange(Trans.Y, FloorMin.Y, FloorMax.Y)
314         Объявляет — const FVector WrapDelta = Trans - RootMotionTransform.GetTranslation();
315         Вызывает RootMotionTransform.SetTranslation(Trans)
317         Если (!WrapDelta.IsNearlyZero())
319           Вызывает SetRelativeTransform(RootMotionTransform)
321         Иначе
323           Вызывает AddLocalTransform(RootMotionDelta)
327         Если (bLooped)
329           Записывает в RootMotionReferenceTransform значение RootMotionTransform
333       Иначе
333         Если (ProcessRootMotionMode == EProcessRootMotionMode::LoopAndReset)
335           Если (bLooped)
337             Объявляет — const FTransform InitialTransform = UE::Anim::ExtractRootTransformFromAnimationAsset(PreviewInstance->CurrentAsset, SectionStartPosition);
338             Объявляет — const FTransform RootMotionDelta = UE::Anim::ExtractRootMotionFromAnimationAsset(PreviewInstance->CurrentAsset, PreviewInstance->GetMirrorDataTable(), SectionStartPosition, CurrentTime);
339             Объявляет — const FTransform RootMotionTransform = RootMotionDelta * InitialTransform;
342             Записывает в RootMotionReferenceTransform значение UE::Anim::ExtractRootTransformFromAnimationAsset(PreviewInstance->CurrentAsset, 0.0f)
344             Вызывает SetRelativeTransform(RootMotionTransform)
346           Иначе
348             Объявляет — const FTransform RootMotionDelta = ExtractedRootMotion.GetRootMotionTransform();
349             Вызывает AddLocalTransform(RootMotionDelta)
353     Иначе
355       Объявляет — const FTransform RootMotionDelta = UE::Anim::ExtractRootMotionFromAnimationAsset(PreviewInstance->CurrentAsset, PreviewInstance->GetMirrorDataTable(), PreviousTime, CurrentTime);
356       Вызывает AddLocalTransform(RootMotionDelta)
```

<a id="sym-1116254"></a>

## UDebugSkelMeshComponent::IsProcessingRootMotion

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 362 · function

```
bool UDebugSkelMeshComponent::IsProcessingRootMotion() const
```

AST · строки 362–365

```
364 Возвращает GetProcessRootMotionMode() != EProcessRootMotionMode::Ignore
```

<a id="sym-1116255"></a>

## UDebugSkelMeshComponent::GetProcessRootMotionMode

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 367 · function

```
EProcessRootMotionMode UDebugSkelMeshComponent::GetProcessRootMotionMode() const
```

AST · строки 367–370

```
369 Возвращает ProcessRootMotionMode
```

<a id="sym-1116256"></a>

## UDebugSkelMeshComponent::GetRequestedProcessRootMotionMode

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 372 · function

```
EProcessRootMotionMode UDebugSkelMeshComponent::GetRequestedProcessRootMotionMode() const
```

AST · строки 372–375

```
374 Возвращает RequestedProcessRootMotionMode
```

<a id="sym-1116257"></a>

## UDebugSkelMeshComponent::DoesCurrentAssetHaveRootMotion

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 377 · function

```
bool UDebugSkelMeshComponent::DoesCurrentAssetHaveRootMotion() const
```

AST · строки 377–419

```
379 Если (PreviewInstance)
382   Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(PreviewInstance->GetCurrentAsset()))
384     Возвращает AnimSequenceBase->HasRootMotion()
388   Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(PreviewInstance->GetCurrentAsset()))
390     Объявляет — bool bIsRootMotionUsedInBlendSpace = false;
392     Вызывает BlendSpace->ForEachImmutableSample([&bIsRootMotionUsedInBlendSpace](const FBlendSample & Sample) { const TObjectPtr<UAnimSequence> Sequence = Sample.Animation; if (IsValid(Sequence) && Sequence->HasRootMotion()) { bIsRootMotionUsedInBlendSpace = true; } })
402     Если (bIsRootMotionUsedInBlendSpace)
404       Возвращает true
409   Если (!PreviewInstance->GetCurrentAsset())
411     Если (PreviewInstance->RootMotionMode == ERootMotionMode::RootMotionFromEverything || PreviewInstance->RootMotionMode == ERootMotionMode::RootMotionFromMontagesOnly)
413       Возвращает true
418 Возвращает false
```

<a id="sym-1116258"></a>

## UDebugSkelMeshComponent::DoesCurrentAssetHaveRootMotion::__anon46fdfe5a0102

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 393 · function

```
UDebugSkelMeshComponent::DoesCurrentAssetHaveRootMotion::__anon46fdfe5a0102(const FBlendSample & Sample)
```

Лямбда AST · строки 393–400

```
392 Захват лямбды — [&bIsRootMotionUsedInBlendSpace]
394 Объявляет — const TObjectPtr<UAnimSequence> Sequence = Sample.Animation;
396 Если (IsValid(Sequence) && Sequence->HasRootMotion())
398   Записывает в bIsRootMotionUsedInBlendSpace значение true
```

<a id="sym-1116259"></a>

## UDebugSkelMeshComponent::CanUseProcessRootMotionMode

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 421 · function

```
bool UDebugSkelMeshComponent::CanUseProcessRootMotionMode(EProcessRootMotionMode Mode) const
```

AST · строки 421–447

```
423 Если (PreviewInstance == nullptr)
425   Возвращает false
429 Если (Mode != EProcessRootMotionMode::Ignore)
431   Если (!DoesCurrentAssetHaveRootMotion())
433     Возвращает false
438 Если (Mode == EProcessRootMotionMode::LoopAndReset)
440   Если (Cast<UBlendSpace>(PreviewInstance->GetCurrentAsset()) || !PreviewInstance->GetCurrentAsset())
442     Возвращает false
446 Возвращает true
```

<a id="sym-1116260"></a>

## UDebugSkelMeshComponent::SetProcessRootMotionMode

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 449 · function

```
void UDebugSkelMeshComponent::SetProcessRootMotionMode(EProcessRootMotionMode Mode)
```

AST · строки 449–457

```
451 Записывает в RequestedProcessRootMotionMode значение Mode
453 Если (CanUseProcessRootMotionMode(Mode))
455   Вызывает SetProcessRootMotionModeInternal(Mode)
```

<a id="sym-1116261"></a>

## UDebugSkelMeshComponent::SetProcessRootMotionModeInternal

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 459 · function

```
void UDebugSkelMeshComponent::SetProcessRootMotionModeInternal(EProcessRootMotionMode Mode)
```

AST · строки 459–463

```
461 Записывает в ProcessRootMotionMode значение Mode
462 Вызывает ResetRootTransform()
```

<a id="sym-1116262"></a>

## UDebugSkelMeshComponent::ResetRootTransform

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 465 · function

```
void UDebugSkelMeshComponent::ResetRootTransform()
```

AST · строки 465–513

```
467 Объявляет — FTransform RootMotionTransform = FTransform::Identity;
469 Если (DoesCurrentAssetHaveRootMotion())
471   Если (ProcessRootMotionMode == EProcessRootMotionMode::LoopAndReset || ProcessRootMotionMode == EProcessRootMotionMode::Loop)
474     Объявляет — const float CurrentTime = PreviewInstance->GetCurrentTime();
475     Записывает в ConsumeRootMotionPreviousPlaybackTime значение CurrentTime
476     Объявляет — float SectionStartPosition = 0.0f;
477     Если (const UAnimMontage* Montage = Cast<UAnimMontage>(PreviewInstance->CurrentAsset))
479       Объявляет — const int32 PreviewStartSectionIdx = Montage->CompositeSections.IsValidIndex(PreviewInstance->MontagePreviewStartSectionIdx) ? PreviewInstance->MontagePreviewStartSectionIdx : Montage->GetSectionIndexFromPosition(CurrentTime);
480       Объявляет — const int32 FirstSectionIdx = PreviewInstance->MontagePreview_FindFirstSectionAsInMontage(PreviewStartSectionIdx);
481       Объявляет — const int32 LastSectionIdx = PreviewInstance->MontagePreview_FindLastSection(FirstSectionIdx);
482       Объявляет — float StartTime = 0.0f, EndTime = 0.0f;
483       Вызывает Montage->GetSectionStartAndEndTime(LastSectionIdx, StartTime, EndTime)
484       Записывает в SectionStartPosition значение StartTime
487     Объявляет — const FTransform InitialTransform = UE::Anim::ExtractRootTransformFromAnimationAsset(PreviewInstance->CurrentAsset, SectionStartPosition);
488     Объявляет — const FTransform RootMotionDelta = UE::Anim::ExtractRootMotionFromAnimationAsset(PreviewInstance->CurrentAsset, PreviewInstance->GetMirrorDataTable(), SectionStartPosition, CurrentTime);
489     Записывает в RootMotionTransform значение RootMotionDelta * InitialTransform
492     Записывает в RootMotionReferenceTransform значение UE::Anim::ExtractRootTransformFromAnimationAsset(PreviewInstance->CurrentAsset, 0.0f)
494   Иначе
494     Если (ProcessRootMotionMode == EProcessRootMotionMode::Ignore)
496       Записывает в RootMotionTransform значение FTransform::Identity
497       Записывает в RootMotionReferenceTransform значение FTransform::Identity
500 Иначе
503   Записывает в RootMotionTransform значение FTransform::Identity
504   Записывает в RootMotionReferenceTransform значение FTransform::Identity
507 Вызывает SetRelativeTransform(RootMotionTransform)
512 Вызывает ConsumeRootMotion_Internal(1.0f)
```

<a id="sym-1116263"></a>

## UDebugSkelMeshComponent::IsTrackingAttachedLOD

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 515 · function

```
bool UDebugSkelMeshComponent::IsTrackingAttachedLOD() const
```

AST · строки 515–518

```
517 Возвращает bTrackAttachedInstanceLOD
```

<a id="sym-1116264"></a>

## UDebugSkelMeshComponent::CreateSceneProxy

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 520 · function

```
FPrimitiveSceneProxy * UDebugSkelMeshComponent::CreateSceneProxy()
```

AST · строки 520–544

```
522 Объявляет — FPrimitiveSceneProxy* Result = nullptr;
523 Объявляет — ERHIFeatureLevel::Type SceneFeatureLevel = GetWorld()->GetFeatureLevel();
524 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshAsset() ? GetSkeletalMeshAsset()->GetResourceForRendering() : nullptr;
528 Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.IsValidIndex(GetPredictedLODLevel()) && !bHideSkin && MeshObject)
533   Если (MeshObject->IsNaniteMesh())
535     Записывает в Result значение ::new FDebugSkelMeshSceneProxyNanite(*MeshObject->GetNaniteMaterials(), this, SkelMeshRenderData, WireframeMeshOverlayColor)
537   Иначе
539     Записывает в Result значение ::new FDebugSkelMeshSceneProxy(this, SkelMeshRenderData, WireframeMeshOverlayColor)
543 Возвращает Result
```

<a id="sym-1116265"></a>

## UDebugSkelMeshComponent::ShouldRenderSelected

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 546 · function

```
bool UDebugSkelMeshComponent::ShouldRenderSelected() const
```

AST · строки 546–549

```
548 Возвращает bDisplayBound || bDisplayVertexColors
```

<a id="sym-1116266"></a>

## UDebugSkelMeshComponent::IsPreviewOn

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 551 · function

```
bool UDebugSkelMeshComponent::IsPreviewOn() const
```

AST · строки 551–554

```
553 Возвращает (PreviewInstance != nullptr) && (PreviewInstance == AnimScriptInstance)
```

<a id="sym-1116267"></a>

## UDebugSkelMeshComponent::GetPreviewText

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 556 · function

```
FString UDebugSkelMeshComponent::GetPreviewText() const
```

AST · строки 556–589

```
558 Операция — #define LOCTEXT_NAMESPACE "SkelMeshComponent"
560 Если (IsPreviewOn())
562   Объявляет — UAnimationAsset* CurrentAsset = PreviewInstance->GetCurrentAsset();
563   Если (USkeletalMeshComponent* SkeletalMeshComponent = PreviewInstance->GetDebugSkeletalMeshComponent())
565     Объявляет — FText Label = SkeletalMeshComponent->GetOwner() ? FText::FromString(SkeletalMeshComponent->GetOwner()->GetActorLabel()) : LOCTEXT("NoActor", "None");
566     Возвращает FText::Format(LOCTEXT("ExternalComponent", "External Instance on {0}"), Label).ToString()
568   Иначе
568     Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(CurrentAsset))
570       Возвращает FText::Format( LOCTEXT("BlendSpace", "Blend Space {0}"), FText::FromString(BlendSpace->GetName()) ).ToString()
572     Иначе
572       Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
574         Возвращает FText::Format( LOCTEXT("Montage", "Montage {0}"), FText::FromString(Montage->GetName()) ).ToString()
576       Иначе
576         Если (UAnimComposite* Composite = Cast<UAnimComposite>(CurrentAsset))
578           Возвращает FText::Format(LOCTEXT("Composite", "Composite {0}"), FText::FromString(Composite->GetName())).ToString()
580         Иначе
580           Если (UAnimSequence* Sequence = Cast<UAnimSequence>(CurrentAsset))
582             Возвращает FText::Format( LOCTEXT("Animation", "Animation {0}"), FText::FromString(Sequence->GetName()) ).ToString()
586 Возвращает LOCTEXT("ReferencePose", "Reference Pose").ToString()
588 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-1116268"></a>

## UDebugSkelMeshComponent::CreatePreviewInstance

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 591 · function

```
TObjectPtr<UAnimPreviewInstance> UDebugSkelMeshComponent::CreatePreviewInstance()
```

AST · строки 591–594

```
593 Возвращает NewObject<UAnimPreviewInstance>(this)
```

<a id="sym-1116269"></a>

## UDebugSkelMeshComponent::InitAnim

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 596 · function

```
void UDebugSkelMeshComponent::InitAnim(bool bForceReinit)
```

AST · строки 596–640

```
598 Если (PreviewInstance != nullptr && AnimScriptInstance == PreviewInstance && bForceReinit)
601   Вызывает AnimationData.PopulateFrom(PreviewInstance)
602   Вызывает AnimationData.Initialize(PreviewInstance)
605 Вызывает Super::InitAnim(bForceReinit)
607 Если (GetSkeletalMeshAsset() != nullptr)
610   Если (PreviewInstance == nullptr)
612     Записывает в PreviewInstance значение CreatePreviewInstance()
613     Вызывает check(PreviewInstance)
616     Вызывает PreviewInstance->SetFlags(RF_Transactional)
621   Если (AnimScriptInstance == nullptr)
623     Записывает в AnimScriptInstance значение PreviewInstance
624     Вызывает AnimScriptInstance->InitializeAnimation()
626   Иначе
630     Вызывает PreviewInstance->InitializeAnimation()
633   Если (PostProcessAnimInstance)
636     Записывает в PostProcessAnimInstance->RootMotionMode значение ERootMotionMode::RootMotionFromEverything
637     Записывает в PostProcessAnimInstance->bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-1116270"></a>

## UDebugSkelMeshComponent::OnClearAnimScriptInstance

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 642 · function

```
void UDebugSkelMeshComponent::OnClearAnimScriptInstance()
```

AST · строки 642–648

```
645 Вызывает Super::OnClearAnimScriptInstance()
647 Записывает в SavedAnimScriptInstance значение nullptr
```

<a id="sym-1116271"></a>

## UDebugSkelMeshComponent::SetSkeletalMesh

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 650 · function

```
void UDebugSkelMeshComponent::SetSkeletalMesh(USkeletalMesh * InSkelMesh,bool bReinitPose)
```

AST · строки 650–672

```
652 Вызывает Super::SetSkeletalMesh(InSkelMesh, bReinitPose)
655 Если (GetSkinnedAsset() == nullptr)
657   Если (AnimScriptInstance)
659     Записывает в AnimScriptInstance->CurrentSkeleton значение nullptr
662   Если (PreviewInstance)
664     Записывает в PreviewInstance->CurrentSkeleton значение nullptr
667   Если (SavedAnimScriptInstance)
669     Записывает в SavedAnimScriptInstance->CurrentSkeleton значение nullptr
```

<a id="sym-1116272"></a>

## UDebugSkelMeshComponent::PostInitProperties

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 674 · function

```
void UDebugSkelMeshComponent::PostInitProperties()
```

AST · строки 674–687

```
676 Объявляет — EAnimationMode::Type OriginalMode = AnimationMode;
679 Вызывает Super::PostInitProperties()
681 Если (OriginalMode == EAnimationMode::AnimationBlueprint)
685   Записывает в AnimationMode значение EAnimationMode::AnimationCustomMode
```

<a id="sym-1116273"></a>

## UDebugSkelMeshComponent::EnablePreview

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 689 · function

```
void UDebugSkelMeshComponent::EnablePreview(bool bEnable,UAnimationAsset * PreviewAsset)
```

AST · строки 689–746

```
691 Если (PreviewInstance)
693   Если (bEnable)
696     Если (!IsPreviewOn())
698       Записывает в SavedAnimScriptInstance значение AnimScriptInstance
703     Объявляет — const bool bRestoreState = GIsTransacting && IsPreviewOn() && PreviewInstance->GetCurrentAsset() == PreviewAsset;
704     Объявляет — const bool bWasPlaying = PreviewInstance->IsPlaying();
705     Объявляет — const float PrevTime = PreviewInstance->GetCurrentTime();
707     Записывает в AnimScriptInstance значение PreviewInstance
709     Записывает в bDisableClothSimulation значение bPrevDisableClothSimulation
711     Объявляет — const bool bWasLooping = PreviewInstance->IsLooping();
712     Вызывает PreviewInstance->SetAnimationAsset(PreviewAsset, bWasLooping)
714     Если (bRestoreState)
716       Вызывает PreviewInstance->SetPosition(PrevTime, false)
717       Вызывает PreviewInstance->SetPlaying(bWasPlaying)
721     Записывает в ConsumeRootMotionPreviousPlaybackTime значение 0.0f
725     Вызывает SetProcessRootMotionModeInternal(CanUseProcessRootMotionMode(RequestedProcessRootMotionMode) ? RequestedProcessRootMotionMode : EProcessRootMotionMode::Ignore)
728     Если (!DoesCurrentAssetHaveRootMotion())
730       Записывает в VisualizeRootMotionMode значение EVisualizeRootMotionMode::None
733   Иначе
733     Если (IsPreviewOn())
735       Если (PreviewInstance->GetCurrentAsset() == PreviewAsset || PreviewAsset == nullptr)
738         Записывает в AnimScriptInstance значение SavedAnimScriptInstance
739         Записывает в SavedAnimScriptInstance значение nullptr
740         Вызывает PreviewInstance->SetAnimationAsset(nullptr)
744   Записывает в ClothTeleportMode значение EClothingTeleportMode::TeleportAndReset
```

<a id="sym-1116274"></a>

## UDebugSkelMeshComponent::ShouldCPUSkin

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 748 · function

```
bool UDebugSkelMeshComponent::ShouldCPUSkin() const
```

AST · строки 748–751

```
750 Возвращает GetCPUSkinningEnabled() || bDrawBoneInfluences || bDrawNormals || bDrawTangents || bDrawBinormals || bDrawMorphTargetVerts
```

<a id="sym-1116275"></a>

## UDebugSkelMeshComponent::ShouldNaniteSkin

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 753 · function

```
bool UDebugSkelMeshComponent::ShouldNaniteSkin()
```

AST · строки 753–756

```
755 Возвращает !IsDisplayingNaniteFallback() && USkinnedMeshComponent::ShouldNaniteSkin()
```

<a id="sym-1116276"></a>

## UDebugSkelMeshComponent::PostInitMeshObject

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 758 · function

```
void UDebugSkelMeshComponent::PostInitMeshObject(FSkeletalMeshObject * InMeshObject)
```

AST · строки 758–773

```
760 Вызывает Super::PostInitMeshObject( InMeshObject )
762 Если (InMeshObject)
764   Если (bDrawBoneInfluences)
766     Вызывает InMeshObject->EnableOverlayRendering(true, &BonesOfInterest, nullptr)
768   Иначе
768     Если (bDrawMorphTargetVerts)
770       Вызывает InMeshObject->EnableOverlayRendering(true, nullptr, &ToRawPtrTArrayUnsafe(MorphTargetOfInterests))
```

<a id="sym-1116277"></a>

## UDebugSkelMeshComponent::OnMirrorDataTableChanged

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 775 · function

```
void UDebugSkelMeshComponent::OnMirrorDataTableChanged()
```

AST · строки 775–806

```
777 Если (!DoesCurrentAssetHaveRootMotion())
779   Завершает вызов без значения
782 Если (ProcessRootMotionMode == EProcessRootMotionMode::LoopAndReset)
785   Объявляет — const float CurrentTime = PreviewInstance->GetCurrentTime();
786   Объявляет — float SectionStartPosition = 0.0f;
787   Если (const UAnimMontage* Montage = Cast<UAnimMontage>(PreviewInstance->CurrentAsset))
789     Объявляет — const int32 PreviewStartSectionIdx = Montage->CompositeSections.IsValidIndex(PreviewInstance->MontagePreviewStartSectionIdx) ? PreviewInstance->MontagePreviewStartSectionIdx : Montage->GetSectionIndexFromPosition(CurrentTime);
790     Объявляет — const int32 FirstSectionIdx = PreviewInstance->MontagePreview_FindFirstSectionAsInMontage(PreviewStartSectionIdx);
791     Объявляет — const int32 LastSectionIdx = PreviewInstance->MontagePreview_FindLastSection(FirstSectionIdx);
792     Объявляет — float StartTime = 0.0f, EndTime = 0.0f;
793     Вызывает Montage->GetSectionStartAndEndTime(LastSectionIdx, StartTime, EndTime)
794     Записывает в SectionStartPosition значение StartTime
797   Объявляет — const FTransform InitialTransform = UE::Anim::ExtractRootTransformFromAnimationAsset(PreviewInstance->CurrentAsset, SectionStartPosition);
798   Объявляет — const FTransform RootMotionDelta = UE::Anim::ExtractRootMotionFromAnimationAsset(PreviewInstance->CurrentAsset, PreviewInstance->GetMirrorDataTable(), SectionStartPosition, CurrentTime);
799   Объявляет — const FTransform RootMotionTransform = RootMotionDelta * InitialTransform;
802   Записывает в RootMotionReferenceTransform значение UE::Anim::ExtractRootTransformFromAnimationAsset(PreviewInstance->CurrentAsset, 0.0f)
804   Вызывает SetRelativeTransform(RootMotionTransform)
```

<a id="sym-1116278"></a>

## UDebugSkelMeshComponent::SetShowBoneWeight

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 808 · function

```
void UDebugSkelMeshComponent::SetShowBoneWeight(bool bNewShowBoneWeight)
```

AST · строки 808–825

```
811 Если (bNewShowBoneWeight == bDrawBoneInfluences)
813   Завершает вызов без значения
816 Если (bDrawMorphTargetVerts)
818   Вызывает SetShowMorphTargetVerts(false)
822 Вызывает EnableOverlayMaterial(bNewShowBoneWeight)
824 Записывает в bDrawBoneInfluences значение bNewShowBoneWeight
```

<a id="sym-1116279"></a>

## UDebugSkelMeshComponent::EnableOverlayMaterial

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 827 · function

```
void UDebugSkelMeshComponent::EnableOverlayMaterial(bool bEnable)
```

AST · строки 827–852

```
829 Если (bEnable)
831   Вызывает SkelMaterials.Empty()
832   Объявляет — int32 NumMaterials = GetNumMaterials();
833   Цикл — for (int32 i = 0; i < NumMaterials; i++)
836     Вызывает SkelMaterials.Add(GetMaterial(i))
838     Вызывает SetMaterial(i, GEngine->BoneWeightMaterial)
842 Иначе
844   Объявляет — int32 NumMaterials = GetNumMaterials();
845   Вызывает check(NumMaterials == SkelMaterials.Num())
846   Цикл — for (int32 i = 0; i < NumMaterials; i++)
849     Вызывает SetMaterial(i, SkelMaterials[i])
```

<a id="sym-1116280"></a>

## UDebugSkelMeshComponent::ShouldRunClothTick

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 854 · function

```
bool UDebugSkelMeshComponent::ShouldRunClothTick() const
```

AST · строки 854–866

```
856 Объявляет — const bool bBaseShouldTick = Super::ShouldRunClothTick();
857 Объявляет — const bool bBaseCouldTick = CanSimulateClothing();
860 Если (bBaseCouldTick && bClothingSimulationSuspended && bPerformSingleClothingTick)
862   Возвращает true
865 Возвращает bBaseShouldTick
```

<a id="sym-1116281"></a>

## UDebugSkelMeshComponent::SendRenderDynamicData_Concurrent

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 868 · function

```
void UDebugSkelMeshComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 868–904

```
870 Вызывает Super::SendRenderDynamicData_Concurrent()
872 Если (GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling())
874   Завершает вызов без значения
877 Если (SceneProxy)
879   Объявляет — FDebugSkelMeshDynamicData* NewDynamicData = new FDebugSkelMeshDynamicData(this);
881   Объявляет — const bool bNaniteProxy = MeshObject && MeshObject->IsNaniteMesh();
882   Объявляет — FDebugSkelMeshSceneProxyCommon* TargetProxy;
883   Если (bNaniteProxy)
885     Записывает в TargetProxy значение static_cast<FDebugSkelMeshSceneProxyNanite*>(SceneProxy)
887   Иначе
889     Записывает в TargetProxy значение static_cast<FDebugSkelMeshSceneProxy*>(SceneProxy)
892   Вызывает ENQUEUE_RENDER_COMMAND(DebugSkelMeshObjectUpdateDataCommand)( [NewDynamicData, TargetProxy, bNaniteProxy](FRHICommandListImmediate& RHICommandList) { if (TargetProxy->DynamicData) { delete TargetProxy->DynamicData; } TargetProxy->DynamicData = NewDynamicData; } )
```

<a id="sym-1116282"></a>

## UDebugSkelMeshComponent::SendRenderDynamicData_Concurrent::__anon46fdfe5a0202

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 894 · function

```
UDebugSkelMeshComponent::SendRenderDynamicData_Concurrent::__anon46fdfe5a0202(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 894–901

```
893 Захват лямбды — [NewDynamicData, TargetProxy, bNaniteProxy]
895 Если (TargetProxy->DynamicData)
897   Операция — delete TargetProxy->DynamicData
900 Записывает в TargetProxy->DynamicData значение NewDynamicData
```

<a id="sym-1116283"></a>

## UDebugSkelMeshComponent::SetShowMorphTargetVerts

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 906 · function

```
void UDebugSkelMeshComponent::SetShowMorphTargetVerts(bool bNewShowMorphTargetVerts)
```

AST · строки 906–923

```
909 Если (bNewShowMorphTargetVerts == bDrawMorphTargetVerts)
911   Завершает вызов без значения
914 Если (bDrawBoneInfluences)
916   Вызывает SetShowBoneWeight(false)
920 Вызывает EnableOverlayMaterial(bNewShowMorphTargetVerts)
922 Записывает в bDrawMorphTargetVerts значение bNewShowMorphTargetVerts
```

<a id="sym-1116284"></a>

## UDebugSkelMeshComponent::GenSpaceBases

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 925 · function

```
void UDebugSkelMeshComponent::GenSpaceBases(TArray<FTransform> & OutSpaceBases)
```

AST · строки 925–936

```
927 Объявляет — TArray<FTransform> TempBoneSpaceTransforms;
928 Вызывает TempBoneSpaceTransforms.AddUninitialized(OutSpaceBases.Num())
929 Объявляет — FVector TempRootBoneTranslation;
930 Объявляет — FBlendedHeapCurve TempCurve;
931 Объявляет — UE::Anim::FMeshAttributeContainer TempAtttributes;
932 Вызывает DoInstancePreEvaluation()
933 Вызывает PerformAnimationEvaluation(GetSkeletalMeshAsset(), AnimScriptInstance, OutSpaceBases, TempBoneSpaceTransforms, TempRootBoneTranslation, TempCurve, TempAtttributes)
934 Вызывает DoInstancePostEvaluation()
935 Вызывает DoInstanceFinalizeAnimation(true)
```

<a id="sym-1116285"></a>

## UDebugSkelMeshComponent::RefreshBoneTransforms

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 938 · function

```
void UDebugSkelMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST · строки 938–1054

```
941 Вызывает Super::RefreshBoneTransforms(nullptr)
944 Если (AnimScriptInstance && AnimScriptInstance->GetRequiredBones().IsValid())
946   Объявляет — const bool bIsPreviewInstance = (PreviewInstance && PreviewInstance == AnimScriptInstance);
947   Объявляет — FBoneContainer& BoneContainer = AnimScriptInstance->GetRequiredBones();
949   Вызывает BakedAnimationPoses.Reset()
950   Если (bDisplayBakedAnimation && bIsPreviewInstance)
952     Если (UAnimSequence* Sequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset()))
954       Вызывает BakedAnimationPoses.AddUninitialized(BoneContainer.GetNumBones())
955       Объявляет — bool bSavedUseSourceData = BoneContainer.ShouldUseSourceData();
956       Вызывает BoneContainer.SetUseRAWData(true)
957       Вызывает BoneContainer.SetUseSourceData(false)
958       Вызывает PreviewInstance->EnableControllers(false)
959       Вызывает GenSpaceBases(BakedAnimationPoses)
960       Вызывает BoneContainer.SetUseRAWData(false)
961       Вызывает BoneContainer.SetUseSourceData(bSavedUseSourceData)
962       Вызывает PreviewInstance->EnableControllers(true)
966   Вызывает SourceAnimationPoses.Reset()
967   Если (bDisplaySourceAnimation && bIsPreviewInstance)
969     Если (UAnimSequence* Sequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset()))
971       Вызывает SourceAnimationPoses.AddUninitialized(BoneContainer.GetNumBones())
972       Объявляет — bool bSavedUseSourceData = BoneContainer.ShouldUseSourceData();
973       Вызывает BoneContainer.SetUseSourceData(true)
974       Вызывает PreviewInstance->EnableControllers(false)
975       Вызывает GenSpaceBases(SourceAnimationPoses)
976       Вызывает BoneContainer.SetUseSourceData(bSavedUseSourceData)
977       Вызывает PreviewInstance->EnableControllers(true)
981   Вызывает UncompressedSpaceBases.Reset()
982   Если ( bDisplayRawAnimation )
984     Вызывает UncompressedSpaceBases.AddUninitialized(BoneContainer.GetNumBones())
986     Объявляет — const bool bUseSource = BoneContainer.ShouldUseSourceData();
987     Объявляет — const bool bUseRaw = BoneContainer.ShouldUseRawData();
989     Вызывает BoneContainer.SetUseSourceData(false)
990     Вызывает BoneContainer.SetUseRAWData(true)
991     Вызывает PreviewInstance->EnableControllers(false)
993     Вызывает GenSpaceBases(UncompressedSpaceBases)
995     Вызывает BoneContainer.SetUseRAWData(bUseRaw)
996     Вызывает BoneContainer.SetUseSourceData(bUseSource)
997     Вызывает PreviewInstance->EnableControllers(true)
1001   Вызывает NonRetargetedSpaceBases.Reset()
1002   Если ( bDisplayNonRetargetedPose )
1004     Вызывает NonRetargetedSpaceBases.AddUninitialized(BoneContainer.GetNumBones())
1005     Вызывает BoneContainer.SetDisableRetargeting(true)
1006     Вызывает GenSpaceBases(NonRetargetedSpaceBases)
1007     Вызывает BoneContainer.SetDisableRetargeting(false)
1011   Вызывает AdditiveBasePoses.Reset()
1012   Если ( bDisplayAdditiveBasePose && bIsPreviewInstance )
1014     Если (UAnimSequence* Sequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset()))
1016       Если (Sequence->IsValidAdditive())
1018         Объявляет — FCSPose<FCompactPose> CSAdditiveBasePose;
1020         Объявляет — FCompactPose AdditiveBasePose;
1021         Объявляет — FBlendedCurve AdditiveCurve;
1022         Объявляет — UE::Anim::FStackAttributeContainer AdditiveAttributes;
1023         Вызывает AdditiveCurve.InitFrom(BoneContainer)
1024         Вызывает AdditiveBasePose.SetBoneContainer(&BoneContainer)
1026         Объявляет — FAnimationPoseData AnimationPoseData(AdditiveBasePose, AdditiveCurve, AdditiveAttributes);
1027         Вызывает Sequence->GetAdditiveBasePose(AnimationPoseData, FAnimExtractContext(static_cast<double>(PreviewInstance->GetCurrentTime())))
1028         Вызывает CSAdditiveBasePose.InitPose(AnimationPoseData.GetPose())
1031         Объявляет — const int32 NumSkeletonBones = BoneContainer.GetNumBones();
1033         Вызывает AdditiveBasePoses.AddUninitialized(NumSkeletonBones)
1035         Цикл — for (int32 i = 0; i < AdditiveBasePoses.Num(); ++i)
1037           Объявляет — FCompactPoseBoneIndex CompactIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(i));
1041           Если (CSAdditiveBasePose.GetPose().IsValidIndex(CompactIndex))
1043             Записывает в AdditiveBasePoses[i] значение CSAdditiveBasePose.GetComponentSpaceTransform(CompactIndex)
1045           Иначе
1047             Записывает в AdditiveBasePoses[i] значение FTransform::Identity
```

<a id="sym-1116286"></a>

## UDebugSkelMeshComponent::ReportAnimNotifyError

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1057 · function

```
void UDebugSkelMeshComponent::ReportAnimNotifyError(const FText & Error,UObject * InSourceNotify)
```

AST · строки 1057–1071

```
1059 Перебор — for (FAnimNotifyErrors& Errors : AnimNotifyErrors)
1061   Если (Errors.SourceNotify == InSourceNotify)
1063     Вызывает Errors.Errors.Add(Error.ToString())
1064     Завершает вызов без значения
1068 Объявляет — int32 i = AnimNotifyErrors.Num();
1069 Вызывает AnimNotifyErrors.Add(FAnimNotifyErrors(InSourceNotify))
1070 Вызывает AnimNotifyErrors[i].Errors.Add(Error.ToString())
```

<a id="sym-1116287"></a>

## UDebugSkelMeshComponent::ClearAnimNotifyErrors

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1073 · function

```
void UDebugSkelMeshComponent::ClearAnimNotifyErrors(UObject * InSourceNotify)
```

AST · строки 1073–1082

```
1075 Перебор — for (FAnimNotifyErrors& Errors : AnimNotifyErrors)
1077   Если (Errors.SourceNotify == InSourceNotify)
1079     Вызывает Errors.Errors.Empty()
```

<a id="sym-1116288"></a>

## UDebugSkelMeshComponent::RegisterExtendedViewportTextDelegate

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1084 · function

```
FDelegateHandle UDebugSkelMeshComponent::RegisterExtendedViewportTextDelegate(const FGetExtendedViewportText & InDelegate)
```

AST · строки 1084–1088

```
1086 Вызывает ExtendedViewportTextDelegates.Add(InDelegate)
1087 Возвращает ExtendedViewportTextDelegates.Last().GetHandle()
```

<a id="sym-1116289"></a>

## UDebugSkelMeshComponent::UnregisterExtendedViewportTextDelegate

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1090 · function

```
void UDebugSkelMeshComponent::UnregisterExtendedViewportTextDelegate(const FDelegateHandle & InDelegateHandle)
```

AST · строки 1090–1096

```
1092 Вызывает ExtendedViewportTextDelegates.RemoveAll([&InDelegateHandle](const FGetExtendedViewportText& InDelegate) { return InDelegate.GetHandle() == InDelegateHandle; })
```

<a id="sym-1116290"></a>

## UDebugSkelMeshComponent::UnregisterExtendedViewportTextDelegate::__anon46fdfe5a0302

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1093 · function

```
UDebugSkelMeshComponent::UnregisterExtendedViewportTextDelegate::__anon46fdfe5a0302(const FGetExtendedViewportText& InDelegate)
```

Лямбда AST · строки 1093–1095

```
1092 Захват лямбды — [&InDelegateHandle]
1094 Возвращает InDelegate.GetHandle() == InDelegateHandle
```

<a id="sym-1116291"></a>

## UDebugSkelMeshComponent::RegisterOnDebugForceLODChangedDelegate

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1098 · function

```
FDelegateHandle UDebugSkelMeshComponent::RegisterOnDebugForceLODChangedDelegate(const FOnDebugForceLODChanged & InDelegate)
```

AST · строки 1098–1102

```
1100 Записывает в OnDebugForceLODChangedDelegate значение InDelegate
1101 Возвращает OnDebugForceLODChangedDelegate.GetHandle()
```

<a id="sym-1116292"></a>

## UDebugSkelMeshComponent::UnregisterOnDebugForceLODChangedDelegate

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1104 · function

```
void UDebugSkelMeshComponent::UnregisterOnDebugForceLODChangedDelegate()
```

AST · строки 1104–1108

```
1106 Вызывает checkf(OnDebugForceLODChangedDelegate.IsBound(), TEXT("OnDebugForceLODChangedDelegate is not registered"))
1107 Вызывает OnDebugForceLODChangedDelegate.Unbind()
```

<a id="sym-1116293"></a>

## UDebugSkelMeshComponent::ToggleClothSectionsVisibility

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1112 · function

```
void UDebugSkelMeshComponent::ToggleClothSectionsVisibility(bool bShowOnlyClothSections)
```

AST · строки 1112–1136

```
1114 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
1115 Если (SkelMeshRenderData)
1117   Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshRenderData->LODRenderData.Num(); LODIndex++)
1119     Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
1121     Цикл — for (int32 SecIdx = 0; SecIdx < LODData.RenderSections.Num(); SecIdx++)
1123       Объявляет — FSkelMeshRenderSection& Section = LODData.RenderSections[SecIdx];
1125       Если (Section.HasClothingData())
1127         Вызывает ShowMaterialSection(Section.MaterialIndex, SecIdx, bShowOnlyClothSections, LODIndex)
1129       Иначе
1131         Вызывает ShowMaterialSection(Section.MaterialIndex, SecIdx, !bShowOnlyClothSections, LODIndex)
```

<a id="sym-1116294"></a>

## UDebugSkelMeshComponent::RestoreClothSectionsVisibility

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1138 · function

```
void UDebugSkelMeshComponent::RestoreClothSectionsVisibility()
```

AST · строки 1138–1149

```
1140 Если (!GetSkeletalMeshAsset())
1142   Завершает вызов без значения
1145 Цикл — for(int32 LODIndex = 0; LODIndex < GetNumLODs(); LODIndex++)
1147   Вызывает ShowAllMaterialSections(LODIndex)
```

<a id="sym-1116295"></a>

## UDebugSkelMeshComponent::SetMeshSectionVisibilityForCloth

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1151 · function

```
void UDebugSkelMeshComponent::SetMeshSectionVisibilityForCloth(FGuid InClothGuid,bool bVisibility)
```

AST · строки 1151–1178

```
1153 Если (!InClothGuid.IsValid())
1156   Завершает вызов без значения
1159 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
1160 Если (SkelMeshRenderData)
1162   Цикл — for(int32 LODIndex = 0; LODIndex < SkelMeshRenderData->LODRenderData.Num(); LODIndex++)
1164     Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
1166     Цикл — for(int32 SecIdx = 0; SecIdx < LODData.RenderSections.Num(); SecIdx++)
1168       Объявляет — FSkelMeshRenderSection& Section = LODData.RenderSections[SecIdx];
1171       Если (Section.HasClothingData() && Section.ClothingData.AssetGuid == InClothGuid)
1173         Вызывает ShowMaterialSection(Section.MaterialIndex, SecIdx, bVisibility, LODIndex)
```

<a id="sym-1116296"></a>

## UDebugSkelMeshComponent::ResetMeshSectionVisibility

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1180 · function

```
void UDebugSkelMeshComponent::ResetMeshSectionVisibility()
```

AST · строки 1180–1186

```
1182 Цикл — for (int32 LODIndex = 0; LODIndex < GetNumLODs(); LODIndex++)
1184   Вызывает ShowAllMaterialSections(LODIndex)
```

<a id="sym-1116297"></a>

## UDebugSkelMeshComponent::CheckClothTeleport

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1188 · function

```
void UDebugSkelMeshComponent::CheckClothTeleport()
```

AST · строки 1188–1193

```
1189 Пустое тело функции.
```

<a id="sym-1116298"></a>

## UDebugSkelMeshComponent::SetTurnTableMode

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1195 · function

```
void UDebugSkelMeshComponent::SetTurnTableMode(EPersonaTurnTableMode::Type NewMode)
```

AST · строки 1195–1208

```
1197 Если (TurnTableMode == NewMode)
1199   Завершает вызов без значения
1201 Записывает в TurnTableMode значение NewMode
1203 Если (TurnTableMode == EPersonaTurnTableMode::Stopped)
1206   Вызывает SetProcessRootMotionModeInternal(ProcessRootMotionMode)
```

<a id="sym-1116299"></a>

## UDebugSkelMeshComponent::TickComponent

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1210 · function

```
void UDebugSkelMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 1210–1259

```
1213 Если (GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling())
1215   Завершает вызов без значения
1218 Если (TurnTableMode == EPersonaTurnTableMode::Playing)
1220   Объявляет — FRotator Rotation = GetRelativeTransform().Rotator();
1222   Объявляет — float CurrentTimeDilation = 1.0f;
1223   Если (UWorld* MyWorld = GetWorld())
1225     Записывает в CurrentTimeDilation значение MyWorld->GetWorldSettings()->GetEffectiveTimeDilation()
1227   Обновляет Rotation.Yaw операцией += с 36.f * TurnTableSpeedScaling * DeltaTime / FMath::Max(CurrentTimeDilation, KINDA_SMALL_NUMBER)
1228   Вызывает SetRelativeRotation(Rotation)
1232 Записывает в bCachedMaterialParameterIndicesAreDirty значение true
1235 Если (bRequiredBonesUpToDateDuringTick)
1237   Записывает в bRequiredBonesUpToDate значение false
1240 Если (bTrackAttachedInstanceLOD)
1242   Объявляет — UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(AnimScriptInstance);
1243   Объявляет — USkeletalMeshComponent* TargetMeshComp = PreviewInstance->GetDebugSkeletalMeshComponent();
1244   Если (TargetMeshComp && TargetMeshComp->GetPredictedLODLevel() + 1 != GetForcedLOD())
1246     Вызывает SetDebugForcedLOD(TargetMeshComp->GetPredictedLODLevel() + 1)
1250 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
1254 Записывает в bPerformSingleClothingTick значение false
1257 Вызывает RefreshSelectedClothingSkinnedPositions()
1258 Завершает вызов без значения
```

<a id="sym-1116300"></a>

## UDebugSkelMeshComponent::RefreshSelectedClothingSkinnedPositions

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1261 · function

```
void UDebugSkelMeshComponent::RefreshSelectedClothingSkinnedPositions()
```

AST · строки 1261–1296

```
1263 Если (GetSkeletalMeshAsset() && SelectedClothingGuidForPainting.IsValid())
1265   Объявляет — const TObjectPtr<UClothingAssetBase>* const Asset = GetSkeletalMeshAsset()->GetMeshClothingAssets().FindByPredicate( [this](const TObjectPtr<UClothingAssetBase>& Item) -> bool { return Item && Item->GetAssetGuid() == SelectedClothingGuidForPainting; });
1271   Если (const UClothingAssetCommon* const ConcreteAsset = Cast<const UClothingAssetCommon>(Asset ? *Asset : nullptr))
1273     Если (ConcreteAsset->LodData.IsValidIndex(SelectedClothingLodForPainting))
1275       Объявляет — TArray<FMatrix44f> RefToLocals;
1276       Вызывает GetCurrentRefToLocalMatrices(RefToLocals, 0)
1278       Объявляет — const FClothLODDataCommon& LodData = ConcreteAsset->LodData[SelectedClothingLodForPainting];
1280       Вызывает ClothingMeshUtils::SkinPhysicsMesh( ConcreteAsset->UsedBoneIndices, LodData.PhysicalMeshData, FTransform::Identity, RefToLocals.GetData(), RefToLocals.Num(), SkinnedSelectedClothingPositions, SkinnedSelectedClothingNormals)
1289       Вызывает RebuildCachedClothBounds()
1290       Завершает вызов без значения
1294 Вызывает SkinnedSelectedClothingNormals.Reset()
1295 Вызывает SkinnedSelectedClothingPositions.Reset()
```

<a id="sym-1116301"></a>

## UDebugSkelMeshComponent::RefreshSelectedClothingSkinnedPositions::__anon46fdfe5a0402

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1267 · function

```
bool UDebugSkelMeshComponent::RefreshSelectedClothingSkinnedPositions::__anon46fdfe5a0402(const TObjectPtr<UClothingAssetBase>& Item)
```

Лямбда AST · строки 1267–1269

```
1266 Захват лямбды — [this]
1268 Возвращает Item && Item->GetAssetGuid() == SelectedClothingGuidForPainting
```

<a id="sym-1116302"></a>

## UDebugSkelMeshComponent::GetUsedMaterials

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1298 · function

```
void UDebugSkelMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 1298–1309

```
1300 Вызывает USkeletalMeshComponent::GetUsedMaterials(OutMaterials, bGetDebugMaterials)
1302 Если (bGetDebugMaterials)
1304   Вызывает OutMaterials.Add(GEngine->ClothPaintMaterialInstance)
1305   Вызывает OutMaterials.Add(GEngine->ClothPaintMaterialWireframeInstance)
1306   Вызывает OutMaterials.Add(GEngine->ClothPaintOpaqueMaterialInstance)
1307   Вызывает OutMaterials.Add(GEngine->ClothPaintOpaqueMaterialWireframeInstance)
```

<a id="sym-1116303"></a>

## UDebugSkelMeshComponent::GetMutableClothingSimulation

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1314 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IClothingSimulation * UDebugSkelMeshComponent::GetMutableClothingSimulation()
```

AST · строки 1314–1326

```
1316 Если (GetClothingSimulationInstances().Num())
1319   Если (IClothingSimulationInterface* const ClothingSimulation = const_cast<IClothingSimulationInterface*>(GetClothingSimulationInstances()[0].GetClothingSimulation()))
1322     Возвращает ClothingSimulation->DynamicCastToIClothingSimulation()
1325 Возвращает nullptr
```

<a id="sym-1116304"></a>

## UDebugSkelMeshComponent::RebuildCachedClothBounds

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1329 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDebugSkelMeshComponent::RebuildCachedClothBounds()
```

AST · строки 1329–1339

```
1331 Объявляет — FBox ClothBBox(ForceInit);
1333 Цикл — for ( int32 Index = 0; Index < SkinnedSelectedClothingPositions.Num(); ++Index )
1335   Обновляет ClothBBox операцией += с (FVector)SkinnedSelectedClothingPositions[Index]
1338 Записывает в CachedClothBounds значение FBoxSphereBounds(ClothBBox)
```

<a id="sym-1116305"></a>

## UDebugSkelMeshComponent::ShowReferencePose

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1341 · function

```
void UDebugSkelMeshComponent::ShowReferencePose(bool bRefPose)
```

AST · строки 1341–1347

```
1343 Если (bRefPose)
1345   Вызывает EnablePreview(true, nullptr)
```

<a id="sym-1116306"></a>

## UDebugSkelMeshComponent::IsReferencePoseShown

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1349 · function

```
bool UDebugSkelMeshComponent::IsReferencePoseShown() const
```

AST · строки 1349–1352

```
1351 Возвращает (IsPreviewOn() && PreviewInstance->GetCurrentAsset() == nullptr)
```

<a id="sym-1116307"></a>

## FDebugSkelMeshSceneProxyCommon::GetDynamicMeshElements

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1357 · function

```
void FDebugSkelMeshSceneProxyCommon::GetDynamicMeshElements(const FPrimitiveSceneProxy * SceneProxy,const FSkeletalMeshObject * MeshObject,const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 1357–1449

```
1365 Если (MeshObject && DynamicData && (DynamicData->bDrawNormals || DynamicData->bDrawTangents || DynamicData->bDrawBinormals))
1367   Цикл — for(int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1369     Если (VisibilityMap & (1 << ViewIndex))
1371       Вызывает MeshObject->DrawVertexElements(Collector.GetPDI(ViewIndex), SceneProxy->GetLocalToWorld(), DynamicData->bDrawNormals, DynamicData->bDrawTangents, DynamicData->bDrawBinormals)
1376 Если (DynamicData && DynamicData->ClothingSimDataIndexWhenPainting != INDEX_NONE && DynamicData->bDrawClothPaintPreview)
1378   Если (DynamicData->SkinnedPositions.Num() > 0 && DynamicData->ClothingVisiblePropertyValues.Num() > 0)
1380     Если (Views.Num())
1382       Объявляет — FDynamicMeshBuilder MeshBuilderSurface(Views[0]->GetFeatureLevel());
1383       Объявляет — FDynamicMeshBuilder MeshBuilderWireframe(Views[0]->GetFeatureLevel());
1385       Объявляет — const TArray<uint32>& Indices = DynamicData->ClothingSimIndices;
1386       Объявляет — const TArray<FVector3f>& Vertices = DynamicData->SkinnedPositions;
1387       Объявляет — const TArray<FVector3f>& Normals = DynamicData->SkinnedNormals;
1389       Объявляет — float* ValueArray = DynamicData->ClothingVisiblePropertyValues.GetData();
1391       Объявляет — const int32 NumVerts = Vertices.Num();
1393       Объявляет — const FLinearColor Magenta = FLinearColor(1.0f, 0.0f, 1.0f);
1394       Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
1396         Объявляет — FDynamicMeshVertex Vert;
1398         Записывает в Vert.Position значение Vertices[VertIndex]
1399         Записывает в Vert.TextureCoordinate[0] значение { 1.0f, 1.0f }
1400         Записывает в Vert.TangentZ значение DynamicData->bFlipNormal ? -Normals[VertIndex] : Normals[VertIndex]
1402         Объявляет — float CurrValue = ValueArray[VertIndex];
1403         Объявляет — float Range = DynamicData->PropertyViewMax - DynamicData->PropertyViewMin;
1404         Объявляет — float ClampedViewValue = FMath::Clamp(CurrValue, DynamicData->PropertyViewMin, DynamicData->PropertyViewMax);
1405         Объявляет — const FLinearColor Color = CurrValue == 0.0f ? Magenta : (FLinearColor::White * ((ClampedViewValue - DynamicData->PropertyViewMin) / Range));
1406         Записывает в Vert.Color значение Color.ToFColor(true)
1408         Вызывает MeshBuilderSurface.AddVertex(Vert)
1409         Вызывает MeshBuilderWireframe.AddVertex(Vert)
1412       Объявляет — const int32 NumIndices = Indices.Num();
1413       Цикл — for (int32 TriBaseIndex = 0; TriBaseIndex < NumIndices; TriBaseIndex += 3)
1415         Если (DynamicData->bFlipNormal)
1417           Вызывает MeshBuilderSurface.AddTriangle(Indices[TriBaseIndex], Indices[TriBaseIndex + 2], Indices[TriBaseIndex + 1])
1418           Вызывает MeshBuilderWireframe.AddTriangle(Indices[TriBaseIndex], Indices[TriBaseIndex + 2], Indices[TriBaseIndex + 1])
1420         Иначе
1422           Вызывает MeshBuilderSurface.AddTriangle(Indices[TriBaseIndex], Indices[TriBaseIndex + 1], Indices[TriBaseIndex + 2])
1423           Вызывает MeshBuilderWireframe.AddTriangle(Indices[TriBaseIndex], Indices[TriBaseIndex + 1], Indices[TriBaseIndex + 2])
1428       Объявляет — UMaterialInstanceDynamic* SurfaceMID = (DynamicData->bDoubleSidedOpaqueCloth && GEngine->ClothPaintOpaqueMaterialInstance) ? GEngine->ClothPaintOpaqueMaterialInstance : GEngine->ClothPaintMaterialInstance;
1429       Вызывает check(SurfaceMID)
1430       Объявляет — UMaterialInstanceDynamic* WireMID = (DynamicData->bDoubleSidedOpaqueCloth && GEngine->ClothPaintOpaqueMaterialWireframeInstance) ? GEngine->ClothPaintOpaqueMaterialWireframeInstance : GEngine->ClothPaintMaterialWireframeInstance;
1431       Вызывает check(WireMID)
1433       Объявляет — FMaterialRenderProxy* MatProxySurface = SurfaceMID->GetRenderProxy();
1434       Объявляет — FMaterialRenderProxy* MatProxyWireframe = WireMID->GetRenderProxy();
1436       Если (MatProxySurface && MatProxyWireframe)
1438         Объявляет — const int32 NumViews = Views.Num();
1439         Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
1441           Объявляет — const FSceneView* View = Views[ViewIndex];
1442           Вызывает MeshBuilderSurface.GetMesh(SceneProxy->GetLocalToWorld(), MatProxySurface, SDPG_Foreground, false, false, ViewIndex, Collector)
1443           Вызывает MeshBuilderWireframe.GetMesh(SceneProxy->GetLocalToWorld(), MatProxyWireframe, SDPG_Foreground, false, false, ViewIndex, Collector)
```

<a id="sym-1116308"></a>

## FDebugSkelMeshSceneProxy::FDebugSkelMeshSceneProxy

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1454 · function

```
FDebugSkelMeshSceneProxy::FDebugSkelMeshSceneProxy(const UDebugSkelMeshComponent * InComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,FLinearColor InWireframeOverlayColor)
```

AST · строки 1454–1463

```
1455 Инициализирует — : FSkeletalMeshSceneProxy(InComponent, InSkelMeshRenderData)
1457 Вызывает SetWireframeColor(InWireframeOverlayColor)
1459 Если (GEngine->ClothPaintMaterial)
1461   Обновляет MaterialRelevance операцией |= с GEngine->ClothPaintMaterial->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
```

<a id="sym-1116309"></a>

## FDebugSkelMeshSceneProxy::GetTypeHash

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1465 · function

```
SIZE_T FDebugSkelMeshSceneProxy::GetTypeHash() const
```

AST · строки 1465–1469

```
1467 Объявляет — static size_t UniquePointer;
1468 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1116310"></a>

## FDebugSkelMeshSceneProxy::GetDynamicMeshElements

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1471 · function

```
void FDebugSkelMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 1471–1478

```
1473 Если (!DynamicData || DynamicData->bDrawMesh)
1475   Вызывает GetMeshElementsConditionallySelectable(Views, ViewFamily, IsSelectable(), VisibilityMap, Collector)
1477 Вызывает FDebugSkelMeshSceneProxyCommon::GetDynamicMeshElements(this, GetMeshObject(), Views, ViewFamily, VisibilityMap, Collector)
```

<a id="sym-1116311"></a>

## FDebugSkelMeshSceneProxyNanite::FDebugSkelMeshSceneProxyNanite

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1483 · function

```
FDebugSkelMeshSceneProxyNanite::FDebugSkelMeshSceneProxyNanite(const Nanite::FMaterialAudit & Materials,const UDebugSkelMeshComponent * InComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,FLinearColor InWireframeOverlayColor)
```

AST · строки 1483–1487

```
1484 Инициализирует — : Nanite::FSkinnedSceneProxy(Materials, InComponent, InSkelMeshRenderData)
1486 Вызывает SetWireframeColor(InWireframeOverlayColor)
```

<a id="sym-1116312"></a>

## FDebugSkelMeshSceneProxyNanite::GetTypeHash

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1489 · function

```
SIZE_T FDebugSkelMeshSceneProxyNanite::GetTypeHash() const
```

AST · строки 1489–1493

```
1491 Объявляет — static size_t UniquePointer;
1492 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1116313"></a>

## FDebugSkelMeshSceneProxyNanite::GetDynamicMeshElements

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1495 · function

```
void FDebugSkelMeshSceneProxyNanite::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 1495–1502

```
1497 Если (!DynamicData || DynamicData->bDrawMesh)
1499   Вызывает Nanite::FSkinnedSceneProxy::GetDynamicMeshElements(Views, ViewFamily, VisibilityMap, Collector)
1501 Вызывает FDebugSkelMeshSceneProxyCommon::GetDynamicMeshElements(this, GetMeshObject(), Views, ViewFamily, VisibilityMap, Collector)
```

<a id="sym-1116314"></a>

## FDebugSkelMeshDynamicData::FDebugSkelMeshDynamicData

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1505 · function

```
FDebugSkelMeshDynamicData::FDebugSkelMeshDynamicData(UDebugSkelMeshComponent * InComponent)
```

AST · строки 1505–1566

```
1506 Инициализирует — : bDrawMesh(InComponent->bDrawMesh) , bDrawNormals(InComponent->bDrawNormals) , bDrawTangents(InComponent->bDrawTangents) , bDrawBinormals(InComponent->bDrawBinormals) , bDrawClothPaintPreview(InComponent->bShowClothData) , bFlipNormal(InComponent->bClothFlipNormal) , bDoubleSidedOpaqueCloth(!InComponent->bClothCullBackface && InComponent->ClothMeshOpacity == 1.f) , ClothingSimDataIndexWhenPainting(INDEX_NONE) , PropertyViewMin(InComponent->MinClothPropertyView) , PropertyViewMax(InComponent->MaxClothPropertyView)
1517 Если (InComponent->SelectedClothingGuidForPainting.IsValid())
1519   Записывает в SkinnedPositions значение InComponent->SkinnedSelectedClothingPositions
1520   Записывает в SkinnedNormals значение InComponent->SkinnedSelectedClothingNormals
1522   Если (USkeletalMesh* Mesh = InComponent->GetSkeletalMeshAsset())
1524     Объявляет — const int32 NumClothingAssets = Mesh->GetMeshClothingAssets().Num();
1525     Цикл — for(int32 ClothingAssetIndex = 0; ClothingAssetIndex < NumClothingAssets; ++ClothingAssetIndex)
1527       Объявляет — UClothingAssetBase* BaseAsset = Mesh->GetMeshClothingAssets()[ClothingAssetIndex];
1528       Если (BaseAsset && BaseAsset->GetAssetGuid() == InComponent->SelectedClothingGuidForPainting)
1530         Записывает в ClothingSimDataIndexWhenPainting значение ClothingAssetIndex
1532         Если (UClothingAssetCommon* ConcreteAsset = Cast<UClothingAssetCommon>(BaseAsset))
1534           Если (ConcreteAsset->LodData.IsValidIndex(InComponent->SelectedClothingLodForPainting))
1536             Объявляет — const FClothLODDataCommon& LodData = ConcreteAsset->LodData[InComponent->SelectedClothingLodForPainting];
1538             Записывает в ClothingSimIndices значение LodData.PhysicalMeshData.Indices
1540             Если (LodData.PointWeightMaps.IsValidIndex(InComponent->SelectedClothingLodMaskForPainting))
1542               Объявляет — const FPointWeightMap& Mask = LodData.PointWeightMaps[InComponent->SelectedClothingLodMaskForPainting];
1544               Записывает в ClothingVisiblePropertyValues значение Mask.Values
1549         Выходит из ближайшего цикла или switch — break;
1556 Если (UMaterialInstanceDynamic* const SurfaceMID = GEngine->ClothPaintMaterialInstance)
1558   Вызывает SurfaceMID->SetScalarParameterValue(FName("ClothOpacity"), InComponent->ClothMeshOpacity)
1559   Вызывает SurfaceMID->SetScalarParameterValue(FName("BackfaceCull"), InComponent->bClothCullBackface ? 1.f : 0.f)
1561 Если (UMaterialInstanceDynamic* const WireMID = GEngine->ClothPaintMaterialWireframeInstance)
1563   Вызывает WireMID->SetScalarParameterValue(FName("ClothOpacity"), InComponent->ClothMeshOpacity)
1564   Вызывает WireMID->SetScalarParameterValue(FName("BackfaceCull"), 1.f)
```

<a id="sym-1116315"></a>

## FScopedSuspendAlternateSkinWeightPreview::FScopedSuspendAlternateSkinWeightPreview

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1568 · function

```
FScopedSuspendAlternateSkinWeightPreview::FScopedSuspendAlternateSkinWeightPreview(USkeletalMesh * SkeletalMesh)
```

AST · строки 1568–1591

```
1570 Вызывает SuspendedComponentArray.Empty(2)
1571 Если (SkeletalMesh != nullptr)
1574   Цикл — for (TObjectIterator<UDebugSkelMeshComponent> It; It; ++It)
1576     Объявляет — UDebugSkelMeshComponent* DebugSKComp = *It;
1577     Если (DebugSKComp->GetSkeletalMeshAsset() == SkeletalMesh)
1579       Объявляет — const FName ProfileName = DebugSKComp->GetCurrentSkinWeightProfileName();
1580       Если (ProfileName != NAME_None)
1582         Вызывает DebugSKComp->ClearSkinWeightProfile()
1583         Объявляет — TTuple<UDebugSkelMeshComponent*, FName> ComponentTupple;
1584         Записывает в ComponentTupple.Key значение DebugSKComp
1585         Записывает в ComponentTupple.Value значение ProfileName
1586         Вызывает SuspendedComponentArray.Add(ComponentTupple)
```

<a id="sym-1116316"></a>

## FScopedSuspendAlternateSkinWeightPreview::~FScopedSuspendAlternateSkinWeightPreview

Source/Editor/UnrealEd/Private/Animation/DebugSkelMeshComponent.cpp, строка 1593 · function

```
FScopedSuspendAlternateSkinWeightPreview::~FScopedSuspendAlternateSkinWeightPreview()
```

AST · строки 1593–1601

```
1596 Перебор — for (const TTuple<UDebugSkelMeshComponent*, FName>& ComponentTupple : SuspendedComponentArray)
1598   Вызывает ComponentTupple.Key->SetSkinWeightProfile(ComponentTupple.Value)
1600 Вызывает SuspendedComponentArray.Empty()
```

<a id="sym-1116317"></a>

## UEditorAnimBaseObj::UEditorAnimBaseObj

Source/Editor/UnrealEd/Private/Animation/EditorAnimBaseObj.cpp, строка 14 · function

```
UEditorAnimBaseObj::UEditorAnimBaseObj(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1116318"></a>

## UEditorAnimBaseObj::InitFromAnim

Source/Editor/UnrealEd/Private/Animation/EditorAnimBaseObj.cpp, строка 19 · function

```
void UEditorAnimBaseObj::InitFromAnim(UAnimSequenceBase * AnimObjectIn,FOnAnimObjectChange OnChangeIn)
```

AST · строки 19–23

```
21 Записывает в AnimObject значение AnimObjectIn
22 Записывает в OnChange значение OnChangeIn
```

<a id="sym-1116319"></a>

## UEditorAnimBaseObj::ApplyChangesToMontage

Source/Editor/UnrealEd/Private/Animation/EditorAnimBaseObj.cpp, строка 25 · function

```
bool UEditorAnimBaseObj::ApplyChangesToMontage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-1116320"></a>

## UEditorAnimBaseObj::PreEditChange

Source/Editor/UnrealEd/Private/Animation/EditorAnimBaseObj.cpp, строка 30 · function

```
void UEditorAnimBaseObj::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 30–36

```
32 Вызывает Super::PreEditChange(PropertyThatWillChange)
35 Вызывает AnimObject->Modify()
```

<a id="sym-1116321"></a>

## UEditorAnimBaseObj::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Animation/EditorAnimBaseObj.cpp, строка 38 · function

```
void UEditorAnimBaseObj::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 38–49

```
40 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
42 Если (OnChange.IsBound() && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
44   Если (ApplyChangesToMontage())
46     Вызывает OnChange.Execute(this, PropertyChangeRequiresRebuild(PropertyChangedEvent))
```

<a id="sym-1116322"></a>

## UEditorAnimCompositeSegment::UEditorAnimCompositeSegment

Source/Editor/UnrealEd/Private/Animation/EditorAnimCompositeSegment.cpp, строка 15 · function

```
UEditorAnimCompositeSegment::UEditorAnimCompositeSegment(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в AnimSegmentIndex значение 0
```

<a id="sym-1116323"></a>

## UEditorAnimCompositeSegment::InitAnimSegment

Source/Editor/UnrealEd/Private/Animation/EditorAnimCompositeSegment.cpp, строка 21 · function

```
void UEditorAnimCompositeSegment::InitAnimSegment(int32 AnimSegmentIndexIn)
```

AST · строки 21–31

```
23 Записывает в AnimSegmentIndex значение AnimSegmentIndexIn
24 Если (UAnimComposite* Composite = Cast<UAnimComposite>(AnimObject))
26   Если (Composite->AnimationTrack.AnimSegments.IsValidIndex(AnimSegmentIndex))
28     Записывает в AnimSegment значение Composite->AnimationTrack.AnimSegments[AnimSegmentIndex]
```

<a id="sym-1116324"></a>

## UEditorAnimCompositeSegment::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Animation/EditorAnimCompositeSegment.cpp, строка 33 · function

```
void UEditorAnimCompositeSegment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–41

```
35 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimReference))
37   Вызывает AnimSegment.UpdateCachedPlayLength()
40 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1116325"></a>

## UEditorAnimCompositeSegment::ApplyChangesToMontage

Source/Editor/UnrealEd/Private/Animation/EditorAnimCompositeSegment.cpp, строка 43 · function

```
bool UEditorAnimCompositeSegment::ApplyChangesToMontage()
```

AST · строки 43–63

```
45 Если (UAnimComposite* Composite = Cast<UAnimComposite>(AnimObject))
47   Если (Composite->AnimationTrack.AnimSegments.IsValidIndex(AnimSegmentIndex))
49     Если (AnimSegment.GetAnimReference() && Composite->GetSkeleton()->IsCompatibleForEditor(AnimSegment.GetAnimReference()->GetSkeleton()))
51       Записывает в Composite->AnimationTrack.AnimSegments[AnimSegmentIndex] значение AnimSegment
52       Возвращает true
54     Иначе
56       Вызывает AnimSegment.SetAnimReference(Composite->AnimationTrack.AnimSegments[AnimSegmentIndex].GetAnimReference(), false)
57       Возвращает false
62 Возвращает false
```

<a id="sym-1116326"></a>

## UEditorAnimCompositeSegment::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Private/Animation/EditorAnimCompositeSegment.cpp, строка 65 · function

```
bool UEditorAnimCompositeSegment::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 65–73

```
67 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
72 Возвращает !(PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimEndTime) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimStartTime) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimPlayRate) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, LoopingCount))
```

<a id="sym-1116327"></a>

## UEditorAnimCurveBoneLinks::UEditorAnimCurveBoneLinks

Source/Editor/UnrealEd/Private/Animation/EditorAnimCurveBoneLinks.cpp, строка 13 · function

```
UEditorAnimCurveBoneLinks::UEditorAnimCurveBoneLinks(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer) , MaxLOD (0xFF)
16 Пустое тело функции.
```

<a id="sym-1116328"></a>

## UEditorAnimCurveBoneLinks::Initialize

Source/Editor/UnrealEd/Private/Animation/EditorAnimCurveBoneLinks.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEditorAnimCurveBoneLinks::Initialize(const TWeakPtr<class IEditableSkeleton> InEditableSkeleton,const FSmartName & InCurveName,FOnAnimCurveBonesChange OnChangeIn)
```

AST · строки 20–26

```
22 Записывает в AnimCurveMetaData значение nullptr
23 Записывает в CurveName значение InCurveName.DisplayName
24 Записывает в OnChange значение OnChangeIn
25 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1116329"></a>

## UEditorAnimCurveBoneLinks::Initialize

Source/Editor/UnrealEd/Private/Animation/EditorAnimCurveBoneLinks.cpp, строка 29 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEditorAnimCurveBoneLinks::Initialize(UAnimCurveMetaData * InAnimCurveMetaData,const FName & InCurveName,FOnAnimCurveBonesChange OnChangeIn)
```

AST · строки 29–35

```
31 Записывает в AnimCurveMetaData значение InAnimCurveMetaData
32 Записывает в CurveName значение InCurveName
33 Записывает в OnChange значение OnChangeIn
34 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1116330"></a>

## UEditorAnimCurveBoneLinks::Refresh

Source/Editor/UnrealEd/Private/Animation/EditorAnimCurveBoneLinks.cpp, строка 37 · function

```
void UEditorAnimCurveBoneLinks::Refresh(const FName & InCurveName,const TArray<FBoneReference> & CurrentLinks,uint8 InMaxLOD)
```

AST · строки 37–46

```
39 Если (AnimCurveMetaData.IsValid())
42   Записывает в CurveName значение InCurveName
43   Записывает в ConnectedBones значение CurrentLinks
44   Записывает в MaxLOD значение InMaxLOD
```

<a id="sym-1116331"></a>

## UEditorAnimCurveBoneLinks::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Animation/EditorAnimCurveBoneLinks.cpp, строка 48 · function

```
void UEditorAnimCurveBoneLinks::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 48–56

```
50 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
52 Если (OnChange.IsBound())
54   Вызывает OnChange.Execute(this)
```

<a id="sym-1116332"></a>

## UEditorAnimSegment::UEditorAnimSegment

Source/Editor/UnrealEd/Private/Animation/EditorAnimSegment.cpp, строка 15 · function

```
UEditorAnimSegment::UEditorAnimSegment(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
19 Записывает в AnimSlotIndex значение 0
20 Записывает в AnimSegmentIndex значение 0
```

<a id="sym-1116333"></a>

## UEditorAnimSegment::InitAnimSegment

Source/Editor/UnrealEd/Private/Animation/EditorAnimSegment.cpp, строка 23 · function

```
void UEditorAnimSegment::InitAnimSegment(int32 AnimSlotIndexIn,int32 AnimSegmentIndexIn)
```

AST · строки 23–34

```
25 Записывает в AnimSlotIndex значение AnimSlotIndexIn
26 Записывает в AnimSegmentIndex значение AnimSegmentIndexIn
27 Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimObject))
29   Если (Montage->SlotAnimTracks.IsValidIndex(AnimSlotIndex) && Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments.IsValidIndex(AnimSegmentIndex))
31     Записывает в AnimSegment значение Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments[AnimSegmentIndex]
```

<a id="sym-1116334"></a>

## UEditorAnimSegment::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Animation/EditorAnimSegment.cpp, строка 36 · function

```
void UEditorAnimSegment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 36–44

```
38 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimReference))
40   Вызывает AnimSegment.UpdateCachedPlayLength()
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1116335"></a>

## UEditorAnimSegment::ApplyChangesToMontage

Source/Editor/UnrealEd/Private/Animation/EditorAnimSegment.cpp, строка 46 · function

```
bool UEditorAnimSegment::ApplyChangesToMontage()
```

AST · строки 46–75

```
48 Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimObject))
50   Если (Montage->SlotAnimTracks.IsValidIndex(AnimSlotIndex) && Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments.IsValidIndex(AnimSegmentIndex) )
52     Если (AnimSegment.GetAnimReference() && Montage->GetSkeleton()->IsCompatibleForEditor(AnimSegment.GetAnimReference()->GetSkeleton()))
54       Записывает в Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments[AnimSegmentIndex] значение AnimSegment
55       Вызывает Montage->UpdateLinkableElements(AnimSlotIndex, AnimSegmentIndex)
58       Объявляет — int32 NumSegments = Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments.Num();
59       Цикл — for(int32 SegmentIdx = AnimSegmentIndex + 1 ; SegmentIdx < NumSegments ; ++SegmentIdx)
61         Вызывает Montage->UpdateLinkableElements(AnimSlotIndex, SegmentIdx)
64       Возвращает true
66     Иначе
68       Вызывает AnimSegment.SetAnimReference(Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments[AnimSegmentIndex].GetAnimReference())
69       Возвращает false
74 Возвращает false
```

<a id="sym-1116336"></a>

## UEditorAnimSegment::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Private/Animation/EditorAnimSegment.cpp, строка 77 · function

```
bool UEditorAnimSegment::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 77–85

```
79 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
84 Возвращает !(PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimEndTime) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimStartTime) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimPlayRate) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimSegment, LoopingCount))
```

<a id="sym-1116337"></a>

## UEditorCompositeSection::UEditorCompositeSection

Source/Editor/UnrealEd/Private/Animation/EditorCompositeSection.cpp, строка 13 · function

```
UEditorCompositeSection::UEditorCompositeSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SectionIndex значение INDEX_NONE
```

<a id="sym-1116338"></a>

## CopyMetaData

Source/Editor/UnrealEd/Private/Animation/EditorCompositeSection.cpp, строка 22 · function

```
void CopyMetaData(FCompositeSection & Source,FCompositeSection & Dest,UObject * DestOuter)
```

AST · строки 22–38

```
24 Объявляет — const int32 TotalMetaData = Source.MetaData.Num();
25 Вызывает Dest.MetaData.Reset(TotalMetaData)
26 Вызывает Dest.MetaData.AddZeroed(TotalMetaData)
28 Цикл — for (int32 Idx = 0; Idx < TotalMetaData; ++Idx)
30   Объявляет — UAnimMetaData* SourceMetaData = Source.MetaData[Idx];
31   Если (SourceMetaData)
33     Объявляет — TSubclassOf<UAnimMetaData> SourceMetaDataClass = SourceMetaData->GetClass();
34     Объявляет — UAnimMetaData* NewMetaData = NewObject<UAnimMetaData>(DestOuter, SourceMetaDataClass, NAME_None, RF_NoFlags, SourceMetaData);
35     Записывает в Dest.MetaData[Idx] значение NewMetaData
```

<a id="sym-1116339"></a>

## UEditorCompositeSection::InitSection

Source/Editor/UnrealEd/Private/Animation/EditorCompositeSection.cpp, строка 40 · function

```
void UEditorCompositeSection::InitSection(int32 SectionIndexIn)
```

AST · строки 40–51

```
42 Записывает в SectionIndex значение SectionIndexIn
43 Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimObject))
45   Если (Montage->CompositeSections.IsValidIndex(SectionIndex))
47     Записывает в CompositeSection значение Montage->CompositeSections[SectionIndex]
48     Вызывает CopyMetaData(Montage->CompositeSections[SectionIndex], CompositeSection, this)
```

<a id="sym-1116340"></a>

## UEditorCompositeSection::ApplyChangesToMontage

Source/Editor/UnrealEd/Private/Animation/EditorCompositeSection.cpp, строка 53 · function

```
bool UEditorCompositeSection::ApplyChangesToMontage()
```

AST · строки 53–67

```
55 Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimObject))
57   Если (Montage->CompositeSections.IsValidIndex(SectionIndex))
59     Вызывает CompositeSection.OnChanged(CompositeSection.GetTime())
60     Записывает в Montage->CompositeSections[SectionIndex] значение CompositeSection
61     Вызывает CopyMetaData(CompositeSection, Montage->CompositeSections[SectionIndex], Montage)
62     Возвращает true
66 Возвращает false
```

<a id="sym-1116341"></a>

## UEditorNotifyObject::UEditorNotifyObject

Source/Editor/UnrealEd/Private/Animation/EditorNotifyObject.cpp, строка 10 · function

```
UEditorNotifyObject::UEditorNotifyObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1116342"></a>

## UEditorNotifyObject::ApplyChangesToMontage

Source/Editor/UnrealEd/Private/Animation/EditorNotifyObject.cpp, строка 16 · function

```
bool UEditorNotifyObject::ApplyChangesToMontage()
```

AST · строки 16–44

```
18 Если (AnimObject)
20   Перебор — for(FAnimNotifyEvent& Notify : AnimObject->Notifies)
22     Если (Notify.Guid == Event.Guid)
24       Вызывает Event.OnChanged(Event.GetTime())
27       Если (Event.GetDuration() > 0.0f)
29         Вызывает Event.EndLink.OnChanged(Event.EndLink.GetTime())
32         Если (Event.GetLinkMethod() != Event.EndLink.GetLinkMethod())
34           Вызывает Event.EndLink.ChangeLinkMethod(Event.GetLinkMethod())
37       Записывает в Notify значение Event
38       Выходит из ближайшего цикла или switch — break;
43 Возвращает true
```

<a id="sym-1116343"></a>

## UEditorNotifyObject::InitialiseNotify

Source/Editor/UnrealEd/Private/Animation/EditorNotifyObject.cpp, строка 46 · function

```
void UEditorNotifyObject::InitialiseNotify(const FAnimNotifyEvent & InNotify)
```

AST · строки 46–54

```
48 Если (AnimObject)
50   Записывает в Event значение InNotify
52   Вызывает TryToCacheNotifyName()
```

<a id="sym-1116344"></a>

## UEditorNotifyObject::PropertyChangeRequiresRebuild

Source/Editor/UnrealEd/Private/Animation/EditorNotifyObject.cpp, строка 56 · function

```
bool UEditorNotifyObject::PropertyChangeRequiresRebuild(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 56–69

```
59 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UEditorNotifyObject, Event) && (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimNotifyEvent, Notify) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimNotifyEvent, NotifyStateClass)))
61   Объявляет — const bool bIsNotifyNameUnchanged = !TryToCacheNotifyName();
62   Если (bIsNotifyNameUnchanged)
64     Возвращает false
68 Возвращает Super::PropertyChangeRequiresRebuild(PropertyChangedEvent)
```

<a id="sym-1116345"></a>

## UEditorNotifyObject::TryToCacheNotifyName

Source/Editor/UnrealEd/Private/Animation/EditorNotifyObject.cpp, строка 71 · function

```
bool UEditorNotifyObject::TryToCacheNotifyName()
```

AST · строки 71–100

```
73 Объявляет — bool bChanged = false;
75 Объявляет — const auto TrySetName = [&bChanged, this](FName InName) { if (InName != CachedNotifyName) { CachedNotifyName = InName; bChanged = true; } };
84 Если (Event.Notify)
86   Объявляет — FName NewName = FName(Event.Notify->GetNotifyName());
87   Вызывает TrySetName(NewName)
89 Иначе
89   Если (Event.NotifyStateClass)
91     Объявляет — FName NewName = FName(Event.NotifyStateClass->GetNotifyName());
92     Вызывает TrySetName(NewName)
94   Иначе
96     Вызывает TrySetName(Event.NotifyName)
99 Возвращает bChanged
```

<a id="sym-1116346"></a>

## UEditorNotifyObject::TryToCacheNotifyName::__anon5e9dd37b0102

Source/Editor/UnrealEd/Private/Animation/EditorNotifyObject.cpp, строка 76 · function

```
UEditorNotifyObject::TryToCacheNotifyName::__anon5e9dd37b0102(FName InName)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [&bChanged, this]
77 Если (InName != CachedNotifyName)
79   Записывает в CachedNotifyName значение InName
80   Записывает в bChanged значение true
```

<a id="sym-1116347"></a>

## UEditorParentPlayerListObj::UEditorParentPlayerListObj

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 10 · function

```
UEditorParentPlayerListObj::UEditorParentPlayerListObj(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer) , AnimBlueprint(NULL)
13 Пустое тело функции.
```

<a id="sym-1116348"></a>

## UEditorParentPlayerListObj::AddOverridableNode

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 17 · function

```
FAnimParentNodeAssetOverride & UEditorParentPlayerListObj::AddOverridableNode(UAnimGraphNode_Base * Node)
```

Границы Ctags · строки 17–34

```
19 Объявляет — FAnimParentNodeAssetOverride* ExistingEntry = Overrides.FindByPredicate([Node](const FAnimParentNodeAssetOverride& Other) { return Other.ParentNodeGuid == Node->NodeGuid; });
24 Если (!ExistingEntry)
26   Вызывает Overrides.AddZeroed()
27   Записывает в Overrides.Last().ParentNodeGuid значение Node->NodeGuid
28   Записывает в Overrides.Last().NewAsset значение Node->GetAnimationAsset()
30   Вызывает GuidToVisualNodeMap.Add(Node->NodeGuid, Node)
33 Возвращает ExistingEntry ? *ExistingEntry : Overrides.Last()
```

<a id="sym-1116349"></a>

## UEditorParentPlayerListObj::AddOverridableNode::__anoned0bc1790102

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 20 · function

```
UEditorParentPlayerListObj::AddOverridableNode::__anoned0bc1790102(const FAnimParentNodeAssetOverride& Other)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [Node]
21 Возвращает Other.ParentNodeGuid == Node->NodeGuid
```

<a id="sym-1116350"></a>

## UEditorParentPlayerListObj::InitialiseFromBlueprint

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 36 · function

```
void UEditorParentPlayerListObj::InitialiseFromBlueprint(UAnimBlueprint * Blueprint)
```

AST · строки 36–73

```
38 Записывает в AnimBlueprint значение Blueprint
40 Вызывает Overrides.Empty()
42 Объявляет — TArray<UBlueprint*> BlueprintHierarchy;
43 Вызывает Blueprint->GetBlueprintHierarchyFromClass(Blueprint->GetAnimBlueprintGeneratedClass(), BlueprintHierarchy)
46 Цикл — for(int32 BPIdx = 1 ; BPIdx < BlueprintHierarchy.Num() ; ++BPIdx)
48   Объявляет — UBlueprint* CurrBP = BlueprintHierarchy[BPIdx];
50   Объявляет — TArray<UEdGraph*> Graphs;
51   Вызывает CurrBP->GetAllGraphs(Graphs)
53   Перебор — for(UEdGraph* Graph : Graphs)
55     Перебор — for(UEdGraphNode* Node : Graph->Nodes)
57       Объявляет — UAnimGraphNode_Base* AnimNode = Cast<UAnimGraphNode_Base>(Node);
58       Если (AnimNode && (AnimNode->GetAnimationAsset() || AnimNode->GetAnimationAssetClass()))
60         Объявляет — FAnimParentNodeAssetOverride& Override = AddOverridableNode(AnimNode);
63         Объявляет — FAnimParentNodeAssetOverride* SavedOverride = AnimBlueprint->GetAssetOverrideForNode(Override.ParentNodeGuid);
65         Если (SavedOverride)
67           Записывает в Override.NewAsset значение SavedOverride->NewAsset
```

<a id="sym-1116351"></a>

## UEditorParentPlayerListObj::ApplyOverrideToBlueprint

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 75 · function

```
void UEditorParentPlayerListObj::ApplyOverrideToBlueprint(FAnimParentNodeAssetOverride & Override)
```

AST · строки 75–117

```
77 Объявляет — FAnimParentNodeAssetOverride* ExistingOverride = AnimBlueprint->ParentAssetOverrides.FindByPredicate([Override](const FAnimParentNodeAssetOverride& Other) { return Other.ParentNodeGuid == Override.ParentNodeGuid; });
82 Объявляет — UAnimBlueprintGeneratedClass* GenClass = AnimBlueprint->GetAnimBlueprintGeneratedClass();
84 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AnimOverrideEditorObj", "ApplyToBlueprintTransaction", "Apply an override to a blueprint."));
85 Вызывает AnimBlueprint->Modify()
87 Если (ExistingOverride)
89   Объявляет — UAnimGraphNode_Base* ExistingNode = GetVisualNodeFromGuid(ExistingOverride->ParentNodeGuid);
90   Вызывает check(ExistingNode)
92   Объявляет — FAnimParentNodeAssetOverride* ParentOverride = AnimBlueprint->GetAssetOverrideForNode(Override.ParentNodeGuid, true);
94   Если ((ParentOverride && Override.NewAsset == ParentOverride->NewAsset) || Override.NewAsset == ExistingNode->GetAnimationAsset())
97     Объявляет — FAnimParentNodeAssetOverride OverrideToRemove = *ExistingOverride;
98     Вызывает AnimBlueprint->ParentAssetOverrides.Remove(OverrideToRemove)
100   Иначе
103     Записывает в ExistingOverride->NewAsset значение Override.NewAsset
106 Иначе
108   Объявляет — UAnimGraphNode_Base* GraphNode = GetVisualNodeFromGuid(Override.ParentNodeGuid);
109   Записывает в Override.ParentNodeGuid значение GraphNode->NodeGuid
111   Вызывает AnimBlueprint->ParentAssetOverrides.Add(Override)
114 Вызывает AnimBlueprint->NotifyOverrideChange(Override)
115 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(AnimBlueprint)
```

<a id="sym-1116352"></a>

## UEditorParentPlayerListObj::ApplyOverrideToBlueprint::__anoned0bc1790202

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 78 · function

```
UEditorParentPlayerListObj::ApplyOverrideToBlueprint::__anoned0bc1790202(const FAnimParentNodeAssetOverride& Other)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [Override]
79 Возвращает Other.ParentNodeGuid == Override.ParentNodeGuid
```

<a id="sym-1116353"></a>

## UEditorParentPlayerListObj::GetVisualNodeFromGuid

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 119 · function

```
UAnimGraphNode_Base * UEditorParentPlayerListObj::GetVisualNodeFromGuid(FGuid InGuid) const
```

AST · строки 119–127

```
121 Объявляет — UAnimGraphNode_Base* const* Result = GuidToVisualNodeMap.Find(InGuid);
122 Если (Result)
124   Возвращает *Result
126 Возвращает NULL
```

<a id="sym-1116354"></a>

## UEditorParentPlayerListObj::GetBlueprint

Source/Editor/UnrealEd/Private/Animation/EditorParentPlayerListObj.cpp, строка 129 · function

```
const UAnimBlueprint * UEditorParentPlayerListObj::GetBlueprint() const
```

AST · строки 129–132

```
131 Возвращает AnimBlueprint
```

<a id="sym-1116355"></a>

## UEditorSkeletonNotifyObj::UEditorSkeletonNotifyObj

Source/Editor/UnrealEd/Private/Animation/EditorSkeletonNotifyObj.cpp, строка 7 · function

```
UEditorSkeletonNotifyObj::UEditorSkeletonNotifyObj(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1116356"></a>

## SCreateAnimationAssetDlg::Construct

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 63 · function

```
void SCreateAnimationAssetDlg::Construct(const FArguments & InArgs)
```

AST · строки 63–184

```
65 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
66 Записывает в AssetName значение FText::FromString(FPackageName::GetLongPackageAssetName(InArgs._DefaultAssetPath.ToString()))
68 Объявляет — const bool bPrioritizeLastPathUsed = InArgs._PrioritizeLastPathUsed;
70 Если (AssetPath.IsEmpty() || (bPrioritizeLastPathUsed && !LastUsedAssetPath.IsEmpty()))
72   Записывает в AssetPath значение LastUsedAssetPath
75   Если (AssetPath.IsEmpty())
77     Записывает в AssetPath значение FText::FromString(TEXT("/Game"))
80 Иначе
82   Записывает в LastUsedAssetPath значение AssetPath
85 Объявляет — FPathPickerConfig PathPickerConfig;
86 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
87 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SCreateAnimationAssetDlg::OnPathChange)
88 Записывает в PathPickerConfig.bAddDefaultPath значение true
90 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
92 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SCreateAnimationAssetDlg_Title", "Create a New Animation Asset")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path to create animation")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] + SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AnimationName", "Animation Name")) ] + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(AssetName) .OnTextCommitted(this, &SCreateAnimationAssetDlg::OnNameChange) .MinDesiredWidth(250) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SCreateAnimationAssetDlg::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SCreateAnimationAssetDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1116357"></a>

## SCreateAnimationAssetDlg::OnNameChange

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 186 · function

```
void SCreateAnimationAssetDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

Выполняет присваивание AssetName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в AssetName значение NewName
```

<a id="sym-1116358"></a>

## SCreateAnimationAssetDlg::OnPathChange

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 191 · function

```
void SCreateAnimationAssetDlg::OnPathChange(const FString & NewPath)
```

AST · строки 191–195

```
193 Записывает в AssetPath значение FText::FromString(NewPath)
194 Записывает в LastUsedAssetPath значение AssetPath
```

<a id="sym-1116359"></a>

## SCreateAnimationAssetDlg::OnButtonClick

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 197 · function

```
FReply SCreateAnimationAssetDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 197–213

```
199 Записывает в UserResponse значение ButtonID
201 Если (ButtonID != EAppReturnType::Cancel)
203   Если (!ValidatePackage())
206     Возвращает FReply::Handled()
210 Вызывает RequestDestroyWindow()
212 Возвращает FReply::Handled()
```

<a id="sym-1116360"></a>

## SCreateAnimationAssetDlg::ValidatePackage

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 216 · function

```
bool SCreateAnimationAssetDlg::ValidatePackage()
```

AST · строки 216–229

```
218 Объявляет — FText Reason;
219 Объявляет — FString FullPath = GetFullAssetPath();
221 Если (!FPackageName::IsValidLongPackageName(FullPath, false, &Reason) || !FName(*AssetName.ToString()).IsValidObjectName(Reason))
224   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason)
225   Возвращает false
228 Возвращает true
```

<a id="sym-1116361"></a>

## SCreateAnimationAssetDlg::ShowModal

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 231 · function

```
EAppReturnType::Type SCreateAnimationAssetDlg::ShowModal()
```

AST · строки 231–235

```
233 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
234 Возвращает UserResponse
```

<a id="sym-1116362"></a>

## SCreateAnimationAssetDlg::GetAssetPath

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 237 · function

```
FString SCreateAnimationAssetDlg::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает AssetPath.ToString()
```

<a id="sym-1116363"></a>

## SCreateAnimationAssetDlg::GetAssetName

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 242 · function

```
FString SCreateAnimationAssetDlg::GetAssetName()
```

Возвращает результат AssetName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает AssetName.ToString()
```

<a id="sym-1116364"></a>

## SCreateAnimationAssetDlg::GetFullAssetPath

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 247 · function

```
FString SCreateAnimationAssetDlg::GetFullAssetPath()
```

AST · строки 247–250

```
249 Возвращает AssetPath.ToString() + "/" + AssetName.ToString()
```

<a id="sym-1116365"></a>

## SAnimationCompressionSelectionDialog::SAnimationCompressionSelectionDialog

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 261 · function

```
SAnimationCompressionSelectionDialog::SAnimationCompressionSelectionDialog()
```

AST · строки 261–263

```
262 Инициализирует — : bValidAssetChosen(false)
263 Пустое тело функции.
```

<a id="sym-1116366"></a>

## SAnimationCompressionSelectionDialog::~SAnimationCompressionSelectionDialog

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 265 · function

```
SAnimationCompressionSelectionDialog::~SAnimationCompressionSelectionDialog()
```

AST · строки 265–266

```
266 Пустое тело функции.
```

<a id="sym-1116367"></a>

## SAnimationCompressionSelectionDialog::SetOnAssetSelected

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 268 · function

```
void SAnimationCompressionSelectionDialog::SetOnAssetSelected(const FOnAssetSelected & InHandler)
```

Выполняет присваивание OnAssetSelectedHandler из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–271

```
270 Записывает в OnAssetSelectedHandler значение InHandler
```

<a id="sym-1116368"></a>

## SAnimationCompressionSelectionDialog::DoSelectAsset

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 273 · function

```
void SAnimationCompressionSelectionDialog::DoSelectAsset(const FAssetData & SelectedAsset)
```

AST · строки 273–279

```
275 Записывает в bValidAssetChosen значение true
276 Вызывает OnAssetSelectedHandler.ExecuteIfBound(SelectedAsset)
278 Вызывает CloseDialog()
```

<a id="sym-1116369"></a>

## SAnimationCompressionSelectionDialog::OnConfirmClicked

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 281 · function

```
FReply SAnimationCompressionSelectionDialog::OnConfirmClicked()
```

AST · строки 281–290

```
283 Объявляет — TArray<FAssetData> SelectedAssets = GetCurrentSelectionDelegate.Execute();
284 Если (SelectedAssets.Num() > 0)
286   Вызывает DoSelectAsset(SelectedAssets[0])
289 Возвращает FReply::Handled()
```

<a id="sym-1116370"></a>

## SAnimationCompressionSelectionDialog::OnCancelClicked

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 292 · function

```
FReply SAnimationCompressionSelectionDialog::OnCancelClicked()
```

AST · строки 292–297

```
294 Вызывает CloseDialog()
296 Возвращает FReply::Handled()
```

<a id="sym-1116371"></a>

## SAnimationCompressionSelectionDialog::CloseDialog

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 299 · function

```
void SAnimationCompressionSelectionDialog::CloseDialog()
```

AST · строки 299–307

```
301 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
303 Если (ContainingWindow.IsValid())
305   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-1116372"></a>

## SAnimationCompressionSelectionDialog::OnAssetSelected

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 309 · function

```
void SAnimationCompressionSelectionDialog::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 309–312

```
311 Записывает в CurrentlySelectedAssets значение GetCurrentSelectionDelegate.Execute()
```

<a id="sym-1116373"></a>

## SAnimationCompressionSelectionDialog::OnAssetsActivated

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 314 · function

```
void SAnimationCompressionSelectionDialog::OnAssetsActivated(const TArray<FAssetData> & SelectedAssets,EAssetTypeActivationMethod::Type ActivationType)
```

AST · строки 314–321

```
316 Объявляет — const bool bCorrectActivationMethod = ActivationType == EAssetTypeActivationMethod::DoubleClicked || ActivationType == EAssetTypeActivationMethod::Opened;
317 Если (SelectedAssets.Num() > 0 && bCorrectActivationMethod)
319   Вызывает DoSelectAsset(SelectedAssets[0])
```

<a id="sym-1116374"></a>

## SAnimationCompressionSelectionDialog::IsConfirmButtonEnabled

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 323 · function

```
bool SAnimationCompressionSelectionDialog::IsConfirmButtonEnabled() const
```

AST · строки 323–326

```
325 Возвращает CurrentlySelectedAssets.Num() > 0
```

<a id="sym-1116375"></a>

## SAnimationCompressionSelectionDialog::Construct

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 328 · function

```
void SAnimationCompressionSelectionDialog::Construct(const FArguments & InArgs,const FAnimationCompressionSelectionDialogConfig & InConfig)
```

AST · строки 328–413

```
330 Объявляет — FAssetPickerConfig AssetPickerConfig;
331 Вызывает AssetPickerConfig.Filter.ClassPaths.Push(UAnimBoneCompressionSettings::StaticClass()->GetClassPathName())
332 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
333 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
334 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAnimationCompressionSelectionDialog::OnAssetSelected)
335 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SAnimationCompressionSelectionDialog::OnAssetsActivated)
336 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
337 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("AnimationCompressionSelectionDialog")
338 Записывает в AssetPickerConfig.bCanShowFolders значение false
339 Записывает в AssetPickerConfig.bCanShowDevelopersFolder значение true
340 Записывает в AssetPickerConfig.bAllowNullSelection значение false
341 Записывает в AssetPickerConfig.bAllowDragging значение false
342 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
343 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
344 Записывает в AssetPickerConfig.InitialAssetSelection значение InConfig.DefaultSelectedAsset != nullptr ? InConfig.DefaultSelectedAsset : FAnimationUtils::GetDefaultAnimationBoneCompressionSettings()
345 Записывает в AssetPickerConfig.bForceShowEngineContent значение true
347 Если (AssetPickerConfig.InitialAssetSelection.IsValid())
349   Вызывает CurrentlySelectedAssets.Add(AssetPickerConfig.InitialAssetSelection)
352 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
353 Записывает в AssetPicker значение ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
356 Объявляет — TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
359 Операция — MainVerticalBox->AddSlot() .FillHeight(1) .Padding(0, 0, 0, 4) [ SNew(SSplitter) + SSplitter::Slot() .Value(0.75f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ AssetPicker.ToSharedRef() ] ] ]
377 Объявляет — TSharedRef<SHorizontalBox> ButtonsAndNameBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(4, 3) [ SNew(SButton) .Text(LOCTEXT("AnimationCompressionSelectionDialogSelectButton", "Select")) .ContentPadding(FMargin(8, 2, 8, 2)) .IsEnabled(this, &SAnimationCompressionSelectionDialog::IsConfirmButtonEnabled) .OnClicked(this, &SAnimationCompressionSelectionDialog::OnConfirmClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4, 3) [ SNew(SButton) .ContentPadding(FMargin(8, 2, 8, 2)) .Text(LOCTEXT("AnimationCompressionSelectionDialogCancelButton", "Cancel")) .OnClicked(this, &SAnimationCompressionSelectionDialog::OnCancelClicked) ];
401 Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0) [ ButtonsAndNameBox ]
409 Операция — ChildSlot [ MainVerticalBox ]
```

<a id="sym-1116376"></a>

## AnimationEditorUtils::CreateModalAnimationCompressionSelectionDialog

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 426 · function

```
FAssetData AnimationEditorUtils::CreateModalAnimationCompressionSelectionDialog(const FAnimationCompressionSelectionDialogConfig & InConfig)
```

AST · строки 426–463

```
428 Операция — struct FModalResult { void OnAssetSelected(const FAssetData& SelectedAsset) { SavedResult = SelectedAsset; } FAssetData SavedResult; }
438 Объявляет — FModalResult ModalWindowResult;
439 Объявляет — auto OnAssetSelectedDelegate = SAnimationCompressionSelectionDialog::FOnAssetSelected::CreateRaw(&ModalWindowResult, &FModalResult::OnAssetSelected);
441 Объявляет — TSharedRef<SAnimationCompressionSelectionDialog> Dialog = SNew(SAnimationCompressionSelectionDialog, InConfig);
442 Вызывает Dialog->SetOnAssetSelected(OnAssetSelectedDelegate)
444 Объявляет — const FVector2D DefaultWindowSize(400.0f, 500.0f);
445 Объявляет — const FVector2D WindowSize = InConfig.WindowSizeOverride.IsZero() ? DefaultWindowSize : InConfig.WindowSizeOverride;
446 Объявляет — const FText WindowTitle = InConfig.DialogTitleOverride.IsEmpty() ? LOCTEXT("GenericAnimationCompressionSelectionDialogWindowHeader", "Select compression settings") : InConfig.DialogTitleOverride;
448 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(WindowTitle) .ClientSize(WindowSize);
453 Вызывает DialogWindow->SetContent(Dialog)
455 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
456 Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
457 Если (MainFrameParentWindow.IsValid())
459   Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, MainFrameParentWindow.ToSharedRef())
462 Возвращает ModalWindowResult.SavedResult
```

<a id="sym-1116377"></a>

## AnimationEditorUtils::CreateModalAnimationCompressionSelectionDialog::FModalResult::OnAssetSelected

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 430 · function

```
void AnimationEditorUtils::CreateModalAnimationCompressionSelectionDialog::FModalResult::OnAssetSelected(const FAssetData & SelectedAsset)
```

Выполняет присваивание SavedResult из SelectedAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в SavedResult значение SelectedAsset
```

<a id="sym-1116378"></a>

## AnimationEditorUtils::CreateUniqueAssetName

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 466 · function

```
void AnimationEditorUtils::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName)
```

AST · строки 466–470

```
468 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
469 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(InBasePackageName, InSuffix, OutPackageName, OutAssetName)
```

<a id="sym-1116379"></a>

## AnimationEditorUtils::CreateAnimationAssets

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 472 · function

```
void AnimationEditorUtils::CreateAnimationAssets(const TArray<TSoftObjectPtr<UObject>> & SkeletonsOrSkeletalMeshes,TSubclassOf<UAnimationAsset> AssetClass,const FString & InPrefix,FAnimAssetCreated AssetCreated,UObject * NameBaseObject,bool bDoNotShowNameDialog,bool bAllowReplaceExisting)
```

AST · строки 472–584

```
474 Объявляет — TArray<UObject*> ObjectsToSync;
475 Цикл — for (auto SkelIt = SkeletonsOrSkeletalMeshes.CreateConstIterator(); SkelIt; ++SkelIt)
477   Объявляет — UObject* SkeletonOrSkeletalMeshObject = SkelIt->LoadSynchronous();
479   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
480   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(SkeletonOrSkeletalMeshObject);
481   Если (Skeleton == nullptr)
483     Записывает в SkeletalMesh значение Cast<USkeletalMesh>(SkeletonOrSkeletalMeshObject)
484     Если (SkeletalMesh)
486       Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
488     Иначе
490       Вызывает UE_LOGF(LogAnimation, Warning, "Invalid skeleton or skeletal mesh passed to CreateAnimationAssets. No asset will be generated.")
494   Если (Skeleton)
496     Объявляет — FString Name;
497     Объявляет — FString PackageName;
498     Объявляет — FString AssetPath = (NameBaseObject)? NameBaseObject->GetOutermost()->GetName(): Skeleton->GetOutermost()->GetName();
500     Вызывает CreateUniqueAssetName(AssetPath, InPrefix, PackageName, Name)
502     Если (bDoNotShowNameDialog == false)
505       Объявляет — TSharedRef<SCreateAnimationAssetDlg> NewAnimDlg = SNew(SCreateAnimationAssetDlg) .DefaultAssetPath(FText::FromString(PackageName)) .PrioritizeLastPathUsed(true);
511       Если (NewAnimDlg->ShowModal() == EAppReturnType::Cancel)
513         Завершает вызов без значения
516       Записывает в PackageName значение NewAnimDlg->GetFullAssetPath()
517       Записывает в Name значение NewAnimDlg->GetAssetName()
521     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
523     Объявляет — UAnimationAsset* NewAsset = nullptr;
525     Если (bAllowReplaceExisting)
527       Объявляет — UPackage* ExistingPackage = LoadPackage(nullptr, *PackageName, LOAD_None);
528       Объявляет — UObject* ExistingObject = StaticFindObject(AssetClass.Get(), ExistingPackage, *Name);
529       Если (ExistingObject)
531         Объявляет — EAppReturnType::Type UserResponse = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(LOCTEXT("CreateAnimationAssetsAlreadyExists", "Do you want to replace the existing asset?\n\nAn asset already exists at the import location: {0}"), FText::FromString(PackageName)));
535         Если (UserResponse == EAppReturnType::Yes)
537           Записывает в NewAsset значение Cast<UAnimationAsset>(ExistingObject)
539         Иначе
541           Завершает вызов без значения
546     Если (!NewAsset)
548       Записывает в NewAsset значение Cast<UAnimationAsset>(AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), AssetClass, nullptr))
551     Если (NewAsset)
553       Вызывает NewAsset->SetSkeleton(Skeleton)
555       Если (UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(NewAsset))
557         Вызывает SequenceBase->GetController().InitializeModel()
560       Если (SkeletalMesh)
562         Вызывает NewAsset->SetPreviewMesh(SkeletalMesh)
564       Вызывает NewAsset->MarkPackageDirty()
566       Вызывает ObjectsToSync.Add(NewAsset)
571 Если (AssetCreated.IsBound())
573   Если (!AssetCreated.Execute(ObjectsToSync))
576     Перебор — for (UObject* ObjectToDelete : ObjectsToSync)
579       Вызывает FAssetRegistryModule::AssetDeleted(ObjectToDelete)
580       Вызывает ObjectToDelete->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-1116380"></a>

## AnimationEditorUtils::CreateNewAnimBlueprint

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 586 · function

```
void AnimationEditorUtils::CreateNewAnimBlueprint(TArray<TSoftObjectPtr<UObject>> SkeletonsOrSkeletalMeshes,FAnimAssetCreated AssetCreated,bool bInContentBrowser)
```

AST · строки 586–598

```
588 Объявляет — TArray<TWeakObjectPtr<UObject>> SkeletonsOrSkeletalMeshesLoaded;
589 Перебор — for (TSoftObjectPtr<UObject>& SkeletonsOrSkeletalMesh : SkeletonsOrSkeletalMeshes)
591   Если (UObject* SkeletonOrSkeletalMeshObject = SkeletonsOrSkeletalMesh.LoadSynchronous())
593     Вызывает SkeletonsOrSkeletalMeshesLoaded.Add(SkeletonOrSkeletalMeshObject)
597 Вызывает CreateNewAnimBlueprint(SkeletonsOrSkeletalMeshesLoaded, AssetCreated, bInContentBrowser)
```

<a id="sym-1116381"></a>

## AnimationEditorUtils::CreateNewAnimBlueprint

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 600 · function

```
void AnimationEditorUtils::CreateNewAnimBlueprint(TArray<TWeakObjectPtr<UObject>> SkeletonsOrSkeletalMeshes,FAnimAssetCreated AssetCreated,bool bInContentBrowser)
```

AST · строки 600–706

```
602 Объявляет — const FString DefaultSuffix = TEXT("_AnimBlueprint");
604 Если (SkeletonsOrSkeletalMeshes.Num() == 1)
606   Объявляет — UObject* SkeletonOrSkeletalMeshObject = SkeletonsOrSkeletalMeshes[0].Get();
608   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
609   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(SkeletonOrSkeletalMeshObject);
610   Если (Skeleton == nullptr)
612     Записывает в SkeletalMesh значение CastChecked<USkeletalMesh>(SkeletonOrSkeletalMeshObject)
613     Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
616   Если (Skeleton)
619     Объявляет — FString Name;
620     Объявляет — FString PackageName;
621     Вызывает CreateUniqueAssetName(Skeleton->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
623     Объявляет — UAnimBlueprintFactory* Factory = NewObject<UAnimBlueprintFactory>();
624     Записывает в Factory->TargetSkeleton значение Skeleton
625     Записывает в Factory->PreviewSkeletalMesh значение SkeletalMesh
627     Если (bInContentBrowser)
629       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
630       Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackageName), UAnimBlueprint::StaticClass(), Factory)
632     Иначе
634       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
635       Объявляет — UAnimBlueprint* NewAsset = CastChecked<UAnimBlueprint>(AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UAnimBlueprint::StaticClass(), Factory));
637       Если (NewAsset && AssetCreated.IsBound())
639         Объявляет — TArray<UObject*> NewObjects;
640         Вызывает NewObjects.Add(NewAsset)
641         Если (!AssetCreated.Execute(NewObjects))
644           Перебор — for (UObject* ObjectToDelete : NewObjects)
646             Вызывает ObjectToDelete->ClearFlags(RF_Standalone | RF_Public)
647             Вызывает ObjectToDelete->RemoveFromRoot()
648             Вызывает ObjectToDelete->MarkAsGarbage()
650           Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
656 Иначе
658   Объявляет — TArray<UObject*> AssetsToSync;
659   Цикл — for (auto ObjIt = SkeletonsOrSkeletalMeshes.CreateConstIterator(); ObjIt; ++ObjIt)
661     Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
662     Объявляет — USkeleton* Skeleton = Cast<USkeleton>(ObjIt->Get());
663     Если (Skeleton == nullptr)
665       Записывает в SkeletalMesh значение CastChecked<USkeletalMesh>(ObjIt->Get())
666       Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
669     Если (Skeleton)
672       Объявляет — FString Name;
673       Объявляет — FString PackageName;
674       Вызывает CreateUniqueAssetName(Skeleton->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
677       Объявляет — UAnimBlueprintFactory* Factory = NewObject<UAnimBlueprintFactory>();
678       Записывает в Factory->TargetSkeleton значение Skeleton
679       Записывает в Factory->PreviewSkeletalMesh значение SkeletalMesh
681       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
682       Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UAnimBlueprint::StaticClass(), Factory);
684       Если (NewAsset)
686         Вызывает AssetsToSync.Add(NewAsset)
691   Если (AssetCreated.IsBound())
693     Если (!AssetCreated.Execute(AssetsToSync))
696       Перебор — for (UObject* ObjectToDelete : AssetsToSync)
698         Вызывает ObjectToDelete->ClearFlags(RF_Standalone | RF_Public)
699         Вызывает ObjectToDelete->RemoveFromRoot()
700         Вызывает ObjectToDelete->MarkAsGarbage()
702       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-1116382"></a>

## AnimationEditorUtils::CanCreateAssetOfType

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 708 · function

```
bool AnimationEditorUtils::CanCreateAssetOfType(const UClass * InClass)
```

AST · строки 708–712

```
710 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
711 Возвращает AssetTools.IsAssetClassSupported(InClass)
```

<a id="sym-1116383"></a>

## AnimationEditorUtils::FillCreateAssetMenu

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 714 · function

```
void AnimationEditorUtils::FillCreateAssetMenu(FMenuBuilder & MenuBuilder,const TArray<TSoftObjectPtr<UObject>> & SkeletonsOrSkeletalMeshes,FAnimAssetCreated AssetCreated,bool bInContentBrowser)
```

AST · строки 714–821

```
716 Объявляет — const bool bAllowReplaceExisting = false;
718 Вызывает MenuBuilder.BeginSection("CreateAnimAssets", LOCTEXT("CreateAnimAssetsMenuHeading", "Anim Assets"))
720 Если (CanCreateAssetOfType(UAnimBlueprint::StaticClass()))
723   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Skeleton_NewAnimBlueprint", "Anim Blueprint"), LOCTEXT("Skeleton_NewAnimBlueprintTooltip", "Creates an Anim Blueprint using the selected skeleton."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimBlueprint"), FUIAction( FExecuteAction::CreateStatic(&CreateNewAnimBlueprint, SkeletonsOrSkeletalMeshes, AssetCreated, bInContentBrowser), FCanExecuteAction() ) )
734 Если (CanCreateAssetOfType(UAnimComposite::StaticClass()))
736   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Skeleton_NewAnimComposite", "Anim Composite"), LOCTEXT("Skeleton_NewAnimCompositeTooltip", "Creates an AnimComposite using the selected skeleton."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimComposite"), FUIAction( FExecuteAction::CreateStatic(&ExecuteNewAnimAsset<UAnimCompositeFactory, UAnimComposite>, SkeletonsOrSkeletalMeshes, FString("_Composite"), AssetCreated, bInContentBrowser, bAllowReplaceExisting), FCanExecuteAction() ) )
747 Если (CanCreateAssetOfType(UAnimMontage::StaticClass()))
749   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Skeleton_NewAnimMontage", "Anim Montage"), LOCTEXT("Skeleton_NewAnimMontageTooltip", "Creates an AnimMontage using the selected skeleton."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage"), FUIAction( FExecuteAction::CreateStatic(&ExecuteNewAnimAsset<UAnimMontageFactory, UAnimMontage>, SkeletonsOrSkeletalMeshes, FString("_Montage"), AssetCreated, bInContentBrowser, bAllowReplaceExisting), FCanExecuteAction() ) )
760 Вызывает MenuBuilder.EndSection()
762 Вызывает MenuBuilder.BeginSection("CreateBlendSpace", LOCTEXT("CreateBlendSpaceMenuHeading", "Blend Spaces"))
764 Если (CanCreateAssetOfType(UBlendSpace::StaticClass()))
766   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SkeletalMesh_New2DBlendspace", "Blend Space"), LOCTEXT("SkeletalMesh_New2DBlendspaceTooltip", "Creates a Blend Space using the selected skeleton."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlendSpace"), FUIAction( FExecuteAction::CreateStatic(&ExecuteNewAnimAsset<UBlendSpaceFactoryNew, UBlendSpace>, SkeletonsOrSkeletalMeshes, FString("_BlendSpace"), AssetCreated, bInContentBrowser, bAllowReplaceExisting), FCanExecuteAction() ) )
777 Если (CanCreateAssetOfType(UBlendSpace1D::StaticClass()))
779   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SkeletalMesh_New1DBlendspace", "Blend Space 1D"), LOCTEXT("SkeletalMesh_New1DBlendspaceTooltip", "Creates a 1D Blend Space using the selected skeleton."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlendSpace1D"), FUIAction( FExecuteAction::CreateStatic(&ExecuteNewAnimAsset<UBlendSpaceFactory1D, UBlendSpace1D>, SkeletonsOrSkeletalMeshes, FString("_BlendSpace1D"), AssetCreated, bInContentBrowser, bAllowReplaceExisting), FCanExecuteAction() ) )
790 Вызывает MenuBuilder.EndSection()
792 Вызывает MenuBuilder.BeginSection("CreateAimOffset", LOCTEXT("CreateAimOffsetMenuHeading", "Aim Offsets"))
794 Если (CanCreateAssetOfType(UAimOffsetBlendSpace::StaticClass()))
796   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SkeletalMesh_New2DAimOffset", "Aim Offset"), LOCTEXT("SkeletalMesh_New2DAimOffsetTooltip", "Creates a Aim Offset blendspace using the selected skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&ExecuteNewAnimAsset<UAimOffsetBlendSpaceFactoryNew, UAimOffsetBlendSpace>, SkeletonsOrSkeletalMeshes, FString("_AimOffset2D"), AssetCreated, bInContentBrowser, bAllowReplaceExisting), FCanExecuteAction() ) )
807 Если (CanCreateAssetOfType(UAimOffsetBlendSpace1D::StaticClass()))
809   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SkeletalMesh_New1DAimOffset", "Aim Offset 1D"), LOCTEXT("SkeletalMesh_New1DAimOffsetTooltip", "Creates a 1D Aim Offset blendspace using the selected skeleton."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&ExecuteNewAnimAsset<UAimOffsetBlendSpaceFactory1D, UAimOffsetBlendSpace1D>, SkeletonsOrSkeletalMeshes, FString("_AimOffset1D"), AssetCreated, bInContentBrowser, bAllowReplaceExisting), FCanExecuteAction() ) )
820 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1116384"></a>

## AnimationEditorUtils::ApplyCompressionAlgorithm

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 823 · function

```
bool AnimationEditorUtils::ApplyCompressionAlgorithm(TArray<UAnimSequence * > & AnimSequencePtrs,UAnimBoneCompressionSettings * OverrideSettings)
```

AST · строки 823–853

```
825 Объявляет — const bool bProceed = (AnimSequencePtrs.Num() > 1)? EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(NSLOCTEXT("UnrealEd", "AboutToCompressAnimations_F", "About to compress {0} animations.  Proceed?"), FText::AsNumber(AnimSequencePtrs.Num()))) : true;
827 Если (bProceed)
829   Вызывает GWarn->BeginSlowTask(LOCTEXT("AnimCompressing", "Compressing"), true)
832   Объявляет — UE::Anim::Compression::FAnimationCompressionMemorySummaryScope Scope;
833   Перебор — for (UAnimSequence* AnimSeq : AnimSequencePtrs)
835     Если (OverrideSettings != nullptr)
837       Записывает в AnimSeq->BoneCompressionSettings значение OverrideSettings
841     Записывает в AnimSeq->CompressCommandletVersion значение 0
842     Вызывает AnimSeq->ClearAllCachedCookedPlatformData()
843     Вызывает AnimSeq->CacheDerivedDataForCurrentPlatform()
847   Вызывает GWarn->EndSlowTask()
849   Возвращает true
852 Возвращает false
```

<a id="sym-1116385"></a>

## AnimationEditorUtils::IsAnimGraph

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 855 · function

```
bool AnimationEditorUtils::IsAnimGraph(UEdGraph * Graph)
```

AST · строки 855–858

```
857 Возвращает Cast<UAnimationGraph>(Graph) != nullptr
```

<a id="sym-1116386"></a>

## AnimationEditorUtils::RegenerateSubGraphArrays

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 860 · function

```
void AnimationEditorUtils::RegenerateSubGraphArrays(UAnimBlueprint * Blueprint)
```

AST · строки 860–870

```
863 Если (Blueprint->FunctionGraphs.Num() > 0)
865   Если (UAnimationGraph* AnimGraph = Cast<UAnimationGraph>(Blueprint->FunctionGraphs[0]))
867     Вызывает RegenerateGraphSubGraphs(Blueprint, AnimGraph)
```

<a id="sym-1116387"></a>

## AnimationEditorUtils::RegenerateGraphSubGraphs

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 872 · function

```
void AnimationEditorUtils::RegenerateGraphSubGraphs(UAnimBlueprint * OwningBlueprint,UEdGraph * GraphToFix)
```

AST · строки 872–887

```
874 Объявляет — TArray<UEdGraph*> ChildGraphs;
875 Вызывает FindChildGraphsFromNodes(GraphToFix, ChildGraphs)
877 Перебор — for(UEdGraph* Child : ChildGraphs)
879   Вызывает RegenerateGraphSubGraphs(OwningBlueprint, Child)
882 Если (ChildGraphs != GraphToFix->SubGraphs)
884   Вызывает UE_LOGF(LogAnimation, Log, "Fixed missing or duplicated graph entries in SubGraph array for graph %ls in AnimBP %ls", *GraphToFix->GetName(), *OwningBlueprint->GetName())
885   Записывает в GraphToFix->SubGraphs значение ChildGraphs
```

<a id="sym-1116388"></a>

## AnimationEditorUtils::RemoveDuplicateSubGraphs

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 889 · function

```
void AnimationEditorUtils::RemoveDuplicateSubGraphs(UEdGraph * GraphToClean)
```

AST · строки 889–902

```
891 Объявляет — TArray<UEdGraph*> NewSubGraphArray;
893 Перебор — for(UEdGraph* SubGraph : GraphToClean->SubGraphs)
895   Вызывает NewSubGraphArray.AddUnique(SubGraph)
898 Если (NewSubGraphArray.Num() != GraphToClean->SubGraphs.Num())
900   Записывает в GraphToClean->SubGraphs значение NewSubGraphArray
```

<a id="sym-1116389"></a>

## AnimationEditorUtils::FindChildGraphsFromNodes

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 904 · function

```
void AnimationEditorUtils::FindChildGraphsFromNodes(UEdGraph * GraphToSearch,TArray<UEdGraph * > & ChildGraphs)
```

AST · строки 904–935

```
906 Перебор — for(UEdGraphNode* CurrentNode : GraphToSearch->Nodes)
908   Если (UAnimGraphNode_StateMachineBase* StateMachine = Cast<UAnimGraphNode_StateMachineBase>(CurrentNode))
910     Вызывает ChildGraphs.AddUnique(StateMachine->EditorStateMachineGraph)
912   Иначе
912     Если (UAnimStateNodeBase* StateNode = Cast<UAnimStateNodeBase>(CurrentNode))
914       Объявляет — UEdGraph* BoundGraph = StateNode->GetBoundGraph();
915       Если (BoundGraph == nullptr)
917         Переходит к следующей итерации — continue;
920       Вызывает ChildGraphs.AddUnique(BoundGraph)
922       Если (UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(StateNode))
924         Если (TransitionNode->CustomTransitionGraph)
926           Вызывает ChildGraphs.AddUnique(TransitionNode->CustomTransitionGraph)
930     Иначе
930       Если (UK2Node_Composite* CompositeNode = Cast<UK2Node_Composite>(CurrentNode))
932         Вызывает ChildGraphs.AddUnique(CompositeNode->BoundGraph)
```

<a id="sym-1116390"></a>

## AnimationEditorUtils::SetPoseWatch

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 939 · function

```
void AnimationEditorUtils::SetPoseWatch(UPoseWatch * PoseWatch,UAnimBlueprint * AnimBlueprintIfKnown)
```

AST · строки 939–965

```
941 Ветка препроцессора — #if WITH_EDITORONLY_DATA
942   Если (UAnimGraphNode_Base* TargetNode = Cast<UAnimGraphNode_Base>(PoseWatch->Node))
944     Объявляет — UAnimBlueprint* AnimBlueprint = AnimBlueprintIfKnown ? AnimBlueprintIfKnown : Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(TargetNode));
945     Если ((AnimBlueprint != nullptr) && (AnimBlueprint->GeneratedClass != nullptr))
947       Если (UAnimBlueprintGeneratedClass* AnimBPGenClass = Cast<UAnimBlueprintGeneratedClass>(*AnimBlueprint->GeneratedClass))
950         Объявляет — const int32 LinkID = AnimBPGenClass->GetLinkIDForNode<FAnimNode_Base>(TargetNode);
952         Перебор — for (const TObjectPtr<UPoseWatchElement>& PoseWatchElement : PoseWatch->GetElements())
954           Если (UPoseWatchPoseElement* PoseWatchPoseElement = Cast<UPoseWatchPoseElement>(PoseWatchElement.Get()))
956             Вызывает AnimBPGenClass->GetAnimBlueprintDebugData().AddPoseWatch(LinkID, PoseWatchPoseElement)
960         Вызывает OnPoseWatchesChangedDelegate.Broadcast(AnimBlueprint, TargetNode)
```

<a id="sym-1116391"></a>

## AnimationEditorUtils::RemovePoseWatchesFromGraph

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 967 · function

```
void AnimationEditorUtils::RemovePoseWatchesFromGraph(UAnimBlueprint * AnimBlueprint,class UEdGraph * Graph)
```

AST · строки 967–975

```
969 Ветка препроцессора — #if WITH_EDITORONLY_DATA
970   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
972     Вызывает RemovePoseWatchFromNode(Node, AnimBlueprint)
```

<a id="sym-1116392"></a>

## AnimationEditorUtils::FindPoseWatchForNode

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 977 · function

```
UPoseWatch * AnimationEditorUtils::FindPoseWatchForNode(const UEdGraphNode * Node,UAnimBlueprint * AnimBlueprintIfKnown)
```

AST · строки 977–1004

```
979 Ветка препроцессора — #if WITH_EDITORONLY_DATA
980   Объявляет — UAnimBlueprint* AnimBlueprint = AnimBlueprintIfKnown ? AnimBlueprintIfKnown : Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(Node));
982   Если (AnimBlueprint)
985     Цикл — for (int32 Index = AnimBlueprint->PoseWatches.Num() - 1; Index >= 0; --Index)
987       Объявляет — UPoseWatch* PoseWatch = AnimBlueprint->PoseWatches[Index];
988       Если (PoseWatch == nullptr || PoseWatch->Node == nullptr)
990         Вызывает AnimBlueprint->PoseWatches.RemoveAtSwap(Index)
991         Переходит к следующей итерации — continue;
995       Если (PoseWatch->Node == Node)
997         Возвращает PoseWatch
1002   Возвращает nullptr
```

<a id="sym-1116393"></a>

## AnimationEditorUtils::MakePoseWatchForNode

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 1006 · function

```
UPoseWatch * AnimationEditorUtils::MakePoseWatchForNode(UAnimBlueprint * AnimBlueprint,UEdGraphNode * Node)
```

AST · строки 1006–1020

```
1008 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1009   Вызывает check(CastChecked<UAnimGraphNode_Base>(Node)->IsPoseWatchable())
1010   Объявляет — UPoseWatch* NewPoseWatch = NewObject<UPoseWatch>(AnimBlueprint);
1011   Записывает в NewPoseWatch->Node значение Node
1012   Вызывает NewPoseWatch->SetUniqueDefaultLabel()
1013   Вызывает NewPoseWatch->AddElement<UPoseWatchPoseElement>(LOCTEXT("PoseWatchElementLabel_PoseWatch", "Pose Watch"), TEXT("AnimGraph.PoseWatch.Icon"))
1014   Вызывает AnimBlueprint->PoseWatches.Add(NewPoseWatch)
1015   Вызывает SetPoseWatch(NewPoseWatch, AnimBlueprint)
1016   Возвращает NewPoseWatch
1017   Ветка препроцессора — #else
1018     Возвращает nullptr
```

<a id="sym-1116394"></a>

## AnimationEditorUtils::RemovePoseWatch

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 1022 · function

```
void AnimationEditorUtils::RemovePoseWatch(UPoseWatch * PoseWatch,UAnimBlueprint * AnimBlueprintIfKnown)
```

AST · строки 1022–1040

```
1024 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1025   Если (UAnimGraphNode_Base* TargetNode = Cast<UAnimGraphNode_Base>(PoseWatch->Node))
1027     Объявляет — UAnimBlueprint* AnimBlueprint = AnimBlueprintIfKnown ? AnimBlueprintIfKnown : Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(TargetNode));
1028     Если (AnimBlueprint)
1030       Вызывает AnimBlueprint->PoseWatches.Remove(PoseWatch)
1031       Если (UAnimBlueprintGeneratedClass* AnimBPGenClass = AnimBlueprint->GetAnimBlueprintGeneratedClass())
1033         Объявляет — int32 LinkID = AnimBPGenClass->GetLinkIDForNode<FAnimNode_Base>(Cast<UAnimGraphNode_Base>(PoseWatch->Node));
1034         Вызывает AnimBPGenClass->GetAnimBlueprintDebugData().RemovePoseWatch(LinkID)
1035         Вызывает OnPoseWatchesChangedDelegate.Broadcast(AnimBlueprint, TargetNode)
```

<a id="sym-1116395"></a>

## AnimationEditorUtils::RemovePoseWatchFromNode

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 1042 · function

```
void AnimationEditorUtils::RemovePoseWatchFromNode(UEdGraphNode * Node,UAnimBlueprint * AnimBlueprint)
```

AST · строки 1042–1065

```
1044 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1045   Если (AnimBlueprint)
1047     Перебор — for (UPoseWatch* SomePoseWatch : AnimBlueprint->PoseWatches)
1049       Если (SomePoseWatch->Node == Node)
1051         Если (UAnimBlueprintGeneratedClass* AnimBPGenClass = AnimBlueprint->GetAnimBlueprintGeneratedClass())
1053           Объявляет — int32 LinkID = AnimBPGenClass->GetLinkIDForNode<FAnimNode_Base>(Cast<UAnimGraphNode_Base>(SomePoseWatch->Node));
1054           Вызывает AnimBPGenClass->GetAnimBlueprintDebugData().RemovePoseWatch(LinkID)
1056           Вызывает OnPoseWatchesChangedDelegate.Broadcast(AnimBlueprint, Node)
1059         Вызывает SomePoseWatch->OnRemoved()
1060         Завершает вызов без значения
```

<a id="sym-1116396"></a>

## AnimationEditorUtils::OnPoseWatchesChanged

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 1067 · function

```
FOnPoseWatchesChanged & AnimationEditorUtils::OnPoseWatchesChanged()
```

Границы Ctags · строки 1067–1070

```
1069 Возвращает OnPoseWatchesChangedDelegate
```

<a id="sym-1116397"></a>

## AnimationEditorUtils::GetPoseWatchNodeLinkID

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 1072 · function

```
int32 AnimationEditorUtils::GetPoseWatchNodeLinkID(UPoseWatch * PoseWatch,UAnimBlueprintGeneratedClass * & OutAnimBPGenClass)
```

AST · строки 1072–1091

```
1074 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1075   Если (UAnimGraphNode_Base* TargetNode = Cast<UAnimGraphNode_Base>(PoseWatch->Node))
1077     Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(TargetNode));
1079     Если ((AnimBlueprint != nullptr) && (AnimBlueprint->GeneratedClass != nullptr))
1081       Если (UAnimBlueprintGeneratedClass* AnimBPGenClass = Cast<UAnimBlueprintGeneratedClass>(*AnimBlueprint->GeneratedClass))
1084         Записывает в OutAnimBPGenClass значение AnimBPGenClass
1085         Возвращает AnimBPGenClass->GetLinkIDForNode<FAnimNode_Base>(TargetNode)
1090 Возвращает INDEX_NONE
```

<a id="sym-1116398"></a>

## AnimationEditorUtils::SetupDebugLinkedAnimInstances

Source/Editor/UnrealEd/Private/AnimationEditorUtils.cpp, строка 1093 · function

```
void AnimationEditorUtils::SetupDebugLinkedAnimInstances(UAnimBlueprint * InAnimBlueprint,UObject * InRootObjectBeingDebugged)
```

AST · строки 1093–1133

```
1095 Вызывает check(IsInGameThread())
1097 Объявляет — static bool bSettingDebugInstances = false;
1099 Если (!bSettingDebugInstances)
1101   Объявляет — TGuardValue<bool> GuardValue(bSettingDebugInstances, true);
1102   Если (InRootObjectBeingDebugged)
1104     Если (const USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InRootObjectBeingDebugged->GetOuter()))
1107       Объявляет — const TArray<UAnimInstance*> LinkedInstances = Component->GetLinkedAnimInstances();
1108       Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
1110         Если (UAnimBlueprint* LinkedAnimBlueprint = Cast<UAnimBlueprint>(LinkedInstance->GetClass()->ClassGeneratedBy))
1112           Вызывает LinkedAnimBlueprint->SetObjectBeingDebugged(LinkedInstance)
1117   Иначе
1117     Если (UObject* OldDebuggedObject = InAnimBlueprint->GetObjectBeingDebugged())
1119       Если (const USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(OldDebuggedObject->GetOuter()))
1122         Объявляет — const TArray<UAnimInstance*> LinkedInstances = Component->GetLinkedAnimInstances();
1123         Перебор — for(UAnimInstance* LinkedInstance : LinkedInstances)
1125           Если (UAnimBlueprint* LinkedAnimBlueprint = Cast<UAnimBlueprint>(LinkedInstance->GetClass()->ClassGeneratedBy))
1127             Вызывает LinkedAnimBlueprint->SetObjectBeingDebugged(nullptr)
```

<a id="sym-1116399"></a>

## ApexClothingUtils::ReregisterSkelMeshComponents

Source/Editor/UnrealEd/Private/ApexClothingUtils.cpp, строка 20 · function

```
void ApexClothingUtils::ReregisterSkelMeshComponents(USkeletalMesh * SkelMesh)
```

AST · строки 20–32

```
22 Цикл — for( TObjectIterator<USkeletalMeshComponent> It; It; ++It )
24   Объявляет — USkeletalMeshComponent* MeshComponent = *It;
25   Если ( MeshComponent && !MeshComponent->IsTemplate() && MeshComponent->GetSkeletalMeshAsset() == SkelMesh )
29     Вызывает MeshComponent->ReregisterComponent()
```

<a id="sym-1116400"></a>

## ApexClothingUtils::RefreshSkelMeshComponents

Source/Editor/UnrealEd/Private/ApexClothingUtils.cpp, строка 34 · function

```
void ApexClothingUtils::RefreshSkelMeshComponents(USkeletalMesh * SkelMesh)
```

AST · строки 34–46

```
36 Цикл — for( TObjectIterator<USkeletalMeshComponent> It; It; ++It )
38   Объявляет — USkeletalMeshComponent* MeshComponent = *It;
39   Если ( MeshComponent && !MeshComponent->IsTemplate() && MeshComponent->GetSkeletalMeshAsset() == SkelMesh )
43     Вызывает MeshComponent->RecreateRenderState_Concurrent()
```

<a id="sym-1116401"></a>

## ApexClothingUtils::RestoreAllClothingSections

Source/Editor/UnrealEd/Private/ApexClothingUtils.cpp, строка 48 · function

```
void ApexClothingUtils::RestoreAllClothingSections(USkeletalMesh * SkelMesh,uint32 LODIndex,uint32 AssetIndex)
```

AST · строки 48–71

```
50 Если (FSkeletalMeshModel* Resource = SkelMesh->GetImportedModel())
52   Перебор — for(FSkeletalMeshLODModel& LodModel : Resource->LODModels)
54     Перебор — for(FSkelMeshSection& Section : LodModel.Sections)
56       Если (Section.HasClothingData())
58         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothingAssetUtils::ClearSectionClothingData(Section);
60         Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1116402"></a>

## ApexClothingUtils::RemoveAssetFromSkeletalMesh

Source/Editor/UnrealEd/Private/ApexClothingUtils.cpp, строка 73 · function

```
void ApexClothingUtils::RemoveAssetFromSkeletalMesh(USkeletalMesh * SkelMesh,uint32 AssetIndex,bool bReleaseAsset,bool bRecreateSkelMeshComponent)
```

AST · строки 73–94

```
75 Объявляет — FSkeletalMeshModel* ImportedResource= SkelMesh->GetImportedModel();
76 Объявляет — int32 NumLODs = ImportedResource->LODModels.Num();
78 Цикл — for(int32 LODIdx=0; LODIdx < NumLODs; LODIdx++)
80   Вызывает RestoreAllClothingSections(SkelMesh, LODIdx, AssetIndex)
83 Вызывает SkelMesh->GetClothingAssets_DEPRECATED().RemoveAt(AssetIndex)
85 Вызывает SkelMesh->PostEditChange()
87 Вызывает ReregisterSkelMeshComponents(SkelMesh)
89 Если (bRecreateSkelMeshComponent)
92   Вызывает RefreshSkelMeshComponents(SkelMesh)
```

<a id="sym-1116403"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogApplicationMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1116404"></a>

## FApplicationMode::FApplicationMode

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 16 · function

```
FApplicationMode::FApplicationMode(FName InModeName)
```

AST · строки 16–21

```
16 Инициализирует — : ModeName(InModeName), ToolbarExtender(MakeShareable(new FExtender)), WorkspaceMenuCategory(FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_AssetEditor", "Asset Editor")))
20 Пустое тело функции.
```

<a id="sym-1116405"></a>

## FApplicationMode::FApplicationMode

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 23 · function

```
FApplicationMode::FApplicationMode(FName InModeName,FText (* GetLocalizedMode)(const FName))
```

AST · строки 23–28

```
23 Инициализирует — : ModeName(InModeName), ToolbarExtender(MakeShareable(new FExtender)), WorkspaceMenuCategory(FWorkspaceItem::NewGroup(FText::Format(LOCTEXT("WorkspaceMenu_ApplicationMode", "{0} Editor"), GetLocalizedMode(InModeName))))
27 Пустое тело функции.
```

<a id="sym-1116406"></a>

## FApplicationMode::DeactivateMode

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 30 · function

```
void FApplicationMode::DeactivateMode()
```

AST · строки 30–48

```
33 Объявляет — TSharedPtr<FWorkflowCentricApplication> Host = GetHost();
34 Вызывает check(Host.IsValid())
35 Объявляет — TSharedPtr<FTabManager> TabManager = Host->GetAssociatedTabManager();
36 Вызывает check(TabManager.IsValid())
37 Вызывает FLayoutSaveRestore::SaveToConfig(LayoutIni, TabManager->PersistLayout())
```

<a id="sym-1116407"></a>

## FApplicationMode::ActivateMode

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 50 · function

```
TSharedRef<FTabManager::FLayout> FApplicationMode::ActivateMode()
```

AST · строки 50–66

```
52 Вызывает RegisterTabFactoriesWithHost()
64 Вызывает check(TabLayout.IsValid())
65 Возвращает FLayoutSaveRestore::LoadFromConfig(LayoutIni, TabLayout.ToSharedRef())
```

<a id="sym-1116408"></a>

## FApplicationMode::AddTabFactory

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 68 · function

```
void FApplicationMode::AddTabFactory(FCreateWorkflowTabFactory FactoryCreator)
```

AST · строки 68–76

```
70 Если (FactoryCreator.IsBound())
72   Объявляет — TSharedPtr<FWorkflowCentricApplication> Host = GetHost();
73   Вызывает check(Host.IsValid())
74   Вызывает ApplicationModeTabFactories.RegisterFactory(FactoryCreator.Execute(Host))
```

<a id="sym-1116409"></a>

## FApplicationMode::RemoveTabFactory

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 78 · function

```
void FApplicationMode::RemoveTabFactory(FName TabFactoryID)
```

Передаёт управление ApplicationModeTabFactories.UnregisterFactory с аргументами TabFactoryID. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает ApplicationModeTabFactories.UnregisterFactory(TabFactoryID)
```

<a id="sym-1116410"></a>

## FApplicationMode::RegisterTabFactoriesWithHost

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 83 · function

```
void FApplicationMode::RegisterTabFactoriesWithHost()
```

AST · строки 83–88

```
85 Объявляет — TSharedPtr<FWorkflowCentricApplication> Host = GetHost();
86 Вызывает check(Host.IsValid())
87 Вызывает RegisterTabFactoriesWithManager(Host->GetAssociatedTabManager())
```

<a id="sym-1116411"></a>

## FApplicationMode::RegisterTabFactoriesWithManager

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 90 · function

```
void FApplicationMode::RegisterTabFactoriesWithManager(const TSharedPtr<FTabManager> & InTabManager)
```

AST · строки 90–96

```
92 Если (InTabManager)
94   Вызывает RegisterTabFactories(InTabManager)
```

<a id="sym-1116412"></a>

## FApplicationMode::RegisterTabFactoriesWithAppAndManager

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 98 · function

```
void FApplicationMode::RegisterTabFactoriesWithAppAndManager(FWorkflowCentricApplication * InApp,const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 98–104

```
100 Если (InApp)
102   Вызывает InApp->PushTabFactories(ApplicationModeTabFactories)
```

<a id="sym-1116413"></a>

## FApplicationMode::RegisterTabFactories

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 106 · function

```
void FApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 106–110

```
108 Вызывает check(InTabManager.IsValid())
109 Вызывает RegisterTabFactoriesWithAppAndManager(GetHost().Get(), InTabManager.ToSharedRef())
```

<a id="sym-1116414"></a>

## FApplicationMode::ShareHost

Source/Editor/UnrealEd/Private/ApplicationMode.cpp, строка 112 · function

```
void FApplicationMode::ShareHost(const FApplicationMode * Mode)
```

AST · строки 112–129

```
114 Если (Mode)
116   Записывает в HostWeakPtr значение Mode->HostWeakPtr
118 Иначе
120   Если (HostWeakPtr.IsUnique())
122     Вызывает SetHost(nullptr)
124   Иначе
126     Записывает в HostWeakPtr значение MakeShared<TWeakPtr<FWorkflowCentricApplication>>()
```

<a id="sym-1116415"></a>

## UAssetDefinitionDefault::OpenAssets

Source/Editor/UnrealEd/Private/AssetDefinitionDefault.cpp, строка 16 · function

```
EAssetCommandResult UAssetDefinitionDefault::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 16–25

```
18 Если (GetAssetOpenSupport(FAssetOpenSupportArgs(OpenArgs.OpenMethod)).IsSupported)
20   Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, OpenArgs.LoadObjects<UObject>())
21   Возвращает EAssetCommandResult::Handled
24 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-1116416"></a>

## UAssetDefinitionDefault::PerformAssetDiff

Source/Editor/UnrealEd/Private/AssetDefinitionDefault.cpp, строка 27 · function

```
EAssetCommandResult UAssetDefinitionDefault::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 27–44

```
29 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
31   Возвращает EAssetCommandResult::Unhandled
34 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
37 Объявляет — FString OldTextFilename = AssetTools.DumpAssetToTempFile(DiffArgs.OldAsset);
38 Объявляет — FString NewTextFilename = AssetTools.DumpAssetToTempFile(DiffArgs.NewAsset);
39 Объявляет — FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
41 Вызывает AssetTools.CreateDiffProcess(DiffCommand, OldTextFilename, NewTextFilename)
43 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1116417"></a>

## UE::Editor::FindOrCreateThumbnailInfo

Source/Editor/UnrealEd/Private/AssetDefinitionDefault.cpp, строка 48 · function

```
UThumbnailInfo * UE::Editor::FindOrCreateThumbnailInfo(UObject * AssetObject,TSubclassOf<UThumbnailInfo> ThumbnailClass)
```

AST · строки 48–74

```
50 Если (AssetObject && ThumbnailClass)
52   Если (const FObjectProperty* ObjectProperty = FindFProperty<FObjectProperty>(AssetObject->GetClass(), "ThumbnailInfo"))
55     Если (ObjectProperty->HasAllPropertyFlags(CPF_PersistentInstance | CPF_ExportObject | CPF_InstancedReference))
58       Объявляет — UThumbnailInfo* ThumbnailInfo = Cast<UThumbnailInfo>(ObjectProperty->GetObjectPropertyValue_InContainer(AssetObject));
59       Если (ThumbnailInfo && ThumbnailInfo->GetClass() == ThumbnailClass)
61         Возвращает ThumbnailInfo
65       Записывает в ThumbnailInfo значение NewObject<UThumbnailInfo>(AssetObject, ThumbnailClass, NAME_None, RF_Transactional)
66       Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(AssetObject, ThumbnailInfo)
68       Возвращает ThumbnailInfo
73 Возвращает nullptr
```

<a id="sym-1116418"></a>

## UE::Editor::TrySetExistingThumbnailInfo

Source/Editor/UnrealEd/Private/AssetDefinitionDefault.cpp, строка 76 · function

```
bool UE::Editor::TrySetExistingThumbnailInfo(UObject * InAssetObject,UThumbnailInfo * InThumbnailInfo)
```

AST · строки 76–91

```
78 Если (InAssetObject)
80   Если (const FObjectProperty* ObjectProperty = FindFProperty<FObjectProperty>(InAssetObject->GetClass(), "ThumbnailInfo"))
83     Если (ObjectProperty->HasAllPropertyFlags(CPF_PersistentInstance | CPF_ExportObject | CPF_InstancedReference))
85       Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(InAssetObject, InThumbnailInfo)
86       Возвращает true
90 Возвращает false
```

<a id="sym-1116419"></a>

## FAssetDeleteModel::FAssetDeleteModel

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 36 · function

```
FAssetDeleteModel::FAssetDeleteModel(const TArray<UObject * > & InObjectsToDelete)
```

AST · строки 36–64

```
37 Инициализирует — : State( StartScanning ) , bPendingObjectsCanBeReplaced(false) , bIsAnythingReferencedInMemoryByNonUndo(false) , bIsAnythingReferencedInMemoryByUndo(false) , PendingDeleteIndex(0) , ObjectsDeleted(0)
45 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjectsToDelete;
46 Вызывает WeakObjectsToDelete.Reserve( InObjectsToDelete.Num() )
47 Перебор — for ( UObject* ObjectToDelete : InObjectsToDelete )
49   Вызывает WeakObjectsToDelete.Add( ObjectToDelete )
53 Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
56 Перебор — for ( const TWeakObjectPtr<UObject>& WeakObjectToDelete : WeakObjectsToDelete )
58   Объявляет — UObject* ObjectToDelete = WeakObjectToDelete.Get();
59   Если ( ObjectToDelete )
61     Вызывает AddObjectToDelete( ObjectToDelete )
```

<a id="sym-1116420"></a>

## FAssetDeleteModel::~FAssetDeleteModel

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 66 · function

```
FAssetDeleteModel::~FAssetDeleteModel()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1116421"></a>

## FAssetDeleteModel::AddObjectToDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 70 · function

```
void FAssetDeleteModel::AddObjectToDelete(UObject * InObject)
```

AST · строки 70–80

```
72 Если (!PendingDeletes.ContainsByPredicate([=](const TSharedPtr<FPendingDelete>& A) { return A->GetObject() == InObject; }))
74   Вызывает PendingDeletes.Add(MakeShareable(new FPendingDelete(InObject)))
77 Вызывает PrepareToDelete(InObject)
79 Вызывает SetState(StartScanning)
```

<a id="sym-1116422"></a>

## FAssetDeleteModel::AddObjectToDelete::__anon7dcda2790102

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 72 · function

```
FAssetDeleteModel::AddObjectToDelete::__anon7dcda2790102(const TSharedPtr<FPendingDelete>& A)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [=]
72 Возвращает A->GetObject() == InObject
```

<a id="sym-1116423"></a>

## FAssetDeleteModel::SetState

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 82 · function

```
void FAssetDeleteModel::SetState(EState NewState)
```

AST · строки 82–92

```
84 Если ( State != NewState )
86   Записывает в State значение NewState
87   Если ( StateChanged.IsBound() )
89     Вызывает StateChanged.Broadcast( NewState )
```

<a id="sym-1116424"></a>

## FAssetDeleteModel::Tick

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 94 · function

```
void FAssetDeleteModel::Tick(const float InDeltaTime)
```

AST · строки 94–163

```
96 Объявляет — const double MaxTickSeconds = 0.100;
97 Объявляет — double StartTickSeconds = FPlatformTime::Seconds();
99 Выбор ветви — switch ( State )
101   Ветка Waiting
102     Выходит из ближайшего цикла или switch — break;
103   Ветка StartScanning
104     Записывает в OnDiskReferences значение TSet<FName>()
105     Записывает в bIsAnythingReferencedInMemoryByNonUndo значение false
106     Записывает в bIsAnythingReferencedInMemoryByUndo значение false
107     Вызывает SourceFileToAssetCount.Empty()
108     Записывает в PendingDeleteIndex значение 0
110     Вызывает SetState(Scanning)
111     Выходит из ближайшего цикла или switch — break;
112   Ветка Scanning
113     Цикл с условием — while (PendingDeleteIndex < PendingDeletes.Num() && (FPlatformTime::Seconds() - StartTickSeconds) < MaxTickSeconds)
115       Объявляет — TSharedPtr<FPendingDelete>& PendingDelete = PendingDeletes[PendingDeleteIndex];
117       Вызывает PendingDelete->CheckForReferences()
120       Объявляет — int NonPendingDeletedExternalOnDiskReferences = 0;
121       Перебор — for ( FName& Reference : PendingDelete->DiskReferences )
123         Если ( !IsAssetInPendingDeletes( Reference ) )
125           Вызывает OnDiskReferences.Add( Reference )
126           Операция — NonPendingDeletedExternalOnDiskReferences++
129       Записывает в PendingDelete->RemainingDiskReferences значение NonPendingDeletedExternalOnDiskReferences
132       Объявляет — int32 NonPendingDeletedExternalInMemoryReferences = 0;
134       Перебор — for ( const FReferencerInformation& Reference : PendingDelete->MemoryReferences.ExternalReferences )
136         Если ( !IsObjectInPendingDeletes( Reference.Referencer ) )
138           Операция — NonPendingDeletedExternalInMemoryReferences++
141       Записывает в PendingDelete->RemainingMemoryReferences значение NonPendingDeletedExternalInMemoryReferences
143       Вызывает DiscoverSourceFileReferences(*PendingDelete)
145       Обновляет bIsAnythingReferencedInMemoryByNonUndo операцией |= с PendingDelete->RemainingMemoryReferences > 0
146       Обновляет bIsAnythingReferencedInMemoryByUndo операцией |= с PendingDelete->IsReferencedInMemoryByUndo()
148       Операция — PendingDeleteIndex++
151     Если (PendingDeleteIndex >= PendingDeletes.Num())
153       Вызывает SetState(UpdateActions)
155     Выходит из ближайшего цикла или switch — break;
156   Ветка UpdateActions
157     Записывает в bPendingObjectsCanBeReplaced значение ComputeCanReplaceReferences()
158     Вызывает SetState(Finished)
159     Выходит из ближайшего цикла или switch — break;
160   Ветка Finished
161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1116425"></a>

## FAssetDeleteModel::DiscoverSourceFileReferences

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 165 · function

```
void FAssetDeleteModel::DiscoverSourceFileReferences(FPendingDelete & PendingDelete)
```

AST · строки 165–215

```
167 Если (!GetDefault<UEditorLoadingSavingSettings>()->bMonitorContentDirectories)
169   Завершает вызов без значения
173 Объявляет — TArray<FString> SourceContentFiles;
174 Вызывает Utils::ExtractSourceFilePaths(PendingDelete.GetObject(), SourceContentFiles)
176 Если (GUnrealEd && GUnrealEd->AutoReimportManager )
178   Объявляет — TArray<FPathAndMountPoint> MonitoredDirectories = GUnrealEd->AutoReimportManager->GetMonitoredDirectories();
181   Вызывает SourceContentFiles.RemoveAll([&] (const FString& InFilename) { for ( const FPathAndMountPoint& Dir : MonitoredDirectories ) { if ( !Dir.MountPoint.IsEmpty() && InFilename.StartsWith(Dir.Path) ) { if ( FPaths::FileExists(InFilename) ) { return false; } else { return true; } } } return true; })
201 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
202 Перебор — for (const FString& SourcePath : SourceContentFiles)
204   Объявляет — int32* NumReferences = SourceFileToAssetCount.Find(SourcePath);
205   Если (NumReferences)
207     Операция — (*NumReferences)--
209   Иначе
211     Объявляет — const int32 NumReferencingAssets = Utils::FindAssetsPertainingToFile(AssetRegistry, SourcePath).Num();
212     Вызывает SourceFileToAssetCount.Add(SourcePath, NumReferencingAssets - 1)
```

<a id="sym-1116426"></a>

## FAssetDeleteModel::DiscoverSourceFileReferences::__anon7dcda2790202

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 181 · function

```
FAssetDeleteModel::DiscoverSourceFileReferences::__anon7dcda2790202(const FString& InFilename)
```

Лямбда AST · строки 181–197

```
181 Захват лямбды — [&]
182 Перебор — for ( const FPathAndMountPoint& Dir : MonitoredDirectories )
184   Если ( !Dir.MountPoint.IsEmpty() && InFilename.StartsWith(Dir.Path) )
186     Если ( FPaths::FileExists(InFilename) )
188       Возвращает false
190     Иначе
192       Возвращает true
196 Возвращает true
```

<a id="sym-1116427"></a>

## FAssetDeleteModel::HasAnySourceContentFilesToDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 217 · function

```
bool FAssetDeleteModel::HasAnySourceContentFilesToDelete() const
```

AST · строки 217–228

```
219 Перебор — for (const auto& Pair : SourceFileToAssetCount)
221   Если (Pair.Value == 0)
223     Возвращает true
227 Возвращает false
```

<a id="sym-1116428"></a>

## FAssetDeleteModel::DeleteSourceContentFiles

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 230 · function

```
void FAssetDeleteModel::DeleteSourceContentFiles()
```

AST · строки 230–278

```
232 Объявляет — IFileManager& FileManager = IFileManager::Get();
233 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
235 Перебор — for (const auto& Pair : SourceFileToAssetCount)
237   Объявляет — const auto& Path = Pair.Key;
239   Если (Pair.Value != 0)
241     Переходит к следующей итерации — continue;
245   Вызывает GUnrealEd->AutoReimportManager->IgnoreDeletedFile(Path)
247   Если (ISourceControlModule::Get().IsEnabled())
249     Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Path, EStateCacheUsage::ForceUpdate);
250     Объявляет — const bool bIsSourceControlled = SourceControlState.IsValid() && SourceControlState->IsSourceControlled();
252     Если (bIsSourceControlled)
255       Объявляет — TArray<FString> DeleteFilenames;
256       Вызывает DeleteFilenames.Add(Path)
259       Объявляет — const bool bIsAdded = SourceControlState->IsAdded();
260       Если (SourceControlState->IsCheckedOut() || bIsAdded || SourceControlState->IsDeleted())
262         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), DeleteFilenames)
266       Если (!bIsAdded)
269         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), DeleteFilenames)
270         Переходит к следующей итерации — continue;
276   Вызывает FileManager.Delete(*Path, false /* RequireExists */, true /* Even if read only */, true /* Quiet */)
```

<a id="sym-1116429"></a>

## FAssetDeleteModel::CanDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 280 · function

```
bool FAssetDeleteModel::CanDelete() const
```

AST · строки 280–283

```
282 Возвращает !CanForceDelete()
```

<a id="sym-1116430"></a>

## FAssetDeleteModel::DoDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 285 · function

```
bool FAssetDeleteModel::DoDelete()
```

AST · строки 285–301

```
287 Если ( !CanDelete() )
289   Возвращает false
292 Объявляет — TArray<UObject*> ObjectsToDelete;
293 Перебор — for ( TSharedPtr< FPendingDelete >& PendingDelete : PendingDeletes )
295   Вызывает ObjectsToDelete.Add( PendingDelete->GetObject() )
298 Записывает в ObjectsDeleted значение ObjectTools::DeleteObjectsUnchecked(ObjectsToDelete)
300 Возвращает true
```

<a id="sym-1116431"></a>

## FAssetDeleteModel::CanForceDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 303 · function

```
bool FAssetDeleteModel::CanForceDelete() const
```

AST · строки 303–307

```
306 Возвращает bIsAnythingReferencedInMemoryByNonUndo || (OnDiskReferences.Num() > 0)
```

<a id="sym-1116432"></a>

## FAssetDeleteModel::DoForceDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 309 · function

```
bool FAssetDeleteModel::DoForceDelete()
```

AST · строки 309–325

```
311 Если ( !CanForceDelete() )
313   Возвращает false
316 Объявляет — TArray<UObject*> ObjectsToForceDelete;
317 Перебор — for ( TSharedPtr< FPendingDelete >& PendingDelete : PendingDeletes )
319   Вызывает ObjectsToForceDelete.Add(PendingDelete->GetObject())
322 Записывает в ObjectsDeleted значение ObjectTools::ForceDeleteObjects(ObjectsToForceDelete, false)
324 Возвращает true
```

<a id="sym-1116433"></a>

## FAssetDeleteModel::ComputeCanReplaceReferences

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 327 · function

```
bool FAssetDeleteModel::ComputeCanReplaceReferences()
```

AST · строки 327–336

```
329 Объявляет — TArray<UObject*> PendingDeletedObjects;
330 Перебор — for ( const TSharedPtr< FPendingDelete >& PendingDelete : PendingDeletes )
332   Вызывает PendingDeletedObjects.Add(PendingDelete->GetObject())
335 Возвращает ObjectTools::AreObjectsOfEquivalantType(PendingDeletedObjects)
```

<a id="sym-1116434"></a>

## FAssetDeleteModel::CanReplaceReferences

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 338 · function

```
bool FAssetDeleteModel::CanReplaceReferences() const
```

AST · строки 338–341

```
340 Возвращает bPendingObjectsCanBeReplaced
```

<a id="sym-1116435"></a>

## FAssetDeleteModel::CanReplaceReferencesWith

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 343 · function

```
bool FAssetDeleteModel::CanReplaceReferencesWith(const FAssetData & InAssetData) const
```

AST · строки 343–384

```
346 Если ( IsAssetInPendingDeletes( InAssetData.PackageName ) )
348   Возвращает true
351 Объявляет — const UClass* FirstPendingDelete = PendingDeletes[0]->GetObject()->GetClass();
352 Объявляет — const UClass* AssetDataClass = InAssetData.GetClass();
356 Если ( AssetDataClass == nullptr )
358   Возвращает true
362 Если (FirstPendingDelete->IsChildOf(UBlueprint::StaticClass()) && AssetDataClass->IsChildOf(UBlueprint::StaticClass()))
365   Объявляет — UClass* OriginalBPParentClass = CastChecked<UBlueprint>(PendingDeletes[0]->GetObject())->ParentClass;
366   Объявляет — const FString NativeClassName = InAssetData.GetTagValueRef<FString>(FBlueprintTags::NativeParentClassPath);
368   Если (!NativeClassName.IsEmpty())
370     Объявляет — UClass* NativeParentClassToTest = UClass::TryFindTypeSlow<UClass>(NativeClassName);
371     Объявляет — UClass* NativeParentClassToReplace = FBlueprintEditorUtils::FindFirstNativeClass(OriginalBPParentClass);
373     Если (!NativeParentClassToTest || !NativeParentClassToTest->IsChildOf(NativeParentClassToReplace))
377       Возвращает true
383 Возвращает !ObjectTools::AreClassesInterchangeable( FirstPendingDelete, AssetDataClass )
```

<a id="sym-1116436"></a>

## FAssetDeleteModel::DoReplaceReferences

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 386 · function

```
bool FAssetDeleteModel::DoReplaceReferences(const FAssetData & ReplaceReferencesWith)
```

AST · строки 386–429

```
388 Если ( !CanReplaceReferences() )
390   Возвращает false
394 Объявляет — UObject* ObjectToConsolidateTo = ReplaceReferencesWith.GetAsset();
395 Вызывает check( ObjectToConsolidateTo )
397 Объявляет — TArray<UObject*> FinalConsolidationObjects;
398 Перебор — for ( TSharedPtr< FPendingDelete >& PendingDelete : PendingDeletes )
400   Вызывает FinalConsolidationObjects.Add(PendingDelete->GetObject())
404 Объявляет — int32 ObjectsBeingDeletedCount = FinalConsolidationObjects.Num();
407 Объявляет — bool bShowDeleteConfirmation = false;
408 Объявляет — ObjectTools::FConsolidationResults ConsResults = ObjectTools::ConsolidateObjects( ObjectToConsolidateTo, FinalConsolidationObjects, bShowDeleteConfirmation );
411 Если ( ConsResults.DirtiedPackages.Num() > 0 && ConsResults.FailedConsolidationObjs.Num() == 0)
413   Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
414   Записывает в SaveParams.bCheckDirty значение false
415   Записывает в SaveParams.bPromptToSave значение true
416   Записывает в SaveParams.bIsExplicitSave значение true
418   Вызывает FEditorFileUtils::PromptForCheckoutAndSave( ObjectPtrDecay(ConsResults.DirtiedPackages), SaveParams)
421 Иначе
421   Если ( ConsResults.FailedConsolidationObjs.Num() > 0)
426 Записывает в ObjectsDeleted значение ObjectsBeingDeletedCount - ( ConsResults.FailedConsolidationObjs.Num() + ConsResults.InvalidConsolidationObjs.Num() )
428 Возвращает true
```

<a id="sym-1116437"></a>

## FAssetDeleteModel::IsObjectInPendingDeletes

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 431 · function

```
bool FAssetDeleteModel::IsObjectInPendingDeletes(const UObject * InObject) const
```

AST · строки 431–442

```
433 Перебор — for ( const TSharedPtr< FPendingDelete >& PendingDelete : PendingDeletes )
435   Если ( PendingDelete->IsObjectContained(InObject) )
437     Возвращает true
441 Возвращает false
```

<a id="sym-1116438"></a>

## FAssetDeleteModel::IsAssetInPendingDeletes

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 444 · function

```
bool FAssetDeleteModel::IsAssetInPendingDeletes(const FName & PackageName) const
```

AST · строки 444–455

```
446 Перебор — for ( const TSharedPtr< FPendingDelete >& PendingDelete : PendingDeletes )
448   Если ( PendingDelete->IsAssetContained(PackageName) )
450     Возвращает true
454 Возвращает false
```

<a id="sym-1116439"></a>

## FAssetDeleteModel::GetProgress

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 457 · function

```
float FAssetDeleteModel::GetProgress() const
```

AST · строки 457–460

```
459 Возвращает PendingDeleteIndex / (float)PendingDeletes.Num()
```

<a id="sym-1116440"></a>

## FAssetDeleteModel::GetProgressText

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 462 · function

```
FText FAssetDeleteModel::GetProgressText() const
```

AST · строки 462–472

```
464 Если ( PendingDeleteIndex < PendingDeletes.Num() )
466   Возвращает FText::FromString(PendingDeletes[PendingDeleteIndex]->GetObject()->GetName())
468 Иначе
470   Возвращает LOCTEXT( "Done", "Done!" )
```

<a id="sym-1116441"></a>

## FAssetDeleteModel::GoToNextReferenceInLevel

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 474 · function

```
bool FAssetDeleteModel::GoToNextReferenceInLevel() const
```

AST · строки 474–542

```
477 Вызывает GEditor->SelectNone(false, false)
479 Объявляет — UWorld* RepresentingWorld = NULL;
481 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
483   Если ( Context.WorldType == EWorldType::PIE )
485     Записывает в RepresentingWorld значение Context.World()
486     Выходит из ближайшего цикла или switch — break;
488   Иначе
488     Если ( Context.WorldType == EWorldType::Editor )
490       Записывает в RepresentingWorld значение Context.World()
495 Если ( !RepresentingWorld )
497   Возвращает false
500 Объявляет — bool bRepresentingPlayWorld = RepresentingWorld->WorldType == EWorldType::PIE;
503 Если ( bRepresentingPlayWorld )
505   Возвращает false
510 Перебор — for ( const TSharedPtr<FPendingDelete>& PendingDelete : PendingDeletes )
512   Перебор — for ( const FReferencerInformation& Reference : PendingDelete->MemoryReferences.ExternalReferences )
514     Объявляет — const AActor* ReferencingActor = Cast<const AActor>(Reference.Referencer);
517     Если ( !ReferencingActor )
519       Объявляет — const UActorComponent* ReferencingComponent = Cast<const UActorComponent>(Reference.Referencer);
520       Если ( ReferencingComponent )
522         Записывает в ReferencingActor значение ReferencingComponent->GetOwner()
526     Если ( ReferencingActor )
528       Если ( ReferencingActor->GetWorld() == RepresentingWorld )
530         Вызывает GEditor->SelectActor(const_cast<AActor*>( ReferencingActor ), true, true, true)
533         Вызывает GUnrealEd->Exec(ReferencingActor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
535         Возвращает true
541 Возвращает false
```

<a id="sym-1116442"></a>

## FAssetDeleteModel::GetDeletedObjectCount

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 544 · function

```
int32 FAssetDeleteModel::GetDeletedObjectCount() const
```

AST · строки 544–547

```
546 Возвращает ObjectsDeleted
```

<a id="sym-1116443"></a>

## FAssetDeleteModel::PrepareToDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 549 · function

```
void FAssetDeleteModel::PrepareToDelete(UObject * InObject)
```

AST · строки 549–577

```
551 Если ( UObjectRedirector* RedirectorObj = Cast<UObjectRedirector>(InObject) )
555   Объявляет — UPackage* RedirectorPackage = RedirectorObj->GetOutermost();
556   Объявляет — TArray<UObject*> AssetsInRedirectorPackage;
558   Вызывает GetObjectsWithOuter(RedirectorPackage, AssetsInRedirectorPackage, EGetObjectsFlags::None)
559   Объявляет — bool bContainsAtLeastOneOtherAsset = false;
561   Цикл — for ( auto ObjIt = AssetsInRedirectorPackage.CreateConstIterator(); ObjIt; ++ObjIt )
563     Если ( UObjectRedirector* Redirector = Cast<UObjectRedirector>(*ObjIt) )
565       Вызывает Redirector->RemoveFromRoot()
566       Переходит к следующей итерации — continue;
569     Записывает в bContainsAtLeastOneOtherAsset значение true
572   Если ( !bContainsAtLeastOneOtherAsset )
574     Вызывает RedirectorPackage->RemoveFromRoot()
```

<a id="sym-1116444"></a>

## FPendingDelete::FPendingDelete

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 582 · function

```
FPendingDelete::FPendingDelete(UObject * InObject)
```

AST · строки 582–612

```
583 Инициализирует — : RemainingDiskReferences(0) , RemainingMemoryReferences(0) , Object(InObject) , bReferencesChecked(false) , bIsReferencedInMemoryByNonUndo(false) , bIsReferencedInMemoryByUndo(false) , bIsInternal(false)
594 Если ( UBlueprint* BlueprintObj = Cast<UBlueprint>(InObject) )
596   Если ( BlueprintObj->GeneratedClass != NULL )
598     Вызывает InternalObjects.Add(BlueprintObj->GeneratedClass)
601   Если ( BlueprintObj->SkeletonGeneratedClass != NULL )
603     Вызывает InternalObjects.Add(BlueprintObj->SkeletonGeneratedClass)
608 Если ( !FAssetData::IsUAsset(InObject) )
610   Записывает в bIsInternal значение true
```

<a id="sym-1116445"></a>

## FPendingDelete::IsObjectContained

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 614 · function

```
bool FPendingDelete::IsObjectContained(const UObject * InObject) const
```

AST · строки 614–647

```
616 Объявляет — const UObject* InObjectParent = InObject;
620 Если ( Object->GetOutermost() == InObject->GetOutermost() )
622   Возвращает true
627 Цикл с условием — while ( InObjectParent != NULL )
629   Если ( Object == InObjectParent )
631     Возвращает true
635   Цикл — for ( int32 InternalIndex = 0; InternalIndex < InternalObjects.Num(); InternalIndex++ )
637     Если ( InternalObjects[InternalIndex] == InObjectParent )
639       Возвращает true
643   Записывает в InObjectParent значение InObjectParent->GetOuter()
646 Возвращает false
```

<a id="sym-1116446"></a>

## FPendingDelete::IsAssetContained

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 649 · function

```
bool FPendingDelete::IsAssetContained(const FName & PackageName) const
```

AST · строки 649–657

```
651 Если ( Object->GetOutermost()->GetFName() == PackageName )
653   Возвращает true
656 Возвращает false
```

<a id="sym-1116447"></a>

## FPendingDelete::CheckForReferences

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 660 · function

```
void FPendingDelete::CheckForReferences()
```

AST с фрагментами · строки 660–739

```
662 Если (bReferencesChecked)
664   Завершает вызов без значения
667 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPendingDelete::CheckForReferences)
668 Записывает в bReferencesChecked значение true
671 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
673 Вызывает AssetRegistryModule.Get().GetReferencers(Object->GetOutermost()->GetFName(), DiskReferences)
675 Объявляет — IConsoleVariable* UseLegacyGetReferencersForDeletion = IConsoleManager::Get().FindConsoleVariable(TEXT("Editor.UseLegacyGetReferencersForDeletion"));
676 Если (UseLegacyGetReferencersForDeletion == nullptr || !UseLegacyGetReferencersForDeletion->GetBool())
679   Вызывает ObjectTools::GatherObjectReferencersForDeletion(Object, bIsReferencedInMemoryByNonUndo, bIsReferencedInMemoryByUndo, &MemoryReferences)
681 Иначе
684   Объявляет — FReferencerInformationList ReferencesIncludingUndo;
685   Объявляет — bool bReferencedInMemoryOrUndoStack = IsReferenced(Object, GARBAGE_COLLECTION_KEEPFLAGS, EInternalObjectFlags_GarbageCollectionKeepFlags, true, &ReferencesIncludingUndo);
688   Если (GEditor && GEditor->Trans)
690     Вызывает GEditor->Trans->DisableObjectSerialization()
692   Записывает в bIsReferencedInMemoryByNonUndo значение IsReferenced(Object, GARBAGE_COLLECTION_KEEPFLAGS, EInternalObjectFlags_GarbageCollectionKeepFlags, true, &MemoryReferences)
693   Если (GEditor && GEditor->Trans)
695     Вызывает GEditor->Trans->EnableObjectSerialization()
699   Объявляет — const int32 TotalReferenceCount = ReferencesIncludingUndo.ExternalReferences.Num() + ReferencesIncludingUndo.InternalReferences.Num();
700   Объявляет — const int32 NonUndoReferenceCount = MemoryReferences.ExternalReferences.Num() + MemoryReferences.InternalReferences.Num();
702   Записывает в bIsReferencedInMemoryByUndo значение TotalReferenceCount > NonUndoReferenceCount
706   Если (!bIsReferencedInMemoryByUndo)
708     Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
709     Если (Blueprint && Blueprint->GeneratedClass)
711       Объявляет — TArray<FReferencerInformation> ExternalMemoryReferences = MemoryReferences.ExternalReferences;
712       Цикл — for (auto RefIt = ExternalMemoryReferences.CreateIterator(); RefIt && !bIsReferencedInMemoryByUndo; ++RefIt)
714         Объявляет — FReferencerInformation& RefInfo = *RefIt;
715         Если (RefInfo.Referencer->IsA(Blueprint->GeneratedClass))
717           Если (IsReferenced(RefInfo.Referencer, GARBAGE_COLLECTION_KEEPFLAGS, EInternalObjectFlags_GarbageCollectionKeepFlags, true, &ReferencesIncludingUndo))
719             Если (GEditor && GEditor->Trans)
721               Вызывает GEditor->Trans->DisableObjectSerialization()
724             Объявляет — FReferencerInformationList ReferencesExcludingUndo;
725             Если (IsReferenced(RefInfo.Referencer, GARBAGE_COLLECTION_KEEPFLAGS, EInternalObjectFlags_GarbageCollectionKeepFlags, true, &ReferencesExcludingUndo))
727               Записывает в bIsReferencedInMemoryByUndo значение (ReferencesIncludingUndo.InternalReferences.Num() + ReferencesIncludingUndo.ExternalReferences.Num()) > (ReferencesExcludingUndo.InternalReferences.Num() + ReferencesExcludingUndo.ExternalReferences.Num())
729             Если (GEditor && GEditor->Trans)
731               Вызывает GEditor->Trans->EnableObjectSerialization()
```

<a id="sym-1116448"></a>

## FPendingDelete::operator ==

Source/Editor/UnrealEd/Private/AssetDeleteModel.cpp, строка 741 · function

```
bool FPendingDelete::operator ==(const FPendingDelete & Other) const
```

Результат определяет оператор == для левого операнда Object и правого операнда Other.Object.

AST · строки 741–744

```
743 Возвращает Object == Other.Object
```

<a id="sym-1116449"></a>

## FAssetEditorModeManager::FAssetEditorModeManager

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 11 · function

```
FAssetEditorModeManager::FAssetEditorModeManager()
```

AST · строки 11–28

```
14 Объявляет — UTypedElementSelectionSet* ActorAndComponentsSelectionSet = NewObject<UTypedElementSelectionSet>(GetTransientPackage(), NAME_None, RF_Transactional);
16 Записывает в ActorSet значение USelection::CreateActorSelection(GetTransientPackage(), NAME_None, RF_Transactional)
17 Вызывает ActorSet->SetElementSelectionSet(ActorAndComponentsSelectionSet)
18 Вызывает ActorSet->AddToRoot()
20 Записывает в ComponentSet значение USelection::CreateComponentSelection(GetTransientPackage(), NAME_None, RF_Transactional)
21 Вызывает ComponentSet->SetElementSelectionSet(ActorAndComponentsSelectionSet)
22 Вызывает ComponentSet->AddToRoot()
25 Записывает в ObjectSet значение USelection::CreateObjectSelection(GetTransientPackage(), NAME_None, RF_Transactional)
26 Вызывает ObjectSet->SetElementSelectionSet(NewObject<UTypedElementSelectionSet>(ObjectSet, NAME_None, RF_Transactional))
27 Вызывает ObjectSet->AddToRoot()
```

<a id="sym-1116450"></a>

## FAssetEditorModeManager::~FAssetEditorModeManager

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 30 · function

```
FAssetEditorModeManager::~FAssetEditorModeManager()
```

AST · строки 30–58

```
34 Если (UObjectInitialized())
36   Если (!ActorSet->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
38     Вызывает check(ActorSet->GetElementSelectionSet() == ComponentSet->GetElementSelectionSet())
39     Если (UTypedElementSelectionSet* ActorAndComponentsSelectionSet = ActorSet->GetElementSelectionSet())
41       Вызывает ActorAndComponentsSelectionSet->ClearSelection(FTypedElementSelectionOptions())
45   Вызывает ActorSet->RemoveFromRoot()
46   Вызывает ComponentSet->RemoveFromRoot()
48   Если (!ObjectSet->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
50     Если (UTypedElementSelectionSet* ObjectSelectionSet = ObjectSet->GetElementSelectionSet())
52       Вызывает ObjectSelectionSet->ClearSelection(FTypedElementSelectionOptions())
56   Вызывает ObjectSet->RemoveFromRoot()
```

<a id="sym-1116451"></a>

## FAssetEditorModeManager::GetSelectedActors

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 60 · function

```
USelection * FAssetEditorModeManager::GetSelectedActors() const
```

AST · строки 60–63

```
62 Возвращает ActorSet
```

<a id="sym-1116452"></a>

## FAssetEditorModeManager::GetSelectedObjects

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 65 · function

```
USelection * FAssetEditorModeManager::GetSelectedObjects() const
```

AST · строки 65–68

```
67 Возвращает ObjectSet
```

<a id="sym-1116453"></a>

## FAssetEditorModeManager::GetSelectedComponents

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 70 · function

```
USelection * FAssetEditorModeManager::GetSelectedComponents() const
```

AST · строки 70–73

```
72 Возвращает ComponentSet
```

<a id="sym-1116454"></a>

## FAssetEditorModeManager::GetWorld

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 75 · function

```
UWorld * FAssetEditorModeManager::GetWorld() const
```

AST · строки 75–78

```
77 Возвращает (PreviewSceneWorld.IsValid()) ? PreviewSceneWorld.Get() : GEditor->GetEditorWorldContext().World()
```

<a id="sym-1116455"></a>

## FAssetEditorModeManager::SetPreviewScene

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 80 · function

```
void FAssetEditorModeManager::SetPreviewScene(FPreviewScene * NewPreviewScene)
```

AST · строки 80–88

```
82 Записывает в PreviewScene значение NewPreviewScene
87 Записывает в PreviewSceneWorld значение (NewPreviewScene != nullptr) ? NewPreviewScene->GetWorld() : nullptr
```

<a id="sym-1116456"></a>

## FAssetEditorModeManager::GetPreviewScene

Source/Editor/UnrealEd/Private/AssetEditorModeManager.cpp, строка 90 · function

```
FPreviewScene * FAssetEditorModeManager::GetPreviewScene() const
```

AST · строки 90–93

```
92 Возвращает PreviewScene
```

<a id="sym-1116457"></a>

## SAssetEditorViewportsOverlay::Construct

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 57 · function

```
void SAssetEditorViewportsOverlay::Construct(const FArguments & InArgs)
```

AST · строки 57–70

```
59 Объявляет — const TSharedRef<SWidget>& ContentWidget = InArgs._Content.Widget;
60 Записывает в ViewportTab значение InArgs._ViewportTab
62 Операция — ChildSlot [ SAssignNew( OverlayWidget, SOverlay ) + SOverlay::Slot() [ ContentWidget ] ]
```

<a id="sym-1116458"></a>

## SAssetEditorViewportsOverlay::Tick

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 72 · function

```
void SAssetEditorViewportsOverlay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Выполняет присваивание CachedSize из AllottedGeometry.Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в CachedSize значение AllottedGeometry.Size
```

<a id="sym-1116459"></a>

## SAssetEditorViewportsOverlay::AddSlot

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 77 · function

```
SOverlay::FScopedWidgetSlotArguments SAssetEditorViewportsOverlay::AddSlot()
```

Возвращает результат OverlayWidget->AddSlot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает OverlayWidget->AddSlot()
```

<a id="sym-1116460"></a>

## SAssetEditorViewportsOverlay::RemoveSlot

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 82 · function

```
void SAssetEditorViewportsOverlay::RemoveSlot()
```

Возвращает результат OverlayWidget->RemoveSlot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает OverlayWidget->RemoveSlot()
```

<a id="sym-1116461"></a>

## SAssetEditorViewportsOverlay::GetCachedSize

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 87 · function

```
const FVector2D & SAssetEditorViewportsOverlay::GetCachedSize() const
```

Границы Ctags · строки 87–90

```
89 Возвращает CachedSize
```

<a id="sym-1116462"></a>

## SAssetEditorViewportsOverlay::GetViewportTab

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 92 · function

```
TSharedPtr<FViewportTabContent> SAssetEditorViewportsOverlay::GetViewportTab() const
```

AST · строки 92–95

```
94 Возвращает ViewportTab
```

<a id="sym-1116463"></a>

## FAssetEditorViewportPaneLayout::LoadConfig

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 97 · function

```
void FAssetEditorViewportPaneLayout::LoadConfig(const FString & LayoutString,TFunction<void (const FString &,const FName)> LoadAdditionalLayoutInfoCallback)
```

AST · строки 97–106

```
99 Объявляет — FString SpecificLayoutString = GetTypeSpecificLayoutString(LayoutString);
100 Вызывает LoadLayoutString(SpecificLayoutString)
102 Если (LoadAdditionalLayoutInfoCallback)
104   Вызывает LoadAdditionalLayoutInfoCallback(SpecificLayoutString, PerspectiveViewportConfigKey)
```

<a id="sym-1116464"></a>

## FAssetEditorViewportPaneLayout::SaveConfig

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 108 · function

```
void FAssetEditorViewportPaneLayout::SaveConfig(const FString & LayoutString,TFunction<void (const FString &)> SaveAdditionalLayoutInfoCallback) const
```

AST · строки 108–117

```
110 Объявляет — FString SpecificLayoutString = GetTypeSpecificLayoutString(LayoutString);
111 Вызывает SaveLayoutString(SpecificLayoutString)
113 Если (SaveAdditionalLayoutInfoCallback)
115   Вызывает SaveAdditionalLayoutInfoCallback(SpecificLayoutString)
```

<a id="sym-1116465"></a>

## FAssetEditorViewportPaneLayout::GetTypeSpecificLayoutString

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 119 · function

```
FString FAssetEditorViewportPaneLayout::GetTypeSpecificLayoutString(const FString & LayoutString) const
```

AST · строки 119–126

```
121 Если (LayoutString.IsEmpty())
123   Возвращает LayoutString
125 Возвращает FString::Printf(TEXT("%s.%s"), *GetLayoutTypeName().ToString(), *LayoutString)
```

<a id="sym-1116466"></a>

## FAssetEditorViewportLayout::FAssetEditorViewportLayout

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 130 · function

```
FAssetEditorViewportLayout::FAssetEditorViewportLayout()
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1116467"></a>

## FAssetEditorViewportLayout::~FAssetEditorViewportLayout

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 135 · function

```
FAssetEditorViewportLayout::~FAssetEditorViewportLayout()
```

AST · строки 135–141

```
137 Перебор — for (auto& Pair : Viewports)
139   Вызывает Pair.Value->OnLayoutDestroyed()
```

<a id="sym-1116468"></a>

## FAssetEditorViewportLayout::FactoryViewport

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 143 · function

```
TSharedRef<SWidget> FAssetEditorViewportLayout::FactoryViewport(FName InTypeName,const FAssetEditorViewportConstructionArgs & ConstructionArgs)
```

AST · строки 143–159

```
145 Объявляет — TSharedPtr<SAssetEditorViewport> EditorViewport;
146 Объявляет — TSharedPtr<FEditorViewportTabContent> PinnedTabContent = ParentTabContent.Pin();
147 Если (PinnedTabContent.IsValid())
149   Записывает в EditorViewport значение PinnedTabContent->CreateSlateViewport(InTypeName, ConstructionArgs)
151 Иначе
153   Записывает в EditorViewport значение SNew(SAssetEditorViewport, ConstructionArgs)
156 Объявляет — TSharedRef<IEditorViewportLayoutEntity> LayoutEntity = MakeShareable(new FEditorViewportLayoutEntity(EditorViewport));
157 Вызывает Viewports.Add(ConstructionArgs.ConfigKey, LayoutEntity)
158 Возвращает LayoutEntity->AsWidget()
```

<a id="sym-1116469"></a>

## FAssetEditorViewportLayout::FactoryPaneConfigurationFromTypeName

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 161 · function

```
void FAssetEditorViewportLayout::FactoryPaneConfigurationFromTypeName(const FName & InLayoutConfigTypeName)
```

AST · строки 161–181

```
164 Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::TwoPanesHoriz)
164   Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutTwoPanesHoriz)
165 Иначе
165   Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::TwoPanesVert)
165     Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutTwoPanesVert)
166   Иначе
166     Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::FourPanes2x2)
166       Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayout2x2)
167     Иначе
167       Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::ThreePanesLeft)
167         Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutThreePanesLeft)
168       Иначе
168         Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::ThreePanesRight)
168           Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutThreePanesRight)
169         Иначе
169           Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::ThreePanesTop)
169             Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutThreePanesTop)
170           Иначе
170             Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::ThreePanesBottom)
170               Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutThreePanesBottom)
171             Иначе
171               Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::FourPanesLeft)
171                 Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutFourPanesLeft)
172               Иначе
172                 Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::FourPanesRight)
172                   Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutFourPanesRight)
173                 Иначе
173                   Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::FourPanesBottom)
173                     Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutFourPanesBottom)
174                   Иначе
174                     Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::FourPanesTop)
174                       Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutFourPanesTop)
175                     Иначе
175                       Если (InLayoutConfigTypeName == EditorViewportConfigurationNames::OnePane)
175                         Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutOnePane)
177 Если (!LayoutConfiguration.IsValid())
179   Записывает в LayoutConfiguration значение MakeShareable(new FEditorViewportLayoutOnePane)
```

<a id="sym-1116470"></a>

## FAssetEditorViewportLayout::GetActivePaneConfigurationTypeName

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 183 · function

```
const FName FAssetEditorViewportLayout::GetActivePaneConfigurationTypeName() const
```

AST · строки 183–186

```
185 Возвращает LayoutConfiguration.IsValid() ? LayoutConfiguration->GetLayoutTypeName() : NAME_None
```

<a id="sym-1116471"></a>

## FAssetEditorViewportLayout::BuildViewportLayout

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 188 · function

```
TSharedRef<SWidget> FAssetEditorViewportLayout::BuildViewportLayout(TSharedPtr<SDockTab> InParentDockTab,TSharedPtr<FEditorViewportTabContent> InParentTab,const FString & LayoutString)
```

AST · строки 188–224

```
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetEditorViewportLayout::BuildViewportLayout)
194 Вызывает check(!ParentTab.IsValid())
195 Записывает в ParentTab значение InParentDockTab
196 Записывает в ParentTabContent значение InParentTab
199 Объявляет — TSharedPtr<SBorder> ViewportsBorder;
200 Объявляет — TSharedRef<SAssetEditorViewportsOverlay> ViewportsOverlay = SNew(SAssetEditorViewportsOverlay) .ViewportTab(InParentTab) [ SAssignNew(ViewportsBorder, SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(this, &FAssetEditorViewportLayout::OnGetNonMaximizedVisibility) ];
210 Записывает в ViewportsOverlayPtr значение ViewportsOverlay
213 Если (!ensureMsgf(LayoutConfiguration.IsValid(), TEXT("No valid layout configuration for the viewport layout was found.")))
215   Возвращает ViewportsOverlay
219 Объявляет — TSharedRef<SWidget> ViewportLayoutWidget = LayoutConfiguration->MakeViewportLayout(this->AsShared(), LayoutString);
220 Вызывает LoadConfig(LayoutString)
221 Вызывает ViewportsBorder->SetContent(ViewportLayoutWidget)
223 Возвращает ViewportsOverlay
```

<a id="sym-1116472"></a>

## FAssetEditorViewportLayout::MakeViewportLayout

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 226 · function

```
TSharedRef<SWidget> FAssetEditorViewportLayout::MakeViewportLayout(const FString & LayoutString)
```

AST · строки 226–229

```
228 Возвращает LayoutConfiguration->MakeViewportLayout(this->AsShared(), LayoutString)
```

<a id="sym-1116473"></a>

## FAssetEditorViewportLayout::LoadConfig

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 231 · function

```
void FAssetEditorViewportLayout::LoadConfig(const FString & LayoutString)
```

AST · строки 231–233

```
232 Пустое тело функции.
```

<a id="sym-1116474"></a>

## FAssetEditorViewportLayout::SaveConfig

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 235 · function

```
void FAssetEditorViewportLayout::SaveConfig(const FString & LayoutString) const
```

AST · строки 235–244

```
237 Если (!LayoutString.IsEmpty())
239   Объявляет — FString LayoutTypeString = LayoutConfiguration->GetLayoutTypeName().ToString();
241   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
242   Вызывает GConfig->SetString(*IniSection, *(LayoutString + TEXT(".LayoutType")), *LayoutTypeString, GEditorPerProjectIni)
```

<a id="sym-1116475"></a>

## FAssetEditorViewportLayout::OnGetNonMaximizedVisibility

Source/Editor/UnrealEd/Private/AssetEditorViewportLayout.cpp, строка 246 · function

```
EVisibility FAssetEditorViewportLayout::OnGetNonMaximizedVisibility() const
```

AST · строки 246–249

```
248 Возвращает EVisibility::Visible
```

<a id="sym-1116476"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetGuideline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1116477"></a>

## UAssetGuideline::IsPostLoadThreadSafe

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 47 · function

```
bool UAssetGuideline::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-1116478"></a>

## UAssetGuideline::PostLoad

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 52 · function

```
void UAssetGuideline::PostLoad()
```

AST · строки 52–265

```
54 Вызывает Super::PostLoad()
58 Если (!FSlateApplicationBase::IsInitialized())
60   Завершает вызов без значения
63 Объявляет — static TArray<FName> TestedGuidelines;
64 Если (TestedGuidelines.Contains(GuidelineName))
66   Завершает вызов без значения
68 Вызывает TestedGuidelines.AddUnique(GuidelineName)
70 Объявляет — FString NeededPlugins;
71 Объявляет — TArray<FString> IncorrectPlugins;
72 Перебор — for (const FString& Plugin : Plugins)
74   Объявляет — TSharedPtr<IPlugin> NeededPlugin = IPluginManager::Get().FindPlugin(Plugin);
75   Если (NeededPlugin.IsValid())
77     Если (!NeededPlugin->IsEnabled())
79       Обновляет NeededPlugins операцией += с NeededPlugin->GetFriendlyName() + "\n"
80       Вызывает IncorrectPlugins.Add(Plugin)
83   Иначе
85     Обновляет NeededPlugins операцией += с Plugin + "\n"
85     Операция — ;
86     Вызывает IncorrectPlugins.Add(Plugin)
90 Объявляет — FString NeededProjectSettings;
91 Объявляет — TArray<FIniStringValue> IncorrectProjectSettings;
92 Перебор — for (const FIniStringValue& ProjectSetting : ProjectSettings)
94   Если (IConsoleManager::Get().FindConsoleVariable(*ProjectSetting.Key))
96     Объявляет — FString Branch = ProjectSetting.Branch;
99     Если (!Branch.IsEmpty() || TryDetectIniBranchFromFilename(ProjectSetting.Filename, Branch))
102       Объявляет — FString CurrentIniValue;
103       Если (GConfig->GetString(*ProjectSetting.Section, *ProjectSetting.Key, CurrentIniValue, Branch))
105         Если (CurrentIniValue != ProjectSetting.Value)
107           Обновляет NeededProjectSettings операцией += с FString::Printf(TEXT("[%s] %s = %s\n"), *ProjectSetting.Section, *ProjectSetting.Key, *ProjectSetting.Value)
108           Вызывает IncorrectProjectSettings.Add(ProjectSetting)
111         Переходит к следующей итерации — continue;
116     Объявляет — FString CurrentIniValue;
117     Объявляет — FString FilenamePath = FConfigCacheIni::NormalizeConfigIniPath(FPaths::ProjectDir() + ProjectSetting.Filename);
118     Если (GConfig->GetString(*ProjectSetting.Section, *ProjectSetting.Key, CurrentIniValue, FilenamePath))
120       Если (CurrentIniValue != ProjectSetting.Value)
122         Обновляет NeededProjectSettings операцией += с FString::Printf(TEXT("[%s]  %s = %s\n"), *ProjectSetting.Section, *ProjectSetting.Key, *ProjectSetting.Value)
123         Вызывает IncorrectProjectSettings.Add(ProjectSetting)
126     Иначе
128       Обновляет NeededProjectSettings операцией += с FString::Printf(TEXT("[%s]  %s = %s\n"), *ProjectSetting.Section, *ProjectSetting.Key, *ProjectSetting.Value)
129       Вызывает IncorrectProjectSettings.Add(ProjectSetting)
134 Если (!NeededPlugins.IsEmpty() || !NeededProjectSettings.IsEmpty())
136   Объявляет — FText SubText;
137   Объявляет — FText TitleText;
139   Объявляет — FText AssetName = FText::AsCultureInvariant(GetPackage() ? GetPackage()->GetFName().ToString() : GetFName().ToString());
141   Объявляет — FText MissingPlugins = NeededPlugins.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("MissingPlugins", "Needed Plugins:\n{0}"), FText::AsCultureInvariant(NeededPlugins));
142   Объявляет — FText PluginWarning = NeededPlugins.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("PluginWarning", "Asset '{0}' needs the plugins listed above. Related assets may not display properly.\nAttemping to save this asset or related assets may result in irreversible modification due to missing plugins."), AssetName);
144   Объявляет — FText MissingProjectSettings = NeededProjectSettings.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("MissingProjectSettings", "Needed project settings: \n{0}"), FText::AsCultureInvariant(NeededProjectSettings));
145   Объявляет — FText ProjectSettingWarning = NeededProjectSettings.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("ProjectSettingWarning", "Asset '{0}' needs the project settings listed above. Related assets may not display properly."), AssetName);
147   Объявляет — FFormatNamedArguments SubTextArgs;
148   Вызывает SubTextArgs.Add("PluginSubText", NeededPlugins.IsEmpty() ? FText::GetEmpty() : FText::Format(FText::AsCultureInvariant("{0}{1}\n"), MissingPlugins, PluginWarning))
149   Вызывает SubTextArgs.Add("ProjectSettingSubText", NeededProjectSettings.IsEmpty() ? FText::GetEmpty() : FText::Format(FText::AsCultureInvariant("{0}{1}\n"), MissingProjectSettings, ProjectSettingWarning))
150   Записывает в SubText значение FText::Format(LOCTEXT("SubText", "{PluginSubText}{ProjectSettingSubText}"), SubTextArgs)
152   Объявляет — FText NeedPlugins = LOCTEXT("NeedPlugins", "Missing Plugins!");
153   Объявляет — FText NeedProjectSettings = LOCTEXT("NeedProjectSettings", "Missing Project Settings!");
154   Объявляет — FText NeedBothGuidelines = LOCTEXT("NeedBothGuidelines", "Missing Plugins & Project Settings!");
155   Записывает в TitleText значение !NeededPlugins.IsEmpty() && !NeededProjectSettings.IsEmpty() ? NeedBothGuidelines : !NeededPlugins.IsEmpty() ? NeedPlugins : NeedProjectSettings
158   Если (!bAssetGuidelinesEnabled)
160     Вызывает UE_LOGF(LogAssetGuideline, Warning, "%ls %ls", *TitleText.ToString(), *SubText.ToString())
161     Завершает вызов без значения
164   Объявляет — auto WarningHyperLink = [](bool NeedPluginLink, bool NeedProjectSettingLink) { if (NeedProjectSettingLink) { FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings")); } if (NeedPluginLink) { FGlobalTabmanager::Get()->TryInvokeTab(FName("PluginsEditor")); } };
178   Объявляет — TPromise<TWeakPtr<SNotificationItem>> TextNotificationPromise;
179   Объявляет — TPromise<TWeakPtr<SNotificationItem>> HyperlinkNotificationPromise;
180   Объявляет — auto GetTextFromState = [NotificationFuture = TextNotificationPromise.GetFuture().Share(), SubText]() { SNotificationItem::ECompletionState State = SNotificationItem::CS_None; if (TSharedPtr<SNotificationItem> Notification = NotificationFuture.Get().Pin()) { State = Notification->GetCompletionState(); } switch (State) { case SNotificationItem::CS_Success: return LOCTEXT("RestartNeeded", "Plugins & project settings updated, but will be out of sync until restart."); case SNotificationItem::CS_Fail: return LOCTEXT("ChangeFailure", "Failed to change plugins & project settings."); } return SubText; };
197   Объявляет — FText HyperlinkText = FText::GetEmpty();
198   Если (!NeededPlugins.IsEmpty())
200     Записывает в HyperlinkText значение LOCTEXT("PluginHyperlinkText", "Open Plugin Browser")
202   Иначе
202     Если (!NeededProjectSettings.IsEmpty())
204       Записывает в HyperlinkText значение LOCTEXT("ProjectSettingsHyperlinkText", "Open Project Settings")
208   Объявляет — auto GetHyperlinkTextFromState = [NotificationFuture = HyperlinkNotificationPromise.GetFuture().Share(), HyperlinkText]() { SNotificationItem::ECompletionState State = SNotificationItem::CS_None; if (TSharedPtr<SNotificationItem> Notification = NotificationFuture.Get().Pin()) { State = Notification->GetCompletionState(); } // Make hyperlink text on success or fail empty, so that the box auto-resizes correctly. switch (State) { case SNotificationItem::CS_Success: return FText::GetEmpty(); case SNotificationItem::CS_Fail: return FText::GetEmpty(); } return HyperlinkText; };
227   Объявляет — FNotificationInfo Info(TitleText);
228   Записывает в Info.bFireAndForget значение false
229   Записывает в Info.FadeOutDuration значение 0.0f
230   Записывает в Info.ExpireDuration значение 0.0f
231   Записывает в Info.WidthOverride значение FOptionalSize()
232   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("GuidelineEnableMissing", "Enable Missing"), LOCTEXT("GuidelineEnableMissingTT", "Attempt to automatically set missing plugins / project settings"), FSimpleDelegate::CreateUObject(this, &UAssetGuideline::EnableMissingGuidelines, IncorrectPlugins, IncorrectProjectSettings), SNotificationItem::CS_None))
238   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("GuidelineDismiss", "Dismiss"), LOCTEXT("GuidelineDismissTT", "Dismiss this notification."), FSimpleDelegate::CreateUObject(this, &UAssetGuideline::DismissNotifications), SNotificationItem::CS_None))
244   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("GuidelineRemove", "Remove Guideline"), LOCTEXT("GuidelineRemoveTT", "Remove guideline from this asset. Preventing this notifcation from showing up again."), FSimpleDelegate::CreateUObject(this, &UAssetGuideline::RemoveAssetGuideline), SNotificationItem::CS_None))
250   Записывает в Info.Text значение TitleText
251   Записывает в Info.SubText значение MakeAttributeLambda(GetTextFromState)
253   Записывает в Info.HyperlinkText значение MakeAttributeLambda(GetHyperlinkTextFromState)
254   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda(WarningHyperLink, !NeededPlugins.IsEmpty(), !NeededProjectSettings.IsEmpty())
257   Записывает в NotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
258   Если (TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin())
260     Вызывает TextNotificationPromise.SetValue(NotificationPtr)
261     Вызывает HyperlinkNotificationPromise.SetValue(NotificationPtr)
262     Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
```

<a id="sym-1116479"></a>

## UAssetGuideline::PostLoad::__anonaea39c8b0102

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 165 · function

```
UAssetGuideline::PostLoad::__anonaea39c8b0102(bool NeedPluginLink, bool NeedProjectSettingLink)
```

Лямбда AST · строки 165–175

```
164 Захват лямбды — []
166 Если (NeedProjectSettingLink)
168   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings"))
171 Если (NeedPluginLink)
173   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("PluginsEditor"))
```

<a id="sym-1116480"></a>

## UAssetGuideline::PostLoad::__anonaea39c8b0202

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 181 · function

```
UAssetGuideline::PostLoad::__anonaea39c8b0202()
```

Лямбда AST · строки 181–195

```
180 Захват лямбды — [NotificationFuture = TextNotificationPromise.GetFuture().Share(), SubText]
182 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_None;
183 Если (TSharedPtr<SNotificationItem> Notification = NotificationFuture.Get().Pin())
185   Записывает в State значение Notification->GetCompletionState()
188 Выбор ветви — switch (State)
190   Ветка SNotificationItem::CS_Success
190     Возвращает LOCTEXT("RestartNeeded", "Plugins & project settings updated, but will be out of sync until restart.")
191   Ветка SNotificationItem::CS_Fail
191     Возвращает LOCTEXT("ChangeFailure", "Failed to change plugins & project settings.")
194 Возвращает SubText
```

<a id="sym-1116481"></a>

## UAssetGuideline::PostLoad::__anonaea39c8b0302

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 209 · function

```
UAssetGuideline::PostLoad::__anonaea39c8b0302()
```

Лямбда AST · строки 209–224

```
208 Захват лямбды — [NotificationFuture = HyperlinkNotificationPromise.GetFuture().Share(), HyperlinkText]
210 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_None;
211 Если (TSharedPtr<SNotificationItem> Notification = NotificationFuture.Get().Pin())
213   Записывает в State значение Notification->GetCompletionState()
217 Выбор ветви — switch (State)
219   Ветка SNotificationItem::CS_Success
219     Возвращает FText::GetEmpty()
220   Ветка SNotificationItem::CS_Fail
220     Возвращает FText::GetEmpty()
223 Возвращает HyperlinkText
```

<a id="sym-1116482"></a>

## UAssetGuideline::BeginDestroy

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 267 · function

```
void UAssetGuideline::BeginDestroy()
```

AST · строки 267–272

```
269 Вызывает DismissNotifications()
271 Вызывает Super::BeginDestroy()
```

<a id="sym-1116483"></a>

## UAssetGuideline::TryDetectIniBranchFromFilename

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 274 · function

```
bool UAssetGuideline::TryDetectIniBranchFromFilename(const FString & Filename,FString & OutIniBranch)
```

AST · строки 274–292

```
276 Объявляет — const FRegexPattern DefaultPathPattern(TEXT("^/?Config/Default(\\w+)\\.ini$"), ERegexPatternFlags::CaseInsensitive);
277 Объявляет — FRegexMatcher Matcher(DefaultPathPattern, Filename);
278 Если (Matcher.FindNext())
280   Записывает в OutIniBranch значение Matcher.GetCaptureGroup(1)
282   Вызывает check(!OutIniBranch.IsEmpty())
284   Вызывает UE_LOGFMT(LogAssetGuideline, Log, "Detected ini branch name {Branch} from filename {Filename}", OutIniBranch, Filename)
285   Возвращает true
287 Иначе
289   Вызывает UE_LOGFMT(LogAssetGuideline, Error, "Failed to detect ini branch name from filename {Filename}. Please specify the ini branch explicitly in the asset guideline.", Filename)
290   Возвращает false
```

<a id="sym-1116484"></a>

## UAssetGuideline::EnableMissingGuidelines

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 294 · function

```
void UAssetGuideline::EnableMissingGuidelines(TArray<FString> IncorrectPlugins,TArray<FIniStringValue> IncorrectProjectSettings)
```

AST · строки 294–400

```
296 Если (TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin())
298   Объявляет — bool bSuccess = true;
300   Если (IncorrectPlugins.Num() > 0)
302     Вызывает FGameProjectGenerationModule::Get().TryMakeProjectFileWriteable(FPaths::GetProjectFilePath())
303     Записывает в bSuccess значение !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FPaths::GetProjectFilePath())
306   Если (bSuccess)
308     Перебор — for (const FString& IncorrectPlugin : IncorrectPlugins)
310       Объявляет — FText FailMessage;
311       Объявляет — bool bPluginEnabled = IProjectManager::Get().SetPluginEnabled(IncorrectPlugin, true, FailMessage);
313       Если (bPluginEnabled && IProjectManager::Get().IsCurrentProjectDirty())
315         Записывает в bPluginEnabled значение IProjectManager::Get().SaveCurrentProjectToDisk(FailMessage)
318       Если (!bPluginEnabled)
320         Записывает в bSuccess значение false
321         Выходит из ближайшего цикла или switch — break;
326   Объявляет — TSet<FString> ConfigFilesToFlush;
327   Если (bSuccess)
329     Перебор — for (const FIniStringValue& IncorrectProjectSetting : IncorrectProjectSettings)
331       Объявляет — FString Branch = IncorrectProjectSetting.Branch;
332       Если (Branch.Len() == 0 && !TryDetectIniBranchFromFilename(IncorrectProjectSetting.Filename, Branch))
336         Записывает в bSuccess значение false
337         Выходит из ближайшего цикла или switch — break;
340       Объявляет — const FString FilenamePath = FConfigCacheIni::NormalizeConfigIniPath(FPaths::ProjectDir() + IncorrectProjectSetting.Filename);
343       Вызывает FGameProjectGenerationModule::Get().TryMakeProjectFileWriteable(FilenamePath)
344       Если (FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FilenamePath))
346         Вызывает UE_LOGFMT(LogAssetGuideline, Error, "Failed to make {Filename} writeable", IncorrectProjectSetting.Filename)
348         Записывает в bSuccess значение false
349         Выходит из ближайшего цикла или switch — break;
353       Вызывает GConfig->Flush(false, Branch)
356       Объявляет — FConfigCacheIni Config(EConfigCacheType::Temporary);
359       Объявляет — FConfigFile& NewFile = Config.Add(FilenamePath, FConfigFile());
362       Вызывает NewFile.SetString(*IncorrectProjectSetting.Section, *IncorrectProjectSetting.Key, *IncorrectProjectSetting.Value)
363       Если (!NewFile.UpdateSinglePropertyInSection(*FilenamePath, *IncorrectProjectSetting.Key, *IncorrectProjectSetting.Section))
365         Вызывает UE_LOGFMT(LogAssetGuideline, Error, "Failed to write ini file {Filename}", FilenamePath)
367         Записывает в bSuccess значение false
368         Выходит из ближайшего цикла или switch — break;
372       Объявляет — FConfigContext Context = FConfigContext::ForceReloadIntoGConfig();
374       Записывает в Context.bWriteDestIni значение false
375       Если (!Context.Load(*Branch))
377         Вызывает UE_LOGFMT(LogAssetGuideline, Error, "Failed to reload ini branch {Branch}", Branch)
379         Записывает в bSuccess значение false
380         Выходит из ближайшего цикла или switch — break;
385   Если (bSuccess)
387     Объявляет — auto ShowRestartPrompt = []() { FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired(); };
392     Объявляет — FTimerHandle NotificationFadeTimer;
393     Вызывает GEditor->GetTimerManager()->SetTimer(NotificationFadeTimer, FTimerDelegate::CreateLambda(ShowRestartPrompt), 3.0f, false)
396   Вызывает NotificationPin->SetCompletionState(bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
397   Вызывает NotificationPin->ExpireAndFadeout()
398   Вызывает NotificationPtr.Reset()
```

<a id="sym-1116485"></a>

## UAssetGuideline::EnableMissingGuidelines::__anonaea39c8b0402

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 388 · function

```
UAssetGuideline::EnableMissingGuidelines::__anonaea39c8b0402()
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — []
389 Вызывает FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired()
```

<a id="sym-1116486"></a>

## UAssetGuideline::DismissNotifications

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 402 · function

```
void UAssetGuideline::DismissNotifications()
```

AST · строки 402–410

```
404 Если (TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin())
406   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
407   Вызывает NotificationPin->ExpireAndFadeout()
408   Вызывает NotificationPtr.Reset()
```

<a id="sym-1116487"></a>

## UAssetGuideline::RemoveAssetGuideline

Source/Editor/UnrealEd/Private/AssetGuideline.cpp, строка 412 · function

```
void UAssetGuideline::RemoveAssetGuideline()
```

AST · строки 412–425

```
414 Если (TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin())
416   Если (IInterface_AssetUserData* UserDataOuter = Cast<IInterface_AssetUserData>(GetOuter()))
418     Вызывает UserDataOuter->RemoveUserDataOfClass(UAssetGuideline::StaticClass())
419     Вызывает GetOuter()->MarkPackageDirty()
421   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
422   Вызывает NotificationPin->ExpireAndFadeout()
423   Вызывает NotificationPtr.Reset()
```

<a id="sym-1116488"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/AssetImportTask.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetImportTask)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1116489"></a>

## UAssetImportTask::UAssetImportTask

Source/Editor/UnrealEd/Private/AssetImportTask.cpp, строка 9 · function

```
UAssetImportTask::UAssetImportTask()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-1116490"></a>

## UAssetImportTask::GetObjects

Source/Editor/UnrealEd/Private/AssetImportTask.cpp, строка 14 · function

```
const TArray<UObject * > & UAssetImportTask::GetObjects() const
```

Границы Ctags с фрагментами · строки 14–25

```
16 Если (AsyncResults.IsValid())
18   Вызывает AsyncResults->WaitUntilDone()
19   Возвращает AsyncResults->GetImportedObjects()
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ToRawPtrTArrayUnsafe(Result);
24 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1116491"></a>

## UAssetImportTask::IsAsyncImportComplete

Source/Editor/UnrealEd/Private/AssetImportTask.cpp, строка 27 · function

```
bool UAssetImportTask::IsAsyncImportComplete() const
```

AST · строки 27–30

```
29 Возвращает !AsyncResults.IsValid() || AsyncResults->GetStatus() == UE::Interchange::FImportResult::EStatus::Done
```

<a id="sym-1116492"></a>

## FAssetNotifications::SkeletonNeedsToBeSaved

Source/Editor/UnrealEd/Private/AssetNotifications.cpp, строка 10 · function

```
void FAssetNotifications::SkeletonNeedsToBeSaved(const USkeleton * Skeleton)
```

AST · строки 10–22

```
12 Объявляет — FFormatNamedArguments Args;
13 Вызывает Args.Add( TEXT("SkeletonName"), FText::FromString( Skeleton->GetName() ) )
14 Объявляет — FNotificationInfo Info( FText::Format( LOCTEXT("SkeletonNeedsToBeSaved", "Skeleton {SkeletonName} needs to be saved"), Args ) );
15 Записывает в Info.ExpireDuration значение 5.0f
16 Записывает в Info.bUseLargeFont значение false
17 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
18 Если ( Notification.IsValid() )
20   Вызывает Notification->SetCompletionState( SNotificationItem::CS_None )
```

<a id="sym-1116493"></a>

## FAssetNotifications::CannotEditCookedAsset

Source/Editor/UnrealEd/Private/AssetNotifications.cpp, строка 24 · function

```
void FAssetNotifications::CannotEditCookedAsset(const class UObject * Asset)
```

AST · строки 24–37

```
26 Объявляет — FFormatNamedArguments Args;
27 Вызывает Args.Add(TEXT("AssetName"), Asset ? FText::FromString(Asset->GetName()) : FText::GetEmpty())
28 Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("CannotEditCookedAsset", "Cannot edit cooked asset {AssetName}"), Args));
29 Записывает в Info.ExpireDuration значение 5.0f
30 Записывает в Info.bUseLargeFont значение false
31 Записывает в Info.bUseSuccessFailIcons значение true
32 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
33 Если (Notification.IsValid())
35   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-1116494"></a>

## FPendingPrivateAsset::FPendingPrivateAsset

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 11 · function

```
FPendingPrivateAsset::FPendingPrivateAsset(UObject * InObject,const EAssetAccessSpecifier InTargetAssetAccessSpecifier,UPackage * InOwningPackage)
```

AST · строки 11–25

```
12 Инициализирует — : Object(InObject) , OwningPackage(InOwningPackage) , TargetAssetAccessSpecifier(InTargetAssetAccessSpecifier) , bIsReferencedInMemoryByNonUndo(false) , bIsReferencedInMemoryByUndo(false) , bReferencesChecked(false)
19 Если (!OwningPackage)
21   Записывает в OwningPackage значение Object->GetPackage()
24 Записывает в OwningPackageMountPointName значение FPackageName::GetPackageMountPoint(OwningPackage->GetFName().ToString())
```

<a id="sym-1116495"></a>

## FPendingPrivateAsset::IsReferenceIllegal

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 27 · function

```
bool FPendingPrivateAsset::IsReferenceIllegal(const FName & InReference)
```

AST · строки 27–64

```
29 Объявляет — FString InReferenceString = InReference.ToString();
31 Если (InReferenceString.StartsWith(TEXT("/Engine/Transient")) || FPackageName::IsMemoryPackage(InReferenceString) || FPackageName::IsTempPackage(InReferenceString))
34   Возвращает false
37 Объявляет — FName ReferenceMountPointName = FPackageName::GetPackageMountPoint(InReferenceString);
38 Если (ReferenceMountPointName.IsNone())
40   Возвращает false
43 Если (ReferenceMountPointName == OwningPackageMountPointName)
45   Возвращает false
48 Если (TargetAssetAccessSpecifier == EAssetAccessSpecifier::Private)
51   Возвращает true
53 Иначе
53   Если (TargetAssetAccessSpecifier == EAssetAccessSpecifier::EpicInternal)
55     Если (UE::AssetAccessRestrictions::IsPathAllowedToReferenceEpicInternalAssets.IsBound())
57       Возвращает UE::AssetAccessRestrictions::IsPathAllowedToReferenceEpicInternalAssets.Execute(FNameBuilder(ReferenceMountPointName).ToView())
60     Возвращает false
63 Возвращает true
```

<a id="sym-1116496"></a>

## FPendingPrivateAsset::CheckForIllegalReferences

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 66 · function

```
void FPendingPrivateAsset::CheckForIllegalReferences()
```

AST с фрагментами · строки 66–109

```
68 Если (bReferencesChecked)
70   Завершает вызов без значения
73 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPendingPrivateAsset::CheckForIllegalReferences)
74 Записывает в bReferencesChecked значение true
76 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
78 Вызывает AssetRegistryModule.Get().GetReferencers(OwningPackage->GetFName(), IllegalDiskReferences)
80 Вызывает IllegalDiskReferences.RemoveAll([this](const FName& Reference) { return !IsReferenceIllegal(Reference); })
85 Вызывает ObjectTools::GatherObjectReferencersForDeletion(Object, bIsReferencedInMemoryByNonUndo, bIsReferencedInMemoryByUndo, &IllegalMemoryReferences)
87 Вызывает IllegalMemoryReferences.ExternalReferences.RemoveAll([this](const FReferencerInformation& ReferenceInfo) { if (ReferenceInfo.Referencer->HasAnyFlags(RF_Transient)) { return true; } return !IsReferenceIllegal(ReferenceInfo.Referencer->GetPackage()->GetFName()); })
96 Вызывает IllegalMemoryReferences.InternalReferences.RemoveAll([this](const FReferencerInformation& ReferenceInfo) { if (ReferenceInfo.Referencer->HasAnyFlags(RF_Transient)) { return true; } return !IsReferenceIllegal(ReferenceInfo.Referencer->GetPackage()->GetFName()); })
105 Если (IllegalMemoryReferences.ExternalReferences.IsEmpty() && IllegalMemoryReferences.InternalReferences.IsEmpty())
107   Записывает в bIsReferencedInMemoryByNonUndo значение false
```

<a id="sym-1116497"></a>

## FPendingPrivateAsset::CheckForIllegalReferences::__anone592aa440102

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 81 · function

```
FPendingPrivateAsset::CheckForIllegalReferences::__anone592aa440102(const FName& Reference)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Возвращает !IsReferenceIllegal(Reference)
```

<a id="sym-1116498"></a>

## FPendingPrivateAsset::CheckForIllegalReferences::__anone592aa440202

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 88 · function

```
FPendingPrivateAsset::CheckForIllegalReferences::__anone592aa440202(const FReferencerInformation& ReferenceInfo)
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — [this]
89 Если (ReferenceInfo.Referencer->HasAnyFlags(RF_Transient))
91   Возвращает true
93 Возвращает !IsReferenceIllegal(ReferenceInfo.Referencer->GetPackage()->GetFName())
```

<a id="sym-1116499"></a>

## FPendingPrivateAsset::CheckForIllegalReferences::__anone592aa440302

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 97 · function

```
FPendingPrivateAsset::CheckForIllegalReferences::__anone592aa440302(const FReferencerInformation& ReferenceInfo)
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [this]
98 Если (ReferenceInfo.Referencer->HasAnyFlags(RF_Transient))
100   Возвращает true
102 Возвращает !IsReferenceIllegal(ReferenceInfo.Referencer->GetPackage()->GetFName())
```

<a id="sym-1116500"></a>

## FPendingPrivateAsset::DoPrivatize

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 111 · function

```
void FPendingPrivateAsset::DoPrivatize()
```

AST · строки 111–117

```
113 Если (OwningPackage->SetAssetAccessSpecifier(TargetAssetAccessSpecifier))
115   Вызывает Object->PostEditChange()
```

<a id="sym-1116501"></a>

## FAssetPrivatizeModel::FAssetPrivatizeModel

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 119 · function

```
FAssetPrivatizeModel::FAssetPrivatizeModel(const TArray<UObject * > & InObjectsToPrivatize,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

AST · строки 119–140

```
120 Инициализирует — : bIsAnythingReferencedInMemoryByNonUndo(false) , bIsAnythingReferencedInMemoryByUndo(false) , PendingPrivateIndex(0) , State(StartScanning) , ObjectsPrivatized(0) , TargetAssetAccessSpecifier(InAssetAccessSpecifier)
127 Объявляет — const EAssetAccessSpecifier TargetSpecifier = InAssetAccessSpecifier;
128 Перебор — for (UObject* ObjectToPrivatize : InObjectsToPrivatize)
130   Если (ObjectToPrivatize)
132     Объявляет — UPackage* ObjectPackage = ObjectToPrivatize->GetPackage();
134     Если (ObjectPackage && (ObjectPackage->GetAssetAccessSpecifier() != TargetSpecifier))
136       Вызывает AddObjectToPrivatize(ObjectToPrivatize, ObjectPackage)
```

<a id="sym-1116502"></a>

## FAssetPrivatizeModel::AddObjectToPrivatize

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 142 · function

```
void FAssetPrivatizeModel::AddObjectToPrivatize(UObject * InObject,UPackage * InOwningPackage)
```

AST · строки 142–155

```
144 Объявляет — bool NewPendingAsset = !PendingPrivateAssets.ContainsByPredicate([=](const TSharedPtr<FPendingPrivateAsset>& PendingPrivateAsset) { return PendingPrivateAsset->GetObject() == InObject; });
149 Если (NewPendingAsset)
151   Вызывает PendingPrivateAssets.Add(MakeShareable(new FPendingPrivateAsset(InObject, GetTargetAssetAccessSpecifier(), InOwningPackage)))
154 Вызывает SetState(StartScanning)
```

<a id="sym-1116503"></a>

## FAssetPrivatizeModel::AddObjectToPrivatize::__anone592aa440402

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 145 · function

```
FAssetPrivatizeModel::AddObjectToPrivatize::__anone592aa440402(const TSharedPtr<FPendingPrivateAsset>& PendingPrivateAsset)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [=]
146 Возвращает PendingPrivateAsset->GetObject() == InObject
```

<a id="sym-1116504"></a>

## FAssetPrivatizeModel::SetState

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 157 · function

```
void FAssetPrivatizeModel::SetState(EState NewState)
```

AST · строки 157–168

```
159 Если (State != NewState)
161   Записывает в State значение NewState
163   Если (StateChanged.IsBound())
165     Вызывает StateChanged.Broadcast(NewState)
```

<a id="sym-1116505"></a>

## FAssetPrivatizeModel::GetProgress

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 170 · function

```
float FAssetPrivatizeModel::GetProgress() const
```

AST · строки 170–173

```
172 Возвращает PendingPrivateIndex / (float)PendingPrivateAssets.Num()
```

<a id="sym-1116506"></a>

## FAssetPrivatizeModel::GetProgressText

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 175 · function

```
FText FAssetPrivatizeModel::GetProgressText() const
```

AST · строки 175–185

```
177 Если (PendingPrivateIndex < PendingPrivateAssets.Num())
179   Возвращает FText::FromString(PendingPrivateAssets[PendingPrivateIndex]->GetObject()->GetName())
181 Иначе
183   Возвращает LOCTEXT("Done", "Done!")
```

<a id="sym-1116507"></a>

## FAssetPrivatizeModel::CanPrivatize

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 187 · function

```
bool FAssetPrivatizeModel::CanPrivatize()
```

AST · строки 187–190

```
189 Возвращает !CanForcePrivatize()
```

<a id="sym-1116508"></a>

## FAssetPrivatizeModel::DoPrivatize

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 192 · function

```
bool FAssetPrivatizeModel::DoPrivatize()
```

AST · строки 192–206

```
194 Если (!CanPrivatize())
196   Возвращает false
199 Перебор — for (const TSharedPtr<FPendingPrivateAsset>& PendingPrivateAsset : PendingPrivateAssets)
201   Вызывает PendingPrivateAsset->DoPrivatize()
202   Операция — ObjectsPrivatized++
205 Возвращает true
```

<a id="sym-1116509"></a>

## FAssetPrivatizeModel::CanForcePrivatize

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 208 · function

```
bool FAssetPrivatizeModel::CanForcePrivatize()
```

AST · строки 208–211

```
210 Возвращает bIsAnythingReferencedInMemoryByNonUndo || bIsAnythingReferencedInMemoryByUndo || (IllegalOnDiskReferences.Num() > 0)
```

<a id="sym-1116510"></a>

## FAssetPrivatizeModel::DoForcePrivatize

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 213 · function

```
bool FAssetPrivatizeModel::DoForcePrivatize()
```

AST · строки 213–240

```
215 Объявляет — TArray<UObject*> ObjectsToPrivatize;
216 Вызывает ObjectsToPrivatize.Reserve(PendingPrivateAssets.Num())
218 Объявляет — TSet<UObject*> ObjectsToPrivatizeWithin;
219 Перебор — for (const TSharedPtr<FPendingPrivateAsset>& PendingPrivateAsset : PendingPrivateAssets)
221   Вызывает ObjectsToPrivatize.Add(PendingPrivateAsset->GetObject())
223   Объявляет — FReferencerInformationList& AssetIllegalReferencers = PendingPrivateAsset->IllegalMemoryReferences;
224   Перебор — for (FReferencerInformation& ExternalReference : AssetIllegalReferencers.ExternalReferences)
226     Вызывает ObjectsToPrivatizeWithin.Add(ExternalReference.Referencer)
229   Вызывает PendingPrivateAsset->DoPrivatize()
230   Операция — ObjectsPrivatized++
233 Если (!ObjectsToPrivatize.IsEmpty() && !ObjectsToPrivatizeWithin.IsEmpty())
236   Вызывает ObjectTools::ForceReplaceReferences(nullptr, ObjectsToPrivatize, ObjectsToPrivatizeWithin)
239 Возвращает true
```

<a id="sym-1116511"></a>

## FAssetPrivatizeModel::ScanForReferences

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 242 · function

```
void FAssetPrivatizeModel::ScanForReferences()
```

AST · строки 242–263

```
244 Объявляет — double StartTickSeconds = FPlatformTime::Seconds();
246 Цикл с условием — while (PendingPrivateIndex < PendingPrivateAssets.Num() && (FPlatformTime::Seconds() - StartTickSeconds) < MaxTickSeconds)
248   Объявляет — TSharedPtr<FPendingPrivateAsset>& PendingPrivateAsset = PendingPrivateAssets[PendingPrivateIndex];
250   Вызывает PendingPrivateAsset->CheckForIllegalReferences()
252   Вызывает IllegalOnDiskReferences.Append(PendingPrivateAsset->IllegalDiskReferences)
254   Обновляет bIsAnythingReferencedInMemoryByUndo операцией |= с PendingPrivateAsset->IsReferencedInMemoryByUndo()
255   Обновляет bIsAnythingReferencedInMemoryByNonUndo операцией |= с PendingPrivateAsset->IsReferencedInMemoryByNonUndo()
256   Операция — PendingPrivateIndex++
259 Если (PendingPrivateIndex >= PendingPrivateAssets.Num())
261   Вызывает SetState(Finished)
```

<a id="sym-1116512"></a>

## FAssetPrivatizeModel::Tick

Source/Editor/UnrealEd/Private/AssetPrivatizeModel.cpp, строка 265 · function

```
void FAssetPrivatizeModel::Tick(const float InDeltaTime)
```

AST · строки 265–286

```
267 Выбор ветви — switch (State)
269   Ветка Waiting
270     Выходит из ближайшего цикла или switch — break;
271   Ветка StartScanning
272     Записывает в IllegalOnDiskReferences значение TSet<FName>()
273     Записывает в bIsAnythingReferencedInMemoryByNonUndo значение false
274     Записывает в bIsAnythingReferencedInMemoryByUndo значение false
275     Записывает в PendingPrivateIndex значение 0
276     Вызывает SetState(Scanning)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка Scanning
279     Вызывает ScanForReferences()
280     Выходит из ближайшего цикла или switch — break;
281   Ветка Finished
282     Выходит из ближайшего цикла или switch — break;
283   Ветка default
284     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1116513"></a>

## IAssetReferenceFilter::IsCrossPluginReferenceAllowed

Source/Editor/UnrealEd/Private/AssetReferenceFilter.cpp, строка 8 · function

```
bool IAssetReferenceFilter::IsCrossPluginReferenceAllowed(const FAssetData & ReferencingAssetData,const FAssetData & ReferencedAssetData)
```

AST · строки 8–11

```
10 Возвращает OnIsCrossPluginReferenceAllowedDelegate.IsBound() ? OnIsCrossPluginReferenceAllowedDelegate.Execute(ReferencingAssetData, ReferencedAssetData) : false
```

<a id="sym-1116514"></a>

## AssetSelectionUtils::IsClassPlaceable

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 66 · function

```
bool AssetSelectionUtils::IsClassPlaceable(const UClass * Class)
```

AST · строки 66–73

```
68 Объявляет — const bool bIsAddable = Class && !(Class->HasAnyClassFlags(CLASS_NotPlaceable | CLASS_Deprecated | CLASS_Abstract)) && Class->IsChildOf( AActor::StaticClass() );
72 Возвращает bIsAddable
```

<a id="sym-1116515"></a>

## AssetSelectionUtils::IsChildBlueprintPlaceable

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 76 · function

```
bool AssetSelectionUtils::IsChildBlueprintPlaceable(const UClass * Class)
```

AST · строки 76–83

```
78 Объявляет — const bool bIsAddable = Class && !(Class->HasAnyClassFlags(CLASS_NotPlaceable | CLASS_Deprecated)) && Class->IsChildOf(AActor::StaticClass());
82 Возвращает bIsAddable
```

<a id="sym-1116516"></a>

## AssetSelectionUtils::GetSelectedAssets

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 85 · function

```
void AssetSelectionUtils::GetSelectedAssets(TArray<FAssetData> & OutSelectedAssets)
```

AST · строки 85–90

```
88 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
89 Вызывает ContentBrowserModule.Get().GetSelectedAssets(OutSelectedAssets)
```

<a id="sym-1116517"></a>

## AssetSelectionUtils::BuildSelectedActorInfo

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 92 · function

```
FSelectedActorInfo AssetSelectionUtils::BuildSelectedActorInfo(const TArray<AActor * > & SelectedActors)
```

AST · строки 92–349

```
94 Объявляет — FSelectedActorInfo ActorInfo;
95 Если ( SelectedActors.Num() > 0 )
98   Объявляет — AActor* FirstActor = SelectedActors[0];
100   Если ( FirstActor && !FirstActor->IsTemplate() )
102     Объявляет — UBrowseToAssetOverrideSubsystem* BrowseToAssetOverrideSubsystem = UBrowseToAssetOverrideSubsystem::Get();
104     Объявляет — UClass* FirstClass = FirstActor->GetClass();
105     Объявляет — UObject* FirstArchetype = FirstActor->GetArchetype();
107     Записывает в ActorInfo.bAllSelectedAreBrushes значение Cast< ABrush >( FirstActor ) != NULL
108     Записывает в ActorInfo.SelectionClass значение FirstClass
111     Цикл — for ( int32 ActorIndex = 0; ActorIndex < SelectedActors.Num(); ++ActorIndex )
113       Объявляет — AActor* CurrentActor = SelectedActors[ ActorIndex ];
115       Если ( !CurrentActor || CurrentActor->IsTemplate() )
117         Переходит к следующей итерации — continue;
120       Объявляет — ABrush* Brush = Cast< ABrush >( CurrentActor );
121       Если ( !Brush)
123         Записывает в ActorInfo.bAllSelectedAreBrushes значение false
125       Иначе
127         Если ( !ActorInfo.bHaveBuilderBrush )
129           Записывает в ActorInfo.bHaveBuilderBrush значение FActorEditorUtils::IsABuilderBrush(Brush)
131         Обновляет ActorInfo.bHaveBrush операцией |= с true
132         Обновляет ActorInfo.bHaveBSPBrush операцией |= с (!Brush->IsVolumeBrush())
133         Обновляет ActorInfo.bHaveVolume операцией |= с Brush->IsVolumeBrush()
136       Объявляет — UClass* CurrentClass = CurrentActor->GetClass();
137       Если ( FirstClass != CurrentClass )
139         Записывает в ActorInfo.bAllSelectedActorsOfSameType значение false
140         Записывает в ActorInfo.SelectionClass значение NULL
141         Записывает в FirstClass значение NULL
143       Иначе
145         Записывает в ActorInfo.SelectionClass значение CurrentActor->GetClass()
148       Операция — ++ActorInfo.NumSelected
150       Если ( ActorInfo.bAllSelectedActorsBelongToCurrentLevel )
152         Объявляет — const ULevel* ActorLevel = CurrentActor->GetLevel();
153         Если ( !ActorLevel || !ActorLevel->IsCurrentLevel() )
155           Записывает в ActorInfo.bAllSelectedActorsBelongToCurrentLevel значение false
159       Если ( ActorInfo.bAllSelectedActorsBelongToSameWorld )
161         Если ( !ActorInfo.SharedWorld )
163           Записывает в ActorInfo.SharedWorld значение CurrentActor->GetWorld()
164           Вызывает check(ActorInfo.SharedWorld)
166         Иначе
168           Если ( ActorInfo.SharedWorld != CurrentActor->GetWorld() )
170             Записывает в ActorInfo.bAllSelectedActorsBelongToCurrentLevel значение false
171             Записывает в ActorInfo.SharedWorld значение NULL
177       Если (CurrentActor->IsA(ALandscape::StaticClass()))
179         Объявляет — ALandscape* Landscape = CastChecked<ALandscape>(CurrentActor);
180         Если (!Landscape || !Landscape->HasAllComponent())
182           Если ( !ActorInfo.bAllSelectedActorsBelongToCurrentLevel )
184             Записывает в ActorInfo.bAllSelectedActorsBelongToCurrentLevel значение true
189       Если ( ActorInfo.bSelectedActorsBelongToSameLevel )
191         Объявляет — ULevel* ActorLevel = CurrentActor->GetLevel();
192         Если ( !ActorInfo.SharedLevel )
195           Записывает в ActorInfo.SharedLevel значение ActorLevel
197         Иначе
200           Если ( ActorInfo.SharedLevel != ActorLevel )
202             Записывает в ActorInfo.bSelectedActorsBelongToSameLevel значение false
203             Записывает в ActorInfo.SharedLevel значение NULL
209       Объявляет — AGroupActor* FoundGroup = Cast<AGroupActor>(CurrentActor);
210       Если (!FoundGroup)
212         Записывает в FoundGroup значение AGroupActor::GetParentForActor(CurrentActor)
214       Если ( FoundGroup )
216         Если ( !ActorInfo.bHaveSelectedSubGroup )
218           Записывает в ActorInfo.bHaveSelectedSubGroup значение AGroupActor::GetParentForActor(FoundGroup) != NULL
220         Если ( !ActorInfo.bHaveSelectedLockedGroup )
222           Записывает в ActorInfo.bHaveSelectedLockedGroup значение FoundGroup->IsLocked()
224         Если ( !ActorInfo.bHaveSelectedUnlockedGroup )
226           Объявляет — AGroupActor* FoundRoot = AGroupActor::GetRootForActor(CurrentActor);
227           Записывает в ActorInfo.bHaveSelectedUnlockedGroup значение !FoundGroup->IsLocked() || ( FoundRoot && !FoundRoot->IsLocked() )
230       Иначе
232         Операция — ++ActorInfo.NumSelectedUngroupedActors
235       Объявляет — USceneComponent* RootComp = CurrentActor->GetRootComponent();
236       Если (RootComp != nullptr && RootComp->GetAttachParent() != nullptr)
238         Записывает в ActorInfo.bHaveAttachedActor значение true
241       Перебор — for (UActorComponent* Component : CurrentActor->GetComponents())
243         Если (Component)
245           Если ( UStaticMeshComponent* SMComp = Cast<UStaticMeshComponent>(Component) )
247             Если ( SMComp->IsRegistered() )
249               Записывает в ActorInfo.bHaveStaticMeshComponent значение true
254           Объявляет — bool bIsExperimental, bIsEarlyAccess;
255           Объявляет — FString MostDerivedDevelopmentClassName;
256           Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(Component->GetClass(), bIsExperimental, bIsEarlyAccess, MostDerivedDevelopmentClassName)
258           Обновляет ActorInfo.bHaveExperimentalClass операцией |= с bIsExperimental
259           Обновляет ActorInfo.bHaveEarlyAccessClass операцией |= с bIsEarlyAccess
265       Объявляет — bool bIsExperimental, bIsEarlyAccess;
266       Объявляет — FString MostDerivedDevelopmentClassName;
267       Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(CurrentClass, bIsExperimental, bIsEarlyAccess, MostDerivedDevelopmentClassName)
269       Обновляет ActorInfo.bHaveExperimentalClass операцией |= с bIsExperimental
270       Обновляет ActorInfo.bHaveEarlyAccessClass операцией |= с bIsEarlyAccess
273       Если ( CurrentActor->IsA( ALight::StaticClass() ) )
275         Записывает в ActorInfo.bHaveLight значение true
278       Если ( CurrentActor->IsA( AStaticMeshActor::StaticClass() ) )
280         Записывает в ActorInfo.bHaveStaticMesh значение true
281         Объявляет — AStaticMeshActor* StaticMeshActor = CastChecked<AStaticMeshActor>( CurrentActor );
282         Если ( StaticMeshActor->GetStaticMeshComponent() )
284           Объявляет — UStaticMesh* StaticMesh = StaticMeshActor->GetStaticMeshComponent()->GetStaticMesh();
286           Обновляет ActorInfo.bAllSelectedStaticMeshesHaveCollisionModels операцией &= с ( (StaticMesh && StaticMesh->GetBodySetup()) ? true : false )
290       Если ( CurrentActor->IsA( ASkeletalMeshActor::StaticClass() ) )
292         Записывает в ActorInfo.bHaveSkeletalMesh значение true
295       Если ( CurrentActor->IsA( APawn::StaticClass() ) )
297         Записывает в ActorInfo.bHavePawn значение true
300       Если ( CurrentActor->IsA( AEmitter::StaticClass() ) )
302         Записывает в ActorInfo.bHaveEmitter значение true
305       Если ( CurrentActor->IsTemporarilyHiddenInEditor() )
307         Записывает в ActorInfo.bHaveHidden значение true
310       Если ( CurrentActor->IsA( ALandscapeProxy::StaticClass() ) )
312         Записывает в ActorInfo.bHaveLandscape значение true
316       Объявляет — AActor* EditorWorldActor = EditorUtilities::GetEditorWorldCounterpartActor( CurrentActor );
317       Если ( EditorWorldActor != NULL )
320         Операция — ++ActorInfo.NumSimulationChanges
323       Если (!ActorInfo.bHaveBrowseOverride && BrowseToAssetOverrideSubsystem && BrowseToAssetOverrideSubsystem->HasBrowseToAssetOverride(CurrentActor))
325         Записывает в ActorInfo.bHaveBrowseOverride значение true
329     Если ( ActorInfo.SelectionClass != NULL )
331       Записывает в ActorInfo.SelectionStr значение ActorInfo.SelectionClass->GetName()
333     Иначе
335       Записывает в ActorInfo.SelectionStr значение TEXT("Actor")
343 Если ( ActorInfo.SharedWorld == nullptr )
345   Записывает в ActorInfo.SharedWorld значение GWorld
348 Возвращает ActorInfo
```

<a id="sym-1116518"></a>

## AssetSelectionUtils::GetSelectedActorInfo

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 351 · function

```
FSelectedActorInfo AssetSelectionUtils::GetSelectedActorInfo()
```

AST · строки 351–356

```
353 Объявляет — TArray<AActor*> SelectedActors;
354 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>( SelectedActors )
355 Возвращает BuildSelectedActorInfo( SelectedActors )
```

<a id="sym-1116519"></a>

## AssetSelectionUtils::GetNumSelectedSurfaces

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 358 · function

```
int32 AssetSelectionUtils::GetNumSelectedSurfaces(UWorld * InWorld)
```

AST · строки 358–390

```
360 Объявляет — int32 NumSelectedSurfs = 0;
361 Объявляет — UWorld* World = InWorld;
362 Если ( !World )
364   Записывает в World значение GWorld
366 Если ( World )
368   Объявляет — const int32 NumLevels = World->GetNumLevels();
369   Цикл — for (int32 LevelIndex = 0; LevelIndex < NumLevels; LevelIndex++)
371     Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
372     Объявляет — UModel* Model = Level->Model;
373     Вызывает check(Model)
374     Объявляет — const int32 NumSurfaces = Model->Surfs.Num();
377     Цикл — for (int32 Surface = 0; Surface < NumSurfaces; ++Surface)
379       Объявляет — FBspSurf *Poly = &Model->Surfs[Surface];
381       Если (Poly->PolyFlags & PF_Selected)
383         Операция — ++NumSelectedSurfs
389 Возвращает NumSelectedSurfs
```

<a id="sym-1116520"></a>

## AssetSelectionUtils::IsAnySurfaceSelected

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 392 · function

```
bool AssetSelectionUtils::IsAnySurfaceSelected(UWorld * InWorld)
```

AST · строки 392–423

```
394 Объявляет — UWorld* World = InWorld;
395 Если (!World)
397   Записывает в World значение GWorld
399 Если (World)
401   Объявляет — const int32 NumLevels = World->GetNumLevels();
402   Цикл — for (int32 LevelIndex = 0; LevelIndex < NumLevels; LevelIndex++)
404     Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
405     Объявляет — UModel* Model = Level->Model;
406     Вызывает check(Model)
407     Объявляет — const int32 NumSurfaces = Model->Surfs.Num();
410     Цикл — for (int32 Surface = 0; Surface < NumSurfaces; ++Surface)
412       Объявляет — FBspSurf *Poly = &Model->Surfs[Surface];
414       Если (Poly->PolyFlags & PF_Selected)
416         Возвращает true
422 Возвращает false
```

<a id="sym-1116521"></a>

## AssetSelectionUtils::IsBuilderBrushSelected

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 425 · function

```
bool AssetSelectionUtils::IsBuilderBrushSelected()
```

AST · строки 425–440

```
427 Объявляет — bool bHasBuilderBrushSelected = false;
429 Цикл — for( FSelectionIterator SelectionIter = GEditor->GetSelectedActorIterator(); SelectionIter; ++SelectionIter )
431   Объявляет — AActor* Actor = Cast< AActor >(*SelectionIter);
432   Если ( Actor && FActorEditorUtils::IsABuilderBrush( Actor ) )
434     Записывает в bHasBuilderBrushSelected значение true
435     Выходит из ближайшего цикла или switch — break;
439 Возвращает bHasBuilderBrushSelected
```

<a id="sym-1116522"></a>

## ActorPlacementUtils::IsLevelValidForActorPlacement

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 445 · function

```
bool ActorPlacementUtils::IsLevelValidForActorPlacement(ULevel * InLevel,TArray<FTransform> & InActorTransforms)
```

AST · строки 445–534

```
447 Если (FLevelUtils::IsLevelLocked(InLevel))
449   Объявляет — FNotificationInfo Info(NSLOCTEXT("UnrealEd", "Error_OperationDisallowedOnLockedLevel", "The requested operation could not be completed because the level is locked."));
450   Записывает в Info.ExpireDuration значение 3.0f
451   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
452   Возвращает false
454 Если (InLevel && InLevel->OwningWorld && InLevel->OwningWorld->GetStreamingLevels().Num() == 0)
457   Возвращает true
459 Если (GIsRunningUnattendedScript)
462   Возвращает true
464 Если (InLevel && InLevel->GetPromptWhenAddingToLevelBeforeCheckout() && SourceControlHelpers::IsAvailable())
466   Объявляет — FString FileName = SourceControlHelpers::PackageFilename(InLevel->GetPathName());
468   Объявляет — FSourceControlStatePtr SCState = ISourceControlModule::Get().GetProvider().GetState(FileName, EStateCacheUsage::Use);
469   Если (!(SCState->IsCheckedOut() || SCState->IsAdded() || SCState->CanAdd() || SCState->IsUnknown()))
471     Если (EAppReturnType::Ok != FMessageDialog::Open(EAppMsgType::OkCancel, NSLOCTEXT("UnrealEd","LevelNotCheckedOutMsg", "This actor will be placed in a level that is in revision control but not currently checked out. Continue?"), NSLOCTEXT("UnrealEd", "LevelCheckout_Title", "Level Checkout Warning")))
473       Возвращает false
475     Иначе
477       Записывает в InLevel->bPromptWhenAddingToLevelBeforeCheckout значение false
481 Если (InLevel && InLevel->OwningWorld)
483   Объявляет — int32 LevelCount = InLevel->OwningWorld->GetStreamingLevels().Num();
484   Объявляет — int32 NumLockedLevels = 0;
486   Перебор — for (ULevelStreaming* StreamingLevel : InLevel->OwningWorld->GetStreamingLevels())
488     Операция — StreamingLevel->bLocked ? NumLockedLevels++ : 0
491   Если (LevelCount - NumLockedLevels == 1)
493     Возвращает true
496 Если (InLevel && InLevel->GetPromptWhenAddingToLevelOutsideBounds())
498   Объявляет — FBox CurrentLevelBounds(ForceInit);
499   Если (InLevel->LevelBoundsActor.IsValid())
501     Записывает в CurrentLevelBounds значение InLevel->LevelBoundsActor.Get()->GetComponentsBoundingBox()
503   Иначе
505     Записывает в CurrentLevelBounds значение ALevelBounds::CalculateLevelBounds(InLevel)
508   Объявляет — FVector BoundsExtent = CurrentLevelBounds.GetExtent();
509   Если (BoundsExtent.X < GetDefault<ULevelEditorMiscSettings>()->MinimumBoundsForCheckingSize.X && BoundsExtent.Y < GetDefault<ULevelEditorMiscSettings>()->MinimumBoundsForCheckingSize.Y && BoundsExtent.Z < GetDefault<ULevelEditorMiscSettings>()->MinimumBoundsForCheckingSize.Z)
513     Возвращает true
515   Записывает в CurrentLevelBounds значение CurrentLevelBounds.ExpandBy(BoundsExtent * (GetDefault<ULevelEditorMiscSettings>()->PercentageThresholdForPrompt / 100.0f))
516   Цикл — for (int32 ActorTransformIndex = 0; ActorTransformIndex < InActorTransforms.Num(); ++ActorTransformIndex)
518     Объявляет — FTransform ActorTransform = InActorTransforms[ActorTransformIndex];
519     Если (!CurrentLevelBounds.IsInsideOrOn(ActorTransform.GetLocation()))
521       Если (EAppReturnType::Ok != FMessageDialog::Open(EAppMsgType::OkCancel, NSLOCTEXT("UnrealEd", "LevelBoundsMsg", "The actor will be placed outside the bounds of the current level. Continue?"), NSLOCTEXT("UnrealEd", "ActorPlacement_Title", "Actor Placement Warning")))
523         Возвращает false
525       Иначе
527         Записывает в InLevel->bPromptWhenAddingToLevelOutsideBounds значение false
528         Выходит из ближайшего цикла или switch — break;
533 Возвращает true
```

<a id="sym-1116523"></a>

## AssetSelectionLocals::GetEditorSelectionSet

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 539 · function

```
UTypedElementSelectionSet * AssetSelectionLocals::GetEditorSelectionSet()
```

AST · строки 539–555

```
541 Если (!GEditor)
543   Возвращает nullptr
546 Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
548   Если (FEditorModeTools* ModeManager = LevelEditorSubsystem->GetLevelEditorModeManager())
550     Возвращает ModeManager->GetEditorSelectionSet()
554 Возвращает nullptr
```

<a id="sym-1116524"></a>

## AssetSelectionLocals::ForEachObjectInHandles

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 557 · function

```
void AssetSelectionLocals::ForEachObjectInHandles(TArray<FTypedElementHandle> Handles,TFunctionRef<void (UObject &)> Func)
```

AST · строки 557–575

```
559 Перебор — for (FTypedElementHandle Handle : Handles)
561   Объявляет — TTypedElement<ITypedElementObjectInterface> ObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(Handle);
562   Если (!ObjectInterface)
564     Переходит к следующей итерации — continue;
567   Объявляет — UObject* Object = ObjectInterface.GetObject();
568   Если (!Object)
570     Переходит к следующей итерации — continue;
573   Вызывает Func(*Object)
```

<a id="sym-1116525"></a>

## AssetSelectionLocals::PlaceAssetUsingFactory

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 580 · function

```
TArray<FTypedElementHandle> AssetSelectionLocals::PlaceAssetUsingFactory(UObject * Asset,TScriptInterface<IAssetFactoryInterface> Factory,bool bSelectResult=true,EObjectFlags ObjectFlags=RF_Transactional,const FName Name=NAME_None)
```

AST · строки 580–733

```
582 Объявляет — TArray<FTypedElementHandle> PlacedItems;
583 Если (!Factory)
585   Возвращает PlacedItems
591 Объявляет — UActorFactory* ActorFactory = Cast<UActorFactory>(Factory.GetObject());
592 Объявляет — AActor* NewActorTemplate = ActorFactory ? ActorFactory->GetDefaultActor(Asset) : nullptr;
594 Объявляет — UWorld* OldWorld = nullptr;
597 Если (GIsEditor && GEditor->PlayWorld && !GIsPlayInEditorWorld)
599   Записывает в OldWorld значение SetPlayInEditorWorld(GEditor->PlayWorld)
603 Если (NewActorTemplate && NewActorTemplate->IsA(ABrush::StaticClass()) && GWorld->GetDefaultBrush() != nullptr)
605   Записывает в NewActorTemplate значение GWorld->GetDefaultBrush()
609 Объявляет — const FSnappedPositioningData PositioningData = FSnappedPositioningData(GCurrentLevelEditingViewportClient, GEditor->ClickLocation, GEditor->ClickPlane) .UseFactory(ActorFactory) .UsePlacementExtent(NewActorTemplate ? NewActorTemplate->GetPlacementExtent() : FVector3d::Zero());
613 Объявляет — FTransform ActorTransform = FActorPositioning::GetSnappedSurfaceAlignedTransform(PositioningData);
615 Если (NewActorTemplate && GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled)
621   Если (auto* RootComponent = NewActorTemplate->GetRootComponent())
623     Вызывает RootComponent->UpdateComponentToWorld()
626   Объявляет — FVector OrigActorScale3D = ActorTransform.GetScale3D();
627   Записывает в ActorTransform значение NewActorTemplate->GetTransform().Inverse() * ActorTransform
628   Вызывает ActorTransform.SetScale3D(OrigActorScale3D)
632 Объявляет — bool bClearImmediately = !GCurrentLevelEditingViewportClient || !GCurrentLevelEditingViewportClient->IsRealtime();
633 Вызывает FSnappingUtils::ClearSnappingHelpers(bClearImmediately)
635 Объявляет — ULevel* DesiredLevel = GWorld->GetCurrentLevel();
637 Объявляет — bool bShouldSpawnObject = true;
639 Если ((ObjectFlags & RF_Transactional) != 0)
641   Объявляет — TArray<FTransform> SpawningActorTransforms;
642   Вызывает SpawningActorTransforms.Add(ActorTransform)
645   Записывает в bShouldSpawnObject значение ActorPlacementUtils::IsLevelValidForActorPlacement(DesiredLevel, SpawningActorTransforms)
648 Если (bShouldSpawnObject)
650   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "PlaceObject", "Place Object"), (ObjectFlags & RF_Transactional) != 0);
653   Объявляет — UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>();
654   Если (PlacementSubsystem)
656     Объявляет — FAssetPlacementInfo PlacementInfo;
657     Записывает в PlacementInfo.AssetToPlace значение FAssetData(Asset)
658     Записывает в PlacementInfo.PreferredLevel значение DesiredLevel
659     Записывает в PlacementInfo.NameOverride значение Name
660     Записывает в PlacementInfo.FinalizedTransform значение ActorTransform
661     Записывает в PlacementInfo.FactoryOverride значение Factory
663     Объявляет — FPlacementOptions PlacementOptions;
664     Записывает в PlacementOptions.bIsCreatingPreviewElements значение FLevelEditorViewportClient::IsDroppingPreviewActor()
666     Записывает в PlacedItems значение PlacementSubsystem->PlaceAsset(PlacementInfo, PlacementOptions)
668     Вызывает ForEachObjectInHandles(PlacedItems, [ObjectFlags](UObject& PlacedObject) { PlacedObject.SetFlags(ObjectFlags); })
677   Если (!PlacedItems.Num() && ActorFactory)
679     Объявляет — FActorSpawnParameters SpawnParams;
680     Записывает в SpawnParams.ObjectFlags значение ObjectFlags
681     Записывает в SpawnParams.Name значение Name
682     Записывает в SpawnParams.bTemporaryEditorActor значение FLevelEditorViewportClient::IsDroppingPreviewActor()
684     Если (AActor* PlacedActor = ActorFactory->CreateActor(Asset, DesiredLevel, ActorTransform, SpawnParams))
686       Объявляет — FTypedElementHandle Handle = UEngineElementsLibrary::AcquireEditorActorElementHandle(PlacedActor);
687       Если (ensure(Handle))
689         Вызывает PlacedItems.Add(Handle)
695 Если (PlacedItems.Num())
697   Если (bSelectResult)
701     Вызывает GEditor->SelectNone(false, true)
703     Объявляет — UTypedElementSelectionSet* SelectionSet = GetEditorSelectionSet();
704     Если (ensure(SelectionSet))
706       Объявляет — FTypedElementSelectionOptions SelectionOptions;
707       Вызывает SelectionSet->SelectElements(PlacedItems, SelectionOptions)
711   Вызывает ForEachObjectInHandles(PlacedItems, [](UObject& PlacedObject) { if (AActor* Actor = Cast<AActor>(&PlacedObject)) { Actor->InvalidateLightingCache(); } PlacedObject.PostEditChange(); PlacedObject.MarkPackageDirty(); })
722   Вызывает GEditor->RedrawLevelEditingViewports()
723   Вызывает ULevel::LevelDirtiedEvent.Broadcast()
727 Если (OldWorld)
729   Вызывает RestoreEditorWorld(OldWorld)
732 Возвращает PlacedItems
```

<a id="sym-1116526"></a>

## AssetSelectionLocals::PlaceAssetUsingFactory::__anon6810b39b0102

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 669 · function

```
AssetSelectionLocals::PlaceAssetUsingFactory::__anon6810b39b0102(UObject& PlacedObject)
```

Лямбда AST · строки 669–671

```
668 Захват лямбды — [ObjectFlags]
670 Вызывает PlacedObject.SetFlags(ObjectFlags)
```

<a id="sym-1116527"></a>

## AssetSelectionLocals::PlaceAssetUsingFactory::__anon6810b39b0202

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 712 · function

```
AssetSelectionLocals::PlaceAssetUsingFactory::__anon6810b39b0202(UObject& PlacedObject)
```

Лямбда AST · строки 712–720

```
711 Захват лямбды — []
713 Если (AActor* Actor = Cast<AActor>(&PlacedObject))
715   Вызывает Actor->InvalidateLightingCache()
718 Вызывает PlacedObject.PostEditChange()
719 Вызывает PlacedObject.MarkPackageDirty()
```

<a id="sym-1116528"></a>

## AssetSelectionLocals::GetActorFromTypedElementHandles

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 739 · function

```
AActor * AssetSelectionLocals::GetActorFromTypedElementHandles(const TArray<FTypedElementHandle> & Handles)
```

AST · строки 739–755

```
741 Перебор — for (const FTypedElementHandle& Handle : Handles)
743   Объявляет — TTypedElement<ITypedElementObjectInterface> ObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(Handle);
744   Если (!ObjectInterface)
746     Переходит к следующей итерации — continue;
749   Если (AActor* Actor = ObjectInterface.GetObjectAs<AActor>())
751     Возвращает Actor
754 Возвращает nullptr
```

<a id="sym-1116529"></a>

## AssetUtil::ExtractAssetDataFromDrag

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 761 · function

```
TArray<FAssetData> AssetUtil::ExtractAssetDataFromDrag(const FDragDropEvent & DragDropEvent)
```

AST · строки 761–764

```
763 Возвращает ExtractAssetDataFromDrag(DragDropEvent.GetOperation())
```

<a id="sym-1116530"></a>

## AssetUtil::ExtractAssetDataFromDrag

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 766 · function

```
TArray<FAssetData> AssetUtil::ExtractAssetDataFromDrag(const TSharedPtr<const FDragDropOperation> & Operation)
```

AST · строки 766–831

```
768 Объявляет — TArray<FAssetData> DroppedAssetData;
770 Если (!Operation.IsValid())
772   Возвращает DroppedAssetData
775 Если (Operation->IsOfType<FExternalDragOperation>())
777   Объявляет — TSharedPtr<const FExternalDragOperation> DragDropOp = StaticCastSharedPtr<const FExternalDragOperation>(Operation);
778   Если (DragDropOp->HasText())
780     Объявляет — TArray<FString> DroppedAssetStrings;
781     Объявляет — const TCHAR AssetDelimiter[] = { AssetMarshalDefs::AssetDelimiter, TEXT('\0') };
782     Вызывает DragDropOp->GetText().ParseIntoArray(DroppedAssetStrings, AssetDelimiter, true)
784     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
785     Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
787     Перебор — for (const FString& DroppedAssetString : DroppedAssetStrings)
789       Если (DroppedAssetString.Len() < NAME_SIZE && FName::IsValidXName(DroppedAssetString, INVALID_OBJECTPATH_CHARACTERS))
791         Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(DroppedAssetString));
792         Если (AssetData.IsValid())
794           Вызывает DroppedAssetData.Add(AssetData)
800 Иначе
800   Если (Operation->IsOfType<FCollectionDragDropOp>())
802     Объявляет — TSharedPtr<const FCollectionDragDropOp> DragDropOp = StaticCastSharedPtr<const FCollectionDragDropOp>(Operation);
803     Вызывает DroppedAssetData.Append(DragDropOp->GetAssets())
805   Иначе
805     Если (Operation->IsOfType<FAssetDragDropOp>())
807       Объявляет — TSharedPtr<const FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<const FAssetDragDropOp>(Operation);
809       Если (!DragDropOp->RefreshedAssetData.IsSet())
811         Объявляет — TArray<FAssetData> Refreshed;
812         Если (IAssetRegistry* Registry = IAssetRegistry::Get())
814           Перебор — for (const FAssetData& OriginalData : DragDropOp->GetAssets())
816             Объявляет — FAssetData RegistryData = Registry->GetAssetByObjectPath(OriginalData.GetSoftObjectPath());
817             Вызывает Refreshed.Add(RegistryData.IsValid() ? MoveTemp(RegistryData) : OriginalData)
820         Иначе
822           Записывает в Refreshed значение DragDropOp->GetAssets()
824         Записывает в DragDropOp->RefreshedAssetData значение MoveTemp(Refreshed)
827       Вызывает DroppedAssetData.Append(DragDropOp->RefreshedAssetData.GetValue())
830 Возвращает DroppedAssetData
```

<a id="sym-1116531"></a>

## AssetUtil::CanHandleAssetDrag

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 833 · function

```
FReply AssetUtil::CanHandleAssetDrag(const FDragDropEvent & DragDropEvent)
```

AST · строки 833–847

```
835 Объявляет — TArray<FAssetData> DroppedAssetData = ExtractAssetDataFromDrag(DragDropEvent);
836 Цикл — for ( auto AssetIt = DroppedAssetData.CreateConstIterator(); AssetIt; ++AssetIt )
838   Объявляет — const FAssetData& AssetData = *AssetIt;
840   Если ( AssetData.IsValid() && FComponentAssetBrokerage::GetPrimaryComponentForAsset( AssetData.GetClass() ) )
842     Возвращает FReply::Handled()
846 Возвращает FReply::Unhandled()
```

<a id="sym-1116532"></a>

## FActorFactoryAssetProxy::GenerateActorFactoryMenuItems

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 856 · function

```
void FActorFactoryAssetProxy::GenerateActorFactoryMenuItems(const FAssetData & AssetData,TArray<FMenuItem> * OutMenuItems,bool ExcludeStandAloneFactories)
```

AST · строки 856–882

```
858 Объявляет — FText UnusedErrorMessage;
859 Объявляет — const FAssetData NoAssetData {};
860 Цикл — for ( int32 FactoryIdx = 0; FactoryIdx < GEditor->ActorFactories.Num(); FactoryIdx++ )
862   Объявляет — UActorFactory* Factory = GEditor->ActorFactories[FactoryIdx];
864   Объявляет — const bool FactoryWorksWithoutAsset = Factory->CanCreateActorFrom( NoAssetData, UnusedErrorMessage );
865   Объявляет — const bool FactoryWorksWithAsset = AssetData.IsValid() && Factory->CanCreateActorFrom( AssetData, UnusedErrorMessage );
866   Объявляет — const bool FactoryWorks = FactoryWorksWithAsset || FactoryWorksWithoutAsset;
868   Если ( FactoryWorks )
870     Объявляет — FMenuItem MenuItem = FMenuItem( Factory, NoAssetData );
871     Если ( FactoryWorksWithAsset )
873       Записывает в MenuItem значение FMenuItem( Factory, AssetData )
876     Если ( FactoryWorksWithAsset || ( !ExcludeStandAloneFactories && FactoryWorksWithoutAsset ) )
878       Вызывает OutMenuItems->Add( MenuItem )
```

<a id="sym-1116533"></a>

## FActorFactoryAssetProxy::GetFactoryForAsset

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 893 · function

```
UActorFactory * FActorFactoryAssetProxy::GetFactoryForAsset(const FAssetData & AssetData,bool bRequireValidObject)
```

AST · строки 893–908

```
895 Объявляет — UObject* Asset = NULL;
896 Объявляет — UClass* AssetClass = AssetData.GetClass();
898 Если ( AssetData.IsAssetLoaded() )
900   Записывает в Asset значение AssetData.GetAsset()
902 Иначе
902   Если ( !bRequireValidObject && AssetClass )
904     Записывает в Asset значение AssetClass->GetDefaultObject()
907 Возвращает FActorFactoryAssetProxy::GetFactoryForAssetObject( Asset )
```

<a id="sym-1116534"></a>

## FActorFactoryAssetProxy::GetFactoryForAssetObject

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 917 · function

```
UActorFactory * FActorFactoryAssetProxy::GetFactoryForAssetObject(UObject * AssetObj)
```

AST · строки 917–936

```
919 Объявляет — UActorFactory* Result = NULL;
922 Объявляет — const TArray< UActorFactory *>& ActorFactories = GEditor->ActorFactories;
923 Объявляет — FText UnusedErrorMessage;
924 Объявляет — FAssetData AssetData( AssetObj );
925 Цикл — for ( int32 FactoryIdx = 0; Result == NULL && FactoryIdx < ActorFactories.Num(); ++FactoryIdx )
927   Объявляет — UActorFactory* ActorFactory = ActorFactories[FactoryIdx];
929   Если ( ActorFactory->CanCreateActorFrom( AssetData, UnusedErrorMessage ) )
931     Записывает в Result значение ActorFactory
935 Возвращает Result
```

<a id="sym-1116535"></a>

## FActorFactoryAssetProxy::AddActorForAsset

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 938 · function

```
AActor * FActorFactoryAssetProxy::AddActorForAsset(UObject * AssetObj,bool bSelectActor,EObjectFlags ObjectFlags,UActorFactory * FactoryToUse,const FName Name)
```

AST · строки 938–955

```
941 Объявляет — UE::AssetPlacementUtil::FExtraPlaceAssetOptions Options;
942 Записывает в Options.bSelectOutput значение bSelectActor
943 Записывает в Options.ObjectFlags значение ObjectFlags
944 Записывает в Options.FactoryToUse значение FactoryToUse
945 Записывает в Options.Name значение Name
947 Объявляет — TArray<FTypedElementHandle> PlacedItems = UE::AssetPlacementUtil::PlaceAssetInCurrentLevel(AssetObj, Options);
949 Объявляет — AActor* Actor = AssetSelectionLocals::GetActorFromTypedElementHandles(PlacedItems);
951 Вызывает ensureMsgf(Actor || PlacedItems.Num() == 0, TEXT("FActorFactoryAssetProxy::AddActorForAsset produced an object, " "but not an actor. Use UE::AssetFactoryUtils::AddObjectForAssetToCurrentLevel instead to use the result."))
954 Возвращает Actor
```

<a id="sym-1116536"></a>

## FActorFactoryAssetProxy::AddActorFromSelection

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 957 · function

```
AActor * FActorFactoryAssetProxy::AddActorFromSelection(UClass * ActorClass,const FVector * ActorLocation,bool SelectActor,EObjectFlags ObjectFlags,UActorFactory * ActorFactory,const FName Name)
```

AST · строки 957–988

```
959 Объявляет — using namespace AssetSelectionLocals;
961 Вызывает check( ActorClass != NULL )
963 Если ( !ActorFactory )
966   Записывает в ActorFactory значение GEditor->FindActorFactoryForActorClass( ActorClass )
969 Объявляет — AActor* Result = NULL;
970 Объявляет — FText ErrorMessage;
972 Если ( ActorFactory )
974   Объявляет — UObject* TargetObject = GEditor->GetSelectedObjects()->GetTop<UObject>();
976   Если ( TargetObject && ActorFactory->CanCreateActorFrom( FAssetData(TargetObject), ErrorMessage ) )
979     Объявляет — TArray<FTypedElementHandle> PlacedItems = PlaceAssetUsingFactory(TargetObject, ActorFactory, SelectActor, ObjectFlags);
980     Записывает в Result значение GetActorFromTypedElementHandles(PlacedItems)
982     Вызывает ensureMsgf(Result || PlacedItems.Num() == 0, TEXT("FActorFactoryAssetProxy::AddActorFromSelection produced a " "result, but not an actor."))
987 Возвращает Result
```

<a id="sym-1116537"></a>

## FActorFactoryAssetProxy::IsActorValidForMaterialApplication

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 997 · function

```
bool FActorFactoryAssetProxy::IsActorValidForMaterialApplication(AActor * TargetActor)
```

AST · строки 997–1018

```
999 Объявляет — bool bIsValid = false;
1005 Если ( TargetActor )
1007   Перебор — for (UActorComponent* Component : TargetActor->GetComponents())
1009     Если (Cast<UMeshComponent>(Component))
1011       Записывает в bIsValid значение true
1012       Выходит из ближайшего цикла или switch — break;
1017 Возвращает bIsValid
```

<a id="sym-1116538"></a>

## FActorFactoryAssetProxy::ApplyMaterialToActor

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 1028 · function

```
bool FActorFactoryAssetProxy::ApplyMaterialToActor(AActor * TargetActor,UMaterialInterface * MaterialToApply,int32 OptionalMaterialSlot)
```

AST · строки 1028–1086

```
1030 Объявляет — bool bResult = false;
1032 Если ( TargetActor != NULL && MaterialToApply != NULL )
1034   Объявляет — ALandscapeProxy* Landscape = Cast<ALandscapeProxy>(TargetActor);
1035   Если (Landscape != NULL)
1037     Объявляет — FProperty* MaterialProperty = FindFProperty<FProperty>(ALandscapeProxy::StaticClass(), "LandscapeMaterial");
1038     Вызывает Landscape->PreEditChange(MaterialProperty)
1039     Записывает в Landscape->LandscapeMaterial значение MaterialToApply
1040     Объявляет — FPropertyChangedEvent PropertyChangedEvent(MaterialProperty);
1041     Вызывает Landscape->PostEditChangeProperty(PropertyChangedEvent)
1042     Записывает в bResult значение true
1044   Иначе
1046     Объявляет — TArray<UActorComponent*> EditableComponents;
1047     Вызывает FActorEditorUtils::GetEditableComponents( TargetActor, EditableComponents )
1051     Объявляет — TArray<USceneComponent*> FoundMeshComponents;
1054     Перебор — for (UActorComponent* Component : TargetActor->GetComponents())
1056       Объявляет — USceneComponent* SceneComp = Cast<USceneComponent>(Component);
1059       Если (SceneComp && EditableComponents.Contains( SceneComp ) )
1061         Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(SceneComp);
1063         Если ((MeshComponent && MeshComponent->IsRegistered()) || SceneComp->IsA<UDecalComponent>())
1067           Вызывает FoundMeshComponents.AddUnique( SceneComp )
1072     Если ( FoundMeshComponents.Num() > 0 )
1075       Цикл — for ( TArray<USceneComponent*>::TConstIterator MeshCompIter( FoundMeshComponents ); MeshCompIter; ++MeshCompIter )
1077         Объявляет — USceneComponent* SceneComp = *MeshCompIter;
1078         Записывает в bResult значение FComponentEditorUtils::AttemptApplyMaterialToComponent(SceneComp, MaterialToApply, OptionalMaterialSlot)
1085 Возвращает bResult
```

<a id="sym-1116539"></a>

## UE::AssetPlacementUtil::PlaceAssetInCurrentLevel

Source/Editor/UnrealEd/Private/AssetSelection.cpp, строка 1091 · function

```
TArray<FTypedElementHandle> UE::AssetPlacementUtil::PlaceAssetInCurrentLevel(UObject * AssetObj,const FExtraPlaceAssetOptions & ExtraParms)
```

Границы Ctags · строки 1091–1119

```
1093 Объявляет — using namespace AssetSelectionLocals;
1095 Если (!AssetObj)
1097   Возвращает TArray<FTypedElementHandle>()
1100 Объявляет — const FAssetData AssetData(AssetObj, FAssetData::ECreationFlags::AllowBlueprintClass);
1102 Если (!ExtraParms.FactoryToUse)
1104   Объявляет — UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>();
1105   Если (!PlacementSubsystem)
1107     Возвращает TArray<FTypedElementHandle>()
1109   Объявляет — TScriptInterface<IAssetFactoryInterface> AssetFactory = PlacementSubsystem->FindAssetFactoryFromAssetData(AssetData);
1110   Возвращает PlaceAssetUsingFactory(AssetObj, AssetFactory, ExtraParms.bSelectOutput, ExtraParms.ObjectFlags, ExtraParms.Name)
1113 Если (!ExtraParms.FactoryToUse->CanPlaceElementsFromAssetData(AssetData))
1115   Возвращает TArray<FTypedElementHandle>()
1118 Возвращает PlaceAssetUsingFactory(AssetObj, ExtraParms.FactoryToUse, ExtraParms.bSelectOutput, ExtraParms.ObjectFlags, ExtraParms.Name)
```

<a id="sym-1116540"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 61 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogThumbnails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1116541"></a>

## AssetThumbnailPool::LoadThumbnailsFromPackage

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 65 · function

```
const FObjectThumbnail * AssetThumbnailPool::LoadThumbnailsFromPackage(const FAssetData & AssetData,FThumbnailMap & OutThumbnailMap)
```

AST · строки 65–78

```
67 Объявляет — FString PackageFilename;
68 Если (FPackageName::DoesPackageExist(AssetData.PackageName.ToString(), &PackageFilename))
70   Объявляет — const FName ObjectFullName = FName(*AssetData.GetFullName());
71   Объявляет — TSet<FName> ObjectFullNames;
72   Вызывает ObjectFullNames.Add(ObjectFullName)
74   Вызывает ThumbnailTools::LoadThumbnailsFromPackage(PackageFilename, ObjectFullNames, OutThumbnailMap)
75   Возвращает OutThumbnailMap.Find(ObjectFullName)
77 Возвращает nullptr
```

<a id="sym-1116542"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 86 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1116543"></a>

## SAssetThumbnail::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 92 · function

```
SAssetThumbnail::SLATE_BEGIN_ARGS(SAssetThumbnail)
```

AST · строки 92–115

```
93 Инициализирует — : _Style("AssetThumbnail") , _ThumbnailPool(nullptr) , _AllowFadeIn(false) , _ForceGenericThumbnail(false) , _AllowHintText(true) , _AllowAssetSpecificThumbnailOverlay(false) , _AllowRealTimeOnHovered(true) , _Label(EThumbnailLabel::ClassName) , _HighlightedText(FText::GetEmpty()) , _HintColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)) , _ClassThumbnailBrushOverride(NAME_None) , _AssetTypeColorOverride() , _Padding(0) , _BorderPadding(FMargin(2.f)) , _GenericThumbnailSize(64) , _AllowAssetStatusThumbnailOverlay(false) , _AdditionalTooltipInSmallView(SNullWidget::NullWidget) , _ShowAssetColor(false) , _AssetBorderImageOverride() , _ShowAssetBorder(false) , _AlwaysExpandTooltip(false) , _ColorStripOrientation(EThumbnailColorStripOrientation::HorizontalBottomEdge)
115 Пустое тело функции.
```

<a id="sym-1116544"></a>

## SAssetThumbnail::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 117 · function

```
SAssetThumbnail::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags с фрагментами · строки 117–602

```
150 Записывает в Style значение InArgs._Style
151 Записывает в HighlightedText значение InArgs._HighlightedText
152 Записывает в Label значение InArgs._Label
153 Записывает в HintColorAndOpacity значение InArgs._HintColorAndOpacity
154 Записывает в bAllowHintText значение InArgs._AllowHintText
155 Записывает в bAllowRealTimeOnHovered значение InArgs._AllowRealTimeOnHovered
156 Записывает в ThumbnailBrush значение nullptr
157 Записывает в ClassIconBrush значение nullptr
158 Записывает в AssetThumbnail значение InArgs._AssetThumbnail
159 Записывает в bHasRenderedThumbnail значение false
160 Записывает в WidthLastFrame значение 0
161 Записывает в GenericThumbnailBorderPadding значение 2.f
162 Записывает в GenericThumbnailSize значение InArgs._GenericThumbnailSize
163 Записывает в ColorStripOrientation значение InArgs._ColorStripOrientation
164 Записывает в AssetSystemInfoProvider значение InArgs._AssetSystemInfoProvider
165 Записывает в AllowAssetSpecificThumbnailOverlay значение InArgs._AllowAssetSpecificThumbnailOverlay
166 Записывает в AllowAssetSpecificThumbnailOverlayIndicator значение InArgs._AllowAssetSpecificThumbnailOverlayIndicator
167 Записывает в AllowAssetStatusThumbnailOverlay значение InArgs._AllowAssetStatusThumbnailOverlay
168 Записывает в AssetBorderImageOverride значение InArgs._AssetBorderImageOverride
169 Записывает в ShowAssetColor значение InArgs._ShowAssetColor
170 Записывает в EditModeVisibility значение InArgs._IsEditModeVisible
171 Записывает в AlwaysExpandTooltip значение InArgs._AlwaysExpandTooltip
172 Записывает в AdditionalTooltipInSmallView значение InArgs._AdditionalTooltipInSmallView
173 Записывает в BorderPadding значение InArgs._BorderPadding
174 Вызывает AssetThumbnail->OnAssetDataChanged().AddSP(this, &SAssetThumbnail::OnAssetDataChanged)
175 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
177 Объявляет — UClass* Class = FindObjectSafe<UClass>(AssetData.AssetClassPath);
178 Объявляет — static FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
179 Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions;
180 Если ( Class != NULL )
182   Записывает в AssetTypeActions значение AssetToolsModule.Get().GetAssetTypeActionsForClass(Class).Pin()
185 Записывает в AssetTypeColorOverride значение InArgs._AssetTypeColorOverride
186 Записывает в AssetColor значение FLinearColor::White
187 Если ( AssetTypeColorOverride.IsSet() )
189   Записывает в AssetColor значение AssetTypeColorOverride.GetValue()
191 Иначе
191   Если ( AssetTypeActions.IsValid() )
193     Записывает в AssetColor значение AssetTypeActions->GetTypeColor()
196 Объявляет — TSharedRef<SOverlay> OverlayWidget = SNew(SOverlay);
198 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
201   Вызывает SetToolTip(SNew(SAssetThumbnailToolTip) .AssetThumbnail(SharedThis(this)) .AlwaysExpandTooltip(AlwaysExpandTooltip))
206 Вызывает UpdateThumbnailClass(AssetTypeActions.Get())
208 Записывает в ClassThumbnailBrushOverride значение InArgs._ClassThumbnailBrushOverride
210 Записывает в AssetBackgroundBrushName значение *(Style.ToString() + TEXT(".AssetBackground"))
211 Записывает в ClassBackgroundBrushName значение *(Style.ToString() + TEXT(".ClassBackground"))
214 Вызывает OverlayWidget->AddSlot()
215 Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS .Padding(InArgs._Padding)
217 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS [ SAssignNew(AssetBackgroundWidget, SBorder) .BorderImage(GetAssetBackgroundBrush()) .Padding(GenericThumbnailBorderPadding) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Visibility(this, &SAssetThumbnail::GetGenericThumbnailVisibility) [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(GenericLabelTextBlock, STextBlock) .Text(GetLabelText()) .Font(GetTextFont()) .Justification(ETextJustify::Center) .ColorAndOpacity(FAppStyle::GetColor(Style, ".ColorAndOpacity")) .HighlightText(HighlightedText) ] +SOverlay::Slot() [ SAssignNew(GenericThumbnailImage, SImage) .DesiredSizeOverride(this, &SAssetThumbnail::GetGenericThumbnailDesiredSize) .Image(this, &SAssetThumbnail::GetClassThumbnailBrush) ] ] ]
246 Если ( InArgs._ThumbnailPool.IsValid() && !InArgs._ForceGenericThumbnail )
248   Записывает в ViewportFadeAnimation значение FCurveSequence()
249   Записывает в ViewportFadeCurve значение ViewportFadeAnimation.AddCurve(0.f, 0.25f, ECurveEaseFunction::QuadOut)
251   Объявляет — TSharedPtr<SViewport> Viewport = SNew( SViewport ) .EnableGammaCorrection(false)
254   Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: XR Creative Framework relevant? // In VR editor every widget is in the world and gamma corrected by the scene renderer. Thumbnails will have already been gamma // corrected and so they need to be reversed .ReverseGammaCorrection(IVREditorModule::Get().IsVREditorModeActive())
258   Вызывает PRAGMA_ENABLE_DEPRECATION_WARNINGS .EnableBlending(true) .ViewportSize(AssetThumbnail->GetSize())
262   Вызывает Viewport->SetViewportInterface( AssetThumbnail.ToSharedRef() )
263   Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
265   Вызывает InArgs._ThumbnailPool->OnThumbnailRendered().AddSP(this, &SAssetThumbnail::OnThumbnailRendered)
266   Вызывает InArgs._ThumbnailPool->OnThumbnailRenderFailed().AddSP(this, &SAssetThumbnail::OnThumbnailRenderFailed)
268   Если ( ShouldRender() && (!InArgs._AllowFadeIn || InArgs._ThumbnailPool->IsRendered(AssetThumbnail)) )
270     Записывает в bHasRenderedThumbnail значение true
271     Вызывает ViewportFadeAnimation.JumpToEnd()
275   Операция — OverlayWidget->AddSlot() [ SAssignNew(RenderedThumbnailWidget, SBorder) PRAGMA_DISABLE_DEPRECATION_WARNINGS .Padding(InArgs._Padding) PRAGMA_ENABLE_DEPRECATION_WARNINGS .BorderImage(FStyleDefaults::GetNoBrush()) .ColorAndOpacity(this, &SAssetThumbnail::GetViewportColorAndOpacity) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Viewport.ToSharedRef() ] ]
291 Если (ThumbnailClass.Get() && bIsClassType)
293   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
295     Объявляет — FAssetDisplayInfo ClassInfo;
296     Записывает в ClassInfo.StatusIcon значение MakeAttributeSP(this, &SAssetThumbnail::GetClassIconBrush)
297     Записывает в ClassInfo.Priority значение FAssetStatusPriority(EStatusSeverity::Info, 1)
298     Записывает в ClassInfo.StatusDescription значение MakeAttributeSP(this, &SAssetThumbnail::GetClassName)
299     Записывает в ClassInfo.IsVisible значение EVisibility::Visible
300     Вызывает OverlayInfo.Add(ClassInfo)
302   Иначе
304     Операция — OverlayWidget->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(GetClassIconPadding()) [ SAssignNew(ClassIconWidget, SBorder) .BorderImage(FAppStyle::GetNoBrush()) [ SNew(SImage) .Image(this, &SAssetThumbnail::GetClassIconBrush) ] ]
319 Если ( bAllowHintText )
321   Операция — OverlayWidget->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(FMargin(2, 2, 2, 2)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(Style, ".HintBackground")) .BorderBackgroundColor(this, &SAssetThumbnail::GetHintBackgroundColor) //Adjust the opacity of the border itself .ColorAndOpacity(HintColorAndOpacity) //adjusts the opacity of the contents of the border .Visibility(this, &SAssetThumbnail::GetHintTextVisibility) .Padding(0) [ SAssignNew(HintTextBlock, STextBlock) .Text(GetLabelText()) .Font(GetHintTextFont()) .ColorAndOpacity(FAppStyle::GetColor(Style, ".HintColorAndOpacity")) .HighlightText(HighlightedText) ] ]
342 Объявляет — TSharedRef<SWidget> ContentWidget = OverlayWidget;
344 Объявляет — auto AddAssetColor = [&]() { // The asset color strip OverlayWidget->AddSlot() .HAlign(ColorStripOrientation == EThumbnailColorStripOrientation::HorizontalBottomEdge ? HAlign_Fill : HAlign_Right) .VAlign(ColorStripOrientation == EThumbnailColorStripOrientation::HorizontalBottomEdge ? VAlign_Bottom : VAlign_Fill) [ SAssignNew(AssetColorStripBlockWidget, SColorBlock) .Color_Lambda([this] () { return AssetColor; }) .Size(2.f) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SAssetThumbnail::GetAssetColorVisibility)) ]; };
358 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
360   Если (ShowAssetColor.IsSet())
362     Вызывает AddAssetColor()
365 Иначе
367   Вызывает AddAssetColor()
370 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
373   Если (InArgs._ShowAssetBorder || AssetBorderImageOverride.IsSet())
376     Объявляет — const TSharedRef<SImage> OverlayImage = SNew(SImage) .Image(this, &SAssetThumbnail::GetThumbnailBorderBrush) .Visibility(EVisibility::HitTestInvisible);
380     Операция — OverlayWidget->AddSlot() .Padding(TAttribute<FMargin>::CreateSP(this, &SAssetThumbnail::GetOverlayThumbnailBorderPadding)) [ OverlayImage ]
387     Объявляет — const TSharedRef<SBorder> ThumbnailBorder = SNew(SBorder) .Padding(TAttribute<FMargin>::CreateSP(this, &SAssetThumbnail::GetThumbnailBorderPadding)) .BorderImage(this, &SAssetThumbnail::GetThumbnailBorderBrush);
391     Если (AssetBorderImageOverride.IsSet())
393       Вызывает OverlayImage->SetImage(AssetBorderImageOverride)
394       Вызывает ThumbnailBorder->SetBorderImage(AssetBorderImageOverride)
397     Вызывает ThumbnailBorder->SetContent(OverlayWidget)
398     Записывает в ContentWidget значение ThumbnailBorder
402 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
405   Если (EditModeVisibility.IsSet())
407     Операция — OverlayWidget->AddSlot() [ SAssignNew(AssetThumbnailEditMode, SAssetThumbnailEditModeTools, AssetThumbnail) .SmallView(InArgs._CanDisplayEditModePrimitiveTools) .Visibility(EditModeVisibility) ]
416 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(Class);
418 Если (!AssetDefinition)
420   Записывает в AssetDefinition значение GetDefault<UAssetDefinitionDefault>()
423 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
425   Если (AllowAssetStatusThumbnailOverlay.IsSet() && AssetDefinition)
427     Объявляет — const TSharedPtr<FAssetStatusAssetDataInfoProvider> AssetDataInfoProvider = MakeShared<FAssetStatusAssetDataInfoProvider>(AssetData);
428     Вызывает AssetDefinition->GetAssetStatusInfo(AssetDataInfoProvider, OverlayInfo)
430     Объявляет — auto SortStatus = [] (const FAssetDisplayInfo& InFirstStatus, const FAssetDisplayInfo& InSecondStatus) { if (!InFirstStatus.Priority.IsSet()) { return false; } if (!InSecondStatus.Priority.IsSet()) { return true; } return InSecondStatus.Priority.Get() < InFirstStatus.Priority.Get(); };
444     Вызывает OverlayInfo.Sort(SortStatus)
446     Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
447     Цикл — for (int32 StatusIndex = 0; StatusIndex < OverlayInfo.Num(); StatusIndex++)
449       Вызывает Statuses.Add(CreateStatusWidget(StatusIndex, OverlayInfo[StatusIndex]))
450       Операция — HorizontalBox->AddSlot() [ Statuses[StatusIndex].ToSharedRef() ]
456     Записывает в StatusOverflowWidget значение CreateStatusOverflowWidget()
457     Операция — HorizontalBox->AddSlot() [ StatusOverflowWidget.ToSharedRef() ]
462     Операция — OverlayWidget->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(StatusPadding) [ SNew(SBorder) .Padding(StatusBorderPadding) .BorderImage(FAppStyle::GetBrush(Style, ".AssetThumbnailStatusBar")) .Visibility(this, &SAssetThumbnail::GetStatusBorderVisibility) [ HorizontalBox ] ]
478 Если (AllowAssetSpecificThumbnailOverlay.IsSet())
480   Объявляет — FAssetActionThumbnailOverlayInfo OutThumbnailInfo;
482   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
484     Если (AssetDefinition && AssetDefinition->GetThumbnailActionOverlay(AssetData, OutThumbnailInfo))
486       Объявляет — constexpr int32 OverlayZOrder = 1;
487       Объявляет — TSharedPtr<SWidget> TopLeftImage;
488       Объявляет — TSharedPtr<SWidget> CenterImage;
489       Если (OutThumbnailInfo.IsActionPlayingDelegate.IsBound())
491         Объявляет — auto OnGetActionImage = [IsPlaying = OutThumbnailInfo.IsActionPlayingDelegate] () { if (IsPlaying.IsBound() && IsPlaying.Execute()) { return FAppStyle::GetBrush("ContentBrowser.AssetAction.StopIcon"); } return FAppStyle::GetBrush("ContentBrowser.AssetAction.PlayIcon"); };
499         Записывает в TopLeftImage значение SNew(SImage).Image_Lambda(OnGetActionImage)
500         Записывает в CenterImage значение SNew(SImage).Image_Lambda(OnGetActionImage)
502       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (OutThumbnailInfo.ActionImageWidget.IsValid())
506       Записывает в TopLeftImage значение OutThumbnailInfo.ActionImageWidget.ToSharedRef()
507       Записывает в CenterImage значение OutThumbnailInfo.ActionImageWidget.ToSharedRef()
509       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (TopLeftImage.IsValid())
513       Объявляет — constexpr float PaddingFromTopLeftBorder = 4.f;
515       Операция — OverlayWidget->AddSlot() .ZOrder(OverlayZOrder) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(PaddingFromTopLeftBorder, PaddingFromTopLeftBorder, 0.f, 0.f) [ SNew(SBox) .WidthOverride(this, &SAssetThumbnail::GetPlayIndicatorSize) .HeightOverride(this, &SAssetThumbnail::GetPlayIndicatorSize) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(Style, ".AssetThumbnailBar")) .Padding(this, &SAssetThumbnail::GetPlayIndicatorPadding) .Visibility(this, &SAssetThumbnail::GetActionIconOverlayVisibility) [ TopLeftImage.ToSharedRef() ] ] ]
536       Вызывает OutThumbnailInfo.ActionButtonArgs .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>(Style, ".Action.Button")) .ContentPadding(this, &SAssetThumbnail::GetPlayButtonContentPadding)
540       Объявляет — TAttribute<EVisibility> ActionVisibility = TAttribute<EVisibility>::CreateSP(this, &SAssetThumbnail::GetActionButtonVisibility);
541       Объявляет — TSharedRef<SButton> ActionButton = SArgumentNew(OutThumbnailInfo.ActionButtonArgs, SButton);
542       Вызывает ActionButton->Construct(OutThumbnailInfo.ActionButtonArgs)
543       Вызывает ActionButton->SetVisibility(ActionVisibility)
544       Вызывает ActionButton->SetToolTipText(OutThumbnailInfo.ActionButtonArgs._ToolTipText)
545       Вызывает ActionButton->SetToolTip(OutThumbnailInfo.ActionButtonArgs._ToolTip)
546       Вызывает ActionButton->SetCursor(EMouseCursor::Default)
547       Объявляет — TSharedRef<SWidget> ActionImageWidget = CenterImage.IsValid() ? CenterImage.ToSharedRef() : SNew(SImage).Image(FAppStyle::GetBrush("ContentBrowser.AssetAction.PlayIcon"));
551       Вызывает ActionButton->SetContent(ActionImageWidget)
553       Объявляет — constexpr float CenterImageSize = 32.f;
555       Операция — OverlayWidget->AddSlot() .ZOrder(OverlayZOrder) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(CenterImageSize) .HeightOverride(CenterImageSize) [ ActionButton ] ]
569   Иначе
569     Если (AssetTypeActions.IsValid())
572       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<SWidget> AssetSpecificThumbnailOverlay = AssetTypeActions->GetThumbnailOverlay(AssetData);
574       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (AssetSpecificThumbnailOverlay.IsValid())
577       Операция — OverlayWidget->AddSlot() [ AssetSpecificThumbnailOverlay.ToSharedRef() ]
585 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
587   Операция — ChildSlot [ ContentWidget ]
592 Иначе
594   Операция — ChildSlot [ OverlayWidget ]
600 Вызывает UpdateThumbnailVisibilities()
```

<a id="sym-1116545"></a>

## SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790102

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 345 · function

```
SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790102()
```

Лямбда AST · строки 345–356

```
344 Захват лямбды — [&]
347 Операция — OverlayWidget->AddSlot() .HAlign(ColorStripOrientation == EThumbnailColorStripOrientation::HorizontalBottomEdge ? HAlign_Fill : HAlign_Right) .VAlign(ColorStripOrientation == EThumbnailColorStripOrientation::HorizontalBottomEdge ? VAlign_Bottom : VAlign_Fill) [ SAssignNew(AssetColorStripBlockWidget, SColorBlock) .Color_Lambda([this] () { return AssetColor; }) .Size(2.f) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SAssetThumbnail::GetAssetColorVisibility)) ]
```

<a id="sym-1116546"></a>

## SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790102::__anona6e444790202

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 352 · function

```
SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790102::__anona6e444790202()
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Возвращает AssetColor
```

<a id="sym-1116547"></a>

## SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790302

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 431 · function

```
SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790302(const FAssetDisplayInfo& InFirstStatus, const FAssetDisplayInfo& InSecondStatus)
```

Лямбда AST · строки 431–443

```
430 Захват лямбды — []
432 Если (!InFirstStatus.Priority.IsSet())
434   Возвращает false
437 Если (!InSecondStatus.Priority.IsSet())
439   Возвращает true
442 Возвращает InSecondStatus.Priority.Get() < InFirstStatus.Priority.Get()
```

<a id="sym-1116548"></a>

## SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790402

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 492 · function

```
SAssetThumbnail::SLATE_ARGUMENT::__anona6e444790402()
```

Лямбда AST · строки 492–498

```
491 Захват лямбды — [IsPlaying = OutThumbnailInfo.IsActionPlayingDelegate]
493 Если (IsPlaying.IsBound() && IsPlaying.Execute())
495   Возвращает FAppStyle::GetBrush("ContentBrowser.AssetAction.StopIcon")
497 Возвращает FAppStyle::GetBrush("ContentBrowser.AssetAction.PlayIcon")
```

<a id="sym-1116549"></a>

## SAssetThumbnail::UpdateThumbnailClass

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 604 · function

```
void SAssetThumbnail::UpdateThumbnailClass(const IAssetTypeActions * AssetTypeActions)
```

AST · строки 604–642

```
606 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
607 Записывает в ThumbnailClass значение MakeWeakObjectPtr(const_cast<UClass*>(FClassIconFinder::GetIconClassForAssetData(AssetData, &bIsClassType)))
608 Если (ThumbnailClass.IsValid())
610   Записывает в ClassName значение FText::FromString(ThumbnailClass->GetName())
613 Объявляет — const FName AssetClassName = AssetThumbnail->GetAssetData().AssetClassPath.GetAssetName();
615 Записывает в ClassIconBrush значение nullptr
616 Записывает в ThumbnailBrush значение nullptr
618 Если (AssetTypeActions)
620   Если (const FSlateBrush* AssetTypeThumbnail = AssetTypeActions->GetThumbnailBrush(AssetData, AssetClassName))
622     Записывает в ThumbnailBrush значение AssetTypeThumbnail
625   Если (const FSlateBrush* AssetTypeIcon = AssetTypeActions->GetIconBrush(AssetData, AssetClassName))
627     Записывает в ClassIconBrush значение AssetTypeIcon
631 Если (!ThumbnailBrush)
635   Объявляет — const FName DefaultThumbnail = (bIsClassType) ? NAME_None : FName(*FString::Printf(TEXT("ClassThumbnail.%s"), *AssetClassName.ToString()));
636   Записывает в ThumbnailBrush значение FClassIconFinder::FindThumbnailForClass(ThumbnailClass.Get(), DefaultThumbnail)
638 Если (!ClassIconBrush)
640   Записывает в ClassIconBrush значение FSlateIconFinder::FindIconBrushForClass(ThumbnailClass.Get())
```

<a id="sym-1116550"></a>

## SAssetThumbnail::GetHintBackgroundColor

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 644 · function

```
FSlateColor SAssetThumbnail::GetHintBackgroundColor() const
```

AST · строки 644–648

```
646 Объявляет — const FLinearColor Color = HintColorAndOpacity.Get();
647 Возвращает FSlateColor( FLinearColor( Color.R, Color.G, Color.B, FMath::Lerp( 0.0f, 0.5f, Color.A ) ) )
```

<a id="sym-1116551"></a>

## SAssetThumbnail::OnMouseEnter

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 650 · function

```
void SAssetThumbnail::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 650–663

```
652 Вызывает SCompoundWidget::OnMouseEnter( MyGeometry, MouseEvent )
654 Если (AssetThumbnailEditMode.IsValid())
656   Вызывает SetHover(true)
659 Если ( bAllowRealTimeOnHovered )
661   Вызывает AssetThumbnail->SetRealTime( true )
```

<a id="sym-1116552"></a>

## SAssetThumbnail::OnMouseLeave

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 665 · function

```
void SAssetThumbnail::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 665–678

```
667 Вызывает SCompoundWidget::OnMouseLeave( MouseEvent )
669 Если (AssetThumbnailEditMode.IsValid())
671   Вызывает SetHover(AssetThumbnailEditMode->IsEditingThumbnail())
674 Если ( bAllowRealTimeOnHovered )
676   Вызывает AssetThumbnail->SetRealTime( false )
```

<a id="sym-1116553"></a>

## SAssetThumbnail::Tick

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 680 · function

```
void SAssetThumbnail::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 680–734

```
682 Если ( WidthLastFrame != AllottedGeometry.Size.X )
684   Записывает в WidthLastFrame значение static_cast<float>(AllottedGeometry.Size.X)
687   Если ( GenericLabelTextBlock.IsValid() )
689     Вызывает GenericLabelTextBlock->SetFont( GetTextFont() )
690     Вызывает GenericLabelTextBlock->SetWrapTextAt( GetTextWrapWidth() )
693   Если ( HintTextBlock.IsValid() )
695     Вызывает HintTextBlock->SetFont( GetHintTextFont() )
696     Вызывает HintTextBlock->SetWrapTextAt( GetTextWrapWidth() )
699   Если (!OverlayInfo.IsEmpty())
701     Объявляет — const float ThumbnailWidth = WidthLastFrame - (StatusPadding * 2) - (StatusBorderPadding * 2) - GetAssetThumbnailBorderPadding();
702     Объявляет — const int32 MaxShownStatus = FMath::FloorToInt32(ThumbnailWidth / DefaultStatusSize);
703     Объявляет — constexpr int32 CutoffNumberBeforeResizing = 3;
705     Если (MaxShownStatus < CutoffNumberBeforeResizing)
707       Записывает в StatusSize значение ThumbnailWidth / 3.f
709     Иначе
711       Записывает в StatusSize значение DefaultStatusSize
714     Записывает в StatusSize значение FMath::FloorToFloat(StatusSize)
717   Если (WidthLastFrame < PlayIndicatorMaxSizeThreshold)
719     Записывает в PlayIndicatorSize значение (PlayIndicatorDefaultSize * WidthLastFrame) / PlayIndicatorMaxSizeThreshold
720     Записывает в PlayIndicatorPadding значение (PlayIndicatorDefaultPadding * WidthLastFrame) / PlayIndicatorMaxSizeThreshold
721     Записывает в PlayButtonContentPadding значение (PlayButtonContentDefaultPadding * WidthLastFrame) / PlayIndicatorMaxSizeThreshold
723   Иначе
725     Записывает в PlayIndicatorSize значение PlayIndicatorDefaultSize
726     Записывает в PlayIndicatorPadding значение PlayIndicatorDefaultPadding
727     Записывает в PlayButtonContentPadding значение PlayButtonContentDefaultPadding
730   Записывает в PlayButtonContentPadding значение FMath::FloorToFloat(PlayButtonContentPadding)
731   Записывает в PlayIndicatorPadding значение FMath::FloorToFloat(PlayIndicatorPadding)
732   Записывает в PlayIndicatorSize значение FMath::FloorToFloat(PlayIndicatorSize)
```

<a id="sym-1116554"></a>

## SAssetThumbnail::GetPlayIndicatorSize

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 736 · function

```
FOptionalSize SAssetThumbnail::GetPlayIndicatorSize() const
```

Возвращает результат FOptionalSize с аргументами PlayIndicatorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает FOptionalSize(PlayIndicatorSize)
```

<a id="sym-1116555"></a>

## SAssetThumbnail::GetPlayIndicatorPadding

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 741 · function

```
FMargin SAssetThumbnail::GetPlayIndicatorPadding() const
```

Возвращает результат FMargin с аргументами PlayIndicatorPadding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает FMargin(PlayIndicatorPadding)
```

<a id="sym-1116556"></a>

## SAssetThumbnail::GetPlayButtonContentPadding

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 746 · function

```
FMargin SAssetThumbnail::GetPlayButtonContentPadding() const
```

Возвращает результат FMargin с аргументами PlayButtonContentPadding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает FMargin(PlayButtonContentPadding)
```

<a id="sym-1116557"></a>

## SAssetThumbnail::GetDefaultToolTip

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 751 · function

```
TSharedRef<SDocumentationToolTip> SAssetThumbnail::GetDefaultToolTip() const
```

AST · строки 751–964

```
753 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
755 Объявляет — const UClass* Class = FindObjectSafe<UClass>(AssetData.AssetClassPath);
757 Объявляет — TArray<FAssetDisplayInfo> OutSystemInfo;
758 Объявляет — TSharedRef<SBox> PromptBox = SNew(SBox);
759 Объявляет — TSharedRef<SVerticalBox> OverallTooltipVBox = SNew(SVerticalBox);
761 Объявляет — const FSlateBrush* ClassIcon = FAppStyle::GetDefaultBrush();
762 Объявляет — TOptional<FLinearColor> Color;
763 Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetData.GetClass()))
765   Записывает в ClassIcon значение AssetDefinition->GetIconBrush(AssetData, AssetData.AssetClassPath.GetAssetName())
766   Записывает в Color значение AssetDefinition->GetAssetColor()
769 Если (AssetSystemInfoProvider.IsValid())
771   Вызывает AssetSystemInfoProvider->PopulateAssetInfo(OutSystemInfo)
774 Если (ClassIcon == nullptr || ClassIcon == FAppStyle::GetDefaultBrush())
776   Записывает в ClassIcon значение FSlateIconFinder::FindIconForClass(AssetData.GetClass()).GetIcon()
779 Объявляет — FText ClassNameText = NSLOCTEXT("AssetThumbnail", "ClassNameText", "Not Found");
780 Если (Class != NULL)
782   Записывает в ClassNameText значение Class->GetDisplayNameText()
784 Иначе
784   Если (!AssetData.AssetClassPath.IsNull())
786     Записывает в ClassNameText значение FText::FromString(AssetData.AssetClassPath.ToString())
789 Объявляет — const FText NameText = FText::FromString(AssetData.AssetName.ToString());
791 Операция — OverallTooltipVBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(STextBlock) .Text(NameText) .ColorAndOpacity(FStyleColors::White) ] + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(ClassIcon) .ColorAndOpacity_Lambda([Color] () { return Color.IsSet() ? Color.GetValue() : FStyleColors::White;}) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ClassNameText) ] ] ]
835 Если (AdditionalTooltipInSmallView.IsSet())
837   Операция — OverallTooltipVBox->AddSlot() [ SNew(SBox) .Padding(this, &SAssetThumbnail::GetAdditionalSmallViewTooltipMargin) [ AdditionalTooltipInSmallView.Get().ToSharedRef() ] ]
847 Объявляет — TSharedRef<SVerticalBox> StatusVerticalBox = SNew(SVerticalBox);
849 Перебор — for (const FAssetDisplayInfo& AssetStatusInfo : OverlayInfo)
851   Объявляет — TSharedRef<SLayeredImage> StatusLayeredImage = SNew(SLayeredImage).Image(AssetStatusInfo.StatusIcon);
852   Вызывает StatusLayeredImage->AddLayer(AssetStatusInfo.StatusIconOverlay)
854   Операция — StatusVerticalBox->AddSlot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(AssetStatusInfo.IsVisible) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ StatusLayeredImage ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(AssetStatusInfo.StatusDescription) ] ]
884 Операция — OverallTooltipVBox->AddSlot() .AutoHeight() [ StatusVerticalBox ]
891 Операция — OverallTooltipVBox->AddSlot() .Padding(0.f,0.f, 0.f, 6.f) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(COLOR("#484848FF")) .SeparatorImage(FAppStyle::Get().GetBrush("WhiteBrush")) ]
903 Если (!OutSystemInfo.IsEmpty())
905   Вызывает PromptBox->SetPadding(FMargin(0.f, 2.f, 0.f, 0.f))
906   Вызывает PromptBox->SetContent( SNew(SRichTextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(Style, ".Tooltip.MoreInfoText")) .Justification(ETextJustify::Center) .Text(NSLOCTEXT("AssetThumbnail", "MoreInfoTooltip", "Hold<WrappedCommand/>for more")) + SRichTextBlock::WidgetDecorator(TEXT("WrappedCommand"), this, &SAssetThumbnail::OnCreateWidgetDecoratorWidget) )
916 Объявляет — TSharedRef<SVerticalBox> ExtendedToolTipVerticalBox = SNew(SVerticalBox);
917 Объявляет — TSharedRef<SBox> ExtendedToolTip = SNew(SBox) .Padding(FMargin(9.f, -9.f, 10.f, 6.f)) [ ExtendedToolTipVerticalBox ];
923 Объявляет — bool bWasSeparatorAddedForCollection = false;
924 Перебор — for (const FAssetDisplayInfo& SystemInfo : OutSystemInfo)
926   Если (!SystemInfo.StatusTitle.IsSet() || !SystemInfo.StatusDescription.IsSet())
928     Переходит к следующей итерации — continue;
932   Объявляет — const FName TitleName = FName(SystemInfo.StatusTitle.Get().ToString());
933   Если (!bWasSeparatorAddedForCollection && TitleName == TEXT("Collection(s)"))
935     Записывает в bWasSeparatorAddedForCollection значение true
938     Операция — ExtendedToolTipVerticalBox->AddSlot() .Padding(0.f,0.f, 0.f, 6.f) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(COLOR("#484848FF")) .SeparatorImage(FAppStyle::Get().GetBrush("WhiteBrush")) ]
948     Переходит к следующей итерации — continue;
951   Если ((SystemInfo.IsVisible.IsSet() && SystemInfo.IsVisible.Get().IsVisible()) || !SystemInfo.IsVisible.IsSet())
953     Вызывает AddToExtendedToolTipInfoBox(ExtendedToolTipVerticalBox, SystemInfo.StatusIcon, SystemInfo.StatusTitle.Get(), SystemInfo.StatusDescription.Get())
957 Возвращает SNew(SDocumentationToolTip) .OverrideExtendedToolTipContent(ExtendedToolTip) .OverridePromptContent(PromptBox) .AlwaysExpandTooltip(AlwaysExpandTooltip) [ OverallTooltipVBox ]
```

<a id="sym-1116558"></a>

## SAssetThumbnail::GetDefaultToolTip::__anona6e444790502

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 821 · function

```
SAssetThumbnail::GetDefaultToolTip::__anona6e444790502()
```

Лямбда AST · строки 821–821

```
821 Захват лямбды — [Color]
821 Возвращает Color.IsSet() ? Color.GetValue() : FStyleColors::White
```

<a id="sym-1116559"></a>

## SAssetThumbnail::GetAdditionalSmallViewTooltipMargin

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 968 · function

```
FMargin SAssetThumbnail::GetAdditionalSmallViewTooltipMargin() const
```

AST · строки 968–977

```
970 Если (AdditionalTooltipInSmallView.IsSet())
972   Объявляет — const TSharedPtr<SWidget> AdditionalTooltip = AdditionalTooltipInSmallView.Get();
973   Объявляет — const bool bIsValidAndNotNullWidget = AdditionalTooltip.IsValid() && AdditionalTooltip != SNullWidget::NullWidget;
974   Возвращает bIsValidAndNotNullWidget && AdditionalTooltip->GetVisibility().IsVisible() ? FMargin(0.f, 0.f, 0.f, 6.f) : FMargin(0.f)
976 Возвращает FMargin(0.f)
```

<a id="sym-1116560"></a>

## SAssetThumbnail::OnCreateWidgetDecoratorWidget

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 979 · function

```
FSlateWidgetRun::FWidgetRunInfo SAssetThumbnail::OnCreateWidgetDecoratorWidget(const FTextRunInfo & InRunInfo,const ISlateStyle * InStyle) const
```

AST с фрагментами · строки 979–1002

```
981 Объявляет — TSharedRef<SWidget> CtrlAltWidget = SNew(SBox) .Padding(5.f, 0.f) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush(Style, ".ToolTip.CommandBorder")) [ SNew(STextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(Style, ".Tooltip.MoreInfoText")) #if PLATFORM_MAC .Text(NSLOCTEXT("AssetThumbnail", "CommandOptionLabel", " Command + Option ")) #else .Text(NSLOCTEXT("AssetThumbnail", "CtrlAltLabel", " Ctrl + Alt ")) #endif ] ];
997 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
998 Объявляет — const int16 Baseline = FontMeasure->GetBaseline(FStyleDefaults::GetFontInfo());
1000 Возвращает FSlateWidgetRun::FWidgetRunInfo(CtrlAltWidget, Baseline - 2)
```

<a id="sym-1116561"></a>

## SAssetThumbnail::AddToExtendedToolTipInfoBox

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1004 · function

```
void SAssetThumbnail::AddToExtendedToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const TAttribute<const FSlateBrush * > & Icon,const FText & Key,const FText & Value) const
```

AST · строки 1004–1043

```
1006 Операция — InfoBox->AddSlot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SBox) .Visibility(Icon.IsSet() && Icon.Get() != nullptr? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(Icon) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("AssetThumbnailToolTip", "AssetViewTooltipFormat", "{0}:"), Key)) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .Text(Value) .WrapTextAt(700.0f) ] ]
```

<a id="sym-1116562"></a>

## SAssetThumbnail::GetThumbnailBorderBrush

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1045 · function

```
const FSlateBrush * SAssetThumbnail::GetThumbnailBorderBrush() const
```

AST · строки 1045–1049

```
1047 Объявляет — const FString ThumbnailBorder = TEXT(".AssetBorder");
1048 Возвращает FAppStyle::GetBrush(Style, StringCast<ANSICHAR>(*ThumbnailBorder).Get())
```

<a id="sym-1116563"></a>

## SAssetThumbnail::GetAssetColorVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1051 · function

```
EVisibility SAssetThumbnail::GetAssetColorVisibility() const
```

AST · строки 1051–1055

```
1054 Возвращает !UE::Editor::ContentBrowser::IsNewStyleEnabled() || ShowAssetColor.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116564"></a>

## SAssetThumbnail::GetOverlayThumbnailBorderPadding

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1057 · function

```
FMargin SAssetThumbnail::GetOverlayThumbnailBorderPadding() const
```

AST · строки 1057–1067

```
1059 Объявляет — constexpr float DefaultPadding = -2.f;
1061 Если (BorderPadding.IsSet())
1064   Возвращает BorderPadding.Get() * -1.f
1066 Возвращает FMargin(DefaultPadding)
```

<a id="sym-1116565"></a>

## SAssetThumbnail::GetThumbnailBorderPadding

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1069 · function

```
FMargin SAssetThumbnail::GetThumbnailBorderPadding() const
```

AST · строки 1069–1078

```
1071 Объявляет — constexpr float DefaultPadding = 2.f;
1073 Если (BorderPadding.IsSet())
1075   Возвращает BorderPadding.Get()
1077 Возвращает FMargin(DefaultPadding)
```

<a id="sym-1116566"></a>

## SAssetThumbnail::GetStatusBorderVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1080 · function

```
EVisibility SAssetThumbnail::GetStatusBorderVisibility() const
```

AST · строки 1080–1097

```
1083 Если (AllowAssetStatusThumbnailOverlay.Get())
1085   Перебор — for (const FAssetDisplayInfo& AssetStatus : OverlayInfo)
1087     Если (AssetStatus.IsVisible.IsSet() && AssetStatus.IsVisible.Get().IsVisible())
1089       Если (!EditModeVisibility.IsSet() || !EditModeVisibility.Get().IsVisible())
1091         Возвращает EVisibility::Visible
1096 Возвращает EVisibility::Collapsed
```

<a id="sym-1116567"></a>

## SAssetThumbnail::GetActionIconOverlayVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1099 · function

```
EVisibility SAssetThumbnail::GetActionIconOverlayVisibility() const
```

AST · строки 1099–1103

```
1101 Объявляет — const bool bIsEditModeVisible = EditModeVisibility.IsSet() && EditModeVisibility.Get().IsVisible();
1102 Возвращает AllowAssetSpecificThumbnailOverlayIndicator.Get() && !IsHovered() && !bIsEditModeVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116568"></a>

## SAssetThumbnail::GetActionButtonVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1105 · function

```
EVisibility SAssetThumbnail::GetActionButtonVisibility() const
```

AST · строки 1105–1108

```
1107 Возвращает IsHovered() && AllowAssetSpecificThumbnailOverlay.Get() && (!EditModeVisibility.IsSet() || !EditModeVisibility.Get().IsVisible()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116569"></a>

## SAssetThumbnail::CreateStatusWidget

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1110 · function

```
TSharedRef<SWidget> SAssetThumbnail::CreateStatusWidget(int32 StatusIndex,const FAssetDisplayInfo & InStatusInfo) const
```

AST · строки 1110–1126

```
1112 Объявляет — TSharedRef<SLayeredImage> StatusLayeredImage = SNew(SLayeredImage) .Image(InStatusInfo.StatusIcon) .DesiredSizeOverride(this, &SAssetThumbnail::GetStatusSizeForImage);
1115 Вызывает StatusLayeredImage->AddLayer(InStatusInfo.StatusIconOverlay)
1117 Возвращает SNew(SBox) .WidthOverride(this, &SAssetThumbnail::GetStatusSize) .HeightOverride(this, &SAssetThumbnail::GetStatusSize) .Visibility(this, &SAssetThumbnail::GetStatusVisibility, StatusIndex) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ StatusLayeredImage ]
```

<a id="sym-1116570"></a>

## SAssetThumbnail::GetStatusVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1128 · function

```
EVisibility SAssetThumbnail::GetStatusVisibility(int32 StatusIndex) const
```

AST · строки 1128–1143

```
1130 Если (OverlayInfo.IsValidIndex(StatusIndex))
1132   Объявляет — const FAssetDisplayInfo& AssetStatus = OverlayInfo[StatusIndex];
1133   Если (AssetStatus.IsVisible.IsSet())
1135     Объявляет — const EVisibility StatusVisibility = AssetStatus.IsVisible.Get();
1136     Если (StatusVisibility != EVisibility::Hidden && StatusVisibility != EVisibility::Collapsed)
1138       Возвращает GetStatusVisibilityBasedOnGeometry(StatusIndex)
1142 Возвращает EVisibility::Collapsed
```

<a id="sym-1116571"></a>

## SAssetThumbnail::CreateStatusOverflowWidget

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1145 · function

```
TSharedRef<SWidget> SAssetThumbnail::CreateStatusOverflowWidget() const
```

AST · строки 1145–1159

```
1147 Возвращает SNew(SBox) .WidthOverride(this, &SAssetThumbnail::GetStatusSize) .HeightOverride(this, &SAssetThumbnail::GetStatusSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SAssetThumbnail::GetStatusOverflowVisibility) [ SNew(STextBlock) .Font(this, &SAssetThumbnail::GetStatusOverflowFont) .Text(this, &SAssetThumbnail::GetStatusOverflowText) .ColorAndOpacity(FStyleColors::Foreground) ]
```

<a id="sym-1116572"></a>

## SAssetThumbnail::GetStatusOverflowFont

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1161 · function

```
FSlateFontInfo SAssetThumbnail::GetStatusOverflowFont() const
```

AST · строки 1161–1169

```
1163 Объявляет — FString FontStyle = TEXT(".StatusOverflowFont");
1164 Если (StatusSize != DefaultStatusSize)
1166   Записывает в FontStyle значение TEXT(".StatusOverflowFontSmall")
1168 Возвращает FAppStyle::GetFontStyle(Style, StringCast<ANSICHAR>(*FontStyle).Get())
```

<a id="sym-1116573"></a>

## SAssetThumbnail::GetStatusSize

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1171 · function

```
FOptionalSize SAssetThumbnail::GetStatusSize() const
```

Возвращает результат FOptionalSize с аргументами StatusSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1174

```
1173 Возвращает FOptionalSize(StatusSize)
```

<a id="sym-1116574"></a>

## SAssetThumbnail::GetStatusSizeForImage

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1176 · function

```
TOptional<FVector2D> SAssetThumbnail::GetStatusSizeForImage() const
```

AST · строки 1176–1179

```
1178 Возвращает TOptional(FVector2D(StatusSize))
```

<a id="sym-1116575"></a>

## SAssetThumbnail::GetAssetThumbnailBorderPadding

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1181 · function

```
float SAssetThumbnail::GetAssetThumbnailBorderPadding() const
```

AST · строки 1181–1194

```
1184 Объявляет — constexpr float DefaultPadding = 0.f;
1187 Если (BorderPadding.IsSet())
1190   Объявляет — const FMargin BorderMargin = BorderPadding.Get();
1191   Возвращает BorderMargin.Left + BorderMargin.Right
1193 Возвращает DefaultPadding
```

<a id="sym-1116576"></a>

## SAssetThumbnail::GetStatusOverflowVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1196 · function

```
EVisibility SAssetThumbnail::GetStatusOverflowVisibility() const
```

AST · строки 1196–1211

```
1198 Объявляет — const FGeometry ThumbnailGeometry = GetPaintSpaceGeometry();
1199 Объявляет — const float ThumbnailWidth = ThumbnailGeometry.GetAbsoluteSize().X - (StatusPadding * 2) - (StatusBorderPadding * 2) - GetAssetThumbnailBorderPadding();
1200 Объявляет — const int32 MaxShownStatus = FMath::FloorToInt32(ThumbnailWidth / StatusSize);
1202 Объявляет — int32 ShownStatus = 0;
1203 Перебор — for (const FAssetDisplayInfo& Status : OverlayInfo)
1205   Если (Status.IsVisible.IsSet() && Status.IsVisible.Get().IsVisible())
1207     Операция — ShownStatus++
1210 Возвращает ShownStatus > MaxShownStatus? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116577"></a>

## SAssetThumbnail::GetStatusOverflowText

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1213 · function

```
FText SAssetThumbnail::GetStatusOverflowText() const
```

AST · строки 1213–1232

```
1215 Объявляет — FGeometry ThumbnailGeometry = GetPaintSpaceGeometry();
1216 Объявляет — const float ThumbnailWidth = ThumbnailGeometry.GetAbsoluteSize().X - (StatusPadding * 2) - (StatusBorderPadding * 2) - GetAssetThumbnailBorderPadding();
1217 Объявляет — const int32 MaxShownStatus = FMath::FloorToInt32(ThumbnailWidth / StatusSize);
1219 Объявляет — int32 ShownStatus = 0;
1220 Перебор — for (const FAssetDisplayInfo& Status : OverlayInfo)
1222   Если (Status.IsVisible.IsSet() && Status.IsVisible.Get().IsVisible())
1224     Операция — ShownStatus++
1229 Объявляет — constexpr int32 OccupiedStatusSlot = 1;
1230 Объявляет — const int32 HiddenStatus = ShownStatus - MaxShownStatus + OccupiedStatusSlot;
1231 Возвращает FText::Format(NSLOCTEXT("AssetThumbnail", "StatusOverflowText", "+{0}"), HiddenStatus)
```

<a id="sym-1116578"></a>

## SAssetThumbnail::GetStatusVisibilityBasedOnGeometry

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1234 · function

```
EVisibility SAssetThumbnail::GetStatusVisibilityBasedOnGeometry(int32 InStatusIndex) const
```

AST · строки 1234–1248

```
1236 Объявляет — int32 CollapsedStatusBeforeThis = 0;
1237 Цикл — for (int32 StatusIndex = 0; StatusIndex < InStatusIndex; StatusIndex++)
1239   Обновляет CollapsedStatusBeforeThis операцией += с Statuses[StatusIndex]->GetVisibility().IsVisible() ? 0 : 1
1242 Объявляет — const FGeometry ThumbnailGeometry = GetPaintSpaceGeometry();
1243 Объявляет — const float ThumbnailWidth = ThumbnailGeometry.GetAbsoluteSize().X - (StatusPadding * 2) - (StatusBorderPadding * 2) - GetAssetThumbnailBorderPadding();
1244 Объявляет — const int32 StatusIndexConsideringHiddenOnes = (InStatusIndex - CollapsedStatusBeforeThis);
1245 Объявляет — const int32 ShownStatus = FMath::FloorToInt32(ThumbnailWidth / StatusSize);
1246 Объявляет — const int32 StatusIndexConsideringClippedStatusIfVisible = StatusOverflowWidget.IsValid() && StatusOverflowWidget->GetVisibility().IsVisible() ? StatusIndexConsideringHiddenOnes + 1 : StatusIndexConsideringHiddenOnes;
1247 Возвращает StatusIndexConsideringClippedStatusIfVisible < ShownStatus ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116579"></a>

## SAssetThumbnail::OnAssetDataChanged

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1250 · function

```
void SAssetThumbnail::OnAssetDataChanged()
```

AST · строки 1250–1305

```
1252 Если ( GenericLabelTextBlock.IsValid() )
1254   Вызывает GenericLabelTextBlock->SetText( GetLabelText() )
1257 Если ( HintTextBlock.IsValid() )
1259   Вызывает HintTextBlock->SetText( GetLabelText() )
1263 Объявляет — const FObjectThumbnail* ObjectThumbnail = NULL;
1264 Объявляет — FThumbnailMap ThumbnailMap;
1265 Если ( AssetThumbnail->GetAsset() )
1267   Объявляет — FName FullAssetName = FName( *(AssetThumbnail->GetAssetData().GetFullName()) );
1268   Объявляет — TArray<FName> ObjectNames;
1269   Вызывает ObjectNames.Add( FullAssetName )
1270   Вызывает ThumbnailTools::ConditionallyLoadThumbnailsForObjects(ObjectNames, ThumbnailMap)
1271   Записывает в ObjectThumbnail значение ThumbnailMap.Find( FullAssetName )
1274 Записывает в bHasRenderedThumbnail значение ObjectThumbnail && !ObjectThumbnail->IsEmpty()
1275 Вызывает ViewportFadeAnimation.JumpToEnd()
1276 Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
1278 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
1280 Объявляет — UClass* Class = FindObject<UClass>(AssetData.AssetClassPath);
1281 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1282 Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions;
1283 Если ( Class != NULL )
1285   Объявляет — TWeakPtr<IAssetTypeActions> TypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(Class);
1286   Если (TypeActions.IsValid())
1288     Записывает в AssetTypeActions значение TypeActions.Pin()
1292 Вызывает UpdateThumbnailClass(AssetTypeActions.Get())
1294 Записывает в AssetColor значение FLinearColor::White
1295 Если ( AssetTypeColorOverride.IsSet() )
1297   Записывает в AssetColor значение AssetTypeColorOverride.GetValue()
1299 Иначе
1299   Если ( AssetTypeActions.IsValid() )
1301     Записывает в AssetColor значение AssetTypeActions->GetTypeColor()
1304 Вызывает UpdateThumbnailVisibilities()
```

<a id="sym-1116580"></a>

## SAssetThumbnail::GetTextFont

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1307 · function

```
FSlateFontInfo SAssetThumbnail::GetTextFont() const
```

AST · строки 1307–1310

```
1309 Возвращает FAppStyle::GetFontStyle( WidthLastFrame <= 64 ? FAppStyle::Join(Style, ".FontSmall") : FAppStyle::Join(Style, ".Font") )
```

<a id="sym-1116581"></a>

## SAssetThumbnail::GetHintTextFont

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1312 · function

```
FSlateFontInfo SAssetThumbnail::GetHintTextFont() const
```

AST · строки 1312–1315

```
1314 Возвращает FAppStyle::GetFontStyle( WidthLastFrame <= 64 ? FAppStyle::Join(Style, ".HintFontSmall") : FAppStyle::Join(Style, ".HintFont") )
```

<a id="sym-1116582"></a>

## SAssetThumbnail::GetTextWrapWidth

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1317 · function

```
float SAssetThumbnail::GetTextWrapWidth() const
```

AST · строки 1317–1320

```
1319 Возвращает WidthLastFrame - GenericThumbnailBorderPadding * 2.f
```

<a id="sym-1116583"></a>

## SAssetThumbnail::GetAssetBackgroundBrush

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1322 · function

```
const FSlateBrush * SAssetThumbnail::GetAssetBackgroundBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами AssetBackgroundBrushName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1322–1325

```
1324 Возвращает FAppStyle::GetBrush(AssetBackgroundBrushName)
```

<a id="sym-1116584"></a>

## SAssetThumbnail::GetClassBackgroundBrush

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1327 · function

```
const FSlateBrush * SAssetThumbnail::GetClassBackgroundBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами ClassBackgroundBrushName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1331

```
1330 Возвращает FAppStyle::GetBrush(ClassBackgroundBrushName)
```

<a id="sym-1116585"></a>

## SAssetThumbnail::GetViewportColorAndOpacity

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1333 · function

```
FLinearColor SAssetThumbnail::GetViewportColorAndOpacity() const
```

AST · строки 1333–1336

```
1335 Возвращает FLinearColor(1, 1, 1, ViewportFadeCurve.GetLerp())
```

<a id="sym-1116586"></a>

## SAssetThumbnail::GetViewportVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1338 · function

```
EVisibility SAssetThumbnail::GetViewportVisibility() const
```

Выбирает возвращаемое выражение по условию bHasRenderedThumbnail. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 1338–1341

```
1340 Возвращает bHasRenderedThumbnail ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116587"></a>

## SAssetThumbnail::GetAssetColorThickness

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1344 · function

```
float SAssetThumbnail::GetAssetColorThickness() const
```

AST · строки 1344–1356

```
1346 Если (BorderPadding.IsSet())
1350   Возвращает ColorStripOrientation == EThumbnailColorStripOrientation::HorizontalBottomEdge ? BorderPadding.Get().GetTotalSpaceAlong<EOrientation::Orient_Vertical>() / 2.f : BorderPadding.Get().GetTotalSpaceAlong<Orient_Horizontal>() / 2.f
1355 Возвращает 2.0f
```

<a id="sym-1116588"></a>

## SAssetThumbnail::GetClassThumbnailBrush

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1358 · function

```
const FSlateBrush * SAssetThumbnail::GetClassThumbnailBrush() const
```

AST · строки 1358–1371

```
1360 Если (ClassThumbnailBrushOverride.IsNone())
1362   Возвращает ThumbnailBrush
1364 Иначе
1369   Возвращает FClassIconFinder::FindThumbnailForClass(nullptr, ClassThumbnailBrushOverride)
```

<a id="sym-1116589"></a>

## SAssetThumbnail::GetClassThumbnailVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1373 · function

```
EVisibility SAssetThumbnail::GetClassThumbnailVisibility() const
```

AST · строки 1373–1385

```
1375 Если (!bHasRenderedThumbnail)
1377   Объявляет — const FSlateBrush* ClassThumbnailBrush = GetClassThumbnailBrush();
1378   Если ( (ClassThumbnailBrush && ThumbnailClass.Get()) || !ClassThumbnailBrushOverride.IsNone() )
1380     Возвращает EVisibility::Visible
1384 Возвращает EVisibility::Collapsed
```

<a id="sym-1116590"></a>

## SAssetThumbnail::GetGenericThumbnailVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1387 · function

```
EVisibility SAssetThumbnail::GetGenericThumbnailVisibility() const
```

AST · строки 1387–1390

```
1389 Возвращает (bHasRenderedThumbnail && ViewportFadeAnimation.IsAtEnd()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1116591"></a>

## SAssetThumbnail::GetClassName

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1392 · function

```
FText SAssetThumbnail::GetClassName() const
```

AST · строки 1392–1395

```
1394 Возвращает ClassName
```

<a id="sym-1116592"></a>

## SAssetThumbnail::GetClassIconBrush

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1397 · function

```
const FSlateBrush * SAssetThumbnail::GetClassIconBrush() const
```

AST · строки 1397–1400

```
1399 Возвращает ClassIconBrush
```

<a id="sym-1116593"></a>

## SAssetThumbnail::GetClassIconPadding

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1402 · function

```
FMargin SAssetThumbnail::GetClassIconPadding() const
```

AST · строки 1402–1414

```
1404 Если (ColorStripOrientation == EThumbnailColorStripOrientation::HorizontalBottomEdge)
1406   Объявляет — const float Height = GetAssetColorThickness();
1407   Возвращает FMargin(0, 0, 0, Height)
1409 Иначе
1411   Объявляет — const float Width = GetAssetColorThickness();
1412   Возвращает FMargin(0, 0, Width, 0)
```

<a id="sym-1116594"></a>

## SAssetThumbnail::GetHintTextVisibility

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1416 · function

```
EVisibility SAssetThumbnail::GetHintTextVisibility() const
```

AST · строки 1416–1424

```
1418 Если ( bAllowHintText && ( bHasRenderedThumbnail || !GenericLabelTextBlock.IsValid() ) && HintColorAndOpacity.Get().A > 0 )
1420   Возвращает EVisibility::Visible
1423 Возвращает EVisibility::Collapsed
```

<a id="sym-1116595"></a>

## SAssetThumbnail::OnThumbnailRendered

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1426 · function

```
void SAssetThumbnail::OnThumbnailRendered(const FAssetData & AssetData)
```

AST · строки 1426–1433

```
1428 Если ( !bHasRenderedThumbnail && AssetData == AssetThumbnail->GetAssetData() && ShouldRender() )
1430   Вызывает OnRenderedThumbnailChanged( true )
1431   Вызывает ViewportFadeAnimation.Play( this->AsShared() )
```

<a id="sym-1116596"></a>

## SAssetThumbnail::OnThumbnailRenderFailed

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1435 · function

```
void SAssetThumbnail::OnThumbnailRenderFailed(const FAssetData & AssetData)
```

AST · строки 1435–1441

```
1437 Если ( bHasRenderedThumbnail && AssetData == AssetThumbnail->GetAssetData() )
1439   Вызывает OnRenderedThumbnailChanged( false )
```

<a id="sym-1116597"></a>

## SAssetThumbnail::ShouldRender

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1443 · function

```
bool SAssetThumbnail::ShouldRender() const
```

AST · строки 1443–1515

```
1445 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
1448 Если ( !AssetData.IsValid() )
1450   Возвращает false
1453 Если ( AssetData.IsAssetLoaded() )
1456   Объявляет — UObject* Asset = AssetData.GetAsset();
1457   Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo( Asset );
1458   Если ( RenderInfo != NULL && RenderInfo->Renderer != NULL )
1460     Возвращает true
1464 Объявляет — const FObjectThumbnail* CachedThumbnail = ThumbnailTools::FindCachedThumbnail(*AssetData.GetFullName());
1465 Если ( CachedThumbnail != NULL )
1468   Возвращает !CachedThumbnail->IsEmpty()
1471 Если ( AssetData.AssetClassPath != UBlueprint::StaticClass()->GetClassPathName() )
1475   Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
1477   Если ( AssetClass )
1479     Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo( AssetClass->GetDefaultObject() );
1480     Если ( RenderInfo != NULL && RenderInfo->Renderer != NULL )
1482       Возвращает true
1488 Объявляет — FString CustomThumbnailTagValue;
1489 Если (AssetData.GetTagValue(FAssetThumbnailPool::CustomThumbnailTagName, CustomThumbnailTagValue))
1491   Возвращает true
1495 Объявляет — FString PackageFilename;
1496 Если ( FPackageName::DoesPackageExist(AssetData.PackageName.ToString(), &PackageFilename) )
1498   Объявляет — TSet<FName> ObjectFullNames;
1499   Объявляет — FThumbnailMap ThumbnailMap;
1501   Объявляет — FName ObjectFullName = FName(*AssetData.GetFullName());
1502   Вызывает ObjectFullNames.Add(ObjectFullName)
1504   Вызывает ThumbnailTools::LoadThumbnailsFromPackage(PackageFilename, ObjectFullNames, ThumbnailMap)
1506   Объявляет — const FObjectThumbnail* ThumbnailPtr = ThumbnailMap.Find(ObjectFullName);
1507   Если (ThumbnailPtr)
1509     Объявляет — const FObjectThumbnail& ObjectThumbnail = *ThumbnailPtr;
1510     Возвращает ObjectThumbnail.GetImageWidth() > 0 && ObjectThumbnail.GetImageHeight() > 0 && ObjectThumbnail.GetCompressedDataSize() > 0
1514 Возвращает false
```

<a id="sym-1116598"></a>

## SAssetThumbnail::GetLabelText

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1517 · function

```
FText SAssetThumbnail::GetLabelText() const
```

AST · строки 1517–1531

```
1519 Если ( Label != EThumbnailLabel::NoLabel )
1521   Если ( Label == EThumbnailLabel::ClassName )
1523     Возвращает GetAssetClassDisplayName()
1525   Иначе
1525     Если ( Label == EThumbnailLabel::AssetName )
1527       Возвращает GetAssetDisplayName()
1530 Возвращает FText::GetEmpty()
```

<a id="sym-1116599"></a>

## SAssetThumbnail::GetDisplayNameForClass

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1533 · function

```
FText SAssetThumbnail::GetDisplayNameForClass(UClass * Class,const FAssetData * AssetData=nullptr) const
```

AST · строки 1533–1561

```
1535 Объявляет — FText ClassDisplayName;
1536 Если ( Class )
1538   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1539   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(Class);
1541   Если ( AssetTypeActions.IsValid() )
1543     Если (AssetData != nullptr)
1545       Записывает в ClassDisplayName значение AssetTypeActions.Pin()->GetDisplayNameFromAssetData(*AssetData)
1548     Если (ClassDisplayName.IsEmpty())
1550       Записывает в ClassDisplayName значение AssetTypeActions.Pin()->GetName()
1554   Если ( ClassDisplayName.IsEmpty() )
1556     Записывает в ClassDisplayName значение Class->GetDisplayNameText()
1560 Возвращает ClassDisplayName
```

<a id="sym-1116600"></a>

## SAssetThumbnail::GetAssetClassDisplayName

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1563 · function

```
FText SAssetThumbnail::GetAssetClassDisplayName() const
```

AST · строки 1563–1575

```
1565 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
1566 Объявляет — FTopLevelAssetPath AssetClass = AssetData.AssetClassPath;
1567 Объявляет — UClass* Class = FindObjectSafe<UClass>(AssetClass);
1569 Если ( Class )
1571   Возвращает GetDisplayNameForClass( Class, &AssetData )
1574 Возвращает FText::FromString(AssetClass.GetAssetName().ToString())
```

<a id="sym-1116601"></a>

## SAssetThumbnail::GetAssetDisplayName

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1577 · function

```
FText SAssetThumbnail::GetAssetDisplayName() const
```

AST · строки 1577–1588

```
1579 Объявляет — const FAssetData& AssetData = AssetThumbnail->GetAssetData();
1581 Если ( AssetData.GetClass() == UClass::StaticClass() )
1583   Объявляет — UClass* Class = Cast<UClass>( AssetData.GetAsset() );
1584   Возвращает GetDisplayNameForClass( Class )
1587 Возвращает FText::FromName(AssetData.AssetName)
```

<a id="sym-1116602"></a>

## SAssetThumbnail::OnRenderedThumbnailChanged

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1590 · function

```
void SAssetThumbnail::OnRenderedThumbnailChanged(bool bInHasRenderedThumbnail)
```

AST · строки 1590–1595

```
1592 Записывает в bHasRenderedThumbnail значение bInHasRenderedThumbnail
1594 Вызывает UpdateThumbnailVisibilities()
```

<a id="sym-1116603"></a>

## SAssetThumbnail::UpdateThumbnailVisibilities

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1597 · function

```
void SAssetThumbnail::UpdateThumbnailVisibilities()
```

AST · строки 1597–1629

```
1600 Объявляет — const EVisibility ClassThumbnailVisibility = GetClassThumbnailVisibility();
1601 Если ( GenericThumbnailImage.IsValid() )
1603   Вызывает GenericThumbnailImage->SetVisibility( ClassThumbnailVisibility )
1605 Если ( GenericLabelTextBlock.IsValid() )
1607   Вызывает GenericLabelTextBlock->SetVisibility( (ClassThumbnailVisibility == EVisibility::Visible) ? EVisibility::Collapsed : EVisibility::Visible )
1610 Объявляет — const EVisibility ViewportVisibility = GetViewportVisibility();
1611 Если ( RenderedThumbnailWidget.IsValid() )
1613   Вызывает RenderedThumbnailWidget->SetVisibility( ViewportVisibility )
1614   Если ( ClassIconWidget.IsValid() )
1616     Объявляет — static const IConsoleVariable* CVarEnableContentBrowserNewStyle = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"));
1617     Объявляет — const bool bEnableContentBrowserNewStyle = CVarEnableContentBrowserNewStyle && CVarEnableContentBrowserNewStyle->GetBool();
1619     Если (bEnableContentBrowserNewStyle)
1621       Вызывает ClassIconWidget->SetVisibility(TAttribute<EVisibility>::CreateLambda([this, ViewportVisibility] () { return !EditModeVisibility.IsSet() || !EditModeVisibility.Get().IsVisible() ? ViewportVisibility : EVisibility::Collapsed; }))
1623     Иначе
1625       Вызывает ClassIconWidget->SetVisibility( ViewportVisibility )
```

<a id="sym-1116604"></a>

## SAssetThumbnail::UpdateThumbnailVisibilities::__anona6e444790602

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1621 · function

```
SAssetThumbnail::UpdateThumbnailVisibilities::__anona6e444790602()
```

Лямбда AST · строки 1621–1621

```
1621 Захват лямбды — [this, ViewportVisibility]
1621 Возвращает !EditModeVisibility.IsSet() || !EditModeVisibility.Get().IsVisible() ? ViewportVisibility : EVisibility::Collapsed
```

<a id="sym-1116605"></a>

## SAssetThumbnail::GetGenericThumbnailDesiredSize

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1631 · function

```
TOptional<FVector2D> SAssetThumbnail::GetGenericThumbnailDesiredSize() const
```

AST · строки 1631–1636

```
1633 Объявляет — const int32 Size = GenericThumbnailSize.Get();
1635 Возвращает FVector2D(Size, Size)
```

<a id="sym-1116606"></a>

## SAssetThumbnailToolTip::Construct

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1708 · function

```
void SAssetThumbnailToolTip::Construct(const FArguments & InArgs)
```

AST · строки 1708–1717

```
1710 Записывает в AssetThumbnail значение InArgs._AssetThumbnail
1712 Вызывает SToolTip::Construct( SToolTip::FArguments() .TextMargin(FMargin(1.f, -3.f)) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.Tooltip.Border")) )
```

<a id="sym-1116607"></a>

## SAssetThumbnailToolTip::IsEmpty

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1719 · function

```
bool SAssetThumbnailToolTip::IsEmpty() const
```

AST · строки 1719–1722

```
1721 Возвращает !AssetThumbnail.IsValid()
```

<a id="sym-1116608"></a>

## SAssetThumbnailToolTip::OnOpening

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1724 · function

```
void SAssetThumbnailToolTip::OnOpening()
```

AST · строки 1724–1736

```
1726 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1728   Объявляет — TSharedPtr<SAssetThumbnail> AssetViewItemPin = AssetThumbnail.Pin();
1729   Если (AssetViewItemPin.IsValid())
1731     Объявляет — TSharedRef<SDocumentationToolTip> AssetToolTipRef = AssetViewItemPin->GetDefaultToolTip();
1732     Вызывает SetContentWidget(AssetToolTipRef)
1733     Записывает в AssetToolTip значение AssetToolTipRef.ToSharedPtr()
```

<a id="sym-1116609"></a>

## SAssetThumbnailToolTip::OnClosed

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1738 · function

```
void SAssetThumbnailToolTip::OnClosed()
```

Передаёт управление ResetContentWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1738–1741

```
1740 Вызывает ResetContentWidget()
```

<a id="sym-1116610"></a>

## SAssetThumbnailToolTip::IsInteractive

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1743 · function

```
bool SAssetThumbnailToolTip::IsInteractive() const
```

AST · строки 1743–1759

```
1745 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1747   Объявляет — TSharedPtr<SAssetThumbnail> AssetViewItemPin = AssetThumbnail.Pin();
1751   Объявляет — const bool bShouldAlwaysBeExpanded = AlwaysExpandTooltip.IsSet() && AlwaysExpandTooltip.Get();
1752   Если (!IsEmpty() && AssetViewItemPin.IsValid() && AssetToolTip.IsValid() && !bShouldAlwaysBeExpanded)
1754     Возвращает AssetToolTip->IsInteractive()
1756   Возвращает false
1758 Возвращает false
```

<a id="sym-1116611"></a>

## FAssetThumbnail::FAssetThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1761 · function

```
FAssetThumbnail::FAssetThumbnail(UObject * InAsset,uint32 InWidth,uint32 InHeight,const TSharedPtr<class FAssetThumbnailPool> & InThumbnailPool)
```

AST · строки 1761–1771

```
1762 Инициализирует — : ThumbnailPool(InThumbnailPool) , AssetData(InAsset ? FAssetData(InAsset) : FAssetData()) , Width( InWidth ) , Height( InHeight )
1767 Если ( InThumbnailPool.IsValid() )
1769   Вызывает InThumbnailPool->AddReferencer(*this)
```

<a id="sym-1116612"></a>

## FAssetThumbnail::FAssetThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1773 · function

```
FAssetThumbnail::FAssetThumbnail(const FAssetData & InAssetData,uint32 InWidth,uint32 InHeight,const TSharedPtr<class FAssetThumbnailPool> & InThumbnailPool)
```

AST · строки 1773–1783

```
1774 Инициализирует — : ThumbnailPool( InThumbnailPool ) , AssetData ( InAssetData ) , Width( InWidth ) , Height( InHeight )
1779 Если ( InThumbnailPool.IsValid() )
1781   Вызывает InThumbnailPool->AddReferencer(*this)
```

<a id="sym-1116613"></a>

## FAssetThumbnail::~FAssetThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1785 · function

```
FAssetThumbnail::~FAssetThumbnail()
```

AST · строки 1785–1791

```
1787 Если ( ThumbnailPool.IsValid() )
1789   Вызывает ThumbnailPool.Pin()->RemoveReferencer(*this)
```

<a id="sym-1116614"></a>

## FAssetThumbnail::GetSize

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1793 · function

```
FIntPoint FAssetThumbnail::GetSize() const
```

Возвращает результат FIntPoint с аргументами  Width, Height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1793–1796

```
1795 Возвращает FIntPoint( Width, Height )
```

<a id="sym-1116615"></a>

## FAssetThumbnail::GetViewportRenderTargetTexture

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1798 · function

```
FSlateShaderResource * FAssetThumbnail::GetViewportRenderTargetTexture() const
```

AST · строки 1798–1811

```
1800 Объявляет — FSlateTexture2DRHIRef* Texture = NULL;
1801 Если ( ThumbnailPool.IsValid() )
1803   Записывает в Texture значение ThumbnailPool.Pin()->AccessTexture( AssetData, Width, Height )
1805 Если ( !Texture || !Texture->IsValid() )
1807   Возвращает NULL
1810 Возвращает Texture
```

<a id="sym-1116616"></a>

## FAssetThumbnail::GetAsset

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1813 · function

```
UObject * FAssetThumbnail::GetAsset() const
```

AST · строки 1813–1823

```
1815 Если ( AssetData.IsValid() )
1817   Возвращает AssetData.GetSoftObjectPath().ResolveObject()
1819 Иначе
1821   Возвращает NULL
```

<a id="sym-1116617"></a>

## FAssetThumbnail::GetAssetData

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1825 · function

```
const FAssetData & FAssetThumbnail::GetAssetData() const
```

Границы Ctags · строки 1825–1828

```
1827 Возвращает AssetData
```

<a id="sym-1116618"></a>

## FAssetThumbnail::SetAsset

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1830 · function

```
void FAssetThumbnail::SetAsset(const UObject * InAsset)
```

AST · строки 1830–1833

```
1832 Вызывает SetAsset( FAssetData(InAsset) )
```

<a id="sym-1116619"></a>

## FAssetThumbnail::SetAsset

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1835 · function

```
void FAssetThumbnail::SetAsset(const FAssetData & InAssetData)
```

AST · строки 1835–1856

```
1837 Если ( ThumbnailPool.IsValid() )
1839   Вызывает ThumbnailPool.Pin()->RemoveReferencer(*this)
1842 Если ( InAssetData.IsValid() )
1844   Записывает в AssetData значение InAssetData
1845   Если ( ThumbnailPool.IsValid() )
1847     Вызывает ThumbnailPool.Pin()->AddReferencer(*this)
1850 Иначе
1852   Записывает в AssetData значение FAssetData()
1855 Вызывает AssetDataChangedEvent.Broadcast()
```

<a id="sym-1116620"></a>

## FAssetThumbnail::MakeThumbnailWidget

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1858 · function

```
TSharedRef<SWidget> FAssetThumbnail::MakeThumbnailWidget(const FAssetThumbnailConfig & InConfig)
```

AST с фрагментами · строки 1858–1931

```
1860 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TAttribute<bool> AssetThumbnailOverlayAttribute = InConfig.AllowAssetSpecificThumbnailOverlay.IsSet() ? InConfig.AllowAssetSpecificThumbnailOverlay : InConfig.bAllowAssetSpecificThumbnailOverlay;
1865 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If not set use the PlayButton attribute instead const TAttribute<bool> AssetThumbnailOverlayIndicatorAttribute = InConfig.AllowAssetSpecificThumbnailOverlayIndicator.IsSet() ? InConfig.AllowAssetSpecificThumbnailOverlayIndicator : AssetThumbnailOverlayAttribute;
1873 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = nullptr;
1874 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
1876   Записывает в ThumbnailWidget значение SNew(SAssetThumbnail) .AssetThumbnail(SharedThis(this)) .ThumbnailPool(ThumbnailPool.Pin()) .AllowFadeIn(InConfig.bAllowFadeIn) .ForceGenericThumbnail(InConfig.bForceGenericThumbnail) .Label(InConfig.ThumbnailLabel) .HighlightedText(InConfig.HighlightedText) .HintColorAndOpacity(InConfig.HintColorAndOpacity) .AllowHintText(InConfig.bAllowHintText) .AllowRealTimeOnHovered(InConfig.bAllowRealTimeOnHovered) .ClassThumbnailBrushOverride(InConfig.ClassThumbnailBrushOverride) .AllowAssetSpecificThumbnailOverlay(AssetThumbnailOverlayAttribute) .AllowAssetSpecificThumbnailOverlayIndicator(AssetThumbnailOverlayIndicatorAttribute) .AssetTypeColorOverride(InConfig.AssetTypeColorOverride)
1891   Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS .Padding(InConfig.Padding)
1893   Вызывает PRAGMA_ENABLE_DEPRECATION_WARNINGS .BorderPadding(InConfig.BorderPadding) .GenericThumbnailSize(InConfig.GenericThumbnailSize) .AssetSystemInfoProvider(InConfig.AssetSystemInfoProvider) .AdditionalTooltipInSmallView(InConfig.AdditionalTooltipInSmallView) .AllowAssetStatusThumbnailOverlay(InConfig.AllowAssetStatusThumbnailOverlay) .ShowAssetColor(InConfig.ShowAssetColor) .CanDisplayEditModePrimitiveTools(InConfig.bCanDisplayEditModePrimitiveTools) .IsEditModeVisible(InConfig.IsEditModeVisible) .AssetBorderImageOverride(InConfig.AssetBorderImageOverride) .ShowAssetBorder(InConfig.ShowAssetBorder) .AlwaysExpandTooltip(InConfig.AlwaysExpandTooltip) .ColorStripOrientation(InConfig.ColorStripOrientation)
1907 Иначе
1909   Записывает в ThumbnailWidget значение SNew(SAssetThumbnail) .AssetThumbnail(SharedThis(this)) .ThumbnailPool(ThumbnailPool.Pin()) .AllowFadeIn(InConfig.bAllowFadeIn) .ForceGenericThumbnail(InConfig.bForceGenericThumbnail) .Label(InConfig.ThumbnailLabel) .HighlightedText(InConfig.HighlightedText) .HintColorAndOpacity(InConfig.HintColorAndOpacity) .AllowHintText(InConfig.bAllowHintText) .AllowRealTimeOnHovered(InConfig.bAllowRealTimeOnHovered) .ClassThumbnailBrushOverride(InConfig.ClassThumbnailBrushOverride) .AllowAssetSpecificThumbnailOverlay(AssetThumbnailOverlayAttribute) .AssetTypeColorOverride(InConfig.AssetTypeColorOverride)
1923   Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS .Padding(InConfig.Padding)
1925   Вызывает PRAGMA_ENABLE_DEPRECATION_WARNINGS .GenericThumbnailSize(InConfig.GenericThumbnailSize) .ColorStripOrientation(InConfig.ColorStripOrientation)
1930 Возвращает ThumbnailWidget.ToSharedRef()
```

<a id="sym-1116621"></a>

## FAssetThumbnail::RefreshThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1933 · function

```
void FAssetThumbnail::RefreshThumbnail()
```

AST · строки 1933–1939

```
1935 Если ( ThumbnailPool.IsValid() && AssetData.IsValid() )
1937   Вызывает ThumbnailPool.Pin()->RefreshThumbnail( SharedThis(this) )
```

<a id="sym-1116622"></a>

## FAssetThumbnail::SetRealTime

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1941 · function

```
void FAssetThumbnail::SetRealTime(bool bRealTime)
```

AST · строки 1941–1947

```
1943 Если (ThumbnailPool.IsValid() && AssetData.IsValid())
1945   Вызывает ThumbnailPool.Pin()->SetRealTimeThumbnail( SharedThis(this), bRealTime )
```

<a id="sym-1116623"></a>

## FAssetThumbnailPool::FAssetThumbnailPool

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1949 · function

```
FAssetThumbnailPool::FAssetThumbnailPool(uint32 InNumInPool,double InMaxFrameTimeAllowance,uint32 InMaxRealTimeThumbnailsPerFrame)
```

AST · строки 1949–1961

```
1950 Инициализирует — : NumInPool( InNumInPool ) , MaxRealTimeThumbnailsPerFrame( InMaxRealTimeThumbnailsPerFrame ) , MaxFrameTimeAllowance( InMaxFrameTimeAllowance )
1954 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FAssetThumbnailPool::OnAssetLoaded)
1956 Вызывает UThumbnailManager::Get().GetOnThumbnailDirtied().AddRaw(this, &FAssetThumbnailPool::OnThumbnailDirtied)
1959 Объявляет — TSet<FName>& MetaDataTagsForAssetRegistry = UObject::GetMetaDataTagsForAssetRegistry();
1960 Вызывает MetaDataTagsForAssetRegistry.Add(CustomThumbnailTagName)
```

<a id="sym-1116624"></a>

## FAssetThumbnailPool::~FAssetThumbnailPool

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1963 · function

```
FAssetThumbnailPool::~FAssetThumbnailPool()
```

AST · строки 1963–1976

```
1965 Объявляет — UThumbnailManager* ThumbnailManager = UThumbnailManager::TryGet();
1966 Если ( IsValid( ThumbnailManager ) && !ThumbnailManager->HasAnyFlags( RF_BeginDestroyed | RF_FinishDestroyed ) )
1969   Вызывает ThumbnailManager->GetOnThumbnailDirtied().RemoveAll(this)
1972 Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
1975 Вызывает ReleaseResources()
```

<a id="sym-1116625"></a>

## FAssetThumbnailPool::FThumbnailInfo::~FThumbnailInfo

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1978 · function

```
FAssetThumbnailPool::FThumbnailInfo::~FThumbnailInfo()
```

Границы Ctags · строки 1978–2001

```
1980 Если ( ThumbnailTexture || ThumbnailRenderTarget )
1982   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseThumbnailTextures)( [ThumbnailTexture = ThumbnailTexture, ThumbnailRenderTarget = ThumbnailRenderTarget](FRHICommandListImmediate& RHICmdList) { if (ThumbnailTexture) { ThumbnailTexture->ClearTextureData(); ThumbnailTexture->ReleaseResource(); delete ThumbnailTexture; } if (ThumbnailRenderTarget) { ThumbnailRenderTarget->ReleaseResource(); delete ThumbnailRenderTarget; } })
1998   Записывает в ThumbnailTexture значение nullptr
1999   Записывает в ThumbnailRenderTarget значение nullptr
```

<a id="sym-1116626"></a>

## FAssetThumbnailPool::FThumbnailInfo::~FThumbnailInfo::__anona6e444790702

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 1984 · function

```
FAssetThumbnailPool::FThumbnailInfo::~FThumbnailInfo::__anona6e444790702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1984–1996

```
1983 Захват лямбды — [ThumbnailTexture = ThumbnailTexture, ThumbnailRenderTarget = ThumbnailRenderTarget]
1985 Если (ThumbnailTexture)
1987   Вызывает ThumbnailTexture->ClearTextureData()
1988   Вызывает ThumbnailTexture->ReleaseResource()
1989   Операция — delete ThumbnailTexture
1991 Если (ThumbnailRenderTarget)
1993   Вызывает ThumbnailRenderTarget->ReleaseResource()
1994   Операция — delete ThumbnailRenderTarget
```

<a id="sym-1116627"></a>

## FAssetThumbnailPool::ReleaseResources

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2003 · function

```
void FAssetThumbnailPool::ReleaseResources()
```

AST · строки 2003–2033

```
2006 Вызывает ThumbnailsToRenderStack.Empty()
2007 Вызывает RealTimeThumbnails.Empty()
2008 Вызывает RealTimeThumbnailsToRender.Empty()
2011 Вызывает FlushRenderingCommands()
2013 Объявляет — auto EnsureThumbnailIsUnique = [](const TSharedRef<FThumbnailInfo>& Thumb) { if ( !Thumb.IsUnique() ) { ensureMsgf(0, TEXT("Thumbnail info for '%s' is still referenced by '%d' other objects"), *Thumb->AssetData.GetObjectPathString(), Thumb.GetSharedReferenceCount()); } };
2022 Перебор — for(const TPair<FThumbId, TSharedRef<FThumbnailInfo>>& Pair : ThumbnailToTextureMap)
2024   Вызывает EnsureThumbnailIsUnique(Pair.Value)
2026 Вызывает ThumbnailToTextureMap.Empty()
2028 Перебор — for(const TSharedRef<FThumbnailInfo>& Thumbnail : FreeThumbnails)
2030   Вызывает EnsureThumbnailIsUnique(Thumbnail)
2032 Вызывает FreeThumbnails.Empty()
```

<a id="sym-1116628"></a>

## FAssetThumbnailPool::ReleaseResources::__anona6e444790802

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2014 · function

```
FAssetThumbnailPool::ReleaseResources::__anona6e444790802(const TSharedRef<FThumbnailInfo>& Thumb)
```

Лямбда AST · строки 2014–2019

```
2013 Захват лямбды — []
2015 Если ( !Thumb.IsUnique() )
2017   Вызывает ensureMsgf(0, TEXT("Thumbnail info for '%s' is still referenced by '%d' other objects"), *Thumb->AssetData.GetObjectPathString(), Thumb.GetSharedReferenceCount())
```

<a id="sym-1116629"></a>

## FAssetThumbnailPool::GetStatId

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2035 · function

```
TStatId FAssetThumbnailPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами  FAssetThumbnailPool, STATGROUP_Tickables . Сам вызов записан как отдельная инструкция.

AST · строки 2035–2038

```
2037 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT( FAssetThumbnailPool, STATGROUP_Tickables )
```

<a id="sym-1116630"></a>

## FAssetThumbnailPool::ProcessPendingObjectThumbnails

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2040 · function

```
void FAssetThumbnailPool::ProcessPendingObjectThumbnails()
```

AST · строки 2040–2086

```
2042 Объявляет — const bool bShadersAreCompiling = (GShaderCompilingManager && GShaderCompilingManager->IsCompiling());
2044 Если (bShadersAreCompiling)
2046   Цикл — for ( TMap< FSoftObjectPath, ThumbnailTools::FAsyncObjectThumbnail >::TIterator PendingObjectThumbnailIt = PendingObjectThumbnails.CreateIterator(); PendingObjectThumbnailIt; ++PendingObjectThumbnailIt )
2048     Объявляет — FSoftObjectPath ObjectPath = PendingObjectThumbnailIt.Key();
2050     Если ( UObject* Asset = ObjectPath.ResolveObject() )
2052       Вызывает UE_LOGF(LogThumbnails, Verbose, "Shaders are compiling, throwing away pending object thumbnail for %ls and retrying", *Asset->GetFullName())
2053       Вызывает RefreshThumbnailsFor(Asset)
2057   Вызывает PendingObjectThumbnails.Empty()
2059 Иначе
2061   Цикл — for ( TMap< FSoftObjectPath, ThumbnailTools::FAsyncObjectThumbnail >::TIterator PendingObjectThumbnailIt = PendingObjectThumbnails.CreateIterator(); PendingObjectThumbnailIt; ++PendingObjectThumbnailIt )
2063     Объявляет — FSoftObjectPath ObjectPath = PendingObjectThumbnailIt.Key();
2065     Если ( UObject* Asset = ObjectPath.ResolveObject() )
2067       Если ( PendingObjectThumbnailIt.Value().IsObjectThumbnailReady() )
2069         Вызывает LocalObjectThumbnailsCache.Add(ObjectPath, PendingObjectThumbnailIt.Value().ConsumeObjectThumbnailUnchecked())
2070         Вызывает UE_LOGF(LogThumbnails, Verbose, "Cached object thumbnail for %ls", *Asset->GetFullName())
2072         Вызывает PendingObjectThumbnailIt.RemoveCurrent()
2074       Иначе
2076         Вызывает PendingObjectThumbnailIt.Value().EnqueueReadbackDataCopy()
2079     Иначе
2081       Вызывает UE_LOGF(LogThumbnails, Verbose, "Invalid pending object thumbnail for %ls, removing.", *ObjectPath.ToString())
2082       Вызывает PendingObjectThumbnailIt.RemoveCurrent()
```

<a id="sym-1116631"></a>

## FAssetThumbnailPool::ProcessRecentlyLoadedAssets

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2088 · function

```
void FAssetThumbnailPool::ProcessRecentlyLoadedAssets()
```

AST · строки 2088–2100

```
2091 Если ( RecentlyLoadedAssets.Num() > 0 )
2093   Перебор — for ( const FSoftObjectPath& RecentlyLoadedAsset : RecentlyLoadedAssets )
2095     Вызывает RefreshThumbnailsFor(RecentlyLoadedAsset)
2098   Вызывает RecentlyLoadedAssets.Empty()
```

<a id="sym-1116632"></a>

## FAssetThumbnailPool::IsTickable

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2102 · function

```
bool FAssetThumbnailPool::IsTickable() const
```

AST · строки 2102–2105

```
2104 Возвращает RecentlyLoadedAssets.Num() > 0 || ThumbnailsToRenderStack.Num() > 0 || RealTimeThumbnails.Num() > 0 || PendingObjectThumbnails.Num() > 0
```

<a id="sym-1116633"></a>

## UE_TRACE_EVENT_BEGIN

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2107 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,FAssetThumbnailPool_Tick_RenderingThumbnail,NoSync)
```

Границы Ctags · строки 2107–2265

```
2115 Если (FSlateApplication::IsInitialized() && !FSlateApplication::Get().IsDragDropping() && !FSlateThrottleManager::Get().IsAllowingExpensiveTasks() && !FSlateApplication::Get().AnyMenusVisible())
2117   Завершает вызов без значения
2120 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetThumbnailPool::Tick)
2122 Вызывает ProcessPendingObjectThumbnails()
2123 Вызывает ProcessRecentlyLoadedAssets()
2126 Объявляет — const bool bIsInPIEOrSimulate = GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor;
2127 Объявляет — const bool bShouldUseRealtimeThumbnails = GetDefault<UContentBrowserSettings>()->RealTimeThumbnails && !bIsInPIEOrSimulate;
2128 Если ( bShouldUseRealtimeThumbnails && RealTimeThumbnails.Num() > 0 && RealTimeThumbnailsToRender.Num() == 0 )
2130   Объявляет — double CurrentTime = FPlatformTime::Seconds();
2131   Цикл — for ( int32 ThumbIdx = RealTimeThumbnails.Num() - 1; ThumbIdx >= 0; --ThumbIdx )
2133     Объявляет — const TSharedRef<FThumbnailInfo>& Thumb = RealTimeThumbnails[ThumbIdx];
2134     Если ( Thumb->AssetData.IsAssetLoaded() )
2137       Если ( (CurrentTime - Thumb->LastAccessTime) < 1.f )
2139         Вызывает RealTimeThumbnailsToRender.Add(Thumb)
2142     Иначе
2144       Вызывает RealTimeThumbnails.RemoveAt(ThumbIdx)
2149 Объявляет — uint32 NumRealTimeThumbnailsRenderedThisFrame = 0;
2151 Если ( ThumbnailsToRenderStack.Num() + RealTimeThumbnailsToRender.Num() > 0 )
2153   Объявляет — TArray<TSharedRef<FThumbnailInfo>, TInlineAllocator<4>> ThumbnailsToRetry;
2154   Объявляет — TArray<TSharedRef<FThumbnailInfo>, TInlineAllocator<4>> RealTimeThumbnailsToRetry;
2156   Объявляет — double FrameStartTime = FPlatformTime::Seconds();
2158   Цикл с условием — while( ThumbnailsToRenderStack.Num() + RealTimeThumbnailsToRender.Num() > 0 && FPlatformTime::Seconds() - FrameStartTime < MaxFrameTimeAllowance )
2160     Объявляет — bool bIsRealTimeThumbnail = false;
2161     Объявляет — TSharedPtr<FThumbnailInfo> Info;
2162     Если ( ThumbnailsToRenderStack.Num() > 0 )
2164       Записывает в Info значение ThumbnailsToRenderStack.Pop()
2166     Иначе
2166       Если (RealTimeThumbnailsToRender.Num() > 0 && NumRealTimeThumbnailsRenderedThisFrame < MaxRealTimeThumbnailsPerFrame )
2168         Записывает в Info значение RealTimeThumbnailsToRender.Pop()
2169         Операция — NumRealTimeThumbnailsRenderedThisFrame++
2170         Записывает в bIsRealTimeThumbnail значение true
2172       Иначе
2175         Выходит из ближайшего цикла или switch — break;
2178     Если ( Info.IsValid() )
2180       Объявляет — bool bRetryOnFailure = false;
2181       Объявляет — TSharedRef<FThumbnailInfo> InfoRef = Info.ToSharedRef();
2183       Если ( InfoRef->AssetData.IsValid() )
2185         Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
2186           Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FAssetThumbnailPool_Tick_RenderingThumbnail, CpuChannel) << FAssetThumbnailPool_Tick_RenderingThumbnail.ObjectPath(*InfoRef->AssetData.GetObjectPathString()) << FAssetThumbnailPool_Tick_RenderingThumbnail.IsRealTime(bIsRealTimeThumbnail)
2191         Объявляет — FAssetData CustomThumbnailAsset;
2193         Объявляет — FString CustomThumbnailTagValue;
2194         Если (InfoRef->AssetData.GetTagValue(CustomThumbnailTagName, CustomThumbnailTagValue))
2196           Если (FPackageName::IsValidObjectPath(CustomThumbnailTagValue))
2198             Записывает в CustomThumbnailAsset значение FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get().GetAssetByObjectPath(FSoftObjectPath(CustomThumbnailTagValue))
2202         Объявляет — bool bLoadedThumbnail = LoadThumbnail(InfoRef, bRetryOnFailure, CustomThumbnailAsset);
2205         Если (!bLoadedThumbnail && !bRetryOnFailure && CustomThumbnailAsset.IsValid())
2207           Если (UPackage* CustomThumbnailPackage = CustomThumbnailAsset.GetPackage())
2209             Объявляет — UObject* CustomThumbnail = FindObjectFast<UObject>(CustomThumbnailPackage, CustomThumbnailAsset.AssetName);
2210             Если (!CustomThumbnail)
2214               Записывает в CustomThumbnailPackage значение LoadPackage(NULL, *CustomThumbnailAsset.PackageName.ToString(), LOAD_None)
2215               Записывает в CustomThumbnail значение FindObjectFast<UObject>(CustomThumbnailPackage, CustomThumbnailAsset.AssetName)
2218             Если (CustomThumbnail)
2220               Записывает в bLoadedThumbnail значение LoadThumbnail(InfoRef, bRetryOnFailure, CustomThumbnailAsset)
2221               Если (!bRetryOnFailure)
2224                 Вызывает CustomThumbnail->ClearFlags(RF_Standalone)
2230         Если ( bLoadedThumbnail )
2233           Записывает в InfoRef->LastUpdateTime значение FPlatformTime::Seconds()
2236           Вызывает ThumbnailRenderedEvent.Broadcast(InfoRef->AssetData)
2241         Иначе
2241           Если (!bRetryOnFailure)
2244             Вызывает ThumbnailRenderFailedEvent.Broadcast(InfoRef->AssetData)
2245             Вызывает UE_LOGF(LogThumbnails, Verbose, "No thumbnail found for %ls", *InfoRef->AssetData.GetFullName())
2247           Иначе
2249             Если (bIsRealTimeThumbnail)
2251               Вызывает RealTimeThumbnailsToRetry.Push(InfoRef)
2253             Иначе
2255               Вызывает ThumbnailsToRetry.Push(InfoRef)
2262   Вызывает ThumbnailsToRenderStack.Append(ThumbnailsToRetry)
2263   Вызывает RealTimeThumbnailsToRender.Append(RealTimeThumbnailsToRetry)
```

<a id="sym-1116634"></a>

## FAssetThumbnailPool::LoadThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2267 · function

```
bool FAssetThumbnailPool::LoadThumbnail(TSharedRef<FThumbnailInfo> ThumbnailInfo,bool & bOutRetryOnFailure,const FAssetData & CustomAssetToRender)
```

AST · строки 2267–2283

```
2269 Объявляет — const FAssetData& AssetData = CustomAssetToRender.IsValid() ? CustomAssetToRender : ThumbnailInfo->AssetData;
2271 Объявляет — constexpr bool bLoad = false;
2272 Объявляет — UObject* Asset = AssetData.FastGetAsset(bLoad);
2273 Объявляет — const bool bIsAssetLoaded = IsValid(Asset);
2275 Если (bIsAssetLoaded)
2277   Возвращает LoadThumbnailForLoadedAsset(ThumbnailInfo, bOutRetryOnFailure, CustomAssetToRender)
2279 Иначе
2281   Возвращает LoadThumbnailForUnloadedAsset(ThumbnailInfo, CustomAssetToRender)
```

<a id="sym-1116635"></a>

## FAssetThumbnailPool::LoadThumbnailForLoadedAsset

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2285 · function

```
bool FAssetThumbnailPool::LoadThumbnailForLoadedAsset(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,bool & bOutRetryOnFailure,const FAssetData & CustomAssetToRender)
```

AST · строки 2285–2377

```
2287 Объявляет — const FAssetData& AssetData = CustomAssetToRender.IsValid() ? CustomAssetToRender : ThumbnailInfo->AssetData;
2289 Объявляет — const FObjectThumbnail* FoundThumbnail = nullptr;
2290 Объявляет — FThumbnailMap ThumbnailMap;
2292 Объявляет — TArray<TFunction<bool()>, TInlineAllocator<3>> LoadThumbnailSourcesPriority;
2294 Объявляет — TFunction<bool()> ThumbnailFromCacheSource = [this, ThumbnailInfo, CustomAssetToRender]() { if (LoadThumbnailFromObjectThumbnailInCache(ThumbnailInfo, CustomAssetToRender)) { UE_LOGF(LogThumbnails, Verbose, "Thumbnail found in cache for %ls", *ThumbnailInfo->AssetData.GetFullName()); return true; } return false; };
2306 Объявляет — TFunction<bool()> ThumbnailFromDiskSource = [this, ThumbnailInfo, CustomAssetToRender]() { if (LoadThumbnailFromObjectThumbnailOnDisk(ThumbnailInfo, CustomAssetToRender)) { UE_LOGF(LogThumbnails, Verbose, "Thumbnail found on disk for %ls", *ThumbnailInfo->AssetData.GetFullName()); return true; } return false; };
2318 Объявляет — TFunction<bool()> ThumbnailFromRenderSource = [this, ThumbnailInfo, &bOutRetryOnFailure, CustomAssetToRender]() { if (MakeFreshThumbnailFromRender(ThumbnailInfo, bOutRetryOnFailure, CustomAssetToRender)) { UE_LOGF(LogThumbnails, Verbose, "Fresh thumbnail rendered for %ls", *ThumbnailInfo->AssetData.GetFullName()); return true; } return false; };
2330 Объявляет — const bool bIsCookedAsset = AssetData.PackageFlags & PKG_Cooked;
2331 Объявляет — const bool bIsInitialThumbnailLoad = (ThumbnailInfo->LastUpdateTime <= 0.0);
2333 Если (bIsCookedAsset)
2335   Если (bIsInitialThumbnailLoad)
2337     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromCacheSource))
2338     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromDiskSource))
2339     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromRenderSource))
2341   Иначе
2343     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromDiskSource))
2344     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromRenderSource))
2345     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromCacheSource))
2348 Иначе
2350   Если (bIsInitialThumbnailLoad)
2352     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromCacheSource))
2353     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromRenderSource))
2354     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromDiskSource))
2356   Иначе
2358     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromRenderSource))
2359     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromCacheSource))
2360     Вызывает LoadThumbnailSourcesPriority.Add(MoveTemp(ThumbnailFromDiskSource))
2364 Перебор — for (const TFunction<bool()>& LoadThumbnailFromSource : LoadThumbnailSourcesPriority)
2366   Если (LoadThumbnailFromSource())
2368     Возвращает true
2370   Иначе
2370     Если (bOutRetryOnFailure)
2372       Возвращает false
2376 Возвращает false
```

<a id="sym-1116636"></a>

## FAssetThumbnailPool::LoadThumbnailForLoadedAsset::__anona6e444790902

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2296 · function

```
FAssetThumbnailPool::LoadThumbnailForLoadedAsset::__anona6e444790902()
```

Лямбда AST · строки 2296–2304

```
2295 Захват лямбды — [this, ThumbnailInfo, CustomAssetToRender]
2297 Если (LoadThumbnailFromObjectThumbnailInCache(ThumbnailInfo, CustomAssetToRender))
2299   Вызывает UE_LOGF(LogThumbnails, Verbose, "Thumbnail found in cache for %ls", *ThumbnailInfo->AssetData.GetFullName())
2300   Возвращает true
2303 Возвращает false
```

<a id="sym-1116637"></a>

## FAssetThumbnailPool::LoadThumbnailForLoadedAsset::__anona6e444790a02

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2308 · function

```
FAssetThumbnailPool::LoadThumbnailForLoadedAsset::__anona6e444790a02()
```

Лямбда AST · строки 2308–2316

```
2307 Захват лямбды — [this, ThumbnailInfo, CustomAssetToRender]
2309 Если (LoadThumbnailFromObjectThumbnailOnDisk(ThumbnailInfo, CustomAssetToRender))
2311   Вызывает UE_LOGF(LogThumbnails, Verbose, "Thumbnail found on disk for %ls", *ThumbnailInfo->AssetData.GetFullName())
2312   Возвращает true
2315 Возвращает false
```

<a id="sym-1116638"></a>

## FAssetThumbnailPool::LoadThumbnailForLoadedAsset::__anona6e444790b02

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2320 · function

```
FAssetThumbnailPool::LoadThumbnailForLoadedAsset::__anona6e444790b02()
```

Лямбда AST · строки 2320–2328

```
2319 Захват лямбды — [this, ThumbnailInfo, &bOutRetryOnFailure, CustomAssetToRender]
2321 Если (MakeFreshThumbnailFromRender(ThumbnailInfo, bOutRetryOnFailure, CustomAssetToRender))
2323   Вызывает UE_LOGF(LogThumbnails, Verbose, "Fresh thumbnail rendered for %ls", *ThumbnailInfo->AssetData.GetFullName())
2324   Возвращает true
2327 Возвращает false
```

<a id="sym-1116639"></a>

## FAssetThumbnailPool::LoadThumbnailForUnloadedAsset

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2379 · function

```
bool FAssetThumbnailPool::LoadThumbnailForUnloadedAsset(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FAssetData & CustomAssetToRender)
```

AST · строки 2379–2394

```
2381 Если (LoadThumbnailFromObjectThumbnailInCache(ThumbnailInfo, CustomAssetToRender))
2383   Вызывает UE_LOGF(LogThumbnails, Verbose, "Thumbnail found in cache for %ls", *ThumbnailInfo->AssetData.GetFullName())
2384   Возвращает true
2387 Если (LoadThumbnailFromObjectThumbnailOnDisk(ThumbnailInfo, CustomAssetToRender))
2389   Вызывает UE_LOGF(LogThumbnails, Verbose, "Thumbnail found on disk for %ls", *ThumbnailInfo->AssetData.GetFullName())
2390   Возвращает true
2393 Возвращает false
```

<a id="sym-1116640"></a>

## FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailInCache

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2396 · function

```
bool FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailInCache(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FAssetData & CustomAssetToRender)
```

AST · строки 2396–2420

```
2398 Объявляет — const FAssetData& AssetData = CustomAssetToRender.IsValid() ? CustomAssetToRender : ThumbnailInfo->AssetData;
2400 Объявляет — const FObjectThumbnail* FoundObjectThumbnail = LocalObjectThumbnailsCache.Find(ThumbnailInfo->AssetData.GetSoftObjectPath());
2402 Если (!FoundObjectThumbnail || FoundObjectThumbnail->GetImageWidth() != ThumbnailInfo->Width || FoundObjectThumbnail->GetImageHeight() != ThumbnailInfo->Height)
2404   Записывает в FoundObjectThumbnail значение ThumbnailTools::FindCachedThumbnail(AssetData.GetFullName())
2407 Если (FoundObjectThumbnail && !FoundObjectThumbnail->IsDirty())
2409   Возвращает CopyObjectThumbnailImageDataToSlateTextureData(ThumbnailInfo, *FoundObjectThumbnail)
2411 Иначе
2413   Если (FoundObjectThumbnail && FoundObjectThumbnail->IsDirty())
2415     Вызывает UE_LOGF(LogThumbnails, Verbose, "Ignoring cached object thumbnail for %ls because its dirty", *AssetData.GetFullName())
2418   Возвращает false
```

<a id="sym-1116641"></a>

## FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailOnDisk

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2422 · function

```
bool FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailOnDisk(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FAssetData & CustomAssetToRender)
```

AST · строки 2422–2437

```
2424 Объявляет — const FAssetData& AssetData = CustomAssetToRender.IsValid() ? CustomAssetToRender : ThumbnailInfo->AssetData;
2426 Объявляет — FThumbnailMap ThumbnailMap;
2427 Объявляет — const FObjectThumbnail* FoundObjectThumbnail = AssetThumbnailPool::LoadThumbnailsFromPackage(AssetData, ThumbnailMap);
2429 Если (FoundObjectThumbnail)
2431   Возвращает CopyObjectThumbnailImageDataToSlateTextureData(ThumbnailInfo, *FoundObjectThumbnail)
2433 Иначе
2435   Возвращает false
```

<a id="sym-1116642"></a>

## FAssetThumbnailPool::MakeFreshThumbnailFromRender

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2439 · function

```
bool FAssetThumbnailPool::MakeFreshThumbnailFromRender(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,bool & bOutRetryOnFailure,const FAssetData & CustomAssetToRender)
```

AST · строки 2439–2541

```
2441 Объявляет — const FAssetData& AssetData = CustomAssetToRender.IsValid() ? CustomAssetToRender : ThumbnailInfo->AssetData;
2444 Объявляет — UObject* Asset = AssetData.FastGetAsset();
2445 Если (!IsValid(Asset))
2447   Возвращает false
2450 Объявляет — const bool bAreShadersCompiling = (GShaderCompilingManager && GShaderCompilingManager->IsCompiling());
2451 Если (!bAreShadersCompiling)
2454   Объявляет — const IInterface_AsyncCompilation* Interface_AsyncCompilation = Cast<IInterface_AsyncCompilation>(Asset);
2455   Объявляет — const bool bIsAssetStillCompiling = Interface_AsyncCompilation && Interface_AsyncCompilation->IsCompiling();
2457   Если (!bIsAssetStillCompiling)
2459     Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Asset);
2460     Если (RenderInfo != nullptr && RenderInfo->Renderer != nullptr)
2462       Объявляет — FThumbnailInfo_RenderThread ThumbInfo = ThumbnailInfo.Get();
2464       Объявляет — auto EnqueueThumbnailRender = [this, Asset, ThumbInfo, ThumbnailInfo]() { ENQUEUE_RENDER_COMMAND(SyncSlateTextureCommand)( [ThumbInfo](FRHICommandListImmediate& RHICmdList) { if (ThumbInfo.ThumbnailTexture->GetTypedResource() != ThumbInfo.ThumbnailRenderTarget->GetTextureRHI()) { ThumbInfo.ThumbnailTexture->ClearTextureData(); ThumbInfo.ThumbnailTexture->ReleaseRHI(); ThumbInfo.ThumbnailTexture->SetRHIRef(ThumbInfo.ThumbnailRenderTarget->GetTextureRHI(), ThumbInfo.Width, ThumbInfo.Height); } }); TOptional<ThumbnailTools::FAsyncObjectThumbnail> OptionalAsyncObjectThumbnail = ThumbnailTools::RenderThumbnailAsync( Asset, ThumbnailInfo->Width, ThumbnailInfo->Height, ThumbnailTools::EThumbnailTextureFlushMode::NeverFlush, ThumbnailInfo->ThumbnailRenderTarget ); if (OptionalAsyncObjectThumbnail) { PendingObjectThumbnails.Add(ThumbnailInfo->AssetData.GetSoftObjectPath(), MoveTemp(OptionalAsyncObjectThumbnail.GetValue())); UE_LOGF(LogThumbnails, Verbose, "Future Thumbnail Object being tracked for %ls (%dx%d)", *Asset->GetFullName(), ThumbnailInfo->Width, ThumbnailInfo->Height); } };
2493       Объявляет — EThumbnailRenderFrequency ThumbnailRenderFrequency = RenderInfo->Renderer->GetThumbnailRenderFrequency(Asset);
2495       Выбор ветви — switch (ThumbnailRenderFrequency)
2497         Ветка EThumbnailRenderFrequency::Realtime
2499           Вызывает EnqueueThumbnailRender()
2500           Возвращает true
2502         Ветка EThumbnailRenderFrequency::OnPropertyChange
2504           Если (ThumbnailInfo->LastUpdateTime <= 0.0)
2506             Вызывает EnqueueThumbnailRender()
2507             Возвращает true
2509           Выходит из ближайшего цикла или switch — break;
2511         Ветка EThumbnailRenderFrequency::OnAssetSave
2514           Возвращает false
2516         Ветка EThumbnailRenderFrequency::Once
2519           Возвращает true
2521         Ветка default
2523           Выходит из ближайшего цикла или switch — break;
2528   Иначе
2530     Вызывает UE_LOGF(LogThumbnails, Verbose, "Asset is compiling, can't render thumbnail for %ls. Will retry.", *AssetData.GetFullName())
2531     Записывает в bOutRetryOnFailure значение true
2534 Иначе
2536   Вызывает UE_LOGF(LogThumbnails, Verbose, "Shaders are compiling, can't render thumbnail for %ls. Will retry.", *AssetData.GetFullName())
2537   Записывает в bOutRetryOnFailure значение true
2540 Возвращает false
```

<a id="sym-1116643"></a>

## FAssetThumbnailPool::MakeFreshThumbnailFromRender::__anona6e444790c02

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2465 · function

```
FAssetThumbnailPool::MakeFreshThumbnailFromRender::__anona6e444790c02()
```

Лямбда AST · строки 2465–2491

```
2464 Захват лямбды — [this, Asset, ThumbInfo, ThumbnailInfo]
2466 Вызывает ENQUEUE_RENDER_COMMAND(SyncSlateTextureCommand)( [ThumbInfo](FRHICommandListImmediate& RHICmdList) { if (ThumbInfo.ThumbnailTexture->GetTypedResource() != ThumbInfo.ThumbnailRenderTarget->GetTextureRHI()) { ThumbInfo.ThumbnailTexture->ClearTextureData(); ThumbInfo.ThumbnailTexture->ReleaseRHI(); ThumbInfo.ThumbnailTexture->SetRHIRef(ThumbInfo.ThumbnailRenderTarget->GetTextureRHI(), ThumbInfo.Width, ThumbInfo.Height); } })
2477 Объявляет — TOptional<ThumbnailTools::FAsyncObjectThumbnail> OptionalAsyncObjectThumbnail = ThumbnailTools::RenderThumbnailAsync( Asset, ThumbnailInfo->Width, ThumbnailInfo->Height, ThumbnailTools::EThumbnailTextureFlushMode::NeverFlush, ThumbnailInfo->ThumbnailRenderTarget );
2486 Если (OptionalAsyncObjectThumbnail)
2488   Вызывает PendingObjectThumbnails.Add(ThumbnailInfo->AssetData.GetSoftObjectPath(), MoveTemp(OptionalAsyncObjectThumbnail.GetValue()))
2489   Вызывает UE_LOGF(LogThumbnails, Verbose, "Future Thumbnail Object being tracked for %ls (%dx%d)", *Asset->GetFullName(), ThumbnailInfo->Width, ThumbnailInfo->Height)
```

<a id="sym-1116644"></a>

## FAssetThumbnailPool::MakeFreshThumbnailFromRender::__anona6e444790c02::__anona6e444790d02

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2468 · function

```
FAssetThumbnailPool::MakeFreshThumbnailFromRender::__anona6e444790c02::__anona6e444790d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2468–2475

```
2467 Захват лямбды — [ThumbInfo]
2469 Если (ThumbInfo.ThumbnailTexture->GetTypedResource() != ThumbInfo.ThumbnailRenderTarget->GetTextureRHI())
2471   Вызывает ThumbInfo.ThumbnailTexture->ClearTextureData()
2472   Вызывает ThumbInfo.ThumbnailTexture->ReleaseRHI()
2473   Вызывает ThumbInfo.ThumbnailTexture->SetRHIRef(ThumbInfo.ThumbnailRenderTarget->GetTextureRHI(), ThumbInfo.Width, ThumbInfo.Height)
```

<a id="sym-1116645"></a>

## FAssetThumbnailPool::CopyObjectThumbnailImageDataToSlateTextureData

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2543 · function

```
bool FAssetThumbnailPool::CopyObjectThumbnailImageDataToSlateTextureData(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FObjectThumbnail & ObjectThumbnail)
```

AST · строки 2543–2570

```
2545 Объявляет — FImageView Image = ObjectThumbnail.GetImage();
2547 Если ( Image.GetNumPixels() > 0 )
2550   Объявляет — FSlateTextureData* BulkData = new FSlateTextureData(Image);
2553   Объявляет — FThumbnailInfo_RenderThread ThumbInfo = ThumbnailInfo.Get();
2554   Вызывает ENQUEUE_RENDER_COMMAND(ClearSlateTextureCommand)( [ThumbInfo, BulkData](FRHICommandListImmediate& RHICmdList) { if (ThumbInfo.ThumbnailTexture->GetTypedResource() == ThumbInfo.ThumbnailRenderTarget->GetTextureRHI()) { ThumbInfo.ThumbnailTexture->SetRHIRef(NULL, ThumbInfo.Width, ThumbInfo.Height); } ThumbInfo.ThumbnailTexture->SetTextureData(MakeShareable(BulkData)); ThumbInfo.ThumbnailTexture->UpdateRHI(RHICmdList); })
2566   Возвращает true
2569 Возвращает false
```

<a id="sym-1116646"></a>

## FAssetThumbnailPool::CopyObjectThumbnailImageDataToSlateTextureData::__anona6e444790e02

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2556 · function

```
FAssetThumbnailPool::CopyObjectThumbnailImageDataToSlateTextureData::__anona6e444790e02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2556–2564

```
2555 Захват лямбды — [ThumbInfo, BulkData]
2557 Если (ThumbInfo.ThumbnailTexture->GetTypedResource() == ThumbInfo.ThumbnailRenderTarget->GetTextureRHI())
2559   Вызывает ThumbInfo.ThumbnailTexture->SetRHIRef(NULL, ThumbInfo.Width, ThumbInfo.Height)
2562 Вызывает ThumbInfo.ThumbnailTexture->SetTextureData(MakeShareable(BulkData))
2563 Вызывает ThumbInfo.ThumbnailTexture->UpdateRHI(RHICmdList)
```

<a id="sym-1116647"></a>

## FAssetThumbnailPool::AccessTexture

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2572 · function

```
FSlateTexture2DRHIRef * FAssetThumbnailPool::AccessTexture(const FAssetData & AssetData,uint32 Width,uint32 Height)
```

AST · строки 2572–2675

```
2574 Если (!AssetData.IsValid() || Width == 0 || Height == 0)
2576   Возвращает nullptr
2579 Объявляет — FThumbId ThumbId( AssetData.GetSoftObjectPath(), Width, Height ) ;
2581 Объявляет — const TSharedRef<FThumbnailInfo>* ThumbnailInfoPtr = ThumbnailToTextureMap.Find( ThumbId );
2582 Объявляет — TSharedPtr<FThumbnailInfo> ThumbnailInfo;
2583 Если ( ThumbnailInfoPtr )
2585   Записывает в ThumbnailInfo значение *ThumbnailInfoPtr
2587 Иначе
2591   Цикл — for (TArray<TSharedRef<FThumbnailInfo>>::TIterator It(FreeThumbnails); It; ++It)
2593     Объявляет — TSharedRef<FThumbnailInfo>& FreeThumbnail = *It;
2594     Если (FreeThumbnail->Height == Height && FreeThumbnail->Width == Width)
2596       Записывает в ThumbnailInfo значение FreeThumbnail
2597       Вызывает It.RemoveCurrentSwap()
2598       Выходит из ближайшего цикла или switch — break;
2605   Если ( !ThumbnailInfo && (FreeThumbnails.Num() + ThumbnailToTextureMap.Num() == NumInPool) )
2607     Если (!FreeThumbnails.IsEmpty())
2609       Вызывает FreeThumbnails.Pop()
2611     Иначе
2614       Объявляет — double LastAccessTime = std::numeric_limits<double>::max();
2615       Объявляет — const FThumbId* AssetToRemove = nullptr;
2616       Цикл — for( TMap< FThumbId, TSharedRef<FThumbnailInfo> >::TConstIterator It(ThumbnailToTextureMap); It; ++It )
2618         Если ( It.Value()->LastAccessTime < LastAccessTime )
2620           Записывает в LastAccessTime значение It.Value()->LastAccessTime
2621           Записывает в AssetToRemove значение &It.Key()
2625       Вызывает check( AssetToRemove )
2627       Записывает в ThumbnailInfo значение ThumbnailToTextureMap.FindAndRemoveChecked( *AssetToRemove )
2628       Если (ThumbnailInfo->Height != Height || ThumbnailInfo->Width != Width)
2630         Записывает в ThumbnailInfo значение nullptr
2636   Если ( !ThumbnailInfo )
2639     Вызывает check( (uint32)(FreeThumbnails.Num() + ThumbnailToTextureMap.Num()) < NumInPool )
2643     Записывает в ThumbnailInfo значение MakeShareable( new FThumbnailInfo(Width, Height) )
2646     Записывает в ThumbnailInfo->ThumbnailTexture значение new FSlateTexture2DRHIRef( Width, Height, PF_B8G8R8A8, NULL, TexCreate_None )
2647     Записывает в ThumbnailInfo->ThumbnailRenderTarget значение new FSlateTextureRenderTarget2DResource(FLinearColor::Black, Width, Height, PF_B8G8R8A8, SF_Point, TA_Wrap, TA_Wrap, 0.0f)
2649     Вызывает BeginInitResource( ThumbnailInfo->ThumbnailTexture )
2650     Вызывает BeginInitResource( ThumbnailInfo->ThumbnailRenderTarget )
2654   Вызывает check( ThumbnailInfo.IsValid() )
2655   Объявляет — TSharedRef<FThumbnailInfo> ThumbnailRef = ThumbnailInfo.ToSharedRef();
2658   Вызывает ThumbnailToTextureMap.Add( ThumbId, ThumbnailRef )
2660   Записывает в ThumbnailInfo->AssetData значение AssetData
2663   Записывает в ThumbnailInfo->LastUpdateTime значение -1.0
2666   Вызывает ThumbnailsToRenderStack.Push( ThumbnailRef )
2667   Вызывает UE_LOGF(LogThumbnails, Verbose, "Queued thumbnail to render for %ls (%dx%d)", *ThumbnailInfo->AssetData.GetFullName(), Width, Height)
2672 Записывает в ThumbnailInfo->LastAccessTime значение FPlatformTime::Seconds()
2674 Возвращает ThumbnailInfo->ThumbnailTexture
```

<a id="sym-1116648"></a>

## FAssetThumbnailPool::AddReferencer

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2677 · function

```
void FAssetThumbnailPool::AddReferencer(const FAssetThumbnail & AssetThumbnail)
```

AST · строки 2677–2700

```
2679 Объявляет — FIntPoint Size = AssetThumbnail.GetSize();
2680 Если ( !AssetThumbnail.GetAssetData().IsValid() || Size.X == 0 || Size.Y == 0 )
2683   Завершает вызов без значения
2687 Объявляет — FThumbId ThumbId( AssetThumbnail.GetAssetData().GetSoftObjectPath(), Size.X, Size.Y );
2688 Объявляет — int32* RefCountPtr = RefCountMap.Find(ThumbId);
2690 Если ( RefCountPtr )
2693   Операция — (*RefCountPtr)++
2695 Иначе
2698   Вызывает RefCountMap.Add(ThumbId, 1)
```

<a id="sym-1116649"></a>

## FAssetThumbnailPool::RemoveReferencer

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2702 · function

```
void FAssetThumbnailPool::RemoveReferencer(const FAssetThumbnail & AssetThumbnail)
```

AST · строки 2702–2733

```
2704 Объявляет — FIntPoint Size = AssetThumbnail.GetSize();
2705 Объявляет — const FSoftObjectPath ObjectPath = AssetThumbnail.GetAssetData().GetSoftObjectPath();
2706 Если ( ObjectPath.IsNull() || Size.X == 0 || Size.Y == 0 )
2709   Завершает вызов без значения
2713 Объявляет — FThumbId ThumbId( ObjectPath, Size.X, Size.Y ) ;
2714 Объявляет — int32* RefCountPtr = RefCountMap.Find(ThumbId);
2717 Если ( RefCountPtr )
2720   Операция — (*RefCountPtr)--
2723   Если ( (*RefCountPtr) <= 0 )
2725     Вызывает RefCountMap.Remove(ThumbId)
2726     Вызывает FreeThumbnail(ObjectPath, Size.X, Size.Y)
2729 Иначе
```

<a id="sym-1116650"></a>

## FAssetThumbnailPool::IsInRenderStack

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2735 · function

```
bool FAssetThumbnailPool::IsInRenderStack(const TSharedPtr<FAssetThumbnail> & Thumbnail) const
```

AST · строки 2735–2752

```
2737 Объявляет — const FAssetData& AssetData = Thumbnail->GetAssetData();
2738 Объявляет — const uint32 Width = Thumbnail->GetSize().X;
2739 Объявляет — const uint32 Height = Thumbnail->GetSize().Y;
2741 Если ( ensure(AssetData.IsValid()) && ensure(Width > 0) && ensure(Height > 0) )
2743   Объявляет — FThumbId ThumbId(AssetData.GetSoftObjectPath(), Width, Height);
2744   Объявляет — const TSharedRef<FThumbnailInfo>* ThumbnailInfoPtr = ThumbnailToTextureMap.Find( ThumbId );
2745   Если ( ThumbnailInfoPtr )
2747     Возвращает ThumbnailsToRenderStack.Contains(*ThumbnailInfoPtr)
2751 Возвращает false
```

<a id="sym-1116651"></a>

## FAssetThumbnailPool::IsRendered

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2754 · function

```
bool FAssetThumbnailPool::IsRendered(const TSharedPtr<FAssetThumbnail> & Thumbnail) const
```

AST · строки 2754–2771

```
2756 Объявляет — const FAssetData& AssetData = Thumbnail->GetAssetData();
2757 Объявляет — const uint32 Width = Thumbnail->GetSize().X;
2758 Объявляет — const uint32 Height = Thumbnail->GetSize().Y;
2760 Если (ensure(AssetData.IsValid()) && ensure(Width > 0) && ensure(Height > 0))
2762   Объявляет — FThumbId ThumbId(AssetData.GetSoftObjectPath(), Width, Height);
2763   Объявляет — const TSharedRef<FThumbnailInfo>* ThumbnailInfoPtr = ThumbnailToTextureMap.Find(ThumbId);
2764   Если (ThumbnailInfoPtr)
2766     Возвращает (*ThumbnailInfoPtr).Get().LastUpdateTime >= 0.f
2770 Возвращает false
```

<a id="sym-1116652"></a>

## FAssetThumbnailPool::PrioritizeThumbnails

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2773 · function

```
void FAssetThumbnailPool::PrioritizeThumbnails(const TArray<TSharedPtr<FAssetThumbnail>> & ThumbnailsToPrioritize,uint32 Width,uint32 Height)
```

AST · строки 2773–2799

```
2775 Если ( ensure(Width > 0) && ensure(Height > 0) )
2777   Объявляет — TSet<FSoftObjectPath> ObjectPathList;
2778   Цикл — for ( int32 ThumbIdx = 0; ThumbIdx < ThumbnailsToPrioritize.Num(); ++ThumbIdx )
2780     Вызывает ObjectPathList.Add(ThumbnailsToPrioritize[ThumbIdx]->GetAssetData().GetSoftObjectPath())
2783   Объявляет — TArray< TSharedRef<FThumbnailInfo> > FoundThumbnails;
2784   Цикл — for ( int32 ThumbIdx = ThumbnailsToRenderStack.Num() - 1; ThumbIdx >= 0; --ThumbIdx )
2786     Объявляет — const TSharedRef<FThumbnailInfo>& ThumbnailInfo = ThumbnailsToRenderStack[ThumbIdx];
2787     Если (ThumbnailInfo->Width == Width && ThumbnailInfo->Height == Height && ObjectPathList.Contains(ThumbnailInfo->AssetData.GetSoftObjectPath()))
2789       Вызывает FoundThumbnails.Add(ThumbnailInfo)
2790       Вызывает ThumbnailsToRenderStack.RemoveAt(ThumbIdx)
2794   Цикл — for ( int32 ThumbIdx = 0; ThumbIdx < FoundThumbnails.Num(); ++ThumbIdx )
2796     Вызывает ThumbnailsToRenderStack.Push(FoundThumbnails[ThumbIdx])
```

<a id="sym-1116653"></a>

## FAssetThumbnailPool::RefreshThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2801 · function

```
void FAssetThumbnailPool::RefreshThumbnail(const TSharedPtr<FAssetThumbnail> & ThumbnailToRefresh)
```

AST · строки 2801–2812

```
2803 Объявляет — const FAssetData& AssetData = ThumbnailToRefresh->GetAssetData();
2804 Объявляет — const uint32 Width = ThumbnailToRefresh->GetSize().X;
2805 Объявляет — const uint32 Height = ThumbnailToRefresh->GetSize().Y;
2807 Если ( ensure(AssetData.IsValid()) && ensure(Width > 0) && ensure(Height > 0) )
2809   Объявляет — FThumbId ThumbId(AssetData.GetSoftObjectPath(), Width, Height);
2810   Вызывает RefreshThumbnailFor(ThumbId)
```

<a id="sym-1116654"></a>

## FAssetThumbnailPool::SetRealTimeThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2814 · function

```
void FAssetThumbnailPool::SetRealTimeThumbnail(const TSharedPtr<FAssetThumbnail> & Thumbnail,bool bRealTimeThumbnail)
```

AST · строки 2814–2837

```
2816 Объявляет — const FAssetData& AssetData = Thumbnail->GetAssetData();
2817 Объявляет — const uint32 Width = Thumbnail->GetSize().X;
2818 Объявляет — const uint32 Height = Thumbnail->GetSize().Y;
2820 Если (ensure(AssetData.IsValid()) && ensure(Width > 0) && ensure(Height > 0) )
2822   Объявляет — FThumbId ThumbId(AssetData.GetSoftObjectPath(), Width, Height);
2823   Объявляет — const TSharedRef<FThumbnailInfo>* ThumbnailInfoPtr = ThumbnailToTextureMap.Find( ThumbId );
2824   Если ( ThumbnailInfoPtr )
2826     Если ( bRealTimeThumbnail )
2828       Вызывает UE_LOGF(LogThumbnails, Verbose, "Setting real-time thumbnail ON for %ls", *(*ThumbnailInfoPtr)->AssetData.GetFullName())
2829       Вызывает RealTimeThumbnails.AddUnique(*ThumbnailInfoPtr)
2831     Иначе
2833       Вызывает RealTimeThumbnails.Remove(*ThumbnailInfoPtr)
```

<a id="sym-1116655"></a>

## FAssetThumbnailPool::FreeThumbnail

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2839 · function

```
void FAssetThumbnailPool::FreeThumbnail(const FSoftObjectPath & ObjectPath,uint32 Width,uint32 Height)
```

AST · строки 2839–2877

```
2841 Если (ObjectPath.IsValid() && Width != 0 && Height != 0)
2843   Объявляет — FThumbId ThumbId( ObjectPath, Width, Height ) ;
2845   Объявляет — const TSharedRef<FThumbnailInfo>* ThumbnailInfoPtr = ThumbnailToTextureMap.Find(ThumbId);
2846   Если ( ThumbnailInfoPtr )
2848     Вызывает UE_LOGF(LogThumbnails, Verbose, "Freeing thumbnail for %ls", *(*ThumbnailInfoPtr)->AssetData.GetFullName())
2850     Объявляет — TSharedRef<FThumbnailInfo> ThumbnailInfo = *ThumbnailInfoPtr;
2851     Вызывает ThumbnailToTextureMap.Remove(ThumbId)
2852     Вызывает ThumbnailsToRenderStack.Remove(ThumbnailInfo)
2853     Вызывает RealTimeThumbnails.Remove(ThumbnailInfo)
2854     Вызывает RealTimeThumbnailsToRender.Remove(ThumbnailInfo)
2856     Объявляет — FSlateTexture2DRHIRef* ThumbnailTexture = ThumbnailInfo->ThumbnailTexture;
2857     Вызывает ENQUEUE_RENDER_COMMAND(ReleaseThumbnailTextureData)( [ThumbnailTexture](FRHICommandListImmediate& RHICmdList) { ThumbnailTexture->ClearTextureData(); })
2863     Вызывает FreeThumbnails.Add( ThumbnailInfo )
2867   Если (FObjectThumbnail* ObjectThumbnail = LocalObjectThumbnailsCache.Find(ObjectPath))
2869     Если (ObjectThumbnail->GetCompressedDataSize() == 0)
2871       Вызывает ObjectThumbnail->CompressImageData()
2874     Вызывает ObjectThumbnail->EmptyUncompressedImageData()
```

<a id="sym-1116656"></a>

## FAssetThumbnailPool::FreeThumbnail::__anona6e444790f02

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2859 · function

```
FAssetThumbnailPool::FreeThumbnail::__anona6e444790f02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2859–2861

```
2858 Захват лямбды — [ThumbnailTexture]
2860 Вызывает ThumbnailTexture->ClearTextureData()
```

<a id="sym-1116657"></a>

## FAssetThumbnailPool::RefreshThumbnailsFor

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2879 · function

```
void FAssetThumbnailPool::RefreshThumbnailsFor(const FSoftObjectPath & ObjectPath)
```

AST · строки 2879–2888

```
2881 Цикл — for ( auto ThumbIt = ThumbnailToTextureMap.CreateIterator(); ThumbIt; ++ThumbIt)
2883   Если ( ThumbIt.Key().ObjectPath == ObjectPath )
2885     Вызывает RefreshThumbnailFor(ThumbIt.Key())
```

<a id="sym-1116658"></a>

## FAssetThumbnailPool::RefreshThumbnailFor

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2890 · function

```
void FAssetThumbnailPool::RefreshThumbnailFor(const FThumbId ThumbId)
```

AST · строки 2890–2898

```
2892 Объявляет — const TSharedRef<FThumbnailInfo>* ThumbnailInfoPtr = ThumbnailToTextureMap.Find( ThumbId );
2893 Если ( ThumbnailInfoPtr )
2895   Вызывает ThumbnailsToRenderStack.AddUnique( *ThumbnailInfoPtr )
2896   Вызывает UE_LOGF(LogThumbnails, Verbose, "Refresh thumbnail requested for %ls", *(*ThumbnailInfoPtr)->AssetData.GetFullName())
```

<a id="sym-1116659"></a>

## FAssetThumbnailPool::OnAssetLoaded

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2900 · function

```
void FAssetThumbnailPool::OnAssetLoaded(UObject * Asset)
```

AST · строки 2900–2907

```
2902 Если ( Asset != nullptr )
2904   Вызывает UE_LOGF(LogThumbnails, Verbose, "OnAssetLoaded %ls", *Asset->GetFullName())
2905   Вызывает RecentlyLoadedAssets.Emplace( Asset )
```

<a id="sym-1116660"></a>

## FAssetThumbnailPool::OnThumbnailDirtied

Source/Editor/UnrealEd/Private/AssetThumbnail.cpp, строка 2909 · function

```
void FAssetThumbnailPool::OnThumbnailDirtied(const FSoftObjectPath & ObjectPath)
```

AST · строки 2909–2920

```
2911 Вызывает UE_LOGF(LogThumbnails, Verbose, "OnThumbnailDirtied %ls", *ObjectPath.ToString())
2914 Если (FObjectThumbnail* ObjectThumbnail = LocalObjectThumbnailsCache.Find(ObjectPath))
2916   Вызывает ObjectThumbnail->MarkAsDirty()
2919 Вызывает RefreshThumbnailsFor( ObjectPath )
```

<a id="sym-1116661"></a>

## SAssetThumbnailToolTip::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/AssetThumbnailToolTip.h, строка 13 · function

```
SAssetThumbnailToolTip::SLATE_BEGIN_ARGS(SAssetThumbnailToolTip)
```

AST · строки 13–16

```
14 Инициализирует — : _AssetThumbnail() , _AlwaysExpandTooltip(false)
16 Пустое тело функции.
```

<a id="sym-1116662"></a>

## SAssetThumbnailToolTip::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/AssetThumbnailToolTip.h, строка 18 · prototype

```
SAssetThumbnailToolTip::SLATE_ARGUMENT(TSharedPtr<SAssetThumbnail>,AssetThumbnail)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1116663"></a>

## SAssetThumbnailToolTip::IsEmpty

Source/Editor/UnrealEd/Private/AssetThumbnailToolTip.h, строка 26 · prototype

```
bool SAssetThumbnailToolTip::IsEmpty() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116607)

Комментарий исходника

```
IToolTip interface
```

<a id="sym-1116664"></a>

## SAssetThumbnailToolTip::OnOpening

Source/Editor/UnrealEd/Private/AssetThumbnailToolTip.h, строка 28 · prototype

```
void SAssetThumbnailToolTip::OnOpening()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116608)

<a id="sym-1116665"></a>

## SAssetThumbnailToolTip::OnClosed

Source/Editor/UnrealEd/Private/AssetThumbnailToolTip.h, строка 30 · prototype

```
void SAssetThumbnailToolTip::OnClosed()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116609)

<a id="sym-1116666"></a>

## SAssetThumbnailToolTip::IsInteractive

Source/Editor/UnrealEd/Private/AssetThumbnailToolTip.h, строка 32 · prototype

```
bool SAssetThumbnailToolTip::IsInteractive() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116610)

<a id="sym-1116667"></a>

## FAssetSourceFilenameCache::FAssetSourceFilenameCache

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 21 · function

```
FAssetSourceFilenameCache::FAssetSourceFilenameCache()
```

AST · строки 21–43

```
22 Инициализирует — : CachePipe(UE_SOURCE_LOCATION)
24 Если (IsEngineExitRequested())
27   Завершает вызов без значения
30 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
32 Вызывает AssetRegistry.OnAssetsAdded().AddRaw(this, &FAssetSourceFilenameCache::HandleOnAssetsAdded)
33 Вызывает AssetRegistry.OnAssetsRemoved().AddRaw(this, &FAssetSourceFilenameCache::HandleOnAssetsRemoved)
34 Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FAssetSourceFilenameCache::HandleOnAssetRenamed)
36 Вызывает UAssetImportData::OnImportDataChanged.AddRaw(this, &FAssetSourceFilenameCache::HandleOnAssetUpdated)
38 Объявляет — TArray<FAssetData> Assets;
39 Если (AssetRegistry.GetAllAssets(Assets))
41   Вызывает HandleOnAssetsAdded(Assets)
```

<a id="sym-1116668"></a>

## FAssetSourceFilenameCache::Get

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 45 · function

```
FAssetSourceFilenameCache & FAssetSourceFilenameCache::Get()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static FAssetSourceFilenameCache Cache;
48 Возвращает Cache
```

<a id="sym-1116669"></a>

## FAssetSourceFilenameCache::Shutdown

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 51 · function

```
void FAssetSourceFilenameCache::Shutdown()
```

AST · строки 51–68

```
53 Объявляет — FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry");
54 Если (AssetRegistryModule)
56   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
57   Если (AssetRegistry)
59     Вызывает AssetRegistry->OnAssetsAdded().RemoveAll(this)
60     Вызывает AssetRegistry->OnAssetsRemoved().RemoveAll(this)
61     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
65 Вызывает AssetRenamedEvent.Clear()
67 Вызывает UAssetImportData::OnImportDataChanged.RemoveAll(this)
```

<a id="sym-1116670"></a>

## FAssetSourceFilenameCache::ExtractAssetImportInfo

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 70 · function

```
TOptional<FAssetImportInfo> FAssetSourceFilenameCache::ExtractAssetImportInfo(const FAssetData & AssetData)
```

AST · строки 70–93

```
72 Объявляет — static const FName LegacySourceFilePathName("SourceFile");
74 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag(UObject::SourceFileTagName());
75 Если (Result.IsSet())
77   Возвращает FAssetImportInfo::FromJson(Result.GetValue())
79 Иначе
81   Объявляет — FAssetDataTagMapSharedView::FFindTagResult ResultLegacy = AssetData.TagsAndValues.FindTag(LegacySourceFilePathName);
82   Если (ResultLegacy.IsSet())
84     Объявляет — FAssetImportInfo Legacy;
85     Вызывает Legacy.Insert(ResultLegacy.GetValue())
86     Возвращает Legacy
88   Иначе
90     Возвращает TOptional<FAssetImportInfo>()
```

<a id="sym-1116671"></a>

## FAssetSourceFilenameCache::HandleOnAssetsAdded

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 95 · function

```
void FAssetSourceFilenameCache::HandleOnAssetsAdded(TConstArrayView<FAssetData> Assets)
```

AST · строки 95–120

```
97 Вызывает CachePipe.Launch(UE_SOURCE_LOCATION, [this, Assets=TArray<FAssetData>(Assets)](){ TRACE_CPUPROFILER_EVENT_SCOPE(FAssetSourceFilenameCache::HandleOnAssetsAdded); const uint32 AssetCount = Assets.Num(); TArray<TOptional<FAssetImportInfo>> ImportDataList; ImportDataList.SetNum(AssetCount); ParallelFor(Assets.Num(), [&Assets, &ImportDataList](int32 Index) { ImportDataList[Index] = ExtractAssetImportInfo(Assets[Index]); }); SourceFileToObjectPathCache.Reserve(SourceFileToObjectPathCache.Num() + Assets.Num()); for (uint32 Index = 0; Index < AssetCount; Index++) { const TOptional<FAssetImportInfo>& ImportData = ImportDataList[Index]; if (ImportData.IsSet()) { for (const auto& SourceFile : ImportData->SourceFiles) { SourceFileToObjectPathCache.FindOrAdd(FPaths::GetCleanFilename(SourceFile.RelativeFilename)).Add(Assets[Index].GetSoftObjectPath()); } } } }, LowLevelTasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-1116672"></a>

## FAssetSourceFilenameCache::HandleOnAssetsAdded::__anond06dad950102

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 97 · function

```
FAssetSourceFilenameCache::HandleOnAssetsAdded::__anond06dad950102()
```

Лямбда AST · строки 97–119

```
97 Захват лямбды — [this, Assets=TArray<FAssetData>(Assets)]
98 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetSourceFilenameCache::HandleOnAssetsAdded)
99 Объявляет — const uint32 AssetCount = Assets.Num();
100 Объявляет — TArray<TOptional<FAssetImportInfo>> ImportDataList;
101 Вызывает ImportDataList.SetNum(AssetCount)
102 Вызывает ParallelFor(Assets.Num(), [&Assets, &ImportDataList](int32 Index) { ImportDataList[Index] = ExtractAssetImportInfo(Assets[Index]); })
107 Вызывает SourceFileToObjectPathCache.Reserve(SourceFileToObjectPathCache.Num() + Assets.Num())
108 Цикл — for (uint32 Index = 0; Index < AssetCount; Index++)
110   Объявляет — const TOptional<FAssetImportInfo>& ImportData = ImportDataList[Index];
111   Если (ImportData.IsSet())
113     Перебор — for (const auto& SourceFile : ImportData->SourceFiles)
115       Вызывает SourceFileToObjectPathCache.FindOrAdd(FPaths::GetCleanFilename(SourceFile.RelativeFilename)).Add(Assets[Index].GetSoftObjectPath())
```

<a id="sym-1116673"></a>

## FAssetSourceFilenameCache::HandleOnAssetsAdded::__anond06dad950102::__anond06dad950202

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 103 · function

```
FAssetSourceFilenameCache::HandleOnAssetsAdded::__anond06dad950102::__anond06dad950202(int32 Index)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&Assets, &ImportDataList]
104 Записывает в ImportDataList[Index] значение ExtractAssetImportInfo(Assets[Index])
```

<a id="sym-1116674"></a>

## FAssetSourceFilenameCache::HandleOnAssetsRemoved

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 122 · function

```
void FAssetSourceFilenameCache::HandleOnAssetsRemoved(TConstArrayView<FAssetData> Assets)
```

AST · строки 122–146

```
124 Вызывает CachePipe.Launch(UE_SOURCE_LOCATION, [this, Assets=TArray<FAssetData>(Assets)](){ TRACE_CPUPROFILER_EVENT_SCOPE(FAssetSourceFilenameCache::HandleOnAssetsRemoved); for (const FAssetData& AssetData : Assets) { TOptional<FAssetImportInfo> ImportData = ExtractAssetImportInfo(AssetData); if (ImportData.IsSet()) { for (auto& SourceFile : ImportData->SourceFiles) { FString CleanFilename = FPaths::GetCleanFilename(SourceFile.RelativeFilename); if (auto* Objects = SourceFileToObjectPathCache.Find(CleanFilename)) { Objects->Remove(AssetData.GetSoftObjectPath()); if (Objects->Num() == 0) { SourceFileToObjectPathCache.Remove(CleanFilename); } } } } } }, LowLevelTasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-1116675"></a>

## FAssetSourceFilenameCache::HandleOnAssetsRemoved::__anond06dad950302

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 124 · function

```
FAssetSourceFilenameCache::HandleOnAssetsRemoved::__anond06dad950302()
```

Лямбда AST · строки 124–145

```
124 Захват лямбды — [this, Assets=TArray<FAssetData>(Assets)]
125 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetSourceFilenameCache::HandleOnAssetsRemoved)
126 Перебор — for (const FAssetData& AssetData : Assets)
128   Объявляет — TOptional<FAssetImportInfo> ImportData = ExtractAssetImportInfo(AssetData);
129   Если (ImportData.IsSet())
131     Перебор — for (auto& SourceFile : ImportData->SourceFiles)
133       Объявляет — FString CleanFilename = FPaths::GetCleanFilename(SourceFile.RelativeFilename);
134       Если (auto* Objects = SourceFileToObjectPathCache.Find(CleanFilename))
136         Вызывает Objects->Remove(AssetData.GetSoftObjectPath())
137         Если (Objects->Num() == 0)
139           Вызывает SourceFileToObjectPathCache.Remove(CleanFilename)
```

<a id="sym-1116676"></a>

## FAssetSourceFilenameCache::HandleOnAssetRenamed

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 148 · function

```
void FAssetSourceFilenameCache::HandleOnAssetRenamed(const FAssetData & AssetData,const FString & OldPath)
```

AST · строки 148–174

```
151 Вызывает CachePipe.Launch(UE_SOURCE_LOCATION, [this, &AssetData, &OldPath]() { TOptional<FAssetImportInfo> ImportData = ExtractAssetImportInfo(AssetData); if (ImportData.IsSet()) { for (auto& SourceFile : ImportData->SourceFiles) { FString CleanFilename = FPaths::GetCleanFilename(SourceFile.RelativeFilename); if (auto* Objects = SourceFileToObjectPathCache.Find(CleanFilename)) { Objects->Remove(FSoftObjectPath(OldPath)); if (Objects->Num() == 0) { SourceFileToObjectPathCache.Remove(CleanFilename); } } SourceFileToObjectPathCache.FindOrAdd(CleanFilename).Add(AssetData.GetSoftObjectPath()); } } }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline).Wait()
173 Вызывает AssetRenamedEvent.Broadcast(AssetData, OldPath)
```

<a id="sym-1116677"></a>

## FAssetSourceFilenameCache::HandleOnAssetRenamed::__anond06dad950402

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 151 · function

```
FAssetSourceFilenameCache::HandleOnAssetRenamed::__anond06dad950402()
```

Лямбда AST · строки 151–171

```
151 Захват лямбды — [this, &AssetData, &OldPath]
152 Объявляет — TOptional<FAssetImportInfo> ImportData = ExtractAssetImportInfo(AssetData);
153 Если (ImportData.IsSet())
155   Перебор — for (auto& SourceFile : ImportData->SourceFiles)
157     Объявляет — FString CleanFilename = FPaths::GetCleanFilename(SourceFile.RelativeFilename);
159     Если (auto* Objects = SourceFileToObjectPathCache.Find(CleanFilename))
161       Вызывает Objects->Remove(FSoftObjectPath(OldPath))
162       Если (Objects->Num() == 0)
164         Вызывает SourceFileToObjectPathCache.Remove(CleanFilename)
168     Вызывает SourceFileToObjectPathCache.FindOrAdd(CleanFilename).Add(AssetData.GetSoftObjectPath())
```

<a id="sym-1116678"></a>

## FAssetSourceFilenameCache::HandleOnAssetUpdated

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 176 · function

```
void FAssetSourceFilenameCache::HandleOnAssetUpdated(const FAssetImportInfo & OldData,const UAssetImportData * ImportData)
```

AST · строки 176–200

```
179 Вызывает CachePipe.Launch(UE_SOURCE_LOCATION, [this, &OldData, ImportData]() { FSoftObjectPath ObjectPath = FSoftObjectPath(ImportData->GetOuter()); for (const auto& SourceFile : OldData.SourceFiles) { FString CleanFilename = FPaths::GetCleanFilename(SourceFile.RelativeFilename); if (auto* Objects = SourceFileToObjectPathCache.Find(CleanFilename)) { Objects->Remove(ObjectPath); if (Objects->Num() == 0) { SourceFileToObjectPathCache.Remove(CleanFilename); } } } for (const auto& SourceFile : ImportData->SourceData.SourceFiles) { SourceFileToObjectPathCache.FindOrAdd(FPaths::GetCleanFilename(SourceFile.RelativeFilename)).Add(ObjectPath); } }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline).Wait()
```

<a id="sym-1116679"></a>

## FAssetSourceFilenameCache::HandleOnAssetUpdated::__anond06dad950502

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 179 · function

```
FAssetSourceFilenameCache::HandleOnAssetUpdated::__anond06dad950502()
```

Лямбда AST · строки 179–199

```
179 Захват лямбды — [this, &OldData, ImportData]
180 Объявляет — FSoftObjectPath ObjectPath = FSoftObjectPath(ImportData->GetOuter());
182 Перебор — for (const auto& SourceFile : OldData.SourceFiles)
184   Объявляет — FString CleanFilename = FPaths::GetCleanFilename(SourceFile.RelativeFilename);
185   Если (auto* Objects = SourceFileToObjectPathCache.Find(CleanFilename))
187     Вызывает Objects->Remove(ObjectPath)
188     Если (Objects->Num() == 0)
190       Вызывает SourceFileToObjectPathCache.Remove(CleanFilename)
195 Перебор — for (const auto& SourceFile : ImportData->SourceData.SourceFiles)
197   Вызывает SourceFileToObjectPathCache.FindOrAdd(FPaths::GetCleanFilename(SourceFile.RelativeFilename)).Add(ObjectPath)
```

<a id="sym-1116680"></a>

## FAssetSourceFilenameCache::GetAssetsPertainingToFile

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 202 · function

```
TArray<FAssetData> FAssetSourceFilenameCache::GetAssetsPertainingToFile(const IAssetRegistry & Registry,const FString & AbsoluteFilename) const
```

AST · строки 202–240

```
204 Возвращает CachePipe.Launch(UE_SOURCE_LOCATION, [this, &Registry, &AbsoluteFilename]() { TArray<FAssetData> Assets; if (const auto* ObjectPaths = SourceFileToObjectPathCache.Find(FPaths::GetCleanFilename(AbsoluteFilename))) { for (const FSoftObjectPath& Path : *ObjectPaths) { FAssetData Asset = Registry.GetAssetByObjectPath(Path); TOptional<FAssetImportInfo> ImportInfo = ExtractAssetImportInfo(Asset); if (ImportInfo.IsSet()) { auto AssetPackagePath = FPackageName::LongPackageNameToFilename(Asset.PackagePath.ToString() / TEXT("")); // Attempt to find the matching source filename in the list of imported sorce files (generally there are only one of these) const bool bWasImportedFromFile = ImportInfo->SourceFiles.ContainsByPredicate([&](const FAssetImportInfo::FSourceFile& File){ if (AbsoluteFilename == FPaths::ConvertRelativePathToFull(AssetPackagePath / File.RelativeFilename) || AbsoluteFilename == FPaths::ConvertRelativePathToFull(File.RelativeFilename)) { return true; } return false; }); if (bWasImportedFromFile) { Assets.Emplace(); Swap(Asset, Assets[Assets.Num() - 1]); } } } } return Assets; }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline).GetResult()
```

<a id="sym-1116681"></a>

## FAssetSourceFilenameCache::GetAssetsPertainingToFile::__anond06dad950602

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 205 · function

```
FAssetSourceFilenameCache::GetAssetsPertainingToFile::__anond06dad950602()
```

Лямбда AST · строки 205–239

```
204 Захват лямбды — [this, &Registry, &AbsoluteFilename]
206 Объявляет — TArray<FAssetData> Assets;
207 Если (const auto* ObjectPaths = SourceFileToObjectPathCache.Find(FPaths::GetCleanFilename(AbsoluteFilename)))
209   Перебор — for (const FSoftObjectPath& Path : *ObjectPaths)
211     Объявляет — FAssetData Asset = Registry.GetAssetByObjectPath(Path);
212     Объявляет — TOptional<FAssetImportInfo> ImportInfo = ExtractAssetImportInfo(Asset);
213     Если (ImportInfo.IsSet())
215       Объявляет — auto AssetPackagePath = FPackageName::LongPackageNameToFilename(Asset.PackagePath.ToString() / TEXT(""));
218       Объявляет — const bool bWasImportedFromFile = ImportInfo->SourceFiles.ContainsByPredicate([&](const FAssetImportInfo::FSourceFile& File){ if (AbsoluteFilename == FPaths::ConvertRelativePathToFull(AssetPackagePath / File.RelativeFilename) || AbsoluteFilename == FPaths::ConvertRelativePathToFull(File.RelativeFilename)) { return true; } return false; });
229       Если (bWasImportedFromFile)
231         Вызывает Assets.Emplace()
232         Вызывает Swap(Asset, Assets[Assets.Num() - 1])
238 Возвращает Assets
```

<a id="sym-1116682"></a>

## FAssetSourceFilenameCache::GetAssetsPertainingToFile::__anond06dad950602::__anond06dad950702

Source/Editor/UnrealEd/Private/AutoReimport/AssetSourceFilenameCache.cpp, строка 218 · function

```
FAssetSourceFilenameCache::GetAssetsPertainingToFile::__anond06dad950602::__anond06dad950702(const FAssetImportInfo::FSourceFile& File)
```

Лямбда AST · строки 218–227

```
218 Захват лямбды — [&]
220 Если (AbsoluteFilename == FPaths::ConvertRelativePathToFull(AssetPackagePath / File.RelativeFilename) || AbsoluteFilename == FPaths::ConvertRelativePathToFull(File.RelativeFilename))
223   Возвращает true
226 Возвращает false
```

<a id="sym-1116683"></a>

## FStateMachine::FStateMachine

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 56 · function

```
FStateMachine::FStateMachine(ECurrentState InitialState)
```

AST · строки 56–56

```
56 Инициализирует — : CurrentState(InitialState)
56 Пустое тело функции.
```

<a id="sym-1116684"></a>

## FStateMachine::Add

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 59 · function

```
void FStateMachine::Add(ECurrentState State,EStateMachineNode NodeType,FunctionType && Function)
```

AST · строки 59–62

```
61 Вызывает Nodes.Add(State, FStateMachineNode(NodeType, MoveTemp(Function)))
```

<a id="sym-1116685"></a>

## FStateMachine::SetState

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 65 · function

```
void FStateMachine::SetState(ECurrentState NewState)
```

Выполняет присваивание CurrentState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в CurrentState значение NewState
```

<a id="sym-1116686"></a>

## FStateMachine::Tick

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 71 · function

```
void FStateMachine::Tick(const DirectoryWatcher::FTimeLimit & TimeLimit)
```

AST · строки 71–86

```
73 Цикл с условием — while (!TimeLimit.Exceeded())
75   Объявляет — const FStateMachineNode& State = Nodes[CurrentState];
76   Объявляет — TOptional<ECurrentState> NewState = State.Endpoint(TimeLimit);
77   Если (NewState.IsSet())
79     Записывает в CurrentState значение NewState.GetValue()
81   Иначе
81     Если (State.Type == EStateMachineNode::CallOnce)
83       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1116687"></a>

## FStateMachine::FStateMachineNode::FStateMachineNode

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 97 · function

```
FStateMachine::FStateMachineNode::FStateMachineNode(EStateMachineNode InType,FunctionType && InEndpoint)
```

AST · строки 97–97

```
97 Инициализирует — : Endpoint(MoveTemp(InEndpoint)), Type(InType)
97 Пустое тело функции.
```

<a id="sym-1116688"></a>

## FAutoReimportManager::FAutoReimportManager

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 117 · prototype

```
FAutoReimportManager::FAutoReimportManager()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116726)

<a id="sym-1116689"></a>

## FAutoReimportManager::~FAutoReimportManager

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 118 · prototype

```
FAutoReimportManager::~FAutoReimportManager()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116736)

<a id="sym-1116690"></a>

## FAutoReimportManager::GetMonitoredDirectories

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 121 · prototype

```
TArray<FPathAndMountPoint> FAutoReimportManager::GetMonitoredDirectories() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116737)

Комментарий исходника

```
Get a list of currently monitored directories
```

<a id="sym-1116691"></a>

## FAutoReimportManager::IgnoreNewFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 124 · prototype

```
void FAutoReimportManager::IgnoreNewFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116738)

Комментарий исходника

```
Report an external change to the manager, such that a subsequent equal change reported by the os be ignored
```

<a id="sym-1116692"></a>

## FAutoReimportManager::IgnoreFileModification

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 125 · prototype

```
void FAutoReimportManager::IgnoreFileModification(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116739)

<a id="sym-1116693"></a>

## FAutoReimportManager::IgnoreMovedFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 126 · prototype

```
void FAutoReimportManager::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116740)

<a id="sym-1116694"></a>

## FAutoReimportManager::IgnoreDeletedFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 127 · prototype

```
void FAutoReimportManager::IgnoreDeletedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116741)

<a id="sym-1116695"></a>

## FAutoReimportManager::AddRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 130 · prototype

```
int32 FAutoReimportManager::AddRuntimeMonitoredDirectory(const FAutoReimportDirectoryConfig & Directory)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116773)

Комментарий исходника

```
Add a directory to watch at runtime. Directories added this way are not saved in the settings. Returns a handle that can be passed to RemoveRuntimeMonitoredDirectory.
```

<a id="sym-1116696"></a>

## FAutoReimportManager::RemoveRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 133 · prototype

```
void FAutoReimportManager::RemoveRuntimeMonitoredDirectory(const int32 Handle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116774)

Комментарий исходника

```
Remove runtime directory with the given handle.
```

<a id="sym-1116697"></a>

## FAutoReimportManager::Destroy

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 136 · prototype

```
void FAutoReimportManager::Destroy()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116742)

Комментарий исходника

```
Destroy this manager
```

<a id="sym-1116698"></a>

## FAutoReimportManager::Tick

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 141 · prototype

```
void FAutoReimportManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116767)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-1116699"></a>

## FAutoReimportManager::GetTickableTickType

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 142 · function

```
ETickableTickType FAutoReimportManager::GetTickableTickType() const
```

AST · строки 142–142

```
142 Возвращает ETickableTickType::Conditional
```

<a id="sym-1116700"></a>

## FAutoReimportManager::IsTickable

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 145 · function

```
bool FAutoReimportManager::IsTickable() const
```

Возвращает результат применения оператора ! к GIsAutomationTesting.

AST · строки 145–145

```
145 Возвращает !GIsAutomationTesting
```

<a id="sym-1116701"></a>

## FAutoReimportManager::GetStatId

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 147 · prototype

```
TStatId FAutoReimportManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116768)

<a id="sym-1116702"></a>

## FAutoReimportManager::AddReferencedObjects

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 150 · prototype

```
void FAutoReimportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116769)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1116703"></a>

## FAutoReimportManager::GetReferencerName

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 151 · function

```
FString FAutoReimportManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAutoReimportManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает TEXT("FAutoReimportManager")
```

<a id="sym-1116704"></a>

## FAutoReimportManager::OnContentPathChanged

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 159 · prototype

```
void FAutoReimportManager::OnContentPathChanged(const FString & InAssetPath,const FString & FileSystemPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116772)

Комментарий исходника

```
Called when a new asset path has been mounted or unmounted
```

<a id="sym-1116705"></a>

## FAutoReimportManager::OnAssetRenamed

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 162 · prototype

```
void FAutoReimportManager::OnAssetRenamed(const FAssetData & AssetData,const FString & OldPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116743)

Комментарий исходника

```
Called when an asset has been renamed
```

<a id="sym-1116706"></a>

## FAutoReimportManager::HandleLoadingSavingSettingChanged

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 167 · prototype

```
void FAutoReimportManager::HandleLoadingSavingSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116770)

Комментарий исходника

```
Callback for when an editor user setting has changed
```

<a id="sym-1116707"></a>

## FAutoReimportManager::SetMonitorsDirty

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 170 · prototype

```
void FAutoReimportManager::SetMonitorsDirty()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116771)

Комментарий исходника

```
Schedule monitors to be updated after a delay
```

<a id="sym-1116708"></a>

## FAutoReimportManager::SetUpDirectoryMonitors

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 173 · prototype

```
void FAutoReimportManager::SetUpDirectoryMonitors()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116775)

Комментарий исходника

```
Set up monitors to all the monitored content directories
```

<a id="sym-1116709"></a>

## FAutoReimportManager::GetAllFactoryExtensions

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 176 · prototype

```
FString FAutoReimportManager::GetAllFactoryExtensions()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116777)

Комментарий исходника

```
Retrieve a semi-colon separated string of file extensions supported by all available editor import factories
```

<a id="sym-1116710"></a>

## FAutoReimportManager::GetNumUnprocessedChanges

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 181 · prototype

```
int32 FAutoReimportManager::GetNumUnprocessedChanges() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116745)

Комментарий исходника

```
Get the number of unprocessed changes that are not part of the current processing operation
```

<a id="sym-1116711"></a>

## FAutoReimportManager::PopupateMessageLogWithPendingChanges

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 184 · prototype

```
void FAutoReimportManager::PopupateMessageLogWithPendingChanges(FMessageLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116747)

Комментарий исходника

```
Populate the message log with a list of pending changes to files
```

<a id="sym-1116712"></a>

## FAutoReimportManager::Idle

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 194 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::Idle()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116765)

Комментарий исходника

```
Idle processing
```

<a id="sym-1116713"></a>

## FAutoReimportManager::PromptUser

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 197 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::PromptUser()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116750)

Комментарий исходника

```
Prompt the user whether they would like to import the changes
```

<a id="sym-1116714"></a>

## FAutoReimportManager::InitializeOperation

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 200 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::InitializeOperation()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116756)

Комментарий исходника

```
Set up the initial work for the import operation
```

<a id="sym-1116715"></a>

## FAutoReimportManager::ProcessAdditions

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 203 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::ProcessAdditions(const DirectoryWatcher::FTimeLimit & TimeLimit)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116757)

Комментарий исходника

```
Process any remaining pending additions we have
```

<a id="sym-1116716"></a>

## FAutoReimportManager::SavePackages

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 206 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::SavePackages()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116761)

Комментарий исходника

```
Save any packages that were created inside ProcessAdditions
```

<a id="sym-1116717"></a>

## FAutoReimportManager::ProcessModifications

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 209 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::ProcessModifications(const DirectoryWatcher::FTimeLimit & TimeLimit)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116759)

Комментарий исходника

```
Process any remaining pending modifications we have
```

<a id="sym-1116718"></a>

## FAutoReimportManager::ProcessDeletions

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 212 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::ProcessDeletions()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116760)

Комментарий исходника

```
Process any remaining pending deletions we have
```

<a id="sym-1116719"></a>

## FAutoReimportManager::Paused

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 215 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::Paused()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116763)

Комментарий исходника

```
Wait for a user's input. Just updates the progress text for now
```

<a id="sym-1116720"></a>

## FAutoReimportManager::Abort

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 218 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::Abort()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116764)

Комментарий исходника

```
Abort the process
```

<a id="sym-1116721"></a>

## FAutoReimportManager::Cleanup

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 221 · prototype

```
void FAutoReimportManager::Cleanup()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116766)

Комментарий исходника

```
Cleanup an operation that just processed some changes
```

<a id="sym-1116722"></a>

## FAutoReimportManager::HandlePauseAbort

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 224 · prototype

```
TOptional<ECurrentState> FAutoReimportManager::HandlePauseAbort(ECurrentState InCurrentState)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116762)

Комментарий исходника

```
Check whether we should pause the operation or not
```

<a id="sym-1116723"></a>

## FAutoReimportManager::GetConfirmNotificationText

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 227 · prototype

```
FText FAutoReimportManager::GetConfirmNotificationText() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116749)

Комментарий исходника

```
Get the text to display on the confirmation notification
```

<a id="sym-1116724"></a>

## FAutoReimportManager::OnPauseClicked

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 258 · function

```
void FAutoReimportManager::OnPauseClicked()
```

AST · строки 258–266

```
260 Выбор ветви — switch (State)
262   Ветка EProcessState::Paused
262     Записывает в State значение EProcessState::Running
262     Выходит из ближайшего цикла или switch — break;
263   Ветка EProcessState::Running
263     Записывает в State значение EProcessState::Paused
263     Выходит из ближайшего цикла или switch — break;
264   Ветка default
264     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1116725"></a>

## FAutoReimportManager::OnAbortClicked

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 267 · function

```
void FAutoReimportManager::OnAbortClicked()
```

Выполняет присваивание State из EProcessState::Aborted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в State значение EProcessState::Aborted
```

<a id="sym-1116726"></a>

## FAutoReimportManager::FAutoReimportManager

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 274 · function

```
FAutoReimportManager::FAutoReimportManager()
```

AST · строки 274–310

```
275 Инициализирует — : StateMachine(ECurrentState::Idle) , bGuardAssetChanges(false) , PausedState(ECurrentState::Idle)
279 Объявляет — UEditorLoadingSavingSettings* Settings = GetMutableDefault<UEditorLoadingSavingSettings>();
280 Вызывает Settings->OnSettingChanged().AddRaw(this, &FAutoReimportManager::HandleLoadingSavingSettingChanged)
282 Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FAutoReimportManager::OnContentPathChanged)
283 Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FAutoReimportManager::OnContentPathChanged)
285 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
286 Если (!MessageLogModule.IsRegisteredLogListing("AssetReimport"))
288   Вызывает MessageLogModule.RegisterLogListing("AssetReimport", LOCTEXT("AssetReimportLabel", "Asset Reimport"))
291 Вызывает FAssetSourceFilenameCache::Get().OnAssetRenamed().AddRaw(this, &FAutoReimportManager::OnAssetRenamed)
294 Если (Settings->bMonitorContentDirectories)
296   Вызывает SetUpDirectoryMonitors()
299 Записывает в State значение EProcessState::Running
301 Вызывает StateMachine.Add(ECurrentState::Idle, EStateMachineNode::CallOnce, [this](const DirectoryWatcher::FTimeLimit& T){ return this->Idle(); })
302 Вызывает StateMachine.Add(ECurrentState::Paused, EStateMachineNode::CallOnce, [this](const DirectoryWatcher::FTimeLimit& T){ return this->Paused(); })
303 Вызывает StateMachine.Add(ECurrentState::Aborting, EStateMachineNode::CallOnce, [this](const DirectoryWatcher::FTimeLimit& T){ return this->Abort(); })
304 Вызывает StateMachine.Add(ECurrentState::PromptUser, EStateMachineNode::CallOnce, [this](const DirectoryWatcher::FTimeLimit& T){ return this->PromptUser(); })
305 Вызывает StateMachine.Add(ECurrentState::Initializing, EStateMachineNode::CallOnce, [this](const DirectoryWatcher::FTimeLimit& T){ return this->InitializeOperation(); })
306 Вызывает StateMachine.Add(ECurrentState::ProcessAdditions, EStateMachineNode::CallMany, [this](const DirectoryWatcher::FTimeLimit& T){ return this->ProcessAdditions(T); })
307 Вызывает StateMachine.Add(ECurrentState::ProcessModifications, EStateMachineNode::CallMany, [this](const DirectoryWatcher::FTimeLimit& T){ return this->ProcessModifications(T); })
308 Вызывает StateMachine.Add(ECurrentState::ProcessDeletions, EStateMachineNode::CallMany, [this](const DirectoryWatcher::FTimeLimit& T){ return this->ProcessDeletions(); })
309 Вызывает StateMachine.Add(ECurrentState::SavePackages, EStateMachineNode::CallOnce, [this](const DirectoryWatcher::FTimeLimit& T){ return this->SavePackages(); })
```

<a id="sym-1116727"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750102

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 301 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750102(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает this->Idle()
```

<a id="sym-1116728"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750202

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 302 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750202(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — [this]
302 Возвращает this->Paused()
```

<a id="sym-1116729"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750302

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 303 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750302(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [this]
303 Возвращает this->Abort()
```

<a id="sym-1116730"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750402

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 304 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750402(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [this]
304 Возвращает this->PromptUser()
```

<a id="sym-1116731"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750502

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 305 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750502(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [this]
305 Возвращает this->InitializeOperation()
```

<a id="sym-1116732"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750602

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 306 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750602(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — [this]
306 Возвращает this->ProcessAdditions(T)
```

<a id="sym-1116733"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750702

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 307 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750702(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Возвращает this->ProcessModifications(T)
```

<a id="sym-1116734"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750802

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 308 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750802(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [this]
308 Возвращает this->ProcessDeletions()
```

<a id="sym-1116735"></a>

## FAutoReimportManager::FAutoReimportManager::__anon94c9e9750902

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 309 · function

```
FAutoReimportManager::FAutoReimportManager::__anon94c9e9750902(const DirectoryWatcher::FTimeLimit& T)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [this]
309 Возвращает this->SavePackages()
```

<a id="sym-1116736"></a>

## FAutoReimportManager::~FAutoReimportManager

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 312 · function

```
FAutoReimportManager::~FAutoReimportManager()
```

AST · строки 312–318

```
314 Если (ConfirmNotification.IsValid())
316   Вызывает ConfirmNotification->SetText(FText())
```

<a id="sym-1116737"></a>

## FAutoReimportManager::GetMonitoredDirectories

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 320 · function

```
TArray<FPathAndMountPoint> FAutoReimportManager::GetMonitoredDirectories() const
```

AST · строки 320–328

```
322 Объявляет — TArray<FPathAndMountPoint> Dirs;
323 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
325   Вызывает Dirs.Emplace(Monitor->GetDirectory(), Monitor->GetMountPoint())
327 Возвращает Dirs
```

<a id="sym-1116738"></a>

## FAutoReimportManager::IgnoreNewFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 330 · function

```
void FAutoReimportManager::IgnoreNewFile(const FString & Filename)
```

AST · строки 330–339

```
332 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
334   Если (Filename.StartsWith(Monitor->GetDirectory()))
336     Вызывает Monitor->IgnoreNewFile(Filename)
```

<a id="sym-1116739"></a>

## FAutoReimportManager::IgnoreFileModification

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 341 · function

```
void FAutoReimportManager::IgnoreFileModification(const FString & Filename)
```

AST · строки 341–350

```
343 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
345   Если (Filename.StartsWith(Monitor->GetDirectory()))
347     Вызывает Monitor->IgnoreFileModification(Filename)
```

<a id="sym-1116740"></a>

## FAutoReimportManager::IgnoreMovedFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 352 · function

```
void FAutoReimportManager::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

AST · строки 352–372

```
354 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
356   Объявляет — const bool bSrcInFolder = SrcFilename.StartsWith(Monitor->GetDirectory());
357   Объявляет — const bool bDstInFolder = DstFilename.StartsWith(Monitor->GetDirectory());
359   Если (bSrcInFolder && bDstInFolder)
361     Вызывает Monitor->IgnoreMovedFile(SrcFilename, DstFilename)
363   Иначе
363     Если (bSrcInFolder)
365       Вызывает Monitor->IgnoreDeletedFile(SrcFilename)
367     Иначе
367       Если (bDstInFolder)
369         Вызывает Monitor->IgnoreNewFile(DstFilename)
```

<a id="sym-1116741"></a>

## FAutoReimportManager::IgnoreDeletedFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 374 · function

```
void FAutoReimportManager::IgnoreDeletedFile(const FString & Filename)
```

AST · строки 374–383

```
376 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
378   Если (Filename.StartsWith(Monitor->GetDirectory()))
380     Вызывает Monitor->IgnoreDeletedFile(Filename)
```

<a id="sym-1116742"></a>

## FAutoReimportManager::Destroy

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 385 · function

```
void FAutoReimportManager::Destroy()
```

AST · строки 385–408

```
387 Объявляет — FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry");
388 Если (AssetRegistryModule)
390   Вызывает FAssetSourceFilenameCache::Get().OnAssetRenamed().RemoveAll(this)
391   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
392   Если (AssetRegistry)
394     Вызывает AssetRegistry->OnInMemoryAssetDeleted().RemoveAll(this)
398 Если (UEditorLoadingSavingSettings* Settings = GetMutableDefault<UEditorLoadingSavingSettings>())
400   Вызывает Settings->OnSettingChanged().RemoveAll(this)
403 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
404 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
407 Вызывает DirectoryMonitors.Empty()
```

<a id="sym-1116743"></a>

## FAutoReimportManager::OnAssetRenamed

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 410 · function

```
void FAutoReimportManager::OnAssetRenamed(const FAssetData & AssetData,const FString & OldPath)
```

AST · строки 410–491

```
412 Если (bGuardAssetChanges)
414   Завершает вызов без значения
424 Объявляет — TOptional<FAssetImportInfo> ImportInfo = FAssetSourceFilenameCache::ExtractAssetImportInfo(AssetData);
425 Если (!ImportInfo.IsSet() || ImportInfo->SourceFiles.Num() != 1)
427   Завершает вызов без значения
430 Объявляет — const FString& RelativeFilename = ImportInfo->SourceFiles[0].RelativeFilename;
432 Объявляет — FString OldPackagePath = FPackageName::GetLongPackagePath(OldPath) / TEXT("");
433 Объявляет — FString NewReimportPath;
436 Если (!RelativeFilename.GetCharArray().ContainsByPredicate([](const TCHAR Char) { return Char == '/' || Char == '\\'; }))
439   Объявляет — const FString AbsoluteSrcPath = FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(OldPackagePath));
440   Объявляет — const FString AbsoluteDstPath = FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(AssetData.PackagePath.ToString() / TEXT("")));
442   Объявляет — const FString OldAssetName = FPackageName::GetLongPackageAssetName(FPackageName::ObjectPathToPackageName(OldPath));
443   Объявляет — FString NewFileName = FPaths::GetBaseFilename(RelativeFilename);
445   Объявляет — bool bRequireReimportPathUpdate = false;
446   Если (UPackageTools::SanitizePackageName(NewFileName) == OldAssetName)
448     Записывает в NewFileName значение AssetData.AssetName.ToString()
449     Записывает в bRequireReimportPathUpdate значение true
452   Объявляет — const FString SrcFile = AbsoluteSrcPath / RelativeFilename;
453   Объявляет — const FString DstFile = AbsoluteDstPath / NewFileName + TEXT(".") + FPaths::GetExtension(RelativeFilename);
457   Объявляет — const IAssetRegistry& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
458   Если (Utils::FindAssetsPertainingToFile(Registry, SrcFile).Num() == 0)
460     Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*DstFile) && IFileManager::Get().Move(*DstFile, *SrcFile, false /*bReplace */, false, true /* attributes */, true /* don't retry */))
463       Вызывает IgnoreMovedFile(SrcFile, DstFile)
465       Если (bRequireReimportPathUpdate)
467         Записывает в NewReimportPath значение DstFile
473 Если (NewReimportPath.IsEmpty() && FPackageName::GetLongPackagePath(OldPath) != AssetData.PackagePath.ToString())
476   Объявляет — FString OldSourceFilePath = FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(OldPackagePath), RelativeFilename);
477   Если (FPaths::FileExists(OldSourceFilePath))
479     Записывает в NewReimportPath значение MoveTemp(OldSourceFilePath)
483 Если (!NewReimportPath.IsEmpty())
485   Объявляет — TArray<FString> Paths;
486   Вызывает Paths.Add(NewReimportPath)
489   Вызывает FReimportManager::Instance()->UpdateReimportPaths(AssetData.GetAsset(), Paths)
```

<a id="sym-1116744"></a>

## FAutoReimportManager::OnAssetRenamed::__anon94c9e9750a02

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 436 · function

```
FAutoReimportManager::OnAssetRenamed::__anon94c9e9750a02(const TCHAR Char)
```

Лямбда AST · строки 436–436

```
436 Захват лямбды — []
436 Возвращает Char == '/' || Char == '\\'
```

<a id="sym-1116745"></a>

## FAutoReimportManager::GetNumUnprocessedChanges

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 493 · function

```
int32 FAutoReimportManager::GetNumUnprocessedChanges() const
```

AST · строки 493–498

```
495 Возвращает Utils::Reduce(DirectoryMonitors, [](const TUniquePtr<FContentDirectoryMonitor>& Monitor, int32 Total){ return Total + Monitor->GetNumUnprocessedChanges(); }, 0)
```

<a id="sym-1116746"></a>

## FAutoReimportManager::GetNumUnprocessedChanges::__anon94c9e9750b02

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 495 · function

```
FAutoReimportManager::GetNumUnprocessedChanges::__anon94c9e9750b02(const TUniquePtr<FContentDirectoryMonitor>& Monitor, int32 Total)
```

Лямбда AST · строки 495–497

```
495 Захват лямбды — []
496 Возвращает Total + Monitor->GetNumUnprocessedChanges()
```

<a id="sym-1116747"></a>

## FAutoReimportManager::PopupateMessageLogWithPendingChanges

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 500 · function

```
void FAutoReimportManager::PopupateMessageLogWithPendingChanges(FMessageLog & MessageLog) const
```

AST · строки 500–531

```
502 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
504   Объявляет — const FString& BasePath = Monitor->GetDirectory();
506   Вызывает Monitor->IterateUnprocessedChanges([&MessageLog, &BasePath](const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange){ FText ThisMessage; FString FullFilename = BasePath / Transaction.Filename.Get(); switch(Transaction.Action) { case DirectoryWatcher::EFileAction::Added: ThisMessage = FText::Format(LOCTEXT("PendingChange_Add", "'{0}' has been created."), FText::FromString(FullFilename)); break; case DirectoryWatcher::EFileAction::Removed: ThisMessage = FText::Format(LOCTEXT("PendingChange_Delete", "'{0}' has been deleted."), FText::FromString(FullFilename)); break; case DirectoryWatcher::EFileAction::Modified: ThisMessage = FText::Format(LOCTEXT("PendingChange_Modified", "'{0}' has been modified."), FText::FromString(FullFilename)); break; case DirectoryWatcher::EFileAction::Moved: ThisMessage = FText::Format(LOCTEXT("PendingChange_Moved", "'{0}' has been moved/renamed to {1}."), FText::FromString(BasePath / Transaction.MovedFromFilename.Get()), FText::FromString(FullFilename)); break; } MessageLog.Message(EMessageSeverity::Info, ThisMessage); return true; })
```

<a id="sym-1116748"></a>

## FAutoReimportManager::PopupateMessageLogWithPendingChanges::__anon94c9e9750c02

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 506 · function

```
FAutoReimportManager::PopupateMessageLogWithPendingChanges::__anon94c9e9750c02(const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange)
```

Лямбда AST · строки 506–529

```
506 Захват лямбды — [&MessageLog, &BasePath]
507 Объявляет — FText ThisMessage;
508 Объявляет — FString FullFilename = BasePath / Transaction.Filename.Get();
509 Выбор ветви — switch(Transaction.Action)
511   Ветка DirectoryWatcher::EFileAction::Added
512     Записывает в ThisMessage значение FText::Format(LOCTEXT("PendingChange_Add", "'{0}' has been created."), FText::FromString(FullFilename))
513     Выходит из ближайшего цикла или switch — break;
515   Ветка DirectoryWatcher::EFileAction::Removed
516     Записывает в ThisMessage значение FText::Format(LOCTEXT("PendingChange_Delete", "'{0}' has been deleted."), FText::FromString(FullFilename))
517     Выходит из ближайшего цикла или switch — break;
519   Ветка DirectoryWatcher::EFileAction::Modified
520     Записывает в ThisMessage значение FText::Format(LOCTEXT("PendingChange_Modified", "'{0}' has been modified."), FText::FromString(FullFilename))
521     Выходит из ближайшего цикла или switch — break;
523   Ветка DirectoryWatcher::EFileAction::Moved
524     Записывает в ThisMessage значение FText::Format(LOCTEXT("PendingChange_Moved", "'{0}' has been moved/renamed to {1}."), FText::FromString(BasePath / Transaction.MovedFromFilename.Get()), FText::FromString(FullFilename))
525     Выходит из ближайшего цикла или switch — break;
527 Вызывает MessageLog.Message(EMessageSeverity::Info, ThisMessage)
528 Возвращает true
```

<a id="sym-1116749"></a>

## FAutoReimportManager::GetConfirmNotificationText

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 533 · function

```
FText FAutoReimportManager::GetConfirmNotificationText() const
```

AST · строки 533–545

```
535 Объявляет — const int32 TotalWork = GetNumUnprocessedChanges();
536 Если (TotalWork == 1)
538   Возвращает LOCTEXT("UserConfirmationTextSingle", "A change to a source content file has been detected.\nWould you like to import it?")
540 Иначе
540   Если (TotalWork > 1)
542     Возвращает FText::Format(LOCTEXT("UserConfirmationTextMultiple", "{0} changes to source content files have been detected.\nWould you like to import them?"), FText::AsNumber(TotalWork))
544 Возвращает FText()
```

<a id="sym-1116750"></a>

## FAutoReimportManager::PromptUser

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 547 · function

```
TOptional<ECurrentState> FAutoReimportManager::PromptUser()
```

AST · строки 547–649

```
549 Объявляет — UEditorLoadingSavingSettings* Settings = GetMutableDefault<UEditorLoadingSavingSettings>();
552 Если (Settings->bPromptBeforeAutoImporting && !ConfirmNotification.IsValid())
554   Объявляет — FNotificationInfo Info(FText::GetEmpty());
555   Записывает в Info.bFireAndForget значение false
556   Записывает в Info.bUseLargeFont значение false
558   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("ImportButtonText", "Import"), FText(), FSimpleDelegate::CreateLambda([this, Settings]{ Settings->PostEditChange(); State = EProcessState::Running; }), SNotificationItem::CS_None ))
567   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("DontImportButtonText", "Don't Import"), FText(), FSimpleDelegate::CreateLambda([this, Settings]{ // going back into idle PausedState = ECurrentState::Aborting; State = EProcessState::Running; if (!Settings->bPromptBeforeAutoImporting) { // User clicked Don't import, with a don't show again. Disable auto reimport Settings->bMonitorContentDirectories = false; Settings->PostEditChange(); } }), SNotificationItem::CS_None ))
585   Записывает в Info.CheckBoxText значение LOCTEXT("DontAskAgain", "Don't ask again")
586   Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>::Create(TAttribute<ECheckBoxState>::FGetter::CreateStatic([]{ return GetDefault<UEditorLoadingSavingSettings>()->bPromptBeforeAutoImporting ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }))
589   Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic([](ECheckBoxState NewState){ GetMutableDefault<UEditorLoadingSavingSettings>()->bPromptBeforeAutoImporting = NewState == ECheckBoxState::Unchecked; })
593   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([this]{ FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog"); FMessageLog MessageLog("AssetReimport"); MessageLog.NewPage(FText::Format(LOCTEXT("WhatChangedMessageLogPageLabel", "Detailed File System Changes from {0}"), FText::AsTime(FDateTime::UtcNow()))); PopupateMessageLogWithPendingChanges(MessageLog); MessageLogModule.OpenMessageLog("AssetReimport"); })
601   Записывает в Info.HyperlinkText значение LOCTEXT("UserConfirmationHyperlink", "What Changed?")
603   Записывает в ConfirmNotification значение FSlateNotificationManager::Get().AddNotification(Info)
605   Записывает в State значение EProcessState::Paused
609 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
611   Вызывает Monitor->Tick()
614 Если (ConfirmNotification.IsValid())
616   Вызывает ConfirmNotification->SetText(GetConfirmNotificationText())
620 Если (State == EProcessState::Paused)
622   Возвращает TOptional<ECurrentState>()
625 Если (ConfirmNotification.IsValid())
627   Вызывает ConfirmNotification->SetEnabled(false)
628   Вызывает ConfirmNotification->SetCompletionState(SNotificationItem::CS_Success)
629   Вызывает ConfirmNotification->ExpireAndFadeout()
630   Записывает в ConfirmNotification значение nullptr
633 Если (PausedState != ECurrentState::PromptUser)
635   Возвращает PausedState
638 Записывает в PausedState значение ECurrentState::Idle
641 Если (!Settings->bMonitorContentDirectories)
643   Возвращает ECurrentState::Aborting
645 Иначе
647   Возвращает ECurrentState::Initializing
```

<a id="sym-1116751"></a>

## FAutoReimportManager::PromptUser::__anon94c9e9750d02

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 561 · function

```
FAutoReimportManager::PromptUser::__anon94c9e9750d02
```

Лямбда AST · строки 561–564

```
561 Захват лямбды — [this, Settings]
562 Вызывает Settings->PostEditChange()
563 Записывает в State значение EProcessState::Running
```

<a id="sym-1116752"></a>

## FAutoReimportManager::PromptUser::__anon94c9e9750e02

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 570 · function

```
FAutoReimportManager::PromptUser::__anon94c9e9750e02
```

Лямбда AST · строки 570–581

```
570 Захват лямбды — [this, Settings]
572 Записывает в PausedState значение ECurrentState::Aborting
573 Записывает в State значение EProcessState::Running
575 Если (!Settings->bPromptBeforeAutoImporting)
578   Записывает в Settings->bMonitorContentDirectories значение false
579   Вызывает Settings->PostEditChange()
```

<a id="sym-1116753"></a>

## FAutoReimportManager::PromptUser::__anon94c9e9750f02

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 586 · function

```
FAutoReimportManager::PromptUser::__anon94c9e9750f02
```

Лямбда AST · строки 586–588

```
586 Захват лямбды — []
587 Возвращает GetDefault<UEditorLoadingSavingSettings>()->bPromptBeforeAutoImporting ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-1116754"></a>

## FAutoReimportManager::PromptUser::__anon94c9e9751002

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 589 · function

```
FAutoReimportManager::PromptUser::__anon94c9e9751002(ECheckBoxState NewState)
```

Лямбда AST · строки 589–591

```
589 Захват лямбды — []
590 Записывает в GetMutableDefault<UEditorLoadingSavingSettings>()->bPromptBeforeAutoImporting значение NewState == ECheckBoxState::Unchecked
```

<a id="sym-1116755"></a>

## FAutoReimportManager::PromptUser::__anon94c9e9751102

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 593 · function

```
FAutoReimportManager::PromptUser::__anon94c9e9751102
```

Лямбда AST · строки 593–600

```
593 Захват лямбды — [this]
594 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
596 Объявляет — FMessageLog MessageLog("AssetReimport");
597 Вызывает MessageLog.NewPage(FText::Format(LOCTEXT("WhatChangedMessageLogPageLabel", "Detailed File System Changes from {0}"), FText::AsTime(FDateTime::UtcNow())))
598 Вызывает PopupateMessageLogWithPendingChanges(MessageLog)
599 Вызывает MessageLogModule.OpenMessageLog("AssetReimport")
```

<a id="sym-1116756"></a>

## FAutoReimportManager::InitializeOperation

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 651 · function

```
TOptional<ECurrentState> FAutoReimportManager::InitializeOperation()
```

AST · строки 651–675

```
653 Объявляет — int32 TotalWork = 0;
654 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
656   Обновляет TotalWork операцией += с Monitor->StartProcessing()
659 Если (TotalWork > 0)
661   Если (!FeedbackContextOverride.IsValid())
664     Записывает в FeedbackContextOverride значение MakeShareable(new FReimportFeedbackContext( FSimpleDelegate::CreateSP(this, &FAutoReimportManager::OnPauseClicked), FSimpleDelegate::CreateSP(this, &FAutoReimportManager::OnAbortClicked)) )
670   Вызывает FeedbackContextOverride->Show(TotalWork)
671   Возвращает ECurrentState::ProcessAdditions
674 Возвращает ECurrentState::Idle
```

<a id="sym-1116757"></a>

## FAutoReimportManager::ProcessAdditions

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 677 · function

```
TOptional<ECurrentState> FAutoReimportManager::ProcessAdditions(const DirectoryWatcher::FTimeLimit & TimeLimit)
```

AST · строки 677–730

```
679 Объявляет — TOptional<ECurrentState> NewState = HandlePauseAbort(ECurrentState::ProcessAdditions);
680 Если (NewState.IsSet())
682   Возвращает NewState
686 Объявляет — TGuardValue<FFeedbackContext*> ScopedContextOverride(GWarn, FeedbackContextOverride.Get());
687 Объявляет — TGuardValue<bool> ScopedAssetChangesGuard(bGuardAssetChanges, true);
689 Объявляет — TMap<FString, TArray<UFactory*>> Factories;
691 Объявляет — TArray<FString> FactoryExtensions;
692 Вызывает FactoryExtensions.Reserve(16)
695 Цикл — for (TObjectIterator<UClass> It ; It ; ++It)
697   Объявляет — UClass* CurrentClass = (*It);
699   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
701     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
702     Если (Factory->bEditorImport && Factory->ImportPriority >= 0)
704       Вызывает FactoryExtensions.Reset()
705       Вызывает Factory->GetSupportedFileExtensions(FactoryExtensions)
707       Перебор — for (const FString& Ext : FactoryExtensions)
709         Вызывает Factories.FindOrAdd(Ext).Add(Factory)
715 Перебор — for (TTuple<FString, TArray<UFactory*>>& Pair : Factories)
717   Вызывает Pair.Value.Sort([](const UFactory& A, const UFactory& B) { return A.ImportPriority > B.ImportPriority; })
720 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
722   Вызывает Monitor->ProcessAdditions(TimeLimit, PackagesToSave, Factories, *FeedbackContextOverride)
723   Если (TimeLimit.Exceeded())
725     Возвращает TOptional<ECurrentState>()
729 Возвращает ECurrentState::ProcessModifications
```

<a id="sym-1116758"></a>

## FAutoReimportManager::ProcessAdditions::__anon94c9e9751202

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 717 · function

```
FAutoReimportManager::ProcessAdditions::__anon94c9e9751202(const UFactory& A, const UFactory& B)
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — []
717 Возвращает A.ImportPriority > B.ImportPriority
```

<a id="sym-1116759"></a>

## FAutoReimportManager::ProcessModifications

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 732 · function

```
TOptional<ECurrentState> FAutoReimportManager::ProcessModifications(const DirectoryWatcher::FTimeLimit & TimeLimit)
```

AST · строки 732–755

```
734 Объявляет — TOptional<ECurrentState> NewState = HandlePauseAbort(ECurrentState::ProcessModifications);
735 Если (NewState.IsSet())
737   Возвращает NewState
741 Объявляет — TGuardValue<FFeedbackContext*> ScopedContextOverride(GWarn, FeedbackContextOverride.Get());
742 Объявляет — TGuardValue<bool> ScopedAssetChangesGuard(bGuardAssetChanges, true);
744 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
746   Вызывает Monitor->ProcessModifications(TimeLimit, PackagesToSave, *FeedbackContextOverride)
748   Если (TimeLimit.Exceeded())
750     Возвращает TOptional<ECurrentState>()
754 Возвращает ECurrentState::ProcessDeletions
```

<a id="sym-1116760"></a>

## FAutoReimportManager::ProcessDeletions

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 757 · function

```
TOptional<ECurrentState> FAutoReimportManager::ProcessDeletions()
```

AST · строки 757–789

```
759 Объявляет — TOptional<ECurrentState> NewState = HandlePauseAbort(ECurrentState::ProcessDeletions);
760 Если (NewState.IsSet())
762   Возвращает NewState
765 Объявляет — TGuardValue<bool> ScopedAssetChangesGuard(bGuardAssetChanges, true);
767 Объявляет — TArray<FAssetData> AssetsToDelete;
768 Объявляет — int32 TotalWork = 0;
770 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
772   Обновляет TotalWork операцией += с Monitor->GetDeletedFilesNum()
773   Вызывает Monitor->ExtractAssetsToDelete(AssetsToDelete)
776 Вызывает FeedbackContextOverride->MainTask->EnterProgressFrame(static_cast<float>(TotalWork))
778 Если (AssetsToDelete.Num() > 0)
780   Перебор — for (const FAssetData& AssetData : AssetsToDelete)
782     Вызывает FeedbackContextOverride->AddMessage(EMessageSeverity::Info, FText::Format(LOCTEXT("Success_DeletedAsset", "Attempting to delete {0} (its source file has been removed)."), FText::FromName(AssetData.AssetName)))
785   Вызывает ObjectTools::DeleteAssets(AssetsToDelete)
788 Возвращает ECurrentState::SavePackages
```

<a id="sym-1116761"></a>

## FAutoReimportManager::SavePackages

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 791 · function

```
TOptional<ECurrentState> FAutoReimportManager::SavePackages()
```

AST · строки 791–810

```
796 Объявляет — TGuardValue<bool> ScopedAssetChangesGuard(bGuardAssetChanges, true);
798 Если (PackagesToSave.Num() > 0)
800   Объявляет — const bool bAlreadyCheckedOut = false;
801   Объявляет — const bool bCheckDirty = false;
802   Объявляет — const bool bPromptToSave = false;
803   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(ObjectPtrDecay(PackagesToSave), bCheckDirty, bPromptToSave, nullptr, bAlreadyCheckedOut)
805   Вызывает PackagesToSave.Empty()
808 Вызывает Cleanup()
809 Возвращает ECurrentState::Idle
```

<a id="sym-1116762"></a>

## FAutoReimportManager::HandlePauseAbort

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 812 · function

```
TOptional<ECurrentState> FAutoReimportManager::HandlePauseAbort(ECurrentState InCurrentState)
```

AST · строки 812–825

```
814 Если (State == EProcessState::Aborted)
816   Возвращает ECurrentState::Aborting
818 Иначе
818   Если (State == EProcessState::Paused)
820     Записывает в PausedState значение InCurrentState
821     Возвращает ECurrentState::Paused
824 Возвращает TOptional<ECurrentState>()
```

<a id="sym-1116763"></a>

## FAutoReimportManager::Paused

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 827 · function

```
TOptional<ECurrentState> FAutoReimportManager::Paused()
```

AST · строки 827–837

```
829 Объявляет — TOptional<ECurrentState> NewState = HandlePauseAbort(PausedState);
830 Если (NewState.IsSet())
832   Возвращает NewState.GetValue()
836 Возвращает PausedState
```

<a id="sym-1116764"></a>

## FAutoReimportManager::Abort

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 839 · function

```
TOptional<ECurrentState> FAutoReimportManager::Abort()
```

AST · строки 839–850

```
841 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
843   Вызывает Monitor->Abort()
846 Вызывает PackagesToSave.Empty()
848 Вызывает Cleanup()
849 Возвращает ECurrentState::Idle
```

<a id="sym-1116765"></a>

## FAutoReimportManager::Idle

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 852 · function

```
TOptional<ECurrentState> FAutoReimportManager::Idle()
```

AST · строки 852–895

```
855 Если (ResetMonitorsTimeout.Exceeded())
857   Объявляет — const UEditorLoadingSavingSettings* Settings = GetDefault<UEditorLoadingSavingSettings>();
858   Если (Settings->bMonitorContentDirectories)
860     Вызывает DirectoryMonitors.Empty()
861     Вызывает SetUpDirectoryMonitors()
863   Иначе
866     Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
868       Вызывает Monitor->Destroy()
870     Вызывает DirectoryMonitors.Empty()
873   Записывает в ResetMonitorsTimeout значение DirectoryWatcher::FTimeLimit()
874   Возвращает TOptional<ECurrentState>()
877 Перебор — for (const TUniquePtr<FContentDirectoryMonitor>& Monitor : DirectoryMonitors)
879   Вызывает Monitor->Tick()
882 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
883 Если (AssetRegistry.IsLoadingAssets())
885   Возвращает TOptional<ECurrentState>()
888 Если (GetNumUnprocessedChanges() > 0)
890   Записывает в PausedState значение ECurrentState::PromptUser
891   Возвращает ECurrentState::PromptUser
894 Возвращает TOptional<ECurrentState>()
```

<a id="sym-1116766"></a>

## FAutoReimportManager::Cleanup

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 897 · function

```
void FAutoReimportManager::Cleanup()
```

AST · строки 897–903

```
899 Если (FeedbackContextOverride.IsValid())
901   Вызывает FeedbackContextOverride->Hide()
```

<a id="sym-1116767"></a>

## FAutoReimportManager::Tick

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 905 · function

```
void FAutoReimportManager::Tick(float DeltaTime)
```

AST · строки 905–910

```
908 Объявляет — const DirectoryWatcher::FTimeLimit TimeLimit(GEditor->ShouldThrottleCPUUsage() ? 1 / 6.f : 1.f / 60.f);
909 Вызывает StateMachine.Tick(TimeLimit)
```

<a id="sym-1116768"></a>

## FAutoReimportManager::GetStatId

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 912 · function

```
TStatId FAutoReimportManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAutoReimportManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 912–915

```
914 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAutoReimportManager, STATGROUP_Tickables)
```

<a id="sym-1116769"></a>

## FAutoReimportManager::AddReferencedObjects

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 917 · function

```
void FAutoReimportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами PackagesToSave. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает Collector.AddReferencedObjects(PackagesToSave)
```

<a id="sym-1116770"></a>

## FAutoReimportManager::HandleLoadingSavingSettingChanged

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 922 · function

```
void FAutoReimportManager::HandleLoadingSavingSettingChanged(FName PropertyName)
```

AST · строки 922–929

```
924 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UEditorLoadingSavingSettings, bMonitorContentDirectories) || PropertyName == GET_MEMBER_NAME_CHECKED(UEditorLoadingSavingSettings, AutoReimportDirectorySettings))
927   Вызывает SetMonitorsDirty()
```

<a id="sym-1116771"></a>

## FAutoReimportManager::SetMonitorsDirty

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 931 · function

```
void FAutoReimportManager::SetMonitorsDirty()
```

AST · строки 931–934

```
933 Записывает в ResetMonitorsTimeout значение DirectoryWatcher::FTimeLimit(5.f)
```

<a id="sym-1116772"></a>

## FAutoReimportManager::OnContentPathChanged

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 936 · function

```
void FAutoReimportManager::OnContentPathChanged(const FString & InAssetPath,const FString & FileSystemPath)
```

AST · строки 936–944

```
938 Объявляет — const UEditorLoadingSavingSettings* Settings = GetDefault<UEditorLoadingSavingSettings>();
939 Если (Settings->bMonitorContentDirectories)
941   Вызывает DirectoryMonitors.Empty()
942   Вызывает SetUpDirectoryMonitors()
```

<a id="sym-1116773"></a>

## FAutoReimportManager::AddRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 946 · function

```
int32 FAutoReimportManager::AddRuntimeMonitoredDirectory(const FAutoReimportDirectoryConfig & Directory)
```

AST · строки 946–952

```
948 Объявляет — const int32 NewHandle = NextRuntimeMonitoredDirectoryHandle++;
949 Вызывает RuntimeMonitoredDirectories.Add(NewHandle, Directory)
950 Вызывает SetMonitorsDirty()
951 Возвращает NewHandle
```

<a id="sym-1116774"></a>

## FAutoReimportManager::RemoveRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 954 · function

```
void FAutoReimportManager::RemoveRuntimeMonitoredDirectory(const int32 Handle)
```

AST · строки 954–960

```
956 Если (RuntimeMonitoredDirectories.Remove(Handle))
958   Вызывает SetMonitorsDirty()
```

<a id="sym-1116775"></a>

## FAutoReimportManager::SetUpDirectoryMonitors

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 962 · function

```
void FAutoReimportManager::SetUpDirectoryMonitors()
```

AST · строки 962–1027

```
964 Операция — struct FParsedSettings { FString SourceDirectory; FString MountPoint; DirectoryWatcher::FMatchRules Rules; }
971 Объявляет — TArray<FParsedSettings> FinalArray;
972 Объявляет — const FString SupportedExtensions = GetAllFactoryExtensions();
973 Объявляет — auto TryAddMapping = [&FinalArray, &SupportedExtensions](const FAutoReimportDirectoryConfig& Setting, bool bAllowEmptyMountPoint) { FParsedSettings NewMapping; NewMapping.SourceDirectory = Setting.SourceDirectory; NewMapping.MountPoint = Setting.MountPoint; if (!FAutoReimportDirectoryConfig::ParseSourceDirectoryAndMountPoint(NewMapping.SourceDirectory, NewMapping.MountPoint)) { // Allow the parse failure if it's just because the mount point is empty. if (!(bAllowEmptyMountPoint && FPaths::DirectoryExists(NewMapping.SourceDirectory) && NewMapping.MountPoint.IsEmpty())) { return; } } // Only include extensions that match a factory NewMapping.Rules.SetApplicableExtensions(SupportedExtensions); for (const FAutoReimportWildcard& WildcardConfig : Setting.Wildcards) { NewMapping.Rules.AddWildcardRule(WildcardConfig.Wildcard, WildcardConfig.bInclude); } FinalArray.Add(NewMapping); };
998 Перебор — for (const FAutoReimportDirectoryConfig& Setting : GetDefault<UEditorLoadingSavingSettings>()->AutoReimportDirectorySettings)
1000   Вызывает TryAddMapping(Setting, false)
1003 Перебор — for (const TPair<int32, FAutoReimportDirectoryConfig>& Setting : RuntimeMonitoredDirectories)
1005   Вызывает TryAddMapping(Setting.Value, true)
1008 Цикл — for (int32 Index = 0; Index < FinalArray.Num(); ++Index)
1010   Объявляет — const FParsedSettings& Mapping = FinalArray[Index];
1013   Цикл — for (int32 OtherIndex = Index + 1; OtherIndex < FinalArray.Num(); ++OtherIndex)
1015     Если (FinalArray[Index].SourceDirectory.StartsWith(FinalArray[OtherIndex].SourceDirectory))
1017       Вызывает UE_LOGF(LogAutoReimportManager, Warning, "Unable to watch directory %ls as it will conflict with another watching %ls.", *FinalArray[Index].SourceDirectory, *FinalArray[OtherIndex].SourceDirectory)
1018       Переходит к метке — goto next;
1022   Вызывает DirectoryMonitors.Emplace(MakeUnique<FContentDirectoryMonitor>(Mapping.SourceDirectory, Mapping.Rules, Mapping.MountPoint))
1024   Операция — next: continue;
```

<a id="sym-1116776"></a>

## FAutoReimportManager::SetUpDirectoryMonitors::__anon94c9e9751302

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 974 · function

```
FAutoReimportManager::SetUpDirectoryMonitors::__anon94c9e9751302(const FAutoReimportDirectoryConfig& Setting, bool bAllowEmptyMountPoint)
```

Лямбда AST · строки 974–996

```
973 Захват лямбды — [&FinalArray, &SupportedExtensions]
975 Объявляет — FParsedSettings NewMapping;
976 Записывает в NewMapping.SourceDirectory значение Setting.SourceDirectory
977 Записывает в NewMapping.MountPoint значение Setting.MountPoint
979 Если (!FAutoReimportDirectoryConfig::ParseSourceDirectoryAndMountPoint(NewMapping.SourceDirectory, NewMapping.MountPoint))
982   Если (!(bAllowEmptyMountPoint && FPaths::DirectoryExists(NewMapping.SourceDirectory) && NewMapping.MountPoint.IsEmpty()))
984     Завершает вызов без значения
989 Вызывает NewMapping.Rules.SetApplicableExtensions(SupportedExtensions)
990 Перебор — for (const FAutoReimportWildcard& WildcardConfig : Setting.Wildcards)
992   Вызывает NewMapping.Rules.AddWildcardRule(WildcardConfig.Wildcard, WildcardConfig.bInclude)
995 Вызывает FinalArray.Add(NewMapping)
```

<a id="sym-1116777"></a>

## FAutoReimportManager::GetAllFactoryExtensions

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1029 · function

```
FString FAutoReimportManager::GetAllFactoryExtensions()
```

AST · строки 1029–1065

```
1031 Объявляет — FString AllExtensions;
1034 Объявляет — FString Scratch;
1035 Вызывает Scratch.Reserve(32)
1037 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
1039   Объявляет — UClass* Class = *ClassIt;
1040   Если (Class->IsChildOf(UFactory::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract))
1042     Объявляет — UFactory* Factory = Cast<UFactory>(Class->GetDefaultObject());
1043     Если (Factory->bEditorImport)
1045       Перебор — for (const FString& Format : Factory->Formats)
1047         Объявляет — int32 Index = INDEX_NONE;
1048         Если (Format.FindChar(';', Index) && Index > 0)
1050           Вызывает Scratch.GetCharArray().Reset()
1052           Вызывает Scratch.AppendChars(*Format, Index + 1)
1054           Если (AllExtensions.Find(Scratch) == INDEX_NONE)
1056             Обновляет AllExtensions операцией += с Scratch
1064 Возвращает AllExtensions
```

<a id="sym-1116778"></a>

## UAutoReimportManager::UAutoReimportManager

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1067 · function

```
UAutoReimportManager::UAutoReimportManager(const FObjectInitializer & Init)
```

AST · строки 1067–1070

```
1068 Инициализирует — : Super(Init)
1069 Пустое тело функции.
```

<a id="sym-1116779"></a>

## UAutoReimportManager::~UAutoReimportManager

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1072 · function

```
UAutoReimportManager::~UAutoReimportManager()
```

AST · строки 1072–1074

```
1073 Пустое тело функции.
```

<a id="sym-1116780"></a>

## UAutoReimportManager::Initialize

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1076 · function

```
void UAutoReimportManager::Initialize()
```

AST · строки 1076–1079

```
1078 Записывает в Implementation значение MakeShareable(new FAutoReimportManager)
```

<a id="sym-1116781"></a>

## UAutoReimportManager::IgnoreNewFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1081 · function

```
void UAutoReimportManager::IgnoreNewFile(const FString & Filename)
```

Передаёт управление Implementation->IgnoreNewFile с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает Implementation->IgnoreNewFile(Filename)
```

<a id="sym-1116782"></a>

## UAutoReimportManager::IgnoreFileModification

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1086 · function

```
void UAutoReimportManager::IgnoreFileModification(const FString & Filename)
```

Передаёт управление Implementation->IgnoreFileModification с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 1086–1089

```
1088 Вызывает Implementation->IgnoreFileModification(Filename)
```

<a id="sym-1116783"></a>

## UAutoReimportManager::IgnoreMovedFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1091 · function

```
void UAutoReimportManager::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

Передаёт управление Implementation->IgnoreMovedFile с аргументами SrcFilename, DstFilename. Сам вызов записан как отдельная инструкция.

AST · строки 1091–1094

```
1093 Вызывает Implementation->IgnoreMovedFile(SrcFilename, DstFilename)
```

<a id="sym-1116784"></a>

## UAutoReimportManager::IgnoreDeletedFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1096 · function

```
void UAutoReimportManager::IgnoreDeletedFile(const FString & Filename)
```

Передаёт управление Implementation->IgnoreDeletedFile с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 1096–1099

```
1098 Вызывает Implementation->IgnoreDeletedFile(Filename)
```

<a id="sym-1116785"></a>

## UAutoReimportManager::GetMonitoredDirectories

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1101 · function

```
TArray<FPathAndMountPoint> UAutoReimportManager::GetMonitoredDirectories() const
```

Возвращает результат Implementation->GetMonitoredDirectories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1104

```
1103 Возвращает Implementation->GetMonitoredDirectories()
```

<a id="sym-1116786"></a>

## UAutoReimportManager::AddRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1106 · function

```
int32 UAutoReimportManager::AddRuntimeMonitoredDirectory(const FAutoReimportDirectoryConfig & Directory)
```

Возвращает результат Implementation->AddRuntimeMonitoredDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1109

```
1108 Возвращает Implementation->AddRuntimeMonitoredDirectory(Directory)
```

<a id="sym-1116787"></a>

## UAutoReimportManager::RemoveRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1111 · function

```
void UAutoReimportManager::RemoveRuntimeMonitoredDirectory(const int32 Handle)
```

Передаёт управление Implementation->RemoveRuntimeMonitoredDirectory с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 1111–1114

```
1113 Вызывает Implementation->RemoveRuntimeMonitoredDirectory(Handle)
```

<a id="sym-1116788"></a>

## UAutoReimportManager::BeginDestroy

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportManager.cpp, строка 1116 · function

```
void UAutoReimportManager::BeginDestroy()
```

AST · строки 1116–1124

```
1118 Вызывает Super::BeginDestroy()
1119 Если (Implementation.IsValid())
1121   Вызывает Implementation->Destroy()
1122   Записывает в Implementation значение nullptr
```

<a id="sym-1116789"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogAutoReimportManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1116790"></a>

## Utils::FindAssetsPertainingToFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.cpp, строка 20 · function

```
TArray<FAssetData> Utils::FindAssetsPertainingToFile(const IAssetRegistry & Registry,const FString & AbsoluteFilename)
```

AST · строки 20–23

```
22 Возвращает FAssetSourceFilenameCache::Get().GetAssetsPertainingToFile(Registry, AbsoluteFilename)
```

<a id="sym-1116791"></a>

## Utils::ExtractSourceFilePaths

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.cpp, строка 25 · function

```
TArray<FString> Utils::ExtractSourceFilePaths(UObject * Object)
```

AST · строки 25–30

```
27 Объявляет — TArray<FString> Temp;
28 Вызывает ExtractSourceFilePaths(Object, Temp)
29 Возвращает Temp
```

<a id="sym-1116792"></a>

## Utils::ExtractSourceFilePaths

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.cpp, строка 32 · function

```
void Utils::ExtractSourceFilePaths(UObject * Object,TArray<FString> & OutSourceFiles)
```

AST · строки 32–56

```
34 Объявляет — FAssetRegistryTagsContextData TagList(Object, EAssetRegistryTagsCaller::Uncategorized);
35 Вызывает Object->GetAssetRegistryTags(TagList)
37 Объявляет — const FName TagName = UObject::SourceFileTagName();
38 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& Pair : TagList.Tags)
40   Объявляет — const UObject::FAssetRegistryTag& Tag = Pair.Value;
41   Если (Tag.Name == TagName)
43     Объявляет — int32 PreviousNum = OutSourceFiles.Num();
45     Объявляет — TOptional<FAssetImportInfo> ImportInfo = FAssetImportInfo::FromJson(Tag.Value);
46     Если (ImportInfo.IsSet())
48       Перебор — for (const auto& File : ImportInfo->SourceFiles)
50         Вызывает OutSourceFiles.Emplace(UAssetImportData::ResolveImportFilename(File.RelativeFilename, Object->GetOutermost()))
53     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1116793"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutoReimportManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1116794"></a>

## Utils::Reduce

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.h, строка 19 · function

```
A Utils::Reduce(const TArray<T> & InArray,P Predicate,A Accumulator)
```

AST · строки 19–26

```
21 Перебор — for (const T& X : InArray)
23   Записывает в Accumulator значение Predicate(X, Accumulator)
25 Возвращает Accumulator
```

<a id="sym-1116795"></a>

## Utils::FindAssetsPertainingToFile

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.h, строка 29 · prototype

```
TArray<FAssetData> Utils::FindAssetsPertainingToFile(const IAssetRegistry & Registry,const FString & AbsoluteFilename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116790)

Комментарий исходника

```
Find a list of assets that were once imported from the specified filename
```

<a id="sym-1116796"></a>

## Utils::ExtractSourceFilePaths

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.h, строка 32 · prototype

```
TArray<FString> Utils::ExtractSourceFilePaths(UObject * Object)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116791)

Комментарий исходника

```
Extract any source file paths from the specified object
```

<a id="sym-1116797"></a>

## Utils::ExtractSourceFilePaths

Source/Editor/UnrealEd/Private/AutoReimport/AutoReimportUtilities.h, строка 33 · prototype

```
void Utils::ExtractSourceFilePaths(UObject * Object,TArray<FString> & OutSourceFiles)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116792)

<a id="sym-1116798"></a>

## IsAssetDirty

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 30 · function

```
bool IsAssetDirty(UObject * Asset)
```

AST · строки 30–34

```
32 Объявляет — UPackage* Package = Asset ? Asset->GetOutermost() : nullptr;
33 Возвращает Package ? Package->IsDirty() : false
```

<a id="sym-1116799"></a>

## GenerateFileCacheConfig

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 37 · function

```
DirectoryWatcher::FFileCacheConfig GenerateFileCacheConfig(const FString & InPath,const DirectoryWatcher::FMatchRules & InMatchRules,const FString & InMountedContentPath)
```

AST · строки 37–91

```
39 Объявляет — FString Directory = FPaths::ConvertRelativePathToFull(InPath);
41 Объявляет — const FString& HashString = InMountedContentPath.IsEmpty() ? Directory : InMountedContentPath;
42 Объявляет — const uint32 CRC = FCrc::MemCrc32(*HashString, HashString.Len()*sizeof(TCHAR));
43 Объявляет — FString CacheFilename = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir()) / TEXT("ReimportCache") / FString::Printf(TEXT("%u.bin"), CRC);
45 Объявляет — DirectoryWatcher::FFileCacheConfig Config(Directory, MoveTemp(CacheFilename));
46 Записывает в Config.Rules значение InMatchRules
48 Записывает в Config.PathType значение DirectoryWatcher::EPathType::Relative
50 Записывает в Config.bDetectChangesSinceLastRun значение GetDefault<UEditorLoadingSavingSettings>()->bDetectChangesOnStartup
53 Объявляет — IAssetRegistry* Registry = &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
54 Записывает в Config.CustomChangeLogic значение [Directory, Registry](const DirectoryWatcher::FImmutableString& InRelativePath, const DirectoryWatcher::FFileData& FileData) -> TOptional<bool> { int32 TotalNumReferencingAssets = 0; TArray<FAssetData> Assets = FAssetSourceFilenameCache::Get().GetAssetsPertainingToFile(*Registry, Directory / InRelativePath.Get()); if (Assets.Num() == 0) { return TOptional<bool>(); } // We need to consider this as a changed file if the hash doesn't match any asset imported from that file
		for (FAssetData& Asset : Assets)
		{
			TOptional<FAssetImportInfo> Info = FAssetSourceFilenameCache::ExtractAssetImportInfo(Asset);

			// Check if the source file that this asset last imported was the same as the one we're going to reimport. // If it is, there's no reason to auto-reimport it if (Info.IsSet() && Info->SourceFiles.Num() == 1) { if (Info->SourceFiles[0].FileHash != FileData.FileHash) { return true; } } } return TOptional<bool>(); }
85 Вызывает Config .DetectMoves(true) .DetectChangesFor(DirectoryWatcher::FFileCacheConfig::Timestamp, false) .DetectChangesFor(DirectoryWatcher::FFileCacheConfig::FileHash, true)
90 Возвращает Config
```

<a id="sym-1116800"></a>

## GenerateFileCacheConfig::__anon0771a6270102

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 54 · function

```
TOptional<bool> GenerateFileCacheConfig::__anon0771a6270102(const DirectoryWatcher::FImmutableString& InRelativePath, const DirectoryWatcher::FFileData& FileData)
```

Лямбда AST · строки 54–82

```
54 Захват лямбды — [Directory, Registry]
56 Объявляет — int32 TotalNumReferencingAssets = 0;
58 Объявляет — TArray<FAssetData> Assets = FAssetSourceFilenameCache::Get().GetAssetsPertainingToFile(*Registry, Directory / InRelativePath.Get());
60 Если (Assets.Num() == 0)
62   Возвращает TOptional<bool>()
66 Перебор — for (FAssetData& Asset : Assets)
68   Объявляет — TOptional<FAssetImportInfo> Info = FAssetSourceFilenameCache::ExtractAssetImportInfo(Asset);
72   Если (Info.IsSet() && Info->SourceFiles.Num() == 1)
74     Если (Info->SourceFiles[0].FileHash != FileData.FileHash)
76       Возвращает true
81 Возвращает TOptional<bool>()
```

<a id="sym-1116801"></a>

## FContentDirectoryMonitor::FContentDirectoryMonitor

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 93 · function

```
FContentDirectoryMonitor::FContentDirectoryMonitor(const FString & InDirectory,const DirectoryWatcher::FMatchRules & InMatchRules,const FString & InMountedContentPath)
```

AST · строки 93–99

```
94 Инициализирует — : Cache(GenerateFileCacheConfig(InDirectory, InMatchRules, InMountedContentPath)) , MountedContentPath(InMountedContentPath) , LastSaveTime(0)
98 Записывает в Registry значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get()
```

<a id="sym-1116802"></a>

## FContentDirectoryMonitor::Destroy

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 101 · function

```
void FContentDirectoryMonitor::Destroy()
```

Передаёт управление Cache.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Cache.Destroy()
```

<a id="sym-1116803"></a>

## FContentDirectoryMonitor::IgnoreNewFile

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 106 · function

```
void FContentDirectoryMonitor::IgnoreNewFile(const FString & Filename)
```

Передаёт управление Cache.IgnoreNewFile с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Cache.IgnoreNewFile(Filename)
```

<a id="sym-1116804"></a>

## FContentDirectoryMonitor::IgnoreFileModification

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 111 · function

```
void FContentDirectoryMonitor::IgnoreFileModification(const FString & Filename)
```

Передаёт управление Cache.IgnoreFileModification с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Cache.IgnoreFileModification(Filename)
```

<a id="sym-1116805"></a>

## FContentDirectoryMonitor::IgnoreMovedFile

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 116 · function

```
void FContentDirectoryMonitor::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

Передаёт управление Cache.IgnoreMovedFile с аргументами SrcFilename, DstFilename. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Cache.IgnoreMovedFile(SrcFilename, DstFilename)
```

<a id="sym-1116806"></a>

## FContentDirectoryMonitor::IgnoreDeletedFile

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 121 · function

```
void FContentDirectoryMonitor::IgnoreDeletedFile(const FString & Filename)
```

Передаёт управление Cache.IgnoreDeletedFile с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Cache.IgnoreDeletedFile(Filename)
```

<a id="sym-1116807"></a>

## FContentDirectoryMonitor::Tick

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 126 · function

```
void FContentDirectoryMonitor::Tick()
```

AST · строки 126–148

```
128 Вызывает Cache.Tick()
131 Объявляет — const FDateTime Threshold = FDateTime::UtcNow() - FTimespan::FromSeconds(GetDefault<UEditorLoadingSavingSettings>()->AutoReimportThreshold);
133 Объявляет — TArray<DirectoryWatcher::FUpdateCacheTransaction> InsignificantTransactions = Cache.FilterOutstandingChanges([this, Threshold](const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange){ return TimeOfChange <= Threshold && !ShouldConsiderChange(Transaction); });
137 Перебор — for (DirectoryWatcher::FUpdateCacheTransaction& Transaction : InsignificantTransactions)
139   Вызывает Cache.CompleteTransaction(MoveTemp(Transaction))
142 Объявляет — const double Now = FPlatformTime::Seconds();
143 Если (Now - LastSaveTime > ResaveIntervalS)
145   Записывает в LastSaveTime значение Now
146   Вызывает Cache.WriteCache()
```

<a id="sym-1116808"></a>

## FContentDirectoryMonitor::Tick::__anon0771a6270202

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 133 · function

```
FContentDirectoryMonitor::Tick::__anon0771a6270202(const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — [this, Threshold]
134 Возвращает TimeOfChange <= Threshold && !ShouldConsiderChange(Transaction)
```

<a id="sym-1116809"></a>

## FContentDirectoryMonitor::ShouldConsiderChange

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 150 · function

```
bool FContentDirectoryMonitor::ShouldConsiderChange(const DirectoryWatcher::FUpdateCacheTransaction & Transaction) const
```

AST · строки 150–166

```
153 Если (Transaction.Action == DirectoryWatcher::EFileAction::Removed && FAssetSourceFilenameCache::Get().GetAssetsPertainingToFile(*Registry, Cache.GetDirectory() / Transaction.Filename.Get()).Num() == 0)
155   Возвращает false
158 Объявляет — static const FName AssetToolsName("AssetTools");
159 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(AssetToolsName).Get();
160 Если (!AssetTools.GetWritableFolderPermissionList()->PassesStartsWithFilter(Transaction.Filename.Get()))
162   Возвращает false
165 Возвращает true
```

<a id="sym-1116810"></a>

## FContentDirectoryMonitor::GetNumUnprocessedChanges

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 168 · function

```
int32 FContentDirectoryMonitor::GetNumUnprocessedChanges() const
```

AST · строки 168–184

```
170 Объявляет — const FDateTime Threshold = FDateTime::UtcNow() - FTimespan::FromSeconds(GetDefault<UEditorLoadingSavingSettings>()->AutoReimportThreshold);
172 Объявляет — int32 Total = 0;
175 Вызывает Cache.IterateOutstandingChanges([this, &Total, Threshold](const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange){ if (TimeOfChange <= Threshold && ShouldConsiderChange(Transaction)) { ++Total; } return true; })
183 Возвращает Total
```

<a id="sym-1116811"></a>

## FContentDirectoryMonitor::GetNumUnprocessedChanges::__anon0771a6270302

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 175 · function

```
FContentDirectoryMonitor::GetNumUnprocessedChanges::__anon0771a6270302(const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange)
```

Лямбда AST · строки 175–181

```
175 Захват лямбды — [this, &Total, Threshold]
176 Если (TimeOfChange <= Threshold && ShouldConsiderChange(Transaction))
178   Операция — ++Total
180 Возвращает true
```

<a id="sym-1116812"></a>

## FContentDirectoryMonitor::IterateUnprocessedChanges

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 186 · function

```
void FContentDirectoryMonitor::IterateUnprocessedChanges(TFunctionRef<bool (const DirectoryWatcher::FUpdateCacheTransaction &,const FDateTime &)> InIter) const
```

Передаёт управление Cache.IterateOutstandingChanges с аргументами InIter. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Cache.IterateOutstandingChanges(InIter)
```

<a id="sym-1116813"></a>

## FContentDirectoryMonitor::StartProcessing

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 191 · function

```
int32 FContentDirectoryMonitor::StartProcessing()
```

AST · строки 191–242

```
194 Объявляет — IFileManager& FileManager = IFileManager::Get();
195 Объявляет — const FDateTime Threshold = FDateTime::UtcNow() - FTimespan::FromSeconds(GetDefault<UEditorLoadingSavingSettings>()->AutoReimportThreshold);
198 Объявляет — TArray<DirectoryWatcher::FUpdateCacheTransaction> OutstandingChanges = Cache.FilterOutstandingChanges([this, Threshold](const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange){ return TimeOfChange <= Threshold && ShouldConsiderChange(Transaction); });
202 Если (OutstandingChanges.Num() == 0)
204   Возвращает 0
207 Объявляет — const UEditorLoadingSavingSettings* Settings = GetDefault<UEditorLoadingSavingSettings>();
208 Перебор — for (DirectoryWatcher::FUpdateCacheTransaction& Transaction : OutstandingChanges)
210   Выбор ветви — switch(Transaction.Action)
212     Ветка DirectoryWatcher::EFileAction::Added
213       Если (Settings->bAutoCreateAssets && !MountedContentPath.IsEmpty())
215         Вызывает AddedFiles.Emplace(MoveTemp(Transaction))
217       Иначе
219         Вызывает Cache.CompleteTransaction(MoveTemp(Transaction))
221       Выходит из ближайшего цикла или switch — break;
223     Ветка DirectoryWatcher::EFileAction::Moved
224     Ветка DirectoryWatcher::EFileAction::Modified
225       Вызывает ModifiedFiles.Emplace(MoveTemp(Transaction))
226       Выходит из ближайшего цикла или switch — break;
228     Ветка DirectoryWatcher::EFileAction::Removed
229       Если (Settings->bAutoDeleteAssets && !MountedContentPath.IsEmpty())
231         Вызывает DeletedFiles.Emplace(MoveTemp(Transaction))
233       Иначе
235         Вызывает Cache.CompleteTransaction(MoveTemp(Transaction))
237       Выходит из ближайшего цикла или switch — break;
241 Возвращает AddedFiles.Num() + ModifiedFiles.Num() + DeletedFiles.Num()
```

<a id="sym-1116814"></a>

## FContentDirectoryMonitor::StartProcessing::__anon0771a6270402

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 198 · function

```
FContentDirectoryMonitor::StartProcessing::__anon0771a6270402(const DirectoryWatcher::FUpdateCacheTransaction& Transaction, const FDateTime& TimeOfChange)
```

Лямбда AST · строки 198–200

```
198 Захват лямбды — [this, Threshold]
199 Возвращает TimeOfChange <= Threshold && ShouldConsiderChange(Transaction)
```

<a id="sym-1116815"></a>

## AttemptImport

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 244 · function

```
UObject * AttemptImport(UClass * InFactoryType,UPackage * Package,FName InName,bool & bCancelled,const FString & FullFilename)
```

AST · строки 244–262

```
246 Объявляет — UObject* Asset = nullptr;
248 Если (UFactory* Factory = NewObject<UFactory>(GetTransientPackage(), InFactoryType))
250   Вызывает Factory->AddToRoot()
251   Если (Factory->ConfigureProperties())
253     Если (UClass* SupportedClass = Factory->ResolveSupportedClass())
255       Записывает в Asset значение Factory->ImportObject(SupportedClass, Package, InName, RF_Public | RF_Standalone, FullFilename, nullptr, bCancelled)
258   Вызывает Factory->RemoveFromRoot()
261 Возвращает Asset
```

<a id="sym-1116816"></a>

## FContentDirectoryMonitor::ProcessAdditions

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 264 · function

```
void FContentDirectoryMonitor::ProcessAdditions(const DirectoryWatcher::FTimeLimit & TimeLimit,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,const TMap<FString,TArray<UFactory * >> & InFactoriesByExtension,FReimportFeedbackContext & Context)
```

AST · строки 264–461

```
266 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
267 Объявляет — const bool bUseInterchangeFramework = UInterchangeManager::IsInterchangeImportEnabled();
269 Объявляет — bool bCancelled = false;
270 Цикл — for (int32 Index = 0; Index < AddedFiles.Num(); ++Index)
272   Объявляет — DirectoryWatcher::FUpdateCacheTransaction& Addition = AddedFiles[Index];
274   Если (bCancelled)
277     Вызывает Cache.CompleteTransaction(MoveTemp(Addition))
278     Вызывает Context.MainTask->EnterProgressFrame()
279     Переходит к следующей итерации — continue;
282   Объявляет — const FString FullFilename = Cache.GetDirectory() + Addition.Filename.Get();
284   Объявляет — FString NewAssetName = ObjectTools::SanitizeObjectName(FPaths::GetBaseFilename(FullFilename));
285   Объявляет — FString PackagePath = UPackageTools::SanitizePackageName(MountedContentPath / FPaths::GetPath(Addition.Filename.Get()) / NewAssetName);
288   Объявляет — TArray<FAssetData> ExistingReferences = Utils::FindAssetsPertainingToFile(*Registry, FullFilename);
289   Если (ExistingReferences.Num() != 0)
292     Вызывает ModifiedFiles.Add(MoveTemp(Addition))
293     Переходит к следующей итерации — continue;
297   Вызывает Context.MainTask->EnterProgressFrame()
300   Объявляет — bool bImportHandledThroughInterchange = false;
301   Если (bUseInterchangeFramework)
303     Объявляет — bool bSceneImport = false;
304     Объявляет — UE::Interchange::FScopedSourceData ScopedSourceData(FullFilename);
306     Если (InterchangeManager.CanTranslateSourceData(ScopedSourceData.GetSourceData()))
308       Объявляет — FImportAssetParameters ImportAssetParameters;
309       Записывает в ImportAssetParameters.bIsAutomated значение false
310       Записывает в ImportAssetParameters.bFollowRedirectors значение false
311       Записывает в ImportAssetParameters.ReimportAsset значение nullptr
312       Записывает в ImportAssetParameters.bReplaceExisting значение false
313       Записывает в ImportAssetParameters.DestinationName значение NewAssetName
316       Записывает в bImportHandledThroughInterchange значение InterchangeManager.ImportAsset(FPaths::GetPath(PackagePath), ScopedSourceData.GetSourceData(), ImportAssetParameters)
317       Если (!bImportHandledThroughInterchange)
320         Записывает в bImportHandledThroughInterchange значение InterchangeManager.ImportScene(FPaths::GetPath(PackagePath), ScopedSourceData.GetSourceData(), ImportAssetParameters)
321         Если (!bImportHandledThroughInterchange)
324           Вызывает Context.GetMessageLog().Message(EMessageSeverity::Info, FText::Format(LOCTEXT("Info_InterchangeFailedToImportAsset", "Interchange: Failed to import file {0}."), FText::FromString(FullFilename)))
331   Если (!bImportHandledThroughInterchange)
333     Если (FPackageName::DoesPackageExist(*PackagePath))
336       Объявляет — TArray<FAssetData> Assets;
337       Если (Registry->GetAssetsByPackageName(*PackagePath, Assets) && Assets.Num() == 1)
339         Если (UObject* ExistingAsset = Assets[0].GetAsset())
342           Объявляет — const bool bEligibleForReimport = !Utils::ExtractSourceFilePaths(ExistingAsset).ContainsByPredicate([&](const FString& In) { return !In.IsEmpty() && In == FullFilename; });
346           Если (bEligibleForReimport)
348             Вызывает ReimportAssetWithNewSource(ExistingAsset, FullFilename, OutPackagesToSave, Context)
353     Иначе
355       Объявляет — UPackage* NewPackage = CreatePackage(*PackagePath);
356       Если (!ensure(NewPackage))
358         Вызывает Context.AddMessage(EMessageSeverity::Error, FText::Format(LOCTEXT("Error_FailedToCreateAsset", "Failed to create new asset ({0}) for file ({1})."), FText::FromString(NewAssetName), FText::FromString(FullFilename)))
360       Иначе
362         Вызывает Context.AddMessage(EMessageSeverity::Info, FText::Format(LOCTEXT("Info_CreatingNewAsset", "Importing new asset {0}."), FText::FromString(PackagePath)))
365         Вызывает NewPackage->FullyLoad()
367         Объявляет — UObject* NewAsset = nullptr;
371         Объявляет — const FString Ext = FPaths::GetExtension(Addition.Filename.Get(), false);
372         Объявляет — const TArray<UFactory*>* Factories = InFactoriesByExtension.Find(Ext);
373         Если (Factories && Factories->Num() != 0)
376           Объявляет — TArray<UFactory*> SortFactories;
377           Объявляет — TArray<UFactory*> SceneFactories;
378           Перебор — for (UFactory* Factory : *Factories)
380             Если (Factory->IsA(USceneImportFactory::StaticClass()))
382               Вызывает SceneFactories.Add(Factory)
384             Иначе
386               Вызывает SortFactories.Add(Factory)
389           Если (SceneFactories.Num() > 0)
391             Вызывает SortFactories.Append(SceneFactories)
394           Объявляет — UFactory* const* PreferredFactory = SortFactories.FindByPredicate([&](UFactory* F) { return F->FactoryCanImport(FullFilename); });
395           Если (PreferredFactory)
397             Записывает в NewAsset значение AttemptImport((*PreferredFactory)->GetClass(), NewPackage, *NewAssetName, bCancelled, FullFilename)
400           Иначе
400             Перебор — for (UFactory* Factory : SortFactories)
402               Записывает в NewAsset значение AttemptImport(Factory->GetClass(), NewPackage, *NewAssetName, bCancelled, FullFilename)
404               Если (bCancelled || NewAsset)
406                 Выходит из ближайшего цикла или switch — break;
412         Записывает в NewPackage значение FindObject<UPackage>(nullptr, *PackagePath)
413         Если (NewPackage)
416           Если (!NewAsset)
418             Объявляет — TArray<UPackage*> Packages;
419             Вызывает Packages.Add(NewPackage)
421             Объявляет — TGuardValue<bool> SuppressSlowTaskMessages(Context.bSuppressSlowTaskMessages, true);
423             Объявляет — FText ErrorMessage;
424             Если (!UPackageTools::UnloadPackages(Packages, ErrorMessage))
426               Вызывает Context.AddMessage(EMessageSeverity::Error, FText::Format(LOCTEXT("Error_UnloadingPackage", "There was an error unloading a package: {0}."), ErrorMessage))
431             Вызывает Context.GetMessageLog().Message(EMessageSeverity::Info, FText::Format(LOCTEXT("Info_FailedToImportAsset", "Failed to import file {0}."), FText::FromString(FullFilename)))
433           Иначе
433             Если (!bCancelled)
435               Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
436               Вызывает GEditor->BroadcastObjectReimported(NewAsset)
438               Вызывает OutPackagesToSave.Add(NewPackage)
450   Вызывает Cache.CompleteTransaction(MoveTemp(Addition))
452   Если (!bCancelled && TimeLimit.Exceeded())
455     Вызывает AddedFiles.RemoveAt(0, Index + 1)
456     Завершает вызов без значения
460 Вызывает AddedFiles.Empty()
```

<a id="sym-1116817"></a>

## FContentDirectoryMonitor::ProcessAdditions::__anon0771a6270502

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 342 · function

```
FContentDirectoryMonitor::ProcessAdditions::__anon0771a6270502(const FString& In)
```

Лямбда AST · строки 342–344

```
342 Захват лямбды — [&]
343 Возвращает !In.IsEmpty() && In == FullFilename
```

<a id="sym-1116818"></a>

## FContentDirectoryMonitor::ProcessAdditions::__anon0771a6270602

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 394 · function

```
FContentDirectoryMonitor::ProcessAdditions::__anon0771a6270602(UFactory* F)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [&]
394 Возвращает F->FactoryCanImport(FullFilename)
```

<a id="sym-1116819"></a>

## FContentDirectoryMonitor::ProcessModifications

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 463 · function

```
void FContentDirectoryMonitor::ProcessModifications(const DirectoryWatcher::FTimeLimit & TimeLimit,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,FReimportFeedbackContext & Context)
```

AST · строки 463–596

```
465 Объявляет — FReimportManager* ReimportManager = FReimportManager::Instance();
467 Цикл — for (int32 Index = 0; Index < ModifiedFiles.Num(); ++Index)
469   Вызывает Context.MainTask->EnterProgressFrame()
471   Объявляет — DirectoryWatcher::FUpdateCacheTransaction& Change = ModifiedFiles[Index];
472   Объявляет — const FString FullFilename = Cache.GetDirectory() + Change.Filename.Get();
475   Если (Change.Action == DirectoryWatcher::EFileAction::Moved)
477     Объявляет — const FString OldFilename = Cache.GetDirectory() + Change.MovedFromFilename.Get();
478     Объявляет — const TArray<FAssetData> Assets = Utils::FindAssetsPertainingToFile(*Registry, OldFilename);
480     Если (Assets.Num() == 1)
482       Объявляет — UObject* Asset = Assets[0].GetAsset();
483       Если (Asset && Utils::ExtractSourceFilePaths(Asset).Num() == 1 && !MountedContentPath.IsEmpty())
485         Объявляет — UPackage* ExistingPackage = Asset->GetOutermost();
487         Объявляет — const bool bAssetWasDirty = IsAssetDirty(Asset);
489         Объявляет — const FString NewAssetName = ObjectTools::SanitizeObjectName(FPaths::GetBaseFilename(Change.Filename.Get()));
490         Объявляет — const FString PackagePath = UPackageTools::SanitizePackageName(MountedContentPath / FPaths::GetPath(Change.Filename.Get()));
491         Объявляет — const FString FullDestPath = PackagePath / NewAssetName;
493         Объявляет — const FText SrcPathText = FText::FromString(Assets[0].PackageName.ToString());
494         Объявляет — const FText DstPathText = FText::FromString(FullDestPath);
495         Объявляет — FPackagePath DestPackagePath;
496         Если (!FPackagePath::TryFromMountedName(FullDestPath, DestPackagePath))
498           Вызывает Context.AddMessage(EMessageSeverity::Warning, FText::Format(LOCTEXT("MoveWarning_NotInMountedPath", "Can't move {0} to {1} - {1} is not in a mounted path."), SrcPathText, DstPathText))
500         Иначе
502           Если (ExistingPackage && ExistingPackage->GetLoadedPath() == DestPackagePath)
505             Вызывает Cache.CompleteTransaction(MoveTemp(Change))
506             Переходит к следующей итерации — continue;
509           Если (FPackageName::DoesPackageExist(DestPackagePath, &DestPackagePath))
511             Вызывает Context.AddMessage(EMessageSeverity::Warning, FText::Format(LOCTEXT("MoveWarning_ExistingAsset", "Can't move {0} to {1} - one already exists."), SrcPathText, DstPathText))
513           Иначе
515             Объявляет — TArray<FAssetRenameData> RenameData;
516             Вызывает RenameData.Emplace(Asset, PackagePath, NewAssetName)
518             Вызывает Context.AddMessage(EMessageSeverity::Info, FText::Format(LOCTEXT("Success_MovedAsset", "Moving asset {0} to {1}."), SrcPathText, DstPathText))
520             Вызывает FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get().RenameAssetsWithDialog(RenameData)
522             Объявляет — TArray<FString> Filenames;
523             Вызывает Filenames.Add(FullFilename)
526             Вызывает FReimportManager::Instance()->UpdateReimportPaths(Asset, Filenames)
527             Вызывает Asset->MarkPackageDirty()
529             Если (!bAssetWasDirty)
531               Если (UPackage* NewPackage = Asset->GetOutermost())
533                 Вызывает OutPackagesToSave.Add(NewPackage)
541   Иначе
543     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
545     Объявляет — TArray<FString> NoReimportObjectPaths;
546     Объявляет — TArray<UObject*> ReimportObjects;
549     Перебор — for (const FAssetData& AssetData : Utils::FindAssetsPertainingToFile(*Registry, FullFilename))
551       Если (UClass* AssetClass = AssetData.GetClass())
553         Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetClass).Pin();
554         Если (!AssetTypeActions.IsValid() || !AssetTypeActions->IsImportedAsset())
556           Вызывает NoReimportObjectPaths.Add(AssetData.GetObjectPathString())
558         Иначе
558           Если (UObject* Asset = AssetData.GetAsset())
560             Вызывает ReimportObjects.Add(Asset)
565     Если (NoReimportObjectPaths.Num() > 0)
567       Если (!GIsAutomationTesting && !FApp::IsUnattended() && !FApp::IsGame())
569         Объявляет — FText DialogMessage = LOCTEXT("ReimportInfo_NoReimportAvailable", "Some of the assets would need to be reimported manually.");
570         Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogMessage)
573       Перебор — for (const FString& ObjectPathString : NoReimportObjectPaths)
575         Вызывает Context.AddMessage(EMessageSeverity::Warning, FText::Format(LOCTEXT("ReimportWarning_NoReimport", "Reimport for asset {0} is unavailable. Please import them manually."), FText::FromString(ObjectPathString)))
579     Перебор — for(UObject* ReimportObject: ReimportObjects)
581       Вызывает ReimportAsset(ReimportObject, FullFilename, OutPackagesToSave, Context)
586   Вызывает Cache.CompleteTransaction(MoveTemp(Change))
588   Если (TimeLimit.Exceeded())
590     Вызывает ModifiedFiles.RemoveAt(0, Index + 1)
591     Завершает вызов без значения
595 Вызывает ModifiedFiles.Empty()
```

<a id="sym-1116820"></a>

## FContentDirectoryMonitor::ReimportAssetWithNewSource

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 598 · function

```
void FContentDirectoryMonitor::ReimportAssetWithNewSource(UObject * InAsset,const FString & FullFilename,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,FReimportFeedbackContext & Context)
```

AST · строки 598–605

```
600 Объявляет — TArray<FString> Filenames;
601 Вызывает Filenames.Add(FullFilename)
602 Вызывает FReimportManager::Instance()->UpdateReimportPaths(InAsset, Filenames)
604 Вызывает ReimportAsset(InAsset, FullFilename, OutPackagesToSave, Context)
```

<a id="sym-1116821"></a>

## FContentDirectoryMonitor::ReimportAsset

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 607 · function

```
void FContentDirectoryMonitor::ReimportAsset(UObject * Asset,const FString & FullFilename,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,FReimportFeedbackContext & Context)
```

AST · строки 607–625

```
609 Объявляет — const bool bAssetWasDirty = IsAssetDirty(Asset);
610 Если (!FReimportManager::Instance()->Reimport(Asset, false /* Ask for new file */, false /* Show notification */))
612   Вызывает Context.AddMessage(EMessageSeverity::Error, FText::Format(LOCTEXT("Error_FailedToReimportAsset", "Failed to reimport asset {0}."), FText::FromString(Asset->GetName())))
614 Иначе
616   Вызывает Context.AddMessage(EMessageSeverity::Info, FText::Format(LOCTEXT("Success_CreatedNewAsset", "Reimported asset {0} from {1}."), FText::FromString(Asset->GetName()), FText::FromString(FullFilename)))
617   Если (!bAssetWasDirty)
619     Если (UPackage* NewPackage = Asset->GetOutermost())
621       Вызывает OutPackagesToSave.Add(NewPackage)
```

<a id="sym-1116822"></a>

## FContentDirectoryMonitor::ExtractAssetsToDelete

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 627 · function

```
void FContentDirectoryMonitor::ExtractAssetsToDelete(TArray<FAssetData> & OutAssetsToDelete)
```

AST · строки 627–641

```
629 Перебор — for (DirectoryWatcher::FUpdateCacheTransaction& Deletion : DeletedFiles)
631   Перебор — for (const FAssetData& AssetData : Utils::FindAssetsPertainingToFile(*Registry, Cache.GetDirectory() + Deletion.Filename.Get()))
633     Вызывает OutAssetsToDelete.Add(AssetData)
637   Вызывает Cache.CompleteTransaction(MoveTemp(Deletion))
640 Вызывает DeletedFiles.Empty()
```

<a id="sym-1116823"></a>

## FContentDirectoryMonitor::Abort

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.cpp, строка 643 · function

```
void FContentDirectoryMonitor::Abort()
```

AST · строки 643–668

```
645 Объявляет — using namespace DirectoryWatcher;
646 Перебор — for (FUpdateCacheTransaction& Add : AddedFiles)
648   Вызывает Cache.CompleteTransaction(MoveTemp(Add))
650 Вызывает AddedFiles.Empty()
652 Перебор — for (FUpdateCacheTransaction& Mod : ModifiedFiles)
654   Вызывает Cache.CompleteTransaction(MoveTemp(Mod))
656 Вызывает ModifiedFiles.Empty()
658 Перебор — for (FUpdateCacheTransaction& Del : DeletedFiles)
660   Вызывает Cache.CompleteTransaction(MoveTemp(Del))
662 Вызывает DeletedFiles.Empty()
664 Перебор — for (FUpdateCacheTransaction& Change : Cache.GetOutstandingChanges())
666   Вызывает Cache.CompleteTransaction(MoveTemp(Change))
```

<a id="sym-1116824"></a>

## FContentDirectoryMonitor::FContentDirectoryMonitor

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 24 · prototype

```
FContentDirectoryMonitor::FContentDirectoryMonitor(const FString & InDirectory,const DirectoryWatcher::FMatchRules & InMatchRules,const FString & InMountedContentPath=FString ())
```

[Разбор связанной реализации](symbols-1117.md#sym-1116801)

Комментарий исходника

```
Constructor.
@param InDirectory			Content directory path to monitor. Assumed to be absolute.
@param InMatchRules			Rules to select what will apply to this folder
@param InMountedContentPath	(optional) Mounted content path (eg /Engine/, /Game/) to which InDirectory maps.
```

<a id="sym-1116825"></a>

## FContentDirectoryMonitor::Tick

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 27 · prototype

```
void FContentDirectoryMonitor::Tick()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116807)

Комментарий исходника

```
Tick this monitor's cache to give it a chance to finish scanning for files
```

<a id="sym-1116826"></a>

## FContentDirectoryMonitor::StartProcessing

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 30 · prototype

```
int32 FContentDirectoryMonitor::StartProcessing()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116813)

Комментарий исходника

```
Start processing any outstanding changes this monitor is aware of
```

<a id="sym-1116827"></a>

## FContentDirectoryMonitor::ProcessAdditions

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 33 · prototype

```
void FContentDirectoryMonitor::ProcessAdditions(const DirectoryWatcher::FTimeLimit & TimeLimit,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,const TMap<FString,TArray<UFactory * >> & InFactoriesByExtension,FReimportFeedbackContext & Context)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116816)

Комментарий исходника

```
Extract the files we need to import from our outstanding changes (happens first)
```

<a id="sym-1116828"></a>

## FContentDirectoryMonitor::ProcessModifications

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 36 · prototype

```
void FContentDirectoryMonitor::ProcessModifications(const DirectoryWatcher::FTimeLimit & TimeLimit,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,FReimportFeedbackContext & Context)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116819)

Комментарий исходника

```
Process the outstanding changes that we have cached
```

<a id="sym-1116829"></a>

## FContentDirectoryMonitor::GetDeletedFilesNum

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 39 · function

```
int32 FContentDirectoryMonitor::GetDeletedFilesNum() const
```

Возвращает результат DeletedFiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает DeletedFiles.Num()
```

<a id="sym-1116830"></a>

## FContentDirectoryMonitor::ExtractAssetsToDelete

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 42 · prototype

```
void FContentDirectoryMonitor::ExtractAssetsToDelete(TArray<FAssetData> & OutAssetsToDelete)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116822)

Комментарий исходника

```
Extract the assets we need to delete from our outstanding changes (happens last)
```

<a id="sym-1116831"></a>

## FContentDirectoryMonitor::Abort

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 45 · prototype

```
void FContentDirectoryMonitor::Abort()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116823)

Комментарий исходника

```
Abort the current processing operation
```

<a id="sym-1116832"></a>

## FContentDirectoryMonitor::IgnoreNewFile

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 48 · prototype

```
void FContentDirectoryMonitor::IgnoreNewFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116803)

Комментарий исходника

```
Report an external change to the manager, such that a subsequent equal change reported by the os be ignored
```

<a id="sym-1116833"></a>

## FContentDirectoryMonitor::IgnoreFileModification

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 49 · prototype

```
void FContentDirectoryMonitor::IgnoreFileModification(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116804)

<a id="sym-1116834"></a>

## FContentDirectoryMonitor::IgnoreMovedFile

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 50 · prototype

```
void FContentDirectoryMonitor::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116805)

<a id="sym-1116835"></a>

## FContentDirectoryMonitor::IgnoreDeletedFile

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 51 · prototype

```
void FContentDirectoryMonitor::IgnoreDeletedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116806)

<a id="sym-1116836"></a>

## FContentDirectoryMonitor::Destroy

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 54 · prototype

```
void FContentDirectoryMonitor::Destroy()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116802)

Комментарий исходника

```
Destroy this monitor including its cache
```

<a id="sym-1116837"></a>

## FContentDirectoryMonitor::GetDirectory

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 57 · function

```
const FString & FContentDirectoryMonitor::GetDirectory() const
```

Возвращает результат Cache.GetDirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–57

```
57 Возвращает Cache.GetDirectory()
```

<a id="sym-1116838"></a>

## FContentDirectoryMonitor::GetMountPoint

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 60 · function

```
const FString & FContentDirectoryMonitor::GetMountPoint() const
```

Границы Ctags · строки 60–60

```
60 Возвращает MountedContentPath
```

<a id="sym-1116839"></a>

## FContentDirectoryMonitor::GetNumUnprocessedChanges

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 65 · prototype

```
int32 FContentDirectoryMonitor::GetNumUnprocessedChanges() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116810)

Комментарий исходника

```
Get the number of outstanding changes that we potentially have to process (when not already processing)
```

<a id="sym-1116840"></a>

## FContentDirectoryMonitor::IterateUnprocessedChanges

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 68 · prototype

```
void FContentDirectoryMonitor::IterateUnprocessedChanges(TFunctionRef<bool (const DirectoryWatcher::FUpdateCacheTransaction &,const FDateTime &)>) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116812)

Комментарий исходника

```
Iterate the current set of unprocessed file system changes
```

<a id="sym-1116841"></a>

## FContentDirectoryMonitor::ImportAsset

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 73 · prototype

```
void FContentDirectoryMonitor::ImportAsset(const FString & PackagePath,const FString & Filename,TArray<UPackage * > & OutPackagesToSave,const TMap<FString,TArray<UFactory * >> & InFactoriesByExtension,FReimportFeedbackContext & Context)
```

Комментарий исходника

```
Import a new asset into the specified package path, from the specified file
```

<a id="sym-1116842"></a>

## FContentDirectoryMonitor::ReimportAsset

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 76 · prototype

```
void FContentDirectoryMonitor::ReimportAsset(UObject * InAsset,const FString & FullFilename,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,FReimportFeedbackContext & Context)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116821)

Комментарий исходника

```
Reimport a specific asset
```

<a id="sym-1116843"></a>

## FContentDirectoryMonitor::ReimportAssetWithNewSource

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 79 · prototype

```
void FContentDirectoryMonitor::ReimportAssetWithNewSource(UObject * InAsset,const FString & FullFilename,TArray<TObjectPtr<UPackage>> & OutPackagesToSave,FReimportFeedbackContext & Context)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116820)

Комментарий исходника

```
Set the specified asset to import from the specified file, then attempt to reimport it
```

<a id="sym-1116844"></a>

## FContentDirectoryMonitor::ShouldConsiderChange

Source/Editor/UnrealEd/Private/AutoReimport/ContentDirectoryMonitor.h, строка 82 · prototype

```
bool FContentDirectoryMonitor::ShouldConsiderChange(const DirectoryWatcher::FUpdateCacheTransaction & Transaction) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116809)

Комментарий исходника

```
Check whether we should consider a change for the specified transaction
```

<a id="sym-1116845"></a>

## SWidgetStack::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 52 · function

```
SWidgetStack::SLATE_BEGIN_ARGS(SWidgetStack)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1116846"></a>

## SWidgetStack::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 53 · function

```
SWidgetStack::SLATE_END_ARGS()
```

Границы Ctags · строки 53–68

```
57 Операция — ChildSlot [ SNew(SBox) .HeightOverride(45.0f) [ SAssignNew(ScrollBox, SScrollBox) .Style(FAppStyle::Get(), "ScrollBoxNoShadow") .ScrollBarVisibility(EVisibility::Collapsed) .AllowOverscroll(EAllowOverscroll::No) ] ]
```

<a id="sym-1116847"></a>

## SWidgetStack::Add

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 70 · function

```
void SWidgetStack::Add(const TSharedRef<SWidget> & InWidget)
```

AST · строки 70–80

```
72 Операция — ScrollBox->AddSlot() [ InWidget ]
77 Операция — ++NumSlots
79 Вызывает ScrollBox->ScrollToEnd()
```

<a id="sym-1116848"></a>

## SWidgetStack::GetNumSlots

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 82 · function

```
int32 SWidgetStack::GetNumSlots() const
```

AST · строки 82–82

```
82 Возвращает NumSlots
```

<a id="sym-1116849"></a>

## SReimportFeedback::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 94 · function

```
SReimportFeedback::SLATE_BEGIN_ARGS(SReimportFeedback)
```

AST · строки 94–94

```
94 Инициализирует — : _ExpireDuration(3.f)
94 Пустое тело функции.
```

<a id="sym-1116850"></a>

## SReimportFeedback::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 96 · function

```
SReimportFeedback::SLATE_ARGUMENT(TWeakPtr<FReimportFeedbackContext>,FeedbackContext)
```

Границы Ctags · строки 96–112

```
108 Объявляет — auto Size = SCompoundWidget::ComputeDesiredSize(LayoutScale);
110 Записывает в Size.X значение TopRow->GetDesiredSize().X + 100
111 Возвращает Size
```

<a id="sym-1116851"></a>

## SReimportFeedback::Construct

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 114 · function

```
void SReimportFeedback::Construct(const FArguments & InArgs)
```

AST · строки 114–209

```
116 Записывает в ExpireDuration значение InArgs._ExpireDuration
117 Записывает в OnExpired значение InArgs._OnExpired
118 Записывает в FeedbackContext значение InArgs._FeedbackContext
120 Записывает в bPaused значение false
121 Записывает в bExpired значение false
123 Объявляет — auto OpenMessageLog = []{ FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog"); MessageLogModule.OpenMessageLog("AssetReimport"); };
128 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TopRow, SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ProcessingChanges", "Processing source file changes...")) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NotificationList.FontLight"))) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4,0,4,0)) [ SAssignNew(PauseButton, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("PauseTooltip", "Temporarily pause processing of these source content files")) .OnClicked(this, &SReimportFeedback::OnPauseClicked, InArgs._OnPauseClicked) [ SNew(SImage) .ColorAndOpacity(FLinearColor(.8f,.8f,.8f,1.f)) .Image(this, &SReimportFeedback::GetPlayPauseBrush) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(AbortButton, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("AbortTooltip", "Permanently abort processing of these source content files")) .OnClicked(this, &SReimportFeedback::OnAbortClicked, InArgs._OnAbortClicked) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.8f,0.8f,0.8f,1.f)) .Image(FAppStyle::GetBrush("GenericStop")) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0, 1)) .AutoHeight() [ SNew(SBox) .HeightOverride(2.0f) [ SAssignNew(ProgressBar, SProgressBar) .BorderPadding(FVector2D::ZeroVector) .Percent( this, &SReimportFeedback::GetProgressFraction ) ] ] + SVerticalBox::Slot() .Padding(FMargin(0, 5, 0, 0)) .AutoHeight() [ SAssignNew(WidgetStack, SWidgetStack) ] + SVerticalBox::Slot() .Padding(FMargin(0, 5, 0, 0)) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHyperlink) .Visibility(this, &SReimportFeedback::GetHyperlinkVisibility) .Text(LOCTEXT("OpenMessageLog", "Open message log")) .TextStyle(FCoreStyle::Get(), "SmallText") .OnNavigate_Lambda(OpenMessageLog) ] ]
```

<a id="sym-1116852"></a>

## SReimportFeedback::Construct::__anon400a062b0102

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 123 · function

```
SReimportFeedback::Construct::__anon400a062b0102
```

Лямбда AST · строки 123–126

```
123 Захват лямбды — []
124 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
125 Вызывает MessageLogModule.OpenMessageLog("AssetReimport")
```

<a id="sym-1116853"></a>

## SReimportFeedback::Add

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 212 · function

```
void SReimportFeedback::Add(const TSharedRef<SWidget> & Widget)
```

Передаёт управление WidgetStack->Add с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает WidgetStack->Add(Widget)
```

<a id="sym-1116854"></a>

## SReimportFeedback::Disable

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 218 · function

```
void SReimportFeedback::Disable()
```

AST · строки 218–227

```
221 Записывает в ExpireTimeout значение DirectoryWatcher::FTimeLimit(ExpireDuration)
223 Вызывает WidgetStack->SetVisibility(EVisibility::HitTestInvisible)
224 Вызывает PauseButton->SetVisibility(EVisibility::Collapsed)
225 Вызывает AbortButton->SetVisibility(EVisibility::Collapsed)
226 Вызывает ProgressBar->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1116855"></a>

## SReimportFeedback::Enable

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 230 · function

```
void SReimportFeedback::Enable()
```

AST · строки 230–239

```
232 Записывает в ExpireTimeout значение DirectoryWatcher::FTimeLimit()
234 Записывает в bPaused значение false
235 Вызывает WidgetStack->SetVisibility(EVisibility::Visible)
236 Вызывает PauseButton->SetVisibility(EVisibility::Visible)
237 Вызывает AbortButton->SetVisibility(EVisibility::Visible)
238 Вызывает ProgressBar->SetVisibility(EVisibility::Visible)
```

<a id="sym-1116856"></a>

## SReimportFeedback::GetProgressFraction

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 243 · function

```
TOptional<float> SReimportFeedback::GetProgressFraction() const
```

AST · строки 243–251

```
245 Объявляет — auto PinnedContext = FeedbackContext.Pin();
246 Если (PinnedContext.IsValid() && PinnedContext->GetScopeStack().Num() >= 0 )
248   Возвращает PinnedContext->GetScopeStack().GetProgressFraction(0)
250 Возвращает 1.f
```

<a id="sym-1116857"></a>

## SReimportFeedback::Tick

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 253 · function

```
void SReimportFeedback::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 253–267

```
255 Если (bExpired)
257   Завершает вызов без значения
259 Иначе
259   Если (ExpireTimeout.IsValid())
261     Если (ExpireTimeout.Exceeded())
263       Вызывает OnExpired.ExecuteIfBound()
264       Записывает в bExpired значение true
```

<a id="sym-1116858"></a>

## SReimportFeedback::GetPlayPauseBrush

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 270 · function

```
const FSlateBrush * SReimportFeedback::GetPlayPauseBrush() const
```

AST · строки 270–273

```
272 Возвращает bPaused ? FAppStyle::GetBrush("GenericPlay") : FAppStyle::GetBrush("GenericPause")
```

<a id="sym-1116859"></a>

## SReimportFeedback::OnPauseClicked

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 276 · function

```
FReply SReimportFeedback::OnPauseClicked(FSimpleDelegate UserOnClicked)
```

AST · строки 276–282

```
278 Записывает в bPaused значение !bPaused
280 Вызывает UserOnClicked.ExecuteIfBound()
281 Возвращает FReply::Handled()
```

<a id="sym-1116860"></a>

## SReimportFeedback::OnAbortClicked

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 285 · function

```
FReply SReimportFeedback::OnAbortClicked(FSimpleDelegate UserOnClicked)
```

AST · строки 285–290

```
288 Вызывает UserOnClicked.ExecuteIfBound()
289 Возвращает FReply::Handled()
```

<a id="sym-1116861"></a>

## SReimportFeedback::GetHyperlinkVisibility

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 293 · function

```
EVisibility SReimportFeedback::GetHyperlinkVisibility() const
```

AST · строки 293–296

```
295 Возвращает WidgetStack->GetNumSlots() != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1116862"></a>

## FReimportFeedbackContext::FReimportFeedbackContext

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 318 · function

```
FReimportFeedbackContext::FReimportFeedbackContext(const FSimpleDelegate & InOnPauseClicked,const FSimpleDelegate & InOnAbortClicked)
```

AST · строки 318–324

```
319 Инициализирует — : bSuppressSlowTaskMessages(false) , OnPauseClickedEvent(InOnPauseClicked) , OnAbortClickedEvent(InOnAbortClicked) , MessageLog("AssetReimport")
323 Пустое тело функции.
```

<a id="sym-1116863"></a>

## FReimportFeedbackContext::Show

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 326 · function

```
void FReimportFeedbackContext::Show(int32 TotalWork)
```

AST · строки 326–351

```
329 Вызывает MainTask.Reset()
330 Вызывает MainTask.Reset(new FScopedSlowTask(TotalWork, FText(), true, *this))
332 Если (NotificationContent.IsValid())
334   Вызывает NotificationContent->Enable()
336 Иначе
338   Записывает в NotificationContent значение SNew(SReimportFeedback) .FeedbackContext(AsShared()) .OnExpired(this, &FReimportFeedbackContext::OnNotificationExpired) .OnPauseClicked(OnPauseClickedEvent) .OnAbortClicked(OnAbortClickedEvent)
344   Объявляет — FNotificationInfo Info(AsShared());
345   Записывает в Info.bFireAndForget значение false
347   Записывает в Notification значение FSlateNotificationManager::Get().AddNotification(Info)
349   Вызывает MessageLog.NewPage(FText::Format(LOCTEXT("MessageLogPageLabel", "Outstanding source content changes {0}"), FText::AsTime(FDateTime::Now())))
```

<a id="sym-1116864"></a>

## FReimportFeedbackContext::Hide

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 353 · function

```
void FReimportFeedbackContext::Hide()
```

AST · строки 353–362

```
355 Вызывает MainTask.Reset()
357 Если (Notification.IsValid())
359   Вызывает NotificationContent->Disable()
360   Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-1116865"></a>

## FReimportFeedbackContext::OnNotificationExpired

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 364 · function

```
void FReimportFeedbackContext::OnNotificationExpired()
```

AST · строки 364–374

```
366 Если (Notification.IsValid())
368   Вызывает MessageLog.Notify(FText(), EMessageSeverity::Error)
369   Вызывает Notification->Fadeout()
371   Записывает в NotificationContent значение nullptr
372   Записывает в Notification значение nullptr
```

<a id="sym-1116866"></a>

## FReimportFeedbackContext::AddMessage

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 376 · function

```
void FReimportFeedbackContext::AddMessage(EMessageSeverity::Type Severity,const FText & Message)
```

AST · строки 376–380

```
378 Вызывает MessageLog.Message(Severity, Message)
379 Вызывает AddWidget(SNew(STextBlock).Text(Message))
```

<a id="sym-1116867"></a>

## FReimportFeedbackContext::AddWidget

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 382 · function

```
void FReimportFeedbackContext::AddWidget(const TSharedRef<SWidget> & Widget)
```

AST · строки 382–388

```
384 Если (NotificationContent.IsValid())
386   Вызывает NotificationContent->Add(Widget)
```

<a id="sym-1116868"></a>

## FReimportFeedbackContext::AsWidget

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 390 · function

```
TSharedRef<SWidget> FReimportFeedbackContext::AsWidget()
```

Возвращает результат NotificationContent.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает NotificationContent.ToSharedRef()
```

<a id="sym-1116869"></a>

## FReimportFeedbackContext::StartSlowTask

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 395 · function

```
void FReimportFeedbackContext::StartSlowTask(const FText & Task,bool bShowCancelButton)
```

AST · строки 395–410

```
397 Вызывает FFeedbackContext::StartSlowTask(Task, bShowCancelButton)
399 Если (NotificationContent.IsValid() && !bSuppressSlowTaskMessages && !Task.IsEmpty())
401   Если (SlowTaskText.IsValid())
403     Вызывает SlowTaskText->SetText(FText::Format(LOCTEXT("SlowTaskPattern_Default", "{0} (0%)"), Task))
405   Иначе
407     Вызывает NotificationContent->Add(SAssignNew(SlowTaskText, STextBlock).Text(Task))
```

<a id="sym-1116870"></a>

## FReimportFeedbackContext::ProgressReported

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 412 · function

```
void FReimportFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

AST · строки 412–418

```
414 Если (SlowTaskText.IsValid())
416   Вызывает SlowTaskText->SetText(FText::Format(LOCTEXT("SlowTaskPattern", "{0} ({1}%)"), DisplayMessage, FText::AsNumber(int(TotalProgressInterp * 100))))
```

<a id="sym-1116871"></a>

## FReimportFeedbackContext::FinalizeSlowTask

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.cpp, строка 420 · function

```
void FReimportFeedbackContext::FinalizeSlowTask()
```

AST · строки 420–429

```
422 Если (SlowTaskText.IsValid())
424   Вызывает SlowTaskText->SetVisibility(EVisibility::Collapsed)
425   Записывает в SlowTaskText значение nullptr
428 Вызывает FFeedbackContext::FinalizeSlowTask()
```

<a id="sym-1116872"></a>

## FReimportFeedbackContext::FReimportFeedbackContext

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 26 · prototype

```
FReimportFeedbackContext::FReimportFeedbackContext(const FSimpleDelegate & InOnPauseClicked,const FSimpleDelegate & InOnAbortClicked)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116862)

Комментарий исходника

```
Constructor
```

<a id="sym-1116873"></a>

## FReimportFeedbackContext::Hide

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 29 · prototype

```
void FReimportFeedbackContext::Hide()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116864)

Комментарий исходника

```
Destroy this reimport context
```

<a id="sym-1116874"></a>

## FReimportFeedbackContext::Show

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 32 · prototype

```
void FReimportFeedbackContext::Show(int32 TotalWork)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116863)

Комментарий исходника

```
Revive the notification if it was destroyed
```

<a id="sym-1116875"></a>

## FReimportFeedbackContext::GetMessageLog

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 35 · function

```
FMessageLog & FReimportFeedbackContext::GetMessageLog()
```

Границы Ctags · строки 35–35

```
35 Возвращает MessageLog
```

<a id="sym-1116876"></a>

## FReimportFeedbackContext::AddMessage

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 38 · prototype

```
void FReimportFeedbackContext::AddMessage(EMessageSeverity::Type Severity,const FText & Message)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116866)

Комментарий исходника

```
Add a message to the context (and message log)
```

<a id="sym-1116877"></a>

## FReimportFeedbackContext::AddWidget

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 41 · prototype

```
void FReimportFeedbackContext::AddWidget(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116867)

Комментарий исходника

```
Add a custom widget to the context
```

<a id="sym-1116878"></a>

## FReimportFeedbackContext::Serialize

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 44 · function

```
void FReimportFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1116879"></a>

## FReimportFeedbackContext::Serialize

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 45 · function

```
void FReimportFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1116880"></a>

## FReimportFeedbackContext::SerializeRecord

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 46 · function

```
void FReimportFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1116881"></a>

## FReimportFeedbackContext::OnSetCompletionState

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 47 · function

```
void FReimportFeedbackContext::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1116882"></a>

## FReimportFeedbackContext::AsWidget

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 48 · prototype

```
TSharedRef<SWidget> FReimportFeedbackContext::AsWidget()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116868)

<a id="sym-1116883"></a>

## FReimportFeedbackContext::StartSlowTask

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 49 · prototype

```
void FReimportFeedbackContext::StartSlowTask(const FText & Task,bool bShowCancelButton=false)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116869)

<a id="sym-1116884"></a>

## FReimportFeedbackContext::ProgressReported

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 50 · prototype

```
void FReimportFeedbackContext::ProgressReported(const float TotalProgressInterp,FText DisplayMessage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116870)

<a id="sym-1116885"></a>

## FReimportFeedbackContext::FinalizeSlowTask

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 51 · prototype

```
void FReimportFeedbackContext::FinalizeSlowTask()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116871)

<a id="sym-1116886"></a>

## FReimportFeedbackContext::OnNotificationExpired

Source/Editor/UnrealEd/Private/AutoReimport/ReimportFeedbackContext.h, строка 62 · prototype

```
void FReimportFeedbackContext::OnNotificationExpired()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116865)

Комментарий исходника

```
Called when our notification has expired
```

<a id="sym-1116887"></a>

## AutoSaveUtils::GetAutoSaveDir

Source/Editor/UnrealEd/Private/AutoSaveUtils.cpp, строка 8 · function

```
FString AutoSaveUtils::GetAutoSaveDir()
```

AST · строки 8–11

```
10 Возвращает FPaths::ProjectSavedDir() / TEXT("Autosaves")
```

<a id="sym-1116888"></a>

## AutoSaveUtils::GetAutoSaveDir

Source/Editor/UnrealEd/Private/AutoSaveUtils.h, строка 10 · prototype

```
FString AutoSaveUtils::GetAutoSaveDir()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116887)

Комментарий исходника

```
Get the root directory that we should save auto-saved assets and maps to
```

<a id="sym-1116889"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/AutomatedAssetImportData.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogAutomatedImport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1116890"></a>

## UAutomatedAssetImportData::UAutomatedAssetImportData

Source/Editor/UnrealEd/Private/AutomatedAssetImportData.cpp, строка 23 · function

```
UAutomatedAssetImportData::UAutomatedAssetImportData()
```

AST · строки 23–29

```
24 Инициализирует — : GroupName() , bReplaceExisting(false) , bSkipReadOnly(false)
27 Пустое тело функции.
```

<a id="sym-1116891"></a>

## UAutomatedAssetImportData::IsValid

Source/Editor/UnrealEd/Private/AutomatedAssetImportData.cpp, строка 31 · function

```
bool UAutomatedAssetImportData::IsValid() const
```

AST · строки 31–36

```
35 Возвращает Filenames.Num() > 0 && !DestinationPath.IsEmpty() && (FactoryName.IsEmpty() || Factory != nullptr)
```

<a id="sym-1116892"></a>

## UAutomatedAssetImportData::Initialize

Source/Editor/UnrealEd/Private/AutomatedAssetImportData.cpp, строка 38 · function

```
void UAutomatedAssetImportData::Initialize(TSharedPtr<FJsonObject> InImportGroupJsonData)
```

AST · строки 38–140

```
40 Записывает в ImportGroupJsonData значение InImportGroupJsonData
41 Если (Filenames.Num() > 0)
43   Перебор — for (FString& Filename : Filenames)
46     Записывает в Filename значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir(), Filename)
49   Если (!FactoryName.IsEmpty() && !FactoryName.StartsWith("/Script/"))
51     Объявляет — FName FactoryFName = *FactoryName;
53     Объявляет — EObjectFlags ExclusionFlags = RF_NoFlags;
54     Перебор — for (UFactory* TestFactory : TObjectRange<UFactory>(ExclusionFlags))
56       Если (TestFactory->GetClass()->GetFName() == FactoryFName)
59         Записывает в FactoryName значение TestFactory->GetClass()->GetPathName()
60         Выходит из ближайшего цикла или switch — break;
65   Если (!FactoryName.IsEmpty())
67     Объявляет — UClass* FactoryClass = LoadClass<UObject>(nullptr, *FactoryName, nullptr, LOAD_None, nullptr);
68     Если (FactoryClass)
70       Объявляет — UFactory* NewFactory = NewObject<UFactory>(GetTransientPackage(), FactoryClass);
72       Если (NewFactory->bEditorImport)
75         Объявляет — TArray<FString> InvalidFilesForFactory;
76         Перебор — for(const FString& Filename : Filenames)
78           Если (!NewFactory->FactoryCanImport(Filename))
80             Вызывает InvalidFilesForFactory.Add(Filename)
84         Если (InvalidFilesForFactory.Num() > 0)
86           Вызывает UE_LOGF(LogAutomatedImport, Error, "Factory %ls could not import one or more of the source files", *FactoryName)
87           Перебор — for(const FString& InvalidFiles : InvalidFilesForFactory)
89             Вызывает UE_LOGF(LogAutomatedImport, Error, "    %ls", *InvalidFiles)
92         Иначе
95           Записывает в Factory значение NewFactory
99     Иначе
101       Вызывает UE_LOGF(LogAutomatedImport, Error, "Factory %ls could not be found", *FactoryName)
104   Иначе
106     Вызывает UE_LOGF(LogAutomatedImport, Log, "Factory was not specified, will be set automatically")
110 Если (!DestinationPath.IsEmpty() && FPackageName::GetPackageMountPoint(DestinationPath) == NAME_None)
113   Записывает в DestinationPath значение TEXT("/Game") / DestinationPath
115   Вызывает UE_LOGF(LogAutomatedImport, Warning, "DestinationPath has no valid mount point.  Assuming /Game is the mount point")
118 Если (!LevelToLoad.IsEmpty())
120   Объявляет — FText FailReason;
122   Если (!FPackageName::IsValidLongPackageName(LevelToLoad, false, &FailReason))
124     Вызывает UE_LOGF(LogAutomatedImport, Error, "Invalid level specified: %ls", *FailReason.ToString())
128 Объявляет — FString PackagePath;
129 Объявляет — FString FailureReason;
130 Если (!FPackageName::TryConvertFilenameToLongPackageName(DestinationPath, PackagePath, &FailureReason))
132   Вызывает UE_LOGF(LogAutomatedImport, Error, "Invalid Destination Path (%ls): %ls", *DestinationPath, *FailureReason)
133   Вызывает DestinationPath.Empty()
135 Иначе
138   Записывает в DestinationPath значение PackagePath
```

<a id="sym-1116893"></a>

## UAutomatedAssetImportData::GetDisplayName

Source/Editor/UnrealEd/Private/AutomatedAssetImportData.cpp, строка 142 · function

```
FString UAutomatedAssetImportData::GetDisplayName() const
```

AST · строки 142–145

```
144 Возвращает GroupName.Len() > 0 ? GroupName : GetName()
```

<a id="sym-1116894"></a>

## UBaseWidgetBlueprint::UBaseWidgetBlueprint

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 10 · function

```
UBaseWidgetBlueprint::UBaseWidgetBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в WidgetTree значение CreateDefaultSubobject<UWidgetTree>(TEXT("WidgetTree"))
14 Вызывает WidgetTree->SetFlags(RF_Transactional | RF_ArchetypeObject)
```

<a id="sym-1116895"></a>

## UBaseWidgetBlueprint::PostLoad

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 17 · function

```
void UBaseWidgetBlueprint::PostLoad()
```

AST · строки 17–54

```
19 Вызывает Super::PostLoad()
22 Вызывает WidgetTree->SetFlags(RF_Transactional | RF_ArchetypeObject)
28 Вызывает ForEachSourceWidget([&](UWidget* InWidget) { if (INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(InWidget)) { TArray<FName> SlotNames; NamedSlotHost->GetSlotNames(SlotNames); for (FName SlotName : SlotNames) { if (UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName)) { if (SlotContent->Slot) { SlotContent->Slot = nullptr; } } } } })
50 Если (WidgetTree->RootWidget && WidgetTree->RootWidget->Slot)
52   Записывает в WidgetTree->RootWidget->Slot значение nullptr
```

<a id="sym-1116896"></a>

## UBaseWidgetBlueprint::PostLoad::__anon027e24c90102

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 28 · function

```
UBaseWidgetBlueprint::PostLoad::__anon027e24c90102(UWidget* InWidget)
```

Лямбда AST · строки 28–45

```
28 Захват лямбды — [&]
29 Если (INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(InWidget))
31   Объявляет — TArray<FName> SlotNames;
32   Вызывает NamedSlotHost->GetSlotNames(SlotNames)
34   Перебор — for (FName SlotName : SlotNames)
36     Если (UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName))
38       Если (SlotContent->Slot)
40         Записывает в SlotContent->Slot значение nullptr
```

<a id="sym-1116897"></a>

## UBaseWidgetBlueprint::GetAllSourceWidgets

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 56 · function

```
TArray<UWidget * > UBaseWidgetBlueprint::GetAllSourceWidgets()
```

AST · строки 56–64

```
58 Объявляет — TArray<UWidget*> Ret;
59 Вызывает ForEachSourceWidgetImpl([&Ret](UWidget* Inner) { Ret.Push(Inner); })
63 Возвращает Ret
```

<a id="sym-1116898"></a>

## UBaseWidgetBlueprint::GetAllSourceWidgets::__anon027e24c90202

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 59 · function

```
UBaseWidgetBlueprint::GetAllSourceWidgets::__anon027e24c90202(UWidget* Inner)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [&Ret]
60 Вызывает Ret.Push(Inner)
```

<a id="sym-1116899"></a>

## UBaseWidgetBlueprint::GetAllSourceWidgets

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 66 · function

```
TArray<const UWidget * > UBaseWidgetBlueprint::GetAllSourceWidgets() const
```

AST · строки 66–74

```
68 Объявляет — TArray<const UWidget*> Ret;
69 Вызывает ForEachSourceWidgetImpl([&Ret](UWidget* Inner) { Ret.Push(Inner); })
73 Возвращает Ret
```

<a id="sym-1116900"></a>

## UBaseWidgetBlueprint::GetAllSourceWidgets::__anon027e24c90302

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 69 · function

```
UBaseWidgetBlueprint::GetAllSourceWidgets::__anon027e24c90302(UWidget* Inner)
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — [&Ret]
70 Вызывает Ret.Push(Inner)
```

<a id="sym-1116901"></a>

## UBaseWidgetBlueprint::ForEachSourceWidget

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 76 · function

```
void UBaseWidgetBlueprint::ForEachSourceWidget(TFunctionRef<void (UWidget *)> Fn)
```

Передаёт управление ForEachSourceWidgetImpl с аргументами Fn. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает ForEachSourceWidgetImpl(Fn)
```

<a id="sym-1116902"></a>

## UBaseWidgetBlueprint::ForEachSourceWidget

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 81 · function

```
void UBaseWidgetBlueprint::ForEachSourceWidget(TFunctionRef<void (UWidget *)> Fn) const
```

Передаёт управление ForEachSourceWidgetImpl с аргументами Fn. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает ForEachSourceWidgetImpl(Fn)
```

<a id="sym-1116903"></a>

## UBaseWidgetBlueprint::ForEachSourceWidgetImpl

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 86 · function

```
void UBaseWidgetBlueprint::ForEachSourceWidgetImpl(TFunctionRef<void (UWidget *)> Fn) const
```

AST · строки 86–108

```
94 Объявляет — UWidgetTree* WidgetTreeForCapture = WidgetTree;
95 Вызывает ForEachObjectWithOuter( WidgetTree, [Fn, WidgetTreeForCapture](UObject* Inner) { if (UWidget* AsWidget = Cast<UWidget>(Inner)) { Fn(AsWidget); } }, EGetObjectsFlags::None,// Reject nested objects RF_NoFlags, EInternalObjectFlags::Garbage // Exclude Pending Kills )
```

<a id="sym-1116904"></a>

## UBaseWidgetBlueprint::ForEachSourceWidgetImpl::__anon027e24c90402

Source/Editor/UnrealEd/Private/BaseWidgetBlueprint.cpp, строка 98 · function

```
UBaseWidgetBlueprint::ForEachSourceWidgetImpl::__anon027e24c90402(UObject* Inner)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [Fn, WidgetTreeForCapture]
99 Если (UWidget* AsWidget = Cast<UWidget>(Inner))
101   Вызывает Fn(AsWidget)
```

<a id="sym-1116905"></a>

## FBookMark2DTypeActions::GetBookmarkClass

Source/Editor/UnrealEd/Private/Bookmarks/BookMark2DTypeActions.h, строка 19 · function

```
TSubclassOf<class UBookmarkBase> FBookMark2DTypeActions::GetBookmarkClass()
```

Возвращает результат UBookMark2D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UBookMark2D::StaticClass()
```

<a id="sym-1116906"></a>

## FBookMark2DTypeActions::InitFromViewport

Source/Editor/UnrealEd/Private/Bookmarks/BookMark2DTypeActions.h, строка 24 · function

```
void FBookMark2DTypeActions::InitFromViewport(UBookmarkBase * InBookmark,FEditorViewportClient & InViewportClient)
```

AST · строки 24–32

```
26 Если (UBookMark2D* Bookmark = Cast<UBookMark2D>(InBookmark))
28   Объявляет — FVector Location = InViewportClient.GetViewLocation();
29   Записывает в Bookmark->Zoom2D значение Location.X
30   Записывает в Bookmark->Location значение FIntPoint(Location.Y, Location.Z)
```

<a id="sym-1116907"></a>

## FBookMark2DTypeActions::JumpToBookmark

Source/Editor/UnrealEd/Private/Bookmarks/BookMark2DTypeActions.h, строка 34 · function

```
void FBookMark2DTypeActions::JumpToBookmark(UBookmarkBase * InBookmark,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,FEditorViewportClient & InViewportClient)
```

AST · строки 34–46

```
36 Если (UBookMark2D* Bookmark = Cast<UBookMark2D>(InBookmark))
39   Объявляет — FVector Location(Bookmark->Zoom2D, Bookmark->Location.X, Bookmark->Location.Y);
40   Перебор — for (FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
42     Вызывает ViewportClient->SetViewLocation(Location)
43     Вызывает ViewportClient->Invalidate()
```

<a id="sym-1116908"></a>

## FBookmarkScoped::FBookmarkScoped

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkScoped.cpp, строка 7 · function

```
FBookmarkScoped::FBookmarkScoped()
```

AST · строки 7–18

```
7 Инициализирует — : Actions(MakeShared<FBookmarkSingleViewportActions>())
11 Перебор — for (FEditorViewportClient* ViewportClient : GEditor->GetAllViewportClients())
13   Объявляет — UBookMark* BookMark = NewObject<UBookMark>();
14   Вызывает BookMark->AddToRoot()
15   Вызывает Actions->InitFromViewport(BookMark, *ViewportClient)
16   Вызывает BookMarks.Add(ViewportClient, BookMark)
```

<a id="sym-1116909"></a>

## FBookmarkScoped::~FBookmarkScoped

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkScoped.cpp, строка 21 · function

```
FBookmarkScoped::~FBookmarkScoped()
```

AST · строки 21–37

```
24 Перебор — for (FEditorViewportClient* ViewportClient : GEditor->GetAllViewportClients())
26   Если (UBookMark** BookMark = BookMarks.Find(ViewportClient))
28     Объявляет — TSharedPtr<FBookmarkBaseJumpToSettings> Settings = MakeShared<FBookmarkJumpToSettings>();
29     Вызывает Actions->JumpToBookmark(*BookMark, Settings, *ViewportClient)
33 Перебор — for (TPair<FEditorViewportClient*, UBookMark*>& Pair : BookMarks)
35   Вызывает Pair.Value->RemoveFromRoot()
```

<a id="sym-1116910"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorBookmarks,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1116911"></a>

## FBookmarkTypeToolsImpl::Notify

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 28 · function

```
void FBookmarkTypeToolsImpl::Notify(const FText & InText,const bool bInSuccess=true) const
```

AST · строки 28–35

```
30 Объявляет — FNotificationInfo Info(InText);
31 Записывает в Info.bUseLargeFont значение false
32 Записывает в Info.bUseSuccessFailIcons значение false
34 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1116912"></a>

## FBookmarkTypeToolsImpl::GetWorldSettings

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 37 · function

```
AWorldSettings * FBookmarkTypeToolsImpl::GetWorldSettings(FEditorViewportClient * InViewportClient)
```

Границы Ctags · строки 37–40

```
39 Возвращает const_cast<AWorldSettings*>(GetWorldSettings(const_cast<const FEditorViewportClient*>(InViewportClient)))
```

<a id="sym-1116913"></a>

## FBookmarkTypeToolsImpl::GetWorldSettings

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 42 · function

```
const AWorldSettings * FBookmarkTypeToolsImpl::GetWorldSettings(const FEditorViewportClient * InViewportClient)
```

Границы Ctags · строки 42–53

```
44 Если (InViewportClient != nullptr)
46   Если (const UWorld* World = InViewportClient->GetWorld())
48     Возвращает World->GetWorldSettings()
52 Возвращает nullptr
```

<a id="sym-1116914"></a>

## FBookmarkTypeToolsImpl::GetBookmarkTypeActions

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 55 · function

```
const TSharedPtr<IBookmarkTypeActions> FBookmarkTypeToolsImpl::GetBookmarkTypeActions(const AWorldSettings & WorldSettings) const
```

AST · строки 55–58

```
57 Возвращает GetBookmarkTypeActions(WorldSettings.GetDefaultBookmarkClass().Get())
```

<a id="sym-1116915"></a>

## FBookmarkTypeToolsImpl::GetBookmarkTypeActions

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 60 · function

```
const TSharedPtr<IBookmarkTypeActions> FBookmarkTypeToolsImpl::GetBookmarkTypeActions(const UClass * Class) const
```

AST · строки 60–78

```
62 Если (Class != nullptr)
64   Объявляет — auto FindBookmarkPred = [Class](const TSharedRef<IBookmarkTypeActions>& InActions) { // Explicitly check equality, not IsA. return Class == InActions->GetBookmarkClass(); };
70   Если (const TSharedRef<IBookmarkTypeActions>* FoundActions = BookmarkTypeActions.FindByPredicate(FindBookmarkPred))
72     Возвращает *FoundActions
76 Вызывает UE_LOGF(LogEditorBookmarks, Warning, "FBookmarkTypeToolsImpl::GetBookmarkTypeActions - Unable to get appropriate BookmarkTypeActions for Class %ls", *GetPathNameSafe(Class))
77 Возвращает nullptr
```

<a id="sym-1116916"></a>

## FBookmarkTypeToolsImpl::GetBookmarkTypeActions::__anon5c2cfcc80102

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 65 · function

```
FBookmarkTypeToolsImpl::GetBookmarkTypeActions::__anon5c2cfcc80102(const TSharedRef<IBookmarkTypeActions>& InActions)
```

Лямбда AST · строки 65–68

```
64 Захват лямбды — [Class]
67 Возвращает Class == InActions->GetBookmarkClass()
```

<a id="sym-1116917"></a>

## FBookmarkTypeToolsImpl::GetMaxNumberOfBookmarks

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 87 · function

```
const uint32 FBookmarkTypeToolsImpl::GetMaxNumberOfBookmarks(const FEditorViewportClient * InViewportClient) const
```

AST · строки 87–95

```
89 Если (const AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
91   Возвращает WorldSettings->GetMaxNumberOfBookmarks()
94 Возвращает 0
```

<a id="sym-1116918"></a>

## FBookmarkTypeToolsImpl::CheckBookmark

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 103 · function

```
const bool FBookmarkTypeToolsImpl::CheckBookmark(const uint32 InIndex,const FEditorViewportClient * InViewportClient) const
```

AST · строки 103–112

```
105 Если (const AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
107   Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
108   Возвращает Bookmarks.IsValidIndex(InIndex) && Bookmarks[InIndex] != nullptr
111 Возвращает false
```

<a id="sym-1116919"></a>

## FBookmarkTypeToolsImpl::CreateOrSetBookmark

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 120 · function

```
void FBookmarkTypeToolsImpl::CreateOrSetBookmark(const uint32 InIndex,FEditorViewportClient * InViewportClient) const
```

AST · строки 120–145

```
122 Объявляет — FScopedTransaction ScopedTransaction(FText::Format(LOCTEXT("SetBookmark", "Set Bookmark {0}"), InIndex));
124 Если (AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
126   Если (UBookmarkBase* Bookmark = WorldSettings->GetOrAddBookmark(InIndex, true))
128     Объявляет — const TSharedPtr<IBookmarkTypeActions> Actions = GetBookmarkTypeActions(Bookmark->GetClass());
129     Если (Actions.IsValid())
131       Вызывает Actions->InitFromViewport(Bookmark, *InViewportClient)
134     Объявляет — const FText NotifyMessage = LOCTEXT("CreateOrSetBookmarkSuccessFormat", "Saved bookmark {0}");
135     Вызывает Notify(FText::Format(NotifyMessage, InIndex), true)
137   Иначе
139     Вызывает UE_LOGF(LogEditorBookmarks, Error, "FBookmarkTypeToolsImpl::CreateOrSetBookmark - Failed to create bookmark at Index %d", InIndex)
141     Объявляет — const FText NotifyMessage = LOCTEXT("CreateOrSetBookmarkFailedFormat", "Failed to save bookmark {0}");
142     Вызывает Notify(FText::Format(NotifyMessage, InIndex), false)
```

<a id="sym-1116920"></a>

## FBookmarkTypeToolsImpl::CompactBookmarks

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 153 · function

```
void FBookmarkTypeToolsImpl::CompactBookmarks(FEditorViewportClient * InViewportClient) const
```

AST · строки 153–161

```
155 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("CompactedBookmarks", "Compacted Bookmarks"));
157 Если (AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
159   Вызывает WorldSettings->CompactBookmarks()
```

<a id="sym-1116921"></a>

## FBookmarkTypeToolsImpl::JumpToBookmark

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 170 · function

```
void FBookmarkTypeToolsImpl::JumpToBookmark(const uint32 InIndex,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,FEditorViewportClient * InViewportClient) const
```

AST · строки 170–203

```
172 Если (AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
174   Объявляет — bool bFailed = false;
175   Объявляет — const FText FailNotifyMessage = LOCTEXT("JumpToBookmarkFailedFormat", "No bookmark at {0} to jump to");
177   Объявляет — const TArray<UBookmarkBase*>& Bookmarks = WorldSettings->GetBookmarks();
178   Если (Bookmarks.IsValidIndex(InIndex))
180     Если (UBookmarkBase* Bookmark = Bookmarks[InIndex])
182       Объявляет — const TSharedPtr<IBookmarkTypeActions> Actions = GetBookmarkTypeActions(Bookmark->GetClass());
183       Если (Actions.IsValid())
185         Вызывает Actions->JumpToBookmark(Bookmark, InSettings, *InViewportClient)
188     Иначе
190       Вызывает UE_LOGF(LogEditorBookmarks, Warning, "FBookmarkTypeToolsImpl::JumpToBookmark - Null Bookmark at index %d", InIndex)
193   Иначе
195     Вызывает UE_LOGF(LogEditorBookmarks, Warning, "FBookmarkTypeToolsImpl::JumpToBookmark - Invalid bookmark index %d", InIndex)
198   Если (bFailed)
200     Вызывает Notify(FText::Format(FailNotifyMessage, InIndex), false)
```

<a id="sym-1116922"></a>

## FBookmarkTypeToolsImpl::ClearBookmark

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 211 · function

```
void FBookmarkTypeToolsImpl::ClearBookmark(const uint32 InIndex,FEditorViewportClient * InViewportClient) const
```

AST · строки 211–222

```
213 Объявляет — const FText ClearBookmarkMessage = FText::Format(LOCTEXT("ClearBookmarkSuccessFormat", "Cleared bookmark {0}"), InIndex);
214 Объявляет — FScopedTransaction ScopedTransaction(ClearBookmarkMessage);
216 Если (AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
218   Вызывает WorldSettings->ClearBookmark(InIndex)
220   Вызывает Notify(ClearBookmarkMessage, true)
```

<a id="sym-1116923"></a>

## FBookmarkTypeToolsImpl::ClearAllBookmarks

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 229 · function

```
void FBookmarkTypeToolsImpl::ClearAllBookmarks(FEditorViewportClient * InViewportClient) const
```

AST · строки 229–240

```
231 Объявляет — const FText ClearAllBookmarksMessage = LOCTEXT("ClearAllBookmarksSuccessFormat", "Cleared all bookmarks");
232 Объявляет — FScopedTransaction ScopedTransaction(ClearAllBookmarksMessage);
234 Если (AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
236   Вызывает WorldSettings->ClearAllBookmarks()
238   Вызывает Notify(ClearAllBookmarksMessage, true)
```

<a id="sym-1116924"></a>

## FBookmarkTypeToolsImpl::GetBookmarkClass

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 245 · function

```
const TSubclassOf<UBookmarkBase> FBookmarkTypeToolsImpl::GetBookmarkClass(const FEditorViewportClient * InViewportClient) const
```

AST · строки 245–253

```
247 Если (const AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
249   Возвращает WorldSettings->GetDefaultBookmarkClass()
252 Возвращает nullptr
```

<a id="sym-1116925"></a>

## FBookmarkTypeToolsImpl::RegisterBookmarkTypeActions

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 260 · function

```
void FBookmarkTypeToolsImpl::RegisterBookmarkTypeActions(const TSharedRef<IBookmarkTypeActions> & InActions)
```

Передаёт управление BookmarkTypeActions.Add с аргументами InActions. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает BookmarkTypeActions.Add(InActions)
```

<a id="sym-1116926"></a>

## FBookmarkTypeToolsImpl::UnregisterBookmarkTypeActions

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 270 · function

```
void FBookmarkTypeToolsImpl::UnregisterBookmarkTypeActions(const TSharedRef<IBookmarkTypeActions> & InActions)
```

Передаёт управление BookmarkTypeActions.Remove с аргументами InActions. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает BookmarkTypeActions.Remove(InActions)
```

<a id="sym-1116927"></a>

## FBookmarkTypeToolsImpl::UpgradeBookmarks

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 281 · function

```
void FBookmarkTypeToolsImpl::UpgradeBookmarks(class FEditorViewportClient * InViewportClient,AWorldSettings * InWorldSettings) const
```

AST · строки 281–346

```
285 Если (AWorldSettings* WorldSettings = GetWorldSettings(InViewportClient))
287   Если (WorldSettings != InWorldSettings)
289     Вызывает UE_LOGF(LogEditorBookmarks, Warning, "FBookmarkTypeToolsImpl::UpgradeBookmarks - Viewport client does not correspond to correct world (Viewport WorldSettings = %ls Expected WorldSettings = %ls)", *GetPathNameSafe(WorldSettings), *GetPathNameSafe(InWorldSettings))
291     Завершает вызов без значения
295   Если (UClass* NewBookmarkClass = InWorldSettings->GetDefaultBookmarkClass().Get())
297     Объявляет — const TSharedPtr<IBookmarkTypeActions> NewBookmarkActions = GetBookmarkTypeActions(*InWorldSettings);
298     Если (NewBookmarkActions.IsValid())
300       Объявляет — UClass* OldBookmarkClass = nullptr;
301       Объявляет — TSharedPtr<IBookmarkTypeActions> OldBookmarkActions = nullptr;
304       Объявляет — FViewportCameraTransform ViewportTransform = InViewportClient->GetViewTransform();
305       Объявляет — EViewModeIndex ViewMode = InViewportClient->GetViewMode();
307       Объявляет — const int32 NumBookmarks = InWorldSettings->GetMaxNumberOfBookmarks();
308       Объявляет — const TArray<UBookmarkBase*>& AvailableBookmarks = InWorldSettings->GetBookmarks();
315       Цикл — for (int32 i = 0; i < NumBookmarks; ++i)
317         Если (UBookmarkBase* OldBookmark = AvailableBookmarks[i])
319           Если (OldBookmarkClass == nullptr || OldBookmarkClass != OldBookmark->GetClass())
322             Записывает в OldBookmarkClass значение OldBookmark->GetClass()
323             Записывает в OldBookmarkActions значение GetBookmarkTypeActions(OldBookmarkClass)
326           Вызывает InWorldSettings->ClearBookmark(i)
328           Если (OldBookmarkActions.IsValid())
330             Вызывает OldBookmarkActions->JumpToBookmark(OldBookmark, nullptr, *InViewportClient)
331             Объявляет — UBookmarkBase* NewBookmark = InWorldSettings->GetOrAddBookmark(i, false);
332             Вызывает NewBookmarkActions->InitFromViewport(NewBookmark, *InViewportClient)
338       Вызывает InViewportClient->SetViewLocation(ViewportTransform.GetLocation())
339       Вызывает InViewportClient->SetLookAtLocation(ViewportTransform.GetLookAt())
340       Вызывает InViewportClient->SetOrthoZoom(ViewportTransform.GetOrthoZoom())
341       Вызывает InViewportClient->SetViewRotation(ViewportTransform.GetRotation())
342       Вызывает InViewportClient->SetViewMode(ViewMode)
```

<a id="sym-1116928"></a>

## IBookmarkTypeTools::Get

Source/Editor/UnrealEd/Private/Bookmarks/BookmarkTypeToolsImpl.cpp, строка 349 · function

```
IBookmarkTypeTools & IBookmarkTypeTools::Get()
```

Границы Ctags · строки 349–353

```
351 Объявляет — static FBookmarkTypeToolsImpl Impl;
352 Возвращает Impl
```

<a id="sym-1116929"></a>

## FScopedBusyCursor::FScopedBusyCursor

Source/Editor/UnrealEd/Private/BusyCursor.cpp, строка 10 · function

```
FScopedBusyCursor::FScopedBusyCursor()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-1116930"></a>

## FScopedBusyCursor::~FScopedBusyCursor

Source/Editor/UnrealEd/Private/BusyCursor.cpp, строка 15 · function

```
FScopedBusyCursor::~FScopedBusyCursor()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1116931"></a>

## FEditorCameraController::FEditorCameraController

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 13 · function

```
FEditorCameraController::FEditorCameraController()
```

AST · строки 13–20

```
14 Инициализирует — : Config(), MovementVelocity( 0.0f, 0.0f, 0.0f ), FOVVelocity( 0.0f ), RotationVelocityEuler( 0.0f, 0.0f, 0.0f ), OriginalFOVForRecoil( -1.0f )
19 Пустое тело функции.
```

<a id="sym-1116932"></a>

## FEditorCameraController::UpdateSimulation

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 36 · function

```
void FEditorCameraController::UpdateSimulation(const FCameraControllerUserImpulseData & UserImpulseData,const float DeltaTime,const bool bAllowRecoilIfNoImpulse,const float MovementSpeedScale,FVector & InOutCameraPosition,FVector & InOutCameraEuler,float & InOutCameraFOV)
```

AST · строки 36–92

```
45 Объявляет — bool bAnyUserImpulse = false;
50 Если ( UserImpulseData.RotateYawVelocityModifier != 0.0f || UserImpulseData.RotatePitchVelocityModifier != 0.0f || UserImpulseData.RotateRollVelocityModifier != 0.0f || UserImpulseData.MoveForwardBackwardImpulse != 0.0f || UserImpulseData.MoveRightLeftImpulse!= 0.0f || UserImpulseData.MoveWorldUpDownImpulse != 0.0f || UserImpulseData.MoveLocalUpDownImpulse != 0.0f || UserImpulseData.ZoomOutInImpulse != 0.0f || UserImpulseData.RotateYawImpulse != 0.0f || UserImpulseData.RotatePitchImpulse != 0.0f || UserImpulseData.RotateRollImpulse != 0.0f )
63   Записывает в bAnyUserImpulse значение true
66 Объявляет — FVector TranslationCameraEuler = InOutCameraEuler;
67 Если (Config.bPlanarCamera)
70   Записывает в TranslationCameraEuler.X значение 0
72   Записывает в TranslationCameraEuler.Y значение 0
75 Вызывает UpdatePosition( UserImpulseData, DeltaTime, MovementSpeedScale, TranslationCameraEuler, InOutCameraPosition )
80 Вызывает UpdateRotation( UserImpulseData, DeltaTime, InOutCameraEuler )
85 Вызывает UpdateFOV( UserImpulseData, DeltaTime, InOutCameraFOV )
90 Вызывает ApplyRecoil( DeltaTime, bAllowRecoilIfNoImpulse, bAnyUserImpulse, InOutCameraFOV )
```

<a id="sym-1116933"></a>

## FEditorCameraController::ResetVelocity

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 95 · function

```
void FEditorCameraController::ResetVelocity()
```

AST · строки 95–100

```
97 Записывает в MovementVelocity значение FVector::ZeroVector
98 Записывает в FOVVelocity значение 0.f
99 Записывает в RotationVelocityEuler значение FVector::ZeroVector
```

<a id="sym-1116934"></a>

## FEditorCameraController::IsRotating

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 104 · function

```
bool FEditorCameraController::IsRotating(void) const
```

AST · строки 104–111

```
106 Если ((RotationVelocityEuler.X != 0.0f) || (RotationVelocityEuler.Y != 0.0f) || (RotationVelocityEuler.Z != 0.0f))
108   Возвращает true
110 Возвращает false
```

<a id="sym-1116935"></a>

## FEditorCameraController::ApplyImpulseDeadZone

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 121 · function

```
void FEditorCameraController::ApplyImpulseDeadZone(const FCameraControllerUserImpulseData & InUserImpulse,FCameraControllerUserImpulseData & OutUserImpulse,bool & bOutAnyImpulseData)
```

AST · строки 121–189

```
125 Вызывает FMemory::Memzero( &OutUserImpulse, sizeof( OutUserImpulse ) )
129 Записывает в bOutAnyImpulseData значение false
131 Если ( FMath::Abs( InUserImpulse.MoveRightLeftImpulse ) >= Config.ImpulseDeadZoneAmount )
133   Записывает в OutUserImpulse.MoveRightLeftImpulse значение InUserImpulse.MoveRightLeftImpulse
134   Записывает в bOutAnyImpulseData значение true
137 Если ( FMath::Abs( InUserImpulse.MoveForwardBackwardImpulse ) >= Config.ImpulseDeadZoneAmount )
139   Записывает в OutUserImpulse.MoveForwardBackwardImpulse значение InUserImpulse.MoveForwardBackwardImpulse
140   Записывает в bOutAnyImpulseData значение true
143 Если ( FMath::Abs( InUserImpulse.MoveWorldUpDownImpulse ) >= Config.ImpulseDeadZoneAmount )
145   Записывает в OutUserImpulse.MoveWorldUpDownImpulse значение InUserImpulse.MoveWorldUpDownImpulse
146   Записывает в bOutAnyImpulseData значение true
149 Если ( FMath::Abs( InUserImpulse.MoveLocalUpDownImpulse ) >= Config.ImpulseDeadZoneAmount )
151   Записывает в OutUserImpulse.MoveLocalUpDownImpulse значение InUserImpulse.MoveLocalUpDownImpulse
152   Записывает в bOutAnyImpulseData значение true
155 Если ( FMath::Abs( InUserImpulse.RotateYawImpulse ) >= Config.ImpulseDeadZoneAmount )
157   Записывает в OutUserImpulse.RotateYawImpulse значение InUserImpulse.RotateYawImpulse
158   Записывает в bOutAnyImpulseData значение true
161 Если ( FMath::Abs( InUserImpulse.RotatePitchImpulse ) >= Config.ImpulseDeadZoneAmount )
163   Записывает в OutUserImpulse.RotatePitchImpulse значение InUserImpulse.RotatePitchImpulse
164   Записывает в bOutAnyImpulseData значение true
167 Если ( FMath::Abs( InUserImpulse.RotateRollImpulse ) >= Config.ImpulseDeadZoneAmount )
169   Записывает в OutUserImpulse.RotateRollImpulse значение InUserImpulse.RotateRollImpulse
170   Записывает в bOutAnyImpulseData значение true
173 Если ( FMath::Abs( InUserImpulse.ZoomOutInImpulse ) >= Config.ImpulseDeadZoneAmount )
175   Записывает в OutUserImpulse.ZoomOutInImpulse значение InUserImpulse.ZoomOutInImpulse
176   Записывает в bOutAnyImpulseData значение true
180 Записывает в OutUserImpulse.RotateYawVelocityModifier значение InUserImpulse.RotateYawVelocityModifier
181 Записывает в OutUserImpulse.RotatePitchVelocityModifier значение InUserImpulse.RotatePitchVelocityModifier
182 Записывает в OutUserImpulse.RotateRollVelocityModifier значение InUserImpulse.RotateRollVelocityModifier
183 Если ( OutUserImpulse.RotateYawVelocityModifier != 0.0f || OutUserImpulse.RotatePitchVelocityModifier != 0.0f || OutUserImpulse.RotateRollVelocityModifier != 0.0f )
187   Записывает в bOutAnyImpulseData значение true
```

<a id="sym-1116936"></a>

## FEditorCameraController::UpdatePosition

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 202 · function

```
void FEditorCameraController::UpdatePosition(const FCameraControllerUserImpulseData & UserImpulse,const float DeltaTime,const float MovementSpeedScale,const FVector & CameraEuler,FVector & InOutCameraPosition)
```

AST · строки 202–279

```
205 Объявляет — FVector LocalSpaceImpulse;
210 Записывает в LocalSpaceImpulse значение FVector( UserImpulse.MoveForwardBackwardImpulse, // Local space forward/back UserImpulse.MoveRightLeftImpulse, // Local space right/left UserImpulse.MoveLocalUpDownImpulse )
218 Объявляет — FVector WorldSpaceAcceleration;
221 Объявляет — const FQuat CameraOrientation = FQuat::MakeFromEuler( CameraEuler );
222 Объявляет — FVector WorldSpaceImpulse = CameraOrientation.RotateVector( LocalSpaceImpulse );
226 Обновляет WorldSpaceImpulse операцией += с FVector( 0.0f, // World space forward/back 0.0f, // World space right/left UserImpulse.MoveWorldUpDownImpulse )
238 Записывает в WorldSpaceAcceleration значение WorldSpaceImpulse * Config.MovementAccelerationRate * MovementSpeedScale
242 Если ( Config.bUsePhysicsBasedMovement )
245   Обновляет MovementVelocity операцией += с WorldSpaceAcceleration * DeltaTime
250   Объявляет — const float DampingFactor = FMath::Clamp( Config.MovementVelocityDampingAmount * DeltaTime, 0.0f, 0.75f );
253   Обновляет MovementVelocity операцией += с -MovementVelocity * DampingFactor
256 Иначе
259   Записывает в MovementVelocity значение WorldSpaceAcceleration
264 Если ( MovementVelocity.SizeSquared() > FMath::Square(Config.MaximumMovementSpeed * MovementSpeedScale) )
266   Записывает в MovementVelocity значение MovementVelocity.GetUnsafeNormal() * Config.MaximumMovementSpeed * MovementSpeedScale
271 Если ( MovementVelocity.SizeSquared() < FMath::Square(KINDA_SMALL_NUMBER) )
273   Записывает в MovementVelocity значение FVector::ZeroVector
278 Обновляет InOutCameraPosition операцией += с MovementVelocity * DeltaTime
```

<a id="sym-1116937"></a>

## FEditorCameraController::UpdateRotation

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 290 · function

```
void FEditorCameraController::UpdateRotation(const FCameraControllerUserImpulseData & UserImpulse,const float DeltaTime,FVector & InOutCameraEuler)
```

AST · строки 290–384

```
292 Объявляет — FVector RotateImpulseEuler = FVector( UserImpulse.RotateRollImpulse, UserImpulse.RotatePitchImpulse, UserImpulse.RotateYawImpulse );
297 Объявляет — FVector RotateVelocityModifierEuler = FVector( UserImpulse.RotateRollVelocityModifier, UserImpulse.RotatePitchVelocityModifier, UserImpulse.RotateYawVelocityModifier );
303 Цикл — for( int32 CurRotationAxis = 0; CurRotationAxis < 3; ++CurRotationAxis )
306   Объявляет — FVector::FReal& RotationVelocity = RotationVelocityEuler[ CurRotationAxis ];
308   Объявляет — const FVector::FReal RotationImpulse = RotateImpulseEuler[CurRotationAxis];
309   Объявляет — const FVector::FReal RotationVelocityModifier = RotateVelocityModifierEuler[ CurRotationAxis ];
313   Объявляет — FVector::FReal RotationAcceleration = RotationImpulse * Config.RotationAccelerationRate;
315   Если ( Config.bUsePhysicsBasedRotation || Config.bForceRotationalPhysics)
318     Обновляет RotationVelocity операцией += с RotationAcceleration * DeltaTime
323     Обновляет RotationVelocity операцией += с RotationVelocityModifier
328     Объявляет — const float DampingFactor = FMath::Clamp( Config.RotationVelocityDampingAmount * DeltaTime, 0.0f, 0.75f );
331     Обновляет RotationVelocity операцией += с -RotationVelocity * DampingFactor
334   Иначе
337     Записывает в RotationVelocity значение RotationAcceleration
342     Обновляет RotationVelocity операцией += с RotationVelocityModifier
347   Записывает в RotationVelocity значение FMath::Clamp(RotationVelocity, -Config.MaximumRotationSpeed, Config.MaximumRotationSpeed)
350   Если ( FMath::Abs( RotationVelocity ) < KINDA_SMALL_NUMBER )
352     Записывает в RotationVelocity значение 0.0f
357   Обновляет InOutCameraEuler[ CurRotationAxis ] операцией += с RotationVelocity * DeltaTime
361   Если ( CurRotationAxis == 1 )
364     Объявляет — FVector::FReal Angle = FMath::Fmod(InOutCameraEuler[ CurRotationAxis ], 360.0);
365     Если (Angle > 180.)
367       Обновляет Angle операцией -= с 360.
369     Иначе
369       Если (Angle < -180.)
371         Обновляет Angle операцией += с 360.
374     Если (Config.bLockedPitch)
377       Записывает в InOutCameraEuler[ CurRotationAxis ] значение FMath::Clamp( Angle, (FVector::FReal)Config.MinimumAllowedPitchRotation, (FVector::FReal)Config.MaximumAllowedPitchRotation )
```

<a id="sym-1116938"></a>

## FEditorCameraController::UpdateFOV

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 395 · function

```
void FEditorCameraController::UpdateFOV(const FCameraControllerUserImpulseData & UserImpulse,const float DeltaTime,float & InOutCameraFOV)
```

AST · строки 395–449

```
398 Объявляет — float FOVAcceleration = UserImpulse.ZoomOutInImpulse * Config.FOVAccelerationRate;
402 Если ( FMath::Abs( FOVAcceleration ) > KINDA_SMALL_NUMBER )
405   Если ( OriginalFOVForRecoil < 0.0f )
407     Записывает в OriginalFOVForRecoil значение InOutCameraFOV
412 Если ( Config.bUsePhysicsBasedFOV )
415   Обновляет FOVVelocity операцией += с FOVAcceleration * DeltaTime
420   Объявляет — const float DampingFactor = FMath::Clamp( Config.FOVVelocityDampingAmount * DeltaTime, 0.0f, 0.75f );
423   Обновляет FOVVelocity операцией += с -FOVVelocity * DampingFactor
426 Иначе
429   Записывает в FOVVelocity значение FOVAcceleration
434 Записывает в FOVVelocity значение FMath::Clamp<float>(FOVVelocity, -Config.MaximumFOVSpeed, Config.MaximumFOVSpeed )
437 Если ( FMath::Abs( FOVVelocity ) < KINDA_SMALL_NUMBER )
439   Записывает в FOVVelocity значение 0.0f
444 Обновляет InOutCameraFOV операцией += с FOVVelocity * DeltaTime
448 Записывает в InOutCameraFOV значение FMath::Clamp( InOutCameraFOV, Config.MinimumAllowedFOV, Config.MaximumAllowedFOV )
```

<a id="sym-1116939"></a>

## FEditorCameraController::ApplyRecoil

Source/Editor/UnrealEd/Private/CameraController.cpp, строка 461 · function

```
void FEditorCameraController::ApplyRecoil(const float DeltaTime,const bool bAllowRecoilIfNoImpulse,bool bAnyUserImpulse,float & InOutCameraFOV)
```

AST · строки 461–507

```
463 Объявляет — bool bIsRecoilingFOV = false;
467 Если ( Config.bEnableFOVRecoil )
470   Если ( OriginalFOVForRecoil >= 0.0f )
473     Если ( !bAnyUserImpulse && bAllowRecoilIfNoImpulse )
476       Записывает в FOVVelocity значение 0.0f
478       Объявляет — const float FOVDistance = FMath::Abs( InOutCameraFOV - OriginalFOVForRecoil );
479       Если ( FOVDistance > 0.1f )
482         Объявляет — const float CameraFOVRecoilSpeedScale = 10.0f;
484         Если ( InOutCameraFOV < OriginalFOVForRecoil )
486           Обновляет InOutCameraFOV операцией += с FOVDistance * DeltaTime * CameraFOVRecoilSpeedScale
488         Иначе
490           Обновляет InOutCameraFOV операцией -= с FOVDistance * DeltaTime * CameraFOVRecoilSpeedScale
494         Записывает в bIsRecoilingFOV значение true
496       Иначе
499         Записывает в InOutCameraFOV значение OriginalFOVForRecoil
502         Записывает в OriginalFOVForRecoil значение -1.0f
```

<a id="sym-1116940"></a>

## FClassIconFinder::FindIconForActors

Source/Editor/UnrealEd/Private/ClassIconFinder.cpp, строка 19 · function

```
const FSlateBrush * FClassIconFinder::FindIconForActors(const TArray<TWeakObjectPtr<AActor>> & InActors,UClass * & CommonBaseClass)
```

AST · строки 19–53

```
22 Объявляет — FSlateIcon CommonIcon;
24 Цикл — for( int32 ActorIdx = 0; ActorIdx < InActors.Num(); ++ActorIdx )
26   Объявляет — TWeakObjectPtr<const AActor> Actor = InActors[ActorIdx];
27   Объявляет — UClass* ObjClass = Actor->GetClass();
28   Вызывает check(ObjClass)
30   Если (!CommonBaseClass)
32     Записывает в CommonBaseClass значение ObjClass
34   Цикл с условием — while (!ObjClass->IsChildOf(CommonBaseClass))
36     Записывает в CommonBaseClass значение CommonBaseClass->GetSuperClass()
39   Объявляет — FSlateIcon ActorIcon = FindSlateIconForActor(Actor);
41   Если (!CommonIcon.IsSet())
43     Записывает в CommonIcon значение ActorIcon
46   Если (CommonIcon != ActorIcon)
48     Записывает в CommonIcon значение FSlateIconFinder::FindIconForClass(CommonBaseClass)
52 Возвращает CommonIcon.GetOptionalIcon()
```

<a id="sym-1116941"></a>

## FClassIconFinder::FindSlateIconForActor

Source/Editor/UnrealEd/Private/ClassIconFinder.cpp, строка 55 · function

```
FSlateIcon FClassIconFinder::FindSlateIconForActor(const TWeakObjectPtr<const AActor> & InActor)
```

AST · строки 55–76

```
58 Объявляет — const AActor* Actor = InActor.Get();
60 Если ( Actor )
62   Объявляет — FName IconName = Actor->GetCustomIconName();
63   Если (IconName != NAME_None)
65     Возвращает FSlateIconFinder::FindIcon(IconName)
69   Возвращает FSlateIconFinder::FindIconForClass(Actor->GetClass())
71 Иначе
74   Возвращает FSlateIconFinder::FindIcon("ClassIcon.Deleted")
```

<a id="sym-1116942"></a>

## FClassIconFinder::FindIconForActor

Source/Editor/UnrealEd/Private/ClassIconFinder.cpp, строка 78 · function

```
const FSlateBrush * FClassIconFinder::FindIconForActor(const TWeakObjectPtr<const AActor> & InActor)
```

AST · строки 78–81

```
80 Возвращает FindSlateIconForActor(InActor).GetOptionalIcon()
```

<a id="sym-1116943"></a>

## FClassIconFinder::GetIconClassForBlueprint

Source/Editor/UnrealEd/Private/ClassIconFinder.cpp, строка 83 · function

```
const UClass * FClassIconFinder::GetIconClassForBlueprint(const UBlueprint * InBlueprint)
```

AST · строки 83–98

```
85 Если ( !InBlueprint )
87   Возвращает nullptr
91 Если ( const UClass* GeneratedClass = InBlueprint->GeneratedClass )
93   Возвращает GeneratedClass
97 Возвращает GetIconClassForAssetData(FAssetData(InBlueprint))
```

<a id="sym-1116944"></a>

## FClassIconFinder::GetIconClassForAssetData

Source/Editor/UnrealEd/Private/ClassIconFinder.cpp, строка 100 · function

```
const UClass * FClassIconFinder::GetIconClassForAssetData(const FAssetData & InAssetData,bool * bOutIsClassType)
```

AST · строки 100–148

```
102 Если ( bOutIsClassType )
104   Записывает в *bOutIsClassType значение false
107 Объявляет — UClass* AssetClass = FindObjectSafe<UClass>(InAssetData.AssetClassPath);
108 Если ( !AssetClass )
110   Возвращает nullptr
113 Если ( AssetClass == UClass::StaticClass() )
115   Если ( bOutIsClassType )
117     Записывает в *bOutIsClassType значение true
120   Возвращает FindObject<UClass>(nullptr, *InAssetData.GetObjectPathString())
123 Объявляет — static const FName IgnoreClassThumbnail(TEXT("IgnoreClassThumbnail"));
124 Если ( (AssetClass->IsChildOf<UBlueprint>() || AssetClass->IsChildOf<UClass>()) && !AssetClass->HasMetaDataHierarchical(IgnoreClassThumbnail))
127   Если ( bOutIsClassType )
129     Записывает в *bOutIsClassType значение true
133   Объявляет — FString ParentClassName;
134   Если ( !InAssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName) )
136     Вызывает InAssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
138   Если ( !ParentClassName.IsEmpty() )
140     Объявляет — UObject* Outer = nullptr;
141     Вызывает ResolveName(Outer, ParentClassName, false, false)
142     Возвращает FindObject<UClass>(Outer, *ParentClassName)
147 Возвращает AssetClass
```

<a id="sym-1116945"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetRegUtil)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1116946"></a>

## FSortableDependencyEntry::FSortableDependencyEntry

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 37 · function

```
FSortableDependencyEntry::FSortableDependencyEntry(const FName & InLongPackageName,const FName & InFilePath,const FName & InExtension,const int32 InDepSet,const int32 InDepHierarchy,const int32 InDepOrder,bool InHasDependencies,TSet<FTopLevelAssetPath> && InClasses)
```

AST · строки 37–47

```
38 Инициализирует — : LongPackageName(InLongPackageName) , FilePath(InFilePath) , Extension(InExtension) , Classes(MoveTemp(InClasses)) , DepSet(InDepSet) , DepHierarchy(InDepHierarchy) , DepOrder(InDepOrder) , bHasDependencies(InHasDependencies) , bIsAsset(true)
47 Пустое тело функции.
```

<a id="sym-1116947"></a>

## FSortableDependencyEntry::FSortableDependencyEntry

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 50 · function

```
FSortableDependencyEntry::FSortableDependencyEntry(const FName & InFilePath,const FName & InExtension,const int32 InDepSet)
```

AST · строки 50–59

```
51 Инициализирует — : LongPackageName(NAME_UnresolvedPackageName) , FilePath(InFilePath) , Extension( InExtension ) , DepSet(InDepSet) , DepHierarchy(0) , DepOrder(0) , bHasDependencies(false) , bIsAsset(false)
59 Пустое тело функции.
```

<a id="sym-1116948"></a>

## FSortableDependencySortForHeaders::operator ()

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 88 · function

```
bool FSortableDependencySortForHeaders::operator ()(const FSortableDependencyEntry & A,const FSortableDependencyEntry & B) const
```

AST · строки 88–91

```
90 Возвращает (A.DepHierarchy == B.DepHierarchy) ? A.DepOrder < B.DepOrder : A.DepHierarchy < B.DepHierarchy
```

<a id="sym-1116949"></a>

## FSortableDependencySortForExports::operator ()

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 96 · function

```
bool FSortableDependencySortForExports::operator ()(const FSortableDependencyEntry & A,const FSortableDependencyEntry & B) const
```

AST · строки 96–99

```
98 Возвращает (A.DepHierarchy == B.DepHierarchy) ? A.DepOrder < B.DepOrder : A.DepHierarchy > B.DepHierarchy
```

<a id="sym-1116950"></a>

## FSortableDependencySort::FSortableDependencySort

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 105 · function

```
FSortableDependencySort::FSortableDependencySort(const TArray<FName> & InGroupExtensions,const TArray<FTopLevelAssetPath> & InGroupClasses,const TMap<FName,int32> InExtensionPriority)
```

AST · строки 105–111

```
106 Инициализирует — : GroupExtensions(InGroupExtensions) , GroupClasses(InGroupClasses) , ExtensionPriority(InExtensionPriority)
109 Пустое тело функции.
```

<a id="sym-1116951"></a>

## FSortableDependencySort::operator ()

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 117 · function

```
bool FSortableDependencySort::operator ()(const FSortableDependencyEntry & A,const FSortableDependencyEntry & B) const
```

AST · строки 117–197

```
120 Объявляет — bool bIsAExtensionGrouped = GroupExtensions.Contains(A.Extension);
121 Объявляет — bool bIsBExtensionGrouped = GroupExtensions.Contains(B.Extension);
124 Если (bIsAExtensionGrouped != bIsBExtensionGrouped)
126   Возвращает bIsAExtensionGrouped < bIsBExtensionGrouped
130 Объявляет — bool bIsAClassGrouped = false;
131 Объявляет — bool bIsBClassGrouped = false;
132 Объявляет — FTopLevelAssetPath AClass;
133 Объявляет — FTopLevelAssetPath BClass;
134 Перебор — for (const FTopLevelAssetPath& Class : GroupClasses)
136   Если (A.Classes.Contains(Class))
138     Записывает в AClass значение Class
139     Записывает в bIsAClassGrouped значение true
141   Если (B.Classes.Contains(Class))
143     Записывает в BClass значение Class
144     Записывает в bIsBClassGrouped значение true
147 Если (bIsAClassGrouped != bIsBClassGrouped)
149   Возвращает bIsAClassGrouped < bIsBClassGrouped
152 Если ((AClass != BClass) && bIsAClassGrouped && bIsBClassGrouped)
154   Возвращает BClass.Compare(AClass) < 0
157 Если (A.DepSet != B.DepSet)
159   Возвращает A.DepSet < B.DepSet
162 Объявляет — const int32 *AExtPriority = ExtensionPriority.Find(A.Extension);
163 Объявляет — const int32 *BExtPriority = ExtensionPriority.Find(B.Extension);
166 Если (!AExtPriority || !BExtPriority)
168   Если (!AExtPriority && !BExtPriority)
170     Возвращает A.DepHierarchy == B.DepHierarchy ? A.DepOrder < B.DepOrder : A.DepHierarchy < B.DepHierarchy
173   Если (!AExtPriority)
175     Возвращает true
177   Возвращает false
180 Если (*AExtPriority != *BExtPriority)
182   Возвращает *AExtPriority < *BExtPriority
185 Если (A.DepHierarchy != B.DepHierarchy)
187   Если (A.Extension == NAME_uexp)
189     Возвращает A.DepHierarchy > B.DepHierarchy
191   Возвращает A.DepHierarchy < B.DepHierarchy
194 Возвращает A.DepOrder < B.DepOrder
```

<a id="sym-1116952"></a>

## UAssetRegUtilCommandlet::UAssetRegUtilCommandlet

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 200 · function

```
UAssetRegUtilCommandlet::UAssetRegUtilCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 200–203

```
201 Инициализирует — : Super(ObjectInitializer)
202 Пустое тело функции.
```

<a id="sym-1116953"></a>

## UAssetRegUtilCommandlet::RecursivelyGrabDependencies

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 205 · function

```
void UAssetRegUtilCommandlet::RecursivelyGrabDependencies(TArray<FSortableDependencyEntry> & OutSortableDependencies,const int32 & DepSet,int32 & DepOrder,int32 DepHierarchy,TSet<FName> & ProcessedFiles,const TSet<FName> & OriginalSet,const FName & FilePath,const FName & PackageFName,const TArray<FTopLevelAssetPath> & FilterByClasses)
```

AST · строки 205–255

```
208 Объявляет — bool bHasDependencies = false;
210 Объявляет — TArray<FName> Dependencies;
211 Вызывает AssetRegistry->GetDependencies(PackageFName, Dependencies)
213 Объявляет — TArray<FAssetData> AssetsData;
214 Вызывает AssetRegistry->GetAssetsByPackageName(PackageFName, AssetsData, true)
215 Объявляет — TSet<FTopLevelAssetPath> Classes;
216 Вызывает Classes.Reserve(AssetsData.Num())
217 Перебор — for (const FAssetData& AssetData : AssetsData)
219   Вызывает Classes.Add(AssetData.AssetClassPath)
220   Объявляет — TArray<FTopLevelAssetPath> AncestorClasses;
221   Вызывает AssetRegistry->GetAncestorClassNames(AssetData.AssetClassPath, AncestorClasses)
222   Вызывает Classes.Append(AncestorClasses)
224 Объявляет — TSet<FTopLevelAssetPath> FilteredClasses;
225 Перебор — for (const FTopLevelAssetPath& FilterClass : FilterByClasses)
227   Если (Classes.Contains(FilterClass))
229     Вызывает FilteredClasses.Add(FilterClass)
234 Вызывает ProcessedFiles.Add(FilePath)
235 Объявляет — FName ExtensionFName = FName(*FPaths::GetExtension(FilePath.ToString()));
236 Вызывает OutSortableDependencies.Add(FSortableDependencyEntry(PackageFName, FilePath, ExtensionFName, DepSet, DepHierarchy, DepOrder, Dependencies.Num()>0, MoveTemp(FilteredClasses)))
238 Операция — ++DepOrder
240 Если (Dependencies.Num()>0)
243   Цикл — for (int32 DependencyIndex = Dependencies.Num() - 1; DependencyIndex >= 0; --DependencyIndex)
245     Объявляет — const FName& DepPackageName = Dependencies[DependencyIndex];
246     Объявляет — const FString DepFilePath = FPackageName::LongPackageNameToFilename(DepPackageName.ToString(), TEXT(".uasset")).ToLower();
247     Объявляет — const FName DepPathFName = FName(*DepFilePath);
249     Если (!ProcessedFiles.Contains(DepPathFName) && OriginalSet.Contains(DepPathFName))
251       Вызывает RecursivelyGrabDependencies(OutSortableDependencies, DepSet, DepOrder, DepHierarchy + 1, ProcessedFiles, OriginalSet, DepPathFName, DepPackageName, FilterByClasses)
```

<a id="sym-1116954"></a>

## UAssetRegUtilCommandlet::ReorderOrderFile

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 257 · function

```
void UAssetRegUtilCommandlet::ReorderOrderFile(const FString & OrderFilePath,const FString & ReorderFileOutPath)
```

AST · строки 257–386

```
259 Объявляет — TSet<FName> OriginalEntrySet;
260 Если (!LoadOrderFiles(OrderFilePath, OriginalEntrySet))
262   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not load specified order file.")
263   Завершает вызов без значения
266 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Generating new file order via Asset Registry.")
268 Объявляет — TArray<FSortableDependencyEntry> UnsortedEntries;
269 Вызывает UnsortedEntries.Empty(OriginalEntrySet.Num())
272 Объявляет — TSet<FName> ProcessedFiles;
273 Вызывает ProcessedFiles.Reserve(OriginalEntrySet.Num())
275 Объявляет — TSet<FName> AssetExtensions;
276 Вызывает AssetExtensions.Add(NAME_uasset)
277 Вызывает AssetExtensions.Add(NAME_umap)
279 Объявляет — TSet<FName> ExtraAssetExtensions;
280 Вызывает ExtraAssetExtensions.Add(NAME_uexp)
281 Вызывает ExtraAssetExtensions.Add(NAME_ubulk)
282 Вызывает ExtraAssetExtensions.Add(NAME_uptnl)
284 Объявляет — TArray<FTopLevelAssetPath> FilterByClasses;
285 Вызывает FilterByClasses.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Material")))
286 Вызывает FilterByClasses.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("MaterialFunction")))
287 Вызывает FilterByClasses.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("MaterialInstance")))
288 Вызывает FilterByClasses.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("BlueprintCore")))
289 Вызывает FilterByClasses.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("ParticleEmitter")))
290 Вызывает FilterByClasses.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("ParticleModule")))
293 Объявляет — int32 DepSet = 0;
294 Перебор — for (const FName& FilePath : OriginalEntrySet)
296   Операция — ++DepSet
297   Если (!ProcessedFiles.Contains(FilePath))
299     Объявляет — const FString FilePathExtension = FPaths::GetExtension(FilePath.ToString());
300     Объявляет — const FName FNameExtension = FName(*FilePathExtension);
301     Если (AssetExtensions.Contains( FNameExtension) )
303       Объявляет — FString PackageName;
304       Если (FPackageName::TryConvertFilenameToLongPackageName(FilePath.ToString(), PackageName))
306         Объявляет — FName PackageFName(*PackageName);
307         Объявляет — int32 DependencyOrderIndex = 0;
308         Вызывает RecursivelyGrabDependencies(UnsortedEntries, DepSet, DependencyOrderIndex, 0, ProcessedFiles, OriginalEntrySet, FilePath, PackageFName, FilterByClasses)
310       Иначе
313         Вызывает ProcessedFiles.Add(FilePath)
314         Вызывает UnsortedEntries.Add(FSortableDependencyEntry(NAME_UnresolvedPackageName, FilePath, FNameExtension, DepSet, 0, 0, false, TSet<FTopLevelAssetPath>()))
317     Иначе
317       Если ( ExtraAssetExtensions.Contains(FNameExtension) == false )
320         Вызывает UnsortedEntries.Add(FSortableDependencyEntry(FilePath, FNameExtension, DepSet))
321         Вызывает ProcessedFiles.Add(FilePath)
326 Цикл — for (int32 I = UnsortedEntries.Num()-1; I >= 0; --I)
328   Объявляет — const FSortableDependencyEntry& DependencyEntry = UnsortedEntries[I];
329   Если (DependencyEntry.bIsAsset)
332     Объявляет — FString StringPath = DependencyEntry.FilePath.ToString();
333     Перебор — for (const FName& ExtraAssetExtension : ExtraAssetExtensions)
335       Объявляет — FString ExtraAssetPath = FPaths::ChangeExtension(StringPath, ExtraAssetExtension.ToString());
336       Объявляет — FName ExtraAssetPathFName = FName(*ExtraAssetPath);
337       Если (OriginalEntrySet.Contains(ExtraAssetPathFName))
339         Вызывает check(!ProcessedFiles.Contains(ExtraAssetPathFName))
340         Вызывает ProcessedFiles.Add(ExtraAssetPathFName)
341         Объявляет — TSet<FTopLevelAssetPath> Classes = DependencyEntry.Classes;
342         Вызывает UnsortedEntries.Add(FSortableDependencyEntry(DependencyEntry.LongPackageName, ExtraAssetPathFName, ExtraAssetExtension, DependencyEntry.DepSet, DependencyEntry.DepHierarchy, DependencyEntry.DepOrder, DependencyEntry.bHasDependencies, MoveTemp(Classes)))
349 Вызывает check(OriginalEntrySet.Num() == ProcessedFiles.Num() && ProcessedFiles.Num() == UnsortedEntries.Num())
352 Объявляет — TArray<FName> ShouldGroupExtensions;
353 Вызывает ShouldGroupExtensions.Add(NAME_ubulk)
356 Объявляет — TMap<FName, int32> ExtensionPriority;
357 Вызывает ExtensionPriority.Add(NAME_umap, 0)
358 Вызывает ExtensionPriority.Add(NAME_uasset, 0)
359 Вызывает ExtensionPriority.Add(NAME_uexp, 1)
360 Вызывает ExtensionPriority.Add(NAME_uptnl, 1)
361 Вызывает ExtensionPriority.Add(NAME_ubulk, 1)
362 Объявляет — FSortableDependencySort DependencySortClass(ShouldGroupExtensions, FilterByClasses, ExtensionPriority);
363 Вызывает UnsortedEntries.Sort(DependencySortClass)
367 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Writing output: %ls", *ReorderFileOutPath)
368 Объявляет — FArchive* OutArc = IFileManager::Get().CreateFileWriter(*ReorderFileOutPath);
369 Если (OutArc)
372   Объявляет — uint64 NewOrderIndex = 1;
373   Перебор — for (const FSortableDependencyEntry& SortedEntry : UnsortedEntries)
375     Объявляет — const FString& FilePath = SortedEntry.FilePath.ToString();
376     Объявляет — FString OutputLine = FString::Printf(TEXT("\"%s\" %llu\n"), *FilePath, NewOrderIndex++);
377     Вызывает OutArc->Serialize(const_cast<ANSICHAR*>(StringCast<ANSICHAR>(*OutputLine).Get()), OutputLine.Len())
379   Вызывает OutArc->Close()
380   Операция — delete OutArc
382 Иначе
384   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not open specified output file.")
```

<a id="sym-1116955"></a>

## UAssetRegUtilCommandlet::MergeOrderFiles

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 388 · function

```
bool UAssetRegUtilCommandlet::MergeOrderFiles(TMap<FString,int64> & NewOrderMap,TMap<FString,int64> & PrevOrderMap)
```

AST · строки 388–411

```
390 Объявляет — int64 PrevEntryCount = PrevOrderMap.Num() + 1;
392 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Merge File Open Order intital count: %lld.", PrevEntryCount)
394 Вызывает NewOrderMap.ValueSort([](const uint64& A, const uint64& B) { return A < B; })
397 Цикл — for (TMap<FString, int64>::TConstIterator It(NewOrderMap); It; ++It)
399   Объявляет — int64* match = PrevOrderMap.Find(It->Key);
402   Если (match == nullptr)
404     Вызывает PrevOrderMap.Add(It->Key, PrevEntryCount++)
408 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Merge File Open Order final count: %lld.", PrevEntryCount)
410 Возвращает true
```

<a id="sym-1116956"></a>

## UAssetRegUtilCommandlet::MergeOrderFiles::__anona469ee3b0102

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 394 · function

```
UAssetRegUtilCommandlet::MergeOrderFiles::__anona469ee3b0102(const uint64& A, const uint64& B)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — []
394 Возвращает A < B
```

<a id="sym-1116957"></a>

## UAssetRegUtilCommandlet::GenerateOrderFile

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 413 · function

```
bool UAssetRegUtilCommandlet::GenerateOrderFile(TMap<FString,int64> & OutputOrderMap,const FString & ReorderFileOutPath)
```

AST · строки 413–438

```
415 Объявляет — int NewOrderIndex = 1;
416 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Writing output: %ls", *ReorderFileOutPath)
417 Объявляет — FArchive* OutArc = IFileManager::Get().CreateFileWriter(*ReorderFileOutPath);
418 Если (OutArc)
420   Вызывает OutputOrderMap.ValueSort([](const uint64& A, const uint64& B) { return A < B; })
422   Цикл — for (TMap<FString, int64>::TConstIterator It(OutputOrderMap); It; ++It)
424     Объявляет — FString OutputLine;
425     Записывает в OutputLine значение FString::Printf(TEXT("\"%s\" %d\n"), *It->Key, NewOrderIndex++)
426     Вызывает OutArc->Serialize(const_cast<ANSICHAR*>(StringCast<ANSICHAR>(*OutputLine).Get()), OutputLine.Len())
429   Вызывает OutArc->Close()
430   Операция — delete OutArc
431   Возвращает true
433 Иначе
435   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not open specified output file.")
436   Возвращает false
```

<a id="sym-1116958"></a>

## UAssetRegUtilCommandlet::GenerateOrderFile::__anona469ee3b0202

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 420 · function

```
UAssetRegUtilCommandlet::GenerateOrderFile::__anona469ee3b0202(const uint64& A, const uint64& B)
```

Лямбда AST · строки 420–420

```
420 Захват лямбды — []
420 Возвращает A < B
```

<a id="sym-1116959"></a>

## UAssetRegUtilCommandlet::LoadOrderFile

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 440 · function

```
bool UAssetRegUtilCommandlet::LoadOrderFile(const FString & OrderFilePath,TMap<FString,int64> & OrderMap)
```

AST · строки 440–483

```
442 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Parsing order package: %ls", *OrderFilePath)
443 Объявляет — FString Text;
444 Если (!FFileHelper::LoadFileToString(Text, *OrderFilePath))
446   Вызывает UE_LOGF(LogAssetRegUtil, Error, "Could not open file %ls", *OrderFilePath)
447   Возвращает false
450 Объявляет — TArray<FString> Lines;
451 Вызывает Text.ParseIntoArray(Lines, TEXT("\n"), true)
453 Вызывает OrderMap.Reserve(Lines.Num())
454 Цикл — for (int32 Index = 0; Index < Lines.Num(); ++Index)
456   Объявляет — int QuoteIndex;
457   Вызывает Lines[Index].ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
458   Вызывает Lines[Index].ReplaceInline(TEXT("\n"), TEXT(""), ESearchCase::CaseSensitive)
459   Если (Lines[Index].FindLastChar('"', QuoteIndex))
461     Объявляет — FString ReadNum = Lines[Index].RightChop(QuoteIndex + 1);
462     Вызывает ReadNum.TrimStartInline()
463     Вызывает ReadNum.TrimEndInline()
465     Объявляет — int64 OrderNumber = Index;
466     Если (ReadNum.IsNumeric())
468       Записывает в OrderNumber значение FCString::Atoi(*ReadNum)
470     Иначе
472       Возвращает false
475     Вызывает Lines[Index].LeftInline(QuoteIndex + 1, EAllowShrinking::No)
476     Объявляет — FString Name = Lines[Index].TrimQuotes();
478     Вызывает OrderMap.Add(Name, OrderNumber)
482 Возвращает true
```

<a id="sym-1116960"></a>

## UAssetRegUtilCommandlet::LoadOrderFiles

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 485 · function

```
bool UAssetRegUtilCommandlet::LoadOrderFiles(const FString & OrderFilePath,TSet<FName> & OrderFiles)
```

AST · строки 485–530

```
487 Вызывает UE_LOGF(LogAssetRegUtil, Display, "Parsing order file: %ls", *OrderFilePath)
488 Объявляет — FString Text;
489 Если (!FFileHelper::LoadFileToString(Text, *OrderFilePath))
491   Вызывает UE_LOGF(LogAssetRegUtil, Error, "Could not open file %ls", *OrderFilePath)
492   Возвращает false
495 Объявляет — TArray<FString> Lines;
496 Вызывает Text.ParseIntoArray(Lines, TEXT("\n"), true)
499 Вызывает OrderFiles.Reserve(Lines.Num())
500 Цикл — for (int32 EntryIndex = 0; EntryIndex < Lines.Num(); ++EntryIndex)
502   Вызывает Lines[EntryIndex].ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
503   Вызывает Lines[EntryIndex].ReplaceInline(TEXT("\n"), TEXT(""), ESearchCase::CaseSensitive)
505   Объявляет — int32 QuoteIndex;
506   Если (Lines[EntryIndex].FindLastChar('"', QuoteIndex))
508     Объявляет — FString ReadNum = Lines[EntryIndex].RightChop(QuoteIndex + 1);
509     Вызывает Lines[EntryIndex].LeftInline(QuoteIndex + 1, EAllowShrinking::No)
511     Вызывает ReadNum.TrimStartInline()
512     Если (ReadNum.IsNumeric())
514       Объявляет — const int32 ExplicitOrder = FCString::Atoi(*ReadNum);
515       Если (ExplicitOrder != EntryIndex + 1)
517         Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Unexpected order: %i vs %i", ExplicitOrder, EntryIndex + 1)
522   Записывает в Lines[EntryIndex] значение Lines[EntryIndex].TrimQuotes()
524   Объявляет — const FString EntryPath = *Lines[EntryIndex].ToLower();
525   Объявляет — const FName EntryFName = FName(*EntryPath);
526   Вызывает OrderFiles.Add(EntryFName)
529 Возвращает true
```

<a id="sym-1116961"></a>

## UAssetRegUtilCommandlet::GeneratePartiallyUpdatedOrderFile

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 532 · function

```
bool UAssetRegUtilCommandlet::GeneratePartiallyUpdatedOrderFile(const FString & OldOrderFilePath,const FString & NewOrderFilePath,const FString & OutOrderFilePath,const float PatchSizePerfBalanceFactor)
```

AST с фрагментами · строки 532–606

```
534 Объявляет — TSet<FName> OldOrderFileLineFullSet;
535 Объявляет — TSet<FName> NewOrderFileLineSet;
536 Если (!LoadOrderFiles(OldOrderFilePath, OldOrderFileLineFullSet) || !LoadOrderFiles(NewOrderFilePath, NewOrderFileLineSet))
539   Возвращает false
542 Объявляет — TSet<FName> OldOrderFileLineSet;
545 Перебор — for (const FName& OldOrderFileIter : OldOrderFileLineFullSet)
547   Если (NewOrderFileLineSet.Contains(OldOrderFileIter))
549     Вызывает OldOrderFileLineSet.Add(OldOrderFileIter)
554 Объявляет — int LastFoundIndexInOldFileLines = -1;
555 Объявляет — TArray<FName> OldOrderFileLineArray = OldOrderFileLineSet.Array();
556 Цикл — for (auto NewOrderFileIter = NewOrderFileLineSet.CreateConstIterator(); NewOrderFileIter; ++NewOrderFileIter)
558   Объявляет — int IndexInOldFileLines = OldOrderFileLineArray.IndexOfByKey(*NewOrderFileIter);
560   Если (IndexInOldFileLines != INDEX_NONE)
562     Записывает в LastFoundIndexInOldFileLines значение IndexInOldFileLines
564   Иначе
566     Вызывает OldOrderFileLineArray.Insert(*NewOrderFileIter, LastFoundIndexInOldFileLines + 1)
567     Операция — LastFoundIndexInOldFileLines++
570 Записывает в OldOrderFileLineSet значение TSet<FName>(OldOrderFileLineArray)
573 Объявляет — FArchive* OutArc = IFileManager::Get().CreateFileWriter(*OutOrderFilePath);
574 Если (OutArc)
577   Объявляет — int CurrentOrderNumber = 1;
579   Цикл — for (int i = 0; i < NewOrderFileLineSet.Num() * PatchSizePerfBalanceFactor; i++)
581     Объявляет — const FName OrderFileLine = NewOrderFileLineSet[FSetElementId::FromInteger(i)];
582     Объявляет — FString OutputLine = FString::Printf(TEXT("\"%s\" %d\r\n"), *OrderFileLine.ToString(), CurrentOrderNumber);
583     Вызывает OutArc->Serialize(const_cast<ANSICHAR*>(StringCast<ANSICHAR>(*OutputLine).Get()), OutputLine.Len())
584     Операция — CurrentOrderNumber++
586     Вызывает OldOrderFileLineSet.Remove(OrderFileLine)
589   Цикл — for (auto OldOrderFileIter = OldOrderFileLineSet.CreateIterator(); OldOrderFileIter; ++OldOrderFileIter)
591     Объявляет — const FName OrderFileLine = *OldOrderFileIter;
592     Объявляет — FString OutputLine = FString::Printf(TEXT("\"%s\" %d\r\n"), *OrderFileLine.ToString(), CurrentOrderNumber);
593     Вызывает OutArc->Serialize(const_cast<ANSICHAR*>(StringCast<ANSICHAR>(*OutputLine).Get()), OutputLine.Len())
594     Операция — CurrentOrderNumber++
597   Вызывает OutArc->Close()
598   Операция — delete OutArc
600 Иначе
602   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not open specified output file.")
605 Возвращает true
```

<a id="sym-1116962"></a>

## UAssetRegUtilCommandlet::Main

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 608 · function

```
int32 UAssetRegUtilCommandlet::Main(const FString & CmdLineParams)
```

AST · строки 608–698

```
611 Объявляет — bool bMergeFileOpenOrder = FParse::Param(*CmdLineParams, TEXT("MergeFileOpenOrder"));
612 Вызывает UE_LOGF(LogAssetRegUtil, Display, "AssetRegUtil cmdLineParams: %ls",*CmdLineParams)
614 Объявляет — FString ReorderFile;
615 Объявляет — FString ReorderOutput;
617 Если (bMergeFileOpenOrder)
619   Если (!FParse::Value(*CmdLineParams, TEXT("ReorderFile="), ReorderFile, false))
621     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not load ReorderFile: %ls", *ReorderFile)
622     Возвращает 0
625   Если (!FParse::Value(*CmdLineParams, TEXT("ReorderOutput="), ReorderOutput, false))
627     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not load ReorderOutput: %ls", *ReorderOutput)
628     Возвращает 0
631   Объявляет — FString PrevReorderFile;
632   Если (!FParse::Value(*CmdLineParams, TEXT("PrevReorderFile="), PrevReorderFile, false))
634     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not load PrevReorderFile: %ls", *PrevReorderFile)
635     Возвращает 0
639   Объявляет — TMap<FString, int64> NewOrderMap;
640   Если (!LoadOrderFile(ReorderFile, NewOrderMap))
642     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not load specified order file.")
643     Возвращает 0
647   Объявляет — TMap<FString, int64> PrevOrderMap;
648   Если (!LoadOrderFile(PrevReorderFile, PrevOrderMap))
650     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not load specified order file.")
651     Возвращает 0
654   Вызывает MergeOrderFiles(NewOrderMap, PrevOrderMap)
655   Вызывает GenerateOrderFile(PrevOrderMap, ReorderOutput)
657 Иначе
659   Если (FParse::Value(*CmdLineParams, TEXT("ReorderFile="), ReorderFile, false))
661     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
662     Записывает в AssetRegistry значение &AssetRegistryModule.Get()
664     Вызывает UE_LOGF(LogAssetRegUtil, Display, "Populating the Asset Registry.")
665     Вызывает AssetRegistry->SearchAllAssets(true)
667     Если (!FParse::Value(*CmdLineParams, TEXT("ReorderOutput="), ReorderOutput, false))
670       Записывает в ReorderOutput значение FPaths::SetExtension(FPaths::SetExtension(ReorderFile, TEXT("")) + TEXT("Reordered"), FPaths::GetExtension(ReorderFile))
673     Вызывает ReorderOrderFile(ReorderFile, ReorderOutput)
676     Объявляет — float PatchSizePerfBalanceFactor;
677     Вызывает FParse::Value(*CmdLineParams, TEXT("PatchSizePerfBalanceFactor="), PatchSizePerfBalanceFactor)
678     Записывает в PatchSizePerfBalanceFactor значение FMath::Clamp(PatchSizePerfBalanceFactor, 0.f, 1.f)
680     Объявляет — FString OldOrderFilePath;
681     Если (FParse::Value(*CmdLineParams, TEXT("OldFileOpenOrderFile="), OldOrderFilePath, false))
683       Вызывает UE_LOGF(LogAssetRegUtil, Display, "Generating partially-updated order file.")
685       Объявляет — FString OutPartialOrderFilePath;
686       Если (!FParse::Value(*CmdLineParams, TEXT("PartialFileOpenOrderOutput="), OutPartialOrderFilePath, false))
689         Записывает в OutPartialOrderFilePath значение FPaths::SetExtension(FPaths::SetExtension(ReorderFile, TEXT("")) + TEXT("PartialUpdate"), FPaths::GetExtension(ReorderFile))
692       Вызывает GeneratePartiallyUpdatedOrderFile(OldOrderFilePath, ReorderOutput, OutPartialOrderFilePath, PatchSizePerfBalanceFactor)
697 Возвращает 0
```

<a id="sym-1116963"></a>

## UAssetRegistryDumpCommandlet::UAssetRegistryDumpCommandlet

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 700 · function

```
UAssetRegistryDumpCommandlet::UAssetRegistryDumpCommandlet(const FObjectInitializer & Initializer)
```

AST · строки 700–703

```
701 Инициализирует — : Super(Initializer)
702 Пустое тело функции.
```

<a id="sym-1116964"></a>

## UAssetRegistryDumpCommandlet::Main

Source/Editor/UnrealEd/Private/Commandlets/AssetRegUtilCommandlet.cpp, строка 705 · function

```
int32 UAssetRegistryDumpCommandlet::Main(const FString & CmdLineParams)
```

AST · строки 705–784

```
707 Объявляет — const FString* InputFileNamePtr;
708 Объявляет — const FString* OutputDirectoryPtr;
709 Объявляет — TArray<FString> Tokens, Switches;
710 Объявляет — TMap<FString, FString> Params;
711 Вызывает ParseCommandLine(*CmdLineParams, Tokens, Switches, Params)
712 Записывает в InputFileNamePtr значение Params.Find(TEXT("Input"))
713 Записывает в OutputDirectoryPtr значение Params.Find(TEXT("OutDir"))
714 Если (!InputFileNamePtr || !OutputDirectoryPtr)
716   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Usage: -input <AssetRegistry.bin Filepath> -outdir <Directory to contain the dumped file(s)")
717   Возвращает 1
719 Объявляет — const FString& InputFileName = *InputFileNamePtr;
720 Объявляет — const FString& OutputDirectory = *OutputDirectoryPtr;
722 Объявляет — IFileManager& FileManager = IFileManager::Get();
723 Если (!FileManager.FileExists(*InputFileName))
725   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Could not open input file %ls", *InputFileName)
726   Возвращает 3
729 Объявляет — FArrayReader Bytes;
730 Если (!FFileHelper::LoadFileToArray(Bytes, *InputFileName))
732   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Failed to load file %ls", *InputFileName)
733   Возвращает 3
736 Объявляет — FAssetRegistryState State;
737 Если (!State.Load(Bytes))
739   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Failed to serialize file %ls as an AssetRegistry", *InputFileName)
740   Возвращает 3
743 Объявляет — FString DumpDir = FPaths::ConvertRelativePathToFull(OutputDirectory / TEXT("AssetRegistry"));
744 Если (FileManager.DirectoryExists(*DumpDir))
746   Объявляет — FString DeleteDirectory = OutputDirectory / FGuid::NewGuid().ToString();
747   Если (!FileManager.Move(*DeleteDirectory, *DumpDir))
749     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Failed to move old directory %ls to delete staging directory %ls", *DumpDir, *DeleteDirectory)
750     Возвращает 4
752   Если (!FileManager.DeleteDirectory(*DeleteDirectory, false /* RequireExists */, true /* Tree */))
754     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Failed to delete temporary delete-staging directory %ls", *DeleteDirectory)
757 Если (!FileManager.MakeDirectory(*DumpDir, true /* Tree */))
759   Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Failed to create directory %ls", *DumpDir)
760   Возвращает 4
763 Объявляет — TArray<FString> Pages;
764 Объявляет — TArray<FString> Arguments({ TEXT("ObjectPath"),TEXT("PackageName"),TEXT("Path"),TEXT("Class"),TEXT("Tag"), TEXT("DependencyDetails"), TEXT("PackageData") });
765 Ветка препроцессора — #if ASSET_REGISTRY_STATE_DUMPING_ENABLED
766   Вызывает State.Dump(Arguments, Pages, 10000 /* LinesPerPage */)
768 Объявляет — int PageIndex = 0;
769 Объявляет — TStringBuilder<256> FileName;
770 Объявляет — int32 Result = 0;
771 Перебор — for (FString& PageText : Pages)
773   Вызывает FileName.Reset()
774   Вызывает FileName.Appendf(TEXT("%s_%05d.txt"), *(DumpDir / TEXT("Page")), PageIndex++)
775   Вызывает PageText.ToLowerInline()
776   Если (!FFileHelper::SaveStringToFile(PageText, FileName.ToString()))
778     Вызывает UE_LOGF(LogAssetRegUtil, Warning, "Failed to save file %ls", *FileName)
779     Записывает в Result значение 4
783 Возвращает Result
```

<a id="sym-1116965"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 64 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetRegistryGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1116966"></a>

## LLM_DEFINE_TAG

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 68 · prototype

```
LLM_DEFINE_TAG(Cooker_GeneratedAssetRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1116967"></a>

## GetPackageNameFromDependencyPackageName

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 72 · function

```
FName GetPackageNameFromDependencyPackageName(const FName RawPackageFName)
```

AST · строки 72–104

```
74 Объявляет — FName PackageFName = RawPackageFName;
75 Если ((FPackageName::IsValidLongPackageName(RawPackageFName.ToString()) == false) && (FPackageName::IsScriptPackage(RawPackageFName.ToString()) == false))
78   Объявляет — FText OutReason;
79   Если (!FPackageName::IsValidLongPackageName(RawPackageFName.ToString(), true, &OutReason))
81     Объявляет — const FText FailMessage = FText::Format(LOCTEXT("UnableToGeneratePackageName", "Unable to generate long package name for {0}. {1}"), FText::FromString(RawPackageFName.ToString()), OutReason);
84     Вызывает UE_LOGF(LogAssetRegistryGenerator, Warning, "%ls", *(FailMessage.ToString()))
85     Возвращает NAME_None
89   Объявляет — FString LongPackageName;
90   Если (FPackageName::SearchForPackageOnDisk(RawPackageFName.ToString(), &LongPackageName) == false)
92     Возвращает NAME_None
94   Записывает в PackageFName значение FName(*LongPackageName)
98 Если (FPackageName::IsScriptPackage(PackageFName.ToString()))
101   Возвращает NAME_None
103 Возвращает PackageFName
```

<a id="sym-1116968"></a>

## HasBulkDataCookedIndexExtension

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 112 · function

```
bool HasBulkDataCookedIndexExtension(FStringView Path)
```

AST · строки 112–148

```
115 Если (!(Path.EndsWith(TEXT(".ubulk")) || Path.EndsWith(TEXT(".uptnl"))) || Path.Len() < 10)
117   Возвращает false
121 Операция — static_assert(FBulkDataCookedIndex::MAX_DIGITS == 3);
124 Объявляет — const int32 ExtensionSize = 10;
126 Если (Path.Len() < ExtensionSize)
128   Возвращает false
131 Объявляет — const int32 ExtensionStart = Path.Len() - ExtensionSize;
133 Если (Path[ExtensionStart] != TEXT('.'))
135   Возвращает false
139 Цикл — for (int32 Index = 1; Index < 4; Index++)
141   Если (Path[ExtensionStart + Index] < TEXT('0') || Path[ExtensionStart + Index] > TEXT('9'))
143     Возвращает false
147 Возвращает true
```

<a id="sym-1116969"></a>

## FDefaultPakFileRules::InitializeFromConfig

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 153 · function

```
void FDefaultPakFileRules::InitializeFromConfig(const ITargetPlatform * TargetPlatform)
```

AST · строки 153–201

```
155 Если (bInitialized)
157   Завершает вызов без значения
160 Объявляет — FConfigFile ConfigFile;
161 Если (!FConfigCacheIni::LoadLocalIniFile(ConfigFile, TEXT("PakFileRules"), true /* bIsBaseIniName */))
163   Завершает вызов без значения
167 Объявляет — FString IniPlatformName = TargetPlatform->IniPlatformName();
168 Перебор — for (const TPair<FString, FConfigSection>& Pair : AsConst(ConfigFile))
170   Объявляет — const FString& SectionName = Pair.Key;
171   Объявляет — bool bMatchesAllPlatforms = true;
172   Объявляет — bool bMatchesPlatform = false;
173   Объявляет — FString ApplyToPlatformsValue;
174   Если (ConfigFile.GetString(*SectionName, TEXT("Platforms"), ApplyToPlatformsValue))
176     Вызывает UE::String::ParseTokens(ApplyToPlatformsValue, ',', [&bMatchesAllPlatforms, &bMatchesPlatform, &IniPlatformName](FStringView Token) { bMatchesAllPlatforms = false; if (IniPlatformName == Token) { bMatchesPlatform = true; } }, UE::String::EParseTokensOptions::Trim | UE::String::EParseTokensOptions::SkipEmpty)
186   Если (!bMatchesPlatform && !bMatchesAllPlatforms)
188     Переходит к следующей итерации — continue;
191   Объявляет — FString OverridePaksValue;
192   Если (ConfigFile.GetString(*SectionName, TEXT("OverridePaks"), OverridePaksValue))
194     Вызывает UE::String::ParseTokens(OverridePaksValue, ',', [this](FStringView Token) { ReferencedPaks.Add(FString(Token)); }, UE::String::EParseTokensOptions::Trim | UE::String::EParseTokensOptions::SkipEmpty)
200 Записывает в bInitialized значение true
```

<a id="sym-1116970"></a>

## FDefaultPakFileRules::InitializeFromConfig::__anonb80c353b0102

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 178 · function

```
FDefaultPakFileRules::InitializeFromConfig::__anonb80c353b0102(FStringView Token)
```

Лямбда AST · строки 178–184

```
177 Захват лямбды — [&bMatchesAllPlatforms, &bMatchesPlatform, &IniPlatformName]
179 Записывает в bMatchesAllPlatforms значение false
180 Если (IniPlatformName == Token)
182   Записывает в bMatchesPlatform значение true
```

<a id="sym-1116971"></a>

## FDefaultPakFileRules::InitializeFromConfig::__anonb80c353b0202

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 195 · function

```
FDefaultPakFileRules::InitializeFromConfig::__anonb80c353b0202(FStringView Token)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [this]
196 Вызывает ReferencedPaks.Add(FString(Token))
```

<a id="sym-1116972"></a>

## FDefaultPakFileRules::IsChunkReferenced

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 203 · function

```
bool FDefaultPakFileRules::IsChunkReferenced(int32 PakchunkIndex)
```

AST · строки 203–210

```
205 Объявляет — TStringBuilder<64> ChunkFileName;
206 Вызывает ChunkFileName.Append(FGenericPlatformMisc::GetPakFilenamePrefix())
207 Вызывает ChunkFileName.Appendf(TEXT("%d"), PakchunkIndex)
208 Объявляет — FStringView ChunkFileNameView(ChunkFileName);
209 Возвращает ReferencedPaks.ContainsByHash(GetTypeHash(ChunkFileNameView), ChunkFileNameView)
```

<a id="sym-1116973"></a>

## FAssetRegistryGenerator::UpdateAssetManagerDatabase

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 221 · function

```
void FAssetRegistryGenerator::UpdateAssetManagerDatabase()
```

AST · строки 221–226

```
223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetRegistryGenerator::UpdateAssetManagerDatabase)
224 Вызывает LLM_SCOPE_BYTAG(Cooker_GeneratedAssetRegistry)
225 Вызывает UAssetManager::Get().UpdateManagementDatabase()
```

<a id="sym-1116974"></a>

## FAssetRegistryGenerator::FAssetRegistryGenerator

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 228 · function

```
FAssetRegistryGenerator::FAssetRegistryGenerator(const ITargetPlatform * InPlatform)
```

AST · строки 228–246

```
229 Инициализирует — : AssetRegistry(FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get()) , TargetPlatform(InPlatform) , bGenerateChunks(false) , HighestChunkId(0) , DependencyInfo(*GetMutableDefault<UChunkDependencyInfo>())
235 Вызывает LLM_SCOPE_BYTAG(Cooker_GeneratedAssetRegistry)
236 Объявляет — bool bOnlyHardReferences = false;
237 Объявляет — const UProjectPackagingSettings* const PackagingSettings = GetDefault<UProjectPackagingSettings>();
238 Если (PackagingSettings)
240   Записывает в bOnlyHardReferences значение PackagingSettings->bChunkHardReferencesOnly
243 Записывает в DependencyQuery значение bOnlyHardReferences ? UE::AssetRegistry::EDependencyQuery::Hard : UE::AssetRegistry::EDependencyQuery::NoRequirements
245 Вызывает InitializeChunkIdPakchunkIndexMapping()
```

<a id="sym-1116975"></a>

## FAssetRegistryGenerator::~FAssetRegistryGenerator

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 248 · function

```
FAssetRegistryGenerator::~FAssetRegistryGenerator()
```

AST · строки 248–250

```
249 Пустое тело функции.
```

<a id="sym-1116976"></a>

## FAssetRegistryGenerator::ShouldPlatformGenerateStreamingInstallManifest

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 252 · function

```
bool FAssetRegistryGenerator::ShouldPlatformGenerateStreamingInstallManifest(const ITargetPlatform * Platform) const
```

AST · строки 252–266

```
254 Если (Platform)
256   Объявляет — FConfigFile PlatformIniFile;
257   Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Game"), true, *Platform->IniPlatformName())
258   Объявляет — FString ConfigString;
259   Если (PlatformIniFile.GetString(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("bGenerateChunks"), ConfigString))
261     Возвращает FCString::ToBool(*ConfigString)
265 Возвращает false
```

<a id="sym-1116977"></a>

## GetMaxChunkSizeOverrideFromChunkIndex

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 268 · function

```
TMap<int64,int64> GetMaxChunkSizeOverrideFromChunkIndex(const ITargetPlatform * Platform)
```

AST · строки 268–322

```
270 Объявляет — TMap<int64, int64> MaxChunkSizeOverrideFromChunkIndex;
271 Если (Platform)
273   Объявляет — FConfigFile PlatformIniFile;
274   Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Game"), true, *Platform->IniPlatformName())
275   Объявляет — TArray<FString> ConfigStringArray;
276   Если (PlatformIniFile.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("MaxChunkSizeOverrideFromChunkIndex"), ConfigStringArray))
278     Перебор — for (const FString& ConfigString : ConfigStringArray)
280       Объявляет — FStringView ConfigStringView(ConfigString);
281       Записывает в ConfigStringView значение ConfigStringView.TrimStartAndEnd()
282       Если (ConfigStringView.IsEmpty() || ConfigStringView[0] != TEXT('(') || ConfigStringView[ConfigStringView.Len() - 1] != TEXT(')'))
284         Переходит к следующей итерации — continue;
286       Вызывает ConfigStringView.RemovePrefix(1)
287       Вызывает ConfigStringView.RemoveSuffix(1)
289       Объявляет — TArray<FStringView> ConfigStringArrayNameSize;
290       Вызывает UE::String::ParseTokens(ConfigStringView, TEXTVIEW(","), [&](FStringView Element) { ConfigStringArrayNameSize.Add(Element); })
295       Если (ConfigStringArrayNameSize.Num() != 2 || ConfigStringArrayNameSize[0].Len() == 0 || ConfigStringArrayNameSize[1].Len() == 0)
297         Переходит к следующей итерации — continue;
300       Объявляет — const TCHAR* ConfigNameStringViewEnd = ConfigStringArrayNameSize[0].GetData();
301       Объявляет — int64 PakIndex = FCString::Strtoi64(ConfigStringArrayNameSize[0].GetData(), (TCHAR**)&ConfigNameStringViewEnd, 10);
302       Если (ConfigNameStringViewEnd == ConfigStringArrayNameSize[0].GetData())
304         Переходит к следующей итерации — continue;
307       Объявляет — const TCHAR* ConfigSizeStringViewEnd = ConfigStringArrayNameSize[1].GetData();
308       Объявляет — int64 ConfigSize = FCString::Strtoi64(ConfigStringArrayNameSize[1].GetData(), (TCHAR**)&ConfigSizeStringViewEnd, 10);
310       Если (ConfigSizeStringViewEnd == ConfigStringArrayNameSize[1].GetData())
312         Переходит к следующей итерации — continue;
315       Вызывает MaxChunkSizeOverrideFromChunkIndex.Add(PakIndex, ConfigSize)
320 Возвращает MaxChunkSizeOverrideFromChunkIndex
```

<a id="sym-1116978"></a>

## GetMaxChunkSizeOverrideFromChunkIndex::__anonb80c353b0302

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 291 · function

```
GetMaxChunkSizeOverrideFromChunkIndex::__anonb80c353b0302(FStringView Element)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [&]
292 Вызывает ConfigStringArrayNameSize.Add(Element)
```

<a id="sym-1116979"></a>

## FAssetRegistryGenerator::GetMaxChunkSizePerPlatform

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 325 · function

```
int64 FAssetRegistryGenerator::GetMaxChunkSizePerPlatform(const ITargetPlatform * Platform) const
```

AST · строки 325–339

```
327 Если (Platform)
329   Объявляет — FConfigFile PlatformIniFile;
330   Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Game"), true, *Platform->IniPlatformName())
331   Объявляет — FString ConfigString;
332   Если (PlatformIniFile.GetString(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("MaxChunkSize"), ConfigString))
334     Возвращает FCString::Atoi64(*ConfigString)
338 Возвращает -1
```

<a id="sym-1116980"></a>

## FAssetRegistryGenerator::GetExistingPackageChunkAssignments

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 341 · function

```
TArray<int32> FAssetRegistryGenerator::GetExistingPackageChunkAssignments(FName PackageFName,const TSet<FName> & StartupPackages)
```

AST · строки 341–359

```
343 Объявляет — TArray<int32> ExistingChunkIDs;
344 Объявляет — int32 PackageFNameHash = GetTypeHash(PackageFName);
345 Цикл — for (uint32 ChunkIndex = 0, MaxChunk = ChunkManifests.Num(); ChunkIndex < MaxChunk; ++ChunkIndex)
347   Если (ChunkManifests[ChunkIndex] && ChunkManifests[ChunkIndex]->ContainsByHash(PackageFNameHash, PackageFName))
349     Вызывает ExistingChunkIDs.AddUnique(ChunkIndex)
353 Если (StartupPackages.Contains(PackageFName))
355   Вызывает ExistingChunkIDs.AddUnique(0)
358 Возвращает ExistingChunkIDs
```

<a id="sym-1116981"></a>

## FAssetRegistryGenerator::GetExplicitChunkIDs

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 361 · function

```
TArray<int32> FAssetRegistryGenerator::GetExplicitChunkIDs(const FName & PackageFName)
```

AST · строки 361–370

```
363 Объявляет — TArray<int32> PackageInputChunkIds;
364 Объявляет — const TArray<int32>* FoundIDs = ExplicitChunkIDs.Find(PackageFName);
365 Если (FoundIDs)
367   Записывает в PackageInputChunkIds значение *FoundIDs
369 Возвращает PackageInputChunkIds
```

<a id="sym-1116982"></a>

## ParseChunkLayerAssignment

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 372 · function

```
void ParseChunkLayerAssignment(TArray<FString> ChunkLayerAssignmentArray,TMap<int32,int32> & OutChunkLayerAssignment)
```

AST · строки 372–395

```
374 Вызывает OutChunkLayerAssignment.Empty()
376 Объявляет — const TCHAR* PropertyChunkId = TEXT("ChunkId=");
377 Объявляет — const TCHAR* PropertyLayerId = TEXT("Layer=");
378 Перебор — for (FString& Entry : ChunkLayerAssignmentArray)
381   Вызывает Entry.TrimStartAndEndInline()
382   Вызывает Entry.ReplaceInline(TEXT("("), TEXT(""))
383   Вызывает Entry.ReplaceInline(TEXT(")"), TEXT(""))
385   Объявляет — int32 ChunkId = -1;
386   Объявляет — int32 LayerId = -1;
387   Вызывает FParse::Value(*Entry, PropertyChunkId, ChunkId)
388   Вызывает FParse::Value(*Entry, PropertyLayerId, LayerId)
390   Если (ChunkId >= 0 && LayerId >= 0 && !OutChunkLayerAssignment.Contains(ChunkId))
392     Вызывает OutChunkLayerAssignment.Add(ChunkId, LayerId)
```

<a id="sym-1116983"></a>

## AssignLayerChunkDelegate

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 397 · function

```
void AssignLayerChunkDelegate(const FAssignLayerChunkMap * ChunkManifest,const FString & Platform,const int32 ChunkIndex,int32 & OutChunkLayer)
```

AST · строки 397–419

```
399 Записывает в OutChunkLayer значение 0
401 Объявляет — static TMap<FString, TUniquePtr<TMap<int32, int32>>> PlatformChunkLayerAssignments;
402 Объявляет — TUniquePtr<TMap<int32, int32>>& ChunkLayerAssignment = PlatformChunkLayerAssignments.FindOrAdd(Platform);
403 Если (!ChunkLayerAssignment)
405   Объявляет — FConfigFile PlatformIniFile;
406   Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Game"), true, *Platform)
407   Объявляет — TArray<FString> ChunkLayerAssignmentArray;
408   Вызывает PlatformIniFile.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("ChunkLayerAssignment"), ChunkLayerAssignmentArray)
410   Вызывает ChunkLayerAssignment.Reset(new TMap<int32, int32>())
411   Вызывает ParseChunkLayerAssignment(ChunkLayerAssignmentArray, *ChunkLayerAssignment)
414 Объявляет — int32* LayerId = ChunkLayerAssignment->Find(ChunkIndex);
415 Если (LayerId)
417   Записывает в OutChunkLayer значение *LayerId
```

<a id="sym-1116984"></a>

## FAssetRegistryGenerator::GenerateStreamingInstallManifest

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 421 · function

```
bool FAssetRegistryGenerator::GenerateStreamingInstallManifest(int64 InOverrideChunkSize,const TCHAR * InManifestSubDir,UE::Cook::FCookSandbox & InSandboxFile,UCookOnTheFlyServer & COTFS)
```

AST · строки 421–946

```
424 Объявляет — const FString Platform = TargetPlatform->PlatformName();
425 Объявляет — FString ChunkManifestDir = GetChunkManifestDirectory(COTFS);
426 Если (InManifestSubDir)
428   Обновляет ChunkManifestDir операцией /= с InManifestSubDir
430 Объявляет — int64 MaxChunkSize = InOverrideChunkSize > 0 ? InOverrideChunkSize : GetMaxChunkSizePerPlatform(TargetPlatform);
431 Объявляет — TMap<int64, int64> MaxChunkSizeOverrideFromIndex = GetMaxChunkSizeOverrideFromChunkIndex(TargetPlatform);
433 Если (!IFileManager::Get().MakeDirectory(*ChunkManifestDir, true /* Tree */))
435   Вызывает UE_LOGF(LogAssetRegistryGenerator, Error, "Failed to create directory: %ls", *ChunkManifestDir)
436   Возвращает false
439 Объявляет — FString PakChunkListFilename = ChunkManifestDir / TEXT("pakchunklist.txt");
440 Объявляет — FString PakChunkLayerInfoFilename = ChunkManifestDir / TEXT("pakchunklayers.txt");
442 Объявляет — TUniquePtr<FArchive> PakChunkListFile(IFileManager::Get().CreateFileWriter(*PakChunkListFilename));
444 Объявляет — TUniquePtr<FArchive> ChunkLayerFile(IFileManager::Get().CreateFileWriter(*PakChunkLayerInfoFilename));
445 Если (!PakChunkListFile || !ChunkLayerFile)
447   Вызывает UE_LOGF(LogAssetRegistryGenerator, Error, "Failed to open output pakchunklist file %ls", !PakChunkListFile ? *PakChunkListFilename : *PakChunkLayerInfoFilename)
449   Возвращает false
452 Объявляет — FConfigFile PlatformIniFile;
453 Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Game"), true, *TargetPlatform->IniPlatformName())
456 Если (!TargetPlatform->HasSecurePackageFormat())
458   Объявляет — FContentEncryptionConfig ContentEncryptionConfig;
459   Вызывает UAssetManager::Get().GetContentEncryptionConfig(ContentEncryptionConfig)
460   Объявляет — const FContentEncryptionConfig::TGroupMap& EncryptionGroups = ContentEncryptionConfig.GetPackageGroupMap();
462   Перебор — for (const FContentEncryptionConfig::TGroupMap::ElementType& GroupElement : EncryptionGroups)
464     Объявляет — const FName GroupName = GroupElement.Key;
465     Объявляет — const FContentEncryptionConfig::FGroup& EncryptionGroup = GroupElement.Value;
467     Если (EncryptionGroup.NonAssetFiles.Num() > 0)
469       Вызывает UE_LOGF(LogAssetRegistryGenerator, Log, "Updating non-asset files in manifest for group '%ls'", *GroupName.ToString())
471       Объявляет — int32 ChunkID = UAssetManager::Get().GetContentEncryptionGroupChunkID(GroupName);
472       Объявляет — int32 PakchunkIndex = GetPakchunkIndex(ChunkID);
473       Если (PakchunkIndex >= FinalChunkManifests.Num())
478         Вызывает FinalChunkManifests.AddDefaulted(PakchunkIndex - FinalChunkManifests.Num() + 1)
481       Объявляет — FChunkPackageSet* Manifest = FinalChunkManifests[PakchunkIndex].Get();
482       Если (Manifest == nullptr)
484         Записывает в Manifest значение new FChunkPackageSet()
485         Вызывает FinalChunkManifests[PakchunkIndex].Reset(Manifest)
488       Перебор — for (const FString& NonAssetFile : EncryptionGroup.NonAssetFiles)
491         Вызывает Manifest->Add(*NonAssetFile, FPaths::RootDir() / NonAssetFile)
497 Объявляет — bool bEnableGameOpenOrderSort = false;
498 Объявляет — bool bUseSecondaryOpenOrder = false;
499 Объявляет — TArray<FString> OrderFileSpecStrings;
501 Вызывает PlatformIniFile.GetBool(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("bEnableAssetRegistryGameOpenOrderSort"), bEnableGameOpenOrderSort)
502 Вызывает PlatformIniFile.GetBool(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("bPakUsesSecondaryOrder"), bUseSecondaryOpenOrder)
503 Вызывает PlatformIniFile.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("PakOrderFileSpecs"), OrderFileSpecStrings)
507 Объявляет — FPakOrderMap OrderMap;
508 Объявляет — bool bHaveGameOpenOrder = false;
509 Если (bEnableGameOpenOrderSort)
511   Объявляет — TArray<FPakOrderFileSpec> OrderFileSpecs;
512   Объявляет — const FPakOrderFileSpec* SecondaryOrderSpec = nullptr;
514   Если (OrderFileSpecStrings.Num() == 0)
516     Вызывает OrderFileSpecs.Add(FPakOrderFileSpec(TEXT("GameOpenOrder*.log")))
517     Если (bUseSecondaryOpenOrder)
519       Вызывает OrderFileSpecs.Add(FPakOrderFileSpec(TEXT("CookerOpenOrder*.log")))
520       Записывает в SecondaryOrderSpec значение &OrderFileSpecs.Last()
523   Иначе
525     Объявляет — UScriptStruct* Struct = FPakOrderFileSpec::StaticStruct();
526     Перебор — for (const FString& String : OrderFileSpecStrings)
528       Объявляет — FPakOrderFileSpec Spec;
529       Вызывает Struct->ImportText(*String, &Spec, nullptr, PPF_Delimited, nullptr, Struct->GetName())
530       Вызывает OrderFileSpecs.Add(Spec)
535   Объявляет — TArray<FString> DirsToSearch;
536   Вызывает DirsToSearch.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("Build"), TEXT("FileOpenOrder")))
537   Объявляет — FString PlatformsDir = FPaths::Combine(FPaths::ProjectDir(), TEXT("Platforms"), Platform, TEXT("Build"), TEXT("FileOpenOrder"));
538   Если (IFileManager::Get().DirectoryExists(*PlatformsDir))
540     Вызывает DirsToSearch.Add(PlatformsDir)
542   Иначе
544     Вызывает DirsToSearch.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("Build"), Platform, TEXT("FileOpenOrder")))
547   Объявляет — TArray<FPakOrderMap> OrderMaps;
548   Вызывает OrderMaps.Reserve(OrderFileSpecs.Num())
549   Объявляет — uint64 StartIndex = 0;
550   Перебор — for (const FPakOrderFileSpec& Spec : OrderFileSpecs)
554     Вызывает UE_LOGF(LogAssetRegistryGenerator, Log, "Order file spec %ls starting at index %llu", *Spec.Pattern, StartIndex)
556     Объявляет — FPakOrderMap& LocalOrderMap = OrderMaps.AddDefaulted_GetRef();
558     Объявляет — TArray<FString> FoundFiles;
559     Перебор — for (const FString& Directory : DirsToSearch)
561       Объявляет — TArray<FString> LocalFoundFiles;
562       Вызывает IFileManager::Get().FindFiles(LocalFoundFiles, *FPaths::Combine(Directory, Spec.Pattern), true, false)
564       Перебор — for (const FString& Filename : LocalFoundFiles)
566         Вызывает FoundFiles.Add(FPaths::Combine(Directory, Filename))
570     Вызывает FoundFiles.Sort()
571     Если (FoundFiles.Num() > 0)
573       Записывает в bHaveGameOpenOrder значение bHaveGameOpenOrder || (&Spec != SecondaryOrderSpec)
576     Цикл — for (int32 i=0; i < FoundFiles.Num(); ++i)
578       Объявляет — const FString& Found = FoundFiles[i];
579       Вызывает UE_LOGF(LogAssetRegistryGenerator, Display, "Found order file %ls", *Found)
580       Если (LocalOrderMap.Num() == 0)
582         Вызывает LocalOrderMap.ProcessOrderFile(*Found, &Spec == SecondaryOrderSpec, false, StartIndex)
584       Иначе
586         Вызывает LocalOrderMap.ProcessOrderFile(*Found, &Spec == SecondaryOrderSpec, true)
590     Если (LocalOrderMap.Num() > 0)
592       Вызывает check(LocalOrderMap.GetMaxIndex() >= StartIndex)
593       Записывает в StartIndex значение LocalOrderMap.GetMaxIndex() + 1
597   Объявляет — TArray<int32> SpecIndicesByPriority;
598   Цикл — for (int32 i=0; i < OrderFileSpecs.Num(); ++i)
600     Вызывает SpecIndicesByPriority.Add(i)
602   Вызывает Algo::StableSortBy(SpecIndicesByPriority, [&OrderFileSpecs](int32 i) { return OrderFileSpecs[i].Priority; }, TGreater<int32>())
604   Вызывает UE_LOGF(LogAssetRegistryGenerator, Log, "Merging order maps in priority order")
605   Перебор — for (int32 SpecIndex : SpecIndicesByPriority)
607     Объявляет — const FPakOrderFileSpec& Spec = OrderFileSpecs[SpecIndex];
608     Вызывает UE_LOGF(LogAssetRegistryGenerator, Log, "Merging order file spec %d (%ls) at priority (%d) ", SpecIndex, *Spec.Pattern, Spec.Priority)
609     Объявляет — FPakOrderMap& LocalOrderMap = OrderMaps[SpecIndex];
610     Вызывает OrderMap.MergeOrderMap(MoveTemp(LocalOrderMap))
614 Объявляет — TArray<FString> CompressedChunkWildcards;
615 Если (!TargetPlatform->IsServerOnly())
619   Вызывает PlatformIniFile.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("CompressedChunkWildcard"), CompressedChunkWildcards)
627 Объявляет — TArray<FString> AllowPerChunkCompressionWildcards;
628 Вызывает PlatformIniFile.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("AllowPerChunkCompressionWildcard"), AllowPerChunkCompressionWildcards)
630 Объявляет — const TMap<int32, FString> PakChunkIdToStringOverride = GetPakChunkIdToStringOverrideMap();
632 Объявляет — static bool bIsDLCCook = []() { FString DLCNameReturn; FParse::Value(FCommandLine::Get(), TEXT("DLCNAME="), DLCNameReturn); return !DLCNameReturn.IsEmpty(); }();
639 Объявляет — FDefaultPakFileRules DefaultPakFileRules;
640 Объявляет — TArray<int32> ReferencedChunkIds;
641 Объявляет — TArray<bool> FinalChunkIsReferenced;
642 Вызывает FinalChunkIsReferenced.SetNum(FinalChunkManifests.Num())
643 Вызывает ReferencedChunkIds.Reserve(FinalChunkManifests.Num())
645 Цикл — for (int32 PakchunkIndex = 0; PakchunkIndex < FinalChunkManifests.Num(); ++PakchunkIndex)
647   Объявляет — const FChunkPackageSet* Manifest = FinalChunkManifests[PakchunkIndex].Get();
651   Если (!Manifest)
653     Вызывает FinalChunkManifests[PakchunkIndex].Reset(new FChunkPackageSet())
654     Записывает в Manifest значение FinalChunkManifests[PakchunkIndex].Get()
657   Записывает в FinalChunkIsReferenced[PakchunkIndex] значение false
661   Если (Manifest->IsEmpty())
664     Если (bIsDLCCook)
666       Переходит к следующей итерации — continue;
669     Вызывает DefaultPakFileRules.InitializeFromConfig(TargetPlatform)
670     Если (!DefaultPakFileRules.IsChunkReferenced(PakchunkIndex))
672       Переходит к следующей итерации — continue;
676   Записывает в FinalChunkIsReferenced[PakchunkIndex] значение true
677   Вызывает ReferencedChunkIds.Add(PakchunkIndex)
681 Объявляет — FSandboxPlatformFile& SandboxPlatformFile = InSandboxFile.GetSandboxPlatformFile();
682 Если (ChunkDataGenerators.Num() > 0)
684   Объявляет — IChunkDataGenerator::FBeginGenerateContext BeginContext;
685   Записывает в BeginContext.CurrentChunkIds значение ReferencedChunkIds
686   Записывает в BeginContext.TargetPlatform значение TargetPlatform
687   Записывает в BeginContext.SandboxFile значение &SandboxPlatformFile
688   Перебор — for (const TSharedRef<IChunkDataGenerator>& ChunkDataGenerator : ChunkDataGenerators)
690     Вызывает ChunkDataGenerator->BeginGenerateChunkDataFiles(BeginContext)
694 Объявляет — bool bSucceeded = true;
695 Объявляет — TMap<FString, int64> PackageFileSizes;
697 Цикл — for (int32 PakchunkIndex = 0; PakchunkIndex < FinalChunkManifests.Num() && bSucceeded; ++PakchunkIndex)
699   Объявляет — const FChunkPackageSet* Manifest = FinalChunkManifests[PakchunkIndex].Get();
700   Вызывает check(Manifest)
702   Объявляет — int32 TargetLayer = 0;
703   Вызывает FGameDelegates::Get().GetAssignLayerChunkDelegate().ExecuteIfBound(Manifest, Platform, PakchunkIndex, TargetLayer)
705   Объявляет — FString LayerString = FString::Printf(TEXT("%d\r\n"), TargetLayer);
706   Вызывает ChunkLayerFile->Serialize(TCHAR_TO_ANSI(*LayerString), LayerString.Len())
708   Если (!FinalChunkIsReferenced[PakchunkIndex])
710     Переходит к следующей итерации — continue;
713   Объявляет — int64* MaxChunkSizeForPakIndex = MaxChunkSizeOverrideFromIndex.Find(PakchunkIndex);
714   Объявляет — int64 PakChunkMaxChunkSize = MaxChunkSizeForPakIndex ? *MaxChunkSizeForPakIndex : MaxChunkSize;
716   Если (PakChunkMaxChunkSize > 0)
718     Вызывает PackageFileSizes.Reset()
719     Вызывает PackageFileSizes.Reserve(Manifest->Num())
720     Объявляет — const TMap<FName, const FAssetPackageData*>& PackageDataMap = State.GetAssetPackageDataMap();
721     Перебор — for (const TPair<FName, FString>& ManifestEntry : *Manifest)
723       Объявляет — const FAssetPackageData* const* ExistingPackageData = PackageDataMap.Find(ManifestEntry.Key);
724       Если (ExistingPackageData)
726         Вызывает PackageFileSizes.Emplace(ManifestEntry.Value.Replace(TEXT("[Platform]"), *Platform), (*ExistingPackageData)->DiskSize)
732   Объявляет — int32 FilenameIndex = 0;
733   Объявляет — TArray<FString> ChunkFilenames;
734   Вызывает Manifest->GenerateValueArray(ChunkFilenames)
736   Объявляет — const FString PakChunkName = GetPakChunkNameForId(PakChunkIdToStringOverride, PakchunkIndex);
737   Объявляет — bool bFinishedAllFiles = false;
738   Цикл — for (int32 SubChunkIndex = 0; !bFinishedAllFiles; ++SubChunkIndex)
740     Объявляет — const FString PakChunkFilename = (SubChunkIndex > 0) ? FString(FGenericPlatformMisc::GetPakFilenamePrefix()) + FString::Printf(TEXT("%s_s%d.txt"), *PakChunkName, SubChunkIndex) : FString(FGenericPlatformMisc::GetPakFilenamePrefix()) + FString::Printf(TEXT("%s.txt"), *PakChunkName);
744     Объявляет — const FString PakListFilename = FString::Printf(TEXT("%s/%s"), *ChunkManifestDir, *PakChunkFilename);
745     Объявляет — TUniquePtr<FArchive> PakListFile(IFileManager::Get().CreateFileWriter(*PakListFilename));
747     Если (!PakListFile)
749       Вызывает UE_LOGF(LogAssetRegistryGenerator, Error, "Failed to open output paklist file %ls", *PakListFilename)
750       Записывает в bSucceeded значение false
751       Выходит из ближайшего цикла или switch — break;
754     Объявляет — FString PakChunkOptions;
755     Перебор — for (const FString& CompressedChunkWildcard : CompressedChunkWildcards)
757       Если (PakChunkFilename.MatchesWildcard(CompressedChunkWildcard))
759         Обновляет PakChunkOptions операцией += с " compressed"
760         Выходит из ближайшего цикла или switch — break;
764     Перебор — for (const FString& AllowPerChunkCompressionWildcard : AllowPerChunkCompressionWildcards)
766       Если (PakChunkFilename.MatchesWildcard(AllowPerChunkCompressionWildcard))
768         Обновляет PakChunkOptions операцией += с " AllowPerChunkCompression"
769         Выходит из ближайшего цикла или switch — break;
774     Объявляет — FGuid Guid = UAssetManager::Get().GetChunkEncryptionKeyGuid(PakchunkIndex);
775     Если (Guid.IsValid())
777       Обновляет PakChunkOptions операцией += с TEXT(" encryptionkeyguid=") + Guid.ToString()
781     Если (SubChunkIndex == 0)
784       Объявляет — FName RegistryName = UAssetManager::Get().GetUniqueAssetRegistryName(PakchunkIndex);
785       Если (RegistryName != NAME_None)
787         Объявляет — FString AssetRegistryFilename = FString::Printf(TEXT("%s%sAssetRegistry%s.bin"), *InSandboxFile.GetSandboxDirectory(), *InSandboxFile.GetGameSandboxDirectoryName(), *RegistryName.ToString());
790         Вызывает ChunkFilenames.Add(AssetRegistryFilename)
795     Если (ChunkDataGenerators.Num() > 0 && SubChunkIndex == 0)
797       Объявляет — TSet<FName> PackagesInChunk;
798       Вызывает PackagesInChunk.Reserve(Manifest->Num())
799       Перебор — for (const auto& ChunkManifestPair : *Manifest)
801         Вызывает PackagesInChunk.Add(ChunkManifestPair.Key)
804       Перебор — for (const TSharedRef<IChunkDataGenerator>& ChunkDataGenerator : ChunkDataGenerators)
806         Вызывает ChunkDataGenerator->GenerateChunkDataFiles(PakchunkIndex, PackagesInChunk, TargetPlatform, &SandboxPlatformFile, ChunkFilenames)
810     Если (SubChunkIndex == 0)
812       Если (bHaveGameOpenOrder)
814         Объявляет — FString CookedDirectory = FPaths::ConvertRelativePathToFull( FPaths::Combine(FPaths::ProjectDir(), TEXT("Saved"), TEXT("Cooked"), TEXT("[Platform]")) );
815         Объявляет — FString RelativePath = TEXT("../../../");
817         Операция — struct FFilePaths { FFilePaths(const FString& InFilename, FString&& InRelativeFilename, uint64 InFileOpenOrder) : Filename(InFilename), RelativeFilename(MoveTemp(InRelativeFilename)), FileOpenOrder(InFileOpenOrder) { } FString Filename; FString RelativeFilename; uint64 FileOpenOrder; }
826         Объявляет — TArray<FFilePaths> SortedFiles;
827         Вызывает SortedFiles.Empty(ChunkFilenames.Num())
828         Перебор — for (const FString& ChunkFilename : ChunkFilenames)
830           Объявляет — FString RelativeFilename = ChunkFilename.Replace(*CookedDirectory, *RelativePath);
831           Вызывает FPaths::RemoveDuplicateSlashes(RelativeFilename)
832           Вызывает FPaths::NormalizeFilename(RelativeFilename)
833           Если (FPaths::GetExtension(RelativeFilename).IsEmpty())
835             Записывает в RelativeFilename значение FPaths::SetExtension(RelativeFilename, TEXT("uasset"))
837           Вызывает RelativeFilename.ToLowerInline()
838           Объявляет — uint64 FileOpenOrder = OrderMap.GetFileOrder(RelativeFilename, true /* bAllowUexpUBulkFallback */);
847           Вызывает SortedFiles.Add(FFilePaths(ChunkFilename, MoveTemp(RelativeFilename), FileOpenOrder))
850         Вызывает SortedFiles.Sort([&OrderMap, &CookedDirectory, &RelativePath](const FFilePaths& A, const FFilePaths& B) { uint64 AOrder = A.FileOpenOrder; uint64 BOrder = B.FileOpenOrder; if (AOrder == MAX_uint64 && BOrder == MAX_uint64) { return A.RelativeFilename.Compare(B.RelativeFilename, ESearchCase::IgnoreCase) < 0; } else { return AOrder < BOrder; } })
865         Вызывает ChunkFilenames.Empty(SortedFiles.Num())
866         Цикл — for (int I = 0; I < SortedFiles.Num(); ++I)
868           Вызывает ChunkFilenames.Add(MoveTemp(SortedFiles[I].Filename))
871       Иначе
874         Вызывает ChunkFilenames.Sort()
878     Объявляет — int64 CurrentPakSize = 0;
879     Объявляет — int64 NextFileSize = 0;
880     Объявляет — FString NextFilename;
881     Записывает в bFinishedAllFiles значение true
882     Цикл — for (; FilenameIndex < ChunkFilenames.Num(); ++FilenameIndex)
884       Объявляет — FString Filename = ChunkFilenames[FilenameIndex];
885       Объявляет — FString PakListLine = FPaths::ConvertRelativePathToFull(Filename.Replace(TEXT("[Platform]"), *Platform));
886       Если (PakChunkMaxChunkSize > 0)
888         Объявляет — const int64* ExistingPackageFileSize = PackageFileSizes.Find(PakListLine);
889         Объявляет — const int64 PackageFileSize = ExistingPackageFileSize ? *ExistingPackageFileSize : 0;
890         Обновляет CurrentPakSize операцией += с PackageFileSize
891         Если (PakChunkMaxChunkSize < CurrentPakSize)
894           Записывает в bFinishedAllFiles значение false
895           Записывает в NextFileSize значение PackageFileSize
896           Записывает в NextFilename значение MoveTemp(PakListLine)
897           Выходит из ближайшего цикла или switch — break;
901       Вызывает FPaths::MakePathRelativeTo(PakListLine, *FPaths::RootDir())
902       Вызывает PakListLine.ReplaceInline(TEXT("/"), TEXT("\\"))
903       Обновляет PakListLine операцией += с TEXT("\r\n")
904       Вызывает PakListFile->Serialize(TCHAR_TO_ANSI(*PakListLine), PakListLine.Len())
907     Объявляет — const bool bAddedFilesToPakList = PakListFile->Tell() > 0;
908     Вызывает PakListFile->Close()
910     Если (!bFinishedAllFiles && !bAddedFilesToPakList)
912       Объявляет — const TCHAR* UnitsText = TEXT("MB");
913       Объявляет — int32 Unit = 1000*1000;
914       Если (PakChunkMaxChunkSize < Unit * 10)
916         Записывает в Unit значение 1
917         Записывает в UnitsText значение TEXT("bytes")
919       Вызывает UE_LOGFMT(LogAssetRegistryGenerator, Error, "Failed to add file {NextFilename} to paklist '{PakListFilename}'. The maximum size for a Pakfile is {MaxChunkFileSize}{UnitsText}, but the file to add is {ActualChunkFileSize}{UnitsText}.", ("NextFilename", NextFilename), ("PakListFilename", PakListFilename), ("MaxChunkFileSize", PakChunkMaxChunkSize / Unit), ("UnitsText", UnitsText), ("ActualChunkFileSize", (NextFileSize + Unit - 1) / Unit) // Round the limit down and round the value up, so that the display always shows that the value is greater than the limit )
926       Записывает в bSucceeded значение false
927       Выходит из ближайшего цикла или switch — break;
931     Объявляет — FString PakChunkListLine = FString::Printf(TEXT("%s%s\r\n"), *PakChunkFilename, *PakChunkOptions);
932     Вызывает PakChunkListFile->Serialize(TCHAR_TO_ANSI(*PakChunkListLine), PakChunkListLine.Len())
935     Если (SubChunkIndex > 0)
937       Вызывает ChunkLayerFile->Serialize(TCHAR_TO_ANSI(*LayerString), LayerString.Len())
942 Вызывает ChunkLayerFile->Close()
943 Вызывает PakChunkListFile->Close()
945 Возвращает bSucceeded
```

<a id="sym-1116985"></a>

## FAssetRegistryGenerator::GenerateStreamingInstallManifest::__anonb80c353b0402

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 602 · function

```
FAssetRegistryGenerator::GenerateStreamingInstallManifest::__anonb80c353b0402(int32 i)
```

Лямбда AST · строки 602–602

```
602 Захват лямбды — [&OrderFileSpecs]
602 Возвращает OrderFileSpecs[i].Priority
```

<a id="sym-1116986"></a>

## FAssetRegistryGenerator::GenerateStreamingInstallManifest::__anonb80c353b0502

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 633 · function

```
FAssetRegistryGenerator::GenerateStreamingInstallManifest::__anonb80c353b0502()
```

Лямбда AST · строки 633–637

```
632 Захват лямбды — []
634 Объявляет — FString DLCNameReturn;
635 Вызывает FParse::Value(FCommandLine::Get(), TEXT("DLCNAME="), DLCNameReturn)
636 Возвращает !DLCNameReturn.IsEmpty()
```

<a id="sym-1116987"></a>

## FAssetRegistryGenerator::GenerateStreamingInstallManifest::FFilePaths::FFilePaths

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 819 · function

```
FAssetRegistryGenerator::GenerateStreamingInstallManifest::FFilePaths::FFilePaths(const FString & InFilename,FString && InRelativeFilename,uint64 InFileOpenOrder)
```

AST · строки 819–820

```
819 Инициализирует — : Filename(InFilename), RelativeFilename(MoveTemp(InRelativeFilename)), FileOpenOrder(InFileOpenOrder)
820 Пустое тело функции.
```

<a id="sym-1116988"></a>

## FAssetRegistryGenerator::GenerateStreamingInstallManifest::__anonb80c353b0602

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 851 · function

```
FAssetRegistryGenerator::GenerateStreamingInstallManifest::__anonb80c353b0602(const FFilePaths& A, const FFilePaths& B)
```

Лямбда AST · строки 851–863

```
850 Захват лямбды — [&OrderMap, &CookedDirectory, &RelativePath]
852 Объявляет — uint64 AOrder = A.FileOpenOrder;
853 Объявляет — uint64 BOrder = B.FileOpenOrder;
855 Если (AOrder == MAX_uint64 && BOrder == MAX_uint64)
857   Возвращает A.RelativeFilename.Compare(B.RelativeFilename, ESearchCase::IgnoreCase) < 0
859 Иначе
861   Возвращает AOrder < BOrder
```

<a id="sym-1116989"></a>

## FAssetRegistryGenerator::CalculateChunkIdsAndAssignToManifest

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 948 · function

```
void FAssetRegistryGenerator::CalculateChunkIdsAndAssignToManifest(const FName & PackageFName,const FString & PackagePathName,const FString & SandboxFilename,const FString & LastLoadedMapName,UE::Cook::FCookSandbox & InSandboxFile,const TSet<FName> & StartupPackages)
```

AST · строки 948–1011

```
952 Объявляет — TArray<int32> TargetChunks;
953 Объявляет — TArray<int32> ExistingChunkIDs;
955 Если (!bGenerateChunks)
957   Вызывает TargetChunks.AddUnique(0)
958   Вызывает ExistingChunkIDs.AddUnique(0)
960 Иначе
962   Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
966   Объявляет — TArray<int32> EncryptedPackageChunkIDs = AssetManager.GetEncryptedChunkIDsForPackage(PackageFName).Array();
967   Если (EncryptedPackageChunkIDs.Num() != 0)
969     Вызывает TargetChunks.Append(EncryptedPackageChunkIDs)
971   Иначе
977     Объявляет — FName PackageNameThatDefinesChunks = PackageFName;
978     Объявляет — UE::AssetRegistry::EDependencyProperty DependencyPropertyOfGenerator;
979     Объявляет — FName GeneratorName = GetGeneratorPackage(PackageFName, this->State, DependencyPropertyOfGenerator);
980     Если (!GeneratorName.IsNone())
985       Если (EnumHasAnyFlags(DependencyPropertyOfGenerator, UE::AssetRegistry::EDependencyProperty::Game))
987         Записывает в PackageNameThatDefinesChunks значение GeneratorName
991     Объявляет — TArray<int32> PackageChunkIDs = GetExplicitChunkIDs(PackageNameThatDefinesChunks);
992     Записывает в ExistingChunkIDs значение GetExistingPackageChunkAssignments(PackageNameThatDefinesChunks, StartupPackages)
993     Вызывает PackageChunkIDs.Append(ExistingChunkIDs)
994     Вызывает AssetManager.GetPackageChunkIds(PackageNameThatDefinesChunks, TargetPlatform, PackageChunkIDs, TargetChunks)
999 Перебор — for (const int32 PackageChunk : TargetChunks)
1001   Вызывает AddPackageToManifest(SandboxFilename, PackageFName, PackageChunk)
1004 Перебор — for (const int32 PackageChunk : ExistingChunkIDs)
1006   Если (!TargetChunks.Contains(PackageChunk))
1008     Вызывает RemovePackageFromManifest(PackageFName, PackageChunk)
```

<a id="sym-1116990"></a>

## FAssetRegistryGenerator::CleanManifestDirectories

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1013 · function

```
bool FAssetRegistryGenerator::CleanManifestDirectories(UE::Cook::FCookSandbox & InSandboxFile,UCookOnTheFlyServer & COTFS)
```

AST · строки 1013–1036

```
1015 Вызывает LLM_SCOPE_BYTAG(Cooker_GeneratedAssetRegistry)
1016 Объявляет — FString ChunkManifestDir = GetChunkManifestDirectory(COTFS);
1017 Если (IFileManager::Get().DirectoryExists(*ChunkManifestDir))
1019   Если (!IFileManager::Get().DeleteDirectory(*ChunkManifestDir, false, true))
1021     Вызывает UE_LOGF(LogAssetRegistryGenerator, Error, "Failed to delete directory: %ls", *ChunkManifestDir)
1022     Возвращает false
1026 Объявляет — FString ChunkListDir = FPaths::Combine(*FPaths::ProjectLogDir(), TEXT("ChunkLists"));
1027 Если (IFileManager::Get().DirectoryExists(*ChunkListDir))
1029   Если (!IFileManager::Get().DeleteDirectory(*ChunkListDir, false, true))
1031     Вызывает UE_LOGF(LogAssetRegistryGenerator, Error, "Failed to delete directory: %ls", *ChunkListDir)
1032     Возвращает false
1035 Возвращает true
```

<a id="sym-1116991"></a>

## FAssetRegistryGenerator::SetPreviousAssetRegistry

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1038 · function

```
void FAssetRegistryGenerator::SetPreviousAssetRegistry(TUniquePtr<FAssetRegistryState> && InPreviousState)
```

AST · строки 1038–1043

```
1040 Вызывает LLM_SCOPE_BYTAG(Cooker_GeneratedAssetRegistry)
1041 Вызывает check(InPreviousState)
1042 Записывает в this->State значение MoveTemp(*InPreviousState)
```

<a id="sym-1116992"></a>

## FAssetRegistryGenerator::InjectEncryptionData

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1045 · function

```
void FAssetRegistryGenerator::InjectEncryptionData(FAssetRegistryState & TargetState)
```

AST · строки 1045–1120

```
1047 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1049 Объявляет — TMap<int32, FGuid> GuidCache;
1050 Объявляет — FContentEncryptionConfig EncryptionConfig;
1051 Вызывает AssetManager.GetContentEncryptionConfig(EncryptionConfig)
1053 Объявляет — auto ApplyEncryptionTag = [&GuidCache, &AssetManager, &TargetState](FAssetData* AssetData) { FString GuidString; const FAssetData::FChunkArrayView ChunkIDs = AssetData->GetChunkIDs(); if (ChunkIDs.Num() > 1) { UE_LOGF(LogAssetRegistryGenerator, Warning, "Encrypted root asset '%ls' exists in two chunks. Only secondary assets should be shared between chunks.", *AssetData->GetObjectPathString()); } else if (ChunkIDs.Num() == 1) { int32 ChunkID = ChunkIDs[0]; FGuid Guid; if (GuidCache.Contains(ChunkID)) { Guid = GuidCache[ChunkID]; } else { Guid = GuidCache.Add(ChunkID, AssetManager.GetChunkEncryptionKeyGuid(ChunkID)); } if (Guid.IsValid()) { FAssetDataTagMap TagsAndValues = AssetData->TagsAndValues.CopyMap(); TagsAndValues.Add(UAssetManager::GetEncryptionKeyAssetTagName(), Guid.ToString()); FAssetData NewAssetData = FAssetData(AssetData->PackageName, AssetData->PackagePath, AssetData->AssetName, AssetData->AssetClassPath, TagsAndValues, ChunkIDs, AssetData->PackageFlags); NewAssetData.TaggedAssetBundles = AssetData->TaggedAssetBundles; TargetState.UpdateAssetData(AssetData, MoveTemp(NewAssetData)); } } };
1087 Перебор — for (FContentEncryptionConfig::TGroupMap::ElementType EncryptedAssetSetElement : EncryptionConfig.GetPackageGroupMap())
1089   Объявляет — FName SetName = EncryptedAssetSetElement.Key;
1090   Объявляет — TSet<FName>& EncryptedRootAssets = EncryptedAssetSetElement.Value.PackageNames;
1092   Перебор — for (FName EncryptedRootPackageName : EncryptedRootAssets)
1094     Вызывает TargetState.EnumerateMutableAssetsByPackageName(EncryptedRootPackageName, [&ApplyEncryptionTag](FAssetData* AssetData) { ApplyEncryptionTag(AssetData); return true; // Keep iterating assets in the package })
1106 Вызывает TargetState.EnumerateAllMutableAssets( [&ApplyEncryptionTag](FAssetData& AssetData) { const FAssetData::FChunkArrayView ChunkIDs = AssetData.GetChunkIDs(); const bool bEncrypted = ChunkIDs.ContainsByPredicate([](const int32 ChunkID) { return ChunkID >= 1000 && ChunkID < 2000; }); const bool bHasTag = AssetData.TagsAndValues.Contains(UAssetManager::GetEncryptionKeyAssetTagName()); if (bEncrypted && !bHasTag) { ApplyEncryptionTag(&AssetData); } return true; })
```

<a id="sym-1116993"></a>

## FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0702

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1055 · function

```
FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0702(FAssetData* AssetData)
```

Лямбда AST · строки 1055–1085

```
1054 Захват лямбды — [&GuidCache, &AssetManager, &TargetState]
1056 Объявляет — FString GuidString;
1057 Объявляет — const FAssetData::FChunkArrayView ChunkIDs = AssetData->GetChunkIDs();
1058 Если (ChunkIDs.Num() > 1)
1060   Вызывает UE_LOGF(LogAssetRegistryGenerator, Warning, "Encrypted root asset '%ls' exists in two chunks. Only secondary assets should be shared between chunks.", *AssetData->GetObjectPathString())
1062 Иначе
1062   Если (ChunkIDs.Num() == 1)
1064     Объявляет — int32 ChunkID = ChunkIDs[0];
1065     Объявляет — FGuid Guid;
1067     Если (GuidCache.Contains(ChunkID))
1069       Записывает в Guid значение GuidCache[ChunkID]
1071     Иначе
1073       Записывает в Guid значение GuidCache.Add(ChunkID, AssetManager.GetChunkEncryptionKeyGuid(ChunkID))
1076     Если (Guid.IsValid())
1078       Объявляет — FAssetDataTagMap TagsAndValues = AssetData->TagsAndValues.CopyMap();
1079       Вызывает TagsAndValues.Add(UAssetManager::GetEncryptionKeyAssetTagName(), Guid.ToString())
1080       Объявляет — FAssetData NewAssetData = FAssetData(AssetData->PackageName, AssetData->PackagePath, AssetData->AssetName, AssetData->AssetClassPath, TagsAndValues, ChunkIDs, AssetData->PackageFlags);
1081       Записывает в NewAssetData.TaggedAssetBundles значение AssetData->TaggedAssetBundles
1082       Вызывает TargetState.UpdateAssetData(AssetData, MoveTemp(NewAssetData))
```

<a id="sym-1116994"></a>

## FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0802

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1096 · function

```
FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0802(FAssetData* AssetData)
```

Лямбда AST · строки 1096–1100

```
1095 Захват лямбды — [&ApplyEncryptionTag]
1097 Вызывает ApplyEncryptionTag(AssetData)
1099 Возвращает true
```

<a id="sym-1116995"></a>

## FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0902

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1108 · function

```
FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0902(FAssetData& AssetData)
```

Лямбда AST · строки 1108–1119

```
1107 Захват лямбды — [&ApplyEncryptionTag]
1109 Объявляет — const FAssetData::FChunkArrayView ChunkIDs = AssetData.GetChunkIDs();
1110 Объявляет — const bool bEncrypted = ChunkIDs.ContainsByPredicate([](const int32 ChunkID) { return ChunkID >= 1000 && ChunkID < 2000; });
1111 Объявляет — const bool bHasTag = AssetData.TagsAndValues.Contains(UAssetManager::GetEncryptionKeyAssetTagName());
1113 Если (bEncrypted && !bHasTag)
1115   Вызывает ApplyEncryptionTag(&AssetData)
1118 Возвращает true
```

<a id="sym-1116996"></a>

## FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0902::__anonb80c353b0a02

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1110 · function

```
FAssetRegistryGenerator::InjectEncryptionData::__anonb80c353b0902::__anonb80c353b0a02(const int32 ChunkID)
```

Лямбда AST · строки 1110–1110

```
1110 Захват лямбды — []
1110 Возвращает ChunkID >= 1000 && ChunkID < 2000
```

<a id="sym-1116997"></a>

## FAssetRegistryGenerator::SaveManifests

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1122 · function

```
bool FAssetRegistryGenerator::SaveManifests(UE::Cook::FCookSandbox & InSandboxFile,UCookOnTheFlyServer & COTFS,int64 InOverrideChunkSize,const TCHAR * InManifestSubDir)
```

AST · строки 1122–1167

```
1125 Вызывает LLM_SCOPE_BYTAG(Cooker_GeneratedAssetRegistry)
1126 Если (!bGenerateChunks)
1128   Возвращает true
1131 Если (!GenerateStreamingInstallManifest(InOverrideChunkSize, InManifestSubDir, InSandboxFile, COTFS))
1133   Возвращает false
1137 Объявляет — TMultiMap<FString, int32> PakchunkMap;
1138 Объявляет — TSet<int32> PakchunkIndicesInUse;
1139 Объявляет — const FString PlatformName = TargetPlatform->PlatformName();
1142 Цикл — for (int32 PakchunkIndex = 0; PakchunkIndex < FinalChunkManifests.Num(); ++PakchunkIndex)
1144   Вызывает check(FinalChunkManifests[PakchunkIndex])
1145   Если (FinalChunkManifests[PakchunkIndex]->Num())
1147     Вызывает PakchunkIndicesInUse.Add(PakchunkIndex)
1148     Перебор — for (const TPair<FName,FString>& Pair: *FinalChunkManifests[PakchunkIndex])
1150       Объявляет — FString PlatFilename = Pair.Value.Replace(TEXT("[Platform]"), *PlatformName);
1151       Вызывает PakchunkMap.Add(PlatFilename, PakchunkIndex)
1157 Вызывает PakchunkMap.KeySort(TLess<FString>())
1158 Вызывает PakchunkIndicesInUse.Sort(TLess<int32>())
1161 Если (!TargetPlatform->GenerateStreamingInstallManifest(PakchunkMap, PakchunkIndicesInUse))
1163   Возвращает false
1166 Возвращает true
```

<a id="sym-1116998"></a>

## FAssetRegistryGenerator::ContainsMap

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1169 · function

```
bool FAssetRegistryGenerator::ContainsMap(const FName & PackageName) const
```

Возвращает результат PackagesContainingMaps.Contains с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает PackagesContainingMaps.Contains(PackageName)
```

<a id="sym-1116999"></a>

## FAssetRegistryGenerator::GetAssetPackageData

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1174 · function

```
FAssetPackageData * FAssetRegistryGenerator::GetAssetPackageData(const FName & PackageName)
```

Возвращает результат State.CreateOrGetAssetPackageData с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1174–1177

```
1176 Возвращает State.CreateOrGetAssetPackageData(PackageName)
```

<a id="sym-1117000"></a>

## FAssetRegistryGenerator::GetPakChunkIdToStringOverrideMap

Source/Editor/UnrealEd/Private/Commandlets/AssetRegistryGenerator.cpp, строка 1179 · function

```
TMap<int32,FString> FAssetRegistryGenerator::GetPakChunkIdToStringOverrideMap()
```

AST · строки 1179–1209

```
1181 Объявляет — TMap<int32, FString> ChunkIdStringOverride;
1182 Вызывает UAssetManager::Get().GetPakChunkIdToStringMapping(ChunkIdStringOverride)
1183 Объявляет — constexpr FAsciiSet ValidCharacters(VALID_SAVEDDIRSUFFIX_CHARACTERS);
1185 Объявляет — TArray<int32> InvalidOverrides;
1186 Перебор — for (const TPair<int32, FString>& PakChunkToName : ChunkIdStringOverride)
1188   Объявляет — const FString& PakChunkName = PakChunkToName.Value;
1189   Перебор — for (TCHAR Char : PakChunkName.GetCharArray())
1191     Если (Char == '\0')
1193       Выходит из ближайшего цикла или switch — break;
1195     Иначе
1195       Если (!ValidCharacters.Contains(Char))
1197         Вызывает UE_LOGF(LogCook, Error, "GetPakChunkIdToStringMapping contains invalid string for chunk mapping. Character '%c' within %ls. Only the following character are allowed:\n%ls", Char, *PakChunkName, VALID_SAVEDDIRSUFFIX_CHARACTERS)
1198         Вызывает InvalidOverrides.Add(PakChunkToName.Key)
1199         Выходит из ближайшего цикла или switch — break;
1203 Перебор — for (const int32 InvalidOverride : InvalidOverrides)
1205   Вызывает ChunkIdStringOverride.Remove(InvalidOverride)
1206   Вызывает UE_LOGF(LogCook, Log, "Removing PakChunk name override for chunk - %d due to invalid character.", InvalidOverride)
1208 Возвращает ChunkIdStringOverride
```

