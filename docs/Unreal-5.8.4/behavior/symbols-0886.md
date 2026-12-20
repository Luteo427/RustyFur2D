# Записи 885001–886000

[По модулям](README.md) · [Предыдущий том](symbols-0885.md) · [Следующий том](symbols-0887.md)

<a id="sym-885001"></a>

## ULevelSnapshotsEditorSettings::SanitizeAllProjectSettingsPaths

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 59 · function

```
void ULevelSnapshotsEditorSettings::SanitizeAllProjectSettingsPaths(const bool bSkipForwardSlash)
```

AST · строки 59–72

```
61 Объявляет — FString Dummy;
62 Объявляет — const FString PackagePath = FPaths::Combine(RootLevelSnapshotSaveDir.Path, FGuid::NewGuid().ToString());
64 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackagePath, Dummy, FPackageName::GetAssetPackageExtension()))
66   Записывает в RootLevelSnapshotSaveDir.Path значение TEXT("/Game/LevelSnapshots")
69 Вызывает SanitizePathInline(RootLevelSnapshotSaveDir.Path, bSkipForwardSlash)
70 Вызывает SanitizePathInline(LevelSnapshotSaveDir, bSkipForwardSlash)
71 Вызывает SanitizePathInline(DefaultLevelSnapshotName, bSkipForwardSlash)
```

<a id="sym-885002"></a>

## UE::LevelSnapshots::Editor::GetFormatNamedArguments

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 76 · function

```
FFormatNamedArguments UE::LevelSnapshots::Editor::GetFormatNamedArguments(const FString & InWorldName)
```

AST · строки 76–96

```
78 Объявляет — FNumberFormattingOptions IntOptions;
79 Записывает в IntOptions.MinimumIntegralDigits значение 2
81 Объявляет — const FDateTime& LocalNow = FDateTime::Now();
83 Объявляет — FFormatNamedArguments FormatArguments;
84 Вызывает FormatArguments.Add("map", FText::FromString(InWorldName))
85 Вызывает FormatArguments.Add("user", FText::FromString(FPlatformProcess::UserName()))
86 Вызывает FormatArguments.Add("year", FText::FromString(FString::FromInt(LocalNow.GetYear())))
87 Вызывает FormatArguments.Add("month", FText::AsNumber(LocalNow.GetMonth(), &IntOptions))
88 Вызывает FormatArguments.Add("day", FText::AsNumber(LocalNow.GetDay(), &IntOptions))
89 Вызывает FormatArguments.Add("date", FText::Format(FText::FromString("{0}-{1}-{2}"), FormatArguments["year"], FormatArguments["month"], FormatArguments["day"]))
90 Вызывает FormatArguments.Add("time", FText::Format( FText::FromString("{0}-{1}-{2}"), FText::AsNumber(LocalNow.GetHour(), &IntOptions), FText::AsNumber(LocalNow.GetMinute(), &IntOptions), FText::AsNumber(LocalNow.GetSecond(), &IntOptions)))
95 Возвращает FormatArguments
```

<a id="sym-885003"></a>

## ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 99 · function

```
FText ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText(const FText & InTextToParse,const FString & InWorldName)
```

AST · строки 99–103

```
101 Объявляет — const FFormatNamedArguments FormatArguments = UE::LevelSnapshots::Editor::GetFormatNamedArguments(InWorldName);
102 Возвращает FText::Format(InTextToParse, FormatArguments)
```

<a id="sym-885004"></a>

## ULevelSnapshotsEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.cpp, строка 106 · function

```
void ULevelSnapshotsEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 106–112

```
108 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
110 Вызывает SanitizeAllProjectSettingsPaths(true)
111 Вызывает SaveConfig()
```

<a id="sym-885005"></a>

## ULevelSnapshotsEditorSettings::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 20 · prototype

```
ULevelSnapshotsEditorSettings * ULevelSnapshotsEditorSettings::Get()
```

[Разбор связанной реализации](symbols-0885.md#sym-884996)

<a id="sym-885006"></a>

## ULevelSnapshotsEditorSettings::ULevelSnapshotsEditorSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 21 · prototype

```
ULevelSnapshotsEditorSettings::ULevelSnapshotsEditorSettings()
```

[Разбор связанной реализации](symbols-0885.md#sym-884997)

<a id="sym-885007"></a>

## ULevelSnapshotsEditorSettings::GetLastCreationWindowSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 23 · prototype

```
FVector2D ULevelSnapshotsEditorSettings::GetLastCreationWindowSize() const
```

[Разбор связанной реализации](symbols-0885.md#sym-884998)

<a id="sym-885008"></a>

## ULevelSnapshotsEditorSettings::SetLastCreationWindowSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 25 · prototype

```
void ULevelSnapshotsEditorSettings::SetLastCreationWindowSize(const FVector2D InLastSize)
```

[Разбор связанной реализации](symbols-0885.md#sym-884999)

Комментарий исходника

```
Setting the Window Size through code will not save the size to the config. To make sure it's saved, call SaveConfig().
```

<a id="sym-885009"></a>

## ULevelSnapshotsEditorSettings::SanitizeAllProjectSettingsPaths

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 28 · prototype

```
void ULevelSnapshotsEditorSettings::SanitizeAllProjectSettingsPaths(const bool bSkipForwardSlash)
```

[Разбор связанной реализации](symbols-0886.md#sym-885001)

Комментарий исходника

```
Removes forbidden file path characters (e.g. /?:&\*"<>|%#@^. ) from project settings path strings. Optionally the forward slash can be kept so that the user can define a file structure.
```

<a id="sym-885010"></a>

## ULevelSnapshotsEditorSettings::SanitizePathInline

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 30 · prototype

```
void ULevelSnapshotsEditorSettings::SanitizePathInline(FString & InPath,const bool bSkipForwardSlash)
```

[Разбор связанной реализации](symbols-0885.md#sym-885000)

Комментарий исходника

```
Removes forbidden file path characters (e.g. /?:&\*"<>|%#@^ )
```

<a id="sym-885011"></a>

## ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 33 · prototype

```
FText ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText(const FText & InTextToParse,const FString & InWorldName)
```

[Разбор связанной реализации](symbols-0886.md#sym-885003)

<a id="sym-885012"></a>

## ULevelSnapshotsEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorSettings.h, строка 36 · prototype

```
void ULevelSnapshotsEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885004)

<a id="sym-885013"></a>

## FLevelSnapshotsEditorStyle::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 18 · function

```
void FLevelSnapshotsEditorStyle::Initialize()
```

AST · строки 18–25

```
20 Если (!StyleInstance.IsValid())
22   Записывает в StyleInstance значение Create()
23   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-885014"></a>

## FLevelSnapshotsEditorStyle::Shutdown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 27 · function

```
void FLevelSnapshotsEditorStyle::Shutdown()
```

AST · строки 27–32

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
30 Вызывает ensure(StyleInstance.IsUnique())
31 Вызывает StyleInstance.Reset()
```

<a id="sym-885015"></a>

## FLevelSnapshotsEditorStyle::GetStyleSetName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 34 · function

```
FName FLevelSnapshotsEditorStyle::GetStyleSetName()
```

AST · строки 34–38

```
36 Объявляет — static FName StyleSetName(TEXT("LevelSnapshotsEditor"));
37 Возвращает StyleSetName
```

<a id="sym-885016"></a>

## FLevelSnapshotsEditorStyle::GetColor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 40 · function

```
const FLinearColor & FLevelSnapshotsEditorStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier)
```

Возвращает результат StyleInstance->GetColor с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает StyleInstance->GetColor(PropertyName, Specifier)
```

<a id="sym-885017"></a>

## FLevelSnapshotsEditorStyle::GetBrush

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 46 · function

```
const FSlateBrush * FLevelSnapshotsEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier)
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-885018"></a>

## FLevelSnapshotsEditorStyle::Create

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 62 · function

```
TSharedRef<FSlateStyleSet> FLevelSnapshotsEditorStyle::Create()
```

AST · строки 62–116

```
64 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("LevelSnapshotsEditor");
66 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("LevelSnapshots"));
67 Вызывает check(Plugin.IsValid())
68 Если (Plugin.IsValid())
70   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
74 Вызывает Style->Set("LevelSnapshots.ToolbarButton", new IMAGE_BRUSH_SVG("Icons/Icon", Icon20x20))
75 Вызывает Style->Set("LevelSnapshots.ToolbarButton.Small", new IMAGE_BRUSH_SVG("Icons/Icon", Icon16x16))
76 Вызывает Style->Set("ClassIcon.LevelSnapshotsEditorData", new IMAGE_BRUSH_SVG("Icons/Icon", Icon16x16))
79 Вызывает Style->Set( "LevelSnapshotsEditor.Add", new IMAGE_BRUSH_SVG("Starship/MainToolbar/ToolBadgePlus", Icon20x20))
82 Вызывает Style->Set("LevelSnapshotsEditor.GroupBorder", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f))
83 Вызывает Style->Set("LevelSnapshotsEditor.BrightBorder", new FSlateColorBrush(FColor(112, 112, 112, 100)))
84 Вызывает Style->Set("LevelSnapshotsEditor.FilterSelected", new BOX_BRUSH("Common/Filter_Selected", FMargin(18.0f / 64.0f)))
87 Вызывает Style->Set("LevelSnapshotsEditor.HeaderRowBorder", new FSlateColorBrush(FColor::Black))
88 Вызывает Style->Set("LevelSnapshotsEditor.ActorGroupBorder", new BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.0f / 16.0f)))
89 Вызывает Style->Set("LevelSnapshotsEditor.DefaultBorder", new FSlateColorBrush(FColor(0, 0, 0, 0)))
90 Вызывает Style->Set("LevelSnapshotsEditor.IgnoreFilterBorder", new BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.0f / 16.0f)))
93 Объявляет — FButtonStyle RemoveFilterButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton");
94 Записывает в RemoveFilterButtonStyle.Normal значение FSlateNoResource()
95 Записывает в RemoveFilterButtonStyle.NormalPadding значение FMargin(0, 1.5f)
96 Записывает в RemoveFilterButtonStyle.PressedPadding значение FMargin(0, 1.5f)
97 Вызывает Style->Set("LevelSnapshotsEditor.RemoveFilterButton", RemoveFilterButtonStyle)
99 Объявляет — FTextBlockStyle ButtonTextStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("ContentBrowser.TopBar.Font");
100 Объявляет — FLinearColor ButtonTextColor = ButtonTextStyle.ColorAndOpacity.GetSpecifiedColor();
101 Обновляет ButtonTextColor.A операцией /= с 2
102 Записывает в ButtonTextStyle.ColorAndOpacity значение ButtonTextColor
103 Обновляет ButtonTextStyle.ShadowColorAndOpacity.A операцией /= с 2
104 Вызывает Style->Set("LevelSnapshotsEditor.Button.TextStyle", ButtonTextStyle)
106 Объявляет — FTextBlockStyle AndTextStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Graph.CompactNode.Title");
107 Объявляет — FTextBlockStyle OrTextStyle = AndTextStyle;
108 Объявляет — FSlateFontInfo AndFont = FAppStyle::Get().GetFontStyle("BoldCondensed");
108 Записывает в AndFont.Size значение 16
109 Объявляет — FSlateFontInfo OrFont = FAppStyle::Get().GetFontStyle("BoldCondensed");
109 Записывает в OrFont.Size значение 18
110 Вызывает AndTextStyle.SetFont(AndFont)
111 Вызывает OrTextStyle.SetFont(OrFont)
112 Вызывает Style->Set("LevelSnapshotsEditor.FilterRow.And", AndTextStyle)
113 Вызывает Style->Set("LevelSnapshotsEditor.FilterRow.Or", OrTextStyle)
115 Возвращает Style
```

<a id="sym-885019"></a>

## FLevelSnapshotsEditorStyle::ReloadTextures

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 123 · function

```
void FLevelSnapshotsEditorStyle::ReloadTextures()
```

AST · строки 123–126

```
125 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-885020"></a>

## FLevelSnapshotsEditorStyle::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.cpp, строка 128 · function

```
const ISlateStyle & FLevelSnapshotsEditorStyle::Get()
```

Границы Ctags · строки 128–131

```
130 Возвращает *StyleInstance
```

<a id="sym-885021"></a>

## FLevelSnapshotsEditorStyle::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 12 · prototype

```
void FLevelSnapshotsEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0886.md#sym-885013)

<a id="sym-885022"></a>

## FLevelSnapshotsEditorStyle::Shutdown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 14 · prototype

```
void FLevelSnapshotsEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0886.md#sym-885014)

<a id="sym-885023"></a>

## FLevelSnapshotsEditorStyle::ReloadTextures

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 16 · prototype

```
void FLevelSnapshotsEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0886.md#sym-885019)

<a id="sym-885024"></a>

## FLevelSnapshotsEditorStyle::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 18 · prototype

```
const ISlateStyle & FLevelSnapshotsEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0886.md#sym-885020)

<a id="sym-885025"></a>

## FLevelSnapshotsEditorStyle::GetStyleSetName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 20 · prototype

```
FName FLevelSnapshotsEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0886.md#sym-885015)

<a id="sym-885026"></a>

## FLevelSnapshotsEditorStyle::GetColor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 22 · prototype

```
const FLinearColor & FLevelSnapshotsEditorStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885016)

<a id="sym-885027"></a>

## FLevelSnapshotsEditorStyle::GetBrush

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 24 · prototype

```
const FSlateBrush * FLevelSnapshotsEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885017)

<a id="sym-885028"></a>

## FLevelSnapshotsEditorStyle::GetWidgetStyle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 27 · function

```
const WidgetStyleType & FLevelSnapshotsEditorStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 27–30

```
29 Возвращает StyleInstance->GetWidgetStyle<WidgetStyleType>(PropertyName, Specifier)
```

<a id="sym-885029"></a>

## FLevelSnapshotsEditorStyle::Create

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/LevelSnapshotsEditorStyle.h, строка 33 · prototype

```
TSharedRef<FSlateStyleSet> FLevelSnapshotsEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0886.md#sym-885018)

<a id="sym-885030"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 17 · function

```
void LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator(TFieldPath<FProperty> InFieldPath,TObjectPtr<UObject> InSnapshotObject,TObjectPtr<UObject> InWorldObject,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow)
```

AST · строки 17–93

```
24 Если (!ensure(InFieldPath->IsValidLowLevel() && IsValid(InSnapshotObject) && IsValid(InWorldObject)))
26   Завершает вызов без значения
29 Объявляет — const FProperty* Property = InFieldPath.Get();
31 Если (!ensureAlwaysMsgf(Property, TEXT("%hs: Property was not able to be retrieved from InFieldPath. Please ensure InFieldPath is valid before calling this function. InFieldPath: %s"), __FUNCTION__, *InFieldPath.ToString()))
35   Завершает вызов без значения
38 Если (CastField<FStructProperty>(Property))
41   Завершает вызов без значения
44 Объявляет — TSharedPtr<SWidget> CustomSnapshotWidget;
45 Объявляет — TSharedPtr<SWidget> CustomWorldWidget;
47 Объявляет — const void* WorldPropertyValue = GetPropertyValueFromProperty(Property, InWorldObject);
48 Объявляет — const void* SnapshotPropertyValue = GetPropertyValueFromProperty(Property, InSnapshotObject);
50 Если (InFieldPath->GetName() == "AttachParent")
52   Объявляет — auto WidgetTextEditLambda = [] (const FString& InWidgetText, const UObject* InPropertyObject) { if (const USceneComponent* AsSceneComponent = Cast<USceneComponent>(InPropertyObject)) { if (const TObjectPtr<AActor> OwningActor = AsSceneComponent->GetOwner()) { return FString::Printf(TEXT("%s.%s"), *OwningActor->GetActorLabel(), *InWidgetText); } } return LOCTEXT("LevelSnapshotsEditorResults_AttachParentInvalidText","No Attach Parent found.").ToString(); };
65   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
67     Записывает в CustomSnapshotWidget значение GenerateObjectPropertyWidget(ObjectProperty->GetObjectPropertyValue(SnapshotPropertyValue), WidgetTextEditLambda)
68     Записывает в CustomWorldWidget значение GenerateObjectPropertyWidget(ObjectProperty->GetObjectPropertyValue(WorldPropertyValue), WidgetTextEditLambda)
71 Иначе
73   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "%s: Unsupported Property found named '%ls' with FieldPath: %ls", __FUNCTION__, *InFieldPath->GetAuthoredName(), *InFieldPath.ToString())
75   Записывает в CustomSnapshotWidget значение DeterminePropertyTypeAndReturnWidget(Property, SnapshotPropertyValue, InSnapshotObject)
76   Записывает в CustomWorldWidget значение DeterminePropertyTypeAndReturnWidget(Property, WorldPropertyValue, InWorldObject)
79 Если (!CustomSnapshotWidget.IsValid() && !CustomWorldWidget.IsValid())
81   Завершает вызов без значения
85 Объявляет — const FLevelSnapshotsEditorResultsRowPtr NewProperty = MakeShared<FLevelSnapshotsEditorResultsRow>(InFieldPath->GetDisplayNameText(), FLevelSnapshotsEditorResultsRow::SingleProperty, InDirectParentRow.IsValid() ? InDirectParentRow.Pin()->GenerateChildWidgetCheckedStateBasedOnParent() : ECheckBoxState::Checked, InResultsView, InDirectParentRow);
90 Вызывает NewProperty->InitPropertyRowWithCustomWidget(InDirectParentRow, InFieldPath.Get(), CustomSnapshotWidget, CustomWorldWidget)
92 Вызывает InDirectParentRow.Pin()->AddToChildRows(NewProperty)
```

<a id="sym-885031"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator::__anon40e6a28c0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 53 · function

```
LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator::__anon40e6a28c0102(const FString& InWidgetText, const UObject* InPropertyObject)
```

Лямбда AST · строки 53–63

```
52 Захват лямбды — []
54 Если (const USceneComponent* AsSceneComponent = Cast<USceneComponent>(InPropertyObject))
56   Если (const TObjectPtr<AActor> OwningActor = AsSceneComponent->GetOwner())
58     Возвращает FString::Printf(TEXT("%s.%s"), *OwningActor->GetActorLabel(), *InWidgetText)
62 Возвращает LOCTEXT("LevelSnapshotsEditorResults_AttachParentInvalidText","No Attach Parent found.").ToString()
```

<a id="sym-885032"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::GetPropertyValueFromProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 95 · function

```
void * LevelSnapshotsEditorCustomWidgetGenerator::GetPropertyValueFromProperty(const FProperty * InProperty,const TObjectPtr<UObject> InObject)
```

AST · строки 95–139

```
97 Объявляет — void* PropertyValue = nullptr;
99 Если (InObject->IsValidLowLevel())
101   Объявляет — const TOptional<FLevelSnapshotPropertyChain> OutChain = FLevelSnapshotPropertyChain::FindPathToProperty(InProperty, InObject->GetClass(), true);
106   Если (OutChain.IsSet() && OutChain.GetValue().GetNumProperties() > 0)
108     Записывает в PropertyValue значение InObject
110     Цикл — for (int32 ChainItr = 0; ChainItr < OutChain->GetNumProperties(); ChainItr++)
112       Если (const FProperty* ChainProperty = OutChain->GetPropertyFromRoot(ChainItr))
114         Записывает в PropertyValue значение ChainProperty->ContainerPtrToValuePtr<void>(PropertyValue)
116         Переходит к следующей итерации — continue;
119       Вызывает UE_LOGF(LogLevelSnapshots, Error, "%s: Property named %ls: PropertyChain with length of %i returned but FProperty at index %i from root is null.", __FUNCTION__, *InProperty->GetName(), OutChain->GetNumProperties(), ChainItr)
121       Записывает в PropertyValue значение nullptr
124   Иначе
124     Если (InProperty->GetOwner<UClass>())
126       Записывает в PropertyValue значение InProperty->ContainerPtrToValuePtr<void>(InObject)
128     Иначе
130       Объявляет — const TObjectPtr<UObject> Owner = InProperty->GetOwner<UObject>();
131       Объявляет — const FString OwnerName = Owner ? Owner->GetName() : "None";
132       Вызывает UE_LOGF(LogLevelSnapshots, Warning, "%s: Property named %ls with owner named '%ls' does not have an owning FProperty or an owning UClass.", __FUNCTION__, *InProperty->GetName(), *OwnerName)
138 Возвращает PropertyValue
```

<a id="sym-885033"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::GenerateGenericPropertyWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 141 · function

```
TSharedPtr<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::GenerateGenericPropertyWidget(const FProperty * InProperty,const void * InPropertyValue,const TObjectPtr<UObject> InObject,const TFunction<FString (const FString &,const UObject *)> InWidgetTextEditLambda)
```

AST · строки 141–163

```
146 Если (ensure(InPropertyValue && InObject))
148   Объявляет — FString ValueText;
149   Вызывает InProperty->ExportTextItem_Direct(ValueText, InPropertyValue, 0, InObject, PPF_None)
151   Если (InWidgetTextEditLambda)
153     Записывает в ValueText значение InWidgetTextEditLambda(ValueText, InObject)
156   Возвращает SNew(STextBlock) .Text(FText::FromString(ValueText)) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) .ToolTipText(FText::FromString(ValueText))
162 Возвращает nullptr
```

<a id="sym-885034"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::GenerateObjectPropertyWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 165 · function

```
TSharedPtr<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::GenerateObjectPropertyWidget(const TObjectPtr<UObject> InObject,const TFunction<FString (const FString &,const UObject *)> InWidgetTextEditLambda)
```

AST · строки 165–181

```
168 Если (InObject)
170   Объявляет — FString WidgetText = InObject->GetName();
172   Если (InWidgetTextEditLambda)
174     Записывает в WidgetText значение InWidgetTextEditLambda(WidgetText, InObject)
177   Возвращает MakeComboBoxWithSelection(WidgetText, FText::FromString(WidgetText))
180 Возвращает nullptr
```

<a id="sym-885035"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::DeterminePropertyTypeAndReturnWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 183 · function

```
TSharedPtr<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::DeterminePropertyTypeAndReturnWidget(const FProperty * InProperty,const void * InPropertyValue,const TObjectPtr<UObject> InObject)
```

AST · строки 183–243

```
186 Если (!ensure(InPropertyValue))
188   Возвращает nullptr
192 Объявляет — const FText ToolTipText = FText::FromString(InProperty->GetClass()->GetName());
195 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
197   Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(InProperty))
199     Объявляет — const float Value = FloatProperty->GetFloatingPointPropertyValue(InPropertyValue);
200     Возвращает SNew(SNumericEntryBox<float>) .ToolTipText(ToolTipText) .Value(Value) .AllowSpin(false) .MinSliderValue(Value) .MaxSliderValue(Value)
207   Иначе
207     Если (const FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(InProperty))
209       Объявляет — const double Value = DoubleProperty->GetFloatingPointPropertyValue(InPropertyValue);
210       Возвращает SNew(SNumericEntryBox<double>) .ToolTipText(ToolTipText) .Value(Value) .AllowSpin(false) .MinSliderValue(Value) .MaxSliderValue(Value)
217     Иначе
219       Объявляет — const int64 Value = NumericProperty->GetUnsignedIntPropertyValue(InPropertyValue);
220       Возвращает SNew(SNumericEntryBox<int64>) .ToolTipText(ToolTipText) .Value(Value) .AllowSpin(false) .MinSliderValue(Value) .MaxSliderValue(Value)
228 Иначе
228   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
230     Возвращает SNew(SCheckBox) .IsChecked(BoolProperty->GetPropertyValue(InPropertyValue)) .ToolTipText(ToolTipText)
234   Иначе
234     Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty))
236       Возвращает GenerateObjectPropertyWidget(ObjectProperty->GetObjectPropertyValue(InPropertyValue))
238     Иначе
241       Возвращает GenerateGenericPropertyWidget(InProperty, InPropertyValue, InObject)
```

<a id="sym-885036"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::MakeComboBoxWithSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.cpp, строка 245 · function

```
TSharedRef<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::MakeComboBoxWithSelection(const FString & InString,const FText & InToolTipText)
```

AST · строки 245–254

```
247 Возвращает SNew(SComboBox<TSharedPtr<FString>>) [ SNew(STextBlock) .ToolTipText(InToolTipText) .Text(FText::FromString(InString)) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) ]
```

<a id="sym-885037"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.h, строка 21 · prototype

```
void LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator(TFieldPath<FProperty> InFieldPath,TObjectPtr<UObject> InSnapshotObject,TObjectPtr<UObject> InWorldObject,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow)
```

[Разбор связанной реализации](symbols-0886.md#sym-885030)

Комментарий исходника

```
When properties do not have widgets generated by the PRG we need to create widgets for them on a case-by-case basis.
```

<a id="sym-885038"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::GetPropertyValueFromProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.h, строка 28 · prototype

```
void * LevelSnapshotsEditorCustomWidgetGenerator::GetPropertyValueFromProperty(const FProperty * InProperty,const TObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0886.md#sym-885032)

<a id="sym-885039"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::GenerateGenericPropertyWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.h, строка 31 · prototype

```
TSharedPtr<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::GenerateGenericPropertyWidget(const FProperty * InProperty,const void * InPropertyValue,const TObjectPtr<UObject> InObject,const TFunction<FString (const FString &,const UObject *)> InWidgetTextEditLambda=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885033)

Комментарий исходника

```
Used for properties which are not specifically handled in another method. Returns an STextBlock widget with the value exported to text.
```

<a id="sym-885040"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::GenerateObjectPropertyWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.h, строка 35 · prototype

```
TSharedPtr<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::GenerateObjectPropertyWidget(const TObjectPtr<UObject> InObject,const TFunction<FString (const FString &,const UObject *)> InWidgetTextEditLambda=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885034)

<a id="sym-885041"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::DeterminePropertyTypeAndReturnWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.h, строка 38 · prototype

```
TSharedPtr<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::DeterminePropertyTypeAndReturnWidget(const FProperty * InProperty,const void * InPropertyValue,const TObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0886.md#sym-885035)

<a id="sym-885042"></a>

## LevelSnapshotsEditorCustomWidgetGenerator::MakeComboBoxWithSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Misc/LevelSnapshotsEditorCustomWidgetGenerator.h, строка 40 · prototype

```
TSharedRef<SWidget> LevelSnapshotsEditorCustomWidgetGenerator::MakeComboBoxWithSelection(const FString & InString,const FText & InToolTipText)
```

[Разбор связанной реализации](symbols-0886.md#sym-885036)

<a id="sym-885043"></a>

## UE::LevelSnapshots::Editor::GetWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 37 · function

```
UWorld * UE::LevelSnapshots::Editor::GetWorld(bool bIgnorePIE)
```

AST · строки 37–54

```
40 Если (GIsEditor)
42   Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
43   Если (!bIgnorePIE && PIEWorldContext)
45     Возвращает PIEWorldContext->World()
47   Возвращает GEditor->GetEditorWorldContext().World()
49 Иначе
49   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
51     Возвращает GameEngine->GetGameWorld()
53 Возвращает nullptr
```

<a id="sym-885044"></a>

## UE::LevelSnapshots::Editor::HandleFormReply

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 56 · function

```
void UE::LevelSnapshots::Editor::HandleFormReply(const FText & InDescription,const FString & SnapshotName)
```

AST · строки 56–79

```
58 Объявляет — UWorld* World = GetWorld(CVarIgnorePIEWorld.GetValueOnAnyThread());
59 Если (!ensure(World))
61   Завершает вызов без значения
64 Объявляет — ULevelSnapshotsEditorSettings* DataManagementSettings = ULevelSnapshotsEditorSettings::Get();
65 Вызывает DataManagementSettings->SanitizeAllProjectSettingsPaths(true)
67 Объявляет — const FText NewSnapshotDir = ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText( FText::FromString(FPaths::Combine(DataManagementSettings->RootLevelSnapshotSaveDir.Path, DataManagementSettings->LevelSnapshotSaveDir)), World->GetName() );
71 Объявляет — const FText NewSnapshotName = ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText( FText::FromString(SnapshotName), World->GetName() );
76 Объявляет — const FString ValidatedName = FPaths::MakeValidFileName(NewSnapshotName.ToString());
77 Объявляет — const bool bSaveAsync = CVarSaveAsync.GetValueOnAnyThread();
78 Вызывает SnapshotEditor::TakeLevelSnapshotAndSaveToDisk(World, ValidatedName, NewSnapshotDir.ToString(), InDescription.ToString(), false, bSaveAsync)
```

<a id="sym-885045"></a>

## UE::LevelSnapshots::Editor::DestroySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 81 · function

```
void UE::LevelSnapshots::Editor::DestroySnapshot(ULevelSnapshot * SnapshotAsset)
```

AST · строки 81–87

```
83 Вызывает SnapshotAsset->ClearFlags(RF_Public | RF_Standalone)
84 Вызывает SnapshotAsset->Rename(nullptr, GetTransientPackage())
85 Вызывает SnapshotAsset->MarkAsGarbage()
86 Вызывает SnapshotAsset->RemoveFromRoot()
```

<a id="sym-885046"></a>

## SnapshotEditor::TakeSnapshotWithOptionalForm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 90 · function

```
void SnapshotEditor::TakeSnapshotWithOptionalForm()
```

AST · строки 90–100

```
92 Если (ULevelSnapshotsEditorSettings::Get()->bUseCreationForm)
94   Вызывает SLevelSnapshotsEditorCreationForm::MakeAndShowCreationWindow(FCloseCreationFormDelegate::CreateStatic(UE::LevelSnapshots::Editor::HandleFormReply))
96 Иначе
98   Вызывает UE::LevelSnapshots::Editor::HandleFormReply(FText::GetEmpty(), ULevelSnapshotsEditorSettings::Get()->DefaultLevelSnapshotName)
```

<a id="sym-885047"></a>

## SnapshotEditor::TakeLevelSnapshotAndSaveToDisk

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 102 · function

```
ULevelSnapshot * SnapshotEditor::TakeLevelSnapshotAndSaveToDisk(UWorld * World,const FString & FileName,const FString & FolderPath,const FString & Description,bool bShouldCreateUniqueFileName,bool bSaveAsync)
```

AST с фрагментами · строки 102–217

```
104 Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(CreateSnapshotPackage)
106 Объявляет — FString AssetName = FileName;
107 Объявляет — FString PackageName = FPaths::Combine(FolderPath, AssetName);
108 Если (bShouldCreateUniqueFileName)
110   Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
111   Вызывает AssetTools.CreateUniqueAssetName(PackageName, TEXT(""), PackageName, AssetName)
114 Объявляет — FString PackageFileName;
115 Вызывает FPackageName::TryConvertLongPackageNameToFilename(PackageName, PackageFileName, FPackageName::GetAssetPackageExtension())
117 Объявляет — bool bProceedWithSave = FPaths::ValidatePath(PackageFileName);
118 Если (bProceedWithSave && !bShouldCreateUniqueFileName)
120   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
121   Объявляет — FAssetData ExistingAsset = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath((PackageName + "." + FileName)));
122   Если (ExistingAsset.IsValid() && ExistingAsset.AssetClassPath == ULevelSnapshot::StaticClass()->GetClassPathName())
124     Объявляет — EAppReturnType::Type ShouldReplace = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(LOCTEXT("ReplaceAssetMessage", "{0} already exists. Do you want to replace it?"), FText::FromString(FileName)) );
125     Записывает в bProceedWithSave значение (ShouldReplace == EAppReturnType::Yes)
127   Иначе
127     Если (ExistingAsset.IsValid())
129       Вызывает UE_LOGF(LogLevelSnapshots, Error, "Asset already exists and is not a snapshot. Aborting.")
130       Записывает в bProceedWithSave значение false
134 Объявляет — FText ErrorReason;
135 Если (!FPackageName::IsValidLongPackageName(PackageName, true, &ErrorReason))
137   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Invalid package name. Error: %ls", *ErrorReason.ToString())
138   Записывает в bProceedWithSave значение false
141 Если (bProceedWithSave)
144   Объявляет — FNotificationInfo Notification(NSLOCTEXT("LevelSnapshots", "NotificationFormatText_CreatingSnapshot", "Creating Level Snapshot"));
145   Записывает в Notification.Image значение FLevelSnapshotsEditorStyle::GetBrush(TEXT("LevelSnapshots.ToolbarButton"))
146   Записывает в Notification.bUseThrobber значение true
147   Записывает в Notification.bUseSuccessFailIcons значение true
148   Записывает в Notification.ExpireDuration значение 2.f
149   Записывает в Notification.bFireAndForget значение false
151   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Notification);
152   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Pending)
153   Операция — ON_SCOPE_EXIT { NotificationItem->ExpireAndFadeout(); }
158   Объявляет — UPackage* SavePackage = CreatePackage(*PackageName);
159   Объявляет — const EObjectFlags AssetFlags = RF_Public | RF_Standalone;
160   Объявляет — ULevelSnapshot* SnapshotAsset = NewObject<ULevelSnapshot>(SavePackage, *AssetName, AssetFlags, nullptr);
161   Если (!ensure(SavePackage && SnapshotAsset))
163     Возвращает nullptr
166   Вызывает SnapshotAsset->SetSnapshotName(*FileName)
167   Вызывает SnapshotAsset->SetSnapshotDescription(Description)
168   Объявляет — const bool bSuccessful = SnapshotAsset->SnapshotWorld(World);
169   Если (!bSuccessful)
172     Вызывает UE::LevelSnapshots::Editor::DestroySnapshot(SnapshotAsset)
173     Вызывает ObjectTools::DeleteObjectsUnchecked({ SavePackage })
175     Вызывает NotificationItem->SetText( NSLOCTEXT("LevelSnapshots", "NotificationFormatText_NoSnapshotTaken", "No snapshot was taken") )
178     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
179     Возвращает nullptr
182   Вызывает SnapshotAsset->MarkPackageDirty()
183   Вызывает FAssetRegistryModule::AssetCreated(SnapshotAsset)
184   Вызывает GenerateThumbnailForSnapshotAsset(SnapshotAsset)
186   Объявляет — bool bSavingSuccessful;
188   Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(SaveSnapshotPackage)
189   Объявляет — FSavePackageArgs SaveArgs;
190   Записывает в SaveArgs.TopLevelFlags значение RF_Public | RF_Standalone
191   Записывает в SaveArgs.Error значение GWarn
192   Записывает в SaveArgs.bWarnOfLongFilename значение false
193   Записывает в SaveArgs.SaveFlags значение bSaveAsync ? SAVE_Async | SAVE_NoError : SAVE_None
194   Записывает в bSavingSuccessful значение UPackage::SavePackage(SavePackage, SnapshotAsset, *PackageFileName, SaveArgs)
198   Если (bSavingSuccessful)
200     Вызывает NotificationItem->SetText( FText::Format( NSLOCTEXT("LevelSnapshots", "NotificationFormatText_CreateSnapshotSuccess", "Successfully created Level Snapshot \"{0}\""), FText::FromString(FileName)))
203     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
205   Иначе
207     Вызывает NotificationItem->SetText( FText::Format( NSLOCTEXT("LevelSnapshots", "NotificationFormatText_CreateSnapshotFailure", "Failed to create Level Snapshot \"{0}\". Check the file name."), FText::FromString(FileName)))
210     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
213   Возвращает SnapshotAsset
216 Возвращает nullptr
```

<a id="sym-885048"></a>

## SnapshotEditor::GenerateThumbnailForSnapshotAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 219 · function

```
void SnapshotEditor::GenerateThumbnailForSnapshotAsset(ULevelSnapshot * Snapshot)
```

AST · строки 219–251

```
221 Если (!ensure(Snapshot))
223   Завершает вызов без значения
226 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
227 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
228 Объявляет — TArray<FAssetData> SnapshotAssetData;
229 Вызывает AssetRegistry.GetAssetsByPackageName(FName(*Snapshot->GetPackage()->GetPathName()), SnapshotAssetData)
231 Если (GEditor && ensureMsgf(SnapshotAssetData.Num(), TEXT("Failed to find asset data for asset we just saved. Investigate!")))
234   Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
236   Если (ensure(GCurrentLevelEditingViewportClient) && ensure(Viewport))
239     Объявляет — FLevelEditorViewportClient* OldViewportClient = GCurrentLevelEditingViewportClient;
241     Записывает в GCurrentLevelEditingViewportClient значение NULL
242     Вызывает Viewport->Draw()
244     Вызывает AssetViewUtils::CaptureThumbnailFromViewport(Viewport, SnapshotAssetData)
247     Записывает в GCurrentLevelEditingViewportClient значение OldViewportClient
248     Вызывает Viewport->Draw()
```

<a id="sym-885049"></a>

## UE::LevelSnapshots::Private::__anon3b917f890102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.cpp, строка 264 · function

```
UE::LevelSnapshots::Private::__anon3b917f890102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 264–275

```
263 Захват лямбды — []
265 Если (Args.Num() == 2)
267   Объявляет — FString Description(TEXT("Snapshot taken from console command."));
269   Вызывает SnapshotEditor::TakeLevelSnapshotAndSaveToDisk(World, Args[0], Args[1], Description, true, false)
271 Иначе
273   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Incorrect number of arguments for the snapshot command.")
```

<a id="sym-885050"></a>

## SnapshotEditor::GetWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.h, строка 17 · prototype

```
UWorld * SnapshotEditor::GetWorld(bool bIgnorePIE)
```

Комментарий исходника

```
Get the world to use for taking a level snapshot.
@param bIgnorePIE  if true and we are in a PIE world, we ignore the PIE world and use the editor world context.

@return The current UWorld.
```

<a id="sym-885051"></a>

## SnapshotEditor::TakeSnapshotWithOptionalForm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.h, строка 22 · prototype

```
void SnapshotEditor::TakeSnapshotWithOptionalForm()
```

[Разбор связанной реализации](symbols-0886.md#sym-885046)

Комментарий исходника

```
Shows the window for taking snapshots, if enabled by the user settings. Otherwise just takes a snapshot.
```

<a id="sym-885052"></a>

## SnapshotEditor::TakeLevelSnapshotAndSaveToDisk

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.h, строка 32 · prototype

```
ULevelSnapshot * SnapshotEditor::TakeLevelSnapshotAndSaveToDisk(UWorld * World,const FString & FileName,const FString & FolderPath,const FString & Description,bool bShouldCreateUniqueFileName=true,bool bSaveAsync=false)
```

[Разбор связанной реализации](symbols-0886.md#sym-885047)

Комментарий исходника

```
@param World The world to take snapshot in
@param FileName Name of saved snapshot asset
@param FolderPath Where to save the asset
@param Description The value of the description field of the snapshot
@param bShouldCreateUniqueFileName Whether to use FileName as base to generate a unique file name
@param bSaveAsync Whether to save the asset async. Saving sync will block user and this can take several minutes.
```

<a id="sym-885053"></a>

## SnapshotEditor::GenerateThumbnailForSnapshotAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Util/TakeSnapshotUtil.h, строка 37 · prototype

```
void SnapshotEditor::GenerateThumbnailForSnapshotAsset(ULevelSnapshot * Snapshot)
```

[Разбор связанной реализации](symbols-0886.md#sym-885048)

Комментарий исходника

```
Captures a screenshot from the editor camera and assigns it to the snapshot.
```

<a id="sym-885054"></a>

## SCustomSplitter::IsResizing

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 38 · function

```
bool SCustomSplitter::IsResizing() const
```

AST · строки 38–41

```
40 Возвращает bIsResizing
```

<a id="sym-885055"></a>

## SLevelSnapshotsEditorFilterRowGroup::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 47 · function

```
SLevelSnapshotsEditorFilterRowGroup::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorFilterRowGroup)
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-885056"></a>

## SLevelSnapshotsEditorFilterRowGroup::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 49 · function

```
SLevelSnapshotsEditorFilterRowGroup::SLATE_END_ARGS()
```

Границы Ctags · строки 49–74

```
53 Объявляет — ULevelSnapshotsEditorData* EditorData = InOwnerPanel->GetEditorData();
54 Объявляет — const bool bIsFirstAndRow = EditorData->GetUserDefinedFilters()->GetChildren().Find(InManagedFilter) == 0;
55 Объявляет — const bool bShouldShowOrTextInFrontOfRow = !bIsFirstAndRow;
57 Объявляет — const TWeakPtr<SLevelSnapshotsEditorFilters> WeakOwner = InOwnerPanel;
58 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 2.0f)) [ SNew(SLevelSnapshotsEditorFilterRow, EditorData, InManagedFilter, bShouldShowOrTextInFrontOfRow) .OnClickRemoveRow_Lambda([WeakOwner, InManagedFilter](auto) { if (ensure(WeakOwner.IsValid())) { WeakOwner.Pin()->RemoveFilter(InManagedFilter); } }) ] ]
```

<a id="sym-885057"></a>

## SLevelSnapshotsEditorFilterRowGroup::SLATE_END_ARGS::__anon78dcb8690202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 66 · function

```
SLevelSnapshotsEditorFilterRowGroup::SLATE_END_ARGS::__anon78dcb8690202(auto)
```

Лямбда AST · строки 66–71

```
65 Захват лямбды — [WeakOwner, InManagedFilter]
67 Если (ensure(WeakOwner.IsValid()))
69   Вызывает WeakOwner.Pin()->RemoveFilter(InManagedFilter)
```

<a id="sym-885058"></a>

## SLevelSnapshotsEditorFilters::~SLevelSnapshotsEditorFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 77 · function

```
SLevelSnapshotsEditorFilters::~SLevelSnapshotsEditorFilters()
```

AST · строки 77–85

```
79 Если (ULevelSnapshotsEditorData* Data = GetEditorData())
81   Вызывает Data->OnUserDefinedFiltersChanged.Remove(OnUserDefinedFiltersChangedHandle)
82   Вызывает Data->OnEditedFilterChanged.Remove(OnEditedFilterChangedHandle)
83   Вызывает Data->GetUserDefinedFilters()->OnFilterModified.Remove(OnFilterModifiedHandle)
```

<a id="sym-885059"></a>

## SLevelSnapshotsEditorFilters::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 87 · function

```
void SLevelSnapshotsEditorFilters::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * EditorData)
```

AST · строки 87–237

```
90 Записывает в EditorDataPtr значение EditorData
93 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
94 Объявляет — FDetailsViewArgs DetailsViewArgs;
95 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
96 Записывает в DetailsViewArgs.bLockable значение false
97 Записывает в DetailsViewArgs.bAllowSearch значение true
98 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
99 Записывает в DetailsViewArgs.bHideSelectionTip значение true
100 Записывает в DetailsViewArgs.NotifyHook значение nullptr
101 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение false
102 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
103 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
105 Записывает в FilterDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
106 Вызывает FilterDetailsView->RegisterInstancedCustomPropertyLayout(UNegatableFilter::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FNegatableFilterDetailsCustomization>(); }) )
111 Объявляет — TSharedPtr<SScrollBar> ScrollBar;
112 Объявляет — const TArray<UConjunctionFilter*>* AndFilters = &GetEditorData()->GetUserDefinedFilters()->GetChildren();
113 Операция — ChildSlot [ SAssignNew(DetailsSplitter, SCustomSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .Orientation(Orient_Vertical) // Filter config + SSplitter::Slot() [ SNew(SVerticalBox) // Refresh results & Save and load buttons + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 5.f) [ SNew(SHorizontalBox) // Refresh button + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 2.f, 0.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("UpdateResults", "Refresh Results")) .IsEnabled_Lambda([this]() { return EditorDataPtr->IsFilterDirty() && EditorDataPtr->GetActiveSnapshot(); }) .ToolTipText_Lambda([this]() { return EditorDataPtr->IsFilterDirty() && EditorDataPtr->GetActiveSnapshot() ? FText(LOCTEXT("RefreshResultsTooltip_DirtyState", "Filter changes have been detected, please refresh filters.")) : FText(LOCTEXT("RefreshResultsTooltip_CleanState", "Results are up to date, no refresh required.")); }) .OnClicked(this, &SLevelSnapshotsEditorFilters::OnClickUpdateResultsView) ] // Save and load +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SSaveAndLoadFilters, GetEditorData()) ] ] // Favorite filters + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 0.f) .HAlign(HAlign_Fill) [ SAssignNew(FavoriteList, SFavoriteFilterList, EditorData->GetFavoriteFilters(), GetEditorData()) ] // Rows +SVerticalBox::Slot() .Padding(FMargin(5.f, 10.f, 5.f, 0.f)) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SNew(SVerticalBox) // Rows + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterRowsList, SVerticalBox) ] // Add button + SVerticalBox::Slot() .Padding(0.f, 10.f) .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("AddFilterGroup", "Filter Group")) .OnClicked(this, &SLevelSnapshotsEditorFilters::AddFilterClick) .HAlign(HAlign_Center) ] ] ] ] // Filter details panel + SSplitter::Slot() [ SNew(SScrollBox) .Orientation(Orient_Vertical) +SScrollBox::Slot() [ FilterDetailsView.ToSharedRef() ] ] ]
218 Записывает в OnUserDefinedFiltersChangedHandle значение GetEditorData()->OnUserDefinedFiltersChanged.AddLambda([this](ULevelSnapshotsFilterPreset* NewFilter, ULevelSnapshotsFilterPreset* OldFilter) { if (IsValid(OldFilter) && OnFilterModifiedHandle.IsValid()) { OldFilter->OnFilterModified.Remove(OnFilterModifiedHandle); } OnFilterModifiedHandle = NewFilter->OnFilterModified.AddRaw(this, &SLevelSnapshotsEditorFilters::OnFilterModified); GetEditorData()->SetEditedFilter(nullptr); RefreshGroups(); })
230 Записывает в OnEditedFilterChangedHandle значение GetEditorData()->OnEditedFilterChanged.AddLambda([this](const TOptional<UNegatableFilter*>& ActiveFilter) { FilterDetailsView->SetObject(ActiveFilter.IsSet() ? ActiveFilter.GetValue() : nullptr); })
234 Записывает в OnFilterModifiedHandle значение GetEditorData()->GetUserDefinedFilters()->OnFilterModified.AddRaw(this, &SLevelSnapshotsEditorFilters::OnFilterModified)
236 Вызывает RefreshGroups()
```

<a id="sym-885060"></a>

## SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 107 · function

```
SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690302()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает MakeShared<FNegatableFilterDetailsCustomization>()
```

<a id="sym-885061"></a>

## SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 141 · function

```
SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690402()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [this]
142 Возвращает EditorDataPtr->IsFilterDirty() && EditorDataPtr->GetActiveSnapshot()
```

<a id="sym-885062"></a>

## SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 145 · function

```
SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690502()
```

Лямбда AST · строки 145–149

```
144 Захват лямбды — [this]
146 Возвращает EditorDataPtr->IsFilterDirty() && EditorDataPtr->GetActiveSnapshot() ? FText(LOCTEXT("RefreshResultsTooltip_DirtyState", "Filter changes have been detected, please refresh filters.")) : FText(LOCTEXT("RefreshResultsTooltip_CleanState", "Results are up to date, no refresh required."))
```

<a id="sym-885063"></a>

## SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 219 · function

```
SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690602(ULevelSnapshotsFilterPreset* NewFilter, ULevelSnapshotsFilterPreset* OldFilter)
```

Лямбда AST · строки 219–228

```
218 Захват лямбды — [this]
220 Если (IsValid(OldFilter) && OnFilterModifiedHandle.IsValid())
222   Вызывает OldFilter->OnFilterModified.Remove(OnFilterModifiedHandle)
224 Записывает в OnFilterModifiedHandle значение NewFilter->OnFilterModified.AddRaw(this, &SLevelSnapshotsEditorFilters::OnFilterModified)
226 Вызывает GetEditorData()->SetEditedFilter(nullptr)
227 Вызывает RefreshGroups()
```

<a id="sym-885064"></a>

## SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 231 · function

```
SLevelSnapshotsEditorFilters::Construct::__anon78dcb8690702(const TOptional<UNegatableFilter*>& ActiveFilter)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [this]
232 Вызывает FilterDetailsView->SetObject(ActiveFilter.IsSet() ? ActiveFilter.GetValue() : nullptr)
```

<a id="sym-885065"></a>

## SLevelSnapshotsEditorFilters::GetEditorData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 239 · function

```
ULevelSnapshotsEditorData * SLevelSnapshotsEditorFilters::GetEditorData() const
```

AST · строки 239–242

```
241 Возвращает EditorDataPtr.IsValid() ? EditorDataPtr.Get() : nullptr
```

<a id="sym-885066"></a>

## SLevelSnapshotsEditorFilters::GetFilterDetailsView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 244 · function

```
const TSharedPtr<IDetailsView> & SLevelSnapshotsEditorFilters::GetFilterDetailsView() const
```

Границы Ctags · строки 244–247

```
246 Возвращает FilterDetailsView
```

<a id="sym-885067"></a>

## SLevelSnapshotsEditorFilters::IsResizingDetailsView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 249 · function

```
bool SLevelSnapshotsEditorFilters::IsResizingDetailsView() const
```

Возвращает результат DetailsSplitter->IsResizing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает DetailsSplitter->IsResizing()
```

<a id="sym-885068"></a>

## SLevelSnapshotsEditorFilters::RemoveFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 254 · function

```
void SLevelSnapshotsEditorFilters::RemoveFilter(UConjunctionFilter * FilterToRemove)
```

AST · строки 254–258

```
256 Объявляет — ULevelSnapshotsFilterPreset* UserDefinedFilters = GetEditorData()->GetUserDefinedFilters();
257 Вызывает UserDefinedFilters->RemoveConjunction(FilterToRemove)
```

<a id="sym-885069"></a>

## SLevelSnapshotsEditorFilters::OnFilterModified

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 260 · function

```
void SLevelSnapshotsEditorFilters::OnFilterModified(EFilterChangeType FilterChangeType)
```

AST · строки 260–266

```
262 Если (FilterChangeType != EFilterChangeType::FilterPropertyModified)
264   Вызывает RefreshGroups()
```

<a id="sym-885070"></a>

## SLevelSnapshotsEditorFilters::OnClickUpdateResultsView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 268 · function

```
FReply SLevelSnapshotsEditorFilters::OnClickUpdateResultsView()
```

AST · строки 268–288

```
270 Объявляет — ULevelSnapshotsEditorData* EditorData = GetEditorData();
271 Если (!ensure(EditorData))
273   Возвращает FReply::Handled()
276 Если (EditorData->GetActiveSnapshot())
278   Вызывает EditorData->OnRefreshResults.Broadcast()
280 Иначе
282   Объявляет — FNotificationInfo Info(LOCTEXT("SelectSnapshotFirst", "Select a snapshot first."));
283   Записывает в Info.ExpireDuration значение ErrorMessageDisplayTimeInSeconds
284   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
287 Возвращает FReply::Handled()
```

<a id="sym-885071"></a>

## SLevelSnapshotsEditorFilters::RefreshGroups

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 290 · function

```
void SLevelSnapshotsEditorFilters::RefreshGroups()
```

AST · строки 290–307

```
292 Если (!ensure(FilterRowsList.IsValid()))
294   Завершает вызов без значения
297 Вызывает FilterRowsList->ClearChildren()
298 Объявляет — const TArray<UConjunctionFilter*>& AllAndRows = GetEditorData()->GetUserDefinedFilters()->GetChildren();
299 Перебор — for (UConjunctionFilter* Row : AllAndRows)
301   Операция — FilterRowsList->AddSlot() .AutoHeight() [ SNew(SLevelSnapshotsEditorFilterRowGroup, SharedThis<SLevelSnapshotsEditorFilters>(this), Row) ]
```

<a id="sym-885072"></a>

## SLevelSnapshotsEditorFilters::AddFilterClick

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.cpp, строка 309 · function

```
FReply SLevelSnapshotsEditorFilters::AddFilterClick()
```

AST · строки 309–318

```
311 Если (ULevelSnapshotsEditorData* EditorData = GetEditorData())
314   Вызывает EditorData->GetUserDefinedFilters()->CreateChild()
317 Возвращает FReply::Handled()
```

<a id="sym-885073"></a>

## SLevelSnapshotsEditorFilters::~SLevelSnapshotsEditorFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 27 · prototype

```
SLevelSnapshotsEditorFilters::~SLevelSnapshotsEditorFilters()
```

[Разбор связанной реализации](symbols-0886.md#sym-885058)

<a id="sym-885074"></a>

## SLevelSnapshotsEditorFilters::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 29 · function

```
SLevelSnapshotsEditorFilters::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorFilters)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-885075"></a>

## SLevelSnapshotsEditorFilters::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 31 · prototype

```
SLevelSnapshotsEditorFilters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885076"></a>

## SLevelSnapshotsEditorFilters::GetEditorData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 35 · prototype

```
ULevelSnapshotsEditorData * SLevelSnapshotsEditorFilters::GetEditorData() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885065)

<a id="sym-885077"></a>

## SLevelSnapshotsEditorFilters::GetFilterDetailsView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 36 · prototype

```
const TSharedPtr<IDetailsView> & SLevelSnapshotsEditorFilters::GetFilterDetailsView() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885066)

<a id="sym-885078"></a>

## SLevelSnapshotsEditorFilters::IsResizingDetailsView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 37 · prototype

```
bool SLevelSnapshotsEditorFilters::IsResizingDetailsView() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885067)

<a id="sym-885079"></a>

## SLevelSnapshotsEditorFilters::RemoveFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 39 · prototype

```
void SLevelSnapshotsEditorFilters::RemoveFilter(UConjunctionFilter * FilterToRemove)
```

[Разбор связанной реализации](symbols-0886.md#sym-885068)

<a id="sym-885080"></a>

## SLevelSnapshotsEditorFilters::OnFilterModified

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 43 · prototype

```
void SLevelSnapshotsEditorFilters::OnFilterModified(EFilterChangeType FilterChangeType)
```

[Разбор связанной реализации](symbols-0886.md#sym-885069)

<a id="sym-885081"></a>

## SLevelSnapshotsEditorFilters::OnClickUpdateResultsView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 44 · prototype

```
FReply SLevelSnapshotsEditorFilters::OnClickUpdateResultsView()
```

[Разбор связанной реализации](symbols-0886.md#sym-885070)

<a id="sym-885082"></a>

## SLevelSnapshotsEditorFilters::RefreshGroups

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 47 · prototype

```
void SLevelSnapshotsEditorFilters::RefreshGroups()
```

[Разбор связанной реализации](symbols-0886.md#sym-885071)

Комментарий исходника

```
Generate the groups using the preset's layout data.
```

<a id="sym-885083"></a>

## SLevelSnapshotsEditorFilters::AddFilterClick

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Filter/SLevelSnapshotsEditorFilters.h, строка 49 · prototype

```
FReply SLevelSnapshotsEditorFilters::AddFilterClick()
```

[Разбор связанной реализации](symbols-0886.md#sym-885072)

<a id="sym-885084"></a>

## SLevelSnapshotsEditorContextPicker::~SLevelSnapshotsEditorContextPicker

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 20 · function

```
SLevelSnapshotsEditorContextPicker::~SLevelSnapshotsEditorContextPicker()
```

AST · строки 20–24

```
22 Вызывает FEditorDelegates::OnMapOpened.Remove(OnMapOpenedDelegateHandle)
23 Вызывает OnSelectWorldContextEvent.Unbind()
```

<a id="sym-885085"></a>

## SLevelSnapshotsEditorContextPicker::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 26 · function

```
void SLevelSnapshotsEditorContextPicker::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 26–77

```
28 Вызывает check(InEditorData)
29 Записывает в SelectedWorldPath значение InArgs._SelectedWorldPath.Get()
30 Записывает в OnSelectWorldContextEvent значение InArgs._OnSelectWorldContext
31 Записывает в DataPtr значение InEditorData
33 Записывает в OnMapOpenedDelegateHandle значение FEditorDelegates::OnMapOpened.AddLambda([this](const FString& FileName, bool bAsTemplate) { SetSelectedWorld( DataPtr->GetEditorWorld() ); if (PickerButtonTextBlock.IsValid()) { PickerButtonTextBlock.Get()->SetText(GetWorldPickerMenuButtonText( SelectedWorldPath, FName(SelectedWorldPath.GetAssetName())) ); } })
47 Операция — ChildSlot .Padding(0.0f) [ SNew(SComboButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .OnGetMenuContent(this, &SLevelSnapshotsEditorContextPicker::BuildWorldPickerMenu) .ToolTipText(LOCTEXT("WorldPickerButtonTooltip", "The world context whose Level Snapshots you want to view")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("SceneOutliner.World")) ] + SHorizontalBox::Slot() .Padding(3.f, 0.f) [ SAssignNew(PickerButtonTextBlock, STextBlock) .Text(GetCurrentContextText()) ] ] ]
76 Вызывает RegisterWorldPickerWithEditorDataClass()
```

<a id="sym-885086"></a>

## SLevelSnapshotsEditorContextPicker::Construct::__anon4194f8dd0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 34 · function

```
SLevelSnapshotsEditorContextPicker::Construct::__anon4194f8dd0102(const FString& FileName, bool bAsTemplate)
```

Лямбда AST · строки 34–45

```
33 Захват лямбды — [this]
35 Вызывает SetSelectedWorld( DataPtr->GetEditorWorld() )
39 Если (PickerButtonTextBlock.IsValid())
41   Вызывает PickerButtonTextBlock.Get()->SetText(GetWorldPickerMenuButtonText( SelectedWorldPath, FName(SelectedWorldPath.GetAssetName())) )
```

<a id="sym-885087"></a>

## SLevelSnapshotsEditorContextPicker::GetSelectedWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 79 · function

```
UWorld * SLevelSnapshotsEditorContextPicker::GetSelectedWorld() const
```

AST · строки 79–84

```
81 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
83 Возвращает Cast<UWorld>(AssetRegistryModule.Get().GetAssetByObjectPath(SelectedWorldPath.GetWithoutSubPath()).GetAsset())
```

<a id="sym-885088"></a>

## SLevelSnapshotsEditorContextPicker::GetSelectedWorldSoftPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 86 · function

```
FSoftObjectPath SLevelSnapshotsEditorContextPicker::GetSelectedWorldSoftPath() const
```

AST · строки 86–89

```
88 Возвращает SelectedWorldPath
```

<a id="sym-885089"></a>

## SLevelSnapshotsEditorContextPicker::BuildWorldPickerMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 91 · function

```
TSharedRef<SWidget> SLevelSnapshotsEditorContextPicker::BuildWorldPickerMenu()
```

AST · строки 91–126

```
93 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
96 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
97 Объявляет — TArray<FAssetData> WorldAssets;
98 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UWorld::StaticClass()->GetClassPathName(), WorldAssets)
100 Вызывает MenuBuilder.BeginSection("Other Worlds", LOCTEXT("OtherWorldsHeader", "Other Worlds"))
101 Перебор — for (const FAssetData& Asset : WorldAssets)
104   Если (Asset.IsValid())
106     Вызывает MenuBuilder.AddMenuEntry( GetWorldPickerMenuButtonText(Asset.ToSoftObjectPath(), Asset.AssetName), LOCTEXT("World", "World"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw( this, &SLevelSnapshotsEditorContextPicker::OnSetWorldContextSelection, Asset), FCanExecuteAction(), FIsActionChecked::CreateRaw( this, &SLevelSnapshotsEditorContextPicker::ShouldRadioButtonBeChecked, Asset.ToSoftObjectPath()) ), NAME_None, EUserInterfaceActionType::RadioButton )
123 Вызывает MenuBuilder.EndSection()
125 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-885090"></a>

## SLevelSnapshotsEditorContextPicker::RegisterWorldPickerWithEditorDataClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 128 · function

```
void SLevelSnapshotsEditorContextPicker::RegisterWorldPickerWithEditorDataClass()
```

AST · строки 128–134

```
130 Если (DataPtr.IsValid())
132   Записывает в SelectedWorldPath значение DataPtr->GetEditorWorld()
```

<a id="sym-885091"></a>

## SLevelSnapshotsEditorContextPicker::GetWorldDescription

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 136 · function

```
FText SLevelSnapshotsEditorContextPicker::GetWorldDescription(const UWorld * World)
```

AST · строки 136–164

```
138 Объявляет — FText PostFix;
139 Если (World->WorldType == EWorldType::PIE)
141   Выбор ветви — switch(World->GetNetMode())
143     Ветка NM_Client
144       Записывает в PostFix значение FText::Format(LOCTEXT("ClientPostfixFormat", " (Client {0})"), FText::AsNumber(World->GetOutermost()->GetPIEInstanceID() - 1))
145       Выходит из ближайшего цикла или switch — break;
146     Ветка NM_DedicatedServer
147     Ветка NM_ListenServer
148       Записывает в PostFix значение LOCTEXT("ServerPostfix", " (Server)")
149       Выходит из ближайшего цикла или switch — break;
150     Ветка NM_Standalone
151       Записывает в PostFix значение GEditor->bIsSimulatingInEditor ? LOCTEXT("SimulateInEditorPostfix", " (Simulate)") : LOCTEXT("PlayInEditorPostfix", " (PIE)")
152       Выходит из ближайшего цикла или switch — break;
154     Ветка default
155       Выходит из ближайшего цикла или switch — break;
158 Иначе
158   Если (World->WorldType == EWorldType::Editor)
160     Записывает в PostFix значение LOCTEXT("EditorPostfix", " (Editor)")
163 Возвращает FText::Format(LOCTEXT("WorldFormat", "{0}{1}"), FText::FromString(World->GetFName().GetPlainNameString()), PostFix)
```

<a id="sym-885092"></a>

## SLevelSnapshotsEditorContextPicker::GetWorldPickerMenuButtonText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 166 · function

```
FText SLevelSnapshotsEditorContextPicker::GetWorldPickerMenuButtonText(const FSoftObjectPath & AssetPath,const FName & AssetName) const
```

AST · строки 166–181

```
169 Если (const bool bDoesAssetPointToEditorWorld = AssetPath == FSoftObjectPath(DataPtr->GetEditorWorld()))
171   Объявляет — const FText EditorLabel = LOCTEXT("EditorLabel", "Editor");
172   Объявляет — const FText FormattedEditorLabel = FText::Format(INVTEXT(" ({0})"), EditorLabel);
174   Возвращает FText::Format(INVTEXT("{0}{1}"), FText::FromName(AssetName), (bDoesAssetPointToEditorWorld ? FormattedEditorLabel : FText::GetEmpty()))
177 Иначе
179   Возвращает FText::Format(INVTEXT("{0}"), FText::FromName(AssetName))
```

<a id="sym-885093"></a>

## SLevelSnapshotsEditorContextPicker::GetCurrentContextText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 183 · function

```
FText SLevelSnapshotsEditorContextPicker::GetCurrentContextText() const
```

AST · строки 183–189

```
185 Объявляет — UObject* WorldObject = SelectedWorldPath.ResolveObject();
186 Объявляет — UWorld* CurrentWorld = Cast<UWorld>(WorldObject);
187 Вызывает check(CurrentWorld)
188 Возвращает GetWorldDescription(CurrentWorld)
```

<a id="sym-885094"></a>

## SLevelSnapshotsEditorContextPicker::GetBorderBrush

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 191 · function

```
const FSlateBrush * SLevelSnapshotsEditorContextPicker::GetBorderBrush(FSoftObjectPath WorldPath) const
```

AST · строки 191–205

```
193 Объявляет — UObject* WorldObject = WorldPath.ResolveObject();
194 Объявляет — UWorld* CurrentWorld = Cast<UWorld>(WorldObject);
195 Вызывает check(CurrentWorld)
197 Если (CurrentWorld->WorldType == EWorldType::PIE)
199   Возвращает GEditor->bIsSimulatingInEditor ? FAppStyle::GetBrush("LevelViewport.StartingSimulateBorder") : FAppStyle::GetBrush("LevelViewport.StartingPlayInEditorBorder")
201 Иначе
203   Возвращает FAppStyle::GetBrush("LevelViewport.NoViewportBorder")
```

<a id="sym-885095"></a>

## SLevelSnapshotsEditorContextPicker::OnSetWorldContextSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 207 · function

```
void SLevelSnapshotsEditorContextPicker::OnSetWorldContextSelection(const FAssetData Asset)
```

AST · строки 207–217

```
209 Вызывает check(Asset.IsValid())
211 Вызывает SetSelectedWorld(Asset.ToSoftObjectPath())
213 Если (PickerButtonTextBlock.IsValid())
215   Вызывает PickerButtonTextBlock.Get()->SetText(GetWorldPickerMenuButtonText(SelectedWorldPath, Asset.AssetName))
```

<a id="sym-885096"></a>

## SLevelSnapshotsEditorContextPicker::SetSelectedWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 219 · function

```
void SLevelSnapshotsEditorContextPicker::SetSelectedWorld(const FSoftObjectPath & SelectedWorld)
```

AST · строки 219–233

```
221 Записывает в SelectedWorldPath значение SelectedWorld
222 Вызывает OnSelectWorldContextEvent.ExecuteIfBound(SelectedWorld)
224 Если (DataPtr.IsValid())
226   Если (SelectedWorld != DataPtr->GetEditorWorld())
228     Вызывает DataPtr->SetActiveSnapshot(nullptr)
230     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("UnsupportedOperation", "Your selected world is currently not loaded. In order to filter, you'll first have to load the selected world. Filtering operations will continue running on your last selected world."))
```

<a id="sym-885097"></a>

## SLevelSnapshotsEditorContextPicker::ShouldRadioButtonBeChecked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.cpp, строка 235 · function

```
bool SLevelSnapshotsEditorContextPicker::ShouldRadioButtonBeChecked(const FSoftObjectPath InWorldSoftPath) const
```

AST · строки 235–238

```
237 Возвращает SelectedWorldPath.IsAsset() && !SelectedWorldPath.IsNull() && SelectedWorldPath == InWorldSoftPath
```

<a id="sym-885098"></a>

## SLevelSnapshotsEditorContextPicker::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 22 · prototype

```
SLevelSnapshotsEditorContextPicker::DECLARE_DELEGATE_OneParam(FOnSelectWorldContext,FSoftObjectPath)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectWorldContext,FSoftObjectPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885099"></a>

## SLevelSnapshotsEditorContextPicker::~SLevelSnapshotsEditorContextPicker

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 24 · prototype

```
SLevelSnapshotsEditorContextPicker::~SLevelSnapshotsEditorContextPicker()
```

[Разбор связанной реализации](symbols-0886.md#sym-885084)

<a id="sym-885100"></a>

## SLevelSnapshotsEditorContextPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 26 · function

```
SLevelSnapshotsEditorContextPicker::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorContextPicker)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-885101"></a>

## SLevelSnapshotsEditorContextPicker::SLATE_ATTRIBUTE

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 28 · prototype

```
SLevelSnapshotsEditorContextPicker::SLATE_ATTRIBUTE(FSoftObjectPath,SelectedWorldPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Attribute for retrieving the current context
```

<a id="sym-885102"></a>

## SLevelSnapshotsEditorContextPicker::GetSelectedWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 35 · prototype

```
UWorld * SLevelSnapshotsEditorContextPicker::GetSelectedWorld() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885087)

<a id="sym-885103"></a>

## SLevelSnapshotsEditorContextPicker::GetSelectedWorldSoftPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 36 · prototype

```
FSoftObjectPath SLevelSnapshotsEditorContextPicker::GetSelectedWorldSoftPath() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885088)

<a id="sym-885104"></a>

## SLevelSnapshotsEditorContextPicker::GetWorldDescription

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 40 · prototype

```
FText SLevelSnapshotsEditorContextPicker::GetWorldDescription(const UWorld * World)
```

[Разбор связанной реализации](symbols-0886.md#sym-885091)

<a id="sym-885105"></a>

## SLevelSnapshotsEditorContextPicker::BuildWorldPickerMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 42 · prototype

```
TSharedRef<SWidget> SLevelSnapshotsEditorContextPicker::BuildWorldPickerMenu()
```

[Разбор связанной реализации](symbols-0886.md#sym-885089)

<a id="sym-885106"></a>

## SLevelSnapshotsEditorContextPicker::RegisterWorldPickerWithEditorDataClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 43 · prototype

```
void SLevelSnapshotsEditorContextPicker::RegisterWorldPickerWithEditorDataClass()
```

[Разбор связанной реализации](symbols-0886.md#sym-885090)

<a id="sym-885107"></a>

## SLevelSnapshotsEditorContextPicker::GetWorldPickerMenuButtonText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 46 · prototype

```
FText SLevelSnapshotsEditorContextPicker::GetWorldPickerMenuButtonText(const FSoftObjectPath & AssetPath,const FName & AssetName) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885092)

<a id="sym-885108"></a>

## SLevelSnapshotsEditorContextPicker::GetCurrentContextText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 47 · prototype

```
FText SLevelSnapshotsEditorContextPicker::GetCurrentContextText() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885093)

<a id="sym-885109"></a>

## SLevelSnapshotsEditorContextPicker::GetBorderBrush

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 48 · prototype

```
const FSlateBrush * SLevelSnapshotsEditorContextPicker::GetBorderBrush(FSoftObjectPath WorldPath) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885094)

<a id="sym-885110"></a>

## SLevelSnapshotsEditorContextPicker::OnSetWorldContextSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 50 · prototype

```
void SLevelSnapshotsEditorContextPicker::OnSetWorldContextSelection(const FAssetData Asset)
```

[Разбор связанной реализации](symbols-0886.md#sym-885095)

<a id="sym-885111"></a>

## SLevelSnapshotsEditorContextPicker::SetSelectedWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 51 · prototype

```
void SLevelSnapshotsEditorContextPicker::SetSelectedWorld(const FSoftObjectPath & SelectedWorld)
```

[Разбор связанной реализации](symbols-0886.md#sym-885096)

<a id="sym-885112"></a>

## SLevelSnapshotsEditorContextPicker::ShouldRadioButtonBeChecked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorContextPicker.h, строка 53 · prototype

```
bool SLevelSnapshotsEditorContextPicker::ShouldRadioButtonBeChecked(const FSoftObjectPath InWorldSoftPath) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885097)

<a id="sym-885113"></a>

## SLevelSnapshotsEditorInput::~SLevelSnapshotsEditorInput

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.cpp, строка 16 · function

```
SLevelSnapshotsEditorInput::~SLevelSnapshotsEditorInput()
```

Передаёт управление FEditorDelegates::OnMapOpened.Remove с аргументами OnMapOpenedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FEditorDelegates::OnMapOpened.Remove(OnMapOpenedDelegateHandle)
```

<a id="sym-885114"></a>

## SLevelSnapshotsEditorInput::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.cpp, строка 21 · function

```
void SLevelSnapshotsEditorInput::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 21–49

```
23 Записывает в EditorData значение InEditorData
25 Записывает в OnMapOpenedDelegateHandle значение FEditorDelegates::OnMapOpened.AddLambda([this] (const FString& InFileName, const bool bAsTemplate) { check(EditorData.IsValid()); OverrideWorld(EditorData->GetEditorWorld()); })
31 Операция — ChildSlot [ SAssignNew(EditorInputOuterVerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EditorContextPickerPtr, SLevelSnapshotsEditorContextPicker, EditorData.Get()) .SelectedWorldPath(EditorData->GetEditorWorld()) .OnSelectWorldContext_Raw(this, &SLevelSnapshotsEditorInput::OverrideWorld) ] + SVerticalBox::Slot() [ SAssignNew(EditorBrowserWidgetPtr, SLevelSnapshotsEditorBrowser, InEditorData) .OwningWorldPath(EditorData->GetEditorWorld()) ] ]
```

<a id="sym-885115"></a>

## SLevelSnapshotsEditorInput::Construct::__anon4387966a0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.cpp, строка 26 · function

```
SLevelSnapshotsEditorInput::Construct::__anon4387966a0102(const FString& InFileName, const bool bAsTemplate)
```

Лямбда AST · строки 26–29

```
25 Захват лямбды — [this]
27 Вызывает check(EditorData.IsValid())
28 Вызывает OverrideWorld(EditorData->GetEditorWorld())
```

<a id="sym-885116"></a>

## SLevelSnapshotsEditorInput::OpenLevelSnapshotsDialogWithAssetSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.cpp, строка 51 · function

```
void SLevelSnapshotsEditorInput::OpenLevelSnapshotsDialogWithAssetSelected(const FAssetData & InAssetData) const
```

Передаёт управление EditorBrowserWidgetPtr->SelectAsset с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает EditorBrowserWidgetPtr->SelectAsset(InAssetData)
```

<a id="sym-885117"></a>

## SLevelSnapshotsEditorInput::OverrideWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.cpp, строка 56 · function

```
void SLevelSnapshotsEditorInput::OverrideWorld(FSoftObjectPath InNewContextPath)
```

AST · строки 56–77

```
59 Если (!ensure(InNewContextPath.IsValid()))
61   Вызывает UE_LOGF(LogLevelSnapshots, Error, "%s: Unable to rebuild Snapshot Browser; InNewContext or BuilderPtr are invalid.", __FUNCTION__)
63   Завершает вызов без значения
66 Если (ensure(EditorInputOuterVerticalBox && EditorData.IsValid()))
69   Вызывает EditorInputOuterVerticalBox->RemoveSlot(EditorBrowserWidgetPtr.ToSharedRef())
71   Операция — EditorInputOuterVerticalBox->AddSlot() [ SAssignNew(EditorBrowserWidgetPtr, SLevelSnapshotsEditorBrowser, EditorData.Get()) .OwningWorldPath(InNewContextPath) ]
```

<a id="sym-885118"></a>

## SLevelSnapshotsEditorInput::~SLevelSnapshotsEditorInput

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.h, строка 21 · prototype

```
SLevelSnapshotsEditorInput::~SLevelSnapshotsEditorInput()
```

[Разбор связанной реализации](symbols-0886.md#sym-885113)

<a id="sym-885119"></a>

## SLevelSnapshotsEditorInput::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.h, строка 23 · function

```
SLevelSnapshotsEditorInput::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorInput)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-885120"></a>

## SLevelSnapshotsEditorInput::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.h, строка 26 · prototype

```
SLevelSnapshotsEditorInput::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885121"></a>

## SLevelSnapshotsEditorInput::OpenLevelSnapshotsDialogWithAssetSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.h, строка 30 · prototype

```
void SLevelSnapshotsEditorInput::OpenLevelSnapshotsDialogWithAssetSelected(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885116)

<a id="sym-885122"></a>

## SLevelSnapshotsEditorInput::OverrideWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Input/SLevelSnapshotsEditorInput.h, строка 34 · prototype

```
void SLevelSnapshotsEditorInput::OverrideWorld(FSoftObjectPath InNewContextPath)
```

[Разбор связанной реализации](symbols-0886.md#sym-885117)

<a id="sym-885123"></a>

## FLevelSnapshotsEditorResultsHelpers::LoopOverProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 20 · function

```
TArray<TFieldPath<FProperty>> FLevelSnapshotsEditorResultsHelpers::LoopOverProperties(const TWeakPtr<FRowGeneratorInfo> & InSnapshotRowGeneratorInfo,const TWeakPtr<FRowGeneratorInfo> & InWorldRowGeneratorInfo,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView)
```

AST · строки 20–56

```
25 Объявляет — TSharedPtr<FPropertyHandleHierarchy> SnapshotHandleHierarchy = nullptr;
26 Объявляет — TSharedPtr<FPropertyHandleHierarchy> WorldHandleHierarchy = nullptr;
28 Если (InSnapshotRowGeneratorInfo.IsValid())
30   Записывает в SnapshotHandleHierarchy значение BuildPropertyHandleHierarchy(InSnapshotRowGeneratorInfo)
33 Если (InWorldRowGeneratorInfo.IsValid())
35   Записывает в WorldHandleHierarchy значение BuildPropertyHandleHierarchy(InWorldRowGeneratorInfo)
38 Объявляет — TArray<TFieldPath<FProperty>> PropertyRowsGenerated;
41 Если (WorldHandleHierarchy.IsValid())
44   Цикл — for (int32 ChildIndex = 0; ChildIndex < WorldHandleHierarchy->DirectChildren.Num(); ChildIndex++)
46     Объявляет — const TSharedRef<FPropertyHandleHierarchy>& ChildHierarchy = WorldHandleHierarchy->DirectChildren[ChildIndex];
48     Вызывает LoopOverHandleHierarchiesAndCreateRowHierarchy( ObjectType_World, ChildHierarchy, InDirectParentRow, PropertySelectionMap, PropertiesThatPassFilter, PropertyRowsGenerated, InResultsView, SnapshotHandleHierarchy)
55 Возвращает PropertyRowsGenerated
```

<a id="sym-885124"></a>

## FLevelSnapshotsEditorResultsHelpers::LoopOverHandleHierarchiesAndCreateRowHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 58 · function

```
void FLevelSnapshotsEditorResultsHelpers::LoopOverHandleHierarchiesAndCreateRowHierarchy(ELevelSnapshotsObjectType InputType,const TWeakPtr<FPropertyHandleHierarchy> & InputHierarchy,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,TArray<TFieldPath<FProperty>> & PropertyRowsGenerated,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const TWeakPtr<FPropertyHandleHierarchy> & InHierarchyToSearchForCounterparts)
```

AST · строки 58–382

```
67 Если (!ensureAlwaysMsgf(InputType != ObjectType_None, TEXT("%hs: InputType must NOT be ObjectType_None!"), __FUNCTION__))
70   Завершает вызов без значения
73 Если (!ensureAlwaysMsgf(InputHierarchy.IsValid(), TEXT("%hs: InputHierarchy must be valid."), __FUNCTION__) || !ensureAlwaysMsgf(InDirectParentRow.IsValid(), TEXT("%hs: InDirectParentRow must be valid."), __FUNCTION__))
76   Завершает вызов без значения
79 Объявляет — const bool bInputIsWorld = InputType == ELevelSnapshotsObjectType::ObjectType_World;
81 Объявляет — const TSharedPtr<FPropertyHandleHierarchy> PinnedInputHierarchy = InputHierarchy.Pin();
83 Объявляет — const TSharedPtr<IPropertyHandle> InputHandle = PinnedInputHierarchy->Handle;
87 Если (!InputHandle->IsValidHandle())
89   Завершает вызов без значения
92 Объявляет — FProperty* Property = InputHandle->GetProperty();
93 Если (!Property)
95   Завершает вызов без значения
98 Объявляет — const TFieldPath<FProperty> PropertyField(Property);
100 Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "PropertyField is %ls", *PropertyField.ToString())
102 Объявляет — const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType ParentRowType = InDirectParentRow.Pin()->GetRowType();
103 Объявляет — const bool bIsParentRowContainer = (ParentRowType == FLevelSnapshotsEditorResultsRow::CollectionGroup || ParentRowType == FLevelSnapshotsEditorResultsRow::StructGroup || ParentRowType == FLevelSnapshotsEditorResultsRow::StructInSetOrArray || ParentRowType == FLevelSnapshotsEditorResultsRow::StructInMap);
110 Объявляет — const bool bIsPropertyFilteredOut = !bIsParentRowContainer && !PropertiesThatPassFilter.Contains(PropertyField);
111 Если (bIsPropertyFilteredOut)
113   Завершает вызов без значения
116 Объявляет — bool bFoundCounterpart = false;
117 Объявляет — TSharedPtr<FPropertyHandleHierarchy> PinnedCounterpartHierarchy;
118 Объявляет — TSharedPtr<IPropertyHandle> CounterpartHandle;
120 Если (InHierarchyToSearchForCounterparts.IsValid())
122   Объявляет — const TWeakPtr<FPropertyHandleHierarchy> OutCounterpartHierarchy = FindCorrespondingHandle( PinnedInputHierarchy->PropertyChain.Get(FLevelSnapshotPropertyChain()), PinnedInputHierarchy->DisplayName, InHierarchyToSearchForCounterparts, bFoundCounterpart);
126   Если (bFoundCounterpart)
128     Записывает в bFoundCounterpart значение OutCounterpartHierarchy.IsValid()
130     Если (bFoundCounterpart)
132       Записывает в PinnedCounterpartHierarchy значение OutCounterpartHierarchy.Pin()
134       Записывает в CounterpartHandle значение PinnedCounterpartHierarchy->Handle
138 Объявляет — uint32 UnsignedInputChildHandleCount = 0;
139 Объявляет — uint32 UnsignedCounterpartChildHandleCount = 0;
140 Вызывает InputHandle->GetNumChildren(UnsignedInputChildHandleCount)
142 Объявляет — const int32 InputHierarchyChildCount = PinnedInputHierarchy->DirectChildren.Num();
143 Объявляет — int32 CounterpartHierarchyChildCount = 0;
145 Если (bFoundCounterpart && PinnedCounterpartHierarchy.IsValid())
147   Если (CounterpartHandle.IsValid())
149     Вызывает CounterpartHandle->GetNumChildren(UnsignedCounterpartChildHandleCount)
152   Записывает в CounterpartHierarchyChildCount значение PinnedCounterpartHierarchy->DirectChildren.Num()
155 Объявляет — int32 InputChildHandleCount = UnsignedInputChildHandleCount;
156 Объявляет — int32 CounterpartChildHandleCount = UnsignedCounterpartChildHandleCount;
158 Объявляет — const int32 MaxHandleChildCount = FMath::Max(InputChildHandleCount, CounterpartChildHandleCount);
159 Объявляет — int32 MaxHierarchyChildCount = FMath::Max(InputHierarchyChildCount, CounterpartHierarchyChildCount);
161 Объявляет — const int32 MaxChildCount = FMath::Max(MaxHandleChildCount, MaxHierarchyChildCount);
163 Объявляет — const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType InRowType = FLevelSnapshotsEditorResultsRow::DetermineRowTypeFromProperty(Property, InputHandle->IsCustomized(), MaxChildCount > 0);
166 Если (!ensure(InRowType != FLevelSnapshotsEditorResultsRow::None))
168   Завершает вызов без значения
171 Объявляет — bool bIsCounterpartValueSame = false;
173 Объявляет — auto AreHandleValuesEqual = [](const TSharedPtr<IPropertyHandle> HandleA, const TSharedPtr<IPropertyHandle> HandleB) { if (!HandleA.IsValid() || !HandleB.IsValid()) { return false; } FString ValueA; FString ValueB; HandleA->GetValueAsFormattedString(ValueA); HandleB->GetValueAsFormattedString(ValueB); return ValueA.Equals(ValueB); };
189 Если (bFoundCounterpart && CounterpartHandle.IsValid() && (InRowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInMap || InRowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInSetOrArray || InRowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInStruct))
194   Записывает в bIsCounterpartValueSame значение AreHandleValuesEqual(InputHandle, CounterpartHandle)
197 Если (!bIsCounterpartValueSame)
199   Объявляет — FLevelSnapshotsEditorResultsRowPtr NewRow;
201   Объявляет — const FText DisplayName = InputHandle->GetPropertyDisplayName();
203   Если (InRowType == FLevelSnapshotsEditorResultsRow::SubObjectGroup)
205     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
207     Объявляет — UObject* WorldSubobject = nullptr;
208     Объявляет — UObject* SnapshotSubobject = nullptr;
209     Вызывает InputHandle->GetValue(bInputIsWorld ? WorldSubobject : SnapshotSubobject)
211     Если (CounterpartHandle.IsValid())
213       Вызывает CounterpartHandle->GetValue(bInputIsWorld ? SnapshotSubobject : WorldSubobject)
216     Если (!ensure(WorldSubobject))
218       Завершает вызов без значения
221     Объявляет — const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(WorldSubobject).GetPropertySelection();
223     Если (!PropertySelection)
225       Завершает вызов без значения
228     Объявляет — TWeakPtr<FLevelSnapshotsEditorResultsRow> NewObjectRow = BuildModifiedObjectRow( WorldSubobject, SnapshotSubobject, PropertyEditorModule, PropertySelectionMap, PropertySelection->GetSelectedLeafProperties(), InDirectParentRow, InResultsView, FText::Format(INVTEXT("{PropertyName} ({ObjectName})"), DisplayName, FText::FromString(WorldSubobject->GetName())));
237     Если (NewObjectRow.IsValid())
239       Записывает в NewRow значение NewObjectRow.Pin()
241       Вызывает PropertyRowsGenerated.Add(PropertyField)
244   Иначе
248     Если (MaxHierarchyChildCount == 0 && MaxHandleChildCount > 0)
250       Цикл — for (int32 ChildIndex = 0; ChildIndex < MaxHandleChildCount; ChildIndex++)
252         Объявляет — TSharedPtr<IPropertyHandle> NewInputChildHandle;
253         Объявляет — TSharedPtr<IPropertyHandle> NewCounterpartChildHandle;
255         Если (InputChildHandleCount > ChildIndex)
257           Записывает в NewInputChildHandle значение InputHandle->GetChildHandle(ChildIndex)
260         Если (CounterpartHandle.IsValid() && CounterpartChildHandleCount > ChildIndex)
262           Записывает в NewCounterpartChildHandle значение CounterpartHandle->GetChildHandle(ChildIndex)
265         Если (NewInputChildHandle.IsValid() || NewCounterpartChildHandle.IsValid())
267           Объявляет — const bool bAreChildValuesTheSame = AreHandleValuesEqual(NewInputChildHandle, NewCounterpartChildHandle);
269           Если (!bAreChildValuesTheSame)
271             Объявляет — const TSharedRef<FPropertyHandleHierarchy> NewHierarchy = MakeShared<FPropertyHandleHierarchy>(nullptr, NewInputChildHandle, PinnedInputHierarchy->ContainingObject);
274             Если (NewHierarchy->IsValidHierarchy())
276               Вызывает PinnedInputHierarchy->DirectChildren.Add(NewHierarchy)
279             Если (PinnedCounterpartHierarchy.IsValid())
281               Объявляет — const TSharedRef<FPropertyHandleHierarchy> NewCounterpartHierarchy = MakeShared<FPropertyHandleHierarchy>(nullptr, NewCounterpartChildHandle, PinnedCounterpartHierarchy->ContainingObject);
284               Если (NewCounterpartHierarchy->IsValidHierarchy())
286                 Вызывает PinnedCounterpartHierarchy->DirectChildren.Add(NewCounterpartHierarchy)
294     Объявляет — const ECheckBoxState StartingCheckedState = (bIsPropertyFilteredOut || bIsCounterpartValueSame) ? ECheckBoxState::Unchecked : InDirectParentRow.IsValid() ? InDirectParentRow.Pin()->GenerateChildWidgetCheckedStateBasedOnParent() : ECheckBoxState::Checked;
299     Записывает в NewRow значение MakeShared<FLevelSnapshotsEditorResultsRow>(DisplayName, InRowType, StartingCheckedState, InResultsView, InDirectParentRow)
302     Объявляет — TSharedPtr<FPropertyHandleHierarchy> SnapshotHierarchy = bInputIsWorld ? (PinnedCounterpartHierarchy.IsValid() ? PinnedCounterpartHierarchy : nullptr) : (PinnedInputHierarchy.IsValid() ? PinnedInputHierarchy : nullptr);
305     Объявляет — TSharedPtr<FPropertyHandleHierarchy> WorldHierarchy = bInputIsWorld ? (PinnedInputHierarchy.IsValid() ? PinnedInputHierarchy : nullptr) : (PinnedCounterpartHierarchy.IsValid() ? PinnedCounterpartHierarchy : nullptr);
308     Объявляет — const TWeakPtr<FLevelSnapshotsEditorResultsRow>& ContainingObjectGroup = InDirectParentRow;
310     Вызывает NewRow->InitPropertyRow(ContainingObjectGroup, SnapshotHierarchy, WorldHierarchy, bIsCounterpartValueSame)
313     Записывает в MaxHierarchyChildCount значение FMath::Max(PinnedInputHierarchy->DirectChildren.Num(), PinnedCounterpartHierarchy.IsValid() ? PinnedCounterpartHierarchy->DirectChildren.Num() : 0)
315     Цикл — for (int32 ChildIndex = 0; ChildIndex < MaxHierarchyChildCount; ChildIndex++)
317       Объявляет — TSharedPtr<FPropertyHandleHierarchy> ChildHierarchy;
320       Объявляет — const bool bIsChildFromInputHierarchy = ChildIndex < PinnedInputHierarchy->DirectChildren.Num();
322       Если (bIsChildFromInputHierarchy)
324         Записывает в ChildHierarchy значение PinnedInputHierarchy->DirectChildren[ChildIndex]
326       Иначе
326         Если (PinnedCounterpartHierarchy.IsValid() && ChildIndex < PinnedCounterpartHierarchy->DirectChildren.Num())
328           Записывает в ChildHierarchy значение PinnedCounterpartHierarchy->DirectChildren[ChildIndex]
331       Если (ChildHierarchy.IsValid())
335         Объявляет — ELevelSnapshotsObjectType ChildObjectInputType = ObjectType_World;
337         Если (bInputIsWorld)
339           Если (!bIsChildFromInputHierarchy)
341             Записывает в ChildObjectInputType значение ObjectType_Snapshot
344         Иначе
346           Если (bIsChildFromInputHierarchy)
348             Записывает в ChildObjectInputType значение ObjectType_Snapshot
352         Объявляет — const bool bShouldSearchCounterparts = SnapshotHierarchy.IsValid() && WorldHierarchy.IsValid();
354         Вызывает LoopOverHandleHierarchiesAndCreateRowHierarchy( ChildObjectInputType, ChildHierarchy, NewRow, PropertySelectionMap, PropertiesThatPassFilter, PropertyRowsGenerated, InResultsView, bShouldSearchCounterparts ? (bIsChildFromInputHierarchy ? InHierarchyToSearchForCounterparts : InputHierarchy) : nullptr)
361     Если (!ensure(NewRow.IsValid()))
363       Завершает вызов без значения
366     Если (NewRow->DoesRowRepresentGroup() && NewRow->GetChildRows().Num() == 0)
368       Если (!PropertiesThatPassFilter.Contains(PropertyField))
371         Вызывает NewRow.Reset()
374     Иначе
376       Вызывает InDirectParentRow.Pin()->AddToChildRows(NewRow)
378       Вызывает PropertyRowsGenerated.Add(PropertyField)
```

<a id="sym-885125"></a>

## FLevelSnapshotsEditorResultsHelpers::LoopOverHandleHierarchiesAndCreateRowHierarchy::__anon2c2a4c2e0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 174 · function

```
FLevelSnapshotsEditorResultsHelpers::LoopOverHandleHierarchiesAndCreateRowHierarchy::__anon2c2a4c2e0102(const TSharedPtr<IPropertyHandle> HandleA, const TSharedPtr<IPropertyHandle> HandleB)
```

Лямбда AST · строки 174–187

```
173 Захват лямбды — []
175 Если (!HandleA.IsValid() || !HandleB.IsValid())
177   Возвращает false
180 Объявляет — FString ValueA;
181 Объявляет — FString ValueB;
183 Вызывает HandleA->GetValueAsFormattedString(ValueA)
184 Вызывает HandleB->GetValueAsFormattedString(ValueB)
186 Возвращает ValueA.Equals(ValueB)
```

<a id="sym-885126"></a>

## FLevelSnapshotsEditorResultsHelpers::FindCorrespondingHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 384 · function

```
TWeakPtr<FPropertyHandleHierarchy> FLevelSnapshotsEditorResultsHelpers::FindCorrespondingHandle(const FLevelSnapshotPropertyChain & InPropertyChain,const FText & InDisplayName,const TWeakPtr<FPropertyHandleHierarchy> & HierarchyToSearch,bool & bFoundMatch)
```

AST · строки 384–420

```
387 Если (!ensureMsgf(HierarchyToSearch.IsValid(), TEXT("FindCorrespondingHandle: HierarchyToSearch was not valid")))
389   Возвращает nullptr
392 Объявляет — TWeakPtr<FPropertyHandleHierarchy> OutHierarchy = nullptr;
394 Перебор — for (TSharedRef<FPropertyHandleHierarchy> ChildHierarchy : HierarchyToSearch.Pin()->DirectChildren)
396   Объявляет — const bool bIsChainSame = ChildHierarchy->PropertyChain == InPropertyChain;
397   Объявляет — const bool bIsNameSame = ChildHierarchy->DisplayName.EqualTo(InDisplayName);
399   Если (bIsChainSame && bIsNameSame)
401     Записывает в OutHierarchy значение ChildHierarchy
402     Записывает в bFoundMatch значение true
403     Выходит из ближайшего цикла или switch — break;
406   Если (bFoundMatch)
408     Выходит из ближайшего цикла или switch — break;
410   Иначе
412     Если (ChildHierarchy->DirectChildren.Num() > 0)
414       Записывает в OutHierarchy значение FindCorrespondingHandle(InPropertyChain, InDisplayName, ChildHierarchy, bFoundMatch)
419 Возвращает OutHierarchy
```

<a id="sym-885127"></a>

## FLevelSnapshotsEditorResultsHelpers::CreatePropertyHandleHierarchyChildrenRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 422 · function

```
void FLevelSnapshotsEditorResultsHelpers::CreatePropertyHandleHierarchyChildrenRecursively(const TSharedRef<IDetailTreeNode> & InNode,const TWeakPtr<FPropertyHandleHierarchy> & InParentHierarchy,const TWeakObjectPtr<UObject> InContainingObject)
```

AST · строки 422–469

```
425 Если (!ensureMsgf(InParentHierarchy.IsValid(), TEXT("%hs: InParentHierarchy was not valid. Check to see that InParentHierarchy is valid before calling this method."), __FUNCTION__))
428   Завершает вызов без значения
431 Объявляет — TWeakPtr<FPropertyHandleHierarchy> HierarchyToPass = InParentHierarchy;
433 Объявляет — const EDetailNodeType NodeType = InNode->GetNodeType();
435 Если (NodeType == EDetailNodeType::Item)
437   Объявляет — TSharedPtr<IPropertyHandle> Handle;
440   Если (InNode->GetRow().IsValid() && InNode->GetRow()->GetPropertyHandle().IsValid())
442     Записывает в Handle значение InNode->GetRow()->GetPropertyHandle()
444   Иначе
446     Записывает в Handle значение InNode->CreatePropertyHandle()
449   Если (Handle.IsValid())
451     Объявляет — const TSharedRef<FPropertyHandleHierarchy> NewHierarchy = MakeShared<FPropertyHandleHierarchy>(InNode, Handle, InContainingObject);
453     Если (NewHierarchy->IsValidHierarchy())
455       Записывает в HierarchyToPass значение NewHierarchy
457       Вызывает InParentHierarchy.Pin()->DirectChildren.Add(NewHierarchy)
462 Объявляет — TArray<TSharedRef<IDetailTreeNode>> NodeChildren;
463 Вызывает InNode->GetChildren(NodeChildren)
465 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : NodeChildren)
467   Вызывает CreatePropertyHandleHierarchyChildrenRecursively(ChildNode, HierarchyToPass, InContainingObject)
```

<a id="sym-885128"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildPropertyHandleHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 471 · function

```
TSharedPtr<FPropertyHandleHierarchy> FLevelSnapshotsEditorResultsHelpers::BuildPropertyHandleHierarchy(const TWeakPtr<FRowGeneratorInfo> & InRowGenerator)
```

AST · строки 471–495

```
473 Вызывает check(InRowGenerator.IsValid())
476 Объявляет — TSharedRef<FPropertyHandleHierarchy> ReturnHierarchy = MakeShared<FPropertyHandleHierarchy>(nullptr, nullptr, nullptr);
478 Объявляет — TWeakPtr<IPropertyRowGenerator> RowPtr = InRowGenerator.Pin()->GetGeneratorObject();
480 Если (RowPtr.IsValid())
482   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Nodes = RowPtr.Pin()->GetRootTreeNodes();
483   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = RowPtr.Pin()->GetSelectedObjects();
485   Если (SelectedObjects.Num())
487     Перебор — for (const TSharedRef<IDetailTreeNode>& Node : Nodes)
489       Вызывает CreatePropertyHandleHierarchyChildrenRecursively(Node, ReturnHierarchy, SelectedObjects[0])
494 Возвращает ReturnHierarchy
```

<a id="sym-885129"></a>

## FLevelSnapshotsEditorResultsHelpers::FindCounterpartComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 497 · function

```
UObject * FLevelSnapshotsEditorResultsHelpers::FindCounterpartComponent(const UActorComponent * SubObjectToMatch,const TSet<UActorComponent * > & InCounterpartSubObjects)
```

AST · строки 497–520

```
499 Если (!ensure(SubObjectToMatch) || !ensure(InCounterpartSubObjects.Num() > 0))
501   Возвращает nullptr
504 Объявляет — const TArray<UActorComponent*>::ElementType* FoundComponent = Algo::FindByPredicate(InCounterpartSubObjects, [&SubObjectToMatch](UObject* ObjectInLoop) { const bool bIsSameClass = ObjectInLoop->IsA(SubObjectToMatch->GetClass()); const bool bIsSameName = ObjectInLoop->GetName().Equals(SubObjectToMatch->GetName()); return bIsSameClass && bIsSameName; });
512 Если (FoundComponent)
514   Возвращает *FoundComponent
516 Иначе
518   Возвращает nullptr
```

<a id="sym-885130"></a>

## FLevelSnapshotsEditorResultsHelpers::FindCounterpartComponent::__anon2c2a4c2e0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 506 · function

```
FLevelSnapshotsEditorResultsHelpers::FindCounterpartComponent::__anon2c2a4c2e0202(UObject* ObjectInLoop)
```

Лямбда AST · строки 506–510

```
505 Захват лямбды — [&SubObjectToMatch]
507 Объявляет — const bool bIsSameClass = ObjectInLoop->IsA(SubObjectToMatch->GetClass());
508 Объявляет — const bool bIsSameName = ObjectInLoop->GetName().Equals(SubObjectToMatch->GetName());
509 Возвращает bIsSameClass && bIsSameName
```

<a id="sym-885131"></a>

## FLevelSnapshotsEditorResultsHelpers::IsInstancedActorComponentDesirableForComponentArray

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 522 · function

```
bool FLevelSnapshotsEditorResultsHelpers::IsInstancedActorComponentDesirableForComponentArray(UActorComponent * ActorComponent,const bool bHideConstructionScriptComponentsInDetailsView)
```

AST · строки 522–534

```
525 Объявляет — const USceneComponent* AsSceneComponent = Cast<USceneComponent>(ActorComponent);
526 Объявляет — const USceneComponent* ParentSceneComponent = AsSceneComponent != nullptr ? AsSceneComponent->GetAttachParent() : nullptr;
529 Возвращает (ActorComponent != nullptr && (!ActorComponent->IsVisualizationComponent()) && (ActorComponent->CreationMethod != EComponentCreationMethod::UserConstructionScript || !bHideConstructionScriptComponentsInDetailsView) && (!ParentSceneComponent || !ParentSceneComponent->IsCreatedByConstructionScript() || !ActorComponent->HasAnyFlags(RF_DefaultSubObject))) && (ActorComponent->CreationMethod != EComponentCreationMethod::Native || FComponentEditorUtils::GetPropertyForEditableNativeComponent(ActorComponent))
```

<a id="sym-885132"></a>

## FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 536 · function

```
TSet<UActorComponent * > FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings(const TSet<UActorComponent * > & UnfilteredActorComponentList)
```

AST · строки 536–553

```
539 Объявляет — const bool bHideConstructionScriptComponentsInDetailsView = GetDefault<UBlueprintEditorSettings>()->bHideConstructionScriptComponentsInDetailsView;
543 Объявляет — TSet<UActorComponent*> ComponentsToAdd;
544 Перебор — for (UActorComponent* ActorComp : UnfilteredActorComponentList)
546   Если (ActorComp && IsInstancedActorComponentDesirableForComponentArray(ActorComp, bHideConstructionScriptComponentsInDetailsView))
548     Вызывает ComponentsToAdd.Add(ActorComp)
552 Возвращает ComponentsToAdd
```

<a id="sym-885133"></a>

## FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 555 · function

```
TSet<UActorComponent * > FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings(const TSet<TWeakObjectPtr<UActorComponent>> & UnfilteredActorComponentList)
```

AST · строки 555–568

```
558 Объявляет — TSet<UActorComponent*> RawSet;
559 Перебор — for(const TWeakObjectPtr<UActorComponent>& Component : UnfilteredActorComponentList)
561   Если (UActorComponent* RawComponent = Component.Get())
563     Вызывает RawSet.Add(RawComponent)
567 Возвращает FilterOutActorComponentsBasedOnEditorSettings(RawSet)
```

<a id="sym-885134"></a>

## FLevelSnapshotsEditorResultsHelpers::CreateNewHierarchyStructInLoop

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 570 · function

```
int32 FLevelSnapshotsEditorResultsHelpers::CreateNewHierarchyStructInLoop(const AActor * InActor,USceneComponent * SceneComponent,TArray<TWeakPtr<FComponentHierarchy>> & AllHierarchies)
```

AST · строки 570–605

```
572 Вызывает check(InActor)
573 Вызывает check(SceneComponent)
575 Объявляет — const TSharedRef<FComponentHierarchy> NewHierarchy = MakeShared<FComponentHierarchy>(SceneComponent);
577 Объявляет — const int32 ReturnValue = AllHierarchies.Add(NewHierarchy);
579 Объявляет — USceneComponent* ParentComponent = SceneComponent->GetAttachParent();
581 Если (ParentComponent)
583   Объявляет — int32 IndexOfParentHierarchy = AllHierarchies.IndexOfByPredicate( [&ParentComponent](const TWeakPtr<FComponentHierarchy>& Hierarchy) { return Hierarchy.IsValid() && Hierarchy.Pin()->Component == ParentComponent; });
589   Если (IndexOfParentHierarchy == -1)
591     Записывает в IndexOfParentHierarchy значение CreateNewHierarchyStructInLoop(InActor, ParentComponent, AllHierarchies)
594   Объявляет — const bool bIsParentHierarchyValid = ensureMsgf(AllHierarchies[IndexOfParentHierarchy].IsValid(), TEXT("%hs: AllHierarchies at index %d for Component '%s' was not valid."), __FUNCTION__, IndexOfParentHierarchy, *(ParentComponent->GetName()));
598   Если (bIsParentHierarchyValid)
600     Вызывает AllHierarchies[IndexOfParentHierarchy].Pin()->DirectChildren.Add(NewHierarchy)
604 Возвращает ReturnValue
```

<a id="sym-885135"></a>

## FLevelSnapshotsEditorResultsHelpers::CreateNewHierarchyStructInLoop::__anon2c2a4c2e0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 585 · function

```
FLevelSnapshotsEditorResultsHelpers::CreateNewHierarchyStructInLoop::__anon2c2a4c2e0302(const TWeakPtr<FComponentHierarchy>& Hierarchy)
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [&ParentComponent]
586 Возвращает Hierarchy.IsValid() && Hierarchy.Pin()->Component == ParentComponent
```

<a id="sym-885136"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 607 · function

```
TSharedRef<FComponentHierarchy> FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy(const AActor * InActor,TSet<UActorComponent * > & OutNonSceneComponents)
```

AST · строки 607–642

```
609 Вызывает check(InActor)
611 Объявляет — TSharedRef<FComponentHierarchy> ReturnHierarchy = MakeShared<FComponentHierarchy>(InActor->GetRootComponent());
614 Объявляет — TArray<TWeakPtr<FComponentHierarchy>> AllHierarchies;
615 Вызывает AllHierarchies.Add(ReturnHierarchy)
617 Объявляет — TSet<UActorComponent*> AllActorComponents = FilterOutActorComponentsBasedOnEditorSettings(InActor->GetComponents());
619 Перебор — for (UActorComponent* Component : AllActorComponents)
621   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Component);
622   Если (IsValid(SceneComponent) && !SceneComponent->HasAnyFlags(RF_Transient))
624     Объявляет — const bool ComponentContained = AllHierarchies.ContainsByPredicate( [&SceneComponent](const TWeakPtr<FComponentHierarchy>& Hierarchy) { return Hierarchy.IsValid() && Hierarchy.Pin()->Component == SceneComponent; });
630     Если (!ComponentContained)
632       Вызывает CreateNewHierarchyStructInLoop(InActor, SceneComponent, AllHierarchies)
635   Иначе
637     Вызывает OutNonSceneComponents.Add(Component)
641 Возвращает ReturnHierarchy
```

<a id="sym-885137"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy::__anon2c2a4c2e0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 626 · function

```
FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy::__anon2c2a4c2e0402(const TWeakPtr<FComponentHierarchy>& Hierarchy)
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [&SceneComponent]
627 Возвращает Hierarchy.IsValid() && Hierarchy.Pin()->Component == SceneComponent
```

<a id="sym-885138"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 644 · function

```
void FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively(const TWeakPtr<FComponentHierarchy> & InHierarchy,const TSet<UActorComponent * > & InCounterpartComponents,FPropertyEditorModule & PropertyEditorModule,FPropertySelectionMap & PropertySelectionMap,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView)
```

AST · строки 644–714

```
649 Операция — struct Local { static void CheckComponentsForVisiblePropertiesRecursively(const TWeakPtr<FComponentHierarchy>& InHierarchy, const FPropertySelectionMap& PropertySelectionMap, bool& bHasVisibleComponents) { USceneComponent* CurrentComponent = InHierarchy.Pin()->Component.Get(); const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(CurrentComponent).GetPropertySelection(); bHasVisibleComponents = PropertySelection ? true : false; if (!bHasVisibleComponents) { for (const TSharedRef<FComponentHierarchy>& Child : InHierarchy.Pin()->DirectChildren) { CheckComponentsForVisiblePropertiesRecursively(Child, PropertySelectionMap, bHasVisibleComponents); if (bHasVisibleComponents) { break; } } } } }
674 Вызывает check(InHierarchy.IsValid())
676 Объявляет — USceneComponent* CurrentComponent = InHierarchy.Pin()->Component.Get();
678 Вызывает check(CurrentComponent)
680 Объявляет — bool bShouldCreateComponentRow = false;
683 Вызывает Local::CheckComponentsForVisiblePropertiesRecursively(InHierarchy, PropertySelectionMap, bShouldCreateComponentRow)
685 Если (bShouldCreateComponentRow)
687   Если (ensureAlwaysMsgf(CurrentComponent, TEXT("%hs: CurrentComponent was nullptr. Please check the InHierarchy for valid component."), __FUNCTION__))
690     Объявляет — const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(CurrentComponent).GetPropertySelection();
692     Объявляет — const TArray<TFieldPath<FProperty>>& PropertiesThatPassFilter = PropertySelection ? PropertySelection->GetSelectedLeafProperties() : TArray<TFieldPath<FProperty>>();
695     Объявляет — const TWeakPtr<FLevelSnapshotsEditorResultsRow>& ComponentPropertyAsRow = FindComponentCounterpartAndBuildRow( CurrentComponent, InCounterpartComponents, PropertyEditorModule, PropertySelectionMap, PropertiesThatPassFilter, InDirectParentRow, InResultsView);
700     Если (ensureAlwaysMsgf(ComponentPropertyAsRow.IsValid(), TEXT("%hs: ComponentPropertyAsRow for component '%s' was not valid but code path should not return null value."), __FUNCTION__, *CurrentComponent->GetName()))
704       Перебор — for (const TSharedRef<FComponentHierarchy>& ChildHierarchy : InHierarchy.Pin()->DirectChildren)
706         Вызывает BuildNestedSceneComponentRowsRecursively( ChildHierarchy, InCounterpartComponents, PropertyEditorModule, PropertySelectionMap, ComponentPropertyAsRow, InResultsView)
```

<a id="sym-885139"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively::Local::CheckComponentsForVisiblePropertiesRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 651 · function

```
void FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively::Local::CheckComponentsForVisiblePropertiesRecursively(const TWeakPtr<FComponentHierarchy> & InHierarchy,const FPropertySelectionMap & PropertySelectionMap,bool & bHasVisibleComponents)
```

AST · строки 651–671

```
653 Объявляет — USceneComponent* CurrentComponent = InHierarchy.Pin()->Component.Get();
655 Объявляет — const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(CurrentComponent).GetPropertySelection();
657 Записывает в bHasVisibleComponents значение PropertySelection ? true : false
659 Если (!bHasVisibleComponents)
661   Перебор — for (const TSharedRef<FComponentHierarchy>& Child : InHierarchy.Pin()->DirectChildren)
663     Вызывает CheckComponentsForVisiblePropertiesRecursively(Child, PropertySelectionMap, bHasVisibleComponents)
665     Если (bHasVisibleComponents)
667       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-885140"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildModifiedObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 716 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::BuildModifiedObjectRow(UObject * InWorldObject,UObject * InSnapshotObject,FPropertyEditorModule & PropertyEditorModule,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const FText & InDisplayNameOverride,TWeakPtr<FRowGeneratorInfo> WorldRowGeneratorInfoOverride,TWeakPtr<FRowGeneratorInfo> SnapshotRowGeneratorInfoOverride)
```

AST · строки 716–797

```
721 Вызывает check(InWorldObject)
724 Объявляет — FLevelSnapshotsEditorResultsRowPtr NewObjectGroup = MakeShared<FLevelSnapshotsEditorResultsRow>( InDisplayNameOverride.IsEmpty() ? FText::FromString(InWorldObject->GetName()) : InDisplayNameOverride, InWorldObject->IsA(UActorComponent::StaticClass()) ? FLevelSnapshotsEditorResultsRow::ModifiedComponentGroup : FLevelSnapshotsEditorResultsRow::SubObjectGroup, InDirectParentRow.IsValid() ? InDirectParentRow.Pin()->GenerateChildWidgetCheckedStateBasedOnParent() : ECheckBoxState::Checked, InResultsView, InDirectParentRow);
731 Объявляет — TWeakPtr<FRowGeneratorInfo> WorldRowGeneratorInfo = WorldRowGeneratorInfoOverride;
733 Если (!WorldRowGeneratorInfo.IsValid())
735   Записывает в WorldRowGeneratorInfo значение InResultsView.Pin()->RegisterRowGenerator(NewObjectGroup, ObjectType_World, PropertyEditorModule)
737   Вызывает WorldRowGeneratorInfo.Pin()->GetGeneratorObject().Pin()->SetObjects({ InWorldObject })
740 Объявляет — TWeakPtr<FRowGeneratorInfo> SnapshotRowGeneratorInfo;
742 Если (InSnapshotObject)
744   Записывает в SnapshotRowGeneratorInfo значение SnapshotRowGeneratorInfoOverride
746   Если (!SnapshotRowGeneratorInfo.IsValid())
748     Записывает в SnapshotRowGeneratorInfo значение InResultsView.Pin()->RegisterRowGenerator(NewObjectGroup, ObjectType_Snapshot, PropertyEditorModule)
750     Вызывает SnapshotRowGeneratorInfo.Pin()->GetGeneratorObject().Pin()->SetObjects({ InSnapshotObject })
754 Вызывает NewObjectGroup->InitObjectRow(InSnapshotObject, InWorldObject,SnapshotRowGeneratorInfo, WorldRowGeneratorInfo)
756 Вызывает UE_LOGF(LogLevelSnapshots, Log, "About to loop over properties for object named %ls", *InWorldObject->GetName())
758 Объявляет — TArray<TFieldPath<FProperty>> PropertyRowsGenerated = LoopOverProperties(SnapshotRowGeneratorInfo, WorldRowGeneratorInfo, NewObjectGroup, PropertySelectionMap, PropertiesThatPassFilter, InResultsView);
762 Если (PropertyRowsGenerated.Num() == 0)
765   Если (WorldRowGeneratorInfoOverride.IsValid() || SnapshotRowGeneratorInfoOverride.IsValid())
767     Записывает в WorldRowGeneratorInfo значение InResultsView.Pin()->RegisterRowGenerator(NewObjectGroup, ObjectType_World, PropertyEditorModule)
769     Вызывает WorldRowGeneratorInfo.Pin()->GetGeneratorObject().Pin()->SetObjects({ InWorldObject })
771     Если (InSnapshotObject)
773       Записывает в SnapshotRowGeneratorInfo значение InResultsView.Pin()->RegisterRowGenerator(NewObjectGroup, ObjectType_Snapshot, PropertyEditorModule)
775       Вызывает SnapshotRowGeneratorInfo.Pin()->GetGeneratorObject().Pin()->SetObjects({ InSnapshotObject })
778     Записывает в PropertyRowsGenerated значение LoopOverProperties(SnapshotRowGeneratorInfo, WorldRowGeneratorInfo, NewObjectGroup, PropertySelectionMap, PropertiesThatPassFilter, InResultsView)
785 Перебор — for (TFieldPath<FProperty> FieldPath : PropertiesThatPassFilter)
787   Если (!PropertyRowsGenerated.Contains(FieldPath))
789     Вызывает LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator( FieldPath, InSnapshotObject, InWorldObject, InResultsView, NewObjectGroup)
794 Вызывает InDirectParentRow.Pin()->InsertChildRowAtIndex(NewObjectGroup)
796 Возвращает NewObjectGroup
```

<a id="sym-885141"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForAddedObjectsToRemove

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 799 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForAddedObjectsToRemove(UObject * InAddedObject,const TSharedRef<FLevelSnapshotsEditorResultsRow> InDirectParentRow,const TSharedRef<SLevelSnapshotsEditorResults> InResultsView)
```

AST · строки 799–814

```
802 Вызывает check(InAddedObject)
805 Объявляет — FLevelSnapshotsEditorResultsRowPtr NewObjectGroup = MakeShared<FLevelSnapshotsEditorResultsRow>( FText::FromString(InAddedObject->GetName()), FLevelSnapshotsEditorResultsRow::AddedComponentToRemove, InDirectParentRow->GetWidgetCheckedState(), InResultsView, InDirectParentRow);
809 Вызывает NewObjectGroup->InitAddedObjectRow(InAddedObject)
811 Вызывает InDirectParentRow->InsertChildRowAtIndex(NewObjectGroup)
813 Возвращает NewObjectGroup
```

<a id="sym-885142"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForRemovedObjectsToAdd

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 816 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForRemovedObjectsToAdd(UObject * InRemovedObject,const TSharedRef<FLevelSnapshotsEditorResultsRow> InDirectParentRow,const TSharedRef<SLevelSnapshotsEditorResults> InResultsView)
```

AST · строки 816–832

```
820 Вызывает check(InRemovedObject)
823 Объявляет — FLevelSnapshotsEditorResultsRowPtr NewObjectGroup = MakeShared<FLevelSnapshotsEditorResultsRow>( FText::FromString(InRemovedObject->GetName()), FLevelSnapshotsEditorResultsRow::RemovedComponentToAdd, InDirectParentRow->GetWidgetCheckedState(), InResultsView, InDirectParentRow);
827 Вызывает NewObjectGroup->InitRemovedObjectRow(InRemovedObject)
829 Вызывает InDirectParentRow->InsertChildRowAtIndex(NewObjectGroup)
831 Возвращает NewObjectGroup
```

<a id="sym-885143"></a>

## FLevelSnapshotsEditorResultsHelpers::FindComponentCounterpartAndBuildRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.cpp, строка 834 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::FindComponentCounterpartAndBuildRow(UActorComponent * InWorldObject,const TSet<UActorComponent * > & InCounterpartObjects,FPropertyEditorModule & PropertyEditorModule,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView)
```

AST · строки 834–852

```
839 Вызывает check(InWorldObject)
841 Объявляет — UObject* CounterpartObject = FindCounterpartComponent(InWorldObject, InCounterpartObjects);
844 Если (CounterpartObject)
846   Возвращает BuildModifiedObjectRow( InWorldObject, CounterpartObject, PropertyEditorModule, PropertySelectionMap, PropertiesThatPassFilter, InDirectParentRow, InResultsView)
851 Возвращает nullptr
```

<a id="sym-885144"></a>

## FComponentHierarchy::FComponentHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 9 · function

```
FComponentHierarchy::FComponentHierarchy(USceneComponent * InComponent)
```

AST · строки 9–10

```
10 Инициализирует — : Component(InComponent)
10 Пустое тело функции.
```

<a id="sym-885145"></a>

## FLevelSnapshotsEditorResultsHelpers::LoopOverProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 18 · prototype

```
TArray<TFieldPath<FProperty>> FLevelSnapshotsEditorResultsHelpers::LoopOverProperties(const TWeakPtr<FRowGeneratorInfo> & InSnapshotRowGeneratorInfo,const TWeakPtr<FRowGeneratorInfo> & InWorldRowGeneratorInfo,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView)
```

[Разбор связанной реализации](symbols-0886.md#sym-885123)

<a id="sym-885146"></a>

## FLevelSnapshotsEditorResultsHelpers::LoopOverHandleHierarchiesAndCreateRowHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 24 · prototype

```
void FLevelSnapshotsEditorResultsHelpers::LoopOverHandleHierarchiesAndCreateRowHierarchy(ELevelSnapshotsObjectType InputType,const TWeakPtr<FPropertyHandleHierarchy> & InputHierarchy,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,TArray<TFieldPath<FProperty>> & PropertyRowsGenerated,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const TWeakPtr<FPropertyHandleHierarchy> & InHierarchyToSearchForCounterparts=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885124)

Комментарий исходника

```
Do not pass in the base hierarchy, only children of the base hierarchy.
```

<a id="sym-885147"></a>

## FLevelSnapshotsEditorResultsHelpers::FindCorrespondingHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 30 · prototype

```
TWeakPtr<FPropertyHandleHierarchy> FLevelSnapshotsEditorResultsHelpers::FindCorrespondingHandle(const FLevelSnapshotPropertyChain & InPropertyChain,const FText & InDisplayName,const TWeakPtr<FPropertyHandleHierarchy> & HierarchyToSearch,bool & bFoundMatch)
```

[Разбор связанной реализации](symbols-0886.md#sym-885126)

Комментарий исходника

```
Finds a hierarchy entry recursively
```

<a id="sym-885148"></a>

## FLevelSnapshotsEditorResultsHelpers::CreatePropertyHandleHierarchyChildrenRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 34 · prototype

```
void FLevelSnapshotsEditorResultsHelpers::CreatePropertyHandleHierarchyChildrenRecursively(const TSharedRef<IDetailTreeNode> & InNode,const TWeakPtr<FPropertyHandleHierarchy> & InParentHierarchy,const TWeakObjectPtr<UObject> InContainingObject)
```

[Разбор связанной реализации](symbols-0886.md#sym-885127)

Комментарий исходника

```
A helper function called by BuildPropertyHandleHierarchy
```

<a id="sym-885149"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildPropertyHandleHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 38 · prototype

```
TSharedPtr<FPropertyHandleHierarchy> FLevelSnapshotsEditorResultsHelpers::BuildPropertyHandleHierarchy(const TWeakPtr<FRowGeneratorInfo> & InRowGenerator)
```

[Разбор связанной реализации](symbols-0886.md#sym-885128)

Комментарий исходника

```
Creates a node tree of all property handles created by PRG. The first node is a dummy node to contain all children.
```

<a id="sym-885150"></a>

## FLevelSnapshotsEditorResultsHelpers::FindCounterpartComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 40 · prototype

```
UObject * FLevelSnapshotsEditorResultsHelpers::FindCounterpartComponent(const UActorComponent * SubObjectToMatch,const TSet<UActorComponent * > & InCounterpartSubObjects)
```

[Разбор связанной реализации](symbols-0886.md#sym-885129)

<a id="sym-885151"></a>

## FLevelSnapshotsEditorResultsHelpers::IsInstancedActorComponentDesirableForComponentArray

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 49 · prototype

```
bool FLevelSnapshotsEditorResultsHelpers::IsInstancedActorComponentDesirableForComponentArray(UActorComponent * ActorComponent,const bool bHideConstructionScriptComponentsInDetailsView=true)
```

[Разбор связанной реализации](symbols-0886.md#sym-885131)

Комментарий исходника

```
Determines whether the specified ActorComponent is an instanced actor component and whether or not it is desirable
for the Level Snapshots process based on its creation method, this function's parameters and editor settings.
@param ActorComponent The ActorComponent to check.
@param bHideConstructionScriptComponentsInDetailsView Whether to hide construction script components in the details view. Default is true.
@return true if the ActorComponent should be added to a given Level Snapshots component array, false otherwise.
```

<a id="sym-885152"></a>

## FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 57 · prototype

```
TSet<UActorComponent * > FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings(const TSet<UActorComponent * > & UnfilteredActorComponentList)
```

[Разбор связанной реализации](symbols-0886.md#sym-885132)

Комментарий исходника

```
Filters out invalid and instanced actor components based on editor settings.
@param UnfilteredActorComponentList The unfiltered list of actor components.
@return The filtered set of actor components.
```

<a id="sym-885153"></a>

## FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 64 · prototype

```
TSet<UActorComponent * > FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings(const TSet<TWeakObjectPtr<UActorComponent>> & UnfilteredActorComponentList)
```

[Разбор связанной реализации](symbols-0886.md#sym-885133)

Комментарий исходника

```
Filters out invalid and instanced actor components based on editor settings.
@param UnfilteredActorComponentList The unfiltered list of actor components.
@return The filtered set of actor components.
```

<a id="sym-885154"></a>

## FLevelSnapshotsEditorResultsHelpers::CreateNewHierarchyStructInLoop

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 66 · prototype

```
int32 FLevelSnapshotsEditorResultsHelpers::CreateNewHierarchyStructInLoop(const AActor * InActor,USceneComponent * SceneComponent,TArray<TWeakPtr<FComponentHierarchy>> & AllHierarchies)
```

[Разбор связанной реализации](symbols-0886.md#sym-885134)

<a id="sym-885155"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 69 · prototype

```
TSharedRef<FComponentHierarchy> FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy(const AActor * InActor,TSet<UActorComponent * > & OutNonSceneComponents)
```

[Разбор связанной реализации](symbols-0886.md#sym-885136)

Комментарий исходника

```
Creates a node tree of all scene components in an actor. Only scene components can have children. Non-scene actor components do not
```

<a id="sym-885156"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 71 · prototype

```
void FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively(const TWeakPtr<FComponentHierarchy> & InHierarchy,const TSet<UActorComponent * > & InCounterpartComponents,FPropertyEditorModule & PropertyEditorModule,FPropertySelectionMap & PropertySelectionMap,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView)
```

[Разбор связанной реализации](symbols-0886.md#sym-885138)

<a id="sym-885157"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildModifiedObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 76 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::BuildModifiedObjectRow(UObject * InWorldObject,UObject * InSnapshotObject,FPropertyEditorModule & PropertyEditorModule,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const FText & InDisplayNameOverride=FText::GetEmpty (),TWeakPtr<FRowGeneratorInfo> WorldRowGeneratorInfoOverride=nullptr,TWeakPtr<FRowGeneratorInfo> SnapshotRowGeneratorInfoOverride=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885140)

Комментарий исходника

```
ForSubobjects and components with a known pairing. If RowGeneratorInfo pointers are not specified, ones will be created using the input objects.
```

<a id="sym-885158"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForAddedObjectsToRemove

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 82 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForAddedObjectsToRemove(UObject * InAddedObject,const TSharedRef<FLevelSnapshotsEditorResultsRow> InDirectParentRow,const TSharedRef<SLevelSnapshotsEditorResults> InResultsView)
```

[Разбор связанной реализации](symbols-0886.md#sym-885141)

<a id="sym-885159"></a>

## FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForRemovedObjectsToAdd

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 85 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForRemovedObjectsToAdd(UObject * InRemovedObject,const TSharedRef<FLevelSnapshotsEditorResultsRow> InDirectParentRow,const TSharedRef<SLevelSnapshotsEditorResults> InResultsView)
```

[Разбор связанной реализации](symbols-0886.md#sym-885142)

<a id="sym-885160"></a>

## FLevelSnapshotsEditorResultsHelpers::FindComponentCounterpartAndBuildRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsHelpers.h, строка 89 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsHelpers::FindComponentCounterpartAndBuildRow(UActorComponent * InWorldObject,const TSet<UActorComponent * > & InCounterpartObjects,FPropertyEditorModule & PropertyEditorModule,FPropertySelectionMap & PropertySelectionMap,const TArray<TFieldPath<FProperty>> & PropertiesThatPassFilter,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView)
```

[Разбор связанной реализации](symbols-0886.md#sym-885143)

Комментарий исходника

```
For components without a known pairing
```

<a id="sym-885161"></a>

## FRowGeneratorInfo::GetGeneratorObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 22 · function

```
TWeakPtr<IPropertyRowGenerator> FRowGeneratorInfo::GetGeneratorObject() const
```

AST · строки 22–25

```
24 Возвращает GeneratorObject
```

<a id="sym-885162"></a>

## FRowGeneratorInfo::FlushReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 27 · function

```
void FRowGeneratorInfo::FlushReferences()
```

Передаёт управление GeneratorObject.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает GeneratorObject.Reset()
```

<a id="sym-885163"></a>

## FPropertyHandleHierarchy::FPropertyHandleHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 32 · function

```
FPropertyHandleHierarchy::FPropertyHandleHierarchy(const TSharedPtr<IDetailTreeNode> & InNode,const TSharedPtr<IPropertyHandle> & InHandle,const TWeakObjectPtr<UObject> InContainingObject)
```

AST · строки 32–70

```
34 Инициализирует — : Node(InNode) , Handle(InHandle) , ContainingObject(InContainingObject)
38 Если (Handle.IsValid() && ContainingObject.IsValid())
40   Записывает в DisplayName значение Handle->GetPropertyDisplayName()
43   Если (const TSharedPtr<IPropertyHandle> KeyHandle = Handle->GetKeyHandle())
45     Объявляет — FString OutValue;
46     Вызывает KeyHandle->GetValueAsFormattedString(OutValue)
47     Записывает в DisplayName значение FText::FromString("Key: " + OutValue)
50   Если (const FProperty* Property = Handle->GetProperty())
52     Объявляет — UObject* Object = ContainingObject.Get();
53     Вызывает check(Object)
55     Объявляет — UStruct* IterableStruct;
57     Если (UScriptStruct* AsScriptStruct = Cast<UScriptStruct>(Object))
59       Записывает в IterableStruct значение AsScriptStruct
61     Иначе
63       Записывает в IterableStruct значение Object->GetClass()
65     Вызывает check(IterableStruct)
67     Записывает в PropertyChain значение FLevelSnapshotPropertyChain::FindPathToProperty(Property, IterableStruct)
```

<a id="sym-885164"></a>

## FLevelSnapshotsEditorResultsRow::~FLevelSnapshotsEditorResultsRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 72 · function

```
FLevelSnapshotsEditorResultsRow::~FLevelSnapshotsEditorResultsRow()
```

Передаёт управление FlushReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает FlushReferences()
```

<a id="sym-885165"></a>

## FLevelSnapshotsEditorResultsRow::FlushReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 77 · function

```
void FLevelSnapshotsEditorResultsRow::FlushReferences()
```

AST · строки 77–110

```
79 Если (ChildRows.Num())
81   Вызывает ChildRows.Empty()
84 Если (HeaderColumns.Num())
86   Вызывает HeaderColumns.Empty()
89 Если (SnapshotObject.IsValid())
91   Вызывает SnapshotObject.Reset()
93 Если (WorldObject.IsValid())
95   Вызывает WorldObject.Reset()
97 Если (ResultsViewPtr.IsValid())
99   Вызывает ResultsViewPtr.Reset()
102 Если (SnapshotPropertyHandleHierarchy.IsValid())
104   Записывает в SnapshotPropertyHandleHierarchy значение nullptr
106 Если (WorldPropertyHandleHierarchy.IsValid())
108   Записывает в WorldPropertyHandleHierarchy значение nullptr
```

<a id="sym-885166"></a>

## FLevelSnapshotsEditorResultsRow::FLevelSnapshotsEditorResultsRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 112 · function

```
FLevelSnapshotsEditorResultsRow::FLevelSnapshotsEditorResultsRow(const FText InDisplayName,const ELevelSnapshotsEditorResultsRowType InRowType,const ECheckBoxState StartingWidgetCheckboxState,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow)
```

AST · строки 112–126

```
118 Инициализирует — : RowType(InRowType) , DisplayName(InDisplayName) , Tooltip(DisplayName) , DirectParentRow(InDirectParentRow) , ResultsViewPtr(InResultsView)
124 Вызывает check(ResultsViewPtr.IsValid())
125 Вызывает SetWidgetCheckedState(StartingWidgetCheckboxState)
```

<a id="sym-885167"></a>

## FLevelSnapshotsEditorResultsRow::InitHeaderRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 128 · function

```
void FLevelSnapshotsEditorResultsRow::InitHeaderRow(const ELevelSnapshotsEditorResultsTreeViewHeaderType InHeaderType,const TArray<FText> & InColumns)
```

AST · строки 128–138

```
131 Записывает в HeaderType значение InHeaderType
132 Записывает в HeaderColumns значение InColumns
135 Записывает в bDoesRowMatchSearchTerms значение false
137 Вызывает ApplyRowStateMemoryIfAvailable()
```

<a id="sym-885168"></a>

## FLevelSnapshotsEditorResultsRow::InitAddedActorRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 140 · function

```
void FLevelSnapshotsEditorResultsRow::InitAddedActorRow(AActor * InAddedActor)
```

AST · строки 140–146

```
142 Записывает в WorldObject значение InAddedActor
144 Вызывает ApplyRowStateMemoryIfAvailable()
145 Вызывает InitTooltipWithObject(InAddedActor)
```

<a id="sym-885169"></a>

## FLevelSnapshotsEditorResultsRow::InitRemovedActorRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 148 · function

```
void FLevelSnapshotsEditorResultsRow::InitRemovedActorRow(const FSoftObjectPath & InRemovedActorPath)
```

AST · строки 148–154

```
150 Записывает в RemovedActorPath значение InRemovedActorPath
152 Вызывает ApplyRowStateMemoryIfAvailable()
153 Вызывает InitTooltipWithObject(InRemovedActorPath)
```

<a id="sym-885170"></a>

## FLevelSnapshotsEditorResultsRow::InitAddedObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 156 · function

```
void FLevelSnapshotsEditorResultsRow::InitAddedObjectRow(UObject * InAddedObjectToRemove)
```

AST · строки 156–162

```
158 Записывает в WorldObject значение InAddedObjectToRemove
160 Вызывает ApplyRowStateMemoryIfAvailable()
161 Вызывает InitTooltipWithObject(InAddedObjectToRemove)
```

<a id="sym-885171"></a>

## FLevelSnapshotsEditorResultsRow::InitRemovedObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 164 · function

```
void FLevelSnapshotsEditorResultsRow::InitRemovedObjectRow(UObject * InRemovedObjectToAdd)
```

AST · строки 164–170

```
166 Записывает в WorldObject значение InRemovedObjectToAdd
168 Вызывает ApplyRowStateMemoryIfAvailable()
169 Вызывает InitTooltipWithObject(InRemovedObjectToAdd)
```

<a id="sym-885172"></a>

## FLevelSnapshotsEditorResultsRow::InitActorRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 172 · function

```
void FLevelSnapshotsEditorResultsRow::InitActorRow(AActor * InSnapshotActor,AActor * InWorldActor)
```

AST · строки 172–180

```
175 Записывает в SnapshotObject значение InSnapshotActor
176 Записывает в WorldObject значение InWorldActor
178 Вызывает ApplyRowStateMemoryIfAvailable()
179 Вызывает InitTooltipWithObject(InWorldActor)
```

<a id="sym-885173"></a>

## FLevelSnapshotsEditorResultsRow::InitObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 182 · function

```
void FLevelSnapshotsEditorResultsRow::InitObjectRow(UObject * InSnapshotObject,UObject * InWorldObject,const TWeakPtr<FRowGeneratorInfo> & InSnapshotRowGenerator,const TWeakPtr<FRowGeneratorInfo> & InWorldRowGenerator)
```

AST · строки 182–193

```
187 Записывает в SnapshotObject значение InSnapshotObject
188 Записывает в WorldObject значение InWorldObject
189 Записывает в SnapshotRowGeneratorInfo значение InSnapshotRowGenerator
190 Записывает в WorldRowGeneratorInfo значение InWorldRowGenerator
192 Вызывает ApplyRowStateMemoryIfAvailable()
```

<a id="sym-885174"></a>

## FLevelSnapshotsEditorResultsRow::InitPropertyRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 195 · function

```
void FLevelSnapshotsEditorResultsRow::InitPropertyRow(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InContainingObjectGroup,const TSharedPtr<FPropertyHandleHierarchy> & InSnapshotHierarchy,const TSharedPtr<FPropertyHandleHierarchy> & InWorldHandleHierarchy,const bool bNewIsCounterpartValueSame)
```

AST · строки 195–206

```
200 Записывает в ContainingObjectGroup значение InContainingObjectGroup
201 Записывает в SnapshotPropertyHandleHierarchy значение InSnapshotHierarchy
202 Записывает в WorldPropertyHandleHierarchy значение InWorldHandleHierarchy
203 Записывает в bIsCounterpartValueSame значение bNewIsCounterpartValueSame
205 Вызывает ApplyRowStateMemoryIfAvailable()
```

<a id="sym-885175"></a>

## FLevelSnapshotsEditorResultsRow::InitPropertyRowWithCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 208 · function

```
void FLevelSnapshotsEditorResultsRow::InitPropertyRowWithCustomWidget(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InContainingObjectGroup,FProperty * InProperty,const TSharedPtr<SWidget> InSnapshotCustomWidget,const TSharedPtr<SWidget> InWorldCustomWidget)
```

AST · строки 208–218

```
212 Записывает в ContainingObjectGroup значение InContainingObjectGroup
213 Записывает в RepresentedProperty значение InProperty
214 Записывает в SnapshotPropertyCustomWidget значение InSnapshotCustomWidget
215 Записывает в WorldPropertyCustomWidget значение InWorldCustomWidget
217 Вызывает ApplyRowStateMemoryIfAvailable()
```

<a id="sym-885176"></a>

## FLevelSnapshotsEditorResultsRow::ApplyRowStateMemoryIfAvailable

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 220 · function

```
void FLevelSnapshotsEditorResultsRow::ApplyRowStateMemoryIfAvailable()
```

AST · строки 220–237

```
222 Объявляет — FLevelSnapshotsEditorResultsRowStateMemory RowStateMemory;
223 Объявляет — const TSharedPtr<SLevelSnapshotsEditorResults>& ResultsPinned = ResultsViewPtr.Pin();
225 Если (ResultsPinned->FindRowStateMemoryByPath(GetOrGenerateRowPath(), RowStateMemory))
227   Если (DoesRowRepresentGroup())
229     Если (RowStateMemory.bIsExpanded)
231       Вызывает ResultsPinned->SetTreeViewItemExpanded(SharedThis(this), true)
235   Вызывает SetWidgetCheckedState(RowStateMemory.WidgetCheckedState)
```

<a id="sym-885177"></a>

## FLevelSnapshotsEditorResultsRow::GetOrGenerateRowPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 239 · function

```
const FString & FLevelSnapshotsEditorResultsRow::GetOrGenerateRowPath()
```

Границы Ctags · строки 239–252

```
241 Если (RowPath.IsEmpty())
243   Записывает в RowPath значение GetDisplayName().ToString()
245   Если (DirectParentRow.IsValid())
247     Записывает в RowPath значение DirectParentRow.Pin()->GetOrGenerateRowPath() + "." + RowPath
251 Возвращает RowPath
```

<a id="sym-885178"></a>

## FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 254 · function

```
void FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren(FPropertySelectionMap & PropertySelectionMap)
```

AST · строки 254–431

```
256 Вызывает check(ResultsViewPtr.IsValid())
257 Вызывает check(WorldObject.IsValid())
258 Вызывает check(SnapshotObject.IsValid())
260 Вызывает ChildRows.Empty()
262 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
264 Объявляет — AActor* SnapshotActorLocal = Cast<AActor>(SnapshotObject.Get());
265 Записывает в SnapshotRowGeneratorInfo значение ResultsViewPtr.Pin()->RegisterRowGenerator(SharedThis(this), ObjectType_Snapshot, PropertyEditorModule)
266 Вызывает SnapshotRowGeneratorInfo.Pin()->GetGeneratorObject().Pin()->SetObjects({ SnapshotObject.Get() })
268 Объявляет — AActor* WorldActorLocal = Cast<AActor>(WorldObject.Get());
269 Записывает в WorldRowGeneratorInfo значение ResultsViewPtr.Pin()->RegisterRowGenerator(SharedThis(this), ObjectType_World, PropertyEditorModule)
270 Вызывает WorldRowGeneratorInfo.Pin()->GetGeneratorObject().Pin()->SetObjects({ WorldObject.Get() })
273 Объявляет — const UE::LevelSnapshots::FAddedAndRemovedComponentInfo* AddedAndRemovedComponents = PropertySelectionMap.GetObjectSelection(WorldActorLocal).GetComponentSelection();
275 Объявляет — TSet<UActorComponent*> WorldComponentsToRemove;
276 Объявляет — TSet<UActorComponent*> SnapshotComponentsToAdd;
277 Если (AddedAndRemovedComponents)
279   Записывает в WorldComponentsToRemove значение FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings( AddedAndRemovedComponents->EditorWorldComponentsToRemove)
283   Записывает в SnapshotComponentsToAdd значение FLevelSnapshotsEditorResultsHelpers::FilterOutActorComponentsBasedOnEditorSettings( AddedAndRemovedComponents->SnapshotComponentsToAdd)
289 Объявляет — TSet<UActorComponent*> WorldActorNonSceneComponents;
290 Объявляет — const TSharedRef<FComponentHierarchy> WorldComponentHierarchy = FLevelSnapshotsEditorResultsHelpers::BuildComponentHierarchy(WorldActorLocal, WorldActorNonSceneComponents);
294 Записывает в WorldActorNonSceneComponents значение WorldActorNonSceneComponents.Difference(WorldComponentsToRemove)
297 Объявляет — TSet<UActorComponent*> SnapshotComponents;
299 Если (SnapshotActorLocal)
301   Записывает в SnapshotComponents значение SnapshotActorLocal->GetComponents()
305 Перебор — for (UActorComponent* WorldComponent : WorldActorNonSceneComponents)
307   Если (WorldComponent)
309     Если (const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(WorldComponent).GetPropertySelection())
312       Если (PropertySelection->GetSelectedLeafProperties().Num())
314         Вызывает FLevelSnapshotsEditorResultsHelpers::FindComponentCounterpartAndBuildRow(WorldComponent, SnapshotComponents, PropertyEditorModule, PropertySelectionMap, PropertySelection->GetSelectedLeafProperties(), SharedThis(this), ResultsViewPtr)
322 Перебор — for (UActorComponent* AddedComponentToRemove : WorldComponentsToRemove)
324   Если (AddedComponentToRemove)
326     Вызывает FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForAddedObjectsToRemove(AddedComponentToRemove, SharedThis(this), ResultsViewPtr.Pin().ToSharedRef())
331 Перебор — for (UActorComponent* RemovedComponentToAdd : SnapshotComponentsToAdd)
333   Если (RemovedComponentToAdd)
335     Вызывает FLevelSnapshotsEditorResultsHelpers::BuildObjectRowForRemovedObjectsToAdd(RemovedComponentToAdd, SharedThis(this), ResultsViewPtr.Pin().ToSharedRef())
340 Объявляет — const TSharedPtr<SLevelSnapshotsEditorResults> ResultsViewPin = ResultsViewPtr.Pin();
341 Объявляет — ULevelSnapshot* ActiveSnapshot = ResultsViewPin && ResultsViewPin->GetEditorDataPtr()->GetActiveSnapshot() ? ResultsViewPtr.Pin()->GetEditorDataPtr()->GetActiveSnapshot() : nullptr;
345 Объявляет — const TFunction<void(UObject* UnmatchedSnapshotSubobject)> HandleUnmatchedCustomSnapshotSubobject = [](UObject* UnmatchedCustomSnapshotSubobject) { // TODO: UnmatchedCustomSnapshotSubobject has no counterpart in the editor world. Display a row for it. // If the row is checked when the snapshot is applied, call FPropertySelectionMap::AddCustomEditorSubobjectToRecreate };
351 Объявляет — TMap<UObject*, UObject*> WorldToSnapshotCustomSubobjects;
352 Объявляет — const TFunction<void(UObject* SnapshotSubobject, UObject* EditorWorldSubobject)> HandleMatchedCustomSubobjectPair = [&WorldToSnapshotCustomSubobjects, ActiveSnapshot, &HandleMatchedCustomSubobjectPair, &HandleUnmatchedCustomSnapshotSubobject](UObject* SnapshotSubobject, UObject* EditorWorldSubobject) { check(EditorWorldSubobject); check(SnapshotSubobject); WorldToSnapshotCustomSubobjects.Add(EditorWorldSubobject, SnapshotSubobject); ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair(ActiveSnapshot, SnapshotSubobject, EditorWorldSubobject, HandleMatchedCustomSubobjectPair, HandleUnmatchedCustomSnapshotSubobject); };
361 Если (ActiveSnapshot)
363   Вызывает ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair(ActiveSnapshot, SnapshotActorLocal, WorldActorLocal, HandleMatchedCustomSubobjectPair, HandleUnmatchedCustomSnapshotSubobject)
366 Перебор — for (const TPair<UObject*, UObject*> CustomSubObjectPair : WorldToSnapshotCustomSubobjects)
368   Если (CustomSubObjectPair.Key && CustomSubObjectPair.Value)
370     Если (const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(CustomSubObjectPair.Key).GetPropertySelection())
373       Если (PropertySelection->GetSelectedLeafProperties().Num())
376         Вызывает FLevelSnapshotsEditorResultsHelpers::BuildModifiedObjectRow(CustomSubObjectPair.Key, CustomSubObjectPair.Value, PropertyEditorModule, PropertySelectionMap, PropertySelection->GetSelectedLeafProperties(), SharedThis(this), ResultsViewPtr, FText::GetEmpty(), WorldRowGeneratorInfo, SnapshotRowGeneratorInfo)
385 Если (WorldComponentHierarchy->Component != nullptr)
387   Вызывает FLevelSnapshotsEditorResultsHelpers::BuildNestedSceneComponentRowsRecursively(WorldComponentHierarchy, SnapshotComponents, PropertyEditorModule, PropertySelectionMap, SharedThis(this), ResultsViewPtr)
392 Если (const FPropertySelection* PropertySelection = PropertySelectionMap.GetObjectSelection(GetWorldObject()).GetPropertySelection())
394   Если (PropertySelection->GetSelectedLeafProperties().Num())
396     Вызывает UE_LOGF(LogLevelSnapshots, Log, "About to loop over properties for actor named %ls", *GetWorldObject()->GetName())
398     Объявляет — const TArray<TFieldPath<FProperty>>& PropertyRowsGenerated = FLevelSnapshotsEditorResultsHelpers::LoopOverProperties( SnapshotRowGeneratorInfo, WorldRowGeneratorInfo, SharedThis(this), PropertySelectionMap, PropertySelection->GetSelectedLeafProperties(), ResultsViewPtr);
403     Объявляет — const FName& ClassName = GetWorldObject()->GetClass()->GetFName();
404     Если (!LevelSnapshotsEditorCustomWidgetGenerator::IgnoredClassNames.Contains(ClassName))
407       Перебор — for (TFieldPath<FProperty> FieldPath : PropertySelection->GetSelectedLeafProperties())
409         Если (!PropertyRowsGenerated.Contains(FieldPath))
411           Вызывает LevelSnapshotsEditorCustomWidgetGenerator::CreateRowsForPropertiesNotHandledByPropertyRowGenerator( FieldPath, SnapshotActorLocal, WorldActorLocal, ResultsViewPtr, SharedThis(this))
419 Вызывает SetHasGeneratedChildren(true)
422 Вызывает SetCachedSearchTerms("")
425 Вызывает check(ResultsViewPtr.IsValid())
427 Если (const TSharedPtr<SLevelSnapshotsEditorResults>& PinnedResults = ResultsViewPtr.Pin())
429   Вызывает PinnedResults->ExecuteResultsViewSearchOnSpecifiedActors(PinnedResults->GetSearchStringFromSearchInputField(), { SharedThis(this) })
```

<a id="sym-885179"></a>

## FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren::__anon7ef851d30102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 346 · function

```
FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren::__anon7ef851d30102(UObject* UnmatchedCustomSnapshotSubobject)
```

Лямбда AST · строки 346–349

```
345 Захват лямбды — []
346 Пустое тело функции.
```

<a id="sym-885180"></a>

## FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren::__anon7ef851d30202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 353 · function

```
FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren::__anon7ef851d30202(UObject* SnapshotSubobject, UObject* EditorWorldSubobject)
```

Лямбда AST · строки 353–359

```
352 Захват лямбды — [&WorldToSnapshotCustomSubobjects, ActiveSnapshot, &HandleMatchedCustomSubobjectPair, &HandleUnmatchedCustomSnapshotSubobject]
354 Вызывает check(EditorWorldSubobject)
355 Вызывает check(SnapshotSubobject)
357 Вызывает WorldToSnapshotCustomSubobjects.Add(EditorWorldSubobject, SnapshotSubobject)
358 Вызывает ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair(ActiveSnapshot, SnapshotSubobject, EditorWorldSubobject, HandleMatchedCustomSubobjectPair, HandleUnmatchedCustomSnapshotSubobject)
```

<a id="sym-885181"></a>

## FLevelSnapshotsEditorResultsRow::DoesRowRepresentGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 433 · function

```
bool FLevelSnapshotsEditorResultsRow::DoesRowRepresentGroup() const
```

AST · строки 433–448

```
435 Объявляет — const TArray<ELevelSnapshotsEditorResultsRowType> GroupTypes = { TreeViewHeader, ModifiedActorGroup, ModifiedComponentGroup, SubObjectGroup, StructGroup, StructInMap, StructInSetOrArray, CollectionGroup };
447 Возвращает GroupTypes.Contains(GetRowType())
```

<a id="sym-885182"></a>

## FLevelSnapshotsEditorResultsRow::DoesRowRepresentObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 450 · function

```
bool FLevelSnapshotsEditorResultsRow::DoesRowRepresentObject() const
```

AST · строки 450–462

```
452 Объявляет — const TArray<ELevelSnapshotsEditorResultsRowType> GroupTypes = { ModifiedActorGroup, ModifiedComponentGroup, SubObjectGroup, AddedActorToRemove, RemovedActorToAdd };
461 Возвращает GroupTypes.Contains(GetRowType())
```

<a id="sym-885183"></a>

## FLevelSnapshotsEditorResultsRow::GetRowType

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 464 · function

```
FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType FLevelSnapshotsEditorResultsRow::GetRowType() const
```

AST · строки 464–467

```
466 Возвращает RowType
```

<a id="sym-885184"></a>

## FLevelSnapshotsEditorResultsRow::DetermineRowTypeFromProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 469 · function

```
FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType FLevelSnapshotsEditorResultsRow::DetermineRowTypeFromProperty(FProperty * InProperty,const bool bIsCustomized,const bool bHasChildProperties)
```

AST · строки 469–562

```
472 Если (!InProperty)
474   Возвращает None
477 Объявляет — ELevelSnapshotsEditorResultsRowType ReturnRowType = SingleProperty;
479 Если (bIsCustomized && !bHasChildProperties)
481   Возвращает ReturnRowType
484 Если (UE::LevelSnapshots::IsPropertyContainer(InProperty))
486   Если (UE::LevelSnapshots::IsPropertyCollection(InProperty))
488     Записывает в ReturnRowType значение CollectionGroup
490   Иначе
492     Записывает в ReturnRowType значение StructGroup
495     Если (UE::LevelSnapshots::IsPropertyInCollection(InProperty))
497       Записывает в ReturnRowType значение StructInSetOrArray
499       Если (UE::LevelSnapshots::IsPropertyInMap(InProperty))
501         Записывает в ReturnRowType значение StructInMap
508     Если (!bHasChildProperties)
510       Выбор ветви — switch (ReturnRowType)
512         Ветка StructGroup
515           Записывает в ReturnRowType значение SingleProperty
517           Если (UE::LevelSnapshots::IsPropertyInStruct(InProperty))
519             Записывает в ReturnRowType значение SinglePropertyInStruct
521           Выходит из ближайшего цикла или switch — break;
523         Ветка StructInSetOrArray
524           Записывает в ReturnRowType значение SinglePropertyInSetOrArray
525           Выходит из ближайшего цикла или switch — break;
527         Ветка StructInMap
528           Записывает в ReturnRowType значение SinglePropertyInMap
529           Выходит из ближайшего цикла или switch — break;
531         Ветка default
532           Вызывает checkNoEntry()
537 Иначе
537   Если (UE::LevelSnapshots::IsPropertyComponentOrSubobject(InProperty))
540     Записывает в ReturnRowType значение SubObjectGroup
542   Иначе
544     Если (UE::LevelSnapshots::IsPropertyInContainer(InProperty))
546       Если (UE::LevelSnapshots::IsPropertyInStruct(InProperty))
548         Записывает в ReturnRowType значение SinglePropertyInStruct
550       Иначе
550         Если (UE::LevelSnapshots::IsPropertyInMap(InProperty))
552           Записывает в ReturnRowType значение SinglePropertyInMap
554         Иначе
556           Записывает в ReturnRowType значение SinglePropertyInSetOrArray
561 Возвращает ReturnRowType
```

<a id="sym-885185"></a>

## FLevelSnapshotsEditorResultsRow::GetHeaderColumns

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 564 · function

```
const TArray<FText> & FLevelSnapshotsEditorResultsRow::GetHeaderColumns() const
```

Границы Ctags · строки 564–567

```
566 Возвращает HeaderColumns
```

<a id="sym-885186"></a>

## FLevelSnapshotsEditorResultsRow::GetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 569 · function

```
FText FLevelSnapshotsEditorResultsRow::GetDisplayName() const
```

AST · строки 569–577

```
571 Если (GetRowType() == TreeViewHeader && HeaderColumns.Num() > 0)
573   Возвращает HeaderColumns[0]
576 Возвращает DisplayName
```

<a id="sym-885187"></a>

## FLevelSnapshotsEditorResultsRow::GetIconBrush

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 579 · function

```
const FSlateBrush * FLevelSnapshotsEditorResultsRow::GetIconBrush() const
```

AST · строки 579–609

```
581 Если (RowType == ModifiedComponentGroup)
583   Объявляет — ELevelSnapshotsObjectType ObjectType;
584   Объявляет — UObject* RowObject = GetFirstValidObject(ObjectType);
586   Если (const UActorComponent* AsComponent = Cast<UActorComponent>(RowObject))
588     Возвращает FSlateIconFinder::FindIconBrushForClass(AsComponent->GetClass(), TEXT("SCS.Component"))
591 Иначе
591   Если (RowType == ModifiedActorGroup)
593     Объявляет — ELevelSnapshotsObjectType ObjectType;
594     Объявляет — UObject* RowObject = GetFirstValidObject(ObjectType);
596     Если (AActor* AsActor = Cast<AActor>(RowObject))
598       Объявляет — FName IconName = AsActor->GetCustomIconName();
599       Если (IconName == NAME_None)
601         Записывает в IconName значение AsActor->GetClass()->GetFName()
604       Возвращает FClassIconFinder::FindIconForActor(AsActor)
608 Возвращает nullptr
```

<a id="sym-885188"></a>

## FLevelSnapshotsEditorResultsRow::GetChildRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 611 · function

```
const TArray<FLevelSnapshotsEditorResultsRowPtr> & FLevelSnapshotsEditorResultsRow::GetChildRows() const
```

Границы Ctags · строки 611–614

```
613 Возвращает ChildRows
```

<a id="sym-885189"></a>

## FLevelSnapshotsEditorResultsRow::AddToChildRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 616 · function

```
void FLevelSnapshotsEditorResultsRow::AddToChildRows(const FLevelSnapshotsEditorResultsRowPtr & InRow)
```

Передаёт управление ChildRows.Add с аргументами InRow. Сам вызов записан как отдельная инструкция.

AST · строки 616–619

```
618 Вызывает ChildRows.Add(InRow)
```

<a id="sym-885190"></a>

## FLevelSnapshotsEditorResultsRow::InsertChildRowAtIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 621 · function

```
void FLevelSnapshotsEditorResultsRow::InsertChildRowAtIndex(const FLevelSnapshotsEditorResultsRowPtr & InRow,const int32 AtIndex)
```

Передаёт управление ChildRows.Insert с аргументами InRow, AtIndex. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает ChildRows.Insert(InRow, AtIndex)
```

<a id="sym-885191"></a>

## FLevelSnapshotsEditorResultsRow::GetIsTreeViewItemExpanded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 626 · function

```
bool FLevelSnapshotsEditorResultsRow::GetIsTreeViewItemExpanded() const
```

AST · строки 626–629

```
628 Возвращает DoesRowRepresentGroup() && bIsTreeViewItemExpanded
```

<a id="sym-885192"></a>

## FLevelSnapshotsEditorResultsRow::SetIsTreeViewItemExpanded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 631 · function

```
void FLevelSnapshotsEditorResultsRow::SetIsTreeViewItemExpanded(const bool bNewExpanded)
```

Выполняет присваивание bIsTreeViewItemExpanded из bNewExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 631–634

```
633 Записывает в bIsTreeViewItemExpanded значение bNewExpanded
```

<a id="sym-885193"></a>

## FLevelSnapshotsEditorResultsRow::GetShouldExpandAllChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 636 · function

```
bool FLevelSnapshotsEditorResultsRow::GetShouldExpandAllChildren() const
```

AST · строки 636–639

```
638 Возвращает bShouldExpandAllChildren
```

<a id="sym-885194"></a>

## FLevelSnapshotsEditorResultsRow::SetShouldExpandAllChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 641 · function

```
void FLevelSnapshotsEditorResultsRow::SetShouldExpandAllChildren(const bool bNewShouldExpandAllChildren)
```

Выполняет присваивание bShouldExpandAllChildren из bNewShouldExpandAllChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 641–644

```
643 Записывает в bShouldExpandAllChildren значение bNewShouldExpandAllChildren
```

<a id="sym-885195"></a>

## FLevelSnapshotsEditorResultsRow::GetChildDepth

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 646 · function

```
uint8 FLevelSnapshotsEditorResultsRow::GetChildDepth() const
```

AST · строки 646–649

```
648 Возвращает ChildDepth
```

<a id="sym-885196"></a>

## FLevelSnapshotsEditorResultsRow::SetChildDepth

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 651 · function

```
void FLevelSnapshotsEditorResultsRow::SetChildDepth(const uint8 InDepth)
```

Выполняет присваивание ChildDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 651–654

```
653 Записывает в ChildDepth значение InDepth
```

<a id="sym-885197"></a>

## FLevelSnapshotsEditorResultsRow::GetDirectParentRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 656 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsRow::GetDirectParentRow() const
```

AST · строки 656–659

```
658 Возвращает DirectParentRow
```

<a id="sym-885198"></a>

## FLevelSnapshotsEditorResultsRow::SetDirectParentRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 661 · function

```
void FLevelSnapshotsEditorResultsRow::SetDirectParentRow(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow)
```

Выполняет присваивание DirectParentRow из InDirectParentRow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 661–664

```
663 Записывает в DirectParentRow значение InDirectParentRow
```

<a id="sym-885199"></a>

## FLevelSnapshotsEditorResultsRow::GetParentRowAtTopOfHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 666 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsRow::GetParentRowAtTopOfHierarchy()
```

AST · строки 666–676

```
668 Объявляет — TWeakPtr<FLevelSnapshotsEditorResultsRow> TopOfHierarchy(SharedThis(this));
670 Цикл с условием — while (TopOfHierarchy.Pin()->GetDirectParentRow().IsValid())
672   Записывает в TopOfHierarchy значение TopOfHierarchy.Pin()->GetDirectParentRow()
675 Возвращает TopOfHierarchy
```

<a id="sym-885200"></a>

## FLevelSnapshotsEditorResultsRow::GetContainingObjectGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 678 · function

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsRow::GetContainingObjectGroup() const
```

AST · строки 678–681

```
680 Возвращает ContainingObjectGroup
```

<a id="sym-885201"></a>

## FLevelSnapshotsEditorResultsRow::GetHasGeneratedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 683 · function

```
bool FLevelSnapshotsEditorResultsRow::GetHasGeneratedChildren() const
```

AST · строки 683–686

```
685 Возвращает bHasGeneratedChildren
```

<a id="sym-885202"></a>

## FLevelSnapshotsEditorResultsRow::SetHasGeneratedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 688 · function

```
void FLevelSnapshotsEditorResultsRow::SetHasGeneratedChildren(const bool bNewGenerated)
```

Выполняет присваивание bHasGeneratedChildren из bNewGenerated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 688–691

```
690 Записывает в bHasGeneratedChildren значение bNewGenerated
```

<a id="sym-885203"></a>

## FLevelSnapshotsEditorResultsRow::MatchSearchTokensToSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 693 · function

```
bool FLevelSnapshotsEditorResultsRow::MatchSearchTokensToSearchTerms(const TArray<FString> InTokens,const bool bMatchAnyTokens)
```

AST · строки 693–730

```
695 Объявляет — bool bMatchFound = false;
697 Если (InTokens.Num() == 0)
699   Записывает в bMatchFound значение true
701 Иначе
703   Объявляет — const FString& SearchTerms = GetOrCacheSearchTerms();
705   Перебор — for (const FString& Token : InTokens)
707     Если (SearchTerms.Contains(Token))
709       Записывает в bMatchFound значение true
711       Если (bMatchAnyTokens)
713         Выходит из ближайшего цикла или switch — break;
716     Иначе
718       Если (!bMatchAnyTokens)
720         Записывает в bMatchFound значение false
721         Выходит из ближайшего цикла или switch — break;
727 Вызывает SetDoesRowMatchSearchTerms(bMatchFound)
729 Возвращает bMatchFound
```

<a id="sym-885204"></a>

## FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 732 · function

```
void FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes(const FString & SearchString) const
```

AST · строки 732–739

```
734 Объявляет — TArray<FString> Tokens;
736 Вызывает SearchString.ParseIntoArray(Tokens, TEXT(" "), true)
738 Вызывает ExecuteSearchOnChildNodes(Tokens)
```

<a id="sym-885205"></a>

## FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 741 · function

```
void FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes(const TArray<FString> & Tokens) const
```

AST · строки 741–768

```
743 Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : GetChildRows())
745   Если (!ensure(ChildRow.IsValid()))
747     Переходит к следующей итерации — continue;
750   Если (ChildRow->DoesRowRepresentGroup())
752     Если (ChildRow->MatchSearchTokensToSearchTerms(Tokens))
755       Вызывает ChildRow->ExecuteSearchOnChildNodes("")
757     Иначе
760       Вызывает ChildRow->ExecuteSearchOnChildNodes(Tokens)
763   Иначе
765     Вызывает ChildRow->MatchSearchTokensToSearchTerms(Tokens)
```

<a id="sym-885206"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 770 · function

```
UObject * FLevelSnapshotsEditorResultsRow::GetSnapshotObject() const
```

AST · строки 770–778

```
772 Если (SnapshotObject.IsValid())
774   Возвращает SnapshotObject.Get()
777 Возвращает nullptr
```

<a id="sym-885207"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 780 · function

```
UObject * FLevelSnapshotsEditorResultsRow::GetWorldObject() const
```

AST · строки 780–788

```
782 Если (WorldObject.IsValid())
784   Возвращает WorldObject.Get()
787 Возвращает nullptr
```

<a id="sym-885208"></a>

## FLevelSnapshotsEditorResultsRow::GetFirstValidObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 790 · function

```
UObject * FLevelSnapshotsEditorResultsRow::GetFirstValidObject(ELevelSnapshotsObjectType & ReturnedType) const
```

AST · строки 790–805

```
792 Если (UObject* WorldObjectLocal = GetWorldObject())
794   Записывает в ReturnedType значение ObjectType_World
795   Возвращает WorldObjectLocal
797 Иначе
797   Если (UObject* SnapshotActorLocal = GetSnapshotObject())
799     Записывает в ReturnedType значение ObjectType_Snapshot
800     Возвращает SnapshotActorLocal
803 Записывает в ReturnedType значение ObjectType_None
804 Возвращает nullptr
```

<a id="sym-885209"></a>

## FLevelSnapshotsEditorResultsRow::GetObjectPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 807 · function

```
FSoftObjectPath FLevelSnapshotsEditorResultsRow::GetObjectPath() const
```

AST · строки 807–819

```
809 Если (GetRowType() == RemovedActorToAdd)
811   Возвращает RemovedActorPath
813 Иначе
813   Если (GetWorldObject())
815     Возвращает FSoftObjectPath(GetWorldObject())
818 Возвращает nullptr
```

<a id="sym-885210"></a>

## FLevelSnapshotsEditorResultsRow::GetProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 821 · function

```
FProperty * FLevelSnapshotsEditorResultsRow::GetProperty() const
```

AST · строки 821–835

```
823 Если (!RepresentedProperty)
825   Объявляет — TSharedPtr<IPropertyHandle> OutHandle;
826   Вызывает GetFirstValidPropertyHandle(OutHandle)
828   Если (OutHandle.IsValid())
830     Возвращает OutHandle->GetProperty()
834 Возвращает RepresentedProperty
```

<a id="sym-885211"></a>

## FLevelSnapshotsEditorResultsRow::GetPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 837 · function

```
FLevelSnapshotPropertyChain FLevelSnapshotsEditorResultsRow::GetPropertyChain() const
```

AST · строки 837–870

```
839 Объявляет — TSharedPtr<FPropertyHandleHierarchy> ExistingHierachy = WorldPropertyHandleHierarchy.IsValid() ? WorldPropertyHandleHierarchy : SnapshotPropertyHandleHierarchy.IsValid() ? SnapshotPropertyHandleHierarchy : nullptr;
843 Если (ExistingHierachy.IsValid() && ExistingHierachy->PropertyChain.IsSet())
845   Возвращает ExistingHierachy->PropertyChain.GetValue()
848 Объявляет — const FProperty* Property = GetProperty();
849 Вызывает check(Property)
851 Объявляет — ELevelSnapshotsObjectType OutType;
852 Объявляет — UObject* Object = ContainingObjectGroup.Pin()->GetFirstValidObject(OutType);
853 Вызывает check(Object)
855 Объявляет — UStruct* IterableStruct;
857 Если (UScriptStruct* AsScriptStruct = Cast<UScriptStruct>(Object))
859   Записывает в IterableStruct значение AsScriptStruct
861 Иначе
863   Записывает в IterableStruct значение Object->GetClass()
865 Вызывает check(IterableStruct)
867 Объявляет — TOptional<FLevelSnapshotPropertyChain> OutChain = FLevelSnapshotPropertyChain::FindPathToProperty(Property, IterableStruct);
869 Возвращает OutChain.IsSet() ? OutChain.GetValue() : FLevelSnapshotPropertyChain()
```

<a id="sym-885212"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyNode

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 872 · function

```
TSharedPtr<IDetailTreeNode> FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyNode() const
```

AST · строки 872–875

```
874 Возвращает SnapshotPropertyHandleHierarchy.IsValid() ? SnapshotPropertyHandleHierarchy->Node : nullptr
```

<a id="sym-885213"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldPropertyNode

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 877 · function

```
TSharedPtr<IDetailTreeNode> FLevelSnapshotsEditorResultsRow::GetWorldPropertyNode() const
```

AST · строки 877–880

```
879 Возвращает WorldPropertyHandleHierarchy.IsValid() ? WorldPropertyHandleHierarchy->Node : nullptr
```

<a id="sym-885214"></a>

## FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyNode

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 882 · function

```
ELevelSnapshotsObjectType FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyNode(TSharedPtr<IDetailTreeNode> & OutNode) const
```

AST · строки 882–897

```
885 Если (const TSharedPtr<IDetailTreeNode>& WorldNode = GetWorldPropertyNode())
887   Записывает в OutNode значение WorldNode
888   Возвращает ObjectType_World
890 Иначе
890   Если (const TSharedPtr<IDetailTreeNode>& SnapshotNode = GetSnapshotPropertyNode())
892     Записывает в OutNode значение SnapshotNode
893     Возвращает ObjectType_Snapshot
896 Возвращает ObjectType_None
```

<a id="sym-885215"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 899 · function

```
TSharedPtr<IPropertyHandle> FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyHandle() const
```

AST · строки 899–902

```
901 Возвращает SnapshotPropertyHandleHierarchy.IsValid() ? SnapshotPropertyHandleHierarchy->Handle : nullptr
```

<a id="sym-885216"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldPropertyHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 904 · function

```
TSharedPtr<IPropertyHandle> FLevelSnapshotsEditorResultsRow::GetWorldPropertyHandle() const
```

AST · строки 904–907

```
906 Возвращает WorldPropertyHandleHierarchy.IsValid() ? WorldPropertyHandleHierarchy->Handle : nullptr
```

<a id="sym-885217"></a>

## FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 909 · function

```
ELevelSnapshotsObjectType FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyHandle(TSharedPtr<IPropertyHandle> & OutHandle) const
```

AST · строки 909–923

```
911 Если (const TSharedPtr<IPropertyHandle>& WorldHandle = GetWorldPropertyHandle())
913   Записывает в OutHandle значение WorldHandle
914   Возвращает ObjectType_World
916 Иначе
916   Если (const TSharedPtr<IPropertyHandle>& SnapshotHandle = GetSnapshotPropertyHandle())
918     Записывает в OutHandle значение SnapshotHandle
919     Возвращает ObjectType_Snapshot
922 Возвращает ObjectType_None
```

<a id="sym-885218"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 925 · function

```
TSharedPtr<SWidget> FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyCustomWidget() const
```

AST · строки 925–928

```
927 Возвращает SnapshotPropertyCustomWidget
```

<a id="sym-885219"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldPropertyCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 930 · function

```
TSharedPtr<SWidget> FLevelSnapshotsEditorResultsRow::GetWorldPropertyCustomWidget() const
```

AST · строки 930–933

```
932 Возвращает WorldPropertyCustomWidget
```

<a id="sym-885220"></a>

## FLevelSnapshotsEditorResultsRow::HasCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 935 · function

```
bool FLevelSnapshotsEditorResultsRow::HasCustomWidget(ELevelSnapshotsObjectType InQueryType) const
```

AST · строки 935–948

```
937 Выбор ветви — switch (InQueryType)
939   Ветка ELevelSnapshotsObjectType::ObjectType_Snapshot
940     Возвращает SnapshotPropertyCustomWidget.IsValid()
942   Ветка ELevelSnapshotsObjectType::ObjectType_World
943     Возвращает WorldPropertyCustomWidget.IsValid()
945   Ветка default
946     Возвращает SnapshotPropertyCustomWidget.IsValid() && WorldPropertyCustomWidget.IsValid()
```

<a id="sym-885221"></a>

## FLevelSnapshotsEditorResultsRow::GetIsCounterpartValueSame

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 950 · function

```
bool FLevelSnapshotsEditorResultsRow::GetIsCounterpartValueSame() const
```

AST · строки 950–953

```
952 Возвращает bIsCounterpartValueSame
```

<a id="sym-885222"></a>

## FLevelSnapshotsEditorResultsRow::SetIsCounterpartValueSame

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 955 · function

```
void FLevelSnapshotsEditorResultsRow::SetIsCounterpartValueSame(const bool bIsValueSame)
```

Выполняет присваивание bIsCounterpartValueSame из bIsValueSame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 955–958

```
957 Записывает в bIsCounterpartValueSame значение bIsValueSame
```

<a id="sym-885223"></a>

## FLevelSnapshotsEditorResultsRow::GetWidgetCheckedState

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 960 · function

```
ECheckBoxState FLevelSnapshotsEditorResultsRow::GetWidgetCheckedState() const
```

AST · строки 960–963

```
962 Возвращает WidgetCheckedState
```

<a id="sym-885224"></a>

## FLevelSnapshotsEditorResultsRow::SetWidgetCheckedState

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 965 · function

```
void FLevelSnapshotsEditorResultsRow::SetWidgetCheckedState(const ECheckBoxState NewState,const bool bShouldUpdateHierarchyCheckedStates)
```

AST · строки 965–992

```
967 Записывает в WidgetCheckedState значение NewState
969 Если (bShouldUpdateHierarchyCheckedStates)
972   Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : GetChildRows())
974     Если (!ChildRow.IsValid())
976       Переходит к следующей итерации — continue;
979     Вызывает ChildRow->SetWidgetCheckedState(NewState, true)
982   Вызывает EvaluateAndSetAllParentGroupCheckedStates()
985 Объявляет — const ELevelSnapshotsEditorResultsRowType RowTypeLocal = GetRowType();
987 Если ((RowTypeLocal == ModifiedActorGroup || RowTypeLocal == AddedActorToRemove || RowTypeLocal == RemovedActorToAdd) && ResultsViewPtr.IsValid())
989   Вызывает ResultsViewPtr.Pin()->UpdateSnapshotInformationText()
990   Вызывает ResultsViewPtr.Pin()->RefreshScroll()
```

<a id="sym-885225"></a>

## FLevelSnapshotsEditorResultsRow::GenerateChildWidgetCheckedStateBasedOnParent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 994 · function

```
ECheckBoxState FLevelSnapshotsEditorResultsRow::GenerateChildWidgetCheckedStateBasedOnParent() const
```

AST · строки 994–1004

```
996 Объявляет — ECheckBoxState NewState = GetWidgetCheckedState();
998 Если (NewState == ECheckBoxState::Undetermined)
1000   Записывает в NewState значение ECheckBoxState::Checked
1003 Возвращает NewState
```

<a id="sym-885226"></a>

## FLevelSnapshotsEditorResultsRow::GetIsNodeChecked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1006 · function

```
bool FLevelSnapshotsEditorResultsRow::GetIsNodeChecked() const
```

AST · строки 1006–1009

```
1008 Возвращает GetWidgetCheckedState() == ECheckBoxState::Checked ? true : false
```

<a id="sym-885227"></a>

## FLevelSnapshotsEditorResultsRow::SetIsNodeChecked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1011 · function

```
void FLevelSnapshotsEditorResultsRow::SetIsNodeChecked(const bool bNewChecked,const bool bShouldUpdateHierarchyCheckedStates)
```

Передаёт управление SetWidgetCheckedState с аргументами bNewChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked, bShouldUpdateHierarchyCheckedStates. Сам вызов записан как отдельная инструкция.

AST · строки 1011–1014

```
1013 Вызывает SetWidgetCheckedState(bNewChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked, bShouldUpdateHierarchyCheckedStates)
```

<a id="sym-885228"></a>

## FLevelSnapshotsEditorResultsRow::HasVisibleChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1016 · function

```
bool FLevelSnapshotsEditorResultsRow::HasVisibleChildren() const
```

AST · строки 1016–1036

```
1018 Объявляет — bool bVisibleChildFound = false;
1020 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : GetChildRows())
1022   Если (!ChildRow.IsValid())
1024     Переходит к следующей итерации — continue;
1027   Если (ChildRow->ShouldRowBeVisible())
1029     Записывает в bVisibleChildFound значение true
1031     Выходит из ближайшего цикла или switch — break;
1035 Возвращает bVisibleChildFound
```

<a id="sym-885229"></a>

## FLevelSnapshotsEditorResultsRow::HasCheckedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1038 · function

```
bool FLevelSnapshotsEditorResultsRow::HasCheckedChildren() const
```

AST · строки 1038–1058

```
1040 Объявляет — bool bCheckedChildFound = false;
1042 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : GetChildRows())
1044   Если (!ChildRow.IsValid())
1046     Переходит к следующей итерации — continue;
1049   Записывает в bCheckedChildFound значение ChildRow->GetIsNodeChecked() || ChildRow->HasCheckedChildren()
1051   Если (bCheckedChildFound)
1053     Выходит из ближайшего цикла или switch — break;
1057 Возвращает bCheckedChildFound
```

<a id="sym-885230"></a>

## FLevelSnapshotsEditorResultsRow::HasUncheckedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1060 · function

```
bool FLevelSnapshotsEditorResultsRow::HasUncheckedChildren() const
```

AST · строки 1060–1075

```
1062 Объявляет — bool bUncheckedChildFound = false;
1064 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : GetChildRows())
1066   Записывает в bUncheckedChildFound значение !ChildRow->GetIsNodeChecked() || ChildRow->HasUncheckedChildren()
1068   Если (bUncheckedChildFound)
1070     Выходит из ближайшего цикла или switch — break;
1074 Возвращает bUncheckedChildFound
```

<a id="sym-885231"></a>

## FLevelSnapshotsEditorResultsRow::HasChangedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1077 · function

```
bool FLevelSnapshotsEditorResultsRow::HasChangedChildren() const
```

AST · строки 1077–1097

```
1079 Объявляет — bool bChangedChildFound = false;
1081 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : GetChildRows())
1083   Если (!ChildRow.IsValid())
1085     Переходит к следующей итерации — continue;
1088   Записывает в bChangedChildFound значение !ChildRow->GetIsCounterpartValueSame() || ChildRow->HasChangedChildren()
1090   Если (bChangedChildFound)
1092     Выходит из ближайшего цикла или switch — break;
1096 Возвращает bChangedChildFound
```

<a id="sym-885232"></a>

## FLevelSnapshotsEditorResultsRow::ShouldRowBeVisible

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1099 · function

```
bool FLevelSnapshotsEditorResultsRow::ShouldRowBeVisible() const
```

AST · строки 1099–1104

```
1101 Объявляет — const bool bShowUnselectedRows = ResultsViewPtr.IsValid() ? ResultsViewPtr.Pin()->GetShowUnselectedRows() : true;
1102 Объявляет — const bool bShouldBeVisibleBasedOnCheckedState = bShowUnselectedRows ? true : GetWidgetCheckedState() != ECheckBoxState::Unchecked;
1103 Возвращает bShouldBeVisibleBasedOnCheckedState && (bDoesRowMatchSearchTerms || HasVisibleChildren())
```

<a id="sym-885233"></a>

## FLevelSnapshotsEditorResultsRow::InitTooltipWithObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1106 · function

```
void FLevelSnapshotsEditorResultsRow::InitTooltipWithObject(const FSoftObjectPath & RowObject)
```

AST · строки 1106–1113

```
1108 Записывает в Tooltip значение FText::Format( LOCTEXT("TooltipFmt", "{0} ({1})"), DisplayName, FText::FromString(RowObject.ToString()) )
```

<a id="sym-885234"></a>

## FLevelSnapshotsEditorResultsRow::GetShouldCheckboxBeHidden

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1115 · function

```
bool FLevelSnapshotsEditorResultsRow::GetShouldCheckboxBeHidden() const
```

AST · строки 1115–1118

```
1117 Возвращает bShouldCheckboxBeHidden
```

<a id="sym-885235"></a>

## FLevelSnapshotsEditorResultsRow::SetShouldCheckboxBeHidden

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1120 · function

```
void FLevelSnapshotsEditorResultsRow::SetShouldCheckboxBeHidden(const bool bNewShouldCheckboxBeHidden)
```

Выполняет присваивание bShouldCheckboxBeHidden из bNewShouldCheckboxBeHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1120–1123

```
1122 Записывает в bShouldCheckboxBeHidden значение bNewShouldCheckboxBeHidden
```

<a id="sym-885236"></a>

## FLevelSnapshotsEditorResultsRow::GetDesiredVisibility

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1125 · function

```
EVisibility FLevelSnapshotsEditorResultsRow::GetDesiredVisibility() const
```

AST · строки 1125–1128

```
1127 Возвращает ShouldRowBeVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-885237"></a>

## FLevelSnapshotsEditorResultsRow::GetOrCacheSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1130 · function

```
const FString & FLevelSnapshotsEditorResultsRow::GetOrCacheSearchTerms()
```

Границы Ctags · строки 1130–1138

```
1132 Если (CachedSearchTerms.IsEmpty())
1134   Вызывает SetCachedSearchTerms(GetDisplayName().ToString())
1137 Возвращает CachedSearchTerms
```

<a id="sym-885238"></a>

## FLevelSnapshotsEditorResultsRow::SetCachedSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1140 · function

```
void FLevelSnapshotsEditorResultsRow::SetCachedSearchTerms(const FString & InTerms)
```

Выполняет присваивание CachedSearchTerms из InTerms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1140–1143

```
1142 Записывает в CachedSearchTerms значение InTerms
```

<a id="sym-885239"></a>

## FLevelSnapshotsEditorResultsRow::SetDoesRowMatchSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1145 · function

```
void FLevelSnapshotsEditorResultsRow::SetDoesRowMatchSearchTerms(const bool bNewMatch)
```

Выполняет присваивание bDoesRowMatchSearchTerms из bNewMatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1145–1148

```
1147 Записывает в bDoesRowMatchSearchTerms значение bNewMatch
```

<a id="sym-885240"></a>

## FLevelSnapshotsEditorResultsRow::GetAllCheckedChildProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1150 · function

```
void FLevelSnapshotsEditorResultsRow::GetAllCheckedChildProperties(TArray<FLevelSnapshotsEditorResultsRowPtr> & CheckedSinglePropertyNodeArray) const
```

AST · строки 1150–1176

```
1152 Если (HasCheckedChildren())
1154   Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : GetChildRows())
1156     Если (!ChildRow.IsValid())
1158       Переходит к следующей итерации — continue;
1161     Объявляет — const ELevelSnapshotsEditorResultsRowType ChildRowType = ChildRow->GetRowType();
1163     Если ((ChildRowType == SingleProperty || ChildRowType == SinglePropertyInStruct || ChildRowType == CollectionGroup) && ChildRow->GetIsNodeChecked())
1165       Вызывает CheckedSinglePropertyNodeArray.Add(ChildRow)
1168     Если (ChildRowType == StructGroup || ChildRowType == StructInSetOrArray || ChildRowType == StructInMap)
1170       Вызывает CheckedSinglePropertyNodeArray.Add(ChildRow)
1172       Вызывает ChildRow->GetAllCheckedChildProperties(CheckedSinglePropertyNodeArray)
```

<a id="sym-885241"></a>

## FLevelSnapshotsEditorResultsRow::GetAllUncheckedChildProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1178 · function

```
void FLevelSnapshotsEditorResultsRow::GetAllUncheckedChildProperties(TArray<FLevelSnapshotsEditorResultsRowPtr> & UncheckedSinglePropertyNodeArray) const
```

AST · строки 1178–1208

```
1181 Если (HasUncheckedChildren())
1183   Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : GetChildRows())
1185     Если (!ChildRow.IsValid())
1187       Переходит к следующей итерации — continue;
1190     Объявляет — const ELevelSnapshotsEditorResultsRowType ChildRowType = ChildRow->GetRowType();
1192     Если ((ChildRowType == SingleProperty || ChildRowType == SinglePropertyInStruct || ChildRowType == CollectionGroup) && !ChildRow->GetIsNodeChecked())
1194       Вызывает UncheckedSinglePropertyNodeArray.Add(ChildRow)
1197     Если (ChildRowType == StructGroup || ChildRowType == StructInSetOrArray || ChildRowType == StructInMap)
1199       Если (!ChildRow->GetIsNodeChecked())
1201         Вызывает UncheckedSinglePropertyNodeArray.Add(ChildRow)
1204       Вызывает ChildRow->GetAllUncheckedChildProperties(UncheckedSinglePropertyNodeArray)
```

<a id="sym-885242"></a>

## FLevelSnapshotsEditorResultsRow::EvaluateAndSetAllParentGroupCheckedStates

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.cpp, строка 1210 · function

```
void FLevelSnapshotsEditorResultsRow::EvaluateAndSetAllParentGroupCheckedStates() const
```

AST · строки 1210–1246

```
1212 Объявляет — TWeakPtr<FLevelSnapshotsEditorResultsRow> ParentRow = GetDirectParentRow();
1214 Объявляет — ECheckBoxState NewWidgetCheckedState = ECheckBoxState::Unchecked;
1216 Цикл с условием — while (ParentRow.IsValid())
1218   Объявляет — const FLevelSnapshotsEditorResultsRowPtr& PinnedParent = ParentRow.Pin();
1220   Если (PinnedParent->DoesRowRepresentGroup())
1222     Если (NewWidgetCheckedState != ECheckBoxState::Undetermined)
1224       Объявляет — const bool bHasCheckedChildren = PinnedParent->HasCheckedChildren();
1225       Объявляет — const bool bHasUncheckedChildren = PinnedParent->HasUncheckedChildren();
1227       Если (!bHasCheckedChildren && bHasUncheckedChildren)
1229         Записывает в NewWidgetCheckedState значение ECheckBoxState::Unchecked
1231       Иначе
1231         Если (bHasCheckedChildren && !bHasUncheckedChildren)
1233           Записывает в NewWidgetCheckedState значение ECheckBoxState::Checked
1235         Иначе
1237           Записывает в NewWidgetCheckedState значение ECheckBoxState::Undetermined
1241     Вызывает PinnedParent->SetWidgetCheckedState(NewWidgetCheckedState)
1244   Записывает в ParentRow значение PinnedParent->GetDirectParentRow()
```

<a id="sym-885243"></a>

## FLevelSnapshotsEditorResultsRowStateMemory::FLevelSnapshotsEditorResultsRowStateMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 32 · function

```
FLevelSnapshotsEditorResultsRowStateMemory::FLevelSnapshotsEditorResultsRowStateMemory()
```

AST · строки 32–36

```
34 Записывает в bIsExpanded значение false
35 Записывает в WidgetCheckedState значение ECheckBoxState::Checked
```

<a id="sym-885244"></a>

## FLevelSnapshotsEditorResultsRowStateMemory::FLevelSnapshotsEditorResultsRowStateMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 38 · function

```
FLevelSnapshotsEditorResultsRowStateMemory::FLevelSnapshotsEditorResultsRowStateMemory(const FString & InPathToRow,const bool bNewIsExpanded,const ECheckBoxState NewWidgetCheckedState)
```

AST · строки 38–42

```
39 Инициализирует — : PathToRow(InPathToRow) , bIsExpanded(bNewIsExpanded) , WidgetCheckedState(NewWidgetCheckedState)
42 Пустое тело функции.
```

<a id="sym-885245"></a>

## FRowGeneratorInfo::~FRowGeneratorInfo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 51 · function

```
FRowGeneratorInfo::~FRowGeneratorInfo()
```

Передаёт управление FlushReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FlushReferences()
```

<a id="sym-885246"></a>

## FRowGeneratorInfo::FRowGeneratorInfo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 56 · function

```
FRowGeneratorInfo::FRowGeneratorInfo(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InBoundObject,const ELevelSnapshotsObjectType InGeneratorType,const TSharedRef<IPropertyRowGenerator> & InGeneratorObject)
```

AST · строки 56–61

```
58 Инициализирует — : BoundObject(InBoundObject) , GeneratorType(InGeneratorType) , GeneratorObject(InGeneratorObject)
61 Пустое тело функции.
```

<a id="sym-885247"></a>

## FRowGeneratorInfo::GetGeneratorObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 63 · prototype

```
TWeakPtr<IPropertyRowGenerator> FRowGeneratorInfo::GetGeneratorObject() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885161)

<a id="sym-885248"></a>

## FRowGeneratorInfo::FlushReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 65 · prototype

```
void FRowGeneratorInfo::FlushReferences()
```

[Разбор связанной реализации](symbols-0886.md#sym-885162)

<a id="sym-885249"></a>

## FPropertyHandleHierarchy::FPropertyHandleHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 78 · prototype

```
FPropertyHandleHierarchy::FPropertyHandleHierarchy(const TSharedPtr<IDetailTreeNode> & InNode,const TSharedPtr<IPropertyHandle> & InHandle,const TWeakObjectPtr<UObject> InContainingObject)
```

[Разбор связанной реализации](symbols-0886.md#sym-885163)

<a id="sym-885250"></a>

## FPropertyHandleHierarchy::IsValidHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 90 · function

```
bool FPropertyHandleHierarchy::IsValidHierarchy() const
```

AST · строки 90–93

```
92 Возвращает Handle.IsValid() && ContainingObject.IsValid() && PropertyChain.IsSet()
```

<a id="sym-885251"></a>

## FLevelSnapshotsEditorResultsRow::~FLevelSnapshotsEditorResultsRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 127 · prototype

```
FLevelSnapshotsEditorResultsRow::~FLevelSnapshotsEditorResultsRow()
```

[Разбор связанной реализации](symbols-0886.md#sym-885164)

<a id="sym-885252"></a>

## FLevelSnapshotsEditorResultsRow::FlushReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 129 · prototype

```
void FLevelSnapshotsEditorResultsRow::FlushReferences()
```

[Разбор связанной реализации](symbols-0886.md#sym-885165)

<a id="sym-885253"></a>

## FLevelSnapshotsEditorResultsRow::FLevelSnapshotsEditorResultsRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 131 · prototype

```
FLevelSnapshotsEditorResultsRow::FLevelSnapshotsEditorResultsRow(const FText InDisplayName,const ELevelSnapshotsEditorResultsRowType InRowType,const ECheckBoxState StartingWidgetCheckboxState,const TWeakPtr<SLevelSnapshotsEditorResults> & InResultsView,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow=nullptr)
```

[Разбор связанной реализации](symbols-0886.md#sym-885166)

<a id="sym-885254"></a>

## FLevelSnapshotsEditorResultsRow::InitHeaderRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 139 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitHeaderRow(const ELevelSnapshotsEditorResultsTreeViewHeaderType InHeaderType,const TArray<FText> & InColumns)
```

[Разбор связанной реализации](symbols-0886.md#sym-885167)

<a id="sym-885255"></a>

## FLevelSnapshotsEditorResultsRow::InitAddedActorRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 142 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitAddedActorRow(AActor * InAddedActor)
```

[Разбор связанной реализации](symbols-0886.md#sym-885168)

<a id="sym-885256"></a>

## FLevelSnapshotsEditorResultsRow::InitRemovedActorRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 143 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitRemovedActorRow(const FSoftObjectPath & InRemovedActorPath)
```

[Разбор связанной реализации](symbols-0886.md#sym-885169)

<a id="sym-885257"></a>

## FLevelSnapshotsEditorResultsRow::InitAddedObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 145 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitAddedObjectRow(UObject * InAddedObjectToRemove)
```

[Разбор связанной реализации](symbols-0886.md#sym-885170)

<a id="sym-885258"></a>

## FLevelSnapshotsEditorResultsRow::InitRemovedObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 146 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitRemovedObjectRow(UObject * InRemovedObjectToAdd)
```

[Разбор связанной реализации](symbols-0886.md#sym-885171)

<a id="sym-885259"></a>

## FLevelSnapshotsEditorResultsRow::InitActorRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 148 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitActorRow(AActor * InSnapshotActor,AActor * InWorldActor)
```

[Разбор связанной реализации](symbols-0886.md#sym-885172)

<a id="sym-885260"></a>

## FLevelSnapshotsEditorResultsRow::InitObjectRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 149 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitObjectRow(UObject * InSnapshotObject,UObject * InWorldObject,const TWeakPtr<FRowGeneratorInfo> & InSnapshotRowGenerator,const TWeakPtr<FRowGeneratorInfo> & InWorldRowGenerator)
```

[Разбор связанной реализации](symbols-0886.md#sym-885173)

<a id="sym-885261"></a>

## FLevelSnapshotsEditorResultsRow::InitPropertyRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 154 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitPropertyRow(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InContainingObjectGroup,const TSharedPtr<FPropertyHandleHierarchy> & InSnapshotHierarchy,const TSharedPtr<FPropertyHandleHierarchy> & InWorldHandleHierarchy,const bool bNewIsCounterpartValueSame)
```

[Разбор связанной реализации](symbols-0886.md#sym-885174)

<a id="sym-885262"></a>

## FLevelSnapshotsEditorResultsRow::InitPropertyRowWithCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 159 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitPropertyRowWithCustomWidget(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InContainingObjectGroup,FProperty * InProperty,const TSharedPtr<SWidget> InSnapshotCustomWidget,const TSharedPtr<SWidget> InWorldCustomWidget)
```

[Разбор связанной реализации](symbols-0886.md#sym-885175)

<a id="sym-885263"></a>

## FLevelSnapshotsEditorResultsRow::ApplyRowStateMemoryIfAvailable

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 163 · prototype

```
void FLevelSnapshotsEditorResultsRow::ApplyRowStateMemoryIfAvailable()
```

[Разбор связанной реализации](symbols-0886.md#sym-885176)

<a id="sym-885264"></a>

## FLevelSnapshotsEditorResultsRow::GetOrGenerateRowPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 164 · prototype

```
const FString & FLevelSnapshotsEditorResultsRow::GetOrGenerateRowPath()
```

[Разбор связанной реализации](symbols-0886.md#sym-885177)

<a id="sym-885265"></a>

## FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 166 · prototype

```
void FLevelSnapshotsEditorResultsRow::GenerateModifiedActorGroupChildren(FPropertySelectionMap & PropertySelectionMap)
```

[Разбор связанной реализации](symbols-0886.md#sym-885178)

<a id="sym-885266"></a>

## FLevelSnapshotsEditorResultsRow::DoesRowRepresentGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 168 · prototype

```
bool FLevelSnapshotsEditorResultsRow::DoesRowRepresentGroup() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885181)

<a id="sym-885267"></a>

## FLevelSnapshotsEditorResultsRow::DoesRowRepresentObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 169 · prototype

```
bool FLevelSnapshotsEditorResultsRow::DoesRowRepresentObject() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885182)

<a id="sym-885268"></a>

## FLevelSnapshotsEditorResultsRow::GetRowType

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 171 · prototype

```
ELevelSnapshotsEditorResultsRowType FLevelSnapshotsEditorResultsRow::GetRowType() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885183)

<a id="sym-885269"></a>

## FLevelSnapshotsEditorResultsRow::DetermineRowTypeFromProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 175 · prototype

```
ELevelSnapshotsEditorResultsRowType FLevelSnapshotsEditorResultsRow::DetermineRowTypeFromProperty(FProperty * InProperty,const bool bIsCustomized,const bool bHasChildProperties)
```

[Разбор связанной реализации](symbols-0886.md#sym-885184)

Комментарий исходника

```
Returns the ELevelSnapshotsEditorResultsRowType of a given property.
Will never return ActorGroup, SubobjectGroup or TreeViewHeader. Returns None on error.
```

<a id="sym-885270"></a>

## FLevelSnapshotsEditorResultsRow::GetHeaderColumns

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 178 · prototype

```
const TArray<FText> & FLevelSnapshotsEditorResultsRow::GetHeaderColumns() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885185)

<a id="sym-885271"></a>

## FLevelSnapshotsEditorResultsRow::GetDisplayName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 180 · prototype

```
FText FLevelSnapshotsEditorResultsRow::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885186)

<a id="sym-885272"></a>

## FLevelSnapshotsEditorResultsRow::GetTooltip

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 181 · function

```
FText FLevelSnapshotsEditorResultsRow::GetTooltip() const
```

AST · строки 181–181

```
181 Возвращает Tooltip
```

<a id="sym-885273"></a>

## FLevelSnapshotsEditorResultsRow::GetIconBrush

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 183 · prototype

```
const FSlateBrush * FLevelSnapshotsEditorResultsRow::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885187)

<a id="sym-885274"></a>

## FLevelSnapshotsEditorResultsRow::GetChildRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 186 · prototype

```
const TArray<FLevelSnapshotsEditorResultsRowPtr> & FLevelSnapshotsEditorResultsRow::GetChildRows() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885188)

Комментарий исходника

```
bHasGeneratedChildren must be true to get actual children.
```

<a id="sym-885275"></a>

## FLevelSnapshotsEditorResultsRow::AddToChildRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 187 · prototype

```
void FLevelSnapshotsEditorResultsRow::AddToChildRows(const FLevelSnapshotsEditorResultsRowPtr & InRow)
```

[Разбор связанной реализации](symbols-0886.md#sym-885189)

<a id="sym-885276"></a>

## FLevelSnapshotsEditorResultsRow::InsertChildRowAtIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 188 · prototype

```
void FLevelSnapshotsEditorResultsRow::InsertChildRowAtIndex(const FLevelSnapshotsEditorResultsRowPtr & InRow,const int32 AtIndex=0)
```

[Разбор связанной реализации](symbols-0886.md#sym-885190)

<a id="sym-885277"></a>

## FLevelSnapshotsEditorResultsRow::GetIsTreeViewItemExpanded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 190 · prototype

```
bool FLevelSnapshotsEditorResultsRow::GetIsTreeViewItemExpanded() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885191)

<a id="sym-885278"></a>

## FLevelSnapshotsEditorResultsRow::SetIsTreeViewItemExpanded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 191 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetIsTreeViewItemExpanded(const bool bNewExpanded)
```

[Разбор связанной реализации](symbols-0886.md#sym-885192)

<a id="sym-885279"></a>

## FLevelSnapshotsEditorResultsRow::GetShouldExpandAllChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 193 · prototype

```
bool FLevelSnapshotsEditorResultsRow::GetShouldExpandAllChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885193)

<a id="sym-885280"></a>

## FLevelSnapshotsEditorResultsRow::SetShouldExpandAllChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 194 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetShouldExpandAllChildren(const bool bNewShouldExpandAllChildren)
```

[Разбор связанной реализации](symbols-0886.md#sym-885194)

<a id="sym-885281"></a>

## FLevelSnapshotsEditorResultsRow::GetChildDepth

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 196 · prototype

```
uint8 FLevelSnapshotsEditorResultsRow::GetChildDepth() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885195)

<a id="sym-885282"></a>

## FLevelSnapshotsEditorResultsRow::SetChildDepth

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 197 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetChildDepth(const uint8 InDepth)
```

[Разбор связанной реализации](symbols-0886.md#sym-885196)

<a id="sym-885283"></a>

## FLevelSnapshotsEditorResultsRow::GetDirectParentRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 199 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsRow::GetDirectParentRow() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885197)

<a id="sym-885284"></a>

## FLevelSnapshotsEditorResultsRow::SetDirectParentRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 200 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetDirectParentRow(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InDirectParentRow)
```

[Разбор связанной реализации](symbols-0886.md#sym-885198)

<a id="sym-885285"></a>

## FLevelSnapshotsEditorResultsRow::GetParentRowAtTopOfHierarchy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 203 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsRow::GetParentRowAtTopOfHierarchy()
```

[Разбор связанной реализации](symbols-0886.md#sym-885199)

Комментарий исходника

```
Walks up each direct parent's direct parents until it reaches the first FLevelSnapshotsEditorResultsRow without a direct parent, then returns it.
```

<a id="sym-885286"></a>

## FLevelSnapshotsEditorResultsRow::GetContainingObjectGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 205 · prototype

```
TWeakPtr<FLevelSnapshotsEditorResultsRow> FLevelSnapshotsEditorResultsRow::GetContainingObjectGroup() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885200)

<a id="sym-885287"></a>

## FLevelSnapshotsEditorResultsRow::GetHasGeneratedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 207 · prototype

```
bool FLevelSnapshotsEditorResultsRow::GetHasGeneratedChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885201)

<a id="sym-885288"></a>

## FLevelSnapshotsEditorResultsRow::SetHasGeneratedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 208 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetHasGeneratedChildren(const bool bNewGenerated)
```

[Разбор связанной реализации](symbols-0886.md#sym-885202)

<a id="sym-885289"></a>

## FLevelSnapshotsEditorResultsRow::MatchSearchTokensToSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 211 · prototype

```
bool FLevelSnapshotsEditorResultsRow::MatchSearchTokensToSearchTerms(const TArray<FString> InTokens,const bool bMatchAnyTokens=false)
```

[Разбор связанной реализации](symbols-0886.md#sym-885203)

Комментарий исходника

```
If bMatchAnyTokens is false, only nodes that match all terms will be returned.
```

<a id="sym-885290"></a>

## FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 214 · prototype

```
void FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes(const FString & SearchString) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885204)

Комментарий исходника

```
This overload creates tokens from a string first, then calls ExecuteSearchOnChildNodes(const TArray<FString>& Tokens).
```

<a id="sym-885291"></a>

## FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 215 · prototype

```
void FLevelSnapshotsEditorResultsRow::ExecuteSearchOnChildNodes(const TArray<FString> & Tokens) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885205)

<a id="sym-885292"></a>

## FLevelSnapshotsEditorResultsRow::SetCachedSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 217 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetCachedSearchTerms(const FString & InTerms)
```

[Разбор связанной реализации](symbols-0886.md#sym-885238)

<a id="sym-885293"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 219 · prototype

```
UObject * FLevelSnapshotsEditorResultsRow::GetSnapshotObject() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885206)

<a id="sym-885294"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 220 · prototype

```
UObject * FLevelSnapshotsEditorResultsRow::GetWorldObject() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885207)

<a id="sym-885295"></a>

## FLevelSnapshotsEditorResultsRow::GetFirstValidObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 222 · prototype

```
UObject * FLevelSnapshotsEditorResultsRow::GetFirstValidObject(ELevelSnapshotsObjectType & ReturnedType) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885208)

<a id="sym-885296"></a>

## FLevelSnapshotsEditorResultsRow::GetObjectPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 224 · prototype

```
FSoftObjectPath FLevelSnapshotsEditorResultsRow::GetObjectPath() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885209)

<a id="sym-885297"></a>

## FLevelSnapshotsEditorResultsRow::GetProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 226 · prototype

```
FProperty * FLevelSnapshotsEditorResultsRow::GetProperty() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885210)

<a id="sym-885298"></a>

## FLevelSnapshotsEditorResultsRow::GetPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 227 · prototype

```
FLevelSnapshotPropertyChain FLevelSnapshotsEditorResultsRow::GetPropertyChain() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885211)

<a id="sym-885299"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyNode

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 229 · prototype

```
TSharedPtr<IDetailTreeNode> FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyNode() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885212)

<a id="sym-885300"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldPropertyNode

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 230 · prototype

```
TSharedPtr<IDetailTreeNode> FLevelSnapshotsEditorResultsRow::GetWorldPropertyNode() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885213)

<a id="sym-885301"></a>

## FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyNode

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 231 · prototype

```
ELevelSnapshotsObjectType FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyNode(TSharedPtr<IDetailTreeNode> & OutNode) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885214)

<a id="sym-885302"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 233 · prototype

```
TSharedPtr<IPropertyHandle> FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyHandle() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885215)

<a id="sym-885303"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldPropertyHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 234 · prototype

```
TSharedPtr<IPropertyHandle> FLevelSnapshotsEditorResultsRow::GetWorldPropertyHandle() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885216)

<a id="sym-885304"></a>

## FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 235 · prototype

```
ELevelSnapshotsObjectType FLevelSnapshotsEditorResultsRow::GetFirstValidPropertyHandle(TSharedPtr<IPropertyHandle> & OutHandle) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885217)

<a id="sym-885305"></a>

## FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 237 · prototype

```
TSharedPtr<SWidget> FLevelSnapshotsEditorResultsRow::GetSnapshotPropertyCustomWidget() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885218)

<a id="sym-885306"></a>

## FLevelSnapshotsEditorResultsRow::GetWorldPropertyCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 238 · prototype

```
TSharedPtr<SWidget> FLevelSnapshotsEditorResultsRow::GetWorldPropertyCustomWidget() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885219)

<a id="sym-885307"></a>

## FLevelSnapshotsEditorResultsRow::HasCustomWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 241 · prototype

```
bool FLevelSnapshotsEditorResultsRow::HasCustomWidget(ELevelSnapshotsObjectType InQueryType) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885220)

Комментарий исходника

```
Returns true if a specified type of custom widget is valid for its row. Use ObjectType_None to return true only if both snapshot and world custom widgets are valid.
```

<a id="sym-885308"></a>

## FLevelSnapshotsEditorResultsRow::GetIsCounterpartValueSame

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 243 · prototype

```
bool FLevelSnapshotsEditorResultsRow::GetIsCounterpartValueSame() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885221)

<a id="sym-885309"></a>

## FLevelSnapshotsEditorResultsRow::SetIsCounterpartValueSame

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 244 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetIsCounterpartValueSame(const bool bIsValueSame)
```

[Разбор связанной реализации](symbols-0886.md#sym-885222)

<a id="sym-885310"></a>

## FLevelSnapshotsEditorResultsRow::GetWidgetCheckedState

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 246 · prototype

```
ECheckBoxState FLevelSnapshotsEditorResultsRow::GetWidgetCheckedState() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885223)

<a id="sym-885311"></a>

## FLevelSnapshotsEditorResultsRow::SetWidgetCheckedState

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 247 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetWidgetCheckedState(const ECheckBoxState NewState,const bool bShouldUpdateHierarchyCheckedStates=false)
```

[Разбор связанной реализации](symbols-0886.md#sym-885224)

<a id="sym-885312"></a>

## FLevelSnapshotsEditorResultsRow::GenerateChildWidgetCheckedStateBasedOnParent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 249 · prototype

```
ECheckBoxState FLevelSnapshotsEditorResultsRow::GenerateChildWidgetCheckedStateBasedOnParent() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885225)

<a id="sym-885313"></a>

## FLevelSnapshotsEditorResultsRow::GetIsNodeChecked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 251 · prototype

```
bool FLevelSnapshotsEditorResultsRow::GetIsNodeChecked() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885226)

<a id="sym-885314"></a>

## FLevelSnapshotsEditorResultsRow::SetIsNodeChecked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 252 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetIsNodeChecked(const bool bNewChecked,const bool bShouldUpdateHierarchyCheckedStates=false)
```

[Разбор связанной реализации](symbols-0886.md#sym-885227)

<a id="sym-885315"></a>

## FLevelSnapshotsEditorResultsRow::HasVisibleChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 256 · prototype

```
bool FLevelSnapshotsEditorResultsRow::HasVisibleChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885228)

<a id="sym-885316"></a>

## FLevelSnapshotsEditorResultsRow::HasCheckedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 258 · prototype

```
bool FLevelSnapshotsEditorResultsRow::HasCheckedChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885229)

<a id="sym-885317"></a>

## FLevelSnapshotsEditorResultsRow::HasUncheckedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 259 · prototype

```
bool FLevelSnapshotsEditorResultsRow::HasUncheckedChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885230)

<a id="sym-885318"></a>

## FLevelSnapshotsEditorResultsRow::HasChangedChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 262 · prototype

```
bool FLevelSnapshotsEditorResultsRow::HasChangedChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885231)

Комментарий исходника

```
Whether the group has any children with associated properties that have any difference between the chosen snapshot and the current level.
```

<a id="sym-885319"></a>

## FLevelSnapshotsEditorResultsRow::GetAllCheckedChildProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 264 · prototype

```
void FLevelSnapshotsEditorResultsRow::GetAllCheckedChildProperties(TArray<FLevelSnapshotsEditorResultsRowPtr> & CheckedSinglePropertyNodeArray) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885240)

<a id="sym-885320"></a>

## FLevelSnapshotsEditorResultsRow::GetAllUncheckedChildProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 265 · prototype

```
void FLevelSnapshotsEditorResultsRow::GetAllUncheckedChildProperties(TArray<FLevelSnapshotsEditorResultsRowPtr> & UncheckedSinglePropertyNodeArray) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885241)

<a id="sym-885321"></a>

## FLevelSnapshotsEditorResultsRow::GetShouldCheckboxBeHidden

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 267 · prototype

```
bool FLevelSnapshotsEditorResultsRow::GetShouldCheckboxBeHidden() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885234)

<a id="sym-885322"></a>

## FLevelSnapshotsEditorResultsRow::SetShouldCheckboxBeHidden

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 268 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetShouldCheckboxBeHidden(const bool bNewShouldCheckboxBeHidden)
```

[Разбор связанной реализации](symbols-0886.md#sym-885235)

<a id="sym-885323"></a>

## FLevelSnapshotsEditorResultsRow::GetDesiredVisibility

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 270 · prototype

```
EVisibility FLevelSnapshotsEditorResultsRow::GetDesiredVisibility() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885236)

<a id="sym-885324"></a>

## FLevelSnapshotsEditorResultsRow::GetOrCacheSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 336 · prototype

```
const FString & FLevelSnapshotsEditorResultsRow::GetOrCacheSearchTerms()
```

[Разбор связанной реализации](symbols-0886.md#sym-885237)

Комментарий исходника

```
Returns a string of searchable keywords such as object names, property names, paths or anything else associated with the row that might be useful to search for.
```

<a id="sym-885325"></a>

## FLevelSnapshotsEditorResultsRow::SetDoesRowMatchSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 339 · prototype

```
void FLevelSnapshotsEditorResultsRow::SetDoesRowMatchSearchTerms(const bool bNewMatch)
```

[Разбор связанной реализации](symbols-0886.md#sym-885239)

Комментарий исходника

```
Use MatchSearchTerms() first to match Search Terms against tokens, then call this method
```

<a id="sym-885326"></a>

## FLevelSnapshotsEditorResultsRow::EvaluateAndSetAllParentGroupCheckedStates

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 341 · prototype

```
void FLevelSnapshotsEditorResultsRow::EvaluateAndSetAllParentGroupCheckedStates() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885242)

<a id="sym-885327"></a>

## FLevelSnapshotsEditorResultsRow::ShouldRowBeVisible

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 344 · prototype

```
bool FLevelSnapshotsEditorResultsRow::ShouldRowBeVisible() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885232)

Комментарий исходника

```
Evaluates all factors which should make a row visible or invisible but does not set visibility.
```

<a id="sym-885328"></a>

## FLevelSnapshotsEditorResultsRow::InitTooltipWithObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/LevelSnapshotsEditorResultsRow.h, строка 346 · prototype

```
void FLevelSnapshotsEditorResultsRow::InitTooltipWithObject(const FSoftObjectPath & RowObject)
```

[Разбор связанной реализации](symbols-0886.md#sym-885233)

<a id="sym-885329"></a>

## SLevelSnapshotsEditorResults::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 28 · function

```
void SLevelSnapshotsEditorResults::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 28–224

```
30 Если (!ensure(InEditorData))
32   Завершает вызов без значения
34 Записывает в EditorDataPtr значение InEditorData
36 Записывает в DefaultNameText значение LOCTEXT("LevelSnapshots", "Level Snapshots")
38 Записывает в OnActiveSnapshotChangedHandle значение InEditorData->OnActiveSnapshotChanged.AddSP(this, &SLevelSnapshotsEditorResults::OnSnapshotSelected)
40 Записывает в OnRefreshResultsHandle значение InEditorData->OnRefreshResults.AddSP(this, &SLevelSnapshotsEditorResults::RefreshResults, false)
42 Объявляет — FMenuBuilder ShowOptionsMenuBuilder = BuildShowOptionsMenu();
44 Объявляет — FSlateFontInfo SnapshotNameTextFont = FAppStyle::Get().GetFontStyle("Bold");
45 Записывает в SnapshotNameTextFont.Size значение 16
47 Объявляет — FSlateFontInfo SelectedActorCountTextFont = FAppStyle::Get().GetFontStyle("Bold");
48 Записывает в SelectedActorCountTextFont.Size значение 14
50 Объявляет — FSlateFontInfo MiscActorCountTextFont = FAppStyle::Get().GetFontStyle("Regular");
51 Записывает в MiscActorCountTextFont.Size значение 10
53 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 10.f) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FLevelSnapshotsEditorStyle::GetBrush(TEXT("LevelSnapshots.ToolbarButton"))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) .VAlign(VAlign_Center) [ SAssignNew(SelectedSnapshotNamePtr, STextBlock) .Text(DefaultNameText) .Font(SnapshotNameTextFont) ] ] + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(ResultsSearchBoxPtr, SSearchBox) .HintText(LOCTEXT("LevelSnapshotsEditorResults_SearchHintText", "Search actors, components, properties...")) .OnTextChanged_Raw(this, &SLevelSnapshotsEditorResults::OnResultsViewSearchTextChanged) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ ShowOptionsMenuBuilder.MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SAssignNew(TreeViewPtr, STreeView<FLevelSnapshotsEditorResultsRowPtr>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&TreeViewRootHeaderObjects) .OnGenerateRow_Lambda([this](FLevelSnapshotsEditorResultsRowPtr Row, const TSharedRef<STableViewBase>& OwnerTable) { check(Row.IsValid()); return SNew(STableRow<FLevelSnapshotsEditorResultsRowPtr>, OwnerTable) [ SNew(SLevelSnapshotsEditorResultsRow, Row, SplitterManagerPtr) ] .Visibility_Raw(Row.Get(), &FLevelSnapshotsEditorResultsRow::GetDesiredVisibility); }) .OnGetChildren_Raw(this, &SLevelSnapshotsEditorResults::OnGetRowChildren) .OnExpansionChanged_Raw(this, &SLevelSnapshotsEditorResults::OnRowChildExpansionChange, false) .OnSetExpansionRecursive(this, &SLevelSnapshotsEditorResults::OnRowChildExpansionChange, true) .Visibility_Lambda([this]() { return this->DoesTreeViewHaveVisibleChildren() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .Padding(2.0f, 24.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("LevelSnapshotsEditorResults_NoResults", "No results to show. Try selecting a snapshot, changing your active filters, or clearing any active search.")) .Visibility_Lambda([this]() { return DoesTreeViewHaveVisibleChildren() ? EVisibility::Collapsed : EVisibility::HitTestInvisible; }) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .BorderBackgroundColor(FLinearColor::Black) [ // Snapshot Information Text SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(FMargin(5.f, 5.f)) [ SAssignNew(InfoTextBox, SVerticalBox) .Visibility_Lambda([this]() { return EditorDataPtr.IsValid() && EditorDataPtr->GetEditorWorld() && EditorDataPtr->GetActiveSnapshot() && TreeViewRootHeaderObjects.Num() ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SelectedActorCountText, STextBlock) .Font(SelectedActorCountTextFont) .Justification(ETextJustify::Right) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(MiscActorCountText, STextBlock) .Font(MiscActorCountTextFont) .Justification(ETextJustify::Right) ] ] // Apply to World +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .Padding(5.f, 2.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("RestoreLevelSnapshot", "Restore Level Snapshot")) .IsEnabled_Lambda([this]() { return EditorDataPtr.IsValid() && EditorDataPtr->GetEditorWorld() && EditorDataPtr->GetActiveSnapshot() && TreeViewRootHeaderObjects.Num(); }) .ToolTipText_Lambda([this]() { return IsEnabled() && EditorDataPtr->IsFilterDirty() ? FText(LOCTEXT("RestoreSnapshotTooltip_DirtyState", "Please refresh filters. Restore selected snapshot properties and actors to the world.")) : FText(LOCTEXT("RestoreSnapshotTooltip", "Restore selected snapshot properties and actors to the world.")); }) .OnClicked_Raw(this, &SLevelSnapshotsEditorResults::OnClickApplyToWorld) ] ] ] ]
```

<a id="sym-885330"></a>

## SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 130 · function

```
SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0102(FLevelSnapshotsEditorResultsRowPtr Row, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 130–138

```
129 Захват лямбды — [this]
131 Вызывает check(Row.IsValid())
133 Возвращает SNew(STableRow<FLevelSnapshotsEditorResultsRowPtr>, OwnerTable) [ SNew(SLevelSnapshotsEditorResultsRow, Row, SplitterManagerPtr) ] .Visibility_Raw(Row.Get(), &FLevelSnapshotsEditorResultsRow::GetDesiredVisibility)
```

<a id="sym-885331"></a>

## SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 143 · function

```
SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0202()
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this]
144 Возвращает this->DoesTreeViewHaveVisibleChildren() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-885332"></a>

## SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 155 · function

```
SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0302()
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [this]
156 Возвращает DoesTreeViewHaveVisibleChildren() ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-885333"></a>

## SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 178 · function

```
SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0402()
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [this]
179 Возвращает EditorDataPtr.IsValid() && EditorDataPtr->GetEditorWorld() && EditorDataPtr->GetActiveSnapshot() && TreeViewRootHeaderObjects.Num() ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-885334"></a>

## SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 210 · function

```
SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0502()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает EditorDataPtr.IsValid() && EditorDataPtr->GetEditorWorld() && EditorDataPtr->GetActiveSnapshot() && TreeViewRootHeaderObjects.Num()
```

<a id="sym-885335"></a>

## SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 214 · function

```
SLevelSnapshotsEditorResults::Construct::__anon76b8f72e0602()
```

Лямбда AST · строки 214–218

```
213 Захват лямбды — [this]
215 Возвращает IsEnabled() && EditorDataPtr->IsFilterDirty() ? FText(LOCTEXT("RestoreSnapshotTooltip_DirtyState", "Please refresh filters. Restore selected snapshot properties and actors to the world.")) : FText(LOCTEXT("RestoreSnapshotTooltip", "Restore selected snapshot properties and actors to the world."))
```

<a id="sym-885336"></a>

## SLevelSnapshotsEditorResults::~SLevelSnapshotsEditorResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 226 · function

```
SLevelSnapshotsEditorResults::~SLevelSnapshotsEditorResults()
```

AST · строки 226–253

```
228 Если (EditorDataPtr.IsValid())
230   Вызывает EditorDataPtr->OnActiveSnapshotChanged.Remove(OnActiveSnapshotChangedHandle)
231   Вызывает EditorDataPtr->OnRefreshResults.Remove(OnRefreshResultsHandle)
232   Вызывает EditorDataPtr.Reset()
235 Вызывает OnActiveSnapshotChangedHandle.Reset()
236 Вызывает OnRefreshResultsHandle.Reset()
238 Вызывает ResultsSearchBoxPtr.Reset()
239 Вызывает ResultsBoxContainerPtr.Reset()
241 Вызывает SplitterManagerPtr.Reset()
243 Вызывает SelectedSnapshotNamePtr.Reset()
245 Вызывает SelectedActorCountText.Reset()
246 Вызывает MiscActorCountText.Reset()
248 Вызывает DummyRow.Reset()
250 Вызывает FlushMemory(false)
252 Вызывает TreeViewPtr.Reset()
```

<a id="sym-885337"></a>

## SLevelSnapshotsEditorResults::BuildShowOptionsMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 255 · function

```
FMenuBuilder SLevelSnapshotsEditorResults::BuildShowOptionsMenu()
```

AST · строки 255–288

```
257 Объявляет — FMenuBuilder ShowOptionsMenuBuilder = FMenuBuilder(true, nullptr);
259 Вызывает ShowOptionsMenuBuilder.AddMenuEntry( LOCTEXT("ShowUnselectedRows", "Show Unselected Rows"), LOCTEXT("ShowUnselectedRows_Tooltip", "If false, unselected rows will be hidden from view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SetShowUnselectedRows(!GetShowUnselectedRows()); }), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLevelSnapshotsEditorResults::GetShowUnselectedRows) ), NAME_None, EUserInterfaceActionType::ToggleButton )
274 Вызывает ShowOptionsMenuBuilder.AddMenuEntry( LOCTEXT("CollapseAll", "Collapse All"), LOCTEXT("LevelSnapshotsResultsView_CollapseAll_Tooltip", "Collapse all expanded actor groups in the Modified Actors list."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SetAllActorGroupsCollapsed(); }) ), NAME_None, EUserInterfaceActionType::Button )
287 Возвращает ShowOptionsMenuBuilder
```

<a id="sym-885338"></a>

## SLevelSnapshotsEditorResults::BuildShowOptionsMenu::__anon76b8f72e0702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 264 · function

```
SLevelSnapshotsEditorResults::BuildShowOptionsMenu::__anon76b8f72e0702()
```

Лямбда AST · строки 264–266

```
264 Захват лямбды — [this]
265 Вызывает SetShowUnselectedRows(!GetShowUnselectedRows())
```

<a id="sym-885339"></a>

## SLevelSnapshotsEditorResults::BuildShowOptionsMenu::__anon76b8f72e0802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 279 · function

```
SLevelSnapshotsEditorResults::BuildShowOptionsMenu::__anon76b8f72e0802()
```

Лямбда AST · строки 279–281

```
279 Захват лямбды — [this]
280 Вызывает SetAllActorGroupsCollapsed()
```

<a id="sym-885340"></a>

## SLevelSnapshotsEditorResults::SetShowFilteredRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 290 · function

```
void SLevelSnapshotsEditorResults::SetShowFilteredRows(const bool bNewSetting)
```

Выполняет присваивание bShowFilteredActors из bNewSetting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в bShowFilteredActors значение bNewSetting
```

<a id="sym-885341"></a>

## SLevelSnapshotsEditorResults::SetShowUnselectedRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 295 · function

```
void SLevelSnapshotsEditorResults::SetShowUnselectedRows(const bool bNewSetting)
```

Выполняет присваивание bShowUnselectedActors из bNewSetting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–298

```
297 Записывает в bShowUnselectedActors значение bNewSetting
```

<a id="sym-885342"></a>

## SLevelSnapshotsEditorResults::GetShowFilteredRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 300 · function

```
bool SLevelSnapshotsEditorResults::GetShowFilteredRows() const
```

AST · строки 300–303

```
302 Возвращает bShowFilteredActors
```

<a id="sym-885343"></a>

## SLevelSnapshotsEditorResults::GetShowUnselectedRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 305 · function

```
bool SLevelSnapshotsEditorResults::GetShowUnselectedRows() const
```

AST · строки 305–308

```
307 Возвращает bShowUnselectedActors
```

<a id="sym-885344"></a>

## SLevelSnapshotsEditorResults::FlushMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 310 · function

```
void SLevelSnapshotsEditorResults::FlushMemory(const bool bShouldKeepMemoryAllocated)
```

AST · строки 310–328

```
312 Если (bShouldKeepMemoryAllocated)
314   Вызывает TreeViewRootHeaderObjects.Reset()
315   Вызывает TreeViewModifiedActorGroupObjects.Reset()
316   Вызывает TreeViewAddedActorGroupObjects.Reset()
317   Вызывает TreeViewRemovedActorGroupObjects.Reset()
319 Иначе
321   Вызывает TreeViewRootHeaderObjects.Empty()
322   Вызывает TreeViewModifiedActorGroupObjects.Empty()
323   Вызывает TreeViewAddedActorGroupObjects.Empty()
324   Вызывает TreeViewRemovedActorGroupObjects.Empty()
327 Вызывает CleanUpGenerators(bShouldKeepMemoryAllocated)
```

<a id="sym-885345"></a>

## SLevelSnapshotsEditorResults::GetSelectedLevelSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 330 · function

```
TOptional<ULevelSnapshot * > SLevelSnapshotsEditorResults::GetSelectedLevelSnapshot() const
```

AST · строки 330–333

```
332 Возвращает ensure(EditorDataPtr.IsValid()) ? EditorDataPtr->GetActiveSnapshot() : TOptional<ULevelSnapshot*>()
```

<a id="sym-885346"></a>

## SLevelSnapshotsEditorResults::OnSnapshotSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 335 · function

```
void SLevelSnapshotsEditorResults::OnSnapshotSelected(ULevelSnapshot * InLevelSnapshot)
```

AST · строки 335–353

```
337 Если (InLevelSnapshot)
339   Вызывает UpdateSnapshotNameText(InLevelSnapshot)
341   Вызывает GenerateTreeView(true)
343   Если (EditorDataPtr.IsValid())
345     Вызывает EditorDataPtr.Get()->SetIsFilterDirty(false)
348 Иначе
350   Вызывает FlushMemory(false)
351   Вызывает UpdateSnapshotInformationText()
```

<a id="sym-885347"></a>

## SLevelSnapshotsEditorResults::RefreshResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 355 · function

```
void SLevelSnapshotsEditorResults::RefreshResults(const bool bSnapshotHasChanged)
```

AST · строки 355–363

```
357 Вызывает GenerateTreeView(bSnapshotHasChanged)
359 Если (EditorDataPtr.IsValid())
361   Вызывает EditorDataPtr.Get()->SetIsFilterDirty(false)
```

<a id="sym-885348"></a>

## SLevelSnapshotsEditorResults::OnClickApplyToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 365 · function

```
FReply SLevelSnapshotsEditorResults::OnClickApplyToWorld()
```

AST с фрагментами · строки 365–406

```
367 Если (!ensure(EditorDataPtr.IsValid()))
369   Возвращает FReply::Handled()
372 Объявляет — const TOptional<ULevelSnapshot*> ActiveLevelSnapshot = EditorDataPtr->GetActiveSnapshot();
373 Если (ActiveLevelSnapshot.IsSet())
375   Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(ClickApplyToWorld)
377   Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(GetSelectedPropertiesFromUI)
378   Вызывает BuildSelectionSetFromSelectedPropertiesInEachActorGroup()
381   Объявляет — UWorld* World = EditorDataPtr->GetEditorWorld();
382   Вызывает ActiveLevelSnapshot.GetValue()->ApplySnapshotToWorld(World, EditorDataPtr->GetFilterResults()->GetPropertiesToRollback())
385   Объявляет — FNotificationInfo Notification( FText::Format(LOCTEXT("NotificationFormatText_SnapshotApplied", "Snapshot '{0}' Restored"), SelectedSnapshotNamePtr.IsValid() ? SelectedSnapshotNamePtr->GetText() : FText::GetEmpty()));
388   Записывает в Notification.Image значение FLevelSnapshotsEditorStyle::GetBrush(TEXT("LevelSnapshots.ToolbarButton"))
389   Записывает в Notification.ExpireDuration значение 2.f
390   Записывает в Notification.bFireAndForget значение true
392   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Notification);
394   Вызывает SetAllActorGroupsCollapsed()
397   Вызывает RefreshResults(true)
399 Иначе
401   Объявляет — FNotificationInfo Info(LOCTEXT("SelectSnapshotFirst", "Select a snapshot first."));
402   Записывает в Info.ExpireDuration значение 5.f
403   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
405 Возвращает FReply::Handled()
```

<a id="sym-885349"></a>

## SLevelSnapshotsEditorResults::UpdateSnapshotNameText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 408 · function

```
void SLevelSnapshotsEditorResults::UpdateSnapshotNameText(const TOptional<ULevelSnapshot * > & InLevelSnapshot) const
```

AST · строки 408–430

```
410 Если (SelectedSnapshotNamePtr.IsValid())
412   Объявляет — FText SnapshotName = DefaultNameText;
414   Если (InLevelSnapshot.IsSet())
416     Объявляет — ULevelSnapshot* Snapshot = InLevelSnapshot.GetValue();
418     Объявляет — FName ReturnedName = Snapshot->GetSnapshotName();
419     Если (ReturnedName == "None")
422       Записывает в ReturnedName значение Snapshot->GetFName()
425     Записывает в SnapshotName значение FText::FromName(ReturnedName)
428   Вызывает SelectedSnapshotNamePtr->SetText(SnapshotName)
```

<a id="sym-885350"></a>

## SLevelSnapshotsEditorResults::UpdateSnapshotInformationText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 432 · function

```
void SLevelSnapshotsEditorResults::UpdateSnapshotInformationText()
```

AST · строки 432–477

```
434 Вызывает check(EditorDataPtr.IsValid())
436 Объявляет — int32 SelectedModifiedActorCount = 0;
437 Объявляет — const int32 TotalPassingModifiedActorCount = TreeViewModifiedActorGroupObjects.Num();
439 Объявляет — int32 SelectedAddedActorCount = 0;
440 Объявляет — int32 SelectedRemovedActorCount = 0;
442 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ActorGroup : TreeViewModifiedActorGroupObjects)
444   Если (ActorGroup->GetWidgetCheckedState() != ECheckBoxState::Unchecked)
446     Операция — SelectedModifiedActorCount++
450 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ActorGroup : TreeViewAddedActorGroupObjects)
452   Если (ActorGroup->GetWidgetCheckedState() != ECheckBoxState::Unchecked)
454     Операция — SelectedAddedActorCount++
458 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ActorGroup : TreeViewRemovedActorGroupObjects)
460   Если (ActorGroup->GetWidgetCheckedState() != ECheckBoxState::Unchecked)
462     Операция — SelectedRemovedActorCount++
466 Если (SelectedActorCountText.IsValid())
468   Вызывает SelectedActorCountText->SetText(FText::Format(LOCTEXT("ResultsRestoreInfoFormatSelectedModifiedActorCount", "{0} actor(s) (of {1} in snapshot) will be restored"), FText::AsNumber(SelectedModifiedActorCount), FText::AsNumber(TotalPassingModifiedActorCount)))
472 Если (MiscActorCountText.IsValid())
474   Вызывает MiscActorCountText->SetText(FText::Format(LOCTEXT("ResultsRestoreInfoFormatSelectedAddedRemovedActorCounts", "{0} actors will be recreated, {1} will be removed"), FText::AsNumber(SelectedRemovedActorCount), FText::AsNumber(SelectedAddedActorCount)))
```

<a id="sym-885351"></a>

## SLevelSnapshotsEditorResults::RefreshScroll

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 479 · function

```
void SLevelSnapshotsEditorResults::RefreshScroll() const
```

Передаёт управление TreeViewPtr->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает TreeViewPtr->RequestListRefresh()
```

<a id="sym-885352"></a>

## SLevelSnapshotsEditorResults::BuildSelectionSetFromSelectedPropertiesInEachActorGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 484 · function

```
void SLevelSnapshotsEditorResults::BuildSelectionSetFromSelectedPropertiesInEachActorGroup()
```

AST · строки 484–689

```
486 Если (!ensure(GetEditorDataPtr()))
488   Завершает вызов без значения
491 Операция — struct Local { static void RemoveUndesirablePropertiesFromSelectionMapRecursively( FPropertySelectionMap& SelectionMap, const FLevelSnapshotsEditorResultsRowPtr& Group) { if (!ensureMsgf(Group->DoesRowRepresentObject(), TEXT("%hs: Group does not represent an object. Group name: %s"), __FUNCTION__, *Group->GetDisplayName().ToString())) { return; } UObject* WorldObject = Group->GetWorldObject(); if (!ensureMsgf(WorldObject, TEXT("%hs: WorldObject is not valid. Group name: %s"), __FUNCTION__, *Group->GetDisplayName().ToString())) { return; } if (Group->GetWidgetCheckedState() == ECheckBoxState::Unchecked) { SelectionMap.RemoveObjectPropertiesFromMap(WorldObject); SelectionMap.RemoveComponentSelection(Cast<AActor>(WorldObject)); SelectionMap.RemoveCustomEditorSubobjectToRecreate(WorldObject, Group->GetSnapshotObject()); return; } // We only want to check component or subobject groups or actor groups which have had their children generated already if (Group->GetRowType() == FLevelSnapshotsEditorResultsRow::ModifiedActorGroup && !Group->GetHasGeneratedChildren()) { return; } // We only want to check groups which have unchecked children and remove properties which are unchecked if (!Group->HasUncheckedChildren()) { return; } FPropertySelection CheckedNodeFieldPaths; if (const FPropertySelection* PropertySelection = SelectionMap.GetObjectSelection(WorldObject).GetPropertySelection()) { // Make a copy of the property selection. If a node is unchecked, we'll remove it from the copy. CheckedNodeFieldPaths = *PropertySelection; } TArray<FLevelSnapshotsEditorResultsRowPtr> UncheckedChildPropertyNodes; UE::LevelSnapshots::FAddedAndRemovedComponentInfo NewComponentSelection; const UE::LevelSnapshots::FAddedAndRemovedComponentInfo* OldComponentSelection = SelectionMap.GetObjectSelection(WorldObject).GetComponentSelection(); if (OldComponentSelection) { NewComponentSelection.SnapshotComponentsToAdd = OldComponentSelection->SnapshotComponentsToAdd; NewComponentSelection.EditorWorldComponentsToRemove = OldComponentSelection->EditorWorldComponentsToRemove; } for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : Group->GetChildRows()) { if (!ChildRow.IsValid()) { continue; } const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType ChildRowType = ChildRow->GetRowType(); if (ChildRow->DoesRowRepresentObject()) { RemoveUndesirablePropertiesFromSelectionMapRecursively(SelectionMap, ChildRow); } else if ((ChildRowType == FLevelSnapshotsEditorResultsRow::SingleProperty || ChildRowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInStruct || ChildRowType == FLevelSnapshotsEditorResultsRow::CollectionGroup) && !ChildRow->GetIsNodeChecked()) { UncheckedChildPropertyNodes.Add(ChildRow); } else if (ChildRowType == FLevelSnapshotsEditorResultsRow::StructGroup && ChildRow->GetWidgetCheckedState() == ECheckBoxState::Unchecked) { UncheckedChildPropertyNodes.Add(ChildRow); ChildRow->GetAllUncheckedChildProperties(UncheckedChildPropertyNodes); } else if (ChildRowType == FLevelSnapshotsEditorResultsRow::StructGroup || ChildRowType == FLevelSnapshotsEditorResultsRow::StructInSetOrArray || ChildRowType == FLevelSnapshotsEditorResultsRow::StructInMap) { ChildRow->GetAllUncheckedChildProperties(UncheckedChildPropertyNodes); } else if (ChildRowType == FLevelSnapshotsEditorResultsRow::AddedComponentToRemove) { if (!ChildRow->GetIsNodeChecked()) { if (UActorComponent* Component = Cast<UActorComponent>(ChildRow->GetWorldObject())) { NewComponentSelection.EditorWorldComponentsToRemove.Remove(Component); } } } else if (ChildRowType == FLevelSnapshotsEditorResultsRow::RemovedComponentToAdd) { if (!ChildRow->GetIsNodeChecked()) { if (UActorComponent* Component = Cast<UActorComponent>(ChildRow->GetWorldObject())) { NewComponentSelection.SnapshotComponentsToAdd.Remove(Component); } } } } if (UncheckedChildPropertyNodes.Num()) { for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : UncheckedChildPropertyNodes) { if (ChildRow.IsValid()) { FLevelSnapshotPropertyChain Chain = ChildRow->GetPropertyChain(); CheckedNodeFieldPaths.RemoveProperty(&Chain); } } if (CheckedNodeFieldPaths.IsEmpty()) { SelectionMap.RemoveObjectPropertiesFromMap(WorldObject); } else { SelectionMap.AddObjectProperties(WorldObject, CheckedNodeFieldPaths); } } if (OldComponentSelection) { if (AActor* AsActor = Cast<AActor>(WorldObject)) { SelectionMap.RemoveComponentSelection(AsActor); SelectionMap.AddComponentSelection(AsActor, NewComponentSelection); } } } }
632 Объявляет — FPropertySelectionMap PropertySelectionMap = FilterListData.GetModifiedEditorObjectsSelectedProperties_AllowedByFilter();
635 Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& Group : TreeViewModifiedActorGroupObjects)
637   Если (Group.IsValid())
639     Если (Group->GetWidgetCheckedState() == ECheckBoxState::Unchecked)
642       Если (AActor* WorldActor = Cast<AActor>(Group->GetWorldObject()))
644         Вызывает PropertySelectionMap.RemoveObjectPropertiesFromMap(WorldActor)
646         Перебор — for (UActorComponent* Component : WorldActor->GetComponents())
648           Вызывает PropertySelectionMap.RemoveObjectPropertiesFromMap(Component)
651         Объявляет — TArray<UObject*> Subobjects;
652         Вызывает GetObjectsWithOuter(WorldActor, Subobjects, EGetObjectsFlags::IncludeNestedObjects)
654         Перебор — for (UObject* Subobject : Subobjects)
656           Вызывает PropertySelectionMap.RemoveObjectPropertiesFromMap(Subobject)
659         Вызывает PropertySelectionMap.RemoveComponentSelection(WorldActor)
662     Иначе
664       Вызывает Local::RemoveUndesirablePropertiesFromSelectionMapRecursively(PropertySelectionMap, Group)
670 Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& Group : TreeViewAddedActorGroupObjects)
672   Если (Group.IsValid() && Group->GetWidgetCheckedState() != ECheckBoxState::Checked)
674     Объявляет — AActor* WorldActor = Cast<AActor>(Group->GetWorldObject());
675     Вызывает PropertySelectionMap.RemoveNewActorToDespawn(WorldActor)
680 Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& Group : TreeViewRemovedActorGroupObjects)
682   Если (Group.IsValid() && Group->GetWidgetCheckedState() != ECheckBoxState::Checked)
684     Вызывает PropertySelectionMap.RemoveDeletedActorToRespawn(Group->GetObjectPath())
688 Вызывает GetEditorDataPtr()->GetFilterResults()->SetPropertiesToRollback(PropertySelectionMap)
```

<a id="sym-885353"></a>

## SLevelSnapshotsEditorResults::BuildSelectionSetFromSelectedPropertiesInEachActorGroup::Local::RemoveUndesirablePropertiesFromSelectionMapRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 493 · function

```
void SLevelSnapshotsEditorResults::BuildSelectionSetFromSelectedPropertiesInEachActorGroup::Local::RemoveUndesirablePropertiesFromSelectionMapRecursively(FPropertySelectionMap & SelectionMap,const FLevelSnapshotsEditorResultsRowPtr & Group)
```

AST · строки 493–629

```
496 Если (!ensureMsgf(Group->DoesRowRepresentObject(), TEXT("%hs: Group does not represent an object. Group name: %s"), __FUNCTION__, *Group->GetDisplayName().ToString()))
499   Завершает вызов без значения
502 Объявляет — UObject* WorldObject = Group->GetWorldObject();
503 Если (!ensureMsgf(WorldObject, TEXT("%hs: WorldObject is not valid. Group name: %s"), __FUNCTION__, *Group->GetDisplayName().ToString()))
506   Завершает вызов без значения
509 Если (Group->GetWidgetCheckedState() == ECheckBoxState::Unchecked)
511   Вызывает SelectionMap.RemoveObjectPropertiesFromMap(WorldObject)
512   Вызывает SelectionMap.RemoveComponentSelection(Cast<AActor>(WorldObject))
513   Вызывает SelectionMap.RemoveCustomEditorSubobjectToRecreate(WorldObject, Group->GetSnapshotObject())
514   Завершает вызов без значения
518 Если (Group->GetRowType() == FLevelSnapshotsEditorResultsRow::ModifiedActorGroup && !Group->GetHasGeneratedChildren())
520   Завершает вызов без значения
524 Если (!Group->HasUncheckedChildren())
526   Завершает вызов без значения
529 Объявляет — FPropertySelection CheckedNodeFieldPaths;
530 Если (const FPropertySelection* PropertySelection = SelectionMap.GetObjectSelection(WorldObject).GetPropertySelection())
533   Записывает в CheckedNodeFieldPaths значение *PropertySelection
536 Объявляет — TArray<FLevelSnapshotsEditorResultsRowPtr> UncheckedChildPropertyNodes;
538 Объявляет — UE::LevelSnapshots::FAddedAndRemovedComponentInfo NewComponentSelection;
539 Объявляет — const UE::LevelSnapshots::FAddedAndRemovedComponentInfo* OldComponentSelection = SelectionMap.GetObjectSelection(WorldObject).GetComponentSelection();
540 Если (OldComponentSelection)
542   Записывает в NewComponentSelection.SnapshotComponentsToAdd значение OldComponentSelection->SnapshotComponentsToAdd
543   Записывает в NewComponentSelection.EditorWorldComponentsToRemove значение OldComponentSelection->EditorWorldComponentsToRemove
546 Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : Group->GetChildRows())
548   Если (!ChildRow.IsValid())
550     Переходит к следующей итерации — continue;
553   Объявляет — const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType ChildRowType = ChildRow->GetRowType();
555   Если (ChildRow->DoesRowRepresentObject())
557     Вызывает RemoveUndesirablePropertiesFromSelectionMapRecursively(SelectionMap, ChildRow)
559   Иначе
559     Если ((ChildRowType == FLevelSnapshotsEditorResultsRow::SingleProperty || ChildRowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInStruct || ChildRowType == FLevelSnapshotsEditorResultsRow::CollectionGroup) && !ChildRow->GetIsNodeChecked())
564       Вызывает UncheckedChildPropertyNodes.Add(ChildRow)
566     Иначе
566       Если (ChildRowType == FLevelSnapshotsEditorResultsRow::StructGroup && ChildRow->GetWidgetCheckedState() == ECheckBoxState::Unchecked)
568         Вызывает UncheckedChildPropertyNodes.Add(ChildRow)
569         Вызывает ChildRow->GetAllUncheckedChildProperties(UncheckedChildPropertyNodes)
571       Иначе
571         Если (ChildRowType == FLevelSnapshotsEditorResultsRow::StructGroup || ChildRowType == FLevelSnapshotsEditorResultsRow::StructInSetOrArray || ChildRowType == FLevelSnapshotsEditorResultsRow::StructInMap)
575           Вызывает ChildRow->GetAllUncheckedChildProperties(UncheckedChildPropertyNodes)
577         Иначе
577           Если (ChildRowType == FLevelSnapshotsEditorResultsRow::AddedComponentToRemove)
579             Если (!ChildRow->GetIsNodeChecked())
581               Если (UActorComponent* Component = Cast<UActorComponent>(ChildRow->GetWorldObject()))
583                 Вызывает NewComponentSelection.EditorWorldComponentsToRemove.Remove(Component)
587           Иначе
587             Если (ChildRowType == FLevelSnapshotsEditorResultsRow::RemovedComponentToAdd)
589               Если (!ChildRow->GetIsNodeChecked())
591                 Если (UActorComponent* Component = Cast<UActorComponent>(ChildRow->GetWorldObject()))
593                   Вызывает NewComponentSelection.SnapshotComponentsToAdd.Remove(Component)
599 Если (UncheckedChildPropertyNodes.Num())
601   Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& ChildRow : UncheckedChildPropertyNodes)
603     Если (ChildRow.IsValid())
605       Объявляет — FLevelSnapshotPropertyChain Chain = ChildRow->GetPropertyChain();
607       Вызывает CheckedNodeFieldPaths.RemoveProperty(&Chain)
611   Если (CheckedNodeFieldPaths.IsEmpty())
613     Вызывает SelectionMap.RemoveObjectPropertiesFromMap(WorldObject)
615   Иначе
617     Вызывает SelectionMap.AddObjectProperties(WorldObject, CheckedNodeFieldPaths)
621 Если (OldComponentSelection)
623   Если (AActor* AsActor = Cast<AActor>(WorldObject))
625     Вызывает SelectionMap.RemoveComponentSelection(AsActor)
626     Вызывает SelectionMap.AddComponentSelection(AsActor, NewComponentSelection)
```

<a id="sym-885354"></a>

## SLevelSnapshotsEditorResults::GetSearchStringFromSearchInputField

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 691 · function

```
FString SLevelSnapshotsEditorResults::GetSearchStringFromSearchInputField() const
```

AST · строки 691–695

```
693 Возвращает ensureAlwaysMsgf(ResultsSearchBoxPtr.IsValid(), TEXT("%hs: ResultsSearchBoxPtr is not valid. Check to make sure it was created."), __FUNCTION__) ? ResultsSearchBoxPtr->GetText().ToString() : ""
```

<a id="sym-885355"></a>

## SLevelSnapshotsEditorResults::GetEditorDataPtr

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 697 · function

```
ULevelSnapshotsEditorData * SLevelSnapshotsEditorResults::GetEditorDataPtr() const
```

AST · строки 697–700

```
699 Возвращает EditorDataPtr.IsValid() ? EditorDataPtr.Get() : nullptr
```

<a id="sym-885356"></a>

## SLevelSnapshotsEditorResults::GetLevelSnapshotsAppropriatePropertyRowGeneratorArgs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 702 · function

```
FPropertyRowGeneratorArgs SLevelSnapshotsEditorResults::GetLevelSnapshotsAppropriatePropertyRowGeneratorArgs()
```

AST · строки 702–709

```
704 Объявляет — FPropertyRowGeneratorArgs Args;
705 Записывает в Args.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Show
706 Записывает в Args.bAllowMultipleTopLevelObjects значение false
708 Возвращает Args
```

<a id="sym-885357"></a>

## SLevelSnapshotsEditorResults::RegisterRowGenerator

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 711 · function

```
TWeakPtr<FRowGeneratorInfo> SLevelSnapshotsEditorResults::RegisterRowGenerator(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InBoundObject,const ELevelSnapshotsObjectType InGeneratorType,FPropertyEditorModule & PropertyEditorModule)
```

AST · строки 711–731

```
719 Объявляет — auto ValidationLambda = ([](const FRootPropertyNodeList& PropertyNodeList) { return true; });
721 Объявляет — const TSharedRef<IPropertyRowGenerator>& RowGeneratorObject = PropertyEditorModule.CreatePropertyRowGenerator(GetLevelSnapshotsAppropriatePropertyRowGeneratorArgs());
724 Вызывает RowGeneratorObject->SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes::CreateLambda(MoveTemp(ValidationLambda)))
726 Объявляет — const TSharedRef<FRowGeneratorInfo> NewGeneratorInfo = MakeShared<FRowGeneratorInfo>(FRowGeneratorInfo(InBoundObject, InGeneratorType, RowGeneratorObject));
728 Вызывает RegisteredRowGenerators.Add(NewGeneratorInfo)
730 Возвращает NewGeneratorInfo
```

<a id="sym-885358"></a>

## SLevelSnapshotsEditorResults::RegisterRowGenerator::__anon76b8f72e0902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 719 · function

```
SLevelSnapshotsEditorResults::RegisterRowGenerator::__anon76b8f72e0902(const FRootPropertyNodeList& PropertyNodeList)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — []
719 Возвращает true
```

<a id="sym-885359"></a>

## SLevelSnapshotsEditorResults::CleanUpGenerators

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 733 · function

```
void SLevelSnapshotsEditorResults::CleanUpGenerators(const bool bShouldKeepMemoryAllocated)
```

AST · строки 733–752

```
735 Перебор — for (TSharedPtr<FRowGeneratorInfo>& Generator : RegisteredRowGenerators)
737   Если (Generator.IsValid())
739     Вызывает Generator->FlushReferences()
740     Вызывает Generator.Reset()
744 Если (bShouldKeepMemoryAllocated)
746   Вызывает RegisteredRowGenerators.Reset()
748 Иначе
750   Вызывает RegisteredRowGenerators.Empty()
```

<a id="sym-885360"></a>

## SLevelSnapshotsEditorResults::FindRowStateMemoryByPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 754 · function

```
bool SLevelSnapshotsEditorResults::FindRowStateMemoryByPath(const FString & InPath,FLevelSnapshotsEditorResultsRowStateMemory & OutRowStateMemory)
```

AST · строки 754–772

```
756 Если (RowStateMemory.Num())
758   Объявляет — const AlgoImpl::TRangePointerType<TSet<TSharedPtr<FLevelSnapshotsEditorResultsRowStateMemory>>>::Type& FindResult = Algo::FindByPredicate(RowStateMemory, [&InPath](const TSharedPtr<FLevelSnapshotsEditorResultsRowStateMemory>& InRowStateMemory) { return InRowStateMemory->PathToRow.Equals(InPath); });
764   Если (FindResult)
766     Записывает в OutRowStateMemory значение *FindResult->Get()
767     Возвращает true
771 Возвращает false
```

<a id="sym-885361"></a>

## SLevelSnapshotsEditorResults::FindRowStateMemoryByPath::__anon76b8f72e0a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 760 · function

```
SLevelSnapshotsEditorResults::FindRowStateMemoryByPath::__anon76b8f72e0a02(const TSharedPtr<FLevelSnapshotsEditorResultsRowStateMemory>& InRowStateMemory)
```

Лямбда AST · строки 760–762

```
759 Захват лямбды — [&InPath]
761 Возвращает InRowStateMemory->PathToRow.Equals(InPath)
```

<a id="sym-885362"></a>

## SLevelSnapshotsEditorResults::AddRowStateToRowStateMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 774 · function

```
void SLevelSnapshotsEditorResults::AddRowStateToRowStateMemory(const TSharedPtr<FLevelSnapshotsEditorResultsRowStateMemory> InRowStateMemory)
```

Передаёт управление RowStateMemory.Add с аргументами InRowStateMemory. Сам вызов записан как отдельная инструкция.

AST · строки 774–778

```
777 Вызывает RowStateMemory.Add(InRowStateMemory)
```

<a id="sym-885363"></a>

## SLevelSnapshotsEditorResults::GenerateRowStateMemoryRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 780 · function

```
void SLevelSnapshotsEditorResults::GenerateRowStateMemoryRecursively()
```

AST · строки 780–808

```
782 Операция — struct Local { static void GenerateRowStateMemory(const TSharedRef<SLevelSnapshotsEditorResults>& InResultsView, const TSharedPtr<FLevelSnapshotsEditorResultsRow>& Row) { if (!Row.IsValid()) { return; } InResultsView->AddRowStateToRowStateMemory( MakeShared<FLevelSnapshotsEditorResultsRowStateMemory>(Row->GetOrGenerateRowPath(), Row->GetIsTreeViewItemExpanded(), Row->GetWidgetCheckedState())); for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : Row->GetChildRows()) { GenerateRowStateMemory(InResultsView, ChildRow); } } }
802 Вызывает RowStateMemory.Reset()
804 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& Row : TreeViewRootHeaderObjects)
806   Вызывает Local::GenerateRowStateMemory(SharedThis(this), Row)
```

<a id="sym-885364"></a>

## SLevelSnapshotsEditorResults::GenerateRowStateMemoryRecursively::Local::GenerateRowStateMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 784 · function

```
void SLevelSnapshotsEditorResults::GenerateRowStateMemoryRecursively::Local::GenerateRowStateMemory(const TSharedRef<SLevelSnapshotsEditorResults> & InResultsView,const TSharedPtr<FLevelSnapshotsEditorResultsRow> & Row)
```

AST · строки 784–798

```
786 Если (!Row.IsValid())
788   Завершает вызов без значения
791 Вызывает InResultsView->AddRowStateToRowStateMemory( MakeShared<FLevelSnapshotsEditorResultsRowStateMemory>(Row->GetOrGenerateRowPath(), Row->GetIsTreeViewItemExpanded(), Row->GetWidgetCheckedState()))
794 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : Row->GetChildRows())
796   Вызывает GenerateRowStateMemory(InResultsView, ChildRow)
```

<a id="sym-885365"></a>

## SLevelSnapshotsEditorResults::GetOrCreateDummyRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 810 · function

```
FLevelSnapshotsEditorResultsRowPtr & SLevelSnapshotsEditorResults::GetOrCreateDummyRow()
```

Границы Ctags · строки 810–820

```
812 Если (!DummyRow.IsValid())
814   Записывает в DummyRow значение MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow( FText::FromString("Dummy"), FLevelSnapshotsEditorResultsRow::None, ECheckBoxState::Undetermined, SharedThis(this)))
819 Возвращает DummyRow
```

<a id="sym-885366"></a>

## SLevelSnapshotsEditorResults::GenerateTreeView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 822 · function

```
void SLevelSnapshotsEditorResults::GenerateTreeView(const bool bSnapshotHasChanged)
```

AST · строки 822–908

```
824 Если (!ensure(EditorDataPtr.IsValid()) || !ensure(TreeViewPtr.IsValid()))
826   Завершает вызов без значения
829 Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(GenerateTreeView)
831 Если (bSnapshotHasChanged)
833   Вызывает RowStateMemory.Empty()
835 Иначе
837   Вызывает GenerateRowStateMemoryRecursively()
840 Вызывает FlushMemory(!bSnapshotHasChanged)
842 Объявляет — UFilteredResults* FilteredResults = EditorDataPtr->GetFilterResults();
843 Вызывает FilteredResults->UpdateFilteredResults(EditorDataPtr->GetEditorWorld())
845 Записывает в FilterListData значение FilteredResults->GetFilteredData()
846 Записывает в SplitterManagerPtr значение MakeShared<FLevelSnapshotsEditorResultsSplitterManager>(FLevelSnapshotsEditorResultsSplitterManager())
849 Если (FilterListData.HasAnyModifiedActors())
851   Объявляет — FLevelSnapshotsEditorResultsRowPtr ModifiedActorsHeader = MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow(FText::GetEmpty(), FLevelSnapshotsEditorResultsRow::TreeViewHeader, ECheckBoxState::Checked, SharedThis(this)));
853   Вызывает ModifiedActorsHeader->InitHeaderRow(FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsTreeViewHeaderType::HeaderType_ModifiedActors, { LOCTEXT("ColumnName_ModifiedActors", "Modified Actors"), LOCTEXT("ColumnName_CurrentValue", "Current Value"), LOCTEXT("ColumnName_ValueToRestore", "Value to Restore") })
859   Если (GenerateTreeViewChildren_ModifiedActors(ModifiedActorsHeader))
861     Вызывает TreeViewRootHeaderObjects.Add(ModifiedActorsHeader)
863   Иначе
865     Вызывает ModifiedActorsHeader.Reset()
869 Если (FilterListData.GetAddedWorldActors_AllowedByFilter().Num())
871   Объявляет — FLevelSnapshotsEditorResultsRowPtr AddedActorsHeader = MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow(FText::GetEmpty(), FLevelSnapshotsEditorResultsRow::TreeViewHeader, ECheckBoxState::Checked, SharedThis(this)));
873   Вызывает AddedActorsHeader->InitHeaderRow(FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsTreeViewHeaderType::HeaderType_AddedActors, { LOCTEXT("ColumnName_ActorsToRemove", "Actors to Remove") })
876   Если (GenerateTreeViewChildren_AddedActors(AddedActorsHeader))
878     Вызывает TreeViewRootHeaderObjects.Add(AddedActorsHeader)
880   Иначе
882     Вызывает AddedActorsHeader.Reset()
886 Если (FilterListData.GetRemovedOriginalActorPaths_AllowedByFilter().Num())
888   Объявляет — FLevelSnapshotsEditorResultsRowPtr RemovedActorsHeader = MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow(FText::GetEmpty(), FLevelSnapshotsEditorResultsRow::TreeViewHeader, ECheckBoxState::Checked, SharedThis(this)));
890   Вызывает RemovedActorsHeader->InitHeaderRow(FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsTreeViewHeaderType::HeaderType_RemovedActors, { LOCTEXT("ColumnName_ActorsToAdd", "Actors to Add") })
893   Если (GenerateTreeViewChildren_RemovedActors(RemovedActorsHeader))
895     Вызывает TreeViewRootHeaderObjects.Add(RemovedActorsHeader)
897   Иначе
899     Вызывает RemovedActorsHeader.Reset()
903 Вызывает TreeViewPtr->RequestListRefresh()
904 Вызывает UpdateSnapshotInformationText()
907 Вызывает ExecuteResultsViewSearchOnAllActors(GetSearchStringFromSearchInputField())
```

<a id="sym-885367"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 910 · function

```
bool SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors(FLevelSnapshotsEditorResultsRowPtr ModifiedActorsHeader)
```

AST · строки 910–983

```
912 Вызывает check(ModifiedActorsHeader)
914 Вызывает FilterListData.ForEachModifiedActor([this, &ModifiedActorsHeader](AActor* WorldActor) { if (!UE::LevelSnapshots::Restorability::IsActorDesirableForCapture(WorldActor)) { return; } const FPropertySelectionMap& ModifiedSelectedActors = FilterListData.GetModifiedEditorObjectsSelectedProperties_AllowedByFilter(); if (!ModifiedSelectedActors.HasChanges(WorldActor)) { return; } // Create group const FString& ActorName = WorldActor->GetActorLabel(); FLevelSnapshotsEditorResultsRowPtr NewActorGroup = MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow( FText::FromString(ActorName), FLevelSnapshotsEditorResultsRow::ModifiedActorGroup, ECheckBoxState::Checked, SharedThis(this), ModifiedActorsHeader) ); TWeakObjectPtr<AActor> WeakSnapshotActor = FilterListData.GetSnapshotCounterpartFor(WorldActor); NewActorGroup->InitActorRow(WeakSnapshotActor.IsValid() ? WeakSnapshotActor.Get() : nullptr, WorldActor); ModifiedActorsHeader->AddToChildRows(NewActorGroup); TreeViewModifiedActorGroupObjects.Add(NewActorGroup); struct Local { static void RecursivelyIterateOverSubObjectsAndReturnSearchTerms(UObject* InObject, const FPropertySelectionMap& InSelectionMap, FString& NewCachedSearchTerms) { TArray<UObject*> SubObjects = InSelectionMap.GetDirectSubobjectsWithProperties(InObject); if (SubObjects.Num()) { for (UObject* SubObject : SubObjects) { if (const FPropertySelection* SubObjectProperties = InSelectionMap.GetObjectSelection(SubObject).GetPropertySelection()) { NewCachedSearchTerms += " " + SubObject->GetName(); for (const TFieldPath<FProperty>& LeafProperty : SubObjectProperties->GetSelectedLeafProperties()) { NewCachedSearchTerms += " " + LeafProperty.ToString(); } } RecursivelyIterateOverSubObjectsAndReturnSearchTerms(SubObject, InSelectionMap, NewCachedSearchTerms); } } } }; // Cache search terms using the desired leaf properties for each object newly added to ModifiedActorsSelectedProperties this loop FString NewCachedSearchTerms = WorldActor->GetHumanReadableName(); if (const FPropertySelection* ActorProperties = ModifiedSelectedActors.GetObjectSelection(WorldActor).GetPropertySelection()) { for (const TFieldPath<FProperty>& LeafProperty : ActorProperties->GetSelectedLeafProperties()) { NewCachedSearchTerms += " " + LeafProperty.ToString(); } } Local::RecursivelyIterateOverSubObjectsAndReturnSearchTerms(WorldActor, ModifiedSelectedActors, NewCachedSearchTerms); NewActorGroup->SetCachedSearchTerms(NewCachedSearchTerms); })
982 Возвращает TreeViewModifiedActorGroupObjects.Num() > 0
```

<a id="sym-885368"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors::__anon76b8f72e0b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 915 · function

```
SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors::__anon76b8f72e0b02(AActor* WorldActor)
```

Лямбда AST · строки 915–980

```
914 Захват лямбды — [this, &ModifiedActorsHeader]
916 Если (!UE::LevelSnapshots::Restorability::IsActorDesirableForCapture(WorldActor))
918   Завершает вызов без значения
921 Объявляет — const FPropertySelectionMap& ModifiedSelectedActors = FilterListData.GetModifiedEditorObjectsSelectedProperties_AllowedByFilter();
922 Если (!ModifiedSelectedActors.HasChanges(WorldActor))
924   Завершает вызов без значения
929 Объявляет — const FString& ActorName = WorldActor->GetActorLabel();
930 Объявляет — FLevelSnapshotsEditorResultsRowPtr NewActorGroup = MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow( FText::FromString(ActorName), FLevelSnapshotsEditorResultsRow::ModifiedActorGroup, ECheckBoxState::Checked, SharedThis(this), ModifiedActorsHeader) );
937 Объявляет — TWeakObjectPtr<AActor> WeakSnapshotActor = FilterListData.GetSnapshotCounterpartFor(WorldActor);
938 Вызывает NewActorGroup->InitActorRow(WeakSnapshotActor.IsValid() ? WeakSnapshotActor.Get() : nullptr, WorldActor)
939 Вызывает ModifiedActorsHeader->AddToChildRows(NewActorGroup)
941 Вызывает TreeViewModifiedActorGroupObjects.Add(NewActorGroup)
943 Операция — struct Local { static void RecursivelyIterateOverSubObjectsAndReturnSearchTerms(UObject* InObject, const FPropertySelectionMap& InSelectionMap, FString& NewCachedSearchTerms) { TArray<UObject*> SubObjects = InSelectionMap.GetDirectSubobjectsWithProperties(InObject); if (SubObjects.Num()) { for (UObject* SubObject : SubObjects) { if (const FPropertySelection* SubObjectProperties = InSelectionMap.GetObjectSelection(SubObject).GetPropertySelection()) { NewCachedSearchTerms += " " + SubObject->GetName(); for (const TFieldPath<FProperty>& LeafProperty : SubObjectProperties->GetSelectedLeafProperties()) { NewCachedSearchTerms += " " + LeafProperty.ToString(); } } RecursivelyIterateOverSubObjectsAndReturnSearchTerms(SubObject, InSelectionMap, NewCachedSearchTerms); } } } }
969 Объявляет — FString NewCachedSearchTerms = WorldActor->GetHumanReadableName();
970 Если (const FPropertySelection* ActorProperties = ModifiedSelectedActors.GetObjectSelection(WorldActor).GetPropertySelection())
972   Перебор — for (const TFieldPath<FProperty>& LeafProperty : ActorProperties->GetSelectedLeafProperties())
974     Обновляет NewCachedSearchTerms операцией += с " " + LeafProperty.ToString()
978 Вызывает Local::RecursivelyIterateOverSubObjectsAndReturnSearchTerms(WorldActor, ModifiedSelectedActors, NewCachedSearchTerms)
979 Вызывает NewActorGroup->SetCachedSearchTerms(NewCachedSearchTerms)
```

<a id="sym-885369"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors::__anon76b8f72e0b02::Local::RecursivelyIterateOverSubObjectsAndReturnSearchTerms

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 945 · function

```
void SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors::__anon76b8f72e0b02::Local::RecursivelyIterateOverSubObjectsAndReturnSearchTerms(UObject * InObject,const FPropertySelectionMap & InSelectionMap,FString & NewCachedSearchTerms)
```

AST · строки 945–965

```
947 Объявляет — TArray<UObject*> SubObjects = InSelectionMap.GetDirectSubobjectsWithProperties(InObject);
949 Если (SubObjects.Num())
951   Перебор — for (UObject* SubObject : SubObjects)
953     Если (const FPropertySelection* SubObjectProperties = InSelectionMap.GetObjectSelection(SubObject).GetPropertySelection())
955       Обновляет NewCachedSearchTerms операцией += с " " + SubObject->GetName()
956       Перебор — for (const TFieldPath<FProperty>& LeafProperty : SubObjectProperties->GetSelectedLeafProperties())
958         Обновляет NewCachedSearchTerms операцией += с " " + LeafProperty.ToString()
962     Вызывает RecursivelyIterateOverSubObjectsAndReturnSearchTerms(SubObject, InSelectionMap, NewCachedSearchTerms)
```

<a id="sym-885370"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_AddedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 985 · function

```
bool SLevelSnapshotsEditorResults::GenerateTreeViewChildren_AddedActors(FLevelSnapshotsEditorResultsRowPtr AddedActorsHeader)
```

AST · строки 985–1008

```
987 Вызывает check(AddedActorsHeader)
989 Перебор — for (const TWeakObjectPtr<AActor>& Actor : FilterListData.GetAddedWorldActors_AllowedByFilter())
991   Если (!Actor.IsValid())
993     Переходит к следующей итерации — continue;
997   Объявляет — FLevelSnapshotsEditorResultsRowPtr NewActorRow = MakeShared<FLevelSnapshotsEditorResultsRow>( FLevelSnapshotsEditorResultsRow( FText::FromString(Actor.Get()->GetActorLabel()), FLevelSnapshotsEditorResultsRow::AddedActorToRemove, ECheckBoxState::Checked, SharedThis(this), AddedActorsHeader));
1000   Вызывает NewActorRow->InitAddedActorRow(Actor.Get())
1002   Вызывает AddedActorsHeader->AddToChildRows(NewActorRow)
1004   Вызывает TreeViewAddedActorGroupObjects.Add(NewActorRow)
1007 Возвращает TreeViewAddedActorGroupObjects.Num() > 0
```

<a id="sym-885371"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_RemovedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1010 · function

```
bool SLevelSnapshotsEditorResults::GenerateTreeViewChildren_RemovedActors(FLevelSnapshotsEditorResultsRowPtr RemovedActorsHeader)
```

AST · строки 1010–1035

```
1012 Если (!ensure(RemovedActorsHeader && EditorDataPtr.IsValid() && EditorDataPtr->GetActiveSnapshot() != nullptr))
1014   Возвращает false
1017 Объявляет — const TObjectPtr<ULevelSnapshot> ActiveSnapshot = EditorDataPtr->GetActiveSnapshot();
1018 Перебор — for (const FSoftObjectPath& ActorPath : FilterListData.GetRemovedOriginalActorPaths_AllowedByFilter())
1020   Объявляет — const FString ActorName = ActiveSnapshot->GetActorLabel(ActorPath);
1021   Объявляет — FLevelSnapshotsEditorResultsRowPtr NewActorRow = MakeShared<FLevelSnapshotsEditorResultsRow>( FText::FromString(ActorName), FLevelSnapshotsEditorResultsRow::RemovedActorToAdd, ECheckBoxState::Checked, SharedThis(this), RemovedActorsHeader );
1029   Вызывает NewActorRow->InitRemovedActorRow(ActorPath)
1030   Вызывает RemovedActorsHeader->AddToChildRows(NewActorRow)
1031   Вызывает TreeViewRemovedActorGroupObjects.Add(NewActorRow)
1034 Возвращает TreeViewRemovedActorGroupObjects.Num() > 0
```

<a id="sym-885372"></a>

## SLevelSnapshotsEditorResults::SetAllActorGroupsCollapsed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1037 · function

```
FReply SLevelSnapshotsEditorResults::SetAllActorGroupsCollapsed()
```

AST · строки 1037–1054

```
1039 Если (TreeViewPtr.IsValid())
1041   Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& RootRow : TreeViewModifiedActorGroupObjects)
1043     Если (!RootRow.IsValid())
1045       Переходит к следующей итерации — continue;
1048     Вызывает TreeViewPtr->SetItemExpansion(RootRow, false)
1049     Вызывает RootRow->SetIsTreeViewItemExpanded(false)
1053 Возвращает FReply::Handled()
```

<a id="sym-885373"></a>

## SLevelSnapshotsEditorResults::OnResultsViewSearchTextChanged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1056 · function

```
void SLevelSnapshotsEditorResults::OnResultsViewSearchTextChanged(const FText & Text) const
```

AST · строки 1056–1059

```
1058 Вызывает ExecuteResultsViewSearchOnAllActors(Text.ToString())
```

<a id="sym-885374"></a>

## SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnAllActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1061 · function

```
void SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnAllActors(const FString & SearchString) const
```

AST · строки 1061–1067

```
1064 Вызывает ExecuteResultsViewSearchOnSpecifiedActors(SearchString, TreeViewModifiedActorGroupObjects)
1065 Вызывает ExecuteResultsViewSearchOnSpecifiedActors(SearchString, TreeViewAddedActorGroupObjects)
1066 Вызывает ExecuteResultsViewSearchOnSpecifiedActors(SearchString, TreeViewRemovedActorGroupObjects)
```

<a id="sym-885375"></a>

## SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnSpecifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1069 · function

```
void SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnSpecifiedActors(const FString & SearchString,const TArray<TSharedPtr<FLevelSnapshotsEditorResultsRow>> & ActorRowsToConsider) const
```

AST · строки 1069–1090

```
1072 Объявляет — TArray<FString> Tokens;
1075 Вызывает SearchString.ParseIntoArray(Tokens, TEXT(" "), true)
1077 Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& ChildRow : ActorRowsToConsider)
1079   Если (!ensure(ChildRow.IsValid()))
1081     Переходит к следующей итерации — continue;
1084   Объявляет — const bool bGroupMatch = ChildRow->MatchSearchTokensToSearchTerms(Tokens);
1088   Вызывает ChildRow->ExecuteSearchOnChildNodes(bGroupMatch ? "" : SearchString)
```

<a id="sym-885376"></a>

## SLevelSnapshotsEditorResults::DoesTreeViewHaveVisibleChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1092 · function

```
bool SLevelSnapshotsEditorResults::DoesTreeViewHaveVisibleChildren() const
```

AST · строки 1092–1108

```
1094 Если (TreeViewPtr.IsValid())
1096   Перебор — for (const TSharedPtr<FLevelSnapshotsEditorResultsRow>& Header : TreeViewRootHeaderObjects)
1098     Объявляет — const EVisibility HeaderVisibility = Header->GetDesiredVisibility();
1100     Если (HeaderVisibility != EVisibility::Hidden && HeaderVisibility != EVisibility::Collapsed)
1102       Возвращает true
1107 Возвращает false
```

<a id="sym-885377"></a>

## SLevelSnapshotsEditorResults::SetTreeViewItemExpanded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1110 · function

```
void SLevelSnapshotsEditorResults::SetTreeViewItemExpanded(const TSharedPtr<FLevelSnapshotsEditorResultsRow> & RowToExpand,const bool bNewExpansion) const
```

AST · строки 1110–1116

```
1112 Если (TreeViewPtr.IsValid())
1114   Вызывает TreeViewPtr->SetItemExpansion(RowToExpand, bNewExpansion)
```

<a id="sym-885378"></a>

## SLevelSnapshotsEditorResults::OnGetRowChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1118 · function

```
void SLevelSnapshotsEditorResults::OnGetRowChildren(FLevelSnapshotsEditorResultsRowPtr Row,TArray<FLevelSnapshotsEditorResultsRowPtr> & OutChildren)
```

AST · строки 1118–1147

```
1120 Если (Row.IsValid())
1122   Если (Row->GetHasGeneratedChildren() || Row->GetRowType() != FLevelSnapshotsEditorResultsRow::ModifiedActorGroup)
1124     Записывает в OutChildren значение Row->GetChildRows()
1126   Иначе
1128     Если (Row->GetIsTreeViewItemExpanded())
1130       Объявляет — FPropertySelectionMap PropertySelectionMap = FilterListData.GetModifiedEditorObjectsSelectedProperties_AllowedByFilter();
1131       Вызывает Row->GenerateModifiedActorGroupChildren(PropertySelectionMap)
1133       Записывает в OutChildren значение Row->GetChildRows()
1135     Иначе
1137       Вызывает OutChildren.Add(GetOrCreateDummyRow())
1141   Если (Row->GetShouldExpandAllChildren())
1143     Вызывает SetChildExpansionRecursively(Row, true)
1144     Вызывает Row->SetShouldExpandAllChildren(false)
```

<a id="sym-885379"></a>

## SLevelSnapshotsEditorResults::OnRowChildExpansionChange

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1149 · function

```
void SLevelSnapshotsEditorResults::OnRowChildExpansionChange(FLevelSnapshotsEditorResultsRowPtr Row,const bool bIsExpanded,const bool bIsRecursive) const
```

AST · строки 1149–1171

```
1151 Если (Row.IsValid())
1153   Если (bIsRecursive)
1155     Если (bIsExpanded)
1157       Если (Row->GetRowType() != FLevelSnapshotsEditorResultsRow::TreeViewHeader)
1159         Вызывает Row->SetShouldExpandAllChildren(true)
1162     Иначе
1164       Вызывает SetChildExpansionRecursively(Row, bIsExpanded)
1168   Вызывает TreeViewPtr->SetItemExpansion(Row, bIsExpanded)
1169   Вызывает Row->SetIsTreeViewItemExpanded(bIsExpanded)
```

<a id="sym-885380"></a>

## SLevelSnapshotsEditorResults::SetChildExpansionRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.cpp, строка 1173 · function

```
void SLevelSnapshotsEditorResults::SetChildExpansionRecursively(const FLevelSnapshotsEditorResultsRowPtr & InRow,const bool bNewIsExpanded) const
```

AST · строки 1173–1185

```
1175 Если (InRow.IsValid())
1177   Перебор — for (const FLevelSnapshotsEditorResultsRowPtr& Child : InRow->GetChildRows())
1179     Вызывает TreeViewPtr->SetItemExpansion(Child, bNewIsExpanded)
1180     Вызывает Child->SetIsTreeViewItemExpanded(bNewIsExpanded)
1182     Вызывает SetChildExpansionRecursively(Child, bNewIsExpanded)
```

<a id="sym-885381"></a>

## SLevelSnapshotsEditorResults::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 31 · function

```
SLevelSnapshotsEditorResults::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorResults)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-885382"></a>

## SLevelSnapshotsEditorResults::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 34 · prototype

```
SLevelSnapshotsEditorResults::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885383"></a>

## SLevelSnapshotsEditorResults::BuildShowOptionsMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 40 · prototype

```
FMenuBuilder SLevelSnapshotsEditorResults::BuildShowOptionsMenu()
```

[Разбор связанной реализации](symbols-0886.md#sym-885337)

<a id="sym-885384"></a>

## SLevelSnapshotsEditorResults::SetShowFilteredRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 42 · prototype

```
void SLevelSnapshotsEditorResults::SetShowFilteredRows(const bool bNewSetting)
```

[Разбор связанной реализации](symbols-0886.md#sym-885340)

<a id="sym-885385"></a>

## SLevelSnapshotsEditorResults::SetShowUnselectedRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 43 · prototype

```
void SLevelSnapshotsEditorResults::SetShowUnselectedRows(const bool bNewSetting)
```

[Разбор связанной реализации](symbols-0886.md#sym-885341)

<a id="sym-885386"></a>

## SLevelSnapshotsEditorResults::GetShowFilteredRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 45 · prototype

```
bool SLevelSnapshotsEditorResults::GetShowFilteredRows() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885342)

<a id="sym-885387"></a>

## SLevelSnapshotsEditorResults::GetShowUnselectedRows

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 46 · prototype

```
bool SLevelSnapshotsEditorResults::GetShowUnselectedRows() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885343)

<a id="sym-885388"></a>

## SLevelSnapshotsEditorResults::FlushMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 48 · prototype

```
void SLevelSnapshotsEditorResults::FlushMemory(const bool bShouldKeepMemoryAllocated)
```

[Разбор связанной реализации](symbols-0886.md#sym-885344)

<a id="sym-885389"></a>

## SLevelSnapshotsEditorResults::GetSelectedLevelSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 50 · prototype

```
TOptional<ULevelSnapshot * > SLevelSnapshotsEditorResults::GetSelectedLevelSnapshot() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885345)

<a id="sym-885390"></a>

## SLevelSnapshotsEditorResults::OnSnapshotSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 52 · prototype

```
void SLevelSnapshotsEditorResults::OnSnapshotSelected(ULevelSnapshot * InLevelSnapshot)
```

[Разбор связанной реализации](symbols-0886.md#sym-885346)

<a id="sym-885391"></a>

## SLevelSnapshotsEditorResults::RefreshResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 53 · prototype

```
void SLevelSnapshotsEditorResults::RefreshResults(const bool bSnapshotHasChanged=false)
```

[Разбор связанной реализации](symbols-0886.md#sym-885347)

<a id="sym-885392"></a>

## SLevelSnapshotsEditorResults::OnClickApplyToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 54 · prototype

```
FReply SLevelSnapshotsEditorResults::OnClickApplyToWorld()
```

[Разбор связанной реализации](symbols-0886.md#sym-885348)

<a id="sym-885393"></a>

## SLevelSnapshotsEditorResults::UpdateSnapshotNameText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 56 · prototype

```
void SLevelSnapshotsEditorResults::UpdateSnapshotNameText(const TOptional<ULevelSnapshot * > & InLevelSnapshot) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885349)

<a id="sym-885394"></a>

## SLevelSnapshotsEditorResults::UpdateSnapshotInformationText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 57 · prototype

```
void SLevelSnapshotsEditorResults::UpdateSnapshotInformationText()
```

[Разбор связанной реализации](symbols-0886.md#sym-885350)

<a id="sym-885395"></a>

## SLevelSnapshotsEditorResults::RefreshScroll

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 59 · prototype

```
void SLevelSnapshotsEditorResults::RefreshScroll() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885351)

<a id="sym-885396"></a>

## SLevelSnapshotsEditorResults::BuildSelectionSetFromSelectedPropertiesInEachActorGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 62 · prototype

```
void SLevelSnapshotsEditorResults::BuildSelectionSetFromSelectedPropertiesInEachActorGroup()
```

[Разбор связанной реализации](symbols-0886.md#sym-885352)

Комментарий исходника

```
This method builds a selection set of all visible and checked properties to pass back to apply to the world.
```

<a id="sym-885397"></a>

## SLevelSnapshotsEditorResults::GetSearchStringFromSearchInputField

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 64 · prototype

```
FString SLevelSnapshotsEditorResults::GetSearchStringFromSearchInputField() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885354)

<a id="sym-885398"></a>

## SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnAllActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 65 · prototype

```
void SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnAllActors(const FString & SearchString) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885374)

<a id="sym-885399"></a>

## SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnSpecifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 66 · prototype

```
void SLevelSnapshotsEditorResults::ExecuteResultsViewSearchOnSpecifiedActors(const FString & SearchString,const TArray<TSharedPtr<FLevelSnapshotsEditorResultsRow>> & ActorRowsToConsider) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885375)

<a id="sym-885400"></a>

## SLevelSnapshotsEditorResults::DoesTreeViewHaveVisibleChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 68 · prototype

```
bool SLevelSnapshotsEditorResults::DoesTreeViewHaveVisibleChildren() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885376)

<a id="sym-885401"></a>

## SLevelSnapshotsEditorResults::SetTreeViewItemExpanded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 70 · prototype

```
void SLevelSnapshotsEditorResults::SetTreeViewItemExpanded(const TSharedPtr<FLevelSnapshotsEditorResultsRow> & RowToExpand,const bool bNewExpansion) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885377)

<a id="sym-885402"></a>

## SLevelSnapshotsEditorResults::GetEditorDataPtr

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 72 · prototype

```
ULevelSnapshotsEditorData * SLevelSnapshotsEditorResults::GetEditorDataPtr() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885355)

<a id="sym-885403"></a>

## SLevelSnapshotsEditorResults::GetLevelSnapshotsAppropriatePropertyRowGeneratorArgs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 76 · prototype

```
FPropertyRowGeneratorArgs SLevelSnapshotsEditorResults::GetLevelSnapshotsAppropriatePropertyRowGeneratorArgs()
```

[Разбор связанной реализации](symbols-0886.md#sym-885356)

<a id="sym-885404"></a>

## SLevelSnapshotsEditorResults::RegisterRowGenerator

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 80 · prototype

```
TWeakPtr<FRowGeneratorInfo> SLevelSnapshotsEditorResults::RegisterRowGenerator(const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InBoundObject,const ELevelSnapshotsObjectType InGeneratorType,FPropertyEditorModule & PropertyEditorModule)
```

[Разбор связанной реализации](symbols-0886.md#sym-885357)

Комментарий исходника

```
This method should be used in place of the PropertyEditorModule's CreatePropertyRowGenerator
because the returned generator is put into a struct managed by the Results View.
```

<a id="sym-885405"></a>

## SLevelSnapshotsEditorResults::CleanUpGenerators

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 84 · prototype

```
void SLevelSnapshotsEditorResults::CleanUpGenerators(const bool bShouldKeepMemoryAllocated)
```

[Разбор связанной реализации](symbols-0886.md#sym-885359)

<a id="sym-885406"></a>

## SLevelSnapshotsEditorResults::FindRowStateMemoryByPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 86 · prototype

```
bool SLevelSnapshotsEditorResults::FindRowStateMemoryByPath(const FString & InPath,FLevelSnapshotsEditorResultsRowStateMemory & OutRowStateMemory)
```

[Разбор связанной реализации](symbols-0886.md#sym-885360)

<a id="sym-885407"></a>

## SLevelSnapshotsEditorResults::AddRowStateToRowStateMemory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 87 · prototype

```
void SLevelSnapshotsEditorResults::AddRowStateToRowStateMemory(const TSharedPtr<FLevelSnapshotsEditorResultsRowStateMemory> InRowStateMemory)
```

[Разбор связанной реализации](symbols-0886.md#sym-885362)

<a id="sym-885408"></a>

## SLevelSnapshotsEditorResults::GenerateRowStateMemoryRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 88 · prototype

```
void SLevelSnapshotsEditorResults::GenerateRowStateMemoryRecursively()
```

[Разбор связанной реализации](symbols-0886.md#sym-885363)

<a id="sym-885409"></a>

## SLevelSnapshotsEditorResults::GetOrCreateDummyRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 92 · prototype

```
FLevelSnapshotsEditorResultsRowPtr & SLevelSnapshotsEditorResults::GetOrCreateDummyRow()
```

[Разбор связанной реализации](symbols-0886.md#sym-885365)

<a id="sym-885410"></a>

## SLevelSnapshotsEditorResults::SetAllActorGroupsCollapsed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 104 · prototype

```
FReply SLevelSnapshotsEditorResults::SetAllActorGroupsCollapsed()
```

[Разбор связанной реализации](symbols-0886.md#sym-885372)

<a id="sym-885411"></a>

## SLevelSnapshotsEditorResults::OnResultsViewSearchTextChanged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 108 · prototype

```
void SLevelSnapshotsEditorResults::OnResultsViewSearchTextChanged(const FText & Text) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885373)

<a id="sym-885412"></a>

## SLevelSnapshotsEditorResults::GenerateTreeView

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 128 · prototype

```
void SLevelSnapshotsEditorResults::GenerateTreeView(const bool bSnapshotHasChanged)
```

[Разбор связанной реализации](symbols-0886.md#sym-885366)

<a id="sym-885413"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 129 · prototype

```
bool SLevelSnapshotsEditorResults::GenerateTreeViewChildren_ModifiedActors(FLevelSnapshotsEditorResultsRowPtr ModifiedActorsHeader)
```

[Разбор связанной реализации](symbols-0886.md#sym-885367)

<a id="sym-885414"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_AddedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 130 · prototype

```
bool SLevelSnapshotsEditorResults::GenerateTreeViewChildren_AddedActors(FLevelSnapshotsEditorResultsRowPtr AddedActorsHeader)
```

[Разбор связанной реализации](symbols-0886.md#sym-885370)

<a id="sym-885415"></a>

## SLevelSnapshotsEditorResults::GenerateTreeViewChildren_RemovedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 131 · prototype

```
bool SLevelSnapshotsEditorResults::GenerateTreeViewChildren_RemovedActors(FLevelSnapshotsEditorResultsRowPtr RemovedActorsHeader)
```

[Разбор связанной реализации](symbols-0886.md#sym-885371)

<a id="sym-885416"></a>

## SLevelSnapshotsEditorResults::OnGetRowChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 133 · prototype

```
void SLevelSnapshotsEditorResults::OnGetRowChildren(FLevelSnapshotsEditorResultsRowPtr Row,TArray<FLevelSnapshotsEditorResultsRowPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0886.md#sym-885378)

<a id="sym-885417"></a>

## SLevelSnapshotsEditorResults::OnRowChildExpansionChange

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 134 · prototype

```
void SLevelSnapshotsEditorResults::OnRowChildExpansionChange(FLevelSnapshotsEditorResultsRowPtr Row,const bool bIsExpanded,const bool bIsRecursive=false) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885379)

<a id="sym-885418"></a>

## SLevelSnapshotsEditorResults::SetChildExpansionRecursively

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResults.h, строка 136 · prototype

```
void SLevelSnapshotsEditorResults::SetChildExpansionRecursively(const FLevelSnapshotsEditorResultsRowPtr & InRow,const bool bNewIsExpanded) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885380)

<a id="sym-885419"></a>

## SLevelSnapshotsEditorResultsRow::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 24 · function

```
void SLevelSnapshotsEditorResultsRow::Construct(const FArguments & InArgs,const TWeakPtr<FLevelSnapshotsEditorResultsRow> & InRow,const FLevelSnapshotsEditorResultsSplitterManagerPtr & InSplitterManagerPtr)
```

AST · строки 24–198

```
26 Вызывает check(InRow.IsValid())
28 Записывает в Item значение InRow
30 Объявляет — FLevelSnapshotsEditorResultsRowPtr PinnedItem = Item.Pin();
32 Записывает в SplitterManagerPtr значение InSplitterManagerPtr
33 Вызывает check(SplitterManagerPtr.IsValid())
35 Объявляет — TSharedPtr<IPropertyHandle> ItemHandle;
36 Вызывает PinnedItem->GetFirstValidPropertyHandle(ItemHandle)
37 Объявляет — const bool bHasValidHandle = ItemHandle.IsValid() && ItemHandle->IsValidHandle();
39 Объявляет — const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType RowType = PinnedItem->GetRowType();
40 Объявляет — const FText DisplayText = RowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInMap ? FText::GetEmpty() : PinnedItem->GetDisplayName();
42 Объявляет — const bool bIsHeaderRow = RowType == FLevelSnapshotsEditorResultsRow::TreeViewHeader;
43 Объявляет — const bool bIsAddedOrRemovedActorRow = RowType == FLevelSnapshotsEditorResultsRow::AddedActorToRemove || RowType == FLevelSnapshotsEditorResultsRow::RemovedActorToAdd;
44 Объявляет — const bool bIsAddedOrRemovedComponentRow = RowType == FLevelSnapshotsEditorResultsRow::AddedComponentToRemove || RowType == FLevelSnapshotsEditorResultsRow::RemovedComponentToAdd;
45 Объявляет — const bool bIsSinglePropertyInCollection = RowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInMap || RowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInSetOrArray;
48 Объявляет — const bool bDoesRowNeedSplitter = (RowType == FLevelSnapshotsEditorResultsRow::TreeViewHeader && PinnedItem->GetHeaderColumns().Num() > 1) || RowType == FLevelSnapshotsEditorResultsRow::StructInMap || RowType == FLevelSnapshotsEditorResultsRow::StructInSetOrArray || RowType == FLevelSnapshotsEditorResultsRow::StructGroup || (!bIsAddedOrRemovedActorRow && !bIsAddedOrRemovedComponentRow && !PinnedItem->DoesRowRepresentGroup());
53 Объявляет — const bool bIsSingleProperty = RowType == FLevelSnapshotsEditorResultsRow::SingleProperty || RowType == FLevelSnapshotsEditorResultsRow::SinglePropertyInStruct;
55 Объявляет — const bool bHasAtLeastOneValidNode = PinnedItem->GetWorldPropertyNode().IsValid() || PinnedItem->GetSnapshotPropertyNode().IsValid();
57 Объявляет — const bool bHasAtLeastOneCustomWidget = PinnedItem->HasCustomWidget(ELevelSnapshotsObjectType::ObjectType_World) || PinnedItem->HasCustomWidget(ELevelSnapshotsObjectType::ObjectType_Snapshot);
59 Объявляет — const bool bIsParentRowCheckboxHidden = PinnedItem->GetDirectParentRow().IsValid() && PinnedItem->GetDirectParentRow().Pin()->GetShouldCheckboxBeHidden();
61 Вызывает PinnedItem->SetShouldCheckboxBeHidden( bIsSinglePropertyInCollection || RowType == FLevelSnapshotsEditorResultsRow::StructInSetOrArray || RowType == FLevelSnapshotsEditorResultsRow::StructInMap || bIsParentRowCheckboxHidden || (bIsSingleProperty && !bHasAtLeastOneValidNode && !bHasAtLeastOneCustomWidget))
65 Объявляет — FText Tooltip = bHasValidHandle ? ItemHandle->GetToolTipText() : PinnedItem->GetTooltip();
66 Если (bIsSinglePropertyInCollection)
68   Записывает в Tooltip значение FText::Format(LOCTEXT("CollectionDisclaimer", "({0}) Individual members of collections cannot be selected. The whole collection will be restored."), Tooltip)
70 Иначе
70   Если (RowType == FLevelSnapshotsEditorResultsRow::CollectionGroup)
72     Записывает в Tooltip значение FText::Format(LOCTEXT("Collection", "Collection ({0})"), Tooltip)
74   Иначе
74     Если (RowType == FLevelSnapshotsEditorResultsRow::ModifiedComponentGroup)
76       Записывает в Tooltip значение FText::Format(LOCTEXT("ComponentOrderDisclaimer", "Component ({0}): Please note that component order reflects the order in the world, not the snapshot. LevelSnapshots does not alter component order."), Tooltip)
79 Объявляет — int32 IndentationDepth = 0;
80 Объявляет — TWeakPtr<FLevelSnapshotsEditorResultsRow> ParentRow = PinnedItem->GetDirectParentRow();
81 Цикл с условием — while (ParentRow.IsValid())
83   Операция — IndentationDepth++
84   Записывает в ParentRow значение ParentRow.Pin()->GetDirectParentRow()
86 Вызывает PinnedItem->SetChildDepth(IndentationDepth)
88 Объявляет — TSharedPtr<SBorder> BorderPtr;
90 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(5,2)) [ SAssignNew(BorderPtr, SBorder) .ToolTipText(Tooltip) .Padding(FMargin(0, 5)) .BorderImage(GetBorderImage(RowType)) ] ]
104 Объявляет — const TSharedRef<SHorizontalBox> BasicRowWidgets = SNew(SHorizontalBox);
106 Операция — BasicRowWidgets->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(5.f, 2.f) [ SNew(SCheckBox) .Visibility(PinnedItem->GetShouldCheckboxBeHidden() ? EVisibility::Hidden : EVisibility::Visible) .IsChecked_Raw(PinnedItem.Get(), &FLevelSnapshotsEditorResultsRow::GetWidgetCheckedState) .OnCheckStateChanged_Raw(PinnedItem.Get(), &FLevelSnapshotsEditorResultsRow::SetWidgetCheckedState, true) ]
118 Если (PinnedItem->DoesRowRepresentObject())
121   Если (const FSlateBrush* RowIcon = PinnedItem->GetIconBrush())
123     Операция — BasicRowWidgets->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(0.f, 2.f, 5.f, 2.f) [ SNew(SImage).Image(RowIcon) ]
134 Если (bIsAddedOrRemovedComponentRow)
136   Вызывает GenerateAddedAndRemovedRowComponents(BasicRowWidgets, PinnedItem, DisplayText)
138 Иначе
141   Операция — BasicRowWidgets->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(DisplayText) ]
152 Если (bDoesRowNeedSplitter)
154   Вызывает SAssignNew(OuterSplitterPtr, SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(5.0f) .HitDetectionSplitterHandleSize(5.0f)
159   Операция — OuterSplitterPtr->AddSlot().SizeRule(SSplitter::ESizeRule::FractionOfParent) .OnSlotResized(SSplitter::FOnSlotResized::CreateLambda([this] (float InWidth) {})) .Value(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &SLevelSnapshotsEditorResultsRow::GetNameColumnSize))) [ BasicRowWidgets ]
166   Операция — OuterSplitterPtr->AddSlot() .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SLevelSnapshotsEditorResultsRow::SetNestedColumnSize)) .Value(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &SLevelSnapshotsEditorResultsRow::CalculateAndReturnNestedColumnSize))) [ SAssignNew(NestedSplitterPtr, SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(5.0f) .HitDetectionSplitterHandleSize(5.0f) ]
176   Операция — NestedSplitterPtr->AddSlot() .OnSlotResized(SSplitter::FOnSlotResized::CreateLambda([this] (float InWidth) {})) .Value(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &SLevelSnapshotsEditorResultsRow::GetWorldColumnSize))) [ GenerateFinalValueWidget( ObjectType_World, PinnedItem, bIsHeaderRow, bIsAddedOrRemovedActorRow || bIsAddedOrRemovedComponentRow || PinnedItem->DoesRowRepresentGroup()) ]
184   Операция — NestedSplitterPtr->AddSlot() .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SLevelSnapshotsEditorResultsRow::SetSnapshotColumnSize)) .Value(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &SLevelSnapshotsEditorResultsRow::GetSnapshotColumnSize))) [ GenerateFinalValueWidget( ObjectType_Snapshot, PinnedItem, bIsHeaderRow, bIsAddedOrRemovedActorRow || bIsAddedOrRemovedComponentRow || PinnedItem->DoesRowRepresentGroup()) ]
192   Вызывает BorderPtr->SetContent(OuterSplitterPtr.ToSharedRef())
194 Иначе
196   Вызывает BorderPtr->SetContent(BasicRowWidgets)
```

<a id="sym-885420"></a>

## SLevelSnapshotsEditorResultsRow::Construct::__anon12cd71a60102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 160 · function

```
SLevelSnapshotsEditorResultsRow::Construct::__anon12cd71a60102(float InWidth)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [this]
160 Пустое тело функции.
```

<a id="sym-885421"></a>

## SLevelSnapshotsEditorResultsRow::Construct::__anon12cd71a60202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 177 · function

```
SLevelSnapshotsEditorResultsRow::Construct::__anon12cd71a60202(float InWidth)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Пустое тело функции.
```

<a id="sym-885422"></a>

## SLevelSnapshotsEditorResultsRow::~SLevelSnapshotsEditorResultsRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 200 · function

```
SLevelSnapshotsEditorResultsRow::~SLevelSnapshotsEditorResultsRow()
```

AST · строки 200–224

```
205 Если (NestedSplitterPtr.IsValid())
207   Цикл — for (int32 SplitterSlotCount = 0; SplitterSlotCount < NestedSplitterPtr->GetChildren()->Num(); SplitterSlotCount++)
209     Вызывает NestedSplitterPtr->SlotAt(SplitterSlotCount).OnSlotResized().Unbind()
213 Если (OuterSplitterPtr.IsValid())
215   Цикл — for (int32 SplitterSlotCount = 0; SplitterSlotCount < OuterSplitterPtr->GetChildren()->Num(); SplitterSlotCount++)
217     Вызывает OuterSplitterPtr->SlotAt(SplitterSlotCount).OnSlotResized().Unbind()
221 Вызывает OuterSplitterPtr.Reset()
222 Вызывает NestedSplitterPtr.Reset()
223 Вызывает SplitterManagerPtr.Reset()
```

<a id="sym-885423"></a>

## SLevelSnapshotsEditorResultsRow::GenerateAddedAndRemovedRowComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 226 · function

```
void SLevelSnapshotsEditorResultsRow::GenerateAddedAndRemovedRowComponents(const TSharedRef<SHorizontalBox> BasicRowWidgets,const FLevelSnapshotsEditorResultsRowPtr PinnedItem,const FText & InDisplayText) const
```

AST · строки 226–267

```
229 Вызывает check(PinnedItem.IsValid())
231 Объявляет — USceneComponent* ObjectAsSceneComponent = Cast<USceneComponent>(PinnedItem->GetWorldObject());
233 Операция — BasicRowWidgets->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(5, 0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush( PinnedItem->GetRowType() == FLevelSnapshotsEditorResultsRow::RemovedComponentToAdd ? "Icons.Plus" : "Icons.Minus")) ]
244 Операция — BasicRowWidgets->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("Italic")) .Text(InDisplayText) .ToolTipText( FText::Format ( PinnedItem->GetRowType() == FLevelSnapshotsEditorResultsRow::RemovedComponentToAdd ? AddTextFormat : RemoveTextFormat, InDisplayText, ObjectAsSceneComponent ? SceneComponentText : ActorComponentText, ObjectAsSceneComponent ? ObjectAsSceneComponent->GetAttachParent() ? FText::FromString(ObjectAsSceneComponent->GetAttachParent()->GetName()) : FText::FromString("Root") : PinnedItem->GetDirectParentRow().IsValid() ? PinnedItem->GetDirectParentRow().Pin()->GetDisplayName() : FText::FromString("Actor") ) ) ]
```

<a id="sym-885424"></a>

## SLevelSnapshotsEditorResultsRow::GenerateFinalValueWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 269 · function

```
TSharedRef<SWidget> SLevelSnapshotsEditorResultsRow::GenerateFinalValueWidget(const ELevelSnapshotsObjectType InObjectType,FLevelSnapshotsEditorResultsRowPtr PinnedItem,const bool bIsHeaderRow,const bool bNeedsNullWidget) const
```

AST · строки 269–363

```
277 Объявляет — const int32 SlotIndex = InObjectType == ELevelSnapshotsObjectType::ObjectType_Snapshot ? 1 : 0;
279 Объявляет — TSharedPtr<SWidget> ChildWidget;
280 Объявляет — bool bIsChildWidgetCustomized = false;
282 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = InObjectType == ELevelSnapshotsObjectType::ObjectType_Snapshot ? PinnedItem->GetSnapshotPropertyHandle() : PinnedItem->GetWorldPropertyHandle();
285 Если (PropertyHandle && PropertyHandle->IsValidHandle())
287   Если (const TSharedPtr<IPropertyHandle> KeyHandle = PropertyHandle->GetKeyHandle())
289     Объявляет — const TSharedRef<SSplitter> Splitter = SNew(SSplitter).ResizeMode(ESplitterResizeMode::FixedPosition);
290     Если (KeyHandle->IsValidHandle())
292       Операция — Splitter->AddSlot()[KeyHandle->CreatePropertyValueWidget(false)]
295     Операция — Splitter->AddSlot()[PropertyHandle->CreatePropertyValueWidget(false)]
296     Записывает в ChildWidget значение Splitter
298   Иначе
300     Объявляет — const TSharedPtr<IDetailTreeNode> Node = InObjectType == ELevelSnapshotsObjectType::ObjectType_Snapshot ? PinnedItem->GetSnapshotPropertyNode() : PinnedItem->GetWorldPropertyNode();
303     Если (Node)
305       Записывает в bIsChildWidgetCustomized значение true
306       Объявляет — const FNodeWidgets Widgets = Node->CreateNodeWidgets();
307       Записывает в ChildWidget значение Widgets.WholeRowWidget.IsValid() ? Widgets.WholeRowWidget : Widgets.ValueWidget
309     Иначе
311       Записывает в ChildWidget значение PropertyHandle->CreatePropertyValueWidget(false)
315 Иначе
317   Если (bIsHeaderRow && PinnedItem->GetHeaderColumns().Num() > SlotIndex + 1)
319     Записывает в ChildWidget значение SNew(STextBlock).Text(PinnedItem->GetHeaderColumns()[SlotIndex + 1])
321   Иначе
323     Если (bNeedsNullWidget)
325       Записывает в ChildWidget значение SNullWidget::NullWidget
327     Иначе
327       Если (PinnedItem->HasCustomWidget(ELevelSnapshotsObjectType::ObjectType_World))
329         Записывает в ChildWidget значение InObjectType == ELevelSnapshotsObjectType::ObjectType_Snapshot ? PinnedItem->GetSnapshotPropertyCustomWidget() : PinnedItem->GetWorldPropertyCustomWidget()
335 Если (!ChildWidget.IsValid())
337   Записывает в ChildWidget значение SNew(STextBlock) .Text(InObjectType == ELevelSnapshotsObjectType::ObjectType_Snapshot ? LOCTEXT("LevelSnapshotsEditorResults_NoSnapshotPropertyFound", "No snapshot property found") : LOCTEXT("LevelSnapshotsEditorResults_NoWorldPropertyFound", "No World property found"))
344 Вызывает ChildWidget->SetEnabled(bIsHeaderRow)
345 Вызывает ChildWidget->SetCanTick(bIsHeaderRow)
347 Объявляет — TSharedPtr<SWidget> FinalValueWidget = SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(2, 0)) [ ChildWidget.ToSharedRef() ];
354 Если (!bIsChildWidgetCustomized)
356   Записывает в FinalValueWidget значение SNew(SInvalidationPanel) [ FinalValueWidget.ToSharedRef() ]
362 Возвращает FinalValueWidget.ToSharedRef()
```

<a id="sym-885425"></a>

## SLevelSnapshotsEditorResultsRow::GetBorderImage

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 365 · function

```
const FSlateBrush * SLevelSnapshotsEditorResultsRow::GetBorderImage(const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType InRowType)
```

AST · строки 365–384

```
367 Выбор ветви — switch (InRowType)
369   Ветка FLevelSnapshotsEditorResultsRow::ModifiedActorGroup
370     Возвращает FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.ActorGroupBorder")
372   Ветка FLevelSnapshotsEditorResultsRow::AddedActorToRemove
373     Возвращает FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.ActorGroupBorder")
375   Ветка FLevelSnapshotsEditorResultsRow::RemovedActorToAdd
376     Возвращает FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.ActorGroupBorder")
378   Ветка FLevelSnapshotsEditorResultsRow::TreeViewHeader
379     Возвращает FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.HeaderRowBorder")
381   Ветка default
382     Возвращает FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.DefaultBorder")
```

<a id="sym-885426"></a>

## SLevelSnapshotsEditorResultsRow::GetNameColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 386 · function

```
float SLevelSnapshotsEditorResultsRow::GetNameColumnSize() const
```

AST · строки 386–389

```
388 Возвращает 1.0f - CachedNestedColumnWidthAdjusted
```

<a id="sym-885427"></a>

## SLevelSnapshotsEditorResultsRow::CalculateAndReturnNestedColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 391 · function

```
float SLevelSnapshotsEditorResultsRow::CalculateAndReturnNestedColumnSize()
```

AST · строки 391–412

```
393 Вызывает check(Item.IsValid())
395 Объявляет — const TSharedPtr<FLevelSnapshotsEditorResultsRow>& PinnedItem = Item.Pin();
396 Объявляет — const uint8 ChildDepth = PinnedItem->GetChildDepth();
397 Объявляет — const float StartWidth = SplitterManagerPtr->NestedColumnWidth;
399 Если (ChildDepth > 0)
401   Объявляет — const float LocalPixelOffset = 10.0f;
402   Объявляет — const float LocalPixelDifference = LocalPixelOffset * ChildDepth;
403   Объявляет — const float LocalSizeX = GetTickSpaceGeometry().GetLocalSize().X;
404   Объявляет — const float NestedItemCoefficient = (LocalSizeX + LocalPixelDifference) / LocalSizeX;
406   Записывает в CachedNestedColumnWidthAdjusted значение StartWidth * NestedItemCoefficient
408   Возвращает CachedNestedColumnWidthAdjusted
411 Возвращает CachedNestedColumnWidthAdjusted = StartWidth
```

<a id="sym-885428"></a>

## SLevelSnapshotsEditorResultsRow::GetSnapshotColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 414 · function

```
float SLevelSnapshotsEditorResultsRow::GetSnapshotColumnSize() const
```

AST · строки 414–418

```
416 Объявляет — const float EndWidth = SplitterManagerPtr->SnapshotPropertyColumnWidth;
417 Возвращает EndWidth
```

<a id="sym-885429"></a>

## SLevelSnapshotsEditorResultsRow::GetWorldColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 420 · function

```
float SLevelSnapshotsEditorResultsRow::GetWorldColumnSize() const
```

AST · строки 420–423

```
422 Возвращает 1.0f - GetSnapshotColumnSize()
```

<a id="sym-885430"></a>

## SLevelSnapshotsEditorResultsRow::SetNestedColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 425 · function

```
void SLevelSnapshotsEditorResultsRow::SetNestedColumnSize(const float InWidth) const
```

Выполняет присваивание SplitterManagerPtr->NestedColumnWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в SplitterManagerPtr->NestedColumnWidth значение InWidth
```

<a id="sym-885431"></a>

## SLevelSnapshotsEditorResultsRow::SetSnapshotColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 430 · function

```
void SLevelSnapshotsEditorResultsRow::SetSnapshotColumnSize(const float InWidth) const
```

Выполняет присваивание SplitterManagerPtr->SnapshotPropertyColumnWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в SplitterManagerPtr->SnapshotPropertyColumnWidth значение InWidth
```

<a id="sym-885432"></a>

## SLevelSnapshotsEditorResultsRow::OnMouseButtonUp

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.cpp, строка 435 · function

```
FReply SLevelSnapshotsEditorResultsRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 435–452

```
437 Если (Item.IsValid() && Item.Pin()->GetRowType() == FLevelSnapshotsEditorResultsRow::ModifiedActorGroup)
439   Если (AActor* Actor = Cast<AActor>(Item.Pin()->GetWorldObject()))
441     Объявляет — const FLevelSnapshotsEditorModule& Module = FLevelSnapshotsEditorModule::Get();
443     Если (ULevelSnapshotsEditorSettings::Get()->bClickActorGroupToSelectActorInScene && GEditor)
445       Вызывает GEditor->SelectNone(false, true, false)
446       Вызывает GEditor->SelectActor( Actor, true, true, true )
451 Возвращает FReply::Handled()
```

<a id="sym-885433"></a>

## SLevelSnapshotsEditorResultsRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 19 · function

```
SLevelSnapshotsEditorResultsRow::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorResultsRow)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-885434"></a>

## SLevelSnapshotsEditorResultsRow::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 22 · prototype

```
SLevelSnapshotsEditorResultsRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885435"></a>

## SLevelSnapshotsEditorResultsRow::~SLevelSnapshotsEditorResultsRow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 26 · prototype

```
SLevelSnapshotsEditorResultsRow::~SLevelSnapshotsEditorResultsRow()
```

[Разбор связанной реализации](symbols-0886.md#sym-885422)

<a id="sym-885436"></a>

## SLevelSnapshotsEditorResultsRow::GenerateAddedAndRemovedRowComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 28 · prototype

```
void SLevelSnapshotsEditorResultsRow::GenerateAddedAndRemovedRowComponents(const TSharedRef<SHorizontalBox> BasicRowWidgets,const FLevelSnapshotsEditorResultsRowPtr PinnedItem,const FText & InDisplayText) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885423)

<a id="sym-885437"></a>

## SLevelSnapshotsEditorResultsRow::GenerateFinalValueWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 30 · prototype

```
TSharedRef<SWidget> SLevelSnapshotsEditorResultsRow::GenerateFinalValueWidget(const ELevelSnapshotsObjectType InObjectType,FLevelSnapshotsEditorResultsRowPtr PinnedItem,const bool bIsHeaderRow,const bool bNeedsNullWidget) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885424)

<a id="sym-885438"></a>

## SLevelSnapshotsEditorResultsRow::GetBorderImage

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 33 · prototype

```
const FSlateBrush * SLevelSnapshotsEditorResultsRow::GetBorderImage(const FLevelSnapshotsEditorResultsRow::ELevelSnapshotsEditorResultsRowType InRowType)
```

[Разбор связанной реализации](symbols-0886.md#sym-885425)

<a id="sym-885439"></a>

## SLevelSnapshotsEditorResultsRow::GetNameColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 35 · prototype

```
float SLevelSnapshotsEditorResultsRow::GetNameColumnSize() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885426)

<a id="sym-885440"></a>

## SLevelSnapshotsEditorResultsRow::CalculateAndReturnNestedColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 37 · prototype

```
float SLevelSnapshotsEditorResultsRow::CalculateAndReturnNestedColumnSize()
```

[Разбор связанной реализации](symbols-0886.md#sym-885427)

<a id="sym-885441"></a>

## SLevelSnapshotsEditorResultsRow::GetSnapshotColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 39 · prototype

```
float SLevelSnapshotsEditorResultsRow::GetSnapshotColumnSize() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885428)

<a id="sym-885442"></a>

## SLevelSnapshotsEditorResultsRow::GetWorldColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 41 · prototype

```
float SLevelSnapshotsEditorResultsRow::GetWorldColumnSize() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885429)

<a id="sym-885443"></a>

## SLevelSnapshotsEditorResultsRow::SetNestedColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 43 · prototype

```
void SLevelSnapshotsEditorResultsRow::SetNestedColumnSize(const float InWidth) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885430)

<a id="sym-885444"></a>

## SLevelSnapshotsEditorResultsRow::SetSnapshotColumnSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 45 · prototype

```
void SLevelSnapshotsEditorResultsRow::SetSnapshotColumnSize(const float InWidth) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885431)

<a id="sym-885445"></a>

## SLevelSnapshotsEditorResultsRow::OnMouseButtonUp

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/Results/SLevelSnapshotsEditorResultsRow.h, строка 47 · prototype

```
FReply SLevelSnapshotsEditorResultsRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885432)

<a id="sym-885446"></a>

## SLevelSnapshotsEditor::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 33 · function

```
void SLevelSnapshotsEditor::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData,const TSharedRef<SDockTab> & ConstructUnderTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 33–104

```
35 Вызывает check(InEditorData)
37 Записывает в EditorData значение InEditorData
38 Вызывает EditorData.Get()->ClearActiveSnapshot()
40 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderTab)
41 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("LevelSnapshotsMenuGroupName", "Level Snapshots"));
42 Вызывает TabManager->SetAllowWindowMenuBar(true)
43 Вызывает RegisterTabSpawners(TabManager.ToSharedRef(), AppMenuGroup)
46 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("Levelsnapshots_Layout_2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(ToolbarTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(InputTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(FilterTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ResultsTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) );
85 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
87 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ]
93 Вызывает TabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateLambda( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
```

<a id="sym-885447"></a>

## SLevelSnapshotsEditor::Construct::__anon197b951b0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 96 · function

```
SLevelSnapshotsEditor::Construct::__anon197b951b0102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — []
97 Если (InLayout->GetPrimaryArea().Pin().IsValid())
99   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-885448"></a>

## SLevelSnapshotsEditor::OpenLevelSnapshotsDialogWithAssetSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 106 · function

```
void SLevelSnapshotsEditor::OpenLevelSnapshotsDialogWithAssetSelected(const FAssetData & InAssetData) const
```

Передаёт управление EditorInputWidget->OpenLevelSnapshotsDialogWithAssetSelected с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает EditorInputWidget->OpenLevelSnapshotsDialogWithAssetSelected(InAssetData)
```

<a id="sym-885449"></a>

## SLevelSnapshotsEditor::RegisterTabSpawners

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 111 · function

```
void SLevelSnapshotsEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FWorkspaceItem> & AppMenuGroup)
```

AST · строки 111–128

```
113 Вызывает InTabManager->RegisterTabSpawner(ToolbarTabId, FOnSpawnTab::CreateSP(this, &SLevelSnapshotsEditor::SpawnTab_CustomToolbar)) .SetDisplayName(LOCTEXT("ToolbarTab", "Toolbar")) .SetGroup(AppMenuGroup)
117 Вызывает InTabManager->RegisterTabSpawner(InputTabID, FOnSpawnTab::CreateSP(this, &SLevelSnapshotsEditor::SpawnTab_Input)) .SetDisplayName(LOCTEXT("InputTab", "Input")) .SetGroup(AppMenuGroup)
121 Вызывает InTabManager->RegisterTabSpawner(FilterTabID, FOnSpawnTab::CreateSP(this, &SLevelSnapshotsEditor::SpawnTab_Filter)) .SetDisplayName(LOCTEXT("Filter", "Filter")) .SetGroup(AppMenuGroup)
125 Вызывает InTabManager->RegisterTabSpawner(ResultsTabID, FOnSpawnTab::CreateSP(this, &SLevelSnapshotsEditor::SpawnTab_Results)) .SetDisplayName(LOCTEXT("Result", "Result")) .SetGroup(AppMenuGroup)
```

<a id="sym-885450"></a>

## SLevelSnapshotsEditor::SpawnTab_CustomToolbar

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 130 · function

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_CustomToolbar(const FSpawnTabArgs & Args)
```

AST · строки 130–205

```
132 Возвращает SNew(SDockTab) .CanEverClose(false) .Label(LOCTEXT("Levelsnapshots.Toolkit.ToolbarTitle", "Toolbar")) .ShouldAutosize(true) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) // Show/Hide Input button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("InputPanelToggleTooltip", "Show or hide the input panel")) .ContentPadding(FMargin(1, 0)) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &SLevelSnapshotsEditor::OnClickInputPanelExpand) [ SNew(SImage) .Image_Lambda([this] () { return FAppStyle::GetBrush(bInputPanelExpanded ? "ContentBrowser.HideSourcesView" : "ContentBrowser.ShowSourcesView"); }) ] ] // Take snapshot + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(2.f, 2.f) [ SNew(SPositiveActionButton) .OnClicked(this, &SLevelSnapshotsEditor::OnClickTakeSnapshot) .Text(LOCTEXT("TakeSnapshot", "Take Snapshot")) ] // Open Settings + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SBox) .WidthOverride(28) .HeightOverride(28) [ SAssignNew(SettingsButtonPtr, SCheckBox) .Padding(FMargin(4.f)) .ToolTipText(LOCTEXT("ShowSettings_Tip", "Show the general user/project settings for Level Snapshots")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsChecked(false) .OnCheckStateChanged_Lambda([this](ECheckBoxState CheckState) { FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings(); SettingsButtonPtr->SetIsChecked(false); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] ] ]
```

<a id="sym-885451"></a>

## SLevelSnapshotsEditor::SpawnTab_CustomToolbar::__anon197b951b0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 160 · function

```
SLevelSnapshotsEditor::SpawnTab_CustomToolbar::__anon197b951b0202()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Возвращает FAppStyle::GetBrush(bInputPanelExpanded ? "ContentBrowser.HideSourcesView" : "ContentBrowser.ShowSourcesView")
```

<a id="sym-885452"></a>

## SLevelSnapshotsEditor::SpawnTab_CustomToolbar::__anon197b951b0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 193 · function

```
SLevelSnapshotsEditor::SpawnTab_CustomToolbar::__anon197b951b0302(ECheckBoxState CheckState)
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [this]
194 Вызывает FLevelSnapshotsEditorModule::OpenLevelSnapshotsSettings()
195 Вызывает SettingsButtonPtr->SetIsChecked(false)
```

<a id="sym-885453"></a>

## SLevelSnapshotsEditor::SpawnTab_Input

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 207 · function

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_Input(const FSpawnTabArgs & Args)
```

AST · строки 207–219

```
209 Вызывает check(EditorData.IsValid())
211 Записывает в InputTab значение SNew(SDockTab) .CanEverClose(false) .Label(LOCTEXT("Levelsnapshots.Toolkit.InputTitle", "Input")) [ SAssignNew(EditorInputWidget, SLevelSnapshotsEditorInput, EditorData.Get()) ]
218 Возвращает InputTab.ToSharedRef()
```

<a id="sym-885454"></a>

## SLevelSnapshotsEditor::SpawnTab_Filter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 221 · function

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_Filter(const FSpawnTabArgs & Args)
```

AST · строки 221–233

```
223 Вызывает check(EditorData.IsValid())
225 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .CanEverClose(false) .Label(LOCTEXT("Levelsnapshots.Toolkit.FilterTitle", "Filter")) [ SNew(SLevelSnapshotsEditorFilters, EditorData.Get()) ];
232 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-885455"></a>

## SLevelSnapshotsEditor::SpawnTab_Results

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 235 · function

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_Results(const FSpawnTabArgs & Args)
```

AST · строки 235–247

```
237 Вызывает check(EditorData.IsValid())
239 Объявляет — TSharedPtr<SDockTab> ResultsTab = SNew(SDockTab) .CanEverClose(false) .Label(LOCTEXT("Levelsnapshots.Toolkit.ResultTitle", "Result")) [ SNew(SLevelSnapshotsEditorResults, EditorData.Get()) ];
246 Возвращает ResultsTab.ToSharedRef()
```

<a id="sym-885456"></a>

## SLevelSnapshotsEditor::OnClickTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 249 · function

```
FReply SLevelSnapshotsEditor::OnClickTakeSnapshot()
```

AST · строки 249–253

```
251 Вызывает SnapshotEditor::TakeSnapshotWithOptionalForm()
252 Возвращает FReply::Handled()
```

<a id="sym-885457"></a>

## SLevelSnapshotsEditor::OnClickInputPanelExpand

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.cpp, строка 255 · function

```
FReply SLevelSnapshotsEditor::OnClickInputPanelExpand()
```

AST · строки 255–266

```
257 Записывает в bInputPanelExpanded значение !bInputPanelExpanded
259 Если (InputTab.IsValid() && EditorInputWidget.IsValid())
261   Вызывает InputTab->SetShouldAutosize(!bInputPanelExpanded)
262   Вызывает EditorInputWidget->SetVisibility(bInputPanelExpanded ? EVisibility::Visible : EVisibility::Collapsed)
265 Возвращает FReply::Handled()
```

<a id="sym-885458"></a>

## SLevelSnapshotsEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 35 · function

```
SLevelSnapshotsEditor::SLATE_BEGIN_ARGS(SLevelSnapshotsEditor)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-885459"></a>

## SLevelSnapshotsEditor::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 36 · prototype

```
SLevelSnapshotsEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885460"></a>

## SLevelSnapshotsEditor::OpenLevelSnapshotsDialogWithAssetSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 40 · prototype

```
void SLevelSnapshotsEditor::OpenLevelSnapshotsDialogWithAssetSelected(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885448)

<a id="sym-885461"></a>

## SLevelSnapshotsEditor::RegisterTabSpawners

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 44 · prototype

```
void SLevelSnapshotsEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager,const TSharedRef<FWorkspaceItem> & AppMenuGroup)
```

[Разбор связанной реализации](symbols-0886.md#sym-885449)

<a id="sym-885462"></a>

## SLevelSnapshotsEditor::SpawnTab_CustomToolbar

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 46 · prototype

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_CustomToolbar(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0886.md#sym-885450)

<a id="sym-885463"></a>

## SLevelSnapshotsEditor::SpawnTab_Input

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 47 · prototype

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_Input(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0886.md#sym-885453)

<a id="sym-885464"></a>

## SLevelSnapshotsEditor::SpawnTab_Filter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 48 · prototype

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_Filter(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0886.md#sym-885454)

<a id="sym-885465"></a>

## SLevelSnapshotsEditor::SpawnTab_Results

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 49 · prototype

```
TSharedRef<SDockTab> SLevelSnapshotsEditor::SpawnTab_Results(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0886.md#sym-885455)

<a id="sym-885466"></a>

## SLevelSnapshotsEditor::OnClickTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 51 · prototype

```
FReply SLevelSnapshotsEditor::OnClickTakeSnapshot()
```

[Разбор связанной реализации](symbols-0886.md#sym-885456)

<a id="sym-885467"></a>

## SLevelSnapshotsEditor::OnClickInputPanelExpand

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Views/SLevelSnapshotsEditor.h, строка 52 · prototype

```
FReply SLevelSnapshotsEditor::OnClickInputPanelExpand()
```

[Разбор связанной реализации](symbols-0886.md#sym-885457)

<a id="sym-885468"></a>

## SCreateNewFilterWidget::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SCreateNewFilterWidget.cpp, строка 15 · function

```
void SCreateNewFilterWidget::Construct(const FArguments & InArgs,UFavoriteFilterContainer * InAvailableFilters,UConjunctionFilter * InFilterToAddTo)
```

AST · строки 15–49

```
17 Если (!ensure(InAvailableFilters && InFilterToAddTo))
19   Завершает вызов без значения
22 Записывает в AvailableFilters значение InAvailableFilters
23 Записывает в FilterToAddTo значение InFilterToAddTo
25 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .ContentPadding(0) .ToolTipText( LOCTEXT( "SelectFilterToUseToolTip", "Select filters you want to use." ) ) .OnGetMenuContent(FOnGetContent::CreateLambda([this, InAvailableFilters, InFilterToAddTo]() { const TSharedRef<SFilterSearchMenu> Result = SNew(SFilterSearchMenu, InAvailableFilters) .OnSelectFilter_Lambda([this, InFilterToAddTo](const TSubclassOf<ULevelSnapshotFilter>& SelectedFilter) { InFilterToAddTo->CreateChild(SelectedFilter); }); ComboButton->SetMenuContentWidgetToFocus(Result->GetSearchBox()); return Result; })) .HasDownArrow( true ) .ContentPadding( FMargin( 1, 0 ) ) .Visibility(EVisibility::Visible) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AddFilter", "Add filter")) ] ]
```

<a id="sym-885469"></a>

## SCreateNewFilterWidget::Construct::__anon6cddffbf0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SCreateNewFilterWidget.cpp, строка 31 · function

```
SCreateNewFilterWidget::Construct::__anon6cddffbf0102()
```

Лямбда AST · строки 31–39

```
30 Захват лямбды — [this, InAvailableFilters, InFilterToAddTo]
32 Объявляет — const TSharedRef<SFilterSearchMenu> Result = SNew(SFilterSearchMenu, InAvailableFilters) .OnSelectFilter_Lambda([this, InFilterToAddTo](const TSubclassOf<ULevelSnapshotFilter>& SelectedFilter) { InFilterToAddTo->CreateChild(SelectedFilter); });
37 Вызывает ComboButton->SetMenuContentWidgetToFocus(Result->GetSearchBox())
38 Возвращает Result
```

<a id="sym-885470"></a>

## SCreateNewFilterWidget::Construct::__anon6cddffbf0102::__anon6cddffbf0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SCreateNewFilterWidget.cpp, строка 34 · function

```
SCreateNewFilterWidget::Construct::__anon6cddffbf0102::__anon6cddffbf0202(const TSubclassOf<ULevelSnapshotFilter>& SelectedFilter)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [this, InFilterToAddTo]
35 Вызывает InFilterToAddTo->CreateChild(SelectedFilter)
```

<a id="sym-885471"></a>

## SCreateNewFilterWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SCreateNewFilterWidget.h, строка 18 · function

```
SCreateNewFilterWidget::SLATE_BEGIN_ARGS(SCreateNewFilterWidget)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-885472"></a>

## SCreateNewFilterWidget::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SCreateNewFilterWidget.h, строка 20 · prototype

```
SCreateNewFilterWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885473"></a>

## SFavoriteFilter::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.cpp, строка 12 · function

```
void SFavoriteFilter::Construct(const FArguments & InArgs,const TSubclassOf<ULevelSnapshotFilter> & InFilterClass,const TWeakObjectPtr<ULevelSnapshotsEditorData> & InEditorData)
```

AST · строки 12–36

```
14 Если (!ensure(InFilterClass.Get()))
16   Завершает вызов без значения
18 Записывает в FilterClass значение InFilterClass
19 Записывает в DragDropActiveFilterSetterArgument значение InEditorData
21 Операция — ChildSlot [ SNew(SBorder) .Padding(2.f) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 1)) .BorderImage(FAppStyle::GetBrush("ContentBrowser.FilterBackground")) .Padding(3.f) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .Font(FAppStyle::GetFontStyle("ContentBrowser.FilterNameFont")) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(InArgs._FilterName) ] ]
```

<a id="sym-885474"></a>

## SFavoriteFilter::OnMouseButtonDown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.cpp, строка 38 · function

```
FReply SFavoriteFilter::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 38–41

```
40 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-885475"></a>

## SFavoriteFilter::OnDragDetected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.cpp, строка 43 · function

```
FReply SFavoriteFilter::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 43–50

```
45 Если (ensure(DragDropActiveFilterSetterArgument.IsValid()))
47   Возвращает FReply::Handled().BeginDragDrop(MakeShared<FFavoriteFilterDragDrop>(FilterClass, DragDropActiveFilterSetterArgument.Get()))
49 Возвращает FReply::Handled()
```

<a id="sym-885476"></a>

## SFavoriteFilter::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.h, строка 21 · function

```
SFavoriteFilter::SLATE_BEGIN_ARGS(SFavoriteFilter)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-885477"></a>

## SFavoriteFilter::SLATE_ATTRIBUTE

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.h, строка 23 · prototype

```
SFavoriteFilter::SLATE_ATTRIBUTE(FText,FilterName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-885478"></a>

## SFavoriteFilter::OnMouseButtonDown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.h, строка 29 · prototype

```
FReply SFavoriteFilter::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885474)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-885479"></a>

## SFavoriteFilter::OnDragDetected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilter.h, строка 30 · prototype

```
FReply SFavoriteFilter::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885475)

<a id="sym-885480"></a>

## __anonbd0f14f90111::OnSelectFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 22 · function

```
void __anonbd0f14f90111::OnSelectFilter(const TSubclassOf<ULevelSnapshotFilter> & SelectFilterClass,TWeakObjectPtr<UFavoriteFilterContainer> Filters)
```

AST · строки 22–36

```
24 Если (ensure(Filters.IsValid()))
26   Объявляет — const bool bIsFavorite = Filters->GetFavorites().Contains(SelectFilterClass);
27   Если (bIsFavorite)
29     Вызывает Filters->RemoveFromFavorites(SelectFilterClass)
31   Иначе
33     Вызывает Filters->AddToFavorites(SelectFilterClass)
```

<a id="sym-885481"></a>

## __anonbd0f14f90111::IsFilterSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 38 · function

```
bool __anonbd0f14f90111::IsFilterSelected(const TSubclassOf<ULevelSnapshotFilter> & FilterClass,TWeakObjectPtr<UFavoriteFilterContainer> Filters)
```

AST · строки 38–45

```
40 Если (ensure(Filters.IsValid()))
42   Возвращает Filters->GetFavorites().Contains(FilterClass)
44 Возвращает false
```

<a id="sym-885482"></a>

## __anonbd0f14f90111::SetIsCategorySelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 47 · function

```
void __anonbd0f14f90111::SetIsCategorySelected(FName CategoryName,bool bNewIsCategorySelected,TWeakObjectPtr<UFavoriteFilterContainer> Filters)
```

AST · строки 47–53

```
49 Если (ensure(Filters.IsValid()))
51   Вызывает Filters->SetShouldIncludeAllClassesInCategory(CategoryName, bNewIsCategorySelected)
```

<a id="sym-885483"></a>

## __anonbd0f14f90111::IsCategorySelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 55 · function

```
bool __anonbd0f14f90111::IsCategorySelected(FName CategoryName,TWeakObjectPtr<UFavoriteFilterContainer> Filters)
```

AST · строки 55–62

```
57 Если (ensure(Filters.IsValid()))
59   Возвращает Filters->ShouldIncludeAllClassesInCategory(CategoryName)
61 Возвращает false
```

<a id="sym-885484"></a>

## SFavoriteFilterList::~SFavoriteFilterList

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 65 · function

```
SFavoriteFilterList::~SFavoriteFilterList()
```

AST · строки 65–71

```
67 Если (FavoriteModel.IsValid())
69   Вызывает FavoriteModel->OnFavoritesChanged.Remove(ChangedFavoritesDelegateHandle)
```

<a id="sym-885485"></a>

## SFavoriteFilterList::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 73 · function

```
void SFavoriteFilterList::Construct(const FArguments & InArgs,UFavoriteFilterContainer * InModel,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 73–159

```
75 Если (!ensure(InModel))
77   Завершает вызов без значения
80 Записывает в FavoriteModel значение InModel
81 Записывает в ChangedFavoritesDelegateHandle значение InModel->OnFavoritesChanged.AddSP(this, &SFavoriteFilterList::UpdateFilterList, InEditorData)
83 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(5.0f, 8.0f)) .BorderImage(FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.GroupBorder")) [ SNew(SVerticalBox) // Filter + SVerticalBox::Slot() .Padding(0.f, 0.f) .HAlign(HAlign_Left) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ComboButton, SComboButton) .ComboButtonStyle( FAppStyle::Get(), "GenericFilters.ComboButtonStyle" ) .ForegroundColor(FLinearColor::White) .ContentPadding(0) .ToolTipText( LOCTEXT( "SelectFilterToUseToolTip", "Select filters you want to use." ) ) .OnGetMenuContent_Lambda([this, Filters = TWeakObjectPtr<UFavoriteFilterContainer>(InModel)]() -> TSharedRef<SWidget> { if (ensure(Filters.IsValid())) { const TSharedRef<SFilterSearchMenu> Result = SNew(SFilterSearchMenu, Filters.Get()) .OnSelectFilter_Static(OnSelectFilter, Filters) .OptionalIsFilterChecked_Static(IsFilterSelected, Filters) .OptionalSetIsFilterCategorySelected_Static(SetIsCategorySelected, Filters) .OptionalIsFilterCategorySelected_Static(IsCategorySelected, Filters); ComboButton->SetMenuContentWidgetToFocus(Result->GetSearchBox()); return Result; } return SNullWidget::NullWidget; }) .ContentPadding( FMargin( 1, 0 ) ) .Visibility(EVisibility::Visible) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Text(LOCTEXT("FavoriteFilters", "Favorite filters")) ] ] ] ] // Store favorites filters + SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SAssignNew(FilterList, SWrapBox) .UseAllottedSize(true) ] ] ]
158 Вызывает UpdateFilterList(InEditorData)
```

<a id="sym-885486"></a>

## SFavoriteFilterList::Construct::__anonbd0f14f90202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 108 · function

```
TSharedRef<SWidget> SFavoriteFilterList::Construct::__anonbd0f14f90202()
```

Лямбда AST · строки 108–121

```
107 Захват лямбды — [this, Filters = TWeakObjectPtr<UFavoriteFilterContainer>(InModel)]
109 Если (ensure(Filters.IsValid()))
111   Объявляет — const TSharedRef<SFilterSearchMenu> Result = SNew(SFilterSearchMenu, Filters.Get()) .OnSelectFilter_Static(OnSelectFilter, Filters) .OptionalIsFilterChecked_Static(IsFilterSelected, Filters) .OptionalSetIsFilterCategorySelected_Static(SetIsCategorySelected, Filters) .OptionalIsFilterCategorySelected_Static(IsCategorySelected, Filters);
117   Вызывает ComboButton->SetMenuContentWidgetToFocus(Result->GetSearchBox())
118   Возвращает Result
120 Возвращает SNullWidget::NullWidget
```

<a id="sym-885487"></a>

## SFavoriteFilterList::UpdateFilterList

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.cpp, строка 161 · function

```
void SFavoriteFilterList::UpdateFilterList(ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 161–178

```
163 Если (ensure(FavoriteModel.IsValid()) && ensure(FilterList.IsValid()))
165   Вызывает FilterList->ClearChildren()
167   Объявляет — const TArray<TSubclassOf<ULevelSnapshotFilter>>& FavoriteFilters = FavoriteModel->GetFavorites();
168   Перебор — for (const TSubclassOf<ULevelSnapshotFilter>& FavoriteFilter : FavoriteFilters)
170     Операция — FilterList->AddSlot() .Padding(3.f, 3.f) [ SNew(SFavoriteFilter, FavoriteFilter, InEditorData) .FilterName(FavoriteFilter->GetDisplayNameText()) ]
```

<a id="sym-885488"></a>

## SFavoriteFilterList::~SFavoriteFilterList

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.h, строка 20 · prototype

```
SFavoriteFilterList::~SFavoriteFilterList()
```

[Разбор связанной реализации](symbols-0886.md#sym-885484)

<a id="sym-885489"></a>

## SFavoriteFilterList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.h, строка 22 · function

```
SFavoriteFilterList::SLATE_BEGIN_ARGS(SFavoriteFilterList)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-885490"></a>

## SFavoriteFilterList::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.h, строка 24 · prototype

```
SFavoriteFilterList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885491"></a>

## SFavoriteFilterList::UpdateFilterList

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFavoriteFilterList.h, строка 30 · prototype

```
void SFavoriteFilterList::UpdateFilterList(ULevelSnapshotsEditorData * InEditorData)
```

[Разбор связанной реализации](symbols-0886.md#sym-885487)

<a id="sym-885492"></a>

## __anonb1ceb1280111::MakeFilterMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 18 · function

```
TSharedRef<SWidget> __anonb1ceb1280111::MakeFilterMenu(UFavoriteFilterContainer * FilterModel,const SFilterSearchMenu::FFilterDelegate & OnSelectFilter,TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected,TOptional<SFilterSearchMenu::FSetIsCategorySelected> SetIsCategorySelected,TOptional<SFilterSearchMenu::FIsCategorySelected> IsCategorySelected)
```

AST · строки 18–175

```
25 Операция — class FFilterMenuBuilder { FMenuBuilder MenuBuilder = FMenuBuilder(true, nullptr, nullptr, true, &FAppStyle::Get(), false); UFavoriteFilterContainer* FilterModel; const SFilterSearchMenu::FFilterDelegate OnSelectFilter; const TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected; const TOptional<SFilterSearchMenu::FSetIsCategorySelected> SetIsCategorySelected; const TOptional<SFilterSearchMenu::FIsCategorySelected> IsCategorySelected; static void CreateMenuEntry(FMenuBuilder& MenuBuilder, const TSubclassOf<ULevelSnapshotFilter>& FilterClass, const SFilterSearchMenu::FFilterDelegate& OnSelectFilter, TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected) { check(FilterClass.Get()); FUIAction AddFilterAction; AddFilterAction.ExecuteAction.BindLambda([FilterClass, OnSelectFilter]() { OnSelectFilter.Execute(FilterClass); }); const bool bShouldShowCheckbox = IsFilterSelected.IsSet(); if (bShouldShowCheckbox) { AddFilterAction.GetActionCheckState.BindLambda([FilterClass, IsFilterSelected = IsFilterSelected.GetValue()]() -> ECheckBoxState { return IsFilterSelected.Execute(FilterClass) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); } MenuBuilder.AddMenuEntry( FilterClass->GetDisplayNameText(), FilterClass->GetToolTipText(), FSlateIcon(), AddFilterAction, NAME_None, bShouldShowCheckbox ? EUserInterfaceActionType::ToggleButton : EUserInterfaceActionType::Button ); } static void BuildSubmenu( FMenuBuilder& SubmenuBuilder, FName CategoryName, TWeakObjectPtr<UFavoriteFilterContainer> FilterModel, SFilterSearchMenu::FFilterDelegate OnSelectFilter, TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected) { if (!ensure(FilterModel.IsValid())) { return; } TArray<TSubclassOf<ULevelSnapshotFilter>> FiltersInCategory = FilterModel->GetFiltersInCategory(CategoryName);; for (const TSubclassOf<ULevelSnapshotFilter>& FilterClass : FiltersInCategory) { CreateMenuEntry(SubmenuBuilder, FilterClass, OnSelectFilter, IsFilterSelected); } } static void OnClickSubmenu(FName CategoryName, SFilterSearchMenu::FIsCategorySelected IsCategorySelected, SFilterSearchMenu::FSetIsCategorySelected SetIsCategorySelected) { const bool bIsSelected = IsCategorySelected.Execute(CategoryName); SetIsCategorySelected.Execute( CategoryName, !bIsSelected ); } static ECheckBoxState GetSubmenuCheckState(FName CategoryName, SFilterSearchMenu::FIsCategorySelected IsCategorySelected) { return IsCategorySelected.Execute(CategoryName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } public: FFilterMenuBuilder( UFavoriteFilterContainer* InFilterModel, SFilterSearchMenu::FFilterDelegate OnSelectFilter, TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected, TOptional<SFilterSearchMenu::FSetIsCategorySelected> SetIsCategorySelected, TOptional<SFilterSearchMenu::FIsCategorySelected> IsCategorySelected) : FilterModel(InFilterModel), OnSelectFilter(OnSelectFilter), IsFilterSelected(IsFilterSelected), SetIsCategorySelected(SetIsCategorySelected), IsCategorySelected(IsCategorySelected) {} FFilterMenuBuilder& Build_CommonFilters() { MenuBuilder.BeginSection("CommonFilters", LOCTEXT("FilterMenu.CommonFilters", "Common Filters")); for (const TSubclassOf<ULevelSnapshotFilter>& CommonFilter : FilterModel->GetCommonFilters()) { CreateMenuEntry(MenuBuilder, CommonFilter, OnSelectFilter, IsFilterSelected); } MenuBuilder.EndSection(); return *this; } FFilterMenuBuilder& Build_FilterCategories() { MenuBuilder.BeginSection("FilterCategories", LOCTEXT("FilterMenu.FilterCategories", "Categories")); { const bool bDisplaySubmenuAsCheckbox = SetIsCategorySelected.IsSet() && IsCategorySelected.IsSet(); const TArray<FName> FilterCategories = FilterModel->GetCategories(); for (const FName CategoryName : FilterCategories) { const FUIAction SubmenuAction = [this, CategoryName, bDisplaySubmenuAsCheckbox]() { if (bDisplaySubmenuAsCheckbox) { return FUIAction( FExecuteAction::CreateStatic(OnClickSubmenu, CategoryName, *IsCategorySelected, *SetIsCategorySelected), FCanExecuteAction(), FGetActionCheckState::CreateStatic(GetSubmenuCheckState, CategoryName, *IsCategorySelected) ); } return FUIAction(); }(); MenuBuilder.AddSubMenu( FilterModel->CategoryNameToText(CategoryName), FText(), FNewMenuDelegate::CreateStatic(BuildSubmenu, CategoryName, TWeakObjectPtr<UFavoriteFilterContainer>(FilterModel), OnSelectFilter, IsFilterSelected), SubmenuAction, NAME_None, bDisplaySubmenuAsCheckbox ? EUserInterfaceActionType::ToggleButton : EUserInterfaceActionType::Button ); } } MenuBuilder.EndSection(); return *this; } TSharedRef<SWidget> MakeWidget() { return MenuBuilder.MakeWidget(); } }
167 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() [ FFilterMenuBuilder(FilterModel, OnSelectFilter, IsFilterSelected, SetIsCategorySelected, IsCategorySelected) .Build_CommonFilters() .Build_FilterCategories() .MakeWidget() ]
```

<a id="sym-885493"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::CreateMenuEntry

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 35 · function

```
void __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::CreateMenuEntry(FMenuBuilder & MenuBuilder,const TSubclassOf<ULevelSnapshotFilter> & FilterClass,const SFilterSearchMenu::FFilterDelegate & OnSelectFilter,TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected)
```

AST · строки 35–62

```
37 Вызывает check(FilterClass.Get())
39 Объявляет — FUIAction AddFilterAction;
40 Вызывает AddFilterAction.ExecuteAction.BindLambda([FilterClass, OnSelectFilter]() { OnSelectFilter.Execute(FilterClass); })
45 Объявляет — const bool bShouldShowCheckbox = IsFilterSelected.IsSet();
46 Если (bShouldShowCheckbox)
48   Вызывает AddFilterAction.GetActionCheckState.BindLambda([FilterClass, IsFilterSelected = IsFilterSelected.GetValue()]() -> ECheckBoxState { return IsFilterSelected.Execute(FilterClass) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
54 Вызывает MenuBuilder.AddMenuEntry( FilterClass->GetDisplayNameText(), FilterClass->GetToolTipText(), FSlateIcon(), AddFilterAction, NAME_None, bShouldShowCheckbox ? EUserInterfaceActionType::ToggleButton : EUserInterfaceActionType::Button )
```

<a id="sym-885494"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::CreateMenuEntry::__anonb1ceb1280202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 41 · function

```
__anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::CreateMenuEntry::__anonb1ceb1280202()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [FilterClass, OnSelectFilter]
42 Вызывает OnSelectFilter.Execute(FilterClass)
```

<a id="sym-885495"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::CreateMenuEntry::__anonb1ceb1280302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 49 · function

```
ECheckBoxState __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::CreateMenuEntry::__anonb1ceb1280302()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [FilterClass, IsFilterSelected = IsFilterSelected.GetValue()]
50 Возвращает IsFilterSelected.Execute(FilterClass) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-885496"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::BuildSubmenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 64 · function

```
void __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::BuildSubmenu(FMenuBuilder & SubmenuBuilder,FName CategoryName,TWeakObjectPtr<UFavoriteFilterContainer> FilterModel,SFilterSearchMenu::FFilterDelegate OnSelectFilter,TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected)
```

AST · строки 64–81

```
71 Если (!ensure(FilterModel.IsValid()))
73   Завершает вызов без значения
76 Объявляет — TArray<TSubclassOf<ULevelSnapshotFilter>> FiltersInCategory = FilterModel->GetFiltersInCategory(CategoryName);
76 Операция — ;
77 Перебор — for (const TSubclassOf<ULevelSnapshotFilter>& FilterClass : FiltersInCategory)
79   Вызывает CreateMenuEntry(SubmenuBuilder, FilterClass, OnSelectFilter, IsFilterSelected)
```

<a id="sym-885497"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::OnClickSubmenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 83 · function

```
void __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::OnClickSubmenu(FName CategoryName,SFilterSearchMenu::FIsCategorySelected IsCategorySelected,SFilterSearchMenu::FSetIsCategorySelected SetIsCategorySelected)
```

AST · строки 83–90

```
85 Объявляет — const bool bIsSelected = IsCategorySelected.Execute(CategoryName);
86 Вызывает SetIsCategorySelected.Execute( CategoryName, !bIsSelected )
```

<a id="sym-885498"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::GetSubmenuCheckState

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 92 · function

```
ECheckBoxState __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::GetSubmenuCheckState(FName CategoryName,SFilterSearchMenu::FIsCategorySelected IsCategorySelected)
```

AST · строки 92–95

```
94 Возвращает IsCategorySelected.Execute(CategoryName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-885499"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::FFilterMenuBuilder

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 99 · function

```
__anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::FFilterMenuBuilder(UFavoriteFilterContainer * InFilterModel,SFilterSearchMenu::FFilterDelegate OnSelectFilter,TOptional<SFilterSearchMenu::FIsFilterSelected> IsFilterSelected,TOptional<SFilterSearchMenu::FSetIsCategorySelected> SetIsCategorySelected,TOptional<SFilterSearchMenu::FIsCategorySelected> IsCategorySelected)
```

AST · строки 99–111

```
105 Инициализирует — : FilterModel(InFilterModel), OnSelectFilter(OnSelectFilter), IsFilterSelected(IsFilterSelected), SetIsCategorySelected(SetIsCategorySelected), IsCategorySelected(IsCategorySelected)
111 Пустое тело функции.
```

<a id="sym-885500"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::Build_CommonFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 113 · function

```
FFilterMenuBuilder & __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::Build_CommonFilters()
```

Границы Ctags · строки 113–123

```
115 Вызывает MenuBuilder.BeginSection("CommonFilters", LOCTEXT("FilterMenu.CommonFilters", "Common Filters"))
116 Перебор — for (const TSubclassOf<ULevelSnapshotFilter>& CommonFilter : FilterModel->GetCommonFilters())
118   Вызывает CreateMenuEntry(MenuBuilder, CommonFilter, OnSelectFilter, IsFilterSelected)
120 Вызывает MenuBuilder.EndSection()
122 Возвращает *this
```

<a id="sym-885501"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::Build_FilterCategories

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 125 · function

```
FFilterMenuBuilder & __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::Build_FilterCategories()
```

Границы Ctags · строки 125–159

```
127 Вызывает MenuBuilder.BeginSection("FilterCategories", LOCTEXT("FilterMenu.FilterCategories", "Categories"))
129 Объявляет — const bool bDisplaySubmenuAsCheckbox = SetIsCategorySelected.IsSet() && IsCategorySelected.IsSet();
131 Объявляет — const TArray<FName> FilterCategories = FilterModel->GetCategories();
132 Перебор — for (const FName CategoryName : FilterCategories)
134   Объявляет — const FUIAction SubmenuAction = [this, CategoryName, bDisplaySubmenuAsCheckbox]() { if (bDisplaySubmenuAsCheckbox) { return FUIAction( FExecuteAction::CreateStatic(OnClickSubmenu, CategoryName, *IsCategorySelected, *SetIsCategorySelected), FCanExecuteAction(), FGetActionCheckState::CreateStatic(GetSubmenuCheckState, CategoryName, *IsCategorySelected) ); } return FUIAction(); }();
147   Вызывает MenuBuilder.AddSubMenu( FilterModel->CategoryNameToText(CategoryName), FText(), FNewMenuDelegate::CreateStatic(BuildSubmenu, CategoryName, TWeakObjectPtr<UFavoriteFilterContainer>(FilterModel), OnSelectFilter, IsFilterSelected), SubmenuAction, NAME_None, bDisplaySubmenuAsCheckbox ? EUserInterfaceActionType::ToggleButton : EUserInterfaceActionType::Button )
157 Вызывает MenuBuilder.EndSection()
158 Возвращает *this
```

<a id="sym-885502"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::Build_FilterCategories::__anonb1ceb1280402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 135 · function

```
__anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::Build_FilterCategories::__anonb1ceb1280402()
```

Лямбда AST · строки 135–145

```
134 Захват лямбды — [this, CategoryName, bDisplaySubmenuAsCheckbox]
136 Если (bDisplaySubmenuAsCheckbox)
138   Возвращает FUIAction( FExecuteAction::CreateStatic(OnClickSubmenu, CategoryName, *IsCategorySelected, *SetIsCategorySelected), FCanExecuteAction(), FGetActionCheckState::CreateStatic(GetSubmenuCheckState, CategoryName, *IsCategorySelected) )
144 Возвращает FUIAction()
```

<a id="sym-885503"></a>

## __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::MakeWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 161 · function

```
TSharedRef<SWidget> __anonb1ceb1280111::MakeFilterMenu::FFilterMenuBuilder::MakeWidget()
```

Возвращает результат MenuBuilder.MakeWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-885504"></a>

## SFilterSearchMenu::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 178 · function

```
void SFilterSearchMenu::Construct(const FArguments & InArgs,UFavoriteFilterContainer * InFavoriteFilters)
```

AST · строки 178–221

```
180 Если (!ensure(InArgs._OnSelectFilter.IsBound()))
182   Завершает вызов без значения
184 Вызывает ensureMsgf(InArgs._OptionalSetIsFilterCategorySelected.IsBound() == InArgs._OptionalIsFilterCategorySelected.IsBound(), TEXT("If you pass either SetIsFilterCategorySelected or IsFilterCategorySelected, the respective other must be passed in as well."))
186 Записывает в OnSelectFilter значение InArgs._OnSelectFilter
188 Вызывает SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Raw(this, &SFilterSearchMenu::OnSearchChangedString) .OnTextCommitted_Raw(this, &SFilterSearchMenu::OnSearchCommited)
192 Вызывает SAssignNew(SearchResultsWidget, SListView< TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> >) .ListItemsSource(&FilteredOptions) .OnMouseButtonClick(this, &SFilterSearchMenu::OnClickItem) .OnSelectionChanged(this, &SFilterSearchMenu::OnItemSelected) .OnKeyDownHandler(this, &SFilterSearchMenu::OnHandleListViewKeyDown) .OnGenerateRow(this, &SFilterSearchMenu::GenerateFilterClassWidget) .SelectionMode(ESelectionMode::Single)
201 Записывает в UnsearchedMenu значение MakeFilterMenu( InFavoriteFilters, OnSelectFilter, InArgs._OptionalIsFilterChecked.IsBound() ? InArgs._OptionalIsFilterChecked : TOptional<FIsFilterSelected>(), InArgs._OptionalSetIsFilterCategorySelected.IsBound() ? InArgs._OptionalSetIsFilterCategorySelected : TOptional<FSetIsCategorySelected>(), InArgs._OptionalIsFilterCategorySelected.IsBound() ? InArgs._OptionalIsFilterCategorySelected : TOptional<FIsCategorySelected>() )
210 Объявляет — FMenuBuilder BaseMenuBuilder(true, nullptr, nullptr, false, &FAppStyle::Get(), false);
211 Вызывает BaseMenuBuilder.AddWidget(SearchBox.ToSharedRef(), FText(), true, false)
212 Вызывает BaseMenuBuilder.AddWidget(SAssignNew(MenuContainer, SHorizontalBox), FText(), true, false)
213 Операция — ChildSlot [ BaseMenuBuilder.MakeWidget() ]
218 Записывает в UnfilteredOptions значение InFavoriteFilters->GetAllAvailableFilters()
219 Вызывает ShowUnsearchedMenu()
220 Вызывает ResetOptions()
```

<a id="sym-885505"></a>

## SFilterSearchMenu::GetSearchBox

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 223 · function

```
TSharedPtr<SSearchBox> SFilterSearchMenu::GetSearchBox() const
```

AST · строки 223–226

```
225 Возвращает SearchBox
```

<a id="sym-885506"></a>

## SFilterSearchMenu::ResetOptions

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 228 · function

```
void SFilterSearchMenu::ResetOptions()
```

AST · строки 228–233

```
230 Вызывает SelectedItem.Reset()
231 Вызывает FilteredOptions.Empty()
232 Вызывает Algo::Transform(UnfilteredOptions, FilteredOptions, [](const TSubclassOf<ULevelSnapshotFilter>& Item) { return MakeShared<TSubclassOf<ULevelSnapshotFilter>>(Item); })
```

<a id="sym-885507"></a>

## SFilterSearchMenu::ResetOptions::__anonb1ceb1280502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 232 · function

```
SFilterSearchMenu::ResetOptions::__anonb1ceb1280502(const TSubclassOf<ULevelSnapshotFilter>& Item)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает MakeShared<TSubclassOf<ULevelSnapshotFilter>>(Item)
```

<a id="sym-885508"></a>

## SFilterSearchMenu::OnSearchChangedString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 235 · function

```
void SFilterSearchMenu::OnSearchChangedString(const FText & SearchText)
```

AST · строки 235–272

```
237 Записывает в HighlightText значение SearchText
238 Вызывает ResetOptions()
240 Если (SearchText.IsEmpty())
242   Вызывает ShowUnsearchedMenu()
243   Завершает вызов без значения
245 Вызывает ShowSearchResults()
247 Объявляет — const FString SearchString = SearchText.ToString();
248 Цикл — for (int32 OptionIndex = 0; OptionIndex < FilteredOptions.Num(); ++OptionIndex)
250   Объявляет — const TSharedPtr<TSubclassOf<ULevelSnapshotFilter>>& FilterClass = FilteredOptions[OptionIndex];
252   Объявляет — const bool bIsSearchTextContainedInClass = FilterClass->Get()->GetDisplayNameText().ToString().Contains(SearchString, ESearchCase::IgnoreCase);
253   Если (!bIsSearchTextContainedInClass)
255     Вызывает FilteredOptions.RemoveAt(OptionIndex)
256     Операция — --OptionIndex
260 Если (FilteredOptions.Num() >= 1)
262   Записывает в SelectedItem значение FilteredOptions[0]
263   Вызывает SearchResultsWidget->SetItemSelection(SelectedItem, true)
265 Иначе
265   Если (SelectedItem.IsValid())
267     Вызывает SearchResultsWidget->SetItemSelection(SelectedItem, false)
268     Вызывает SelectedItem.Reset()
271 Вызывает SearchResultsWidget->RequestListRefresh()
```

<a id="sym-885509"></a>

## SFilterSearchMenu::OnSearchCommited

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 274 · function

```
void SFilterSearchMenu::OnSearchCommited(const FText & SearchText,ETextCommit::Type CommitType)
```

AST · строки 274–280

```
276 Если (CommitType == ETextCommit::OnEnter && SelectedItem.IsValid())
278   Вызывает OnUserConfirmedItemSelection(SelectedItem)
```

<a id="sym-885510"></a>

## SFilterSearchMenu::ShowUnsearchedMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 282 · function

```
void SFilterSearchMenu::ShowUnsearchedMenu()
```

AST · строки 282–289

```
284 Вызывает MenuContainer->ClearChildren()
285 Операция — MenuContainer->AddSlot() [ UnsearchedMenu.ToSharedRef() ]
```

<a id="sym-885511"></a>

## SFilterSearchMenu::ShowSearchResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 291 · function

```
void SFilterSearchMenu::ShowSearchResults()
```

AST · строки 291–298

```
293 Вызывает MenuContainer->ClearChildren()
294 Операция — MenuContainer->AddSlot() [ SearchResultsWidget.ToSharedRef() ]
```

<a id="sym-885512"></a>

## SFilterSearchMenu::OnClickItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 300 · function

```
void SFilterSearchMenu::OnClickItem(const TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> Item)
```

Передаёт управление OnUserConfirmedItemSelection с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает OnUserConfirmedItemSelection(Item)
```

<a id="sym-885513"></a>

## SFilterSearchMenu::OnItemSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 305 · function

```
void SFilterSearchMenu::OnItemSelected(const TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 305–313

```
307 Записывает в SelectedItem значение Item
309 Если (Item.IsValid() && SelectInfo == ESelectInfo::OnKeyPress)
311   Вызывает OnUserConfirmedItemSelection(Item)
```

<a id="sym-885514"></a>

## SFilterSearchMenu::OnHandleListViewKeyDown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 315 · function

```
FReply SFilterSearchMenu::OnHandleListViewKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

AST · строки 315–323

```
317 Если (KeyEvent.GetKey() == EKeys::Enter && SelectedItem.IsValid())
319   Вызывает OnUserConfirmedItemSelection(SelectedItem)
320   Возвращает FReply::Handled()
322 Возвращает FReply::Unhandled()
```

<a id="sym-885515"></a>

## SFilterSearchMenu::GenerateFilterClassWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 325 · function

```
TSharedRef<ITableRow> SFilterSearchMenu::GenerateFilterClassWidget(TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 325–335

```
327 Возвращает SNew(STableRow< TSharedPtr<FName> >, OwnerTable) .ShowSelection(true) .Content() [ SNew(STextBlock) .Text(InItem->Get()->GetDisplayNameText()) .HighlightText(HighlightText) ]
```

<a id="sym-885516"></a>

## SFilterSearchMenu::OnUserConfirmedItemSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.cpp, строка 337 · function

```
void SFilterSearchMenu::OnUserConfirmedItemSelection(TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> Item)
```

AST · строки 337–343

```
339 Вызывает OnSelectFilter.Execute(Item->Get())
341 Объявляет — const TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow( AsShared() ).ToSharedRef();
342 Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentContextMenuWindow )
```

<a id="sym-885517"></a>

## SFilterSearchMenu::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 21 · prototype

```
SFilterSearchMenu::DECLARE_DELEGATE_OneParam(FFilterDelegate,const TSubclassOf<ULevelSnapshotFilter> &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FFilterDelegate,const TSubclassOf<ULevelSnapshotFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885518"></a>

## SFilterSearchMenu::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 22 · prototype

```
SFilterSearchMenu::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsFilterSelected,const TSubclassOf<ULevelSnapshotFilter> &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsFilterSelected,const TSubclassOf<ULevelSnapshotFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-885519"></a>

## SFilterSearchMenu::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 23 · prototype

```
SFilterSearchMenu::DECLARE_DELEGATE_TwoParams(FSetIsCategorySelected,FName,bool)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetIsCategorySelected,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-885520"></a>

## SFilterSearchMenu::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 24 · prototype

```
SFilterSearchMenu::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsCategorySelected,FName)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsCategorySelected,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-885521"></a>

## SFilterSearchMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 27 · function

```
SFilterSearchMenu::SLATE_BEGIN_ARGS(SFilterSearchMenu)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-885522"></a>

## SFilterSearchMenu::SLATE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 29 · prototype

```
SFilterSearchMenu::SLATE_EVENT(FFilterDelegate,OnSelectFilter)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-885523"></a>

## SFilterSearchMenu::GetSearchBox

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 37 · prototype

```
TSharedPtr<SSearchBox> SFilterSearchMenu::GetSearchBox() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885505)

<a id="sym-885524"></a>

## SFilterSearchMenu::ResetOptions

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 41 · prototype

```
void SFilterSearchMenu::ResetOptions()
```

[Разбор связанной реализации](symbols-0886.md#sym-885506)

<a id="sym-885525"></a>

## SFilterSearchMenu::OnSearchChangedString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 43 · prototype

```
void SFilterSearchMenu::OnSearchChangedString(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0886.md#sym-885508)

<a id="sym-885526"></a>

## SFilterSearchMenu::OnSearchCommited

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 44 · prototype

```
void SFilterSearchMenu::OnSearchCommited(const FText & SearchText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0886.md#sym-885509)

<a id="sym-885527"></a>

## SFilterSearchMenu::ShowUnsearchedMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 46 · prototype

```
void SFilterSearchMenu::ShowUnsearchedMenu()
```

[Разбор связанной реализации](symbols-0886.md#sym-885510)

<a id="sym-885528"></a>

## SFilterSearchMenu::ShowSearchResults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 47 · prototype

```
void SFilterSearchMenu::ShowSearchResults()
```

[Разбор связанной реализации](symbols-0886.md#sym-885511)

<a id="sym-885529"></a>

## SFilterSearchMenu::OnClickItem

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 49 · prototype

```
void SFilterSearchMenu::OnClickItem(const TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> Item)
```

[Разбор связанной реализации](symbols-0886.md#sym-885512)

<a id="sym-885530"></a>

## SFilterSearchMenu::OnItemSelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 50 · prototype

```
void SFilterSearchMenu::OnItemSelected(const TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0886.md#sym-885513)

<a id="sym-885531"></a>

## SFilterSearchMenu::OnHandleListViewKeyDown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 51 · prototype

```
FReply SFilterSearchMenu::OnHandleListViewKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885514)

<a id="sym-885532"></a>

## SFilterSearchMenu::GenerateFilterClassWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 52 · prototype

```
TSharedRef<ITableRow> SFilterSearchMenu::GenerateFilterClassWidget(TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885515)

<a id="sym-885533"></a>

## SFilterSearchMenu::OnUserConfirmedItemSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SFilterSearchMenu.h, строка 55 · prototype

```
void SFilterSearchMenu::OnUserConfirmedItemSelection(TSharedPtr<TSubclassOf<ULevelSnapshotFilter>> Item)
```

[Разбор связанной реализации](symbols-0886.md#sym-885516)

Комментарий исходника

```
Calls delegate and closes this menu
```

<a id="sym-885534"></a>

## SHoverableFilterActions::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.cpp, строка 16 · function

```
void SHoverableFilterActions::Construct(FArguments InArgs,TWeakPtr<SWidget> InHoverOwner)
```

AST · строки 16–67

```
18 Записывает в IsFilterIgnored значение InArgs._IsFilterIgnored
19 Записывает в OnChangeFilterIgnored значение InArgs._OnChangeFilterIgnored
20 Записывает в OnPressDelete значение InArgs._OnPressDelete
22 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.IgnoreFilterBorder")) .BorderBackgroundColor(InArgs._BackgroundHoverColor) .Visibility_Lambda([InHoverOwner]() { return InHoverOwner.Pin()->IsHovered() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden; }) [ SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) // Shift it as far to the right as possible + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.f) // Checkbox + SHorizontalBox::Slot() .Padding(4.f, 0.f) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState){ OnChangeFilterIgnored.ExecuteIfBound(NewState != ECheckBoxState::Checked); }) .IsChecked_Lambda([this](){ return IsFilterIgnored.Execute() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .ToolTipText_Lambda([this](){ return IsFilterIgnored.Execute() ? LOCTEXT("FilterRow.Ignored", "Enable filter. Filter is ignored.") : LOCTEXT("FilterRow.NotIgnored", "Ignore filter. Filter is enabled."); }) ] // Remove Button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Lambda([this]() { OnPressDelete.ExecuteIfBound(); return FReply::Handled(); }) .ButtonStyle(FLevelSnapshotsEditorStyle::Get(), "LevelSnapshotsEditor.RemoveFilterButton") [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ] ]
```

<a id="sym-885535"></a>

## SHoverableFilterActions::Construct::__anon3ae5e3060102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.cpp, строка 27 · function

```
SHoverableFilterActions::Construct::__anon3ae5e3060102()
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [InHoverOwner]
27 Возвращает InHoverOwner.Pin()->IsHovered() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
```

<a id="sym-885536"></a>

## SHoverableFilterActions::Construct::__anon3ae5e3060202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.cpp, строка 44 · function

```
SHoverableFilterActions::Construct::__anon3ae5e3060202(ECheckBoxState NewState)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Вызывает OnChangeFilterIgnored.ExecuteIfBound(NewState != ECheckBoxState::Checked)
```

<a id="sym-885537"></a>

## SHoverableFilterActions::Construct::__anon3ae5e3060302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.cpp, строка 45 · function

```
SHoverableFilterActions::Construct::__anon3ae5e3060302()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Возвращает IsFilterIgnored.Execute() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-885538"></a>

## SHoverableFilterActions::Construct::__anon3ae5e3060402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.cpp, строка 46 · function

```
SHoverableFilterActions::Construct::__anon3ae5e3060402()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [this]
46 Возвращает IsFilterIgnored.Execute() ? LOCTEXT("FilterRow.Ignored", "Enable filter. Filter is ignored.") : LOCTEXT("FilterRow.NotIgnored", "Ignore filter. Filter is enabled.")
```

<a id="sym-885539"></a>

## SHoverableFilterActions::Construct::__anon3ae5e3060502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.cpp, строка 55 · function

```
SHoverableFilterActions::Construct::__anon3ae5e3060502()
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [this]
56 Вызывает OnPressDelete.ExecuteIfBound()
57 Возвращает FReply::Handled()
```

<a id="sym-885540"></a>

## SHoverableFilterActions::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.h, строка 15 · prototype

```
SHoverableFilterActions::DECLARE_DELEGATE_RetVal(bool,FIsFilterIgnored)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsFilterIgnored). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-885541"></a>

## SHoverableFilterActions::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.h, строка 16 · prototype

```
SHoverableFilterActions::DECLARE_DELEGATE_OneParam(FOnChangeFilterIgnored,bool)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChangeFilterIgnored,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885542"></a>

## SHoverableFilterActions::DECLARE_DELEGATE

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.h, строка 17 · prototype

```
SHoverableFilterActions::DECLARE_DELEGATE(FOnPressDelete)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPressDelete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-885543"></a>

## SHoverableFilterActions::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.h, строка 19 · function

```
SHoverableFilterActions::SLATE_BEGIN_ARGS(SHoverableFilterActions)
```

AST · строки 19–22

```
20 Инициализирует — : _BackgroundHoverColor(FLinearColor(0.f, 0.f, 0.f, 0.f))
22 Пустое тело функции.
```

<a id="sym-885544"></a>

## SHoverableFilterActions::SLATE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SHoverableFilterActions.h, строка 23 · prototype

```
SHoverableFilterActions::SLATE_EVENT(FIsFilterIgnored,IsFilterIgnored)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-885545"></a>

## SLevelSnapshotsFilterCheckBox::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.cpp, строка 10 · function

```
void SLevelSnapshotsFilterCheckBox::Construct(const FArguments & Args)
```

AST · строки 10–49

```
12 Записывает в OnFilterCtrlClicked значение Args._OnFilterCtrlClicked
13 Записывает в OnFilterAltClicked значение Args._OnFilterAltClicked
14 Записывает в OnFilterMiddleButtonClicked значение Args._OnFilterMiddleButtonClicked
15 Записывает в OnFilterRightButtonClicked значение Args._OnFilterRightButtonClicked
16 Записывает в OnFilterClickedOnce значение Args._OnFilterClickedOnce
18 Объявляет — TSharedPtr<SImage> Image;
20 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(Image, SImage) .Image(FAppStyle::Get().GetBrush("ContentBrowser.FilterImage")) .ColorAndOpacity(Args._ForegroundColor) ] + SHorizontalBox::Slot() .Padding(Args._Padding) .VAlign(VAlign_Center) [ Args._Content.Widget ] ]
39 Вызывает Image->SetOnMouseButtonUp(FPointerEventHandler::CreateLambda( [this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (OnFilterClickedOnce.IsBound() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) { return OnFilterClickedOnce.Execute(); } return FReply::Handled(); }) )
```

<a id="sym-885546"></a>

## SLevelSnapshotsFilterCheckBox::Construct::__anon453f0b3f0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.cpp, строка 41 · function

```
SLevelSnapshotsFilterCheckBox::Construct::__anon453f0b3f0102(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 41–47

```
40 Захват лямбды — [this]
42 Если (OnFilterClickedOnce.IsBound() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
44   Возвращает OnFilterClickedOnce.Execute()
46 Возвращает FReply::Handled()
```

<a id="sym-885547"></a>

## SLevelSnapshotsFilterCheckBox::OnMouseButtonDown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.cpp, строка 51 · function

```
FReply SLevelSnapshotsFilterCheckBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FReply::Handled()
```

<a id="sym-885548"></a>

## SLevelSnapshotsFilterCheckBox::OnMouseButtonUp

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.cpp, строка 55 · function

```
FReply SLevelSnapshotsFilterCheckBox::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 55–75

```
57 Если (InMouseEvent.IsControlDown() && OnFilterCtrlClicked.IsBound())
59   Возвращает OnFilterCtrlClicked.Execute().ReleaseMouseCapture()
61 Если (InMouseEvent.IsAltDown() && OnFilterAltClicked.IsBound())
63   Возвращает OnFilterAltClicked.Execute().ReleaseMouseCapture()
65 Если (InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnFilterMiddleButtonClicked.IsBound())
67   Возвращает OnFilterMiddleButtonClicked.Execute().ReleaseMouseCapture()
69 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnFilterRightButtonClicked.IsBound())
71   Возвращает OnFilterRightButtonClicked.Execute().ReleaseMouseCapture()
74 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-885549"></a>

## SLevelSnapshotsFilterCheckBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.h, строка 18 · function

```
SLevelSnapshotsFilterCheckBox::SLATE_BEGIN_ARGS(SLevelSnapshotsFilterCheckBox)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-885550"></a>

## SLevelSnapshotsFilterCheckBox::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.h, строка 20 · prototype

```
SLevelSnapshotsFilterCheckBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-885551"></a>

## SLevelSnapshotsFilterCheckBox::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.h, строка 31 · prototype

```
void SLevelSnapshotsFilterCheckBox::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0886.md#sym-885545)

<a id="sym-885552"></a>

## SLevelSnapshotsFilterCheckBox::OnMouseButtonDown

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.h, строка 33 · prototype

```
FReply SLevelSnapshotsFilterCheckBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885547)

<a id="sym-885553"></a>

## SLevelSnapshotsFilterCheckBox::OnMouseButtonUp

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SLevelSnapshotsFilterCheckBox.h, строка 34 · prototype

```
FReply SLevelSnapshotsFilterCheckBox::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885548)

<a id="sym-885554"></a>

## __anoncb45cbf20111::SaveAs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.cpp, строка 25 · function

```
void __anoncb45cbf20111::SaveAs(TWeakObjectPtr<UFilterLoader> FilterLoader)
```

Передаёт управление FilterLoader->SaveAs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FilterLoader->SaveAs()
```

<a id="sym-885555"></a>

## __anoncb45cbf20111::SaveExisting

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.cpp, строка 30 · function

```
void __anoncb45cbf20111::SaveExisting(TWeakObjectPtr<UFilterLoader> FilterLoader)
```

AST · строки 30–48

```
32 Объявляет — const TOptional<FAssetData> CurrentlySelected = FilterLoader->GetAssetLastSavedOrLoaded();
33 Если (ensure(CurrentlySelected.IsSet()))
35   Объявляет — FFormatOrderedArguments Arguments;
36   Вызывает Arguments.Add(FText::FromString(CurrentlySelected->AssetName.ToString()))
37   Объявляет — const FText Text = FText::Format(LOCTEXT("ConfirmOverwriteText", "This replaces the filters in asset {0} with ones set up in the editor. Are you sure?"), Arguments);
38   Объявляет — const FText Title = LOCTEXT("ConfirmOverwriteTitle", "Confirm save");
40   Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::OkCancel, Text, Title);
41   Если (Answer == EAppReturnType::Cancel)
43     Завершает вызов без значения
47 Вызывает FilterLoader->OverwriteExisting()
```

<a id="sym-885556"></a>

## __anoncb45cbf20111::OnSelectPreset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.cpp, строка 50 · function

```
void __anoncb45cbf20111::OnSelectPreset(const FAssetData & SelectedAssetData,TWeakObjectPtr<ULevelSnapshotsEditorData> EditorData)
```

AST · строки 50–74

```
52 Если (!ensure(EditorData.IsValid()))
54   Завершает вызов без значения
57 Объявляет — UObject* Loaded = SelectedAssetData.GetAsset();
58 Объявляет — ULevelSnapshotsFilterPreset* AsFilter = Cast<ULevelSnapshotsFilterPreset>(Loaded);
59 Если (!ensure(Loaded) || !ensure(AsFilter))
61   Завершает вызов без значения
64 Объявляет — TWeakObjectPtr<UFilterLoader> FilterLoader = EditorData->GetFilterLoader();
65 Объявляет — const TOptional<FAssetData> PreviousSelection = FilterLoader->GetAssetLastSavedOrLoaded();
67 Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("LoseChangesDialogText", "Are you sure you want to load another preset? Any changes you made will be lost."), LOCTEXT("LoseChangesDialogTitle", "Lose changes"));
68 Если (Answer == EAppReturnType::Cancel)
70   Завершает вызов без значения
73 Вызывает FilterLoader->LoadAsset(AsFilter)
```

<a id="sym-885557"></a>

## SSaveAndLoadFilters::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.cpp, строка 77 · function

```
void SSaveAndLoadFilters::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 77–114

```
79 Если (!ensure(InEditorData))
81   Завершает вызов без значения
84 Записывает в EditorData значение InEditorData
85 Записывает в FilterLoader значение InEditorData->GetFilterLoader()
87 Операция — ChildSlot [ SNew(SComboButton) .ToolTipText(LOCTEXT("SaveLoad_Tooltip", "Export the current filter to an asset, or load a previously saved filter.")) .ContentPadding(4.f) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .OnGetMenuContent(this, &SSaveAndLoadFilters::GenerateSaveLoadMenu) .ForegroundColor(FSlateColor::UseForeground()) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 1, 4, 0) .AutoWidth() [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(ULevelSnapshotsFilterPreset::StaticClass())) ] + SHorizontalBox::Slot() .Padding(0, 1, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("SavedToolbarButton", "Save / Load Preset")) ] ] ]
```

<a id="sym-885558"></a>

## SSaveAndLoadFilters::GenerateSaveLoadMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.cpp, строка 116 · function

```
TSharedRef<SWidget> SSaveAndLoadFilters::GenerateSaveLoadMenu()
```

AST · строки 116–173

```
118 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
120 Объявляет — const TOptional<FAssetData> SelectedFilter = FilterLoader->GetAssetLastSavedOrLoaded();
121 Если (SelectedFilter.IsSet())
123   Объявляет — FFormatOrderedArguments Arguements;
124   Вызывает Arguements.Add(FText::FromString(SelectedFilter->AssetName.ToString()))
125   Объявляет — const FText EntryName = FText::Format(LOCTEXT("LoadFilters.LoadedName", "Save \"{0}\""), Arguements);
127   Вызывает MenuBuilder.AddMenuEntry( EntryName, LOCTEXT("SaveExistingFiltersToolTip", "Overwrite the asset you last loaded"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"), FUIAction( FExecuteAction::CreateStatic(&SaveExisting, FilterLoader) ) )
137 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveFiltersAs", "Save as..."), LOCTEXT("SaveFiltersAsToolTip", "Saves a new asset."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAssetAs"), FUIAction( FExecuteAction::CreateStatic(&SaveAs, FilterLoader) ) )
146 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LoadPreset_MenuSection", "Load preset"))
148 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
150 Объявляет — FAssetPickerConfig AssetPickerConfig;
151 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ULevelSnapshotsFilterPreset::StaticClass()->GetClassPathName())
152 Записывает в AssetPickerConfig.bAllowNullSelection значение false
153 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
154 Вызывает AssetPickerConfig.OnAssetSelected.BindStatic(OnSelectPreset, EditorData)
155 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
156 Записывает в AssetPickerConfig.bAllowDragging значение false
158 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .HeightOverride(300) .WidthOverride(300) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ];
168 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
170 Вызывает MenuBuilder.EndSection()
172 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-885559"></a>

## SSaveAndLoadFilters::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.h, строка 16 · function

```
SSaveAndLoadFilters::SLATE_BEGIN_ARGS(SSaveAndLoadFilters)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-885560"></a>

## SSaveAndLoadFilters::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.h, строка 18 · prototype

```
SSaveAndLoadFilters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885561"></a>

## SSaveAndLoadFilters::GenerateSaveLoadMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/Filter/SSaveAndLoadFilters.h, строка 24 · prototype

```
TSharedRef<SWidget> SSaveAndLoadFilters::GenerateSaveLoadMenu()
```

[Разбор связанной реализации](symbols-0886.md#sym-885558)

<a id="sym-885562"></a>

## SLevelSnapshotsEditorBrowser::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 32 · function

```
void SLevelSnapshotsEditorBrowser::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 32–75

```
34 Записывает в OwningWorldPathAttribute значение InArgs._OwningWorldPath
35 Записывает в EditorData значение InEditorData
37 Вызывает check(OwningWorldPathAttribute.IsSet())
39 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
42 Объявляет — FARFilter ARFilter;
43 Вызывает ARFilter.ClassPaths.Add(ULevelSnapshot::StaticClass()->GetClassPathName())
45 Объявляет — FAssetPickerConfig AssetPickerConfig;
46 Записывает в AssetPickerConfig.CustomColumns значение GetCustomColumns()
47 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
48 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
49 Записывает в AssetPickerConfig.bAllowNullSelection значение false
50 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
51 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
52 Записывает в AssetPickerConfig.bAllowDragging значение false
53 Записывает в AssetPickerConfig.bCanShowClasses значение false
54 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
55 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
56 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
57 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("LevelSnapshotPicker")
58 Записывает в AssetPickerConfig.ThumbnailScale значение 0.8f
59 Записывает в AssetPickerConfig.Filter значение ARFilter
60 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
61 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetSelected::CreateSP(this, &SLevelSnapshotsEditorBrowser::OnAssetDoubleClicked)
63 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SLevelSnapshotsEditorBrowser::OnShouldFilterAsset)
65 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu)
67 Записывает в AssetPickerConfig.OnGetCustomAssetToolTip значение FOnGetCustomAssetToolTip::CreateSP(this, &SLevelSnapshotsEditorBrowser::CreateCustomTooltip)
71 Операция — ChildSlot [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-885563"></a>

## SLevelSnapshotsEditorBrowser::~SLevelSnapshotsEditorBrowser

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 77 · function

```
SLevelSnapshotsEditorBrowser::~SLevelSnapshotsEditorBrowser()
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-885564"></a>

## SLevelSnapshotsEditorBrowser::SelectAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 82 · function

```
void SLevelSnapshotsEditorBrowser::SelectAsset(const FAssetData & InAssetData) const
```

AST · строки 82–97

```
84 Вызывает SCOPED_SNAPSHOT_EDITOR_TRACE(SelectSnapshotAsset)
86 Объявляет — FScopedSlowTask SelectSnapshot(100.f, LOCTEXT("SelectSnapshotKey", "Loading snapshot"));
87 Вызывает SelectSnapshot.EnterProgressFrame(60.f)
88 Вызывает SelectSnapshot.MakeDialog()
90 Объявляет — ULevelSnapshot* Snapshot = Cast<ULevelSnapshot>(InAssetData.GetAsset());
92 Вызывает SelectSnapshot.EnterProgressFrame(40.f)
93 Если (ensure(Snapshot && EditorData.IsValid()))
95   Вызывает EditorData->SetActiveSnapshot(Snapshot)
```

<a id="sym-885565"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 99 · function

```
TArray<FAssetViewCustomColumn> SLevelSnapshotsEditorBrowser::GetCustomColumns() const
```

AST · строки 99–170

```
101 Объявляет — TArray<FAssetViewCustomColumn> ReturnValue;
104 Объявляет — auto ColumnStringReturningLambda = [](const FAssetData& AssetData, const FName& ColumnName) { FString AssetMetaData; const bool bHasMetaTag = AssetData.GetTagValue(ColumnName, AssetMetaData); AssetMetaData = bHasMetaTag ? FSoftObjectPath(AssetMetaData).GetAssetName() : ""; return AssetMetaData; };
113 Объявляет — FAssetViewCustomColumn Column;
114 Записывает в Column.ColumnName значение FName("MapPath")
115 Записывает в Column.DataType значение UObject::FAssetRegistryTag::TT_Alphabetical
116 Записывает в Column.DisplayName значение LOCTEXT("SnapshotMapNameColumnName", "Owning Map")
117 Записывает в Column.OnGetColumnData значение FOnGetCustomAssetColumnData::CreateLambda(ColumnStringReturningLambda)
118 Записывает в Column.OnGetColumnDisplayText значение FOnGetCustomAssetColumnDisplayText::CreateLambda( [ColumnStringReturningLambda](const FAssetData& AssetData, const FName& ColumnName) { return FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName)); })
124 Вызывает ReturnValue.Add(Column)
128 Объявляет — auto ColumnStringReturningLambda = [](const FAssetData& AssetData, const FName& ColumnName) { FString AssetMetaData; return AssetData.GetTagValue(ColumnName, AssetMetaData) ? AssetMetaData : ""; };
134 Объявляет — FAssetViewCustomColumn Column;
135 Записывает в Column.ColumnName значение FName("SnapshotDescription")
136 Записывает в Column.DataType значение UObject::FAssetRegistryTag::TT_Alphabetical
137 Записывает в Column.DisplayName значение LOCTEXT("SnapshotDescriptionColumnName", "Description")
138 Записывает в Column.OnGetColumnData значение FOnGetCustomAssetColumnData::CreateLambda(ColumnStringReturningLambda)
139 Записывает в Column.OnGetColumnDisplayText значение FOnGetCustomAssetColumnDisplayText::CreateLambda( [ColumnStringReturningLambda](const FAssetData& AssetData, const FName& ColumnName) { return FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName)); })
145 Вызывает ReturnValue.Add(Column)
149 Объявляет — auto ColumnStringReturningLambda = [](const FAssetData& AssetData, const FName& ColumnName) { FString AssetMetaData; return AssetData.GetTagValue(ColumnName, AssetMetaData) ? AssetMetaData : ""; };
155 Объявляет — FAssetViewCustomColumn Column;
156 Записывает в Column.ColumnName значение FName("CaptureTime")
157 Записывает в Column.DataType значение UObject::FAssetRegistryTag::TT_Alphabetical
158 Записывает в Column.DisplayName значение LOCTEXT("SnapshotCaptureTimeColumnName", "Time Taken")
159 Записывает в Column.OnGetColumnData значение FOnGetCustomAssetColumnData::CreateLambda(ColumnStringReturningLambda)
160 Записывает в Column.OnGetColumnDisplayText значение FOnGetCustomAssetColumnDisplayText::CreateLambda( [ColumnStringReturningLambda](const FAssetData& AssetData, const FName& ColumnName) { return FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName)); })
166 Вызывает ReturnValue.Add(Column)
169 Возвращает ReturnValue
```

<a id="sym-885566"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 105 · function

```
SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80102(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — []
106 Объявляет — FString AssetMetaData;
107 Объявляет — const bool bHasMetaTag = AssetData.GetTagValue(ColumnName, AssetMetaData);
108 Записывает в AssetMetaData значение bHasMetaTag ? FSoftObjectPath(AssetMetaData).GetAssetName() : ""
110 Возвращает AssetMetaData
```

<a id="sym-885567"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 121 · function

```
SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80202(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [ColumnStringReturningLambda]
122 Возвращает FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName))
```

<a id="sym-885568"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 129 · function

```
SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80302(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — []
130 Объявляет — FString AssetMetaData;
131 Возвращает AssetData.GetTagValue(ColumnName, AssetMetaData) ? AssetMetaData : ""
```

<a id="sym-885569"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 142 · function

```
SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80402(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [ColumnStringReturningLambda]
143 Возвращает FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName))
```

<a id="sym-885570"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 150 · function

```
SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80502(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — []
151 Объявляет — FString AssetMetaData;
152 Возвращает AssetData.GetTagValue(ColumnName, AssetMetaData) ? AssetMetaData : ""
```

<a id="sym-885571"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 163 · function

```
SLevelSnapshotsEditorBrowser::GetCustomColumns::__anon56680da80602(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [ColumnStringReturningLambda]
164 Возвращает FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName))
```

<a id="sym-885572"></a>

## SLevelSnapshotsEditorBrowser::OnAssetDoubleClicked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 172 · function

```
void SLevelSnapshotsEditorBrowser::OnAssetDoubleClicked(const FAssetData & InAssetData) const
```

Передаёт управление SelectAsset с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает SelectAsset(InAssetData)
```

<a id="sym-885573"></a>

## SLevelSnapshotsEditorBrowser::OnShouldFilterAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 177 · function

```
bool SLevelSnapshotsEditorBrowser::OnShouldFilterAsset(const FAssetData & InAssetData) const
```

AST · строки 177–184

```
179 Объявляет — const FString SnapshotMapPath = InAssetData.GetTagValueRef<FString>("MapPath");
181 Объявляет — const bool bShouldFilter = SnapshotMapPath != OwningWorldPathAttribute.Get().ToString();
183 Возвращает bShouldFilter
```

<a id="sym-885574"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 186 · function

```
TSharedPtr<SWidget> SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 186–276

```
188 Если (SelectedAssets.Num() <= 0)
190   Возвращает nullptr
193 Объявляет — UObject* SelectedAsset = SelectedAssets[0].GetAsset();
194 Если (SelectedAsset == nullptr)
196   Возвращает nullptr
199 Объявляет — FMenuBuilder MenuBuilder(true, MakeShared<FUICommandList>());
201 Вызывает MenuBuilder.BeginSection(TEXT("Asset"), NSLOCTEXT("ReferenceViewerSchema", "AssetSectionLabel", "Asset"))
203 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AssetTypeActions_LevelSnapshot_UpdateSnapshotData", "Update Snapshot Data"), LOCTEXT("AssetTypeActions_LevelSnapshot_UpdateSnapshotDataToolTip", "Record a snapshot of the current map to this snapshot asset and update the thumbnail. Equivalent to 'Take Snapshot'. Select only one Level Snapshot asset at a time."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FUIAction( FExecuteAction::CreateLambda([SelectedAsset] { if (const TObjectPtr<ULevelSnapshot> LevelSnapshotAsset = Cast<ULevelSnapshot>(SelectedAsset)) { if (UWorld* World = ULevelSnapshotsEditorData::GetEditorWorld()) { LevelSnapshotAsset->SnapshotWorld(World); ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(LevelSnapshotAsset); LevelSnapshotAsset->MarkPackageDirty(); } } }), FCanExecuteAction::CreateLambda([] () { return true; }) ) )
223 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AssetTypeActions_LevelSnapshot_CaptureThumbnail", "Capture Thumbnail"), LOCTEXT("AssetTypeActions_LevelSnapshot_CaptureThumbnailsToolTip2", "Capture and update the thumbnail only for this asset."), FSlateIcon(FLevelSnapshotsEditorStyle::GetStyleSetName(), "LevelSnapshots.ToolbarButton.Small"), FUIAction( FExecuteAction::CreateLambda([SelectedAsset] { if (const TObjectPtr<ULevelSnapshot> LevelSnapshotAsset = Cast<ULevelSnapshot>(SelectedAsset)) { ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(LevelSnapshotAsset); LevelSnapshotAsset->MarkPackageDirty(); } }), FCanExecuteAction::CreateLambda([] () { return true; }) ) )
239 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Browse", "Browse to Asset"), LOCTEXT("BrowseTooltip", "Browses to the associated asset and selects it in the most recently used Content Browser (summoning one if necessary)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction( FExecuteAction::CreateLambda([SelectedAsset] () { if (SelectedAsset) { const TArray<FAssetData>& Assets = { SelectedAsset }; FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(Assets); } }), FCanExecuteAction::CreateLambda([] () { return true; }) ) )
257 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenSnapshot", "Open Snapshot in Editor"), LOCTEXT("OpenSnapshotToolTip", "Open this snapshot in the Level Snapshots Editor."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FUIAction( FExecuteAction::CreateLambda([this, SelectedAsset] () { if (SelectedAsset) { SelectAsset(SelectedAsset); } }), FCanExecuteAction::CreateLambda([] () { return true; }) ) )
273 Вызывает MenuBuilder.EndSection()
275 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-885575"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 208 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80702
```

Лямбда AST · строки 208–218

```
208 Захват лямбды — [SelectedAsset]
209 Если (const TObjectPtr<ULevelSnapshot> LevelSnapshotAsset = Cast<ULevelSnapshot>(SelectedAsset))
211   Если (UWorld* World = ULevelSnapshotsEditorData::GetEditorWorld())
213     Вызывает LevelSnapshotAsset->SnapshotWorld(World)
214     Вызывает ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(LevelSnapshotAsset)
215     Вызывает LevelSnapshotAsset->MarkPackageDirty()
```

<a id="sym-885576"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 219 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80802()
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — []
219 Возвращает true
```

<a id="sym-885577"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 228 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80902
```

Лямбда AST · строки 228–234

```
228 Захват лямбды — [SelectedAsset]
229 Если (const TObjectPtr<ULevelSnapshot> LevelSnapshotAsset = Cast<ULevelSnapshot>(SelectedAsset))
231   Вызывает ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(LevelSnapshotAsset)
232   Вызывает LevelSnapshotAsset->MarkPackageDirty()
```

<a id="sym-885578"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 235 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80a02()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Возвращает true
```

<a id="sym-885579"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 245 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80b02()
```

Лямбда AST · строки 245–252

```
244 Захват лямбды — [SelectedAsset]
246 Если (SelectedAsset)
248   Объявляет — const TArray<FAssetData>& Assets = { SelectedAsset };
249   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
250   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-885580"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 253 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80c02()
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает true
```

<a id="sym-885581"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 263 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80d02()
```

Лямбда AST · строки 263–268

```
262 Захват лямбды — [this, SelectedAsset]
264 Если (SelectedAsset)
266   Вызывает SelectAsset(SelectedAsset)
```

<a id="sym-885582"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 269 · function

```
SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu::__anon56680da80e02()
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает true
```

<a id="sym-885583"></a>

## SLevelSnapshotsEditorBrowser::CreateCustomTooltip

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.cpp, строка 278 · function

```
TSharedRef<SToolTip> SLevelSnapshotsEditorBrowser::CreateCustomTooltip(FAssetData & AssetData)
```

AST · строки 278–362

```
280 Объявляет — constexpr uint32 MaxTooltipWidth = 1024;
281 Объявляет — constexpr uint32 ThumbnailSize = 256;
282 Объявляет — constexpr uint32 MaxDescriptionHeight = ThumbnailSize / 3 * 2;
284 Объявляет — const TSharedRef<FAssetThumbnail> AssetThumbnail = MakeShared<FAssetThumbnail>( AssetData, ThumbnailSize, ThumbnailSize, UThumbnailManager::Get().GetSharedThumbnailPool() );
292 Объявляет — FAssetThumbnailConfig AssetThumbnailConfig;
293 Записывает в AssetThumbnailConfig.bAllowFadeIn значение false
294 Записывает в AssetThumbnailConfig.bAllowRealTimeOnHovered значение false
295 Записывает в AssetThumbnailConfig.bForceGenericThumbnail значение false
296 Записывает в AssetThumbnailConfig.ColorStripOrientation значение EThumbnailColorStripOrientation::VerticalRightEdge
298 Объявляет — FString OutDescription;
299 Вызывает AssetData.GetTagValue("SnapshotDescription",OutDescription)
301 Объявляет — FString OutCaptureTime;
302 Вызывает AssetData.GetTagValue("CaptureTime",OutCaptureTime)
304 Объявляет — FSlateFontInfo AssetNameTextFont = FAppStyle::Get().GetFontStyle("Bold");
305 Записывает в AssetNameTextFont.Size значение 10
307 Возвращает SNew(SToolTip) [ SNew(SBox) .MaxDesiredWidth(MaxTooltipWidth) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SBox) .HeightOverride(ThumbnailSize + 5) // Offset for asset color strip .WidthOverride(ThumbnailSize) [ AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig) ] ] +SHorizontalBox::Slot() .MaxWidth(MaxTooltipWidth - ThumbnailSize) .VAlign(VAlign_Center) .Padding(FMargin(5.f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(AssetData.AssetName)) .Font(AssetNameTextFont) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(OutCaptureTime)) ] +SVerticalBox::Slot() .MaxHeight(MaxDescriptionHeight) [ SNew(STextBlock) .Text(FText::FromString(OutDescription)) .AutoWrapText(true) .WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] ]
```

<a id="sym-885584"></a>

## SLevelSnapshotsEditorBrowser::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 17 · function

```
SLevelSnapshotsEditorBrowser::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorBrowser)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-885585"></a>

## SLevelSnapshotsEditorBrowser::SLATE_ATTRIBUTE

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 21 · prototype

```
SLevelSnapshotsEditorBrowser::SLATE_ATTRIBUTE(FSoftObjectPath,OwningWorldPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Attribute for retrieving the current context
```

<a id="sym-885586"></a>

## SLevelSnapshotsEditorBrowser::SelectAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 28 · prototype

```
void SLevelSnapshotsEditorBrowser::SelectAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885564)

<a id="sym-885587"></a>

## SLevelSnapshotsEditorBrowser::GetCustomColumns

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 32 · prototype

```
TArray<FAssetViewCustomColumn> SLevelSnapshotsEditorBrowser::GetCustomColumns() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885565)

<a id="sym-885588"></a>

## SLevelSnapshotsEditorBrowser::OnAssetDoubleClicked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 33 · prototype

```
void SLevelSnapshotsEditorBrowser::OnAssetDoubleClicked(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885572)

<a id="sym-885589"></a>

## SLevelSnapshotsEditorBrowser::OnShouldFilterAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 34 · prototype

```
bool SLevelSnapshotsEditorBrowser::OnShouldFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885573)

<a id="sym-885590"></a>

## SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 35 · prototype

```
TSharedPtr<SWidget> SLevelSnapshotsEditorBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0886.md#sym-885574)

<a id="sym-885591"></a>

## SLevelSnapshotsEditorBrowser::CreateCustomTooltip

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorBrowser.h, строка 36 · prototype

```
TSharedRef<SToolTip> SLevelSnapshotsEditorBrowser::CreateCustomTooltip(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0886.md#sym-885583)

<a id="sym-885592"></a>

## LevelSnapshotsEditor::FShowOnlyDataManagementsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 33 · function

```
void LevelSnapshotsEditor::FShowOnlyDataManagementsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 33–45

```
36 Объявляет — const FString DataCategory("Data");
37 Цикл — for (TFieldIterator<FProperty> PropertyIt(ULevelSnapshotsEditorSettings::StaticClass()); PropertyIt; ++PropertyIt)
39   Объявляет — const FString Category = PropertyIt->HasMetaData(TEXT("Category")) ? PropertyIt->GetMetaData(TEXT("Category")) : FString();
40   Если (!Category.Equals(DataCategory))
42     Вызывает DetailBuilder.HideCategory(*Category)
```

<a id="sym-885593"></a>

## SLevelSnapshotsEditorCreationForm::MakeAndShowCreationWindow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 50 · function

```
TSharedRef<SWindow> SLevelSnapshotsEditorCreationForm::MakeAndShowCreationWindow(const FCloseCreationFormDelegate & CallOnClose)
```

AST · строки 50–81

```
53 Объявляет — const FVector2D LastSize = ULevelSnapshotsEditorSettings::Get()->GetLastCreationWindowSize();
54 Объявляет — const FVector2D BaseWindowSize = FVector2D(LastSize.X, LastSize.Y);
56 Объявляет — const FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
57 Объявляет — const FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
58 Объявляет — const FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
60 Объявляет — const FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - BaseWindowSize) / 2.0f);
62 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("LevelSnapshots", "LevelSnapshots_CreationForm_Title", "Create Level Snapshot")) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PrimaryWorkArea) .ClientSize(BaseWindowSize) .AdjustInitialSizeAndPositionForDPIScale(false) .SupportsMinimize(false) .SupportsMaximize(false) .ScreenPosition(WindowPosition);
72 Объявляет — const TSharedRef<SLevelSnapshotsEditorCreationForm> CreationForm = SNew(SLevelSnapshotsEditorCreationForm, Window, CallOnClose);
73 Вызывает Window->SetContent ( CreationForm )
77 Вызывает Window->SetOnWindowClosed(FOnWindowClosed::CreateSP(CreationForm, &SLevelSnapshotsEditorCreationForm::OnWindowClosed))
79 Вызывает FSlateApplication::Get().AddWindow(Window)
80 Возвращает Window
```

<a id="sym-885594"></a>

## SLevelSnapshotsEditorCreationForm::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 83 · function

```
void SLevelSnapshotsEditorCreationForm::Construct(const FArguments & InArgs,TWeakPtr<SWindow> InWidgetWindow,const FCloseCreationFormDelegate & CallOnClose)
```

AST · строки 83–228

```
88 Записывает в WidgetWindow значение InWidgetWindow
89 Записывает в CallOnCloseDelegate значение CallOnClose
91 Объявляет — FSlateFontInfo NameTextFont = FAppStyle::Get().GetFontStyle("Regular");
92 Записывает в NameTextFont.Size значение 9
94 Объявляет — FSlateFontInfo OverrideNameTextFont = FAppStyle::Get().GetFontStyle("Bold");
95 Записывает в OverrideNameTextFont.Size значение 16
97 Объявляет — FSlateFontInfo DescriptionTextFont = FAppStyle::Get().GetFontStyle("Bold");
98 Записывает в DescriptionTextFont.Size значение 10
100 Операция — ChildSlot [ SNew(SBorder) .BorderImage(new FSlateColorBrush(FColor(10, 10, 10))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f, 2.f, 2.f, 0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(1.f, 1.f, 0.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(STextBlock) .Font(NameTextFont) .ColorAndOpacity(FColor(200, 200, 200)) .Text(NSLOCTEXT("LevelSnapshots", "CreationForm_SnapshotNameLabel", "Name")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 1.f, 8.f, 10.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Font(OverrideNameTextFont) .BackgroundColor(FLinearColor::Transparent) .ForegroundColor(FSlateColor::UseForeground()) .Justification(ETextJustify::Center) .SelectAllTextWhenFocused(true) .HintText(NSLOCTEXT("LevelSnapshots", "CreationForm_SnapshotNameOverrideHintText", "Override Snapshot Name...")) .Text(this, &SLevelSnapshotsEditorCreationForm::GetNameOverrideText) .OnTextCommitted(this, &SLevelSnapshotsEditorCreationForm::SetNameOverrideText) .ToolTipText( NSLOCTEXT("LevelSnapshots", "CreationForm_NameOverrideFieldTooltipText", "Override the name defined in Project Settings while using the Creation Form.")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .IsFocusable(false) .ToolTipText( NSLOCTEXT("LevelSnapshots", "CreationForm_ResetNameTooltipText", "Reset the overridden name to the one defined in Project Settings.")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(this, &SLevelSnapshotsEditorCreationForm::GetNameDiffersFromDefaultAsVisibility) .OnClicked(this, &SLevelSnapshotsEditorCreationForm::OnResetNameClicked) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ] ] ] ] +SVerticalBox::Slot() .Padding(2.f, 10.f, 2.f, 0.f) .VAlign(VAlign_Fill) [ SNew(SMultiLineEditableTextBox) .Font(DescriptionTextFont) .BackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f)) .ForegroundColor(FSlateColor::UseForeground()) .SelectAllTextWhenFocused(true) .HintText(NSLOCTEXT("LevelSnapshots", "CreationForm_DescriptionHintText", "Description")) .Text(DescriptionText) .OnTextCommitted(this, &SLevelSnapshotsEditorCreationForm::SetDescriptionText) .AllowMultiLine(true) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(2.f, 10.f, 2.f, 0.f) .AutoHeight() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Text(NSLOCTEXT("LevelSnapshots", "CreationForm_SaveDirLabel", "Save Directory")) ] +SVerticalBox::Slot() .Padding(2.f, 2.f, 2.f, 0.f) .AutoHeight() .VAlign(VAlign_Bottom) [ MakeDataManagementSettingsDetailsWidget() ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) .HAlign(HAlign_Fill) .Padding(2.f, 5.f) [ SNew(SHorizontalBox) // Create snapshot button +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .OnClicked(this, &SLevelSnapshotsEditorCreationForm::OnCreateButtonPressed) .Text(NSLOCTEXT("LevelSnapshots", "NotificationFormatText_CreationForm_CreateSnapshotButton", "Create Level Snapshot")) ] ] ] ]
```

<a id="sym-885595"></a>

## SLevelSnapshotsEditorCreationForm::MakeDataManagementSettingsDetailsWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 230 · function

```
TSharedRef<SWidget> SLevelSnapshotsEditorCreationForm::MakeDataManagementSettingsDetailsWidget() const
```

AST · строки 230–252

```
232 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
233 Объявляет — FDetailsViewArgs DetailsViewArgs;
234 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
235 Записывает в DetailsViewArgs.bLockable значение false
236 Записывает в DetailsViewArgs.bAllowSearch значение false
237 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
238 Записывает в DetailsViewArgs.bHideSelectionTip значение true
239 Записывает в DetailsViewArgs.bShowScrollBar значение false
241 Объявляет — TSharedRef<IDetailsView> Details = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
242 Объявляет — const TArray<UObject*> ProjectSettingsObjects = { ULevelSnapshotsEditorSettings::Get() };
244 Вызывает Details->RegisterInstancedCustomPropertyLayout( ULevelSnapshotsEditorSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([](){ return MakeShared<LevelSnapshotsEditor::FShowOnlyDataManagementsDetailsCustomization>(); }) )
248 Вызывает Details->SetObjects(ProjectSettingsObjects)
249 Вызывает Details->SetEnabled(true)
251 Возвращает Details
```

<a id="sym-885596"></a>

## SLevelSnapshotsEditorCreationForm::MakeDataManagementSettingsDetailsWidget::__anonb14ffdcd0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 246 · function

```
SLevelSnapshotsEditorCreationForm::MakeDataManagementSettingsDetailsWidget::__anonb14ffdcd0102()
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — []
246 Возвращает MakeShared<LevelSnapshotsEditor::FShowOnlyDataManagementsDetailsCustomization>()
```

<a id="sym-885597"></a>

## SLevelSnapshotsEditorCreationForm::GetNameOverrideText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 254 · function

```
FText SLevelSnapshotsEditorCreationForm::GetNameOverrideText() const
```

AST · строки 254–270

```
256 Объявляет — const ULevelSnapshotsEditorSettings* Settings = ULevelSnapshotsEditorSettings::Get();
257 Вызывает check(Settings)
259 Объявляет — const FString SnapshotName = NameOverride.Get(Settings->DefaultLevelSnapshotName);
260 Объявляет — UWorld* World = ULevelSnapshotsEditorData::GetEditorWorld();
261 Если (!ensure(World))
263   Возвращает FText::FromString(SnapshotName)
266 Возвращает ULevelSnapshotsEditorSettings::ParseLevelSnapshotsTokensInText( FText::FromString(SnapshotName), World->GetName() )
```

<a id="sym-885598"></a>

## SLevelSnapshotsEditorCreationForm::SetNameOverrideText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 272 · function

```
void SLevelSnapshotsEditorCreationForm::SetNameOverrideText(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 272–277

```
274 Объявляет — FString NameAsString = InNewText.ToString();
275 Вызывает ULevelSnapshotsEditorSettings::SanitizePathInline(NameAsString, true)
276 Записывает в NameOverride значение NameAsString
```

<a id="sym-885599"></a>

## SLevelSnapshotsEditorCreationForm::SetDescriptionText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 279 · function

```
void SLevelSnapshotsEditorCreationForm::SetDescriptionText(const FText & InNewText,ETextCommit::Type InCommitType)
```

Выполняет присваивание DescriptionText из InNewText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в DescriptionText значение InNewText
```

<a id="sym-885600"></a>

## SLevelSnapshotsEditorCreationForm::GetNameDiffersFromDefaultAsVisibility

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 284 · function

```
EVisibility SLevelSnapshotsEditorCreationForm::GetNameDiffersFromDefaultAsVisibility() const
```

AST · строки 284–287

```
286 Возвращает NameOverride.IsSet() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-885601"></a>

## SLevelSnapshotsEditorCreationForm::OnResetNameClicked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 289 · function

```
FReply SLevelSnapshotsEditorCreationForm::OnResetNameClicked()
```

AST · строки 289–293

```
291 Вызывает SetNameOverrideText(FText::FromString(ULevelSnapshotsEditorSettings::Get()->DefaultLevelSnapshotName), ETextCommit::OnEnter)
292 Возвращает FReply::Handled()
```

<a id="sym-885602"></a>

## SLevelSnapshotsEditorCreationForm::OnCreateButtonPressed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 295 · function

```
FReply SLevelSnapshotsEditorCreationForm::OnCreateButtonPressed()
```

AST · строки 295–303

```
297 Вызывает CallOnCloseDelegate.ExecuteIfBound(DescriptionText, GetNameOverrideText().ToString())
299 Вызывает check(WidgetWindow.IsValid())
300 Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
302 Возвращает FReply::Handled()
```

<a id="sym-885603"></a>

## SLevelSnapshotsEditorCreationForm::OnWindowClosed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.cpp, строка 305 · function

```
void SLevelSnapshotsEditorCreationForm::OnWindowClosed(const TSharedRef<SWindow> & ParentWindow) const
```

AST · строки 305–311

```
307 Объявляет — const FVector2D WindowSize = ParentWindow->GetClientSizeInScreen();
308 Объявляет — ULevelSnapshotsEditorSettings* Settings = ULevelSnapshotsEditorSettings::Get();
309 Вызывает Settings->SetLastCreationWindowSize(WindowSize)
310 Вызывает Settings->SaveConfig()
```

<a id="sym-885604"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 8 · prototype

```
DECLARE_DELEGATE_TwoParams(FCloseCreationFormDelegate,const FText &,const FString &)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (FCloseCreationFormDelegate,const FText &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-885605"></a>

## SLevelSnapshotsEditorCreationForm::MakeAndShowCreationWindow

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 18 · prototype

```
TSharedRef<SWindow> SLevelSnapshotsEditorCreationForm::MakeAndShowCreationWindow(const FCloseCreationFormDelegate & CallOnClose)
```

[Разбор связанной реализации](symbols-0886.md#sym-885593)

<a id="sym-885606"></a>

## SLevelSnapshotsEditorCreationForm::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 20 · function

```
SLevelSnapshotsEditorCreationForm::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorCreationForm)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-885607"></a>

## SLevelSnapshotsEditorCreationForm::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 22 · prototype

```
SLevelSnapshotsEditorCreationForm::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885608"></a>

## SLevelSnapshotsEditorCreationForm::GetNameOverrideText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 26 · prototype

```
FText SLevelSnapshotsEditorCreationForm::GetNameOverrideText() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885597)

<a id="sym-885609"></a>

## SLevelSnapshotsEditorCreationForm::SetNameOverrideText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 27 · prototype

```
void SLevelSnapshotsEditorCreationForm::SetNameOverrideText(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0886.md#sym-885598)

<a id="sym-885610"></a>

## SLevelSnapshotsEditorCreationForm::SetDescriptionText

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 28 · prototype

```
void SLevelSnapshotsEditorCreationForm::SetDescriptionText(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0886.md#sym-885599)

<a id="sym-885611"></a>

## SLevelSnapshotsEditorCreationForm::GetNameDiffersFromDefaultAsVisibility

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 30 · prototype

```
EVisibility SLevelSnapshotsEditorCreationForm::GetNameDiffersFromDefaultAsVisibility() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885600)

<a id="sym-885612"></a>

## SLevelSnapshotsEditorCreationForm::OnResetNameClicked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 32 · prototype

```
FReply SLevelSnapshotsEditorCreationForm::OnResetNameClicked()
```

[Разбор связанной реализации](symbols-0886.md#sym-885601)

<a id="sym-885613"></a>

## SLevelSnapshotsEditorCreationForm::OnCreateButtonPressed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 33 · prototype

```
FReply SLevelSnapshotsEditorCreationForm::OnCreateButtonPressed()
```

[Разбор связанной реализации](symbols-0886.md#sym-885602)

<a id="sym-885614"></a>

## SLevelSnapshotsEditorCreationForm::MakeDataManagementSettingsDetailsWidget

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 43 · prototype

```
TSharedRef<SWidget> SLevelSnapshotsEditorCreationForm::MakeDataManagementSettingsDetailsWidget() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885595)

<a id="sym-885615"></a>

## SLevelSnapshotsEditorCreationForm::OnWindowClosed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorCreationForm.h, строка 44 · prototype

```
void SLevelSnapshotsEditorCreationForm::OnWindowClosed(const TSharedRef<SWindow> & ParentWindow) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885603)

<a id="sym-885616"></a>

## SClickableText::SetOnClicked

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 25 · function

```
void SClickableText::SetOnClicked(const FOnClicked & Callback)
```

Выполняет присваивание OnClicked из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в OnClicked значение Callback
```

<a id="sym-885617"></a>

## SClickableText::OnMouseButtonUp

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 30 · function

```
FReply SClickableText::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 30–38

```
32 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
34   Возвращает OnClicked.Execute()
37 Возвращает FReply::Unhandled()
```

<a id="sym-885618"></a>

## SLevelSnapshotsEditorFilter::~SLevelSnapshotsEditorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 44 · function

```
SLevelSnapshotsEditorFilter::~SLevelSnapshotsEditorFilter()
```

AST · строки 44–55

```
46 Если (ensure(EditorData.IsValid()))
48   Вызывает EditorData->OnEditedFilterChanged.Remove(ActiveFilterChangedDelegateHandle)
51 Если (SnapshotFilter.IsValid())
53   Вызывает SnapshotFilter->OnFilterDestroyed.Remove(OnFilterDestroyedDelegateHandle)
```

<a id="sym-885619"></a>

## SLevelSnapshotsEditorFilter::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 57 · function

```
void SLevelSnapshotsEditorFilter::Construct(const FArguments & InArgs,const TWeakObjectPtr<UNegatableFilter> & InFilter,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 57–136

```
59 Если (!ensure(InFilter.IsValid() && InArgs._OnClickRemoveFilter.IsBound() && InArgs._IsParentFilterIgnored.IsBound()))
61   Завершает вызов без значения
64 Записывает в SnapshotFilter значение InFilter
65 Записывает в EditorData значение InEditorData
66 Записывает в OnClickRemoveFilter значение InArgs._OnClickRemoveFilter
67 Записывает в IsParentFilterIgnored значение InArgs._IsParentFilterIgnored
69 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::Visible) +SOverlay::Slot() [ SNew(SBorder) .Padding(0) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 1)) .BorderImage(FAppStyle::GetBrush("ContentBrowser.FilterBackground")) .ColorAndOpacity_Lambda([this](){ return SnapshotFilter.IsValid() && SnapshotFilter->IsIgnored() ? FLinearColor(0.175f, 0.175f, 0.175f, 1.f) : FLinearColor(1,1,1,1); }) [ SAssignNew(ToggleButtonPtr, SLevelSnapshotsFilterCheckBox) .ToolTipText(this, &SLevelSnapshotsEditorFilter::GetFilterTooltip) .OnFilterClickedOnce(this, &SLevelSnapshotsEditorFilter::OnNegateFilter) .ForegroundColor(this, &SLevelSnapshotsEditorFilter::GetFilterColor) .Padding(FMargin(5.f, 1.f)) [ SAssignNew(FilterNamePtr, SClickableText) .MinDesiredWidth(65.f) // SHoverableFilterActions (see below) makes clicking filters with short names difficult .ColorAndOpacity(FLinearColor::White) .Font(FAppStyle::GetFontStyle("ContentBrowser.FilterNameFont")) .ShadowOffset(FVector2D(1.f, 1.f)) .Text_Lambda([InFilter]() { if (InFilter.IsValid()) { return InFilter->GetDisplayName(); } return FText(); }) ] ] ] // Ignore check box + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHoverableFilterActions, SharedThis(this)) .Visibility(EVisibility::SelfHitTestInvisible) .IsFilterIgnored_Lambda([this](){ return SnapshotFilter.IsValid() ? SnapshotFilter->IsIgnored() : true; }) .OnChangeFilterIgnored_Lambda([this](bool bNewValue) { if (SnapshotFilter.IsValid()) { SnapshotFilter->SetIsIgnored(bNewValue); } }) .OnPressDelete_Lambda([this](){ OnRemoveFilter(); }) .BackgroundHoverColor(FSlateColor(FLinearColor(0.f, 0.f, 0.f, 0.4f))) ] ]
126 Вызывает FilterNamePtr->SetOnClicked(FOnClicked::CreateRaw(this, &SLevelSnapshotsEditorFilter::OnSelectFilterForEdit))
128 Записывает в ActiveFilterChangedDelegateHandle значение InEditorData->OnEditedFilterChanged.AddSP(this, &SLevelSnapshotsEditorFilter::OnActiveFilterChanged)
129 Записывает в OnFilterDestroyedDelegateHandle значение InFilter->OnFilterDestroyed.AddLambda([this](UNegatableFilter* Filter) { if (EditorData.IsValid() && EditorData->IsEditingFilter(Filter)) { return EditorData->SetEditedFilter({}); } })
```

<a id="sym-885620"></a>

## SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 80 · function

```
SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0102()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает SnapshotFilter.IsValid() && SnapshotFilter->IsIgnored() ? FLinearColor(0.175f, 0.175f, 0.175f, 1.f) : FLinearColor(1,1,1,1)
```

<a id="sym-885621"></a>

## SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 94 · function

```
SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0202()
```

Лямбда AST · строки 94–100

```
93 Захват лямбды — [InFilter]
95 Если (InFilter.IsValid())
97   Возвращает InFilter->GetDisplayName()
99 Возвращает FText()
```

<a id="sym-885622"></a>

## SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 112 · function

```
SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0302()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Возвращает SnapshotFilter.IsValid() ? SnapshotFilter->IsIgnored() : true
```

<a id="sym-885623"></a>

## SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 114 · function

```
SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0402(bool bNewValue)
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — [this]
115 Если (SnapshotFilter.IsValid())
117   Вызывает SnapshotFilter->SetIsIgnored(bNewValue)
```

<a id="sym-885624"></a>

## SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 120 · function

```
SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0502()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Вызывает OnRemoveFilter()
```

<a id="sym-885625"></a>

## SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 130 · function

```
SLevelSnapshotsEditorFilter::Construct::__anonb2b3fbea0602(UNegatableFilter* Filter)
```

Лямбда AST · строки 130–135

```
129 Захват лямбды — [this]
131 Если (EditorData.IsValid() && EditorData->IsEditingFilter(Filter))
133   Возвращает EditorData->SetEditedFilter({})
```

<a id="sym-885626"></a>

## SLevelSnapshotsEditorFilter::GetSnapshotFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 138 · function

```
const TWeakObjectPtr<UNegatableFilter> & SLevelSnapshotsEditorFilter::GetSnapshotFilter() const
```

Границы Ctags · строки 138–141

```
140 Возвращает SnapshotFilter
```

<a id="sym-885627"></a>

## SLevelSnapshotsEditorFilter::OnPaint

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 143 · function

```
int32 SLevelSnapshotsEditorFilter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 143–164

```
147 Вызывает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
149 Если (bShouldHighlightFilter)
151   Объявляет — const FVector2D ShadowSize(14, 14);
152   Объявляет — const FSlateBrush* ShadowBrush = FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.FilterSelected");
155   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToInflatedPaintGeometry(ShadowSize), ShadowBrush )
163 Возвращает LayerId
```

<a id="sym-885628"></a>

## SLevelSnapshotsEditorFilter::GetFilterTooltip

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 166 · function

```
FText SLevelSnapshotsEditorFilter::GetFilterTooltip() const
```

AST · строки 166–179

```
168 Если (SnapshotFilter.IsValid())
170   Выбор ветви — switch (SnapshotFilter->GetFilterBehavior())
172     Ветка EFilterBehavior::DoNotNegate
173       Возвращает LOCTEXT("DoNotNegate", "Filter result is neither negated nor ignored. Click to toggle.")
174     Ветка EFilterBehavior::Negate
175       Возвращает LOCTEXT("Negate", "Filter result is negated. Click to toggle.")
178 Возвращает FText()
```

<a id="sym-885629"></a>

## SLevelSnapshotsEditorFilter::GetFilterColor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 181 · function

```
FSlateColor SLevelSnapshotsEditorFilter::GetFilterColor() const
```

AST · строки 181–202

```
183 Если (!SnapshotFilter.IsValid())
185   Возвращает FLinearColor::Black
188 Объявляет — FLinearColor FinalColor;
189 Выбор ветви — switch (SnapshotFilter->GetFilterBehavior())
191   Ветка EFilterBehavior::DoNotNegate
192     Записывает в FinalColor значение FLinearColor::Green
193     Выходит из ближайшего цикла или switch — break;
194   Ветка EFilterBehavior::Negate
195     Записывает в FinalColor значение FLinearColor::Red
196     Выходит из ближайшего цикла или switch — break;
197   Ветка default
198     Записывает в FinalColor значение FLinearColor::Black
201 Возвращает SnapshotFilter->IsIgnored() || IsParentFilterIgnored.Execute() ? FinalColor * FLinearColor(0.15f, 0.15f, 0.15f, 1) : FinalColor
```

<a id="sym-885630"></a>

## SLevelSnapshotsEditorFilter::OnSelectFilterForEdit

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 204 · function

```
FReply SLevelSnapshotsEditorFilter::OnSelectFilterForEdit()
```

AST · строки 204–223

```
206 Если (!ensure(EditorData.IsValid()))
208   Возвращает FReply::Handled()
211 Если (EditorData->IsEditingFilter(SnapshotFilter.Get()))
213   Записывает в bShouldHighlightFilter значение false
214   Вызывает EditorData->SetEditedFilter(nullptr)
216 Иначе
218   Записывает в bShouldHighlightFilter значение true
219   Вызывает EditorData->SetEditedFilter(SnapshotFilter.Get())
222 Возвращает FReply::Handled()
```

<a id="sym-885631"></a>

## SLevelSnapshotsEditorFilter::OnNegateFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 225 · function

```
FReply SLevelSnapshotsEditorFilter::OnNegateFilter()
```

AST · строки 225–235

```
227 Если (ensure(SnapshotFilter.IsValid()))
229   Вызывает SnapshotFilter->SetFilterBehaviour( SnapshotFilter->GetFilterBehavior() == EFilterBehavior::DoNotNegate ? EFilterBehavior::Negate : EFilterBehavior::DoNotNegate )
234 Возвращает FReply::Handled()
```

<a id="sym-885632"></a>

## SLevelSnapshotsEditorFilter::OnRemoveFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 237 · function

```
FReply SLevelSnapshotsEditorFilter::OnRemoveFilter()
```

AST · строки 237–242

```
239 Вызывает OnClickRemoveFilter.Execute(SharedThis(this))
241 Возвращает FReply::Handled()
```

<a id="sym-885633"></a>

## SLevelSnapshotsEditorFilter::OnActiveFilterChanged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.cpp, строка 244 · function

```
void SLevelSnapshotsEditorFilter::OnActiveFilterChanged(UNegatableFilter * NewFilter)
```

AST · строки 244–251

```
246 Если (SnapshotFilter.IsValid())
248   Записывает в bShouldHighlightFilter значение NewFilter && NewFilter == SnapshotFilter.Get()
```

<a id="sym-885634"></a>

## SLevelSnapshotsEditorFilter::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 26 · prototype

```
SLevelSnapshotsEditorFilter::DECLARE_DELEGATE_OneParam(FOnClickRemoveFilter,TSharedRef<SLevelSnapshotsEditorFilter>)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClickRemoveFilter,TSharedRef<SLevelSnapshotsEditorFilter>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885635"></a>

## SLevelSnapshotsEditorFilter::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 27 · prototype

```
SLevelSnapshotsEditorFilter::DECLARE_DELEGATE_RetVal(bool,FIsParentFilterIgnored)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsParentFilterIgnored). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-885636"></a>

## SLevelSnapshotsEditorFilter::~SLevelSnapshotsEditorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 29 · prototype

```
SLevelSnapshotsEditorFilter::~SLevelSnapshotsEditorFilter()
```

[Разбор связанной реализации](symbols-0886.md#sym-885618)

<a id="sym-885637"></a>

## SLevelSnapshotsEditorFilter::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 30 · function

```
SLevelSnapshotsEditorFilter::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorFilter)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-885638"></a>

## SLevelSnapshotsEditorFilter::SLATE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 32 · prototype

```
SLevelSnapshotsEditorFilter::SLATE_EVENT(FOnClickRemoveFilter,OnClickRemoveFilter)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-885639"></a>

## SLevelSnapshotsEditorFilter::GetSnapshotFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 38 · prototype

```
const TWeakObjectPtr<UNegatableFilter> & SLevelSnapshotsEditorFilter::GetSnapshotFilter() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885626)

<a id="sym-885640"></a>

## SLevelSnapshotsEditorFilter::OnPaint

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 41 · prototype

```
int32 SLevelSnapshotsEditorFilter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885627)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-885641"></a>

## SLevelSnapshotsEditorFilter::GetFilterTooltip

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 47 · prototype

```
FText SLevelSnapshotsEditorFilter::GetFilterTooltip() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885628)

<a id="sym-885642"></a>

## SLevelSnapshotsEditorFilter::GetFilterColor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 48 · prototype

```
FSlateColor SLevelSnapshotsEditorFilter::GetFilterColor() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885629)

<a id="sym-885643"></a>

## SLevelSnapshotsEditorFilter::OnSelectFilterForEdit

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 50 · prototype

```
FReply SLevelSnapshotsEditorFilter::OnSelectFilterForEdit()
```

[Разбор связанной реализации](symbols-0886.md#sym-885630)

<a id="sym-885644"></a>

## SLevelSnapshotsEditorFilter::OnNegateFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 51 · prototype

```
FReply SLevelSnapshotsEditorFilter::OnNegateFilter()
```

[Разбор связанной реализации](symbols-0886.md#sym-885631)

<a id="sym-885645"></a>

## SLevelSnapshotsEditorFilter::OnRemoveFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 52 · prototype

```
FReply SLevelSnapshotsEditorFilter::OnRemoveFilter()
```

[Разбор связанной реализации](symbols-0886.md#sym-885632)

<a id="sym-885646"></a>

## SLevelSnapshotsEditorFilter::OnActiveFilterChanged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilter.h, строка 54 · prototype

```
void SLevelSnapshotsEditorFilter::OnActiveFilterChanged(UNegatableFilter * NewFilter)
```

[Разбор связанной реализации](symbols-0886.md#sym-885633)

<a id="sym-885647"></a>

## SLevelSnapshotsEditorFilterList::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.cpp, строка 16 · function

```
void SLevelSnapshotsEditorFilterList::Construct(const FArguments & InArgs,UConjunctionFilter * InManagedAndCondition,ULevelSnapshotsEditorData * InEditorData)
```

AST · строки 16–30

```
18 Записывает в EditorData значение InEditorData
19 Записывает в ManagedAndCondition значение InManagedAndCondition
21 Операция — ChildSlot [ SAssignNew(FilterBox, SWrapBox) .UseAllottedSize(true) ]
27 Вызывает SAssignNew(AddFilterWidget, SCreateNewFilterWidget, InEditorData->GetFavoriteFilters(), InManagedAndCondition)
29 Вызывает Rebuild()
```

<a id="sym-885648"></a>

## SLevelSnapshotsEditorFilterList::Rebuild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.cpp, строка 32 · function

```
void SLevelSnapshotsEditorFilterList::Rebuild()
```

AST · строки 32–45

```
34 Вызывает FilterBox->ClearChildren()
36 Если (!AddTutorialTextAndCreateFilterWidgetIfEmpty())
38   Объявляет — bool bSkipAnd = true;
39   Перебор — for (UNegatableFilter* Filter : ManagedAndCondition->GetChildren())
41     Вызывает AddChild(Filter, bSkipAnd)
42     Записывает в bSkipAnd значение false
```

<a id="sym-885649"></a>

## SLevelSnapshotsEditorFilterList::OnClickRemoveFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.cpp, строка 47 · function

```
void SLevelSnapshotsEditorFilterList::OnClickRemoveFilter(TSharedRef<SLevelSnapshotsEditorFilter> RemovedFilterWidget) const
```

AST · строки 47–50

```
49 Вызывает ManagedAndCondition->RemoveChild(RemovedFilterWidget->GetSnapshotFilter().Get())
```

<a id="sym-885650"></a>

## SLevelSnapshotsEditorFilterList::AddTutorialTextAndCreateFilterWidgetIfEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.cpp, строка 52 · function

```
bool SLevelSnapshotsEditorFilterList::AddTutorialTextAndCreateFilterWidgetIfEmpty() const
```

AST · строки 52–85

```
54 Если (!ManagedAndCondition.IsValid())
56   Возвращает false
59 Объявляет — const bool bHasNoFilters = ManagedAndCondition->GetChildren().Num() == 0;
60 Если (bHasNoFilters)
62   Операция — FilterBox->AddSlot() .Padding(3, 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FilterListDragTutorial", "Drag a favorite filter here")) .Justification(ETextJustify::Center) ] ]
77   Операция — FilterBox->AddSlot() .Padding(3,5) [ AddFilterWidget.ToSharedRef() ]
84 Возвращает bHasNoFilters
```

<a id="sym-885651"></a>

## SLevelSnapshotsEditorFilterList::AddChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.cpp, строка 87 · function

```
void SLevelSnapshotsEditorFilterList::AddChild(UNegatableFilter * AddedFilter,bool bSkipAnd) const
```

AST · строки 87–128

```
89 Если (!ManagedAndCondition.IsValid())
91   Завершает вызов без значения
94 Объявляет — const bool bWasEmptyBefore = ManagedAndCondition->GetChildren().Num() == 1;
95 Если (bWasEmptyBefore)
97   Вызывает FilterBox->ClearChildren()
99 Иначе
99   Если (!bSkipAnd)
101     Операция — FilterBox->AddSlot() .Padding(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle( FLevelSnapshotsEditorStyle::Get(), "LevelSnapshotsEditor.FilterRow.And") .Text(LOCTEXT("FilterRow.And", "&")) .WrapTextAt(128.0f) ]
112 Объявляет — const TSharedRef<SCreateNewFilterWidget> AddFilterWidgetAsRef = AddFilterWidget.ToSharedRef();
113 Вызывает FilterBox->RemoveSlot(AddFilterWidgetAsRef)
114 Операция — FilterBox->AddSlot() .Padding(3, 1) [ SNew(SLevelSnapshotsEditorFilter, AddedFilter, EditorData.Get()) .OnClickRemoveFilter(SLevelSnapshotsEditorFilter::FOnClickRemoveFilter::CreateSP(this, &SLevelSnapshotsEditorFilterList::OnClickRemoveFilter)) .IsParentFilterIgnored_Lambda([this]() { return ManagedAndCondition->IsIgnored(); }) ]
123 Операция — FilterBox->AddSlot() .Padding(3,3) [ AddFilterWidgetAsRef ]
```

<a id="sym-885652"></a>

## SLevelSnapshotsEditorFilterList::AddChild::__anon27bb09260102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.cpp, строка 119 · function

```
SLevelSnapshotsEditorFilterList::AddChild::__anon27bb09260102()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Возвращает ManagedAndCondition->IsIgnored()
```

<a id="sym-885653"></a>

## SLevelSnapshotsEditorFilterList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.h, строка 24 · function

```
SLevelSnapshotsEditorFilterList::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorFilterList)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-885654"></a>

## SLevelSnapshotsEditorFilterList::SLATE_END_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.h, строка 26 · prototype

```
SLevelSnapshotsEditorFilterList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-885655"></a>

## SLevelSnapshotsEditorFilterList::Rebuild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.h, строка 32 · prototype

```
void SLevelSnapshotsEditorFilterList::Rebuild()
```

[Разбор связанной реализации](symbols-0886.md#sym-885648)

<a id="sym-885656"></a>

## SLevelSnapshotsEditorFilterList::OnClickRemoveFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.h, строка 34 · prototype

```
void SLevelSnapshotsEditorFilterList::OnClickRemoveFilter(TSharedRef<SLevelSnapshotsEditorFilter> RemovedFilterWidget) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885649)

<a id="sym-885657"></a>

## SLevelSnapshotsEditorFilterList::AddTutorialTextAndCreateFilterWidgetIfEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.h, строка 35 · prototype

```
bool SLevelSnapshotsEditorFilterList::AddTutorialTextAndCreateFilterWidgetIfEmpty() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885650)

<a id="sym-885658"></a>

## SLevelSnapshotsEditorFilterList::AddChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterList.h, строка 36 · prototype

```
void SLevelSnapshotsEditorFilterList::AddChild(UNegatableFilter * AddedFilter,bool bSkipAnd=false) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885651)

<a id="sym-885659"></a>

## SLevelSnapshotsEditorFilterRow::Construct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 18 · function

```
void SLevelSnapshotsEditorFilterRow::Construct(const FArguments & InArgs,ULevelSnapshotsEditorData * InEditorData,UConjunctionFilter * InManagedFilter,const bool bShouldShowOrInFront)
```

AST · строки 18–101

```
25 Записывает в OnClickRemoveRow значение InArgs._OnClickRemoveRow
26 Записывает в ManagedFilterWeakPtr значение InManagedFilter
28 Объявляет — TSharedRef<SWidget> FrontOfRow = [bShouldShowOrInFront]() { if (bShouldShowOrInFront) { return SNew(SBox) .WidthOverride(30.f) [ SNew(STextBlock) .TextStyle( FLevelSnapshotsEditorStyle::Get(), "LevelSnapshotsEditor.FilterRow.Or") .Text(LOCTEXT("FilterRow.Or", "OR")) .WrapTextAt(128.0f) ]; } return SNew(SBox) .WidthOverride(30.f); }();
47 Операция — ChildSlot [ SNew(SHorizontalBox) // OR in front of row + SHorizontalBox::Slot() .Padding(7.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ FrontOfRow ] // Row + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.f) [ SNew(SBorder) .Padding(FMargin(5.0f, 5.f)) .BorderImage(FLevelSnapshotsEditorStyle::GetBrush("LevelSnapshotsEditor.GroupBorder")) .BorderBackgroundColor_Lambda([this](){ return ManagedFilterWeakPtr.IsValid() && ManagedFilterWeakPtr->IsIgnored() ? FSlateColor(FLinearColor(0.4f, 0.4f, 0.4f, 1.f)) : FSlateColor(FLinearColor(1,1,1,1)); }) .ColorAndOpacity_Lambda([this](){ return ManagedFilterWeakPtr.IsValid() && ManagedFilterWeakPtr->IsIgnored() ? FLinearColor(0.4f, 0.4f, 0.4f, 1.f) : FLinearColor(1,1,1,1); }) [ SNew(SHorizontalBox) // Filters + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(5.f, 5.f) .FillWidth(1.f) [ SAssignNew(FilterList, SLevelSnapshotsEditorFilterList, InManagedFilter, InEditorData) ] + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ SNew(SHoverableFilterActions, SharedThis(this)) .IsFilterIgnored_Lambda([this](){ return ManagedFilterWeakPtr.IsValid() ? ManagedFilterWeakPtr->IsIgnored() : true; }) .OnChangeFilterIgnored_Lambda([this](bool bNewValue) { if (ManagedFilterWeakPtr.IsValid()) { ManagedFilterWeakPtr->SetIsIgnored(bNewValue); } }) .OnPressDelete_Lambda([this](){ OnClickRemoveRow.ExecuteIfBound(SharedThis(this)); }) ] ] ] ]
```

<a id="sym-885660"></a>

## SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 29 · function

```
SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20102()
```

Лямбда AST · строки 29–45

```
28 Захват лямбды — [bShouldShowOrInFront]
30 Если (bShouldShowOrInFront)
32   Возвращает SNew(SBox) .WidthOverride(30.f) [ SNew(STextBlock) .TextStyle( FLevelSnapshotsEditorStyle::Get(), "LevelSnapshotsEditor.FilterRow.Or") .Text(LOCTEXT("FilterRow.Or", "OR")) .WrapTextAt(128.0f) ]
42 Возвращает SNew(SBox) .WidthOverride(30.f)
```

<a id="sym-885661"></a>

## SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 69 · function

```
SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20202()
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [this]
69 Возвращает ManagedFilterWeakPtr.IsValid() && ManagedFilterWeakPtr->IsIgnored() ? FSlateColor(FLinearColor(0.4f, 0.4f, 0.4f, 1.f)) : FSlateColor(FLinearColor(1,1,1,1))
```

<a id="sym-885662"></a>

## SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 70 · function

```
SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20302()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this]
70 Возвращает ManagedFilterWeakPtr.IsValid() && ManagedFilterWeakPtr->IsIgnored() ? FLinearColor(0.4f, 0.4f, 0.4f, 1.f) : FLinearColor(1,1,1,1)
```

<a id="sym-885663"></a>

## SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 88 · function

```
SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20402()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает ManagedFilterWeakPtr.IsValid() ? ManagedFilterWeakPtr->IsIgnored() : true
```

<a id="sym-885664"></a>

## SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 90 · function

```
SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20502(bool bNewValue)
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — [this]
91 Если (ManagedFilterWeakPtr.IsValid())
93   Вызывает ManagedFilterWeakPtr->SetIsIgnored(bNewValue)
```

<a id="sym-885665"></a>

## SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 96 · function

```
SLevelSnapshotsEditorFilterRow::Construct::__anon13810ce20602()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Вызывает OnClickRemoveRow.ExecuteIfBound(SharedThis(this))
```

<a id="sym-885666"></a>

## SLevelSnapshotsEditorFilterRow::GetManagedFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 103 · function

```
const TWeakObjectPtr<UConjunctionFilter> & SLevelSnapshotsEditorFilterRow::GetManagedFilter()
```

Границы Ctags · строки 103–106

```
105 Возвращает ManagedFilterWeakPtr
```

<a id="sym-885667"></a>

## SLevelSnapshotsEditorFilterRow::OnDragEnter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 108 · function

```
void SLevelSnapshotsEditorFilterRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 108–114

```
110 Если (TSharedPtr<FFavoriteFilterDragDrop> DragDrop = DragDropEvent.GetOperationAs<FFavoriteFilterDragDrop>())
112   Вызывает DragDrop->OnEnterRow(SharedThis(this))
```

<a id="sym-885668"></a>

## SLevelSnapshotsEditorFilterRow::OnDragLeave

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 116 · function

```
void SLevelSnapshotsEditorFilterRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 116–122

```
118 Если (TSharedPtr<FFavoriteFilterDragDrop> DragDrop = DragDropEvent.GetOperationAs<FFavoriteFilterDragDrop>())
120   Вызывает DragDrop->OnLeaveRow(SharedThis(this))
```

<a id="sym-885669"></a>

## SLevelSnapshotsEditorFilterRow::OnDrop

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.cpp, строка 124 · function

```
FReply SLevelSnapshotsEditorFilterRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 124–132

```
126 Если (TSharedPtr<FFavoriteFilterDragDrop> DragDrop = DragDropEvent.GetOperationAs<FFavoriteFilterDragDrop>())
128   Объявляет — const bool bDropResult = DragDrop->OnDropOnRow(SharedThis(this));
129   Возвращает bDropResult ? FReply::Handled().EndDragDrop() : FReply::Unhandled()
131 Возвращает FReply::Unhandled()
```

<a id="sym-885670"></a>

## SLevelSnapshotsEditorFilterRow::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 19 · prototype

```
SLevelSnapshotsEditorFilterRow::DECLARE_DELEGATE_OneParam(FOnClickRemoveRow,TSharedRef<SLevelSnapshotsEditorFilterRow>)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClickRemoveRow,TSharedRef<SLevelSnapshotsEditorFilterRow>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885671"></a>

## SLevelSnapshotsEditorFilterRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 21 · function

```
SLevelSnapshotsEditorFilterRow::SLATE_BEGIN_ARGS(SLevelSnapshotsEditorFilterRow)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-885672"></a>

## SLevelSnapshotsEditorFilterRow::SLATE_EVENT

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 23 · prototype

```
SLevelSnapshotsEditorFilterRow::SLATE_EVENT(FOnClickRemoveRow,OnClickRemoveRow)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-885673"></a>

## SLevelSnapshotsEditorFilterRow::GetManagedFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 33 · prototype

```
const TWeakObjectPtr<UConjunctionFilter> & SLevelSnapshotsEditorFilterRow::GetManagedFilter()
```

[Разбор связанной реализации](symbols-0886.md#sym-885666)

<a id="sym-885674"></a>

## SLevelSnapshotsEditorFilterRow::OnDragEnter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 36 · prototype

```
void SLevelSnapshotsEditorFilterRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885667)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-885675"></a>

## SLevelSnapshotsEditorFilterRow::OnDragLeave

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 37 · prototype

```
void SLevelSnapshotsEditorFilterRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885668)

<a id="sym-885676"></a>

## SLevelSnapshotsEditorFilterRow::OnDrop

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Private/Widgets/SLevelSnapshotsEditorFilterRow.h, строка 38 · prototype

```
FReply SLevelSnapshotsEditorFilterRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885669)

<a id="sym-885677"></a>

## ULevelSnapshotsEditorFunctionLibrary::TakeLevelSnapshotAndSaveToDisk

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Public/LevelSnapshotsEditorFunctionLibrary.h, строка 26 · prototype

```
ULevelSnapshot * ULevelSnapshotsEditorFunctionLibrary::TakeLevelSnapshotAndSaveToDisk(const UObject * WorldContextObject,const FString & FileName,const FString & FolderPath,const FString & Description,const bool bShouldCreateUniqueFileName=true)
```

[Разбор связанной реализации](symbols-0885.md#sym-884962)

Комментарий исходника

```
@brief Creates a new Level Snapshot asset in the content browser and then captures the target world
@param WorldContextObject Context object to determine which world to take the snapshot in
@param FileName The desired asset file name
@param FolderPath The desired asset location
@param bShouldCreateUniqueFileName If true, the asset name will have a number incrementally added to the file name if an asset with a similar name already exists. If false, the existing asset will be overwritten.
```

<a id="sym-885678"></a>

## ULevelSnapshotsEditorFunctionLibrary::TakeAndSaveLevelSnapshotEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Public/LevelSnapshotsEditorFunctionLibrary.h, строка 33 · prototype

```
void ULevelSnapshotsEditorFunctionLibrary::TakeAndSaveLevelSnapshotEditorWorld(const FString & FileName,const FString & FolderPath,const FString & Description)
```

[Разбор связанной реализации](symbols-0885.md#sym-884963)

Комментарий исходника

```
Uses TakeLevelSnapshotAndSaveToDisk() and assumes Editor World
```

<a id="sym-885679"></a>

## ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/Public/LevelSnapshotsEditorFunctionLibrary.h, строка 37 · prototype

```
void ULevelSnapshotsEditorFunctionLibrary::GenerateThumbnailForSnapshotAsset(ULevelSnapshot * SnapshotPackage)
```

[Разбор связанной реализации](symbols-0885.md#sym-884964)

Комментарий исходника

```
If the snapshot is saved in the registry, takes a screenshot of the editor scene and sets it as thumnail for the snapshot.
```

<a id="sym-885680"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::This

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 31 · function

```
TDerived * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::This()
```

AST · строки 31–31

```
31 Возвращает static_cast<TDerived*>(this)
```

<a id="sym-885681"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::This

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 32 · function

```
const TDerived * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::This() const
```

AST · строки 32–32

```
32 Возвращает static_cast<const TDerived*>(this)
```

<a id="sym-885682"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 34 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindSubobject(UObject * Owner,const ISnapshotSubobjectMetaData & ObjectData)
```

AST · строки 34–44

```
36 Объявляет — FString ViewportKey;
37 Вызывает ObjectData.ReadObjectAnnotation(FObjectAnnotator::CreateLambda([&ViewportKey](FArchive& Reader) { Reader << ViewportKey; }))
42 Объявляет — FScriptMapHelper ViewportsMap = GetSubobjectMap(Owner);
43 Возвращает GetValue(ViewportsMap, ViewportKey)
```

<a id="sym-885683"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindSubobject::__anon5722bf880102

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 38 · function

```
UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindSubobject::__anon5722bf880102(FArchive& Reader)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&ViewportKey]
39 Операция — Reader << ViewportKey
```

<a id="sym-885684"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetSubobjectMap

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 46 · function

```
FScriptMapHelper UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetSubobjectMap(UObject * Owner) const
```

AST · строки 46–50

```
48 Объявляет — const FMapProperty* MapProp = This()->GetMapProperty();
49 Возвращает FScriptMapHelper(MapProp, MapProp->ContainerPtrToValuePtr<void>(Owner))
```

<a id="sym-885685"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetKey

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 52 · function

```
const FString & UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetKey(FScriptMapHelper & Map,int32 Index) const
```

Границы Ctags · строки 52–59

```
54 Объявляет — const FStrProperty* KeyProp = CastField<FStrProperty>(This()->GetMapProperty()->KeyProp);
55 Вызывает check(KeyProp)
57 Объявляет — const void* KeyValuePtr = Map.GetKeyPtr(Index);
58 Возвращает KeyProp->GetPropertyValue_InContainer(KeyValuePtr)
```

<a id="sym-885686"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetValue

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 61 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetValue(FScriptMapHelper & Map,int32 Index) const
```

AST · строки 61–68

```
63 Объявляет — const FObjectProperty* ValueProp = CastField<FObjectProperty>(This()->GetMapProperty()->ValueProp);
64 Вызывает check(ValueProp)
66 Объявляет — const void* ValueValuePtr = Map.GetValuePtr(Index);
67 Возвращает ValueProp->GetObjectPropertyValue(ValueValuePtr)
```

<a id="sym-885687"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetValue

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 70 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::GetValue(FScriptMapHelper & Map,const FString & Key) const
```

AST · строки 70–77

```
72 Объявляет — const FObjectProperty* ValueProp = CastField<FObjectProperty>(This()->GetMapProperty()->ValueProp);
73 Вызывает check(ValueProp)
75 Объявляет — void* ValuePtr = Map.FindValueFromHash(&Key);
76 Возвращает ValuePtr ? ValueProp->GetObjectPropertyValue(ValuePtr) : nullptr
```

<a id="sym-885688"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 82 · function

```
void UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 82–107

```
84 Объявляет — FScriptMapHelper ViewportsMap = GetSubobjectMap(EditorObject);
85 Цикл — for (int32 i = 0; i < ViewportsMap.Num(); ++i)
87   Объявляет — const FString& Key = GetKey(ViewportsMap, i);
88   Объявляет — UObject* Value = GetValue(ViewportsMap, i);
89   Если (ensure(IsValid(Value)))
91     Объявляет — const int32 ViewportIndex = DataStorage.AddSubobjectSnapshot(Value);
92     Объявляет — TSharedPtr<ISnapshotSubobjectMetaData> MetaData = DataStorage.GetSubobjectMetaData(ViewportIndex);
93     Если (ensureMsgf(MetaData, TEXT("AddSubobjectSnapshot failed unexpectingly")))
95       Вызывает MetaData->WriteObjectAnnotation(FObjectAnnotator::CreateLambda([&Key](FArchive& Writer) { FString ViewportKey = Key; Writer << ViewportKey; }))
101       Переходит к следующей итерации — continue;
105   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to save %ls that is supposed to be a subobject of %ls", *Value->GetPathName(), *EditorObject->GetPathName())
```

<a id="sym-885689"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::OnTakeSnapshot::__anon5722bf880202

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 96 · function

```
UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::OnTakeSnapshot::__anon5722bf880202(FArchive& Writer)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [&Key]
97 Объявляет — FString ViewportKey = Key;
98 Операция — Writer << ViewportKey
```

<a id="sym-885690"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 108 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

Возвращает результат FindSubobject с аргументами SnapshotObject, ObjectData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FindSubobject(SnapshotObject, ObjectData)
```

<a id="sym-885691"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 112 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

Возвращает результат FindSubobject с аргументами EditorObject, ObjectData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FindSubobject(EditorObject, ObjectData)
```

<a id="sym-885692"></a>

## UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/MapSubobjectSerializer.h, строка 116 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TMapSubobjectSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

Возвращает результат FindSubobject с аргументами EditorObject, ObjectData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FindSubobject(EditorObject, ObjectData)
```

<a id="sym-885693"></a>

## UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::This

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/ReferenceSubobjectSerializer.h, строка 22 · function

```
TDerived * UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::This()
```

AST · строки 22–22

```
22 Возвращает static_cast<TDerived*>(this)
```

<a id="sym-885694"></a>

## UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/ReferenceSubobjectSerializer.h, строка 25 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::Register(ILevelSnapshotsModule & Module)
```

Реализация для этой записи пока не установлена.

<a id="sym-885695"></a>

## UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::OnTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/ReferenceSubobjectSerializer.h, строка 28 · function

```
void UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::OnTakeSnapshot(UObject * EditorObject,ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 28–35

```
30 Объявляет — UObject* Subobject = This()->FindSubobject(EditorObject);
31 Если (IsValid(Subobject))
33   Вызывает DataStorage.AddSubobjectSnapshot(Subobject)
```

<a id="sym-885696"></a>

## UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::FindOrRecreateSubobjectInSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/ReferenceSubobjectSerializer.h, строка 36 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::FindOrRecreateSubobjectInSnapshotWorld(UObject * SnapshotObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 36–39

```
38 Возвращает This()->FindSubobject(SnapshotObject)
```

<a id="sym-885697"></a>

## UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::FindOrRecreateSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/ReferenceSubobjectSerializer.h, строка 40 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::FindOrRecreateSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 40–43

```
42 Возвращает This()->FindSubobject(EditorObject)
```

<a id="sym-885698"></a>

## UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::FindSubobjectInEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Helpers/ReferenceSubobjectSerializer.h, строка 44 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::TReferenceSubobjectSerializer::FindSubobjectInEditorWorld(UObject * EditorObject,const ISnapshotSubobjectMetaData & ObjectData,const ICustomSnapshotSerializationData & DataStorage)
```

AST · строки 44–47

```
46 Возвращает This()->FindSubobject(EditorObject)
```

<a id="sym-885699"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.cpp, строка 8 · function

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetSupportedClass()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static const FSoftClassPath ClassPath("/Script/DisplayClusterConfiguration.DisplayClusterConfigurationClusterNode");
11 Возвращает ClassPath.ResolveClass()
```

<a id="sym-885700"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.cpp, строка 14 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 14–21

```
16 Объявляет — const FProperty* ViewportsProperty = GetMapProperty();
17 Если (ensure(ViewportsProperty))
19   Вызывает Module.AddExplicitlyUnsupportedProperties( { ViewportsProperty } )
```

<a id="sym-885701"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.cpp, строка 23 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::Register(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 23–27

```
25 Вызывает MarkPropertiesAsExplicitlyUnsupported(Module)
26 Вызывает Module.RegisterCustomObjectSerializer(GetSupportedClass(), MakeShared<FDisplayClusterConfigurationClusterNodeSerializer>())
```

<a id="sym-885702"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetMapProperty

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.cpp, строка 29 · function

```
const FMapProperty * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetMapProperty()
```

Границы Ctags · строки 29–36

```
31 Объявляет — const FName ViewportsPropertyName("Viewports");
32 Объявляет — const FMapProperty* MapProp = CastField<FMapProperty>(GetSupportedClass()->FindPropertyByName(ViewportsPropertyName));
34 Вызывает checkf(MapProp, TEXT("Expected class %s to have map property %s"), *GetSupportedClass()->GetName(), *ViewportsPropertyName.ToString())
35 Возвращает MapProp
```

<a id="sym-885703"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.h, строка 18 · prototype

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetSupportedClass()
```

[Разбор связанной реализации](symbols-0886.md#sym-885699)

<a id="sym-885704"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.h, строка 19 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885700)

<a id="sym-885705"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.h, строка 23 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885701)

<a id="sym-885706"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetMapProperty

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterNodeSerializer.h, строка 26 · prototype

```
const FMapProperty * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterNodeSerializer::GetMapProperty()
```

[Разбор связанной реализации](symbols-0886.md#sym-885702)

Комментарий исходника

```
~ Begin TMapSubobjectSerializer Interface
```

<a id="sym-885707"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.cpp, строка 10 · function

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetSupportedClass()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static const FSoftClassPath ClassPath("/Script/DisplayClusterConfiguration.DisplayClusterConfigurationCluster");
13 Возвращает ClassPath.ResolveClass()
```

<a id="sym-885708"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.cpp, строка 16 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 16–23

```
18 Объявляет — const FProperty* NodesProperty = GetMapProperty();
19 Если (ensure(NodesProperty))
21   Вызывает Module.AddExplicitlyUnsupportedProperties( { NodesProperty } )
```

<a id="sym-885709"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.cpp, строка 25 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::Register(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 25–29

```
27 Вызывает MarkPropertiesAsExplicitlyUnsupported(Module)
28 Вызывает Module.RegisterCustomObjectSerializer(GetSupportedClass(), MakeShared<FDisplayClusterConfigurationClusterSerializer>())
```

<a id="sym-885710"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetMapProperty

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.cpp, строка 31 · function

```
const FMapProperty * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetMapProperty()
```

Границы Ctags · строки 31–37

```
33 Объявляет — const FName NodesPropertyName("Nodes");
34 Объявляет — const FMapProperty* Result = CastField<FMapProperty>(GetSupportedClass()->FindPropertyByName(NodesPropertyName));
35 Вызывает check(Result)
36 Возвращает Result
```

<a id="sym-885711"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.h, строка 17 · prototype

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetSupportedClass()
```

[Разбор связанной реализации](symbols-0886.md#sym-885707)

<a id="sym-885712"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.h, строка 18 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885708)

<a id="sym-885713"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.h, строка 21 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885709)

<a id="sym-885714"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetMapProperty

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Map/DisplayClusterConfigurationClusterSerializer.h, строка 24 · prototype

```
const FMapProperty * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationClusterSerializer::GetMapProperty()
```

[Разбор связанной реализации](symbols-0886.md#sym-885710)

Комментарий исходника

```
~ Begin TMapSubobjectSerializer Interface
```

<a id="sym-885715"></a>

## UE::LevelSnapshots::nDisplay::Private::Internal::GetDisplayClusterPreviewComponentClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Material/DisplayMaterialOverrideFix.cpp, строка 13 · function

```
UClass * UE::LevelSnapshots::nDisplay::Private::Internal::GetDisplayClusterPreviewComponentClass()
```

AST · строки 13–17

```
15 Объявляет — static const FSoftClassPath ClassPath("/Script/DisplayCluster.DisplayClusterScreenComponent");
16 Возвращает ClassPath.ResolveClass()
```

<a id="sym-885716"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Material/DisplayMaterialOverrideFix.cpp, строка 21 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::Register(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 21–28

```
23 Объявляет — TSharedRef<FDisplayMaterialOverrideFix> MaterialFix = MakeShared<FDisplayMaterialOverrideFix>();
24 Записывает в MaterialFix->OverrideMaterials значение UMeshComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials))
25 Вызывает check(MaterialFix->OverrideMaterials)
27 Вызывает Module.RegisterPropertyComparer(Internal::GetDisplayClusterPreviewComponentClass(), MaterialFix)
```

<a id="sym-885717"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Material/DisplayMaterialOverrideFix.cpp, строка 30 · function

```
UE::LevelSnapshots::IPropertyComparer::EPropertyComparison UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

Границы Ctags · строки 30–39

```
32 Если (Params.LeafProperty == OverrideMaterials && Params.InspectedClass->IsChildOf(Internal::GetDisplayClusterPreviewComponentClass()))
35   Возвращает EPropertyComparison::TreatEqual
38 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-885718"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Material/DisplayMaterialOverrideFix.h, строка 22 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885716)

<a id="sym-885719"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Material/DisplayMaterialOverrideFix.h, строка 25 · prototype

```
EPropertyComparison UE::LevelSnapshots::nDisplay::Private::FDisplayMaterialOverrideFix::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885717)

Комментарий исходника

```
~ Begin IPropertyComparer Interface
```

<a id="sym-885720"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.cpp, строка 13 · function

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::GetSupportedClass()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static const FSoftClassPath ClassPath("/Script/DisplayClusterConfiguration.DisplayClusterConfigurationData");
16 Возвращает ClassPath.ResolveClass()
```

<a id="sym-885721"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.cpp, строка 19 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 19–33

```
21 Объявляет — const FName ExportedObjectsPropertyName("ExportedObjects");
23 Объявляет — const FSoftClassPath ClassPath("/Script/DisplayClusterConfiguration.DisplayClusterConfigurationData_Base");
24 Объявляет — UClass* ConfigDataBaseClass = ClassPath.ResolveClass();
25 Вызывает check(ConfigDataBaseClass)
26 Объявляет — const FProperty* ExportedObjectsProperty = ConfigDataBaseClass->FindPropertyByName(ExportedObjectsPropertyName);
28 Объявляет — const FProperty* ClusterProperty = GetSupportedClass()->FindPropertyByName(Internal::ClusterPropertyName);
29 Если (ensure(ClusterProperty && ExportedObjectsProperty))
31   Вызывает Module.AddExplicitlyUnsupportedProperties( { ClusterProperty, ExportedObjectsProperty} )
```

<a id="sym-885722"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.cpp, строка 35 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::Register(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 35–39

```
37 Вызывает MarkPropertiesAsExplicitlyUnsupported(Module)
38 Вызывает Module.RegisterCustomObjectSerializer(GetSupportedClass(), MakeShared<FDisplayClusterConfigurationDataSerializer>())
```

<a id="sym-885723"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::FindSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.cpp, строка 41 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::FindSubobject(UObject * Owner) const
```

Границы Ctags · строки 41–48

```
43 Объявляет — const FObjectProperty* ObjectProp = CastField<FObjectProperty>(GetSupportedClass()->FindPropertyByName(Internal::ClusterPropertyName));
44 Вызывает checkf(ObjectProp, TEXT("Expected class %s to have object property %s"), *GetSupportedClass()->GetName(), *Internal::ClusterPropertyName.ToString())
45 Вызывает check(Owner->GetClass()->IsChildOf(GetSupportedClass()))
47 Возвращает ObjectProp->GetObjectPropertyValue(ObjectProp->ContainerPtrToValuePtr<void>(Owner))
```

<a id="sym-885724"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.h, строка 17 · prototype

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::GetSupportedClass()
```

[Разбор связанной реализации](symbols-0886.md#sym-885720)

<a id="sym-885725"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.h, строка 18 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885721)

<a id="sym-885726"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.h, строка 22 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885722)

<a id="sym-885727"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::FindSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterConfigurationDataSerializer.h, строка 25 · prototype

```
UObject * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterConfigurationDataSerializer::FindSubobject(UObject * Owner) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885723)

Комментарий исходника

```
~ Begin FDisplayClusterRootActorSerializer Interface
```

<a id="sym-885728"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.cpp, строка 17 · function

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::GetSupportedClass()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FSoftClassPath ClassPath("/Script/DisplayCluster.DisplayClusterRootActor");
20 Возвращает ClassPath.ResolveClass()
```

<a id="sym-885729"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.cpp, строка 23 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 23–30

```
25 Объявляет — const FProperty* CurrentConfigDataProperty = GetSupportedClass()->FindPropertyByName(Internal::CurrentConfigDataPropertyName);
26 Если (ensure(CurrentConfigDataProperty))
28   Вызывает Module.AddExplicitlyUnsupportedProperties( { CurrentConfigDataProperty } )
```

<a id="sym-885730"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.cpp, строка 32 · function

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::Register(ILevelSnapshotsModule & Module)
```

Границы Ctags · строки 32–39

```
34 Вызывает MarkPropertiesAsExplicitlyUnsupported(Module)
36 Объявляет — const TSharedRef<FDisplayClusterRootActorSerializer> ActorSerializer = MakeShared<FDisplayClusterRootActorSerializer>();
37 Вызывает Module.RegisterCustomObjectSerializer(GetSupportedClass(), ActorSerializer)
38 Вызывает Module.RegisterPropertyComparer(UMeshComponent::StaticClass(), ActorSerializer)
```

<a id="sym-885731"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FDisplayClusterRootActorSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.cpp, строка 41 · function

```
UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FDisplayClusterRootActorSerializer()
```

Передаёт управление ensure с аргументами OverrideMaterials. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 41–45

```
44 Вызывает ensure(OverrideMaterials)
```

<a id="sym-885732"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.cpp, строка 47 · function

```
UE::LevelSnapshots::IPropertyComparer::EPropertyComparison UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

Границы Ctags · строки 47–64

```
49 Если (Params.LeafProperty == OverrideMaterials && Params.SnapshotActor->IsA(GetSupportedClass()))
60   Возвращает EPropertyComparison::TreatEqual
63 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-885733"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FindSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.cpp, строка 66 · function

```
UObject * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FindSubobject(UObject * Owner) const
```

Границы Ctags · строки 66–73

```
68 Объявляет — const FObjectProperty* ObjectProp = CastField<FObjectProperty>(GetSupportedClass()->FindPropertyByName(Internal::CurrentConfigDataPropertyName));
69 Вызывает checkf(ObjectProp, TEXT("Expected class %s to have object property %s"), *GetSupportedClass()->GetName(), *Internal::CurrentConfigDataPropertyName.ToString())
70 Вызывает check(Owner->GetClass()->IsChildOf(GetSupportedClass()))
72 Возвращает ObjectProp->GetObjectPropertyValue(ObjectProp->ContainerPtrToValuePtr<void>(Owner))
```

<a id="sym-885734"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::GetSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.h, строка 21 · prototype

```
UClass * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::GetSupportedClass()
```

[Разбор связанной реализации](symbols-0886.md#sym-885728)

<a id="sym-885735"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::MarkPropertiesAsExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.h, строка 22 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::MarkPropertiesAsExplicitlyUnsupported(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885729)

<a id="sym-885736"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::Register

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.h, строка 28 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0886.md#sym-885730)

<a id="sym-885737"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FDisplayClusterRootActorSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.h, строка 30 · prototype

```
UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FDisplayClusterRootActorSerializer()
```

[Разбор связанной реализации](symbols-0886.md#sym-885731)

<a id="sym-885738"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.h, строка 33 · prototype

```
EPropertyComparison UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885732)

Комментарий исходника

```
~ Begin IPropertyComparer Interface
```

<a id="sym-885739"></a>

## UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FindSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/Reference/DisplayClusterRootActorSerializer.h, строка 37 · prototype

```
UObject * UE::LevelSnapshots::nDisplay::Private::FDisplayClusterRootActorSerializer::FindSubobject(UObject * Owner) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885733)

Комментарий исходника

```
~ Begin FDisplayClusterRootActorSerializer Interface
```

<a id="sym-885740"></a>

## UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/nDisplaySupportModule.cpp, строка 14 · function

```
void UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::StartupModule()
```

Границы Ctags · строки 14–29

```
16 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
17 Объявляет — const bool bIsNDisplayLoaded = ModuleManager.IsModuleLoaded("DisplayCluster");
18 Если (bIsNDisplayLoaded)
20   Объявляет — ILevelSnapshotsModule& LevelSnapshotsModule = ModuleManager.LoadModuleChecked<ILevelSnapshotsModule>("LevelSnapshots");
22   Вызывает FDisplayClusterRootActorSerializer::Register(LevelSnapshotsModule)
23   Вызывает FDisplayClusterConfigurationDataSerializer::Register(LevelSnapshotsModule)
24   Вызывает FDisplayClusterConfigurationClusterSerializer::Register(LevelSnapshotsModule)
25   Вызывает FDisplayClusterConfigurationClusterNodeSerializer::Register(LevelSnapshotsModule)
27   Вызывает FDisplayMaterialOverrideFix::Register(LevelSnapshotsModule)
```

<a id="sym-885741"></a>

## UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/nDisplaySupportModule.cpp, строка 30 · function

```
void UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::ShutdownModule()
```

Границы Ctags · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-885742"></a>

## UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/nDisplaySupportModule.h, строка 15 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::StartupModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885740)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-885743"></a>

## UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/Private/nDisplaySupportModule.h, строка 16 · prototype

```
void UE::LevelSnapshots::nDisplay::Private::FnDisplaySupportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885741)

<a id="sym-885744"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkCameraController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-885745"></a>

## ULiveLinkCameraController::ULiveLinkCameraController

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 18 · function

```
ULiveLinkCameraController::ULiveLinkCameraController()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-885746"></a>

## ULiveLinkCameraController::Tick

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 22 · function

```
void ULiveLinkCameraController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 22–124

```
25 Вызывает LensFileEvalData.Invalidate()
27 Объявляет — const FLiveLinkCameraStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkCameraStaticData>();
28 Объявляет — const FLiveLinkCameraFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkCameraFrameData>();
30 Если (StaticData && FrameData)
32   Если (StaticData->bIsFocusDistanceSupported)
34     Записывает в LensFileEvalData.Input.Focus значение FrameData->FocusDistance
37   Если (StaticData->bIsApertureSupported)
39     Записывает в LensFileEvalData.Input.Iris значение FrameData->Aperture
42   Если (StaticData->bIsFocalLengthSupported)
44     Записывает в LensFileEvalData.Input.Zoom значение FrameData->FocalLength
47   Если (UCameraComponent* CameraComponent = Cast<UCameraComponent>(GetAttachedComponent()))
50     Объявляет — const float PreviousFOV = CameraComponent->FieldOfView;
51     Объявляет — const float PreviousAspectRatio = CameraComponent->AspectRatio;
52     Объявляет — const ECameraProjectionMode::Type PreviousProjectionMode = CameraComponent->ProjectionMode;
54     Если (StaticData->bIsFieldOfViewSupported && UpdateFlags.bApplyFieldOfView)
54       Вызывает CameraComponent->SetFieldOfView(FrameData->FieldOfView)
55     Если (StaticData->bIsAspectRatioSupported && UpdateFlags.bApplyAspectRatio)
55       Вызывает CameraComponent->SetAspectRatio(FrameData->AspectRatio)
56     Если (StaticData->bIsProjectionModeSupported && UpdateFlags.bApplyProjectionMode)
56       Вызывает CameraComponent->SetProjectionMode(FrameData->ProjectionMode == ELiveLinkCameraProjectionMode::Perspective ? ECameraProjectionMode::Perspective : ECameraProjectionMode::Orthographic)
58     Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(CameraComponent))
61       Если (bLastIsDepthOfFieldSupported != StaticData->bIsDepthOfFieldSupported)
65         Если (UpdateFlags.bApplyFocusDistance)
67           Если (StaticData->bIsDepthOfFieldSupported == false)
69             Записывает в CineCameraComponent->FocusSettings.FocusMethod значение ECameraFocusMethod::Disable
71           Иначе
71             Если (StaticData->bIsFocusDistanceSupported)
73               Записывает в CineCameraComponent->FocusSettings.FocusMethod значение ECameraFocusMethod::Manual
76           Записывает в bLastIsDepthOfFieldSupported значение StaticData->bIsDepthOfFieldSupported
80       Объявляет — ULensFile* SelectedLensFile = LensFilePicker.GetLensFile();
81       Записывает в LensFileEvalData.LensFile значение SelectedLensFile
83       Объявляет — auto ConditionallyApplySensorChanges = [StaticData](float& Target, float StaticValue, float FrameValue) { if (StaticData->bIsDynamicFilmbackSupported && FrameValue > 0.0f) { Target = FrameValue; } else if (StaticValue > 0.0f) { Target = StaticValue; } };
94       Если (UpdateFlags.bApplyFilmBack)
96         Вызывает ConditionallyApplySensorChanges(CineCameraComponent->Filmback.SensorWidth, StaticData->FilmBackWidth, FrameData->FilmBackWidth)
97         Вызывает ConditionallyApplySensorChanges(CineCameraComponent->Filmback.SensorHeight, StaticData->FilmBackHeight, FrameData->FilmBackHeight)
101       Объявляет — static const double TableVerificationInterval = 10;
102       Если ((FPlatformTime::Seconds() - LastLensTableVerificationTimestamp) >= TableVerificationInterval)
104         Записывает в LastLensTableVerificationTimestamp значение FPlatformTime::Seconds()
105         Вызывает VerifyFIZWithLensFileTables(SelectedLensFile, StaticData)
108       Вызывает ApplyFIZ(SelectedLensFile, CineCameraComponent, StaticData, FrameData)
111     Ветка препроцессора — #if WITH_EDITORONLY_DATA
113       Объявляет — const bool bIsVisualImpacted = (FMath::IsNearlyEqual(PreviousFOV, CameraComponent->FieldOfView) == false) || (FMath::IsNearlyEqual(PreviousAspectRatio, CameraComponent->AspectRatio) == false) || (PreviousProjectionMode != CameraComponent->ProjectionMode);
117       Если (bShouldUpdateVisualComponentOnChange && bIsVisualImpacted)
119         Вызывает CameraComponent->RefreshVisualRepresentation()
```

<a id="sym-885747"></a>

## ULiveLinkCameraController::Tick::__anon353940e50102

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 84 · function

```
ULiveLinkCameraController::Tick::__anon353940e50102(float& Target, float StaticValue, float FrameValue)
```

Лямбда AST · строки 84–93

```
83 Захват лямбды — [StaticData]
85 Если (StaticData->bIsDynamicFilmbackSupported && FrameValue > 0.0f)
87   Записывает в Target значение FrameValue
89 Иначе
89   Если (StaticValue > 0.0f)
91     Записывает в Target значение StaticValue
```

<a id="sym-885748"></a>

## ULiveLinkCameraController::IsRoleSupported

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 126 · function

```
bool ULiveLinkCameraController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 126–129

```
128 Возвращает RoleToSupport == ULiveLinkCameraRole::StaticClass()
```

<a id="sym-885749"></a>

## ULiveLinkCameraController::GetDesiredComponentClass

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 131 · function

```
TSubclassOf<UActorComponent> ULiveLinkCameraController::GetDesiredComponentClass() const
```

Возвращает результат UCameraComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает UCameraComponent::StaticClass()
```

<a id="sym-885750"></a>

## ULiveLinkCameraController::SetApplyNodalOffset

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 136 · function

```
void ULiveLinkCameraController::SetApplyNodalOffset(bool bInApplyNodalOffset)
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-885751"></a>

## ULiveLinkCameraController::ApplyFIZ

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 141 · function

```
void ULiveLinkCameraController::ApplyFIZ(ULensFile * LensFile,UCineCameraComponent * CineCameraComponent,const FLiveLinkCameraStaticData * StaticData,const FLiveLinkCameraFrameData * FrameData)
```

AST · строки 141–237

```
151 Если (LensFile)
153   Если (UpdateFlags.bApplyFocusDistance)
156     Если (LensFile->HasFocusEncoderMapping())
158       Записывает в CineCameraComponent->FocusSettings.ManualFocusDistance значение LensFile->EvaluateNormalizedFocus(LensFileEvalData.Input.Focus)
160     Иначе
160       Если (StaticData->bIsFocusDistanceSupported)
163         Записывает в CineCameraComponent->FocusSettings.ManualFocusDistance значение LensFileEvalData.Input.Focus
167     Записывает в CineCameraComponent->LensSettings.MinimumFocusDistance значение FMath::Min(CineCameraComponent->LensSettings.MinimumFocusDistance, CineCameraComponent->FocusSettings.ManualFocusDistance)
170   Если (UpdateFlags.bApplyAperture)
173     Если (LensFile->HasIrisEncoderMapping())
175       Записывает в CineCameraComponent->CurrentAperture значение LensFile->EvaluateNormalizedIris(LensFileEvalData.Input.Iris)
177     Иначе
177       Если (StaticData->bIsApertureSupported)
179         Записывает в CineCameraComponent->CurrentAperture значение LensFileEvalData.Input.Iris
183     Записывает в CineCameraComponent->LensSettings.MinFStop значение FMath::Min(CineCameraComponent->LensSettings.MinFStop, CineCameraComponent->CurrentAperture)
184     Записывает в CineCameraComponent->LensSettings.MaxFStop значение FMath::Max(CineCameraComponent->LensSettings.MaxFStop, CineCameraComponent->CurrentAperture)
187 Иначе
190   Если (bUseCameraRange)
192     Если (StaticData->bIsFocusDistanceSupported && UpdateFlags.bApplyFocusDistance)
194       Объявляет — const float MinFocusDistanceInWorldUnits = CineCameraComponent->LensSettings.MinimumFocusDistance * (CineCameraComponent->GetWorldToMetersScale() / 1000.f);
195       Объявляет — const float NewFocusDistance = FMath::Lerp(MinFocusDistanceInWorldUnits, 100000.0f, FrameData->FocusDistance);
196       Записывает в CineCameraComponent->FocusSettings.ManualFocusDistance значение NewFocusDistance
198     Если (StaticData->bIsApertureSupported && UpdateFlags.bApplyAperture)
200       Объявляет — const float NewAperture = FMath::Lerp(CineCameraComponent->LensSettings.MinFStop, CineCameraComponent->LensSettings.MaxFStop, FrameData->Aperture);
201       Записывает в CineCameraComponent->CurrentAperture значение NewAperture
204   Иначе
206     Если (StaticData->bIsFocusDistanceSupported && UpdateFlags.bApplyFocusDistance)
208       Если (FrameData->FocusDistance > 1.0f)
210         Записывает в CineCameraComponent->FocusSettings.ManualFocusDistance значение FrameData->FocusDistance
214     Если (StaticData->bIsApertureSupported && UpdateFlags.bApplyAperture)
216       Если (FrameData->Aperture > 1.0f)
218         Записывает в CineCameraComponent->CurrentAperture значение FrameData->Aperture
225 Если (StaticData->bIsFocalLengthSupported && UpdateFlags.bApplyFocalLength)
227   Если (bUseCameraRange)
229     Объявляет — const float NewZoom = FMath::Lerp(CineCameraComponent->LensSettings.MinFocalLength, CineCameraComponent->LensSettings.MaxFocalLength, FrameData->FocalLength);
230     Вызывает CineCameraComponent->SetCurrentFocalLength(NewZoom)
232   Иначе
232     Если (FrameData->FocalLength > 1.0f)
234       Вызывает CineCameraComponent->SetCurrentFocalLength(FrameData->FocalLength)
```

<a id="sym-885752"></a>

## ULiveLinkCameraController::ApplyNodalOffset

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 239 · function

```
void ULiveLinkCameraController::ApplyNodalOffset(ULensFile * SelectedLensFile,UCineCameraComponent * CineCameraComponent)
```

AST · строки 239–242

```
240 Пустое тело функции.
```

<a id="sym-885753"></a>

## ULiveLinkCameraController::ApplyDistortion

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 244 · function

```
void ULiveLinkCameraController::ApplyDistortion(ULensFile * LensFile,UCineCameraComponent * CineCameraComponent,const FLiveLinkCameraStaticData * StaticData,const FLiveLinkCameraFrameData * FrameData)
```

AST · строки 244–247

```
245 Пустое тело функции.
```

<a id="sym-885754"></a>

## ULiveLinkCameraController::OnPostActorTick

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 249 · function

```
void ULiveLinkCameraController::OnPostActorTick(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

AST · строки 249–252

```
250 Пустое тело функции.
```

<a id="sym-885755"></a>

## ULiveLinkCameraController::VerifyFIZWithLensFileTables

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 254 · function

```
void ULiveLinkCameraController::VerifyFIZWithLensFileTables(ULensFile * LensFile,const FLiveLinkCameraStaticData * StaticData) const
```

AST · строки 254–282

```
256 Если (LensFile && StaticData)
258   Объявляет — const FLiveLinkSubjectKey FakedSubjectKey = { FGuid(), SelectedSubject.Subject };
260   Если (UpdateFlags.bApplyFocusDistance && StaticData->bIsFocusDistanceSupported == false)
264     Если (LensFile->EncodersTable.GetNumFocusPoints() > 1)
266       Объявляет — static const FName NAME_InvalidFocusMappingWhenNotStreamed = "LiveLinkCamera_FocusNotStreamedInvalidMapping";
267       Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidFocusMappingWhenNotStreamed, FakedSubjectKey, TEXT("Problem applying Focus for subject '%s' using LensFile '%s'. Focus wasn't streamed in and more than one focus mapping was found."), *FakedSubjectKey.SubjectName.ToString(), *LensFile->GetName())
271   Если (UpdateFlags.bApplyAperture && StaticData->bIsApertureSupported == false)
275     Если (LensFile->EncodersTable.GetNumIrisPoints() > 1)
277       Объявляет — static const FName NAME_InvalidIrisMappingWhenNotStreamed = "LiveLinkCamera_IrisNotStreamedInvalidMapping";
278       Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidIrisMappingWhenNotStreamed, FakedSubjectKey, TEXT("Problem applying Iris for subject '%s' using LensFile '%s'. Iris wasn't streamed in and more than one iris mapping was found."), *FakedSubjectKey.SubjectName.ToString(), *LensFile->GetName())
```

<a id="sym-885756"></a>

## ULiveLinkCameraController::PostLoad

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 284 · function

```
void ULiveLinkCameraController::PostLoad()
```

AST с фрагментами · строки 284–421

```
286 Вызывает Super::PostLoad()
288 Ветка препроцессора — #if WITH_EDITOR
289   Объявляет — const int32 EnterpriseVersion = GetLinkerCustomVersion(FEnterpriseObjectVersion::GUID);
290   Если (EnterpriseVersion < FEnterpriseObjectVersion::LiveLinkControllerSplitPerRole)
292     Объявляет — AActor* MyActor = GetOuterActor();
293     Если (MyActor)
296       Вызывает MyActor->ConditionalPostLoad()
298       Объявляет — ULiveLinkComponentController* LiveLinkComponent = Cast<ULiveLinkComponentController>(MyActor->GetComponentByClass(ULiveLinkComponentController::StaticClass()));
299       Если (LiveLinkComponent)
301         Вызывает LiveLinkComponent->ConditionalPostLoad()
304         Если (LiveLinkComponent->ControllerMap.Contains(ULiveLinkTransformRole::StaticClass()))
306           Объявляет — ULiveLinkTransformController* TransformController = Cast<ULiveLinkTransformController>(LiveLinkComponent->ControllerMap[ULiveLinkTransformRole::StaticClass()]);
307           Если (TransformController)
309             Вызывает TransformController->ConditionalPostLoad()
310             Записывает в TransformController->TransformData значение TransformData_DEPRECATED
315         Если (LiveLinkComponent->SubjectRepresentation.Role == ULiveLinkCameraRole::StaticClass())
317           Записывает в ComponentPicker значение ComponentToControl_DEPRECATED
323   Объявляет — const int32 UE5MainVersion = GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID);
324   Если (UE5MainVersion < FUE5MainStreamObjectVersion::LensComponentNodalOffset)
326     Если (HasAnyFlags(RF_ArchetypeObject))
328       Завершает вызов без значения
333     Объявляет — AActor* const CameraActor = GetOuterActor();
334     Если (ensure(CameraActor))
336       Вызывает CameraActor->ConditionalPostLoad()
337       Если (CameraActor->GetWorld())
339         Объявляет — TInlineComponentArray<ULensComponent*> LensComponents;
340         Вызывает CameraActor->GetComponents(LensComponents)
343         Объявляет — bool bFoundMatchingLensComponent = false;
344         Перебор — for (ULensComponent* LensComponent : LensComponents)
346           Если (LensComponent->GetLensFile() == LensFilePicker.GetLensFile())
348             Записывает в bFoundMatchingLensComponent значение true
353             Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
360             Если (bScaleOverscan_DEPRECATED)
362               Вызывает LensComponent->SetOverscanMultiplier(OverscanMultiplier_DEPRECATED)
366             Если (bUseCroppedFilmback_DEPRECATED)
368               Вызывает LensComponent->SetFilmbackOverrideSetting(EFilmbackOverrideSource::CroppedFilmbackSetting)
369               Вызывает LensComponent->SetCroppedFilmback(CroppedFilmback_DEPRECATED)
372             Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
377         Если (!bFoundMatchingLensComponent)
379           Если (LensFilePicker.GetLensFile())
381             Объявляет — ULensComponent* LensComponent = NewObject<ULensComponent>(CameraActor, MakeUniqueObjectName(this, ULensComponent::StaticClass(), TEXT("Lens")));
382             Вызывает CameraActor->AddInstanceComponent(LensComponent)
383             Вызывает LensComponent->RegisterComponent()
385             Вызывает LensComponent->SetLensFilePicker(LensFilePicker)
387             Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LensComponent->SetApplyNodalOffsetOnTick(bApplyNodalOffset_DEPRECATED);
391             Если (bScaleOverscan_DEPRECATED)
393               Вызывает LensComponent->SetOverscanMultiplier(OverscanMultiplier_DEPRECATED)
397             Если (bUseCroppedFilmback_DEPRECATED)
399               Вызывает LensComponent->SetFilmbackOverrideSetting(EFilmbackOverrideSource::CroppedFilmbackSetting)
400               Вызывает LensComponent->SetCroppedFilmback(CroppedFilmback_DEPRECATED)
402             Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
409     Если (UCineCameraComponent* const CineCameraComponent = Cast<UCineCameraComponent>(GetAttachedComponent()))
411       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
417       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-885757"></a>

## ULiveLinkCameraController::GetLensFileEvalDataRef

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Private/LiveLinkCameraController.cpp, строка 423 · function

```
const FLensFileEvalData & ULiveLinkCameraController::GetLensFileEvalDataRef() const
```

Границы Ctags · строки 423–426

```
425 Возвращает LensFileEvalData
```

<a id="sym-885758"></a>

## ULiveLinkCameraController::ULiveLinkCameraController

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 62 · prototype

```
ULiveLinkCameraController::ULiveLinkCameraController()
```

[Разбор связанной реализации](symbols-0886.md#sym-885745)

<a id="sym-885759"></a>

## ULiveLinkCameraController::Tick

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 65 · prototype

```
void ULiveLinkCameraController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0886.md#sym-885746)

Комментарий исходника

```
~ Begin ULiveLinkControllerBase interface
```

<a id="sym-885760"></a>

## ULiveLinkCameraController::IsRoleSupported

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 66 · prototype

```
bool ULiveLinkCameraController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0886.md#sym-885748)

<a id="sym-885761"></a>

## ULiveLinkCameraController::GetDesiredComponentClass

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 67 · prototype

```
TSubclassOf<UActorComponent> ULiveLinkCameraController::GetDesiredComponentClass() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885749)

<a id="sym-885762"></a>

## ULiveLinkCameraController::PostLoad

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 71 · prototype

```
void ULiveLinkCameraController::PostLoad()
```

[Разбор связанной реализации](symbols-0886.md#sym-885756)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-885763"></a>

## ULiveLinkCameraController::GetLensFileEvalDataRef

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 75 · prototype

```
const FLensFileEvalData & ULiveLinkCameraController::GetLensFileEvalDataRef() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885757)

Комментарий исходника

```
Returns a const reference to input data used to evaluate the lens file
```

<a id="sym-885764"></a>

## ULiveLinkCameraController::SetApplyNodalOffset

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 78 · prototype

```
void ULiveLinkCameraController::SetApplyNodalOffset(bool bInApplyNodalOffset)
```

[Разбор связанной реализации](symbols-0886.md#sym-885750)

<a id="sym-885765"></a>

## ULiveLinkCameraController::ApplyFIZ

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 82 · prototype

```
void ULiveLinkCameraController::ApplyFIZ(ULensFile * LensFile,UCineCameraComponent * CineCameraComponent,const FLiveLinkCameraStaticData * StaticData,const FLiveLinkCameraFrameData * FrameData)
```

[Разбор связанной реализации](symbols-0886.md#sym-885751)

Комментарий исходника

```
Applies FIZ data coming from LiveLink stream. Lens file is used if encoder mapping is required
```

<a id="sym-885766"></a>

## ULiveLinkCameraController::ApplyNodalOffset

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 85 · prototype

```
void ULiveLinkCameraController::ApplyNodalOffset(ULensFile * LensFile,UCineCameraComponent * CineCameraComponent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885752)

<a id="sym-885767"></a>

## ULiveLinkCameraController::ApplyDistortion

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 88 · prototype

```
void ULiveLinkCameraController::ApplyDistortion(ULensFile * LensFile,UCineCameraComponent * CineCameraComponent,const FLiveLinkCameraStaticData * StaticData,const FLiveLinkCameraFrameData * FrameData)
```

[Разбор связанной реализации](symbols-0886.md#sym-885753)

<a id="sym-885768"></a>

## ULiveLinkCameraController::OnPostActorTick

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 91 · prototype

```
void ULiveLinkCameraController::OnPostActorTick(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0886.md#sym-885754)

<a id="sym-885769"></a>

## ULiveLinkCameraController::VerifyFIZWithLensFileTables

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/Public/LiveLinkCameraController.h, строка 97 · prototype

```
void ULiveLinkCameraController::VerifyFIZWithLensFileTables(ULensFile * LensFile,const FLiveLinkCameraStaticData * StaticData) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885755)

Комментарий исходника

```
If part of FIZ is not streamed, verify that LensFile associated tables have only one entry 
Used to warn user of potential problem evaluating LensFile
```

<a id="sym-885770"></a>

## FLiveLinkCameraControllerCustomization::CustomizeDetails

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.cpp, строка 13 · function

```
void FLiveLinkCameraControllerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 13–73

```
18 Ветка препроцессора — #if 0
19   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailBuilder.GetSelectedObjects();
23   Если (SelectedObjects.Num() != 1)
25     Завершает вызов без значения
28   Если (ULiveLinkComponentController* SelectedPtr = Cast<ULiveLinkComponentController>(SelectedObjects[0].Get()))
30     Записывает в EditedObject значение SelectedPtr
32     Объявляет — IDetailCategoryBuilder& LensCategory = DetailBuilder.EditCategory("Lens");
36     Объявляет — TSharedPtr<IPropertyHandle> LensFileProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkCameraController, LensFilePicker));
38     Объявляет — IDetailPropertyRow& LensFileRow = LensCategory.AddProperty(LensFileProperty);
39     Операция — LensFileRow .ShowPropertyButtons(false) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LensFileProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(LOCTEXT("LensFileWarning", "The selected LiveLink subject requires encoder mapping. The current lens file is invalid.")) .Visibility(this, &FLiveLinkCameraControllerCustomization::HandleEncoderMappingWarningIconVisibility) ] ] .ValueContent() .MinDesiredWidth(250.f) [ LensFileProperty->CreatePropertyValueWidget() ]
```

<a id="sym-885771"></a>

## FLiveLinkCameraControllerCustomization::CustomizeDetails

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.h, строка 23 · prototype

```
void FLiveLinkCameraControllerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0886.md#sym-885770)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-885772"></a>

## FLiveLinkCameraControllerCustomization::MakeInstance

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.h, строка 33 · function

```
TSharedRef<IDetailCustomization> FLiveLinkCameraControllerCustomization::MakeInstance()
```

AST · строки 33–36

```
35 Возвращает MakeShared<FLiveLinkCameraControllerCustomization>()
```

<a id="sym-885773"></a>

## FLiveLinkCameraControllerCustomization::HandleFilePathPickerFilePath

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.h, строка 41 · prototype

```
FString FLiveLinkCameraControllerCustomization::HandleFilePathPickerFilePath() const
```

Комментарий исходника

```
Callback for getting the selected path in the URL picker widget.
```

<a id="sym-885774"></a>

## FLiveLinkCameraControllerCustomization::HandleFilePathPickerFileTypeFilter

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.h, строка 44 · prototype

```
FString FLiveLinkCameraControllerCustomization::HandleFilePathPickerFileTypeFilter() const
```

Комментарий исходника

```
Callback for getting the file type filter for the URL picker.
```

<a id="sym-885775"></a>

## FLiveLinkCameraControllerCustomization::HandleFilePathPickerPathPicked

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.h, строка 47 · prototype

```
void FLiveLinkCameraControllerCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

Комментарий исходника

```
Callback for picking a path in the URL picker.
```

<a id="sym-885776"></a>

## FLiveLinkCameraControllerCustomization::HandleEncoderMappingWarningIconVisibility

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraControllerCustomization.h, строка 50 · prototype

```
EVisibility FLiveLinkCameraControllerCustomization::HandleEncoderMappingWarningIconVisibility() const
```

Комментарий исходника

```
Callback for getting the visibility of warning icon for invalid encoder mapping
```

<a id="sym-885777"></a>

## LLM_DEFINE_TAG

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.cpp, строка 10 · prototype

```
LLM_DEFINE_TAG(LiveLink_LiveLinkCameraEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-885778"></a>

## FLiveLinkCameraEditorModule::StartupModule

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.cpp, строка 12 · function

```
void FLiveLinkCameraEditorModule::StartupModule()
```

Передаёт управление RegisterCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает RegisterCustomizations()
```

<a id="sym-885779"></a>

## FLiveLinkCameraEditorModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.cpp, строка 17 · function

```
void FLiveLinkCameraEditorModule::ShutdownModule()
```

Передаёт управление UnregisterCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UnregisterCustomizations()
```

<a id="sym-885780"></a>

## FLiveLinkCameraEditorModule::RegisterCustomizations

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.cpp, строка 22 · function

```
void FLiveLinkCameraEditorModule::RegisterCustomizations()
```

AST · строки 22–28

```
24 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkCameraEditor)
26 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkCameraController::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkCameraControllerCustomization::MakeInstance))
```

<a id="sym-885781"></a>

## FLiveLinkCameraEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.cpp, строка 30 · function

```
void FLiveLinkCameraEditorModule::UnregisterCustomizations()
```

AST · строки 30–42

```
32 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkCameraEditor)
34 Если (UObjectInitialized() && !IsEngineExitRequested())
36   Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor");
37   Если (PropertyEditorModule)
39     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkCameraController::StaticClass()->GetFName())
```

<a id="sym-885782"></a>

## FLiveLinkCameraEditorModule::StartupModule

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.h, строка 13 · prototype

```
void FLiveLinkCameraEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885778)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-885783"></a>

## FLiveLinkCameraEditorModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.h, строка 14 · prototype

```
void FLiveLinkCameraEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885779)

<a id="sym-885784"></a>

## FLiveLinkCameraEditorModule::RegisterCustomizations

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.h, строка 18 · prototype

```
void FLiveLinkCameraEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0886.md#sym-885780)

<a id="sym-885785"></a>

## FLiveLinkCameraEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/Private/LiveLinkCameraEditorModule.h, строка 19 · prototype

```
void FLiveLinkCameraEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0886.md#sym-885781)

<a id="sym-885786"></a>

## FLiveLinkCameraControllerTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.cpp, строка 9 · function

```
TSharedRef<ISequencerTrackEditor> FLiveLinkCameraControllerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 9–12

```
11 Возвращает MakeShared<FLiveLinkCameraControllerTrackEditor>(InSequencer)
```

<a id="sym-885787"></a>

## FLiveLinkCameraControllerTrackEditor::GetDisplayName

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.cpp, строка 14 · function

```
FText FLiveLinkCameraControllerTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LiveLinkCameraControllerTrackEditor_DisplayName", "Live Link Camera Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("LiveLinkCameraControllerTrackEditor_DisplayName", "Live Link Camera Controller")
```

<a id="sym-885788"></a>

## FLiveLinkCameraControllerTrackEditor::SupportsSequence

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.cpp, строка 19 · function

```
bool FLiveLinkCameraControllerTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 19–29

```
21 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneLiveLinkCameraControllerTrack::StaticClass()) : ETrackSupport::Default;
23 Если (TrackSupported == ETrackSupport::NotSupported)
25   Возвращает false
28 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-885789"></a>

## FLiveLinkCameraControllerTrackEditor::SupportsType

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.cpp, строка 31 · function

```
bool FLiveLinkCameraControllerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 31–34

```
33 Возвращает (Type == UMovieSceneLiveLinkCameraControllerTrack::StaticClass())
```

<a id="sym-885790"></a>

## FLiveLinkCameraControllerTrackEditor::FLiveLinkCameraControllerTrackEditor

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.h, строка 13 · function

```
FLiveLinkCameraControllerTrackEditor::FLiveLinkCameraControllerTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 13–16

```
14 Инициализирует — : FKeyframeTrackEditor<UMovieSceneLiveLinkCameraControllerTrack>(InSequencer)
15 Пустое тело функции.
```

<a id="sym-885791"></a>

## FLiveLinkCameraControllerTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.h, строка 24 · prototype

```
TSharedRef<ISequencerTrackEditor> FLiveLinkCameraControllerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0886.md#sym-885786)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-885792"></a>

## FLiveLinkCameraControllerTrackEditor::GetDisplayName

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.h, строка 29 · prototype

```
FText FLiveLinkCameraControllerTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885787)

Комментарий исходника

```
~ Begin ISequencerTrackEditor interface
```

<a id="sym-885793"></a>

## FLiveLinkCameraControllerTrackEditor::SupportsSequence

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.h, строка 30 · prototype

```
bool FLiveLinkCameraControllerTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885788)

<a id="sym-885794"></a>

## FLiveLinkCameraControllerTrackEditor::SupportsType

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraControllerTrackEditor.h, строка 31 · prototype

```
bool FLiveLinkCameraControllerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885789)

<a id="sym-885795"></a>

## LLM_DEFINE_TAG

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraRecording.cpp, строка 7 · prototype

```
LLM_DEFINE_TAG(LiveLinkCamera_LiveLinkCameraRecording)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-885796"></a>

## FLiveLinkCameraRecordingModule::StartupModule

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraRecording.cpp, строка 13 · function

```
void FLiveLinkCameraRecordingModule::StartupModule()
```

AST · строки 13–19

```
15 Вызывает LLM_SCOPE_BYTAG(LiveLinkCamera_LiveLinkCameraRecording)
17 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
18 Записывает в CreateLiveLinkCameraControllerTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FLiveLinkCameraControllerTrackEditor::CreateTrackEditor))
```

<a id="sym-885797"></a>

## FLiveLinkCameraRecordingModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraRecording.cpp, строка 21 · function

```
void FLiveLinkCameraRecordingModule::ShutdownModule()
```

AST · строки 21–30

```
23 Вызывает LLM_SCOPE_BYTAG(LiveLinkCamera_LiveLinkCameraRecording)
25 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
26 Если (SequencerModule != nullptr)
28   Вызывает SequencerModule->UnRegisterTrackEditor(CreateLiveLinkCameraControllerTrackEditorHandle)
```

<a id="sym-885798"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/LiveLinkCameraRecording.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FLiveLinkCameraRecordingModule,LiveLinkCameraRecording)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-885799"></a>

## UMovieSceneLiveLinkCameraControllerSection::Initialize

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerSection.cpp, строка 12 · function

```
void UMovieSceneLiveLinkCameraControllerSection::Initialize(ULiveLinkControllerBase * InLiveLinkController)
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-885800"></a>

## UMovieSceneLiveLinkCameraControllerSection::Update

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerSection.cpp, строка 16 · function

```
void UMovieSceneLiveLinkCameraControllerSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 16–48

```
18 Если (!CachedLensFile || !bApplyNodalOffsetFromCachedLensFile)
20   Завершает вызов без значения
23 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = SharedPlaybackState->FindBoundObjects(Params.ObjectBindingID, Params.SequenceID);
24 Перебор — for (TWeakObjectPtr<>& BoundObject : BoundObjects)
26   Если (ULiveLinkComponentController* LiveLinkComponent = Cast<ULiveLinkComponentController>(BoundObject.Get()))
29     Если (TObjectPtr<ULiveLinkControllerBase>* Controller = LiveLinkComponent->ControllerMap.Find(ULiveLinkCameraRole::StaticClass()))
31       Если (ULiveLinkCameraController* CameraController = Cast<ULiveLinkCameraController>(*Controller))
33         Объявляет — UActorComponent* CurrentComponentToControl = CameraController->GetAttachedComponent();
34         Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(CurrentComponentToControl))
36           Объявляет — const FLensFileEvalData& LensFileEvalData = CameraController->GetLensFileEvalDataRef();
38           Объявляет — FNodalPointOffset Offset;
39           Вызывает CachedLensFile->EvaluateNodalPointOffset(LensFileEvalData.Input.Focus, LensFileEvalData.Input.Zoom, Offset)
41           Вызывает CineCameraComponent->AddLocalOffset(Offset.LocationOffset)
42           Вызывает CineCameraComponent->AddLocalRotation(Offset.RotationOffset)
```

<a id="sym-885801"></a>

## UMovieSceneLiveLinkCameraControllerSection::UMovieSceneLiveLinkCameraControllerSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerSection.h, строка 23 · function

```
UMovieSceneLiveLinkCameraControllerSection::UMovieSceneLiveLinkCameraControllerSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–27

```
24 Инициализирует — : UMovieSceneHookSection(ObjectInitializer)
26 Записывает в bRequiresRangedHook значение true
```

<a id="sym-885802"></a>

## UMovieSceneLiveLinkCameraControllerSection::Initialize

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerSection.h, строка 30 · prototype

```
void UMovieSceneLiveLinkCameraControllerSection::Initialize(ULiveLinkControllerBase * InLiveLinkController)
```

[Разбор связанной реализации](symbols-0886.md#sym-885799)

Комментарий исходника

```
Initialize the movie scene section with the LiveLink controller whose properties it will record
```

<a id="sym-885803"></a>

## UMovieSceneLiveLinkCameraControllerSection::Update

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerSection.h, строка 33 · prototype

```
void UMovieSceneLiveLinkCameraControllerSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885800)

Комментарий исходника

```
~ Begin UMovieSceneHookSection interface
```

<a id="sym-885804"></a>

## UMovieSceneLiveLinkCameraControllerTrack::SupportsType

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 10 · function

```
bool UMovieSceneLiveLinkCameraControllerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 10–13

```
12 Возвращает SectionClass == UMovieSceneLiveLinkCameraControllerSection::StaticClass()
```

<a id="sym-885805"></a>

## UMovieSceneLiveLinkCameraControllerTrack::CreateNewSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 15 · function

```
UMovieSceneSection * UMovieSceneLiveLinkCameraControllerTrack::CreateNewSection()
```

AST · строки 15–18

```
17 Возвращает NewObject<UMovieSceneSection>(this, UMovieSceneLiveLinkCameraControllerSection::StaticClass(), NAME_None, RF_Transactional)
```

<a id="sym-885806"></a>

## UMovieSceneLiveLinkCameraControllerTrack::GetDisplayName

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 21 · function

```
FText UMovieSceneLiveLinkCameraControllerTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LiveLinkCameraControllerTrackDisplayName", "LiveLinkCameraController". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("LiveLinkCameraControllerTrackDisplayName", "LiveLinkCameraController")
```

<a id="sym-885807"></a>

## UMovieSceneLiveLinkCameraControllerTrack::AddSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 27 · function

```
void UMovieSceneLiveLinkCameraControllerTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Sections.Add(&Section)
```

<a id="sym-885808"></a>

## UMovieSceneLiveLinkCameraControllerTrack::GetAllSections

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 32 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneLiveLinkCameraControllerTrack::GetAllSections() const
```

Границы Ctags · строки 32–35

```
34 Возвращает Sections
```

<a id="sym-885809"></a>

## UMovieSceneLiveLinkCameraControllerTrack::HasSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 37 · function

```
bool UMovieSceneLiveLinkCameraControllerTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Sections.Contains(&Section)
```

<a id="sym-885810"></a>

## UMovieSceneLiveLinkCameraControllerTrack::IsEmpty

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 42 · function

```
bool UMovieSceneLiveLinkCameraControllerTrack::IsEmpty() const
```

AST · строки 42–45

```
44 Возвращает Sections.Num() != 0
```

<a id="sym-885811"></a>

## UMovieSceneLiveLinkCameraControllerTrack::RemoveAllAnimationData

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 47 · function

```
void UMovieSceneLiveLinkCameraControllerTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Sections.Empty()
```

<a id="sym-885812"></a>

## UMovieSceneLiveLinkCameraControllerTrack::RemoveSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 52 · function

```
void UMovieSceneLiveLinkCameraControllerTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Sections.Remove(&Section)
```

<a id="sym-885813"></a>

## UMovieSceneLiveLinkCameraControllerTrack::RemoveSectionAt

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.cpp, строка 57 · function

```
void UMovieSceneLiveLinkCameraControllerTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-885814"></a>

## UMovieSceneLiveLinkCameraControllerTrack::AddSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 18 · prototype

```
void UMovieSceneLiveLinkCameraControllerTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0886.md#sym-885807)

Комментарий исходника

```
~ Begin UMovieSceneTrack interface
```

<a id="sym-885815"></a>

## UMovieSceneLiveLinkCameraControllerTrack::GetAllSections

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 19 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneLiveLinkCameraControllerTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885808)

<a id="sym-885816"></a>

## UMovieSceneLiveLinkCameraControllerTrack::HasSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 20 · prototype

```
bool UMovieSceneLiveLinkCameraControllerTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885809)

<a id="sym-885817"></a>

## UMovieSceneLiveLinkCameraControllerTrack::IsEmpty

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 21 · prototype

```
bool UMovieSceneLiveLinkCameraControllerTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885810)

<a id="sym-885818"></a>

## UMovieSceneLiveLinkCameraControllerTrack::RemoveAllAnimationData

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 22 · prototype

```
void UMovieSceneLiveLinkCameraControllerTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0886.md#sym-885811)

<a id="sym-885819"></a>

## UMovieSceneLiveLinkCameraControllerTrack::RemoveSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 23 · prototype

```
void UMovieSceneLiveLinkCameraControllerTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0886.md#sym-885812)

<a id="sym-885820"></a>

## UMovieSceneLiveLinkCameraControllerTrack::RemoveSectionAt

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 24 · prototype

```
void UMovieSceneLiveLinkCameraControllerTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0886.md#sym-885813)

<a id="sym-885821"></a>

## UMovieSceneLiveLinkCameraControllerTrack::SupportsType

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 26 · prototype

```
bool UMovieSceneLiveLinkCameraControllerTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885804)

<a id="sym-885822"></a>

## UMovieSceneLiveLinkCameraControllerTrack::CreateNewSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 27 · prototype

```
UMovieSceneSection * UMovieSceneLiveLinkCameraControllerTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0886.md#sym-885805)

<a id="sym-885823"></a>

## UMovieSceneLiveLinkCameraControllerTrack::GetDisplayName

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrack.h, строка 30 · prototype

```
FText UMovieSceneLiveLinkCameraControllerTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885806)

<a id="sym-885824"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::IsLiveLinkControllerSupported

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.cpp, строка 10 · function

```
bool UMovieSceneLiveLinkCameraControllerTrackRecorder::IsLiveLinkControllerSupported(const TSubclassOf<ULiveLinkControllerBase> & ControllerToSupport) const
```

AST · строки 10–13

```
12 Возвращает ControllerToSupport == ULiveLinkCameraController::StaticClass()
```

<a id="sym-885825"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.cpp, строка 15 · function

```
void UMovieSceneLiveLinkCameraControllerTrackRecorder::CreateTrackImpl()
```

AST · строки 15–38

```
17 Объявляет — UMovieSceneLiveLinkCameraControllerTrack* LiveLinkControllerTrack = MovieScene->FindTrack<UMovieSceneLiveLinkCameraControllerTrack>(ObjectGuid);
18 Если (!LiveLinkControllerTrack)
20   Записывает в LiveLinkControllerTrack значение MovieScene->AddTrack<UMovieSceneLiveLinkCameraControllerTrack>(ObjectGuid)
22 Иначе
24   Вызывает LiveLinkControllerTrack->RemoveAllAnimationData()
27 Если (LiveLinkControllerTrack)
29   Записывает в MovieSceneSection значение Cast<UMovieSceneLiveLinkCameraControllerSection>(LiveLinkControllerTrack->CreateNewSection())
31   Если (MovieSceneSection.IsValid())
33     Вызывает LiveLinkControllerTrack->AddSection(*MovieSceneSection)
35     Вызывает MovieSceneSection->Initialize(LiveLinkControllerToRecord)
```

<a id="sym-885826"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.cpp, строка 40 · function

```
void UMovieSceneLiveLinkCameraControllerTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 40–48

```
42 Если (MovieSceneSection.IsValid())
44   Объявляет — FFrameRate TickResolution = MovieSceneSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
45   Объявляет — FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
46   Вызывает MovieSceneSection->SetEndFrame(CurrentFrame)
```

<a id="sym-885827"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::CreateTrackImpl

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.h, строка 19 · prototype

```
void UMovieSceneLiveLinkCameraControllerTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0886.md#sym-885825)

Комментарий исходника

```
~ Begin UMovieSceneTrackRecorder Interface
```

<a id="sym-885828"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.h, строка 20 · prototype

```
void UMovieSceneLiveLinkCameraControllerTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0886.md#sym-885826)

<a id="sym-885829"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.h, строка 21 · function

```
UMovieSceneSection * UMovieSceneLiveLinkCameraControllerTrackRecorder::GetMovieSceneSection() const
```

Возвращает результат MovieSceneSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает MovieSceneSection.Get()
```

<a id="sym-885830"></a>

## UMovieSceneLiveLinkCameraControllerTrackRecorder::IsLiveLinkControllerSupported

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/Private/MovieSceneLiveLinkCameraControllerTrackRecorder.h, строка 25 · prototype

```
bool UMovieSceneLiveLinkCameraControllerTrackRecorder::IsLiveLinkControllerSupported(const TSubclassOf<ULiveLinkControllerBase> & ControllerToSupport) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885824)

Комментарий исходника

```
~ Begin UMovieSceneLiveLinkControllerTrackRecorder Interface
```

<a id="sym-885831"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeD.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkFreeD)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-885832"></a>

## FLiveLinkFreeDModule::StartupModule

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeD.cpp, строка 9 · function

```
void FLiveLinkFreeDModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-885833"></a>

## FLiveLinkFreeDModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeD.cpp, строка 13 · function

```
void FLiveLinkFreeDModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-885834"></a>

## FLiveLinkFreeDSource::FLiveLinkFreeDSource

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 33 · function

```
FLiveLinkFreeDSource::FLiveLinkFreeDSource(const FLiveLinkFreeDConnectionSettings & ConnectionSettings)
```

AST · строки 33–64

```
34 Инициализирует — : Client(nullptr) , Stopping(false) , Thread(nullptr) , CustomSubjectName(ConnectionSettings.SubjectName)
39 Записывает в SourceStatus значение LOCTEXT("SourceStatus_NoData", "No data")
40 Записывает в SourceType значение LOCTEXT("SourceType_FreeD", "FreeD")
41 Записывает в SourceMachineName значение FText::Format(LOCTEXT("FreeDSourceMachineName", "{0}:{1}"), FText::FromString(ConnectionSettings.IPAddress), FText::AsNumber(ConnectionSettings.UDPPortNumber, &FNumberFormattingOptions::DefaultNoGrouping()))
43 Вызывает FIPv4Address::Parse(ConnectionSettings.IPAddress, DeviceEndpoint.Address)
44 Записывает в DeviceEndpoint.Port значение ConnectionSettings.UDPPortNumber
46 Записывает в Socket значение FUdpSocketBuilder(TEXT("FreeDListenerSocket")) .AsNonBlocking() .AsReusable() .BoundToEndpoint(DeviceEndpoint) .WithReceiveBufferSize(ReceiveBufferSize)
52 Если ((Socket != nullptr) && (Socket->GetSocketType() == SOCKTYPE_Datagram))
54   Вызывает ReceiveBuffer.SetNumUninitialized(ReceiveBufferSize)
55   Записывает в SocketSubsystem значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)
56   Записывает в DeferredStartDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveLinkFreeDSource::Start)
58   Вызывает UE_LOGF(LogLiveLinkFreeD, Log, "LiveLinkFreeDSource: Opened UDP socket with IP address %ls", *DeviceEndpoint.ToString())
60 Иначе
62   Вызывает UE_LOGF(LogLiveLinkFreeD, Error, "LiveLinkFreeDSource: Failed to open UDP socket with IP address %ls", *DeviceEndpoint.ToString())
```

<a id="sym-885835"></a>

## FLiveLinkFreeDSource::~FLiveLinkFreeDSource

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 66 · function

```
FLiveLinkFreeDSource::~FLiveLinkFreeDSource()
```

AST · строки 66–89

```
69 Если (DeferredStartDelegateHandle.IsValid())
71   Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
74 Вызывает Stop()
76 Если (Thread != nullptr)
78   Вызывает Thread->WaitForCompletion()
79   Операция — delete Thread
80   Записывает в Thread значение nullptr
83 Если (Socket != nullptr)
85   Вызывает Socket->Close()
86   Вызывает SocketSubsystem->DestroySocket(Socket)
87   Записывает в Socket значение nullptr
```

<a id="sym-885836"></a>

## FLiveLinkFreeDSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 91 · function

```
void FLiveLinkFreeDSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 91–95

```
93 Записывает в Client значение InClient
94 Записывает в SourceGuid значение InSourceGuid
```

<a id="sym-885837"></a>

## FLiveLinkFreeDSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 97 · function

```
void FLiveLinkFreeDSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 97–101

```
100 Записывает в SavedSourceSettings значение Cast<ULiveLinkFreeDSourceSettings>(Settings)
```

<a id="sym-885838"></a>

## FLiveLinkFreeDSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 103 · function

```
bool FLiveLinkFreeDSource::IsSourceStillValid() const
```

AST · строки 103–108

```
106 Объявляет — bool bIsSourceValid = !Stopping && (Thread != nullptr) && (Socket != nullptr);
107 Возвращает bIsSourceValid
```

<a id="sym-885839"></a>

## FLiveLinkFreeDSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 110 · function

```
bool FLiveLinkFreeDSource::RequestSourceShutdown()
```

AST · строки 110–115

```
112 Вызывает Stop()
114 Возвращает true
```

<a id="sym-885840"></a>

## FLiveLinkFreeDSource::OnSettingsChanged

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 129 · function

```
void FLiveLinkFreeDSource::OnSettingsChanged(ULiveLinkSourceSettings * Settings,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 129–226

```
131 Вызывает ILiveLinkSource::OnSettingsChanged(Settings, PropertyChangedEvent)
133 Объявляет — FProperty* MemberProperty = PropertyChangedEvent.MemberProperty;
134 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
135 Если (Property && MemberProperty && (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive))
137   Объявляет — ULiveLinkFreeDSourceSettings* SourceSettings = Cast<ULiveLinkFreeDSourceSettings>(Settings);
138   Если (SavedSourceSettings != SourceSettings)
140     Вызывает UE_LOGF(LogLiveLinkFreeD, Error, "LiveLinkFreeDSource: OnSettingsChanged pointers don't match - this should never happen!")
141     Завершает вызов без значения
144   Если (SourceSettings != nullptr)
146     Объявляет — static FName NAME_DefaultConfig = GET_MEMBER_NAME_CHECKED(ULiveLinkFreeDSourceSettings, DefaultConfig);
147     Объявляет — static FName NAME_FocusDistanceEncoderData = GET_MEMBER_NAME_CHECKED(ULiveLinkFreeDSourceSettings, FocusDistanceEncoderData);
148     Объявляет — static FName NAME_FocalLengthEncoderData = GET_MEMBER_NAME_CHECKED(ULiveLinkFreeDSourceSettings, FocalLengthEncoderData);
149     Объявляет — static FName NAME_UserDefinedEncoderData = GET_MEMBER_NAME_CHECKED(ULiveLinkFreeDSourceSettings, UserDefinedEncoderData);
150     Объявляет — const FName PropertyName = Property->GetFName();
151     Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
153     Объявляет — bool bFocusDistanceEncoderDataChanged = false;
154     Объявляет — bool bFocalLengthEncoderDataChanged = false;
155     Объявляет — bool bUserDefinedEncoderDataChanged = false;
157     Если (PropertyName == NAME_DefaultConfig)
159       Выбор ветви — switch (SourceSettings->DefaultConfig)
161         Ветка EFreeDDefaultConfigs::Generic
161           Записывает в SourceSettings->FocusDistanceEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffff, 0x0000ffff })
162           Записывает в SourceSettings->FocalLengthEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffff, 0x0000ffff })
163           Записывает в SourceSettings->UserDefinedEncoderData значение FFreeDEncoderData({ false })
164           Выходит из ближайшего цикла или switch — break;
166         Ветка EFreeDDefaultConfigs::Panasonic
166           Записывает в SourceSettings->FocusDistanceEncoderData значение FFreeDEncoderData({ true, false, false, 0x0555, 0x0fff, 0x0000ffff })
167           Записывает в SourceSettings->FocalLengthEncoderData значение FFreeDEncoderData({ true, false, false, 0x0555, 0x0fff, 0x0000ffff })
168           Записывает в SourceSettings->UserDefinedEncoderData значение FFreeDEncoderData({ true, true, false, 0x0555, 0x0fff, 0x0000ffff })
169           Выходит из ближайшего цикла или switch — break;
171         Ветка EFreeDDefaultConfigs::Sony
171           Записывает в SourceSettings->FocusDistanceEncoderData значение FFreeDEncoderData({ true, true, false, 0, 0x007fffff, 0x00ffffff })
172           Записывает в SourceSettings->FocalLengthEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0x00ffffff, 0x00ffffff })
173           Записывает в SourceSettings->UserDefinedEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0x0fff, 0x00000fff })
174           Выходит из ближайшего цикла или switch — break;
176         Ветка EFreeDDefaultConfigs::Mosys
176           Записывает в SourceSettings->FocusDistanceEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffff, 0x0000ffff })
177           Записывает в SourceSettings->FocalLengthEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffff, 0x0000ffff })
178           Записывает в SourceSettings->UserDefinedEncoderData значение FFreeDEncoderData({ false })
179           Выходит из ближайшего цикла или switch — break;
181         Ветка EFreeDDefaultConfigs::Stype
181           Записывает в SourceSettings->FocusDistanceEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffffff, 0x00ffffff })
182           Записывает в SourceSettings->FocalLengthEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffffff, 0x00ffffff })
183           Записывает в SourceSettings->UserDefinedEncoderData значение FFreeDEncoderData({ false })
184           Выходит из ближайшего цикла или switch — break;
186         Ветка EFreeDDefaultConfigs::Ncam
186           Записывает в SourceSettings->FocusDistanceEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffffff, 0x00ffffff })
187           Записывает в SourceSettings->FocalLengthEncoderData значение FFreeDEncoderData({ true, false, false, 0, 0xffffff, 0x00ffffff })
188           Записывает в SourceSettings->UserDefinedEncoderData значение FFreeDEncoderData({ false })
189           Выходит из ближайшего цикла или switch — break;
192       Записывает в bFocusDistanceEncoderDataChanged значение true
193       Записывает в bFocalLengthEncoderDataChanged значение true
194       Записывает в bUserDefinedEncoderDataChanged значение true
197     Если (MemberPropertyName == NAME_FocusDistanceEncoderData)
199       Записывает в bFocusDistanceEncoderDataChanged значение true
201     Иначе
201       Если (MemberPropertyName == NAME_FocalLengthEncoderData)
203         Записывает в bFocalLengthEncoderDataChanged значение true
205       Иначе
205         Если (MemberPropertyName == NAME_UserDefinedEncoderData)
207           Записывает в bUserDefinedEncoderDataChanged значение true
210     Если (bFocusDistanceEncoderDataChanged)
212       Вызывает UpdateEncoderData(&SourceSettings->FocusDistanceEncoderData)
215     Если (bFocalLengthEncoderDataChanged)
217       Вызывает UpdateEncoderData(&SourceSettings->FocalLengthEncoderData)
220     Если (bUserDefinedEncoderDataChanged)
222       Вызывает UpdateEncoderData(&SourceSettings->UserDefinedEncoderData)
```

<a id="sym-885841"></a>

## FLiveLinkFreeDSource::UpdateEncoderData

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 228 · function

```
void FLiveLinkFreeDSource::UpdateEncoderData(FFreeDEncoderData * InEncoderData)
```

AST · строки 228–244

```
230 Если (InEncoderData->Min == InEncoderData->Max)
232   Вызывает UE_LOGF(LogLiveLinkFreeD, Error, "LiveLinkFreeDSource: EncoderData Min/Max values can't be equal (you may need to rack your encoder) - incoming data may be invalid!")
236 Если (!InEncoderData->bUseManualRange)
238   Записывает в InEncoderData->Min значение InEncoderData->MaskBits
239   Записывает в InEncoderData->Max значение 0
243 Вызывает EncounteredSubjects.Remove(FName(CameraSubjectName))
```

<a id="sym-885842"></a>

## FLiveLinkFreeDSource::Start

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 247 · function

```
void FLiveLinkFreeDSource::Start()
```

AST · строки 247–260

```
249 Вызывает check(DeferredStartDelegateHandle.IsValid())
251 Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
252 Вызывает DeferredStartDelegateHandle.Reset()
254 Записывает в SourceStatus значение LOCTEXT("SourceStatus_Receiving", "Receiving")
256 Записывает в ThreadName значение "LiveLinkFreeD Receiver "
257 Вызывает ThreadName.AppendInt(FAsyncThreadIndex::GetNext())
259 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-885843"></a>

## FLiveLinkFreeDSource::Stop

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 262 · function

```
void FLiveLinkFreeDSource::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–265

```
264 Записывает в Stopping значение true
```

<a id="sym-885844"></a>

## FLiveLinkFreeDSource::Run

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 267 · function

```
uint32 FLiveLinkFreeDSource::Run()
```

AST · строки 267–369

```
270 Объявляет — const FTimespan SocketTimeout(FTimespan::FromMilliseconds(10));
272 Цикл с условием — while (!Stopping)
274   Если (Socket && Socket->Wait(ESocketWaitConditions::WaitForRead, SocketTimeout))
276     Объявляет — uint32 PendingDataSize = 0;
277     Цикл с условием — while (Socket && Socket->HasPendingData(PendingDataSize))
279       Объявляет — int32 ReceivedDataSize = 0;
280       Если (Socket && Socket->Recv(ReceiveBuffer.GetData(), ReceiveBufferSize, ReceivedDataSize))
282         Если (ReceivedDataSize > 0)
284           Если (SavedSourceSettings == nullptr)
286             Вызывает UE_LOGF(LogLiveLinkFreeD, Error, "LiveLinkFreeDSource: Received a packet, but we don't have a valid SavedSourceSettings!")
288           Иначе
288             Если (ReceiveBuffer[FreeDPacketDefinition::PacketType] == FreeDPacketDefinition::PacketTypeD1)
291               Объявляет — uint8 CameraId = ReceiveBuffer[FreeDPacketDefinition::CameraID];
292               Объявляет — FRotator Orientation;
293               Записывает в Orientation.Yaw значение Decode_Signed_8_15(&ReceiveBuffer[FreeDPacketDefinition::Yaw])
294               Записывает в Orientation.Pitch значение Decode_Signed_8_15(&ReceiveBuffer[FreeDPacketDefinition::Pitch])
295               Записывает в Orientation.Roll значение Decode_Signed_8_15(&ReceiveBuffer[FreeDPacketDefinition::Roll])
298               Объявляет — FVector Position;
299               Записывает в Position.X значение Decode_Signed_17_6(&ReceiveBuffer[FreeDPacketDefinition::Y])
300               Записывает в Position.Y значение Decode_Signed_17_6(&ReceiveBuffer[FreeDPacketDefinition::X])
301               Записывает в Position.Z значение Decode_Signed_17_6(&ReceiveBuffer[FreeDPacketDefinition::Z])
303               Объявляет — int32 FocalLengthInt = Decode_Unsigned_24(&ReceiveBuffer[FreeDPacketDefinition::FocalLength]);
304               Объявляет — int32 FocusDistanceInt = Decode_Unsigned_24(&ReceiveBuffer[FreeDPacketDefinition::FocusDistance]);
305               Объявляет — int32 UserDefinedDataInt = Decode_Unsigned_16(&ReceiveBuffer[FreeDPacketDefinition::UserDefined]);
307               Объявляет — float FocalLength = ProcessEncoderData(SavedSourceSettings->FocalLengthEncoderData, FocalLengthInt);
308               Объявляет — float FocusDistance = ProcessEncoderData(SavedSourceSettings->FocusDistanceEncoderData, FocusDistanceInt);
309               Объявляет — float UserDefinedData = ProcessEncoderData(SavedSourceSettings->UserDefinedEncoderData, UserDefinedDataInt);
311               Объявляет — uint8 Checksum = CalculateChecksum(&ReceiveBuffer[FreeDPacketDefinition::PacketType], ReceivedDataSize - 1);
312               Если (Checksum != ReceiveBuffer[FreeDPacketDefinition::Checksum])
314                 Вызывает UE_LOGF(LogLiveLinkFreeD, Warning, "LiveLinkFreeDSource: Received packet checksum error - received 0x%02x, calculated 0x%02x", ReceiveBuffer[FreeDPacketDefinition::Checksum], Checksum)
317               Если (ReceivedDataSize != FreeDPacketDefinition::PacketSizeD1)
319                 Вызывает UE_LOGF(LogLiveLinkFreeD, Warning, "LiveLinkFreeDSource: Received packet length mismatch - received 0x%02x, calculated 0x%02x", ReceivedDataSize, FreeDPacketDefinition::PacketSizeD1)
322               Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkCameraFrameData::StaticStruct());
323               Объявляет — FLiveLinkCameraFrameData* CameraFrameData = FrameData.Cast<FLiveLinkCameraFrameData>();
324               Записывает в CameraFrameData->Transform значение FTransform(Orientation, Position)
326               Если (SavedSourceSettings->bSendExtraMetaData)
328                 Вызывает CameraFrameData->MetaData.StringMetaData.Add(FName(TEXT("CameraId")), FString::Printf(TEXT("%d"), CameraId))
329                 Вызывает CameraFrameData->MetaData.StringMetaData.Add(FName(TEXT("FrameCounter")), FString::Printf(TEXT("%d"), FrameCounter))
332               Если (SavedSourceSettings->FocalLengthEncoderData.bIsValid)
334                 Записывает в CameraFrameData->FocalLength значение FocalLength
336               Если (SavedSourceSettings->FocusDistanceEncoderData.bIsValid)
338                 Записывает в CameraFrameData->FocusDistance значение FocusDistance
340               Если (SavedSourceSettings->UserDefinedEncoderData.bIsValid)
342                 Записывает в CameraFrameData->Aperture значение UserDefinedData
345               Если (CustomSubjectName.IsEmpty())
347                 Записывает в CameraSubjectName значение FString::Printf(TEXT("Camera %d"), CameraId)
349               Иначе
351                 Записывает в CameraSubjectName значение CustomSubjectName
354               Вызывает Send(&FrameData, FName(CameraSubjectName))
356               Операция — FrameCounter++
358             Иначе
360               Вызывает UE_LOGF(LogLiveLinkFreeD, Warning, "LiveLinkFreeDSource: Unsupported FreeD message type 0x%02x", ReceiveBuffer[FreeDPacketDefinition::PacketType])
368 Возвращает 0
```

<a id="sym-885845"></a>

## FLiveLinkFreeDSource::Send

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 371 · function

```
void FLiveLinkFreeDSource::Send(FLiveLinkFrameDataStruct * FrameDataToSend,FName SubjectName)
```

AST · строки 371–391

```
373 Если (Stopping || (Client == nullptr))
375   Завершает вызов без значения
378 Если (!EncounteredSubjects.Contains(SubjectName))
380   Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkCameraStaticData::StaticStruct());
382   Объявляет — FLiveLinkCameraStaticData& CameraData = *StaticData.Cast<FLiveLinkCameraStaticData>();
383   Записывает в CameraData.bIsFocusDistanceSupported значение SavedSourceSettings->FocusDistanceEncoderData.bIsValid
384   Записывает в CameraData.bIsFocalLengthSupported значение SavedSourceSettings->FocalLengthEncoderData.bIsValid
385   Записывает в CameraData.bIsApertureSupported значение SavedSourceSettings->UserDefinedEncoderData.bIsValid
386   Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, SubjectName }, ULiveLinkCameraRole::StaticClass(), MoveTemp(StaticData))
387   Вызывает EncounteredSubjects.Add(SubjectName)
390 Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, SubjectName }, MoveTemp(*FrameDataToSend))
```

<a id="sym-885846"></a>

## FLiveLinkFreeDSource::ProcessEncoderData

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 393 · function

```
float FLiveLinkFreeDSource::ProcessEncoderData(FFreeDEncoderData & EncoderData,int32 RawEncoderValueInt)
```

AST · строки 393–426

```
395 Объявляет — float FinalEncoderValue = 0.0f;
397 Если (EncoderData.bIsValid)
399   Обновляет RawEncoderValueInt операцией &= с EncoderData.MaskBits
402   Если (!EncoderData.bUseManualRange)
404     Если (RawEncoderValueInt < EncoderData.Min)
406       Записывает в EncoderData.Min значение RawEncoderValueInt
408     Если (RawEncoderValueInt > EncoderData.Max)
410       Записывает в EncoderData.Max значение RawEncoderValueInt
414   Объявляет — int32 Delta = EncoderData.Max - EncoderData.Min;
415   Если (Delta != 0)
417     Записывает в FinalEncoderValue значение FMath::Clamp((float)(RawEncoderValueInt - EncoderData.Min) / (float)Delta, 0.0f, 1.0f)
418     Если (EncoderData.bInvertEncoder)
420       Записывает в FinalEncoderValue значение 1.0f - FinalEncoderValue
425 Возвращает FinalEncoderValue
```

<a id="sym-885847"></a>

## FLiveLinkFreeDSource::Decode_Signed_8_15

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 428 · function

```
float FLiveLinkFreeDSource::Decode_Signed_8_15(uint8 * InBytes)
```

AST · строки 428–436

```
430 Объявляет — int32 ret = (*InBytes << 16) | (*(InBytes + 1) << 8) | *(InBytes + 2);
431 Если (*InBytes & 0x80)
433   Обновляет ret операцией -= с 0x00ffffff
435 Возвращает (float)ret / 32768.0f
```

<a id="sym-885848"></a>

## FLiveLinkFreeDSource::Decode_Signed_17_6

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 438 · function

```
float FLiveLinkFreeDSource::Decode_Signed_17_6(uint8 * InBytes)
```

AST · строки 438–446

```
440 Объявляет — int32 ret = (*InBytes << 16) | (*(InBytes + 1) << 8) | *(InBytes + 2);
441 Если (*InBytes & 0x80)
443   Обновляет ret операцией -= с 0x00ffffff
445 Возвращает (float)ret / 640.0f
```

<a id="sym-885849"></a>

## FLiveLinkFreeDSource::Decode_Unsigned_24

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 448 · function

```
uint32 FLiveLinkFreeDSource::Decode_Unsigned_24(uint8 * InBytes)
```

AST · строки 448–452

```
450 Объявляет — uint32 ret = (*InBytes << 16) | (*(InBytes + 1) << 8) | *(InBytes + 2);
451 Возвращает ret
```

<a id="sym-885850"></a>

## FLiveLinkFreeDSource::Decode_Unsigned_16

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 454 · function

```
uint16 FLiveLinkFreeDSource::Decode_Unsigned_16(uint8 * InBytes)
```

AST · строки 454–458

```
456 Объявляет — uint16 ret = (*InBytes << 8) | *(InBytes + 1);
457 Возвращает ret
```

<a id="sym-885851"></a>

## FLiveLinkFreeDSource::CalculateChecksum

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSource.cpp, строка 460 · function

```
uint8 FLiveLinkFreeDSource::CalculateChecksum(uint8 * InBytes,uint32 Size)
```

AST · строки 460–468

```
462 Объявляет — uint8 sum = 0x40;
463 Цикл — for (uint32 i = 0; i < Size; i++)
465   Обновляет sum операцией -= с *(InBytes + i)
467 Возвращает sum
```

<a id="sym-885852"></a>

## ULiveLinkFreeDSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSourceFactory.cpp, строка 10 · function

```
FText ULiveLinkFreeDSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "LiveLinkFreeD Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("SourceDisplayName", "LiveLinkFreeD Source")
```

<a id="sym-885853"></a>

## ULiveLinkFreeDSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSourceFactory.cpp, строка 15 · function

```
FText ULiveLinkFreeDSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Allows creation of multiple LiveLink sources using the FreeD tracking system". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("SourceTooltip", "Allows creation of multiple LiveLink sources using the FreeD tracking system")
```

<a id="sym-885854"></a>

## ULiveLinkFreeDSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSourceFactory.cpp, строка 20 · function

```
TSharedPtr<SWidget> ULiveLinkFreeDSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 20–24

```
22 Возвращает SNew(SLiveLinkFreeDSourceFactory) .OnConnectionSettingsAccepted(FOnLiveLinkFreeDConnectionSettingsAccepted::CreateUObject(this, &ULiveLinkFreeDSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated))
```

<a id="sym-885855"></a>

## ULiveLinkFreeDSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSourceFactory.cpp, строка 26 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkFreeDSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 26–34

```
28 Объявляет — FLiveLinkFreeDConnectionSettings ConnectionSettings;
29 Если (!ConnectionString.IsEmpty())
31   Вызывает FLiveLinkFreeDConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("ULiveLinkFreeDSourceFactory"))
33 Возвращает MakeShared<FLiveLinkFreeDSource>(ConnectionSettings)
```

<a id="sym-885856"></a>

## ULiveLinkFreeDSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/LiveLinkFreeDSourceFactory.cpp, строка 36 · function

```
void ULiveLinkFreeDSourceFactory::CreateSourceFromSettings(FLiveLinkFreeDConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 36–43

```
38 Объявляет — FString ConnectionString;
39 Вызывает FLiveLinkFreeDConnectionSettings::StaticStruct()->ExportText(ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
41 Объявляет — TSharedPtr<FLiveLinkFreeDSource> SharedPtr = MakeShared<FLiveLinkFreeDSource>(InConnectionSettings);
42 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-885857"></a>

## SLiveLinkFreeDSourceFactory::Construct

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/SLiveLinkFreeDSourceFactory.cpp, строка 17 · function

```
void SLiveLinkFreeDSourceFactory::Construct(const FArguments & Args)
```

AST · строки 17–51

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
22   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
23   Объявляет — FDetailsViewArgs DetailArgs;
24   Записывает в DetailArgs.bAllowSearch значение false
25   Записывает в DetailArgs.bShowScrollBar значение false
27   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
29   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FLiveLinkFreeDConnectionSettings::StaticStruct())
30   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
31   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
33   Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SLiveLinkFreeDSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-885858"></a>

## SLiveLinkFreeDSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/SLiveLinkFreeDSourceFactory.cpp, строка 53 · function

```
FReply SLiveLinkFreeDSourceFactory::OnSettingsAccepted()
```

AST · строки 53–61

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
57   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
60 Возвращает FReply::Handled()
```

<a id="sym-885859"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/SLiveLinkFreeDSourceFactory.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkFreeDConnectionSettingsAccepted,FLiveLinkFreeDConnectionSettings)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkFreeDConnectionSettingsAccepted,FLiveLinkFreeDConnectionSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885860"></a>

## SLiveLinkFreeDSourceFactory::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/SLiveLinkFreeDSourceFactory.h, строка 21 · function

```
SLiveLinkFreeDSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkFreeDSourceFactory)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-885861"></a>

## SLiveLinkFreeDSourceFactory::SLATE_EVENT

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/SLiveLinkFreeDSourceFactory.h, строка 23 · prototype

```
SLiveLinkFreeDSourceFactory::SLATE_EVENT(FOnLiveLinkFreeDConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-885862"></a>

## SLiveLinkFreeDSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Private/SLiveLinkFreeDSourceFactory.h, строка 37 · prototype

```
FReply SLiveLinkFreeDSourceFactory::OnSettingsAccepted()
```

[Разбор связанной реализации](symbols-0886.md#sym-885858)

<a id="sym-885863"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeD.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkFreeD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-885864"></a>

## FLiveLinkFreeDModule::Get

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeD.h, строка 14 · function

```
FLiveLinkFreeDModule & FLiveLinkFreeDModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::Get().LoadModuleChecked<FLiveLinkFreeDModule>(TEXT("LiveLinkFreeD"))
```

<a id="sym-885865"></a>

## FLiveLinkFreeDModule::StartupModule

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeD.h, строка 20 · prototype

```
void FLiveLinkFreeDModule::StartupModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885832)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-885866"></a>

## FLiveLinkFreeDModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeD.h, строка 21 · prototype

```
void FLiveLinkFreeDModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885833)

<a id="sym-885867"></a>

## FLiveLinkFreeDSource::FLiveLinkFreeDSource

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 30 · prototype

```
FLiveLinkFreeDSource::FLiveLinkFreeDSource(const FLiveLinkFreeDConnectionSettings & ConnectionSettings)
```

[Разбор связанной реализации](symbols-0886.md#sym-885834)

<a id="sym-885868"></a>

## FLiveLinkFreeDSource::~FLiveLinkFreeDSource

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 32 · prototype

```
FLiveLinkFreeDSource::~FLiveLinkFreeDSource()
```

[Разбор связанной реализации](symbols-0886.md#sym-885835)

<a id="sym-885869"></a>

## FLiveLinkFreeDSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 36 · prototype

```
void FLiveLinkFreeDSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0886.md#sym-885836)

<a id="sym-885870"></a>

## FLiveLinkFreeDSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 37 · prototype

```
void FLiveLinkFreeDSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0886.md#sym-885837)

<a id="sym-885871"></a>

## FLiveLinkFreeDSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 39 · prototype

```
bool FLiveLinkFreeDSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885838)

<a id="sym-885872"></a>

## FLiveLinkFreeDSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 41 · prototype

```
bool FLiveLinkFreeDSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0886.md#sym-885839)

<a id="sym-885873"></a>

## FLiveLinkFreeDSource::GetSourceType

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 43 · function

```
FText FLiveLinkFreeDSource::GetSourceType() const
```

AST · строки 43–43

```
43 Возвращает SourceType
```

<a id="sym-885874"></a>

## FLiveLinkFreeDSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 44 · function

```
FText FLiveLinkFreeDSource::GetSourceMachineName() const
```

AST · строки 44–44

```
44 Возвращает SourceMachineName
```

<a id="sym-885875"></a>

## FLiveLinkFreeDSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 45 · function

```
FText FLiveLinkFreeDSource::GetSourceStatus() const
```

AST · строки 45–45

```
45 Возвращает SourceStatus
```

<a id="sym-885876"></a>

## FLiveLinkFreeDSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 47 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkFreeDSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkFreeDSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает ULiveLinkFreeDSourceSettings::StaticClass()
```

<a id="sym-885877"></a>

## FLiveLinkFreeDSource::OnSettingsChanged

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 48 · prototype

```
void FLiveLinkFreeDSource::OnSettingsChanged(ULiveLinkSourceSettings * Settings,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885840)

<a id="sym-885878"></a>

## FLiveLinkFreeDSource::Init

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 54 · function

```
bool FLiveLinkFreeDSource::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-885879"></a>

## FLiveLinkFreeDSource::Run

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 55 · prototype

```
uint32 FLiveLinkFreeDSource::Run()
```

[Разбор связанной реализации](symbols-0886.md#sym-885844)

<a id="sym-885880"></a>

## FLiveLinkFreeDSource::Start

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 56 · prototype

```
void FLiveLinkFreeDSource::Start()
```

[Разбор связанной реализации](symbols-0886.md#sym-885842)

<a id="sym-885881"></a>

## FLiveLinkFreeDSource::Stop

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 57 · prototype

```
void FLiveLinkFreeDSource::Stop()
```

[Разбор связанной реализации](symbols-0886.md#sym-885843)

<a id="sym-885882"></a>

## FLiveLinkFreeDSource::Exit

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 58 · function

```
void FLiveLinkFreeDSource::Exit()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-885883"></a>

## FLiveLinkFreeDSource::UpdateEncoderData

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 62 · prototype

```
void FLiveLinkFreeDSource::UpdateEncoderData(FFreeDEncoderData * InEncoderData)
```

[Разбор связанной реализации](symbols-0886.md#sym-885841)

<a id="sym-885884"></a>

## FLiveLinkFreeDSource::Send

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 63 · prototype

```
void FLiveLinkFreeDSource::Send(FLiveLinkFrameDataStruct * FrameDataToSend,FName SubjectName)
```

[Разбор связанной реализации](symbols-0886.md#sym-885845)

<a id="sym-885885"></a>

## FLiveLinkFreeDSource::ProcessEncoderData

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 64 · prototype

```
float FLiveLinkFreeDSource::ProcessEncoderData(FFreeDEncoderData & EncoderData,int32 RawEncoderValueInt)
```

[Разбор связанной реализации](symbols-0886.md#sym-885846)

<a id="sym-885886"></a>

## FLiveLinkFreeDSource::Decode_Signed_8_15

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 66 · prototype

```
float FLiveLinkFreeDSource::Decode_Signed_8_15(uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0886.md#sym-885847)

<a id="sym-885887"></a>

## FLiveLinkFreeDSource::Decode_Signed_17_6

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 67 · prototype

```
float FLiveLinkFreeDSource::Decode_Signed_17_6(uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0886.md#sym-885848)

<a id="sym-885888"></a>

## FLiveLinkFreeDSource::Decode_Unsigned_24

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 68 · prototype

```
uint32 FLiveLinkFreeDSource::Decode_Unsigned_24(uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0886.md#sym-885849)

<a id="sym-885889"></a>

## FLiveLinkFreeDSource::Decode_Unsigned_16

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 69 · prototype

```
uint16 FLiveLinkFreeDSource::Decode_Unsigned_16(uint8 * InBytes)
```

[Разбор связанной реализации](symbols-0886.md#sym-885850)

<a id="sym-885890"></a>

## FLiveLinkFreeDSource::CalculateChecksum

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSource.h, строка 70 · prototype

```
uint8 FLiveLinkFreeDSource::CalculateChecksum(uint8 * InBytes,uint32 Size)
```

[Разбор связанной реализации](symbols-0886.md#sym-885851)

<a id="sym-885891"></a>

## ULiveLinkFreeDSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSourceFactory.h, строка 15 · prototype

```
FText ULiveLinkFreeDSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885852)

<a id="sym-885892"></a>

## ULiveLinkFreeDSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSourceFactory.h, строка 16 · prototype

```
FText ULiveLinkFreeDSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885853)

<a id="sym-885893"></a>

## ULiveLinkFreeDSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSourceFactory.h, строка 18 · function

```
EMenuType ULiveLinkFreeDSourceFactory::GetMenuType() const
```

AST · строки 18–18

```
18 Возвращает EMenuType::SubPanel
```

<a id="sym-885894"></a>

## ULiveLinkFreeDSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSourceFactory.h, строка 19 · prototype

```
TSharedPtr<SWidget> ULiveLinkFreeDSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885854)

<a id="sym-885895"></a>

## ULiveLinkFreeDSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSourceFactory.h, строка 20 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkFreeDSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885855)

<a id="sym-885896"></a>

## ULiveLinkFreeDSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/Public/LiveLinkFreeDSourceFactory.h, строка 23 · prototype

```
void ULiveLinkFreeDSourceFactory::CreateSourceFromSettings(FLiveLinkFreeDConnectionSettings ConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885856)

<a id="sym-885897"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDevice.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkInputDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-885898"></a>

## FLiveLinkInputDeviceModule::StartupModule

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDevice.cpp, строка 9 · function

```
void FLiveLinkInputDeviceModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-885899"></a>

## FLiveLinkInputDeviceModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDevice.cpp, строка 13 · function

```
void FLiveLinkInputDeviceModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-885900"></a>

## UE::InputDevice::Private::SetValueWithKey

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.cpp, строка 12 · function

```
void UE::InputDevice::Private::SetValueWithKey(FName Key,float InValue,FLiveLinkGamepadInputDeviceFrameData & OutData)
```

AST · строки 12–155

```
14 Если (Key == FGamepadKeyNames::LeftAnalogX)
16   Записывает в OutData.LeftAnalogX значение InValue
18 Иначе
19   Если (Key == FGamepadKeyNames::LeftAnalogY)
21     Записывает в OutData.LeftAnalogY значение InValue
23   Иначе
24     Если (Key == FGamepadKeyNames::RightAnalogX)
26       Записывает в OutData.RightAnalogX значение InValue
28     Иначе
29       Если (Key == FGamepadKeyNames::RightAnalogY)
31         Записывает в OutData.RightAnalogY значение InValue
33       Иначе
34         Если (Key == FGamepadKeyNames::LeftTriggerAnalog)
36           Записывает в OutData.LeftTriggerAnalog значение InValue
38         Иначе
39           Если (Key == FGamepadKeyNames::RightTriggerAnalog)
41             Записывает в OutData.RightTriggerAnalog значение InValue
43           Иначе
44             Если (Key == FGamepadKeyNames::LeftThumb)
46               Записывает в OutData.LeftThumb значение InValue
48             Иначе
49               Если (Key == FGamepadKeyNames::RightThumb)
51                 Записывает в OutData.RightThumb значение InValue
53               Иначе
54                 Если (Key == FGamepadKeyNames::SpecialLeft)
56                   Записывает в OutData.SpecialLeft значение InValue
58                 Иначе
59                   Если (Key == FGamepadKeyNames::SpecialLeft_X)
61                     Записывает в OutData.SpecialLeft_X значение InValue
63                   Иначе
63                     Если (Key == FGamepadKeyNames::SpecialLeft_Y)
65                       Записывает в OutData.SpecialLeft_Y значение InValue
67                     Иначе
67                       Если (Key == FGamepadKeyNames::SpecialRight)
69                         Записывает в OutData.SpecialRight значение InValue
71                       Иначе
71                         Если (Key == FGamepadKeyNames::FaceButtonBottom)
73                           Записывает в OutData.FaceButtonBottom значение InValue
75                         Иначе
75                           Если (Key == FGamepadKeyNames::FaceButtonRight)
77                             Записывает в OutData.FaceButtonRight значение InValue
79                           Иначе
79                             Если (Key == FGamepadKeyNames::FaceButtonLeft)
81                               Записывает в OutData.FaceButtonLeft значение InValue
83                             Иначе
83                               Если (Key == FGamepadKeyNames::FaceButtonTop)
85                                 Записывает в OutData.FaceButtonTop значение InValue
87                               Иначе
87                                 Если (Key == FGamepadKeyNames::LeftShoulder)
89                                   Записывает в OutData.LeftShoulder значение InValue
91                                 Иначе
91                                   Если (Key == FGamepadKeyNames::RightShoulder)
93                                     Записывает в OutData.RightShoulder значение InValue
95                                   Иначе
95                                     Если (Key == FGamepadKeyNames::LeftTriggerThreshold)
97                                       Записывает в OutData.LeftTriggerThreshold значение InValue
99                                     Иначе
99                                       Если (Key == FGamepadKeyNames::RightTriggerThreshold)
101                                         Записывает в OutData.RightTriggerThreshold значение InValue
103                                       Иначе
103                                         Если (Key == FGamepadKeyNames::DPadUp)
105                                           Записывает в OutData.DPadUp значение InValue
107                                         Иначе
107                                           Если (Key == FGamepadKeyNames::DPadDown)
109                                             Записывает в OutData.DPadDown значение InValue
111                                           Иначе
111                                             Если (Key == FGamepadKeyNames::DPadRight)
113                                               Записывает в OutData.DPadRight значение InValue
115                                             Иначе
115                                               Если (Key == FGamepadKeyNames::DPadLeft)
117                                                 Записывает в OutData.DPadLeft значение InValue
119                                               Иначе
119                                                 Если (Key == FGamepadKeyNames::LeftStickUp)
121                                                   Записывает в OutData.LeftStickUp значение InValue
123                                                 Иначе
123                                                   Если (Key == FGamepadKeyNames::LeftStickDown)
125                                                     Записывает в OutData.LeftStickDown значение InValue
127                                                   Иначе
127                                                     Если (Key == FGamepadKeyNames::LeftStickRight)
129                                                       Записывает в OutData.LeftStickRight значение InValue
131                                                     Иначе
131                                                       Если (Key == FGamepadKeyNames::LeftStickLeft)
133                                                         Записывает в OutData.LeftStickLeft значение InValue
135                                                       Иначе
135                                                         Если (Key == FGamepadKeyNames::RightStickUp)
137                                                           Записывает в OutData.RightStickUp значение InValue
139                                                         Иначе
139                                                           Если (Key == FGamepadKeyNames::RightStickDown)
141                                                             Записывает в OutData.RightStickDown значение InValue
143                                                           Иначе
143                                                             Если (Key == FGamepadKeyNames::RightStickRight)
145                                                               Записывает в OutData.RightStickRight значение InValue
147                                                             Иначе
147                                                               Если (Key == FGamepadKeyNames::RightStickLeft)
149                                                                 Записывает в OutData.RightStickLeft значение InValue
151                                                               Иначе
153                                                                 Вызывает ensureMsgf(false, TEXT("Unknown key value %s"), *Key.ToString())
```

<a id="sym-885901"></a>

## FLiveLinkInputDeviceMessageHandler::OnControllerAnalog

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.cpp, строка 158 · function

```
bool FLiveLinkInputDeviceMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

AST · строки 158–163

```
160 Объявляет — FLiveLinkGamepadInputDeviceFrameData& InputDeviceFrameData = CurrentFrameDataValues.FindOrAdd(InputDeviceId);
161 Вызывает UE::InputDevice::Private::SetValueWithKey(KeyName, AnalogValue, InputDeviceFrameData)
162 Возвращает true
```

<a id="sym-885902"></a>

## FLiveLinkInputDeviceMessageHandler::OnControllerButtonPressed

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.cpp, строка 165 · function

```
bool FLiveLinkInputDeviceMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 165–170

```
167 Объявляет — FLiveLinkGamepadInputDeviceFrameData& InputDeviceFrameData = CurrentFrameDataValues.FindOrAdd(InputDeviceId);
168 Вызывает UE::InputDevice::Private::SetValueWithKey(KeyName, 1, InputDeviceFrameData)
169 Возвращает true
```

<a id="sym-885903"></a>

## FLiveLinkInputDeviceMessageHandler::OnControllerButtonReleased

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.cpp, строка 172 · function

```
bool FLiveLinkInputDeviceMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 172–177

```
174 Объявляет — FLiveLinkGamepadInputDeviceFrameData& InputDeviceFrameData = CurrentFrameDataValues.FindOrAdd(InputDeviceId);
175 Вызывает UE::InputDevice::Private::SetValueWithKey(KeyName, 0, InputDeviceFrameData)
176 Возвращает true
```

<a id="sym-885904"></a>

## FLiveLinkInputDeviceMessageHandler::GetLatestValue

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.cpp, строка 179 · function

```
FLiveLinkGamepadInputDeviceFrameData FLiveLinkInputDeviceMessageHandler::GetLatestValue(FInputDeviceId InDeviceId) const
```

AST · строки 179–186

```
181 Если (const TPair<FInputDeviceId, FLiveLinkGamepadInputDeviceFrameData>* Device = CurrentFrameDataValues.FindArbitraryElement())
183   Возвращает Device->Value
185 Возвращает {}
```

<a id="sym-885905"></a>

## FLiveLinkInputDeviceMessageHandler::GetDeviceIds

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.cpp, строка 188 · function

```
TSet<FInputDeviceId> FLiveLinkInputDeviceMessageHandler::GetDeviceIds() const
```

AST · строки 188–193

```
190 Объявляет — TSet<FInputDeviceId> Devices;
191 Вызывает CurrentFrameDataValues.GetKeys(Devices)
192 Возвращает Devices
```

<a id="sym-885906"></a>

## FLiveLinkInputDeviceMessageHandler::~FLiveLinkInputDeviceMessageHandler

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.h, строка 13 · prototype

```
FLiveLinkInputDeviceMessageHandler::~FLiveLinkInputDeviceMessageHandler()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-885907"></a>

## FLiveLinkInputDeviceMessageHandler::OnControllerAnalog

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.h, строка 15 · prototype

```
bool FLiveLinkInputDeviceMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

[Разбор связанной реализации](symbols-0886.md#sym-885901)

<a id="sym-885908"></a>

## FLiveLinkInputDeviceMessageHandler::OnControllerButtonPressed

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.h, строка 16 · prototype

```
bool FLiveLinkInputDeviceMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0886.md#sym-885902)

<a id="sym-885909"></a>

## FLiveLinkInputDeviceMessageHandler::OnControllerButtonReleased

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.h, строка 17 · prototype

```
bool FLiveLinkInputDeviceMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0886.md#sym-885903)

<a id="sym-885910"></a>

## FLiveLinkInputDeviceMessageHandler::GetLatestValue

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.h, строка 20 · prototype

```
FLiveLinkGamepadInputDeviceFrameData FLiveLinkInputDeviceMessageHandler::GetLatestValue(FInputDeviceId InDeviceId) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885904)

Комментарий исходника

```
For the given device id, which maps the the controller id, get the latest frame values for that device.
```

<a id="sym-885911"></a>

## FLiveLinkInputDeviceMessageHandler::GetDeviceIds

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceMessageHandler.h, строка 23 · prototype

```
TSet<FInputDeviceId> FLiveLinkInputDeviceMessageHandler::GetDeviceIds() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885905)

Комментарий исходника

```
Return the current known list of devices
```

<a id="sym-885912"></a>

## FLiveLinkInputDeviceSource::FLiveLinkInputDeviceSource

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 30 · function

```
FLiveLinkInputDeviceSource::FLiveLinkInputDeviceSource(const FLiveLinkInputDeviceConnectionSettings & ConnectionSettings)
```

AST · строки 30–38

```
32 Вызывает UpdateGamepadState(false)
33 Записывает в SourceType значение LOCTEXT("SourceType_InputDevice", "Input Device")
34 Записывает в SourceMachineName значение LOCTEXT("LocalMachine", "Local")
36 Записывает в DeferredStartDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveLinkInputDeviceSource::Start)
37 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().AddRaw(this, &FLiveLinkInputDeviceSource::HandleGamepadDeviceChange)
```

<a id="sym-885913"></a>

## FLiveLinkInputDeviceSource::~FLiveLinkInputDeviceSource

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 40 · function

```
FLiveLinkInputDeviceSource::~FLiveLinkInputDeviceSource()
```

AST · строки 40–47

```
42 Если (DeferredStartDelegateHandle.IsValid())
44   Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
46 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().RemoveAll(this)
```

<a id="sym-885914"></a>

## FLiveLinkInputDeviceSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 49 · function

```
void FLiveLinkInputDeviceSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 49–53

```
51 Записывает в Client значение InClient
52 Записывает в SourceGuid значение InSourceGuid
```

<a id="sym-885915"></a>

## FLiveLinkInputDeviceSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 55 · function

```
bool FLiveLinkInputDeviceSource::IsSourceStillValid() const
```

AST · строки 55–59

```
57 Объявляет — const bool bIsSourceValid = !Stopping && (Thread != nullptr);
58 Возвращает bIsSourceValid
```

<a id="sym-885916"></a>

## FLiveLinkInputDeviceSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 61 · function

```
bool FLiveLinkInputDeviceSource::RequestSourceShutdown()
```

AST · строки 61–66

```
63 Вызывает Stop()
65 Возвращает true
```

<a id="sym-885917"></a>

## FLiveLinkInputDeviceSource::Start

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 69 · function

```
void FLiveLinkInputDeviceSource::Start()
```

AST · строки 69–80

```
71 Вызывает check(DeferredStartDelegateHandle.IsValid())
73 Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
74 Вызывает DeferredStartDelegateHandle.Reset()
76 Записывает в ThreadName значение "LiveLinkInputDevice Receiver"
77 Вызывает ThreadName.AppendInt(FAsyncThreadIndex::GetNext())
79 Вызывает Thread.Reset(FRunnableThread::Create(this, *ThreadName, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-885918"></a>

## FLiveLinkInputDeviceSource::Stop

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 82 · function

```
void FLiveLinkInputDeviceSource::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в Stopping значение true
```

<a id="sym-885919"></a>

## FLiveLinkInputDeviceSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 87 · function

```
void FLiveLinkInputDeviceSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

Выполняет присваивание Settings->Mode из ELiveLinkSourceMode::Latest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в Settings->Mode значение ELiveLinkSourceMode::Latest
```

<a id="sym-885920"></a>

## FLiveLinkInputDeviceSource::LoadInputPlugins

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 92 · function

```
void FLiveLinkInputDeviceSource::LoadInputPlugins()
```

AST · строки 92–115

```
94 Записывает в MessageHandler значение MakeShareable(new FLiveLinkInputDeviceMessageHandler())
95 Вызывает InputDevices.Reset()
97 Объявляет — TArray<IInputDeviceModule*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<IInputDeviceModule>( IInputDeviceModule::GetModularFeatureName() );
98 Цикл — for( auto InputPluginIt = PluginImplementations.CreateIterator(); InputPluginIt; ++InputPluginIt )
100   Объявляет — TSharedPtr<IInputDevice> Device = (*InputPluginIt)->CreateInputDevice( MessageHandler.ToSharedRef(), { .bInitAsPrimaryDevice = false, });
105   Если (Device)
107     Вызывает InputDevices.Add(Device)
111 Если (InputDevices.Num() > 0)
113   Записывает в bHasLoadedInputPlugins значение true
```

<a id="sym-885921"></a>

## FLiveLinkInputDeviceSource::UpdateGamepadState

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 117 · function

```
void FLiveLinkInputDeviceSource::UpdateGamepadState(const bool bInState)
```

AST · строки 117–128

```
119 Если (bInState)
121   Записывает в SourceStatus значение LOCTEXT("SourceStatus_Receiving", "Receiving")
123 Иначе
125   Записывает в SourceStatus значение LOCTEXT("SourceStatus_Waiting", "Waiting for a device.")
127 Записывает в bIsGamepadConnected значение bInState
```

<a id="sym-885922"></a>

## FLiveLinkInputDeviceSource::TickInputDevices

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 130 · function

```
bool FLiveLinkInputDeviceSource::TickInputDevices(const double InDeltaTime)
```

AST · строки 130–163

```
132 Объявляет — static thread_local double ElapsedUpdate = 0;
133 Объявляет — bool bGamepadState = false;
135 Объявляет — const bool bShouldDoDeviceUpdate = bShouldRefreshDeviceList;
136 Цикл — for( int Index = 0; Index < InputDevices.Num(); Index++ )
138   Если (bShouldDoDeviceUpdate)
140     Объявляет — static const FInputDeviceProperty RequestUpdateProp(TEXT("Request_Device_Update"));
141     Вызывает InputDevices[Index]->SetDeviceProperty(-1, &RequestUpdateProp)
143   Вызывает InputDevices[Index]->Tick( InDeltaTime )
144   Вызывает InputDevices[Index]->SendControllerEvents()
145   Объявляет — const bool bDeviceGamepadAttached = InputDevices[Index]->IsGamepadAttached();
146   Записывает в bGamepadState значение bGamepadState || bDeviceGamepadAttached
148 Если (bShouldDoDeviceUpdate)
150   Записывает в bShouldRefreshDeviceList значение false
153 Записывает в ElapsedUpdate значение ElapsedUpdate > 1 ? 0 : ElapsedUpdate + InDeltaTime
157 Если (bIsGamepadConnected != bGamepadState)
159   Вызывает UpdateGamepadState(bGamepadState)
162 Возвращает bGamepadState
```

<a id="sym-885923"></a>

## FLiveLinkInputDeviceSource::DevicePollWaitTime

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 165 · function

```
double FLiveLinkInputDeviceSource::DevicePollWaitTime() const
```

AST · строки 165–169

```
167 Объявляет — const double UpdateRateInHz = LocalUpdateRateInHz > 0 ? (double) LocalUpdateRateInHz : 60.0;
168 Возвращает 1.0 / UpdateRateInHz
```

<a id="sym-885924"></a>

## FLiveLinkInputDeviceSource::Run

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 171 · function

```
uint32 FLiveLinkInputDeviceSource::Run()
```

AST с фрагментами · строки 171–232

```
177 Объявляет — double SleepDeltaTime = 1.0 / (double)LocalUpdateRateInHz;
181 Объявляет — const double WaitForDeviceTime = 1.0;
183 Объявляет — double LastUpdateTime = FPlatformTime::Seconds();
184 Цикл с условием — while (!Stopping)
187   Операция — ON_SCOPE_EXIT{ FPlatformProcess::Sleep(SleepDeltaTime); }
191   Если (!GIsRunning)
193     Переходит к следующей итерации — continue;
196   Если (!bHasLoadedInputPlugins)
198     Вызывает LoadInputPlugins()
203   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
204   Вызывает TickInputDevices(CurrentTime - LastUpdateTime)
204   Операция — ;
205   Записывает в LastUpdateTime значение CurrentTime
207   Объявляет — TSet<FInputDeviceId> Devices = MessageHandler->GetDeviceIds();
209   Если (Devices.Num() == 0)
212     Записывает в SleepDeltaTime значение WaitForDeviceTime
213     Переходит к следующей итерации — continue;
216   Перебор — for (FInputDeviceId Id : Devices)
218     Если (TOptional<FLiveLinkStaticDataStruct> StaticData = PollGamepadStaticData(Id))
220       Вызывает Send(Id, MoveTemp(*StaticData))
222     Иначе
222       Если (TOptional<FLiveLinkFrameDataStruct> FrameData = PollGamepadFrameData(Id))
224         Вызывает Send(Id, MoveTemp(*FrameData))
228   Записывает в SleepDeltaTime значение DevicePollWaitTime()
231 Возвращает 0
```

<a id="sym-885925"></a>

## FLiveLinkInputDeviceSource::PollGamepadStaticData

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 234 · function

```
TOptional<FLiveLinkStaticDataStruct> FLiveLinkInputDeviceSource::PollGamepadStaticData(FInputDeviceId InDeviceId)
```

AST · строки 234–247

```
236 Если (Client)
238   Если (!EncounteredSubjects.Contains(InDeviceId))
240     Вызывает EncounteredSubjects.Add(InDeviceId)
241     Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkGamepadInputDeviceStaticData::StaticStruct());
242     Возвращает StaticData
246 Возвращает {}
```

<a id="sym-885926"></a>

## FLiveLinkInputDeviceSource::PollGamepadFrameData

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 249 · function

```
TOptional<FLiveLinkFrameDataStruct> FLiveLinkInputDeviceSource::PollGamepadFrameData(FInputDeviceId InDeviceId)
```

AST с фрагментами · строки 249–271

```
251 Если (Client)
253   Объявляет — FLiveLinkFrameDataStruct BaseFrameData(FLiveLinkGamepadInputDeviceFrameData::StaticStruct());
254   Объявляет — FLiveLinkGamepadInputDeviceFrameData* FrameData = BaseFrameData.Cast<FLiveLinkGamepadInputDeviceFrameData>();
256   Записывает в *FrameData значение MessageHandler->GetLatestValue({})
257   Записывает в FrameData->WorldTime значение FPlatformTime::Seconds()
259   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TOptional<FQualifiedFrameTime> CurrentFrameTime = FAppTime::Get_UnsafeNoCheck().CurrentFrameTime;
261   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
268   Возвращает BaseFrameData
270 Возвращает {}
```

<a id="sym-885927"></a>

## FLiveLinkInputDeviceSource::Send

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 273 · function

```
void FLiveLinkInputDeviceSource::Send(FInputDeviceId DeviceId,FLiveLinkStaticDataStruct StaticDataToSend)
```

AST · строки 273–284

```
275 Если (Stopping || Client == nullptr)
277   Завершает вызов без значения
279 Объявляет — FNameBuilder Builder("Gamepad_");
280 Вызывает Builder.Append(FString::FromInt(DeviceId.GetId()))
282 Объявляет — FName SubjectName = *Builder;
283 Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, SubjectName }, ULiveLinkInputDeviceRole::StaticClass(), MoveTemp(StaticDataToSend))
```

<a id="sym-885928"></a>

## FLiveLinkInputDeviceSource::Send

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 286 · function

```
void FLiveLinkInputDeviceSource::Send(FInputDeviceId DeviceId,FLiveLinkFrameDataStruct FrameDataToSend)
```

AST · строки 286–296

```
288 Если (Stopping || Client == nullptr)
290   Завершает вызов без значения
292 Объявляет — FNameBuilder Builder("Gamepad_");
293 Вызывает Builder.Append(FString::FromInt(DeviceId.GetId()))
294 Объявляет — FName SubjectName = *Builder;
295 Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, SubjectName }, MoveTemp(FrameDataToSend))
```

<a id="sym-885929"></a>

## FLiveLinkInputDeviceSource::HandleGamepadDeviceChange

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSource.cpp, строка 298 · function

```
void FLiveLinkInputDeviceSource::HandleGamepadDeviceChange(EInputDeviceConnectionState,FPlatformUserId,FInputDeviceId)
```

Выполняет присваивание bShouldRefreshDeviceList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в bShouldRefreshDeviceList значение true
```

<a id="sym-885930"></a>

## ULiveLinkInputDeviceSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSourceFactory.cpp, строка 13 · function

```
FText ULiveLinkInputDeviceSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "LiveLinkInputDevice Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("SourceDisplayName", "LiveLinkInputDevice Source")
```

<a id="sym-885931"></a>

## ULiveLinkInputDeviceSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSourceFactory.cpp, строка 18 · function

```
FText ULiveLinkInputDeviceSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Allows creation of LiveLink sources using the Unreal Engine input device system. Only gamepad controllers are currently supported.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("SourceTooltip", "Allows creation of LiveLink sources using the Unreal Engine input device system. Only gamepad controllers are currently supported.")
```

<a id="sym-885932"></a>

## ULiveLinkInputDeviceSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSourceFactory.cpp, строка 23 · function

```
TSharedPtr<SWidget> ULiveLinkInputDeviceSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 23–27

```
25 Возвращает SNew(SLiveLinkInputDeviceSourceFactory) .OnConnectionSettingsAccepted(FOnLiveLinkInputDeviceConnectionSettingsAccepted::CreateUObject(this, &ULiveLinkInputDeviceSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated))
```

<a id="sym-885933"></a>

## ULiveLinkInputDeviceSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSourceFactory.cpp, строка 29 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkInputDeviceSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 29–37

```
31 Объявляет — FLiveLinkInputDeviceConnectionSettings ConnectionSettings;
32 Если (!ConnectionString.IsEmpty())
34   Вызывает FLiveLinkInputDeviceConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("ULiveLinkInputDeviceSourceFactory"))
36 Возвращает MakeShared<FLiveLinkInputDeviceSource>(ConnectionSettings)
```

<a id="sym-885934"></a>

## ULiveLinkInputDeviceSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/LiveLinkInputDeviceSourceFactory.cpp, строка 39 · function

```
void ULiveLinkInputDeviceSourceFactory::CreateSourceFromSettings(FLiveLinkInputDeviceConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 39–46

```
41 Объявляет — FString ConnectionString;
42 Вызывает FLiveLinkInputDeviceConnectionSettings::StaticStruct()->ExportText(ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
44 Объявляет — TSharedPtr<FLiveLinkInputDeviceSource> SharedPtr = MakeShared<FLiveLinkInputDeviceSource>(InConnectionSettings);
45 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-885935"></a>

## SLiveLinkInputDeviceSourceFactory::Construct

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/SLiveLinkInputDeviceSourceFactory.cpp, строка 16 · function

```
void SLiveLinkInputDeviceSourceFactory::Construct(const FArguments & Args)
```

AST · строки 16–50

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
21   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
22   Объявляет — FDetailsViewArgs DetailArgs;
23   Записывает в DetailArgs.bAllowSearch значение false
24   Записывает в DetailArgs.bShowScrollBar значение false
26   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
28   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FLiveLinkInputDeviceConnectionSettings::StaticStruct())
29   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
30   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
32   Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SLiveLinkInputDeviceSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-885936"></a>

## SLiveLinkInputDeviceSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/SLiveLinkInputDeviceSourceFactory.cpp, строка 52 · function

```
FReply SLiveLinkInputDeviceSourceFactory::OnSettingsAccepted()
```

AST · строки 52–60

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
56   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
59 Возвращает FReply::Handled()
```

<a id="sym-885937"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/SLiveLinkInputDeviceSourceFactory.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkInputDeviceConnectionSettingsAccepted,FLiveLinkInputDeviceConnectionSettings)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkInputDeviceConnectionSettingsAccepted,FLiveLinkInputDeviceConnectionSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-885938"></a>

## SLiveLinkInputDeviceSourceFactory::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/SLiveLinkInputDeviceSourceFactory.h, строка 21 · function

```
SLiveLinkInputDeviceSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkInputDeviceSourceFactory)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-885939"></a>

## SLiveLinkInputDeviceSourceFactory::SLATE_EVENT

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/SLiveLinkInputDeviceSourceFactory.h, строка 23 · prototype

```
SLiveLinkInputDeviceSourceFactory::SLATE_EVENT(FOnLiveLinkInputDeviceConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-885940"></a>

## SLiveLinkInputDeviceSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Private/SLiveLinkInputDeviceSourceFactory.h, строка 37 · prototype

```
FReply SLiveLinkInputDeviceSourceFactory::OnSettingsAccepted()
```

[Разбор связанной реализации](symbols-0886.md#sym-885936)

<a id="sym-885941"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDevice.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkInputDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-885942"></a>

## FLiveLinkInputDeviceModule::Get

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDevice.h, строка 18 · function

```
FLiveLinkInputDeviceModule & FLiveLinkInputDeviceModule::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::Get().LoadModuleChecked<FLiveLinkInputDeviceModule>(TEXT("LiveLinkInputDevice"))
```

<a id="sym-885943"></a>

## FLiveLinkInputDeviceModule::StartupModule

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDevice.h, строка 24 · prototype

```
void FLiveLinkInputDeviceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885898)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-885944"></a>

## FLiveLinkInputDeviceModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDevice.h, строка 25 · prototype

```
void FLiveLinkInputDeviceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0886.md#sym-885899)

<a id="sym-885945"></a>

## FLiveLinkInputDeviceSource::FLiveLinkInputDeviceSource

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 30 · prototype

```
FLiveLinkInputDeviceSource::FLiveLinkInputDeviceSource(const FLiveLinkInputDeviceConnectionSettings & ConnectionSettings)
```

[Разбор связанной реализации](symbols-0886.md#sym-885912)

<a id="sym-885946"></a>

## FLiveLinkInputDeviceSource::~FLiveLinkInputDeviceSource

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 32 · prototype

```
FLiveLinkInputDeviceSource::~FLiveLinkInputDeviceSource()
```

[Разбор связанной реализации](symbols-0886.md#sym-885913)

<a id="sym-885947"></a>

## FLiveLinkInputDeviceSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 35 · prototype

```
void FLiveLinkInputDeviceSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0886.md#sym-885914)

Комментарий исходника

```
Begin ILiveLinkSource Interface
```

<a id="sym-885948"></a>

## FLiveLinkInputDeviceSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 36 · prototype

```
void FLiveLinkInputDeviceSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0886.md#sym-885919)

<a id="sym-885949"></a>

## FLiveLinkInputDeviceSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 37 · prototype

```
bool FLiveLinkInputDeviceSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885915)

<a id="sym-885950"></a>

## FLiveLinkInputDeviceSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 39 · prototype

```
bool FLiveLinkInputDeviceSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0886.md#sym-885916)

<a id="sym-885951"></a>

## FLiveLinkInputDeviceSource::GetSourceType

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 41 · function

```
FText FLiveLinkInputDeviceSource::GetSourceType() const
```

AST · строки 41–41

```
41 Возвращает SourceType
```

<a id="sym-885952"></a>

## FLiveLinkInputDeviceSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 42 · function

```
FText FLiveLinkInputDeviceSource::GetSourceMachineName() const
```

AST · строки 42–42

```
42 Возвращает SourceMachineName
```

<a id="sym-885953"></a>

## FLiveLinkInputDeviceSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 43 · function

```
FText FLiveLinkInputDeviceSource::GetSourceStatus() const
```

AST · строки 43–43

```
43 Возвращает SourceStatus
```

<a id="sym-885954"></a>

## FLiveLinkInputDeviceSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 45 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkInputDeviceSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkInputDeviceSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ULiveLinkInputDeviceSourceSettings::StaticClass()
```

<a id="sym-885955"></a>

## FLiveLinkInputDeviceSource::Init

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 49 · function

```
bool FLiveLinkInputDeviceSource::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-885956"></a>

## FLiveLinkInputDeviceSource::Run

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 50 · prototype

```
uint32 FLiveLinkInputDeviceSource::Run()
```

[Разбор связанной реализации](symbols-0886.md#sym-885924)

<a id="sym-885957"></a>

## FLiveLinkInputDeviceSource::Start

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 51 · prototype

```
void FLiveLinkInputDeviceSource::Start()
```

[Разбор связанной реализации](symbols-0886.md#sym-885917)

<a id="sym-885958"></a>

## FLiveLinkInputDeviceSource::Stop

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 52 · prototype

```
void FLiveLinkInputDeviceSource::Stop()
```

[Разбор связанной реализации](symbols-0886.md#sym-885918)

<a id="sym-885959"></a>

## FLiveLinkInputDeviceSource::Exit

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 53 · function

```
void FLiveLinkInputDeviceSource::Exit()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-885960"></a>

## FLiveLinkInputDeviceSource::PollGamepadStaticData

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 57 · prototype

```
TOptional<FLiveLinkStaticDataStruct> FLiveLinkInputDeviceSource::PollGamepadStaticData(FInputDeviceId SubjectName)
```

[Разбор связанной реализации](symbols-0886.md#sym-885925)

<a id="sym-885961"></a>

## FLiveLinkInputDeviceSource::PollGamepadFrameData

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 58 · prototype

```
TOptional<FLiveLinkFrameDataStruct> FLiveLinkInputDeviceSource::PollGamepadFrameData(FInputDeviceId SubjectName)
```

[Разбор связанной реализации](symbols-0886.md#sym-885926)

<a id="sym-885962"></a>

## FLiveLinkInputDeviceSource::Send

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 60 · prototype

```
void FLiveLinkInputDeviceSource::Send(FInputDeviceId DeviceId,FLiveLinkStaticDataStruct FrameDataToSend)
```

[Разбор связанной реализации](symbols-0886.md#sym-885927)

<a id="sym-885963"></a>

## FLiveLinkInputDeviceSource::Send

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 61 · prototype

```
void FLiveLinkInputDeviceSource::Send(FInputDeviceId DeviceId,FLiveLinkFrameDataStruct StaticDataToSend)
```

[Разбор связанной реализации](symbols-0886.md#sym-885928)

<a id="sym-885964"></a>

## FLiveLinkInputDeviceSource::TickInputDevices

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 64 · prototype

```
bool FLiveLinkInputDeviceSource::TickInputDevices(const double InCurrentTime)
```

[Разбор связанной реализации](symbols-0886.md#sym-885922)

Комментарий исходника

```
Ticks each input device and calls SendControllerEvents to update the device with our message handler.
```

<a id="sym-885965"></a>

## FLiveLinkInputDeviceSource::DevicePollWaitTime

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 67 · prototype

```
double FLiveLinkInputDeviceSource::DevicePollWaitTime() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885923)

Комментарий исходника

```
Time in seconds to wait before polling the device values again.
```

<a id="sym-885966"></a>

## FLiveLinkInputDeviceSource::HandleGamepadDeviceChange

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 71 · prototype

```
void FLiveLinkInputDeviceSource::HandleGamepadDeviceChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-0886.md#sym-885929)

Комментарий исходника

```
This delegate is invoked when a gamepad device is added or removed from the application.
```

<a id="sym-885967"></a>

## FLiveLinkInputDeviceSource::UpdateGamepadState

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 74 · prototype

```
void FLiveLinkInputDeviceSource::UpdateGamepadState(const bool bInState)
```

[Разбор связанной реализации](symbols-0886.md#sym-885921)

Комментарий исходника

```
Update the our known gamepad state so that it can be reflected back to the LiveLink UI.
```

<a id="sym-885968"></a>

## FLiveLinkInputDeviceSource::LoadInputPlugins

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSource.h, строка 77 · prototype

```
void FLiveLinkInputDeviceSource::LoadInputPlugins()
```

[Разбор связанной реализации](symbols-0886.md#sym-885920)

Комментарий исходника

```
Create load all input devices by calling CreateInputDevice.
```

<a id="sym-885969"></a>

## ULiveLinkInputDeviceSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSourceFactory.h, строка 15 · prototype

```
FText ULiveLinkInputDeviceSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885930)

<a id="sym-885970"></a>

## ULiveLinkInputDeviceSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSourceFactory.h, строка 16 · prototype

```
FText ULiveLinkInputDeviceSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885931)

<a id="sym-885971"></a>

## ULiveLinkInputDeviceSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSourceFactory.h, строка 18 · function

```
EMenuType ULiveLinkInputDeviceSourceFactory::GetMenuType() const
```

AST · строки 18–18

```
18 Возвращает EMenuType::MenuEntry
```

<a id="sym-885972"></a>

## ULiveLinkInputDeviceSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSourceFactory.h, строка 19 · prototype

```
TSharedPtr<SWidget> ULiveLinkInputDeviceSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885932)

<a id="sym-885973"></a>

## ULiveLinkInputDeviceSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSourceFactory.h, строка 20 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkInputDeviceSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885933)

<a id="sym-885974"></a>

## ULiveLinkInputDeviceSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/Public/LiveLinkInputDeviceSourceFactory.h, строка 23 · prototype

```
void ULiveLinkInputDeviceSourceFactory::CreateSourceFromSettings(FLiveLinkInputDeviceConnectionSettings ConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

[Разбор связанной реализации](symbols-0886.md#sym-885934)

<a id="sym-885975"></a>

## ULiveLinkKiProDeviceBase::GetSettingsClass

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 29 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkKiProDeviceBase::GetSettingsClass() const
```

AST · строки 29–32

```
31 Возвращает SettingsClass ? SettingsClass : TSubclassOf<ULiveLinkDeviceSettings>(ULiveLinkKiProDeviceSettings::StaticClass())
```

<a id="sym-885976"></a>

## ULiveLinkKiProDeviceBase::GetDeviceHealth

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 34 · function

```
EDeviceHealth ULiveLinkKiProDeviceBase::GetDeviceHealth() const
```

AST · строки 34–48

```
36 Выбор ветви — switch (ConnectionStatus)
38   Ветка ELiveLinkDeviceConnectionStatus::Connected
39     Возвращает bIsRecording ? EDeviceHealth::Good : EDeviceHealth::Nominal
40   Ветка ELiveLinkDeviceConnectionStatus::Connecting
41     Возвращает EDeviceHealth::Info
42   Ветка ELiveLinkDeviceConnectionStatus::Disconnecting
43     Возвращает EDeviceHealth::Warning
44   Ветка ELiveLinkDeviceConnectionStatus::Disconnected
45   Ветка default
46     Возвращает EDeviceHealth::Error
```

<a id="sym-885977"></a>

## ULiveLinkKiProDeviceBase::GetHealthText

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 50 · function

```
FText ULiveLinkKiProDeviceBase::GetHealthText() const
```

AST · строки 50–64

```
52 Выбор ветви — switch (ConnectionStatus)
54   Ветка ELiveLinkDeviceConnectionStatus::Connected
55     Возвращает bIsRecording ? LOCTEXT("Recording", "Recording") : LOCTEXT("Connected", "Connected - Ready")
56   Ветка ELiveLinkDeviceConnectionStatus::Connecting
57     Возвращает LOCTEXT("Connecting", "Connecting...")
58   Ветка ELiveLinkDeviceConnectionStatus::Disconnecting
59     Возвращает LOCTEXT("Disconnecting", "Disconnecting...")
60   Ветка ELiveLinkDeviceConnectionStatus::Disconnected
61   Ветка default
62     Возвращает LOCTEXT("Disconnected", "Disconnected")
```

<a id="sym-885978"></a>

## ULiveLinkKiProDeviceBase::OnDeviceAdded

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 66 · function

```
void ULiveLinkKiProDeviceBase::OnDeviceAdded()
```

AST · строки 66–83

```
69 Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
70 Вызывает Session.OnSlateNameChanged().AddUObject(this, &ULiveLinkKiProDeviceBase::HandleSlateNameChanged)
71 Вызывает Session.OnTakeNumberChanged().AddUObject(this, &ULiveLinkKiProDeviceBase::HandleTakeNumberChanged)
75 Записывает в DeviceTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateUObject(this, &ULiveLinkKiProDeviceBase::DeviceTick), PollingIntervalSeconds )
81 Объявляет — ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>();
82 Записывает в DeviceSettings->DisplayName значение FString::Printf(TEXT("Ki Pro (%s)"), *DeviceSettings->IpAddress)
```

<a id="sym-885979"></a>

## ULiveLinkKiProDeviceBase::OnDeviceRemoved

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 85 · function

```
void ULiveLinkKiProDeviceBase::OnDeviceRemoved()
```

AST · строки 85–103

```
88 Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
89 Вызывает Session.OnSlateNameChanged().RemoveAll(this)
90 Вызывает Session.OnTakeNumberChanged().RemoveAll(this)
93 Если (DeviceTickerHandle.IsValid())
95   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DeviceTickerHandle)
96   Вызывает DeviceTickerHandle.Reset()
99 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Disconnected)
101   Вызывает Disconnect_Implementation()
```

<a id="sym-885980"></a>

## ULiveLinkKiProDeviceBase::OnSettingChanged

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 106 · function

```
void ULiveLinkKiProDeviceBase::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 106–120

```
108 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDeviceSettings, DisplayName))
110   Завершает вызов без значения
115 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
117   Вызывает UE_LOGF(LogTemp, Log, "Settings changed, attempting connection to Ki Pro...")
118   Вызывает AttemptReconnection()
```

<a id="sym-885981"></a>

## ULiveLinkKiProDeviceBase::GetConnectionStatus_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 122 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkKiProDeviceBase::GetConnectionStatus_Implementation() const
```

AST · строки 122–125

```
124 Возвращает ConnectionStatus
```

<a id="sym-885982"></a>

## ULiveLinkKiProDeviceBase::GetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 127 · function

```
FString ULiveLinkKiProDeviceBase::GetHardwareId_Implementation() const
```

AST · строки 127–131

```
129 Объявляет — const ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>();
130 Возвращает FString::Printf(TEXT("%s:%d"), *DeviceSettings->IpAddress, DeviceSettings->Port)
```

<a id="sym-885983"></a>

## ULiveLinkKiProDeviceBase::SetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 133 · function

```
bool ULiveLinkKiProDeviceBase::SetHardwareId_Implementation(const FString & HardwareID)
```

AST · строки 133–146

```
135 Объявляет — ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>();
137 Объявляет — FIPv4Endpoint OutEndpoint;
138 Если (FIPv4Endpoint::Parse(HardwareID, OutEndpoint))
140   Записывает в DeviceSettings->IpAddress значение OutEndpoint.Address.ToString()
141   Записывает в DeviceSettings->Port значение OutEndpoint.Port
142   Возвращает true
145 Возвращает false
```

<a id="sym-885984"></a>

## ULiveLinkKiProDeviceBase::CanSetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 148 · function

```
bool ULiveLinkKiProDeviceBase::CanSetHardwareId_Implementation()
```

Результат определяет оператор == для левого операнда ConnectionStatus и правого операнда ELiveLinkDeviceConnectionStatus::Disconnected.

AST · строки 148–152

```
151 Возвращает ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-885985"></a>

## ULiveLinkKiProDeviceBase::Connect_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 154 · function

```
bool ULiveLinkKiProDeviceBase::Connect_Implementation()
```

AST · строки 154–199

```
156 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Disconnected)
158   Возвращает false
161 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Connecting
164 Вызывает GetParameter(TEXT("eParamID_SWVersion"), [this](bool bSuccess, const FString& Value, const FString& Text) { if (bSuccess) { ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>(); // Text contains the encoded version as a string (e.g., "67239937") // Convert to int and decode to human-readable format (e.g., "4.2.0.1") int32 EncodedVersion = FCString::Atoi(*Text); DeviceSettings->FirmwareVersion = DecodeFirmwareVersion(EncodedVersion); UE_LOGF(LogTemp, Log, "Connected to Ki Pro at %ls, Firmware: %ls", *DeviceSettings->IpAddress, *DeviceSettings->FirmwareVersion); // Query the device for its transport command values before marking fully connected QueryTransportCommands([this](bool bCommandsSuccess) { if (bCommandsSuccess) { ConnectionStatus = ELiveLinkDeviceConnectionStatus::Connected; } else { UE_LOGF(LogTemp, Error, "Failed to query transport commands from Ki Pro"); ConnectionStatus = ELiveLinkDeviceConnectionStatus::Disconnected; } }); } else { ConnectionStatus = ELiveLinkDeviceConnectionStatus::Disconnected; UE_LOGF(LogTemp, Error, "Failed to connect to Ki Pro - device unresponsive"); } })
198 Возвращает true
```

<a id="sym-885986"></a>

## ULiveLinkKiProDeviceBase::Connect_Implementation::__anonc1aeba400102

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 165 · function

```
ULiveLinkKiProDeviceBase::Connect_Implementation::__anonc1aeba400102(bool bSuccess, const FString& Value, const FString& Text)
```

Лямбда AST · строки 165–196

```
164 Захват лямбды — [this]
166 Если (bSuccess)
168   Объявляет — ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>();
172   Объявляет — int32 EncodedVersion = FCString::Atoi(*Text);
173   Записывает в DeviceSettings->FirmwareVersion значение DecodeFirmwareVersion(EncodedVersion)
175   Вызывает UE_LOGF(LogTemp, Log, "Connected to Ki Pro at %ls, Firmware: %ls", *DeviceSettings->IpAddress, *DeviceSettings->FirmwareVersion)
178   Вызывает QueryTransportCommands([this](bool bCommandsSuccess) { if (bCommandsSuccess) { ConnectionStatus = ELiveLinkDeviceConnectionStatus::Connected; } else { UE_LOGF(LogTemp, Error, "Failed to query transport commands from Ki Pro"); ConnectionStatus = ELiveLinkDeviceConnectionStatus::Disconnected; } })
191 Иначе
193   Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnected
194   Вызывает UE_LOGF(LogTemp, Error, "Failed to connect to Ki Pro - device unresponsive")
```

<a id="sym-885987"></a>

## ULiveLinkKiProDeviceBase::Connect_Implementation::__anonc1aeba400102::__anonc1aeba400202

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 179 · function

```
ULiveLinkKiProDeviceBase::Connect_Implementation::__anonc1aeba400102::__anonc1aeba400202(bool bCommandsSuccess)
```

Лямбда AST · строки 179–189

```
178 Захват лямбды — [this]
180 Если (bCommandsSuccess)
182   Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Connected
184 Иначе
186   Вызывает UE_LOGF(LogTemp, Error, "Failed to query transport commands from Ki Pro")
187   Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-885988"></a>

## ULiveLinkKiProDeviceBase::Disconnect_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 201 · function

```
bool ULiveLinkKiProDeviceBase::Disconnect_Implementation()
```

AST · строки 201–213

```
203 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnecting
206 Записывает в CurrentPollingOperation значение EPollingOperation::None
207 Записывает в bIsRecording значение false
208 Вызывает TransportCommandValues.Empty()
209 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnected
210 Вызывает UE_LOGF(LogTemp, Log, "Disconnected from Ki Pro")
212 Возвращает true
```

<a id="sym-885989"></a>

## ULiveLinkKiProDeviceBase::StartRecording_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 215 · function

```
bool ULiveLinkKiProDeviceBase::StartRecording_Implementation()
```

AST · строки 215–246

```
217 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Connected)
219   Вызывает UE_LOGF(LogTemp, Warning, "Cannot start recording - not connected")
220   Возвращает false
224 Объявляет — ILiveLinkRecordingSession& RecordingSession = ILiveLinkRecordingSession::Get();
226 Объявляет — const FString Slate = RecordingSession.GetSlateName();
227 Объявляет — const int32 Take = RecordingSession.GetTakeNumber();
229 Вызывает UE_LOGF(LogTemp, Log, "Starting recording: Slate=%ls, Take=%d", *Slate, Take)
232 Вызывает SetMediaStateForRecordPlay()
235 Вызывает SetParameter(TEXT("eParamID_CustomClipName"), Slate, [](bool bSuccess) {})
236 Вызывает SetParameter(TEXT("eParamID_CustomTake"), FString::FromInt(Take), [](bool bSuccess) {})
239 Вызывает SendTransportCommand(TEXT("Record Command"))
242 Записывает в CurrentPollingOperation значение EPollingOperation::WaitingForRecording
243 Записывает в PollingStartTime значение FPlatformTime::Seconds()
245 Возвращает true
```

<a id="sym-885990"></a>

## ULiveLinkKiProDeviceBase::StartRecording_Implementation::__anonc1aeba400302

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 235 · function

```
ULiveLinkKiProDeviceBase::StartRecording_Implementation::__anonc1aeba400302(bool bSuccess)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Пустое тело функции.
```

<a id="sym-885991"></a>

## ULiveLinkKiProDeviceBase::StartRecording_Implementation::__anonc1aeba400402

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 236 · function

```
ULiveLinkKiProDeviceBase::StartRecording_Implementation::__anonc1aeba400402(bool bSuccess)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Пустое тело функции.
```

<a id="sym-885992"></a>

## ULiveLinkKiProDeviceBase::StopRecording_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 248 · function

```
bool ULiveLinkKiProDeviceBase::StopRecording_Implementation()
```

AST · строки 248–269

```
250 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Connected)
252   Вызывает UE_LOGF(LogTemp, Warning, "Cannot stop recording - not connected")
253   Возвращает false
256 Вызывает UE_LOGF(LogTemp, Log, "Stopping recording")
259 Вызывает SetMediaStateForRecordPlay()
262 Вызывает SendTransportCommand(TEXT("Stop Command"))
265 Записывает в CurrentPollingOperation значение EPollingOperation::WaitingForIdle
266 Записывает в PollingStartTime значение FPlatformTime::Seconds()
268 Возвращает true
```

<a id="sym-885993"></a>

## ULiveLinkKiProDeviceBase::IsRecording_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 271 · function

```
bool ULiveLinkKiProDeviceBase::IsRecording_Implementation() const
```

AST · строки 271–274

```
273 Возвращает bIsRecording
```

<a id="sym-885994"></a>

## ULiveLinkKiProDeviceBase::GetBaseUrl

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 280 · function

```
FString ULiveLinkKiProDeviceBase::GetBaseUrl() const
```

AST · строки 280–284

```
282 Объявляет — const ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>();
283 Возвращает FString::Printf(TEXT("http://%s:%d"), *DeviceSettings->IpAddress, DeviceSettings->Port)
```

<a id="sym-885995"></a>

## ULiveLinkKiProDeviceBase::DecodeFirmwareVersion

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 286 · function

```
FString ULiveLinkKiProDeviceBase::DecodeFirmwareVersion(int32 VersionBits)
```

AST · строки 286–297

```
291 Объявляет — const uint8 Major = (VersionBits & 0xFF000000) >> 24;
292 Объявляет — const uint8 Minor = (VersionBits & 0x00FF0000) >> 16;
293 Объявляет — const uint8 Patch = (VersionBits & 0x0000FF00) >> 8;
294 Объявляет — const uint8 Build = (VersionBits & 0x000000FF);
296 Возвращает FString::Printf(TEXT("%d.%d.%d.%d"), Major, Minor, Patch, Build)
```

<a id="sym-885996"></a>

## ULiveLinkKiProDeviceBase::GetParameter

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 299 · function

```
void ULiveLinkKiProDeviceBase::GetParameter(const FString & ParamId,TFunction<void (bool bSuccess,const FString & Value,const FString & Text)> OnComplete)
```

AST · строки 299–320

```
302 Объявляет — const float HttpRequestTimeout = 2.0f;
303 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
304 Вызывает HttpRequest->SetVerb(TEXT("GET"))
305 Вызывает HttpRequest->SetURL(GetBaseUrl() + TEXT("/options?") + ParamId)
306 Вызывает HttpRequest->SetTimeout(HttpRequestTimeout)
309 Объявляет — TWeakObjectPtr<ULiveLinkKiProDeviceBase> WeakThis(this);
310 Вызывает HttpRequest->OnProcessRequestComplete().BindWeakLambda(this, [WeakThis, OnComplete](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful) { // Check if device still exists before executing callback if (WeakThis.IsValid()) { HandleGetParameterResponse(Request, Response, bWasSuccessful, OnComplete); } })
319 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-885997"></a>

## ULiveLinkKiProDeviceBase::GetParameter::__anonc1aeba400502

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 311 · function

```
ULiveLinkKiProDeviceBase::GetParameter::__anonc1aeba400502(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 311–317

```
310 Захват лямбды — [WeakThis, OnComplete]
313 Если (WeakThis.IsValid())
315   Вызывает HandleGetParameterResponse(Request, Response, bWasSuccessful, OnComplete)
```

<a id="sym-885998"></a>

## ULiveLinkKiProDeviceBase::SetParameter

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 322 · function

```
void ULiveLinkKiProDeviceBase::SetParameter(const FString & ParamId,const FString & Value,TFunction<void (bool bSuccess)> OnComplete)
```

AST · строки 322–346

```
325 Объявляет — const float HttpRequestTimeout = 2.0f;
326 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
327 Вызывает HttpRequest->SetVerb(TEXT("GET"))
329 Объявляет — FString EncodedValue = FGenericPlatformHttp::UrlEncode(Value);
330 Объявляет — FString URL = FString::Printf(TEXT("%s/config?action=set&paramid=%s&value=%s"), *GetBaseUrl(), *ParamId, *EncodedValue);
331 Вызывает HttpRequest->SetURL(URL)
332 Вызывает HttpRequest->SetTimeout(HttpRequestTimeout)
335 Объявляет — TWeakObjectPtr<ULiveLinkKiProDeviceBase> WeakThis(this);
336 Вызывает HttpRequest->OnProcessRequestComplete().BindWeakLambda(this, [WeakThis, OnComplete](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful) { // Check if device still exists before executing callback if (WeakThis.IsValid()) { HandleSetParameterResponse(Request, Response, bWasSuccessful, OnComplete); } })
345 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-885999"></a>

## ULiveLinkKiProDeviceBase::SetParameter::__anonc1aeba400602

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 337 · function

```
ULiveLinkKiProDeviceBase::SetParameter::__anonc1aeba400602(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 337–343

```
336 Захват лямбды — [WeakThis, OnComplete]
339 Если (WeakThis.IsValid())
341   Вызывает HandleSetParameterResponse(Request, Response, bWasSuccessful, OnComplete)
```

<a id="sym-886000"></a>

## ULiveLinkKiProDeviceBase::GetTransportState

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 348 · function

```
void ULiveLinkKiProDeviceBase::GetTransportState(TFunction<void (bool bSuccess,const FString & StateText)> OnComplete)
```

AST · строки 348–354

```
350 Вызывает GetParameter(TEXT("eParamID_TransportState"), [OnComplete](bool bSuccess, const FString& Value, const FString& Text) { OnComplete(bSuccess, Text); })
```

